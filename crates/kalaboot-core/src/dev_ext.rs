//! Device handling — 1:1 port of Rufus `dev.c` / `dev.h`.
//!
//! Rufus: The Reliable USB Formatting Utility — Copyright © 2011-2025
//! Pete Batard <pete@akeo.ie>, GPLv3. This is an independent Rust
//! re-implementation of the same behaviour (not a copy of the C code);
//! see `NOTICE` for attribution.
//!
//! Covered here (Rufus names in the doc comments):
//! - USB speed detection (`version_to_speed`, `ssp_to_bps`,
//!   `get_max_bps`, `GetUSBProperties`)
//! - device restart (`CycleDevice`, `CyclePort`)
//! - VHD detection (`IsVHD`), removal-policy check (`IsRemovable`)
//! - optical media (`GetOpticalMedia` — label parsing plus the
//!   SetupAPI enumeration)
//!
//! The SetupAPI / CfgMgr / USB-hub ioctls are real Windows
//! implementations behind `#[cfg(windows)]` (module [`win`]); on
//! non-Windows targets the same functions return
//! [`KalabootError::NotSupported`] because those Windows APIs do
//! not exist there. Everything that can be computed from plain
//! bytes is implemented for real and unit-tested below.

use crate::error::{KalabootError, Result};

/// USB speed, mirroring Rufus `usb_speed` (`USB_SPEED_*` in `dev.h`).
/// The `*_bps` values are the nominal signalling rates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum UsbSpeed {
    /// Unknown speed.
    #[default]
    Unknown,
    /// USB 1.0 Low Speed — 1.5 Mbps.
    Low1_5M,
    /// USB 1.1 Full Speed — 12 Mbps.
    Full12M,
    /// USB 2.0 High Speed — 480 Mbps.
    High480M,
    /// USB 3.0 SuperSpeed — 5 Gbps.
    Super5G,
    /// USB 3.1 SuperSpeed+ — 10 Gbps.
    Super10G,
    /// USB 3.2 SuperSpeed+ — 20 Gbps.
    Super20G,
    /// USB4 Gen 3x2 — 40 Gbps.
    Super40G,
    /// USB4 Gen 4 — 80 Gbps.
    Super80G,
}

impl UsbSpeed {
    /// Nominal bit rate in bits per second (Rufus `USB_SPEED_*` values).
    pub fn bps(self) -> u64 {
        match self {
            UsbSpeed::Unknown => 0,
            UsbSpeed::Low1_5M => 1_500_000,
            UsbSpeed::Full12M => 12_000_000,
            UsbSpeed::High480M => 480_000_000,
            UsbSpeed::Super5G => 5_000_000_000,
            UsbSpeed::Super10G => 10_000_000_000,
            UsbSpeed::Super20G => 20_000_000_000,
            UsbSpeed::Super40G => 40_000_000_000,
            UsbSpeed::Super80G => 80_000_000_000,
        }
    }

    /// Short display name, as Rufus prints it in the device list.
    pub fn label(self) -> &'static str {
        match self {
            UsbSpeed::Unknown => "Unknown",
            UsbSpeed::Low1_5M => "USB 1.0 (1.5 Mbps)",
            UsbSpeed::Full12M => "USB 1.1 (12 Mbps)",
            UsbSpeed::High480M => "USB 2.0 (480 Mbps)",
            UsbSpeed::Super5G => "USB 3.0 (5 Gbps)",
            UsbSpeed::Super10G => "USB 3.1 (10 Gbps)",
            UsbSpeed::Super20G => "USB 3.2 (20 Gbps)",
            UsbSpeed::Super40G => "USB4 (40 Gbps)",
            UsbSpeed::Super80G => "USB4 (80 Gbps)",
        }
    }
}

/// Map a USB `bcdUSB` version to its speed (Rufus `version_to_speed`).
/// Unknown versions map to [`UsbSpeed::Unknown`].
pub fn usb_version_to_speed(bcd_usb: u16) -> UsbSpeed {
    match bcd_usb {
        0x0100 => UsbSpeed::Low1_5M,
        0x0110 => UsbSpeed::Full12M,
        0x0200 | 0x0201 | 0x0210 => UsbSpeed::High480M,
        0x0300 => UsbSpeed::Super5G,
        0x0310 => UsbSpeed::Super10G,
        0x0320 => UsbSpeed::Super20G,
        0x0400 => UsbSpeed::Super40G,
        0x0410 => UsbSpeed::Super80G,
        _ => UsbSpeed::Unknown,
    }
}

/// Convert a SuperSpeedPlus sublink-speed attribute to bits per second
/// (Rufus `ssp_to_bps`): bits 16+ are the mantissa, bits 4–5 select
/// the unit (0 = bps, 1 = Kbps, 2 = Mbps, 3 = Gbps).
pub fn ssp_to_bps(v: u32) -> u64 {
    const SCALE: [u64; 4] = [1, 1_000, 1_000_000, 1_000_000_000];
    (v >> 16) as u64 * SCALE[((v >> 4) & 0x3) as usize]
}

/// Map a measured bit rate to the closest USB speed bucket (Rufus
/// `GetUSBProperties` thresholds for the SuperSpeedPlus ioctls).
pub fn bps_to_usb_speed(bps: u64) -> UsbSpeed {
    if bps >= 80_000_000_000 {
        UsbSpeed::Super80G
    } else if bps >= 40_000_000_000 {
        UsbSpeed::Super40G
    } else if bps >= 20_000_000_000 {
        UsbSpeed::Super20G
    } else if bps >= 10_000_000_000 {
        UsbSpeed::Super10G
    } else if bps >= 5_000_000_000 {
        UsbSpeed::Super5G
    } else {
        UsbSpeed::Unknown
    }
}

/// Maximum bit rate advertised in a USB Binary Device Object Store
/// (BOS) descriptor (Rufus `get_max_bps`): walks the BOS capabilities
/// looking for the SuperSpeedPlus (0x0A) capability (type 0x10) and
/// returns the fastest sublink speed, multiplied by the minimum lane
/// count. Returns 0 for a missing / malformed BOS.
pub fn max_bps_from_bos(bos: &[u8]) -> u64 {
    if bos.len() < 5 || (bos[0] as usize) < 5 || bos[1] != 0x0f {
        return 0;
    }
    let mut max_bps: u64 = 0;
    let mut offset = bos[0] as usize; // skip the BOS header
    while offset + 3 <= bos.len() {
        let l = bos[offset] as usize;
        if l < 3 || offset + l > bos.len() {
            break;
        }
        // SUPERSPEED_PLUS (0x0A) Device Capability descriptor (0x10)
        if bos[offset + 1] == 0x10 && bos[offset + 2] == 0x0a && l >= 12 {
            let attr = u32::from_le_bytes([
                bos[offset + 4],
                bos[offset + 5],
                bos[offset + 6],
                bos[offset + 7],
            ]);
            let min_rx_lanes = (bos[offset + 9] & 0x0f) as u64;
            let min_tx_lanes = (bos[offset + 9] >> 4) as u64;
            let mut n = (attr & 0x1f) + 1; // sublink speed attributes
            let avail = ((l - 12) / 4) as u32;
            if n > avail {
                n = avail;
            }
            for i in 0..n as usize {
                let ssp = u32::from_le_bytes([
                    bos[offset + 12 + 4 * i],
                    bos[offset + 13 + 4 * i],
                    bos[offset + 14 + 4 * i],
                    bos[offset + 15 + 4 * i],
                ]);
                let lanes = if ssp & 0x80 != 0 {
                    min_tx_lanes
                } else {
                    min_rx_lanes
                };
                let bps = ssp_to_bps(ssp) * lanes;
                if bps > max_bps {
                    max_bps = bps;
                }
            }
        }
        offset += l;
    }
    max_bps
}

/// USB device properties (Rufus `usb_device_props` in `dev.h`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UsbDeviceProps {
    /// USB Vendor ID.
    pub vid: u16,
    /// USB Product ID.
    pub pid: u16,
    /// Hub port number the device is attached to.
    pub port: u32,
    /// Fastest speed the device reports (from `bcdUSB` / BOS).
    pub max_speed: UsbSpeed,
    /// Speed the device is currently operating at.
    pub current_speed: UsbSpeed,
}

/// Known VHD hardware-ID prefixes (Rufus `IsVHD`, `vhd_name[]`).
/// The last entry (VMware) is only checked when `include_vmware` is
/// true — Rufus enables it through a cheat mode, as it also matches
/// primary disks on VMware instances.
pub const VHD_HARDWARE_IDS: [&str; 5] = [
    "Arsenal_________Virtual_",
    "KernSafeVirtual_________",
    "Msft____Virtual_Disk____",
    "BHYVE__________SATA_DISK",
    "VMware__VMware_Virtual_S",
];

/// Check whether a hardware-ID string belongs to a VHD device
/// (Rufus `IsVHD`). `include_vmware` enables the VMware entry.
pub fn is_vhd(hardware_id: &str, include_vmware: bool) -> bool {
    if hardware_id.is_empty() {
        return false;
    }
    let n = if include_vmware {
        VHD_HARDWARE_IDS.len()
    } else {
        VHD_HARDWARE_IDS.len() - 1
    };
    VHD_HARDWARE_IDS[..n]
        .iter()
        .any(|id| hardware_id.contains(id))
}

/// Removal-policy values from `cfgmgr32.h` (`CM_REMOVAL_POLICY_*`).
pub const REMOVAL_POLICY_EXPECT_SURPRISE_REMOVAL: u32 = 1;
/// `CM_REMOVAL_POLICY_EXPECT_ORDERLY_REMOVAL`.
pub const REMOVAL_POLICY_EXPECT_ORDERLY_REMOVAL: u32 = 2;
/// `CM_REMOVAL_POLICY_CANNOT_REMOVE`.
pub const REMOVAL_POLICY_CANNOT_REMOVE: u32 = 3;

/// Check whether a removal policy means "removable" (Rufus
/// `IsRemovable`): surprise-removal and orderly-removal both count.
pub fn is_removable_policy(policy: u32) -> bool {
    matches!(
        policy,
        REMOVAL_POLICY_EXPECT_SURPRISE_REMOVAL | REMOVAL_POLICY_EXPECT_ORDERLY_REMOVAL
    )
}

/// Upper-case a string in place, ASCII only (Rufus `ToUpper`).
pub fn to_upper_ascii(s: &mut str) {
    s.make_ascii_uppercase();
}

/// Information about an inserted optical disc (Rufus `GetOpticalMedia`
/// fills an `IMG_SAVE`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpticalMedia {
    /// Device path, e.g. `\\.\D:`.
    pub device_path: String,
    /// Media size in bytes (from `IOCTL_DISK_GET_DRIVE_GEOMETRY_EX`).
    pub device_size: u64,
    /// Volume label read from the ISO9660 primary volume descriptor.
    pub label: String,
}

/// Parse the volume label out of an ISO9660 primary volume descriptor
/// sector (Rufus `GetOpticalMedia` reads 2048 bytes at offset 0x8000
/// and copies 32 bytes at offset 0x28, trimming trailing spaces).
/// Returns `None` when the sector is not a primary volume descriptor.
pub fn optical_label_from_sector(sector: &[u8]) -> Option<String> {
    if sector.len() < 0x28 + 32 {
        return None;
    }
    // Primary Volume Descriptor: type 1, "CD001", version 1.
    if sector[0] != 1 || &sector[1..6] != b"CD001" || sector[6] != 1 {
        return None;
    }
    let raw = &sector[0x28..0x28 + 32];
    let mut end = raw.len();
    while end > 0 && (raw[end - 1] == b' ' || raw[end - 1] == 0) {
        end -= 1;
    }
    Some(String::from_utf8_lossy(&raw[..end]).into_owned())
}

/// Optical media is only reported when it holds more than one sector
/// of data (Rufus `GetOpticalMedia` skips media with
/// `DiskSize <= 4096`, e.g. rewritable media with no disc).
pub fn optical_media_has_data(device_size: u64) -> bool {
    device_size > 4096
}

/// Map a `USB_NODE_CONNECTION_INFORMATION_EX.Speed` value
/// (`USB_DEVICE_SPEED`: 0 Low, 1 Full, 2 High, 3 SuperSpeed,
/// 4 SuperSpeedPlus) to [`UsbSpeed`] (Rufus
/// `GetUSBProperties`: `current_speed = conn_info.Speed + 1` in the
/// Rufus `usb_speed` enum, whose 0 is Unknown).
pub fn usb_speed_from_connection_speed(speed: u8) -> UsbSpeed {
    match speed {
        0 => UsbSpeed::Low1_5M,
        1 => UsbSpeed::Full12M,
        2 => UsbSpeed::High480M,
        3 => UsbSpeed::Super5G,
        4 => UsbSpeed::Super10G,
        _ => UsbSpeed::Unknown,
    }
}

/// Bit rate of a SuperSpeedPlus link (Rufus `GetUSBProperties` SSP
/// ioctl): the fastest of the RX / TX sublink speeds, each
/// multiplied by its lane count + 1.
pub fn ssp_link_bps(rx: u32, rx_lane_count: u32, tx: u32, tx_lane_count: u32) -> u64 {
    ssp_to_bps(rx)
        .saturating_mul(u64::from(rx_lane_count + 1))
        .max(ssp_to_bps(tx).saturating_mul(u64::from(tx_lane_count + 1)))
}

/// Decode an `USB_NODE_CONNECTION_INFORMATION_EX_V2` result (Rufus
/// `GetUSBProperties` fallback): `flags` bit 0 =
/// OperatingAtSuperSpeedOrHigher, bit 1 =
/// SuperSpeedCapableOrHigher, bit 2 =
/// OperatingAtSuperSpeedPlusOrHigher, bit 3 =
/// SuperSpeedPlusCapableOrHigher; `usb300` is
/// `SupportedUsbProtocols.Usb300`. Returns
/// (current speed, max speed).
pub fn usb_v2_speeds(flags: u32, usb300: bool) -> (UsbSpeed, UsbSpeed) {
    if !usb300 {
        return (UsbSpeed::Unknown, UsbSpeed::Unknown);
    }
    let current = if flags & 0x4 != 0 {
        UsbSpeed::Super10G
    } else if flags & 0x1 != 0 {
        UsbSpeed::Super5G
    } else {
        UsbSpeed::Unknown
    };
    let max = if flags & 0x8 != 0 {
        UsbSpeed::Super10G
    } else if flags & 0x2 != 0 {
        UsbSpeed::Super5G
    } else {
        UsbSpeed::Unknown
    };
    (current, max)
}

/// Cycle (disable then re-enable) a device (Rufus `CycleDevice`).
///
/// On Windows this is the real SetupAPI flow:
/// `SetupDiGetClassDevsA` (`GUID_DEVINTERFACE_DISK`),
/// `SetupDiGetDeviceInstanceIdA` to find the device,
/// `CM_Get_DevNode_Status` to check it is not already disabled,
/// then `SetupDiSetClassInstallParams` + `SetupDiChangeState` with
/// `DIF_PROPERTYCHANGE` / `DICS_DISABLE`, a 250 ms sleep, and the
/// same with `DICS_ENABLE`. A device that stays disabled afterwards
/// ("zombie") is an error (`ERROR_DEVICE_REINITIALIZATION_NEEDED`).
/// On non-Windows targets this returns [`KalabootError::NotSupported`].
pub fn cycle_device(device_instance_id: &str) -> Result<()> {
    #[cfg(windows)]
    {
        win::cycle_device_impl(device_instance_id)
    }
    #[cfg(not(windows))]
    {
        let _ = device_instance_id;
        Err(KalabootError::NotSupported(
            "cycle_device: SetupAPI (SetupDiSetClassInstallParams/DIF_PROPERTYCHANGE) is Windows-only"
                .into(),
        ))
    }
}

/// Cycle (reset) a USB hub port (Rufus `CyclePort`).
///
/// On Windows this opens the hub device path and issues
/// `IOCTL_USB_HUB_CYCLE_PORT`, refusing to reset again within
/// 10 seconds of the previous reset ([`cycle_throttle_ok`]).
/// On non-Windows targets this returns [`KalabootError::NotSupported`].
pub fn cycle_port(hub_path: &str, port: u32) -> Result<()> {
    #[cfg(windows)]
    {
        win::cycle_port_impl(hub_path, port)
    }
    #[cfg(not(windows))]
    {
        let _ = (hub_path, port);
        Err(KalabootError::NotSupported(
            "cycle_port: IOCTL_USB_HUB_CYCLE_PORT is Windows-only".into(),
        ))
    }
}

/// Rufus `CyclePort` refuses to reset again within 10 seconds of the
/// previous reset. Returns `true` when enough time has passed since
/// `last_reset_ms` (milliseconds since boot, `GetTickCount64`).
pub fn cycle_throttle_ok(now_ms: u64, last_reset_ms: u64) -> bool {
    now_ms >= last_reset_ms + 10_000
}

/// Get USB VID/PID and speed properties for a device (Rufus
/// `GetUSBProperties`).
///
/// `hub_path` is the parent hub's device path (e.g.
/// `\\.\USB#VID_...`), `device_id` the device-instance ID.
/// On Windows this is the real flow: `CM_Locate_DevNodeA` +
/// `CM_DRP_ADDRESS` for the port, then the hub ioctls
/// `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX`, the
/// SuperSpeedPlus ioctl, the BOS descriptor read
/// (`IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION`) and the
/// `_EX_V2` fallback. The pure speed math it relies on is
/// [`usb_version_to_speed`], [`ssp_to_bps`],
/// [`max_bps_from_bos`], [`bps_to_usb_speed`].
/// On non-Windows targets this returns [`KalabootError::NotSupported`].
pub fn get_usb_properties(hub_path: &str, device_id: &str) -> Result<UsbDeviceProps> {
    #[cfg(windows)]
    {
        win::get_usb_properties_impl(hub_path, device_id)
    }
    #[cfg(not(windows))]
    {
        let _ = (hub_path, device_id);
        Err(KalabootError::NotSupported(
            "get_usb_properties: CfgMgr and USB hub ioctls are Windows-only".into(),
        ))
    }
}

/// Find inserted optical media (Rufus `GetOpticalMedia`).
///
/// On Windows this enumerates `GUID_DEVINTERFACE_CDROM` with
/// SetupAPI, opens each device, reads its geometry with
/// `IOCTL_DISK_GET_DRIVE_GEOMETRY_EX` and its label from the
/// ISO9660 primary volume descriptor at offset 0x8000, and returns
/// the first disc found (`None` when no disc is inserted).
/// On non-Windows targets this returns [`KalabootError::NotSupported`].
/// The label parsing is implemented for real in
/// [`optical_label_from_sector`].
pub fn get_optical_media() -> Result<Option<OpticalMedia>> {
    #[cfg(windows)]
    {
        win::get_optical_media_impl()
    }
    #[cfg(not(windows))]
    {
        Err(KalabootError::NotSupported(
            "get_optical_media: SetupAPI (GUID_DEVINTERFACE_CDROM) is Windows-only".into(),
        ))
    }
}

/// Windows-only implementations (SetupAPI / CfgMgr / USB hub
/// ioctls). The non-Windows platform gates above are the only other
/// copies of these entry points.
#[cfg(windows)]
pub mod win {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use windows::core::{PCSTR, PCWSTR, PWSTR};
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_DevNode_Registry_PropertyA, CM_Get_DevNode_Status, CM_Locate_DevNodeA,
        SetupDiChangeState, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
        SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsA, SetupDiGetDeviceInstanceIdA,
        SetupDiGetDeviceInterfaceDetailA, SetupDiSetClassInstallParamsA, CM_DEVNODE_STATUS_FLAGS,
        CM_DRP_ADDRESS, CM_LOCATE_DEVNODE_FLAGS, CM_PROB, CM_PROB_DISABLED, CONFIGRET,
        DICS_DISABLE, DICS_ENABLE, DICS_FLAG_CONFIGSPECIFIC, DIF_PROPERTYCHANGE, DIGCF_ALLCLASSES,
        DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, DN_HAS_PROBLEM, SP_CLASSINSTALL_HEADER,
        SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_A, SP_DEVINFO_DATA,
        SP_PROPCHANGE_PARAMS,
    };
    use windows::Win32::Devices::Usb::{
        IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION,
        IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX,
        IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX_V2, IOCTL_USB_HUB_CYCLE_PORT,
        USB_CYCLE_PORT_PARAMS, USB_DESCRIPTOR_REQUEST, USB_NODE_CONNECTION_INFORMATION_EX,
        USB_NODE_CONNECTION_INFORMATION_EX_V2,
    };
    use windows::Win32::Foundation::{
        CloseHandle, GetLastError, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
    };
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, SetFilePointerEx, FILE_FLAGS_AND_ATTRIBUTES, FILE_FLAG_OVERLAPPED,
        FILE_FLAG_SEQUENTIAL_SCAN, FILE_SHARE_MODE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        OPEN_EXISTING,
    };
    use windows::Win32::System::Diagnostics::Debug::FormatMessageW;
    use windows::Win32::System::Ioctl::{
        DISK_GEOMETRY_EX, GUID_DEVINTERFACE_CDROM, GUID_DEVINTERFACE_DISK,
        IOCTL_DISK_GET_DRIVE_GEOMETRY_EX,
    };
    use windows::Win32::System::SystemInformation::GetTickCount64;
    use windows::Win32::System::IO::DeviceIoControl;

    /// `CTL_CODE(FILE_DEVICE_USB, 289, METHOD_BUFFERED,
    /// FILE_ANY_ACCESS)` — `usbioctl.h` does not define the
    /// SuperSpeedPlus ioctl in `windows` 0.58, so it is computed
    /// here (Rufus `dev.h`: `IOCTL_USB_GET_NODE_CONNECTION_
    /// SUPER SPEEDPLUS_INFORMATION`).
    pub const IOCTL_USB_GET_NODE_CONNECTION_SUPERSPEEDPLUS_INFORMATION: u32 = 0x220484;

    /// `MY_USB_NODE_CONNECTION_SUPERSPEEDPLUS_INFORMATION`
    /// (Rufus `dev.h`, Win11 24H2+).
    #[repr(C)]
    #[derive(Debug, Clone, Copy, Default)]
    pub struct UsbNodeConnectionSuperspeedplusInformation {
        pub connection_index: u32,
        pub length: u32,
        pub rx_superspeedplus: u32,
        pub rx_lane_count: u32,
        pub tx_superspeedplus: u32,
        pub tx_lane_count: u32,
    }

    /// CfgMgr success (`CR_SUCCESS`, `cfgmgr32.h`).
    pub const CR_SUCCESS: CONFIGRET = CONFIGRET(0);

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn to_ansi(s: &str) -> Vec<u8> {
        s.bytes().chain(std::iter::once(0)).collect()
    }

    /// Last Win32 error as a readable string (`FormatMessageW`).
    pub fn last_error_string() -> String {
        let code = unsafe { GetLastError() }.0;
        let mut buf = [0u16; 512];
        let n = unsafe {
            FormatMessageW(
                windows::Win32::System::Diagnostics::Debug::FORMAT_MESSAGE_FROM_SYSTEM
                    | windows::Win32::System::Diagnostics::Debug::FORMAT_MESSAGE_IGNORE_INSERTS,
                None,
                code,
                0,
                PWSTR(buf.as_mut_ptr()),
                buf.len() as u32,
                None,
            )
        };
        if n == 0 {
            format!("Win32 error {code}")
        } else {
            String::from_utf16_lossy(&buf[..n as usize])
                .trim()
                .to_string()
        }
    }

    fn win32_err(what: &str) -> KalabootError {
        KalabootError::NotSupported(format!("{what}: {}", last_error_string()))
    }

    fn open_handle(
        path: &str,
        access: u32,
        share: FILE_SHARE_MODE,
        flags: FILE_FLAGS_AND_ATTRIBUTES,
    ) -> std::result::Result<HANDLE, KalabootError> {
        let path_w = to_wide(path);
        let handle = unsafe {
            CreateFileW(
                PCWSTR(path_w.as_ptr()),
                access,
                share,
                None,
                OPEN_EXISTING,
                flags,
                None,
            )
        };
        match handle {
            Ok(h) if h != INVALID_HANDLE_VALUE => Ok(h),
            Ok(_) => Err(win32_err(&format!("CreateFileW({path})"))),
            Err(e) => Err(KalabootError::NotSupported(format!(
                "CreateFileW({path}): {e}"
            ))),
        }
    }

    fn ioctl(
        handle: HANDLE,
        code: u32,
        input: &[u8],
        output: &mut [u8],
    ) -> std::result::Result<u32, KalabootError> {
        let mut returned = 0u32;
        let in_ptr = if input.is_empty() {
            std::ptr::null()
        } else {
            input.as_ptr() as *const std::ffi::c_void
        };
        let out_ptr = if output.is_empty() {
            std::ptr::null_mut()
        } else {
            output.as_mut_ptr() as *mut std::ffi::c_void
        };
        unsafe {
            DeviceIoControl(
                handle,
                code,
                Some(in_ptr),
                input.len() as u32,
                Some(out_ptr),
                output.len() as u32,
                Some(&mut returned),
                None,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("DeviceIoControl(0x{code:x}): {e}")))?;
        Ok(returned)
    }

    /// `DeviceIoControl` with one buffer used for both input and
    /// output (the USB connection-information ioctls work in place).
    fn ioctl_in_place(
        handle: HANDLE,
        code: u32,
        buf: &mut [u8],
    ) -> std::result::Result<u32, KalabootError> {
        let mut returned = 0u32;
        let ptr = buf.as_mut_ptr() as *mut std::ffi::c_void;
        unsafe {
            DeviceIoControl(
                handle,
                code,
                Some(ptr),
                buf.len() as u32,
                Some(ptr),
                buf.len() as u32,
                Some(&mut returned),
                None,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("DeviceIoControl(0x{code:x}): {e}")))?;
        Ok(returned)
    }

    /// `CM_Get_DevNode_Status` — is this devnode disabled?
    /// (Rufus `CycleDevice`: `DN_HAS_PROBLEM` +
    /// `CM_PROB_DISABLED`.)
    fn devnode_is_disabled(dev_inst: u32) -> bool {
        let mut status = CM_DEVNODE_STATUS_FLAGS(0);
        let mut problem = CM_PROB(0);
        if unsafe { CM_Get_DevNode_Status(&mut status, &mut problem, dev_inst, 0) } != CR_SUCCESS {
            return false;
        }
        status.0 & DN_HAS_PROBLEM.0 != 0 && problem == CM_PROB_DISABLED
    }

    /// Change a device's state (Rufus `CycleDevice` disable/enable
    /// step): `SP_PROPCHANGE_PARAMS` + `SetupDiSetClassInstallParams`
    /// + `SetupDiChangeState`.
    fn set_device_state(
        hdevinfo: windows::Win32::Devices::DeviceAndDriverInstallation::HDEVINFO,
        devinfo: &mut SP_DEVINFO_DATA,
        enable: bool,
    ) -> Result<()> {
        let params = SP_PROPCHANGE_PARAMS {
            ClassInstallHeader: SP_CLASSINSTALL_HEADER {
                cbSize: std::mem::size_of::<SP_CLASSINSTALL_HEADER>() as u32,
                InstallFunction: DIF_PROPERTYCHANGE,
            },
            StateChange: if enable { DICS_ENABLE } else { DICS_DISABLE },
            Scope: DICS_FLAG_CONFIGSPECIFIC,
            HwProfile: 0,
        };
        unsafe {
            SetupDiSetClassInstallParamsA(
                hdevinfo,
                Some(devinfo),
                Some(&params.ClassInstallHeader),
                std::mem::size_of::<SP_PROPCHANGE_PARAMS>() as u32,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("SetupDiSetClassInstallParams: {e}")))?;
        unsafe { SetupDiChangeState(hdevinfo, devinfo as *mut SP_DEVINFO_DATA) }
            .map_err(|e| KalabootError::NotSupported(format!("SetupDiChangeState: {e}")))?;
        Ok(())
    }

    /// Windows implementation of device cycling (Rufus `CycleDevice`): disable then re-enable the device via SetupDi, so the OS re-enumerates it.
    pub fn cycle_device_impl(device_instance_id: &str) -> Result<()> {
        let hdevinfo = unsafe {
            SetupDiGetClassDevsA(
                Some(&GUID_DEVINTERFACE_DISK),
                PCSTR::null(),
                None,
                DIGCF_PRESENT | DIGCF_ALLCLASSES,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("SetupDiGetClassDevsA: {e}")))?;
        let result = (|| {
            let mut index = 0u32;
            loop {
                let mut devinfo = SP_DEVINFO_DATA {
                    cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
                    ..Default::default()
                };
                match unsafe { SetupDiEnumDeviceInfo(hdevinfo, index, &mut devinfo) } {
                    Ok(()) => {}
                    Err(_) => break, // ERROR_NO_MORE_ITEMS: end of list
                }
                index += 1;
                let mut id_buf = [0u8; 512];
                let mut required = 0u32;
                if unsafe {
                    SetupDiGetDeviceInstanceIdA(
                        hdevinfo,
                        &devinfo,
                        Some(&mut id_buf),
                        Some(&mut required),
                    )
                }
                .is_err()
                {
                    continue;
                }
                let found_id = String::from_utf8_lossy(
                    &id_buf[..id_buf.iter().position(|&b| b == 0).unwrap_or(id_buf.len())],
                );
                if found_id != device_instance_id {
                    continue;
                }
                if devnode_is_disabled(devinfo.DevInst) {
                    return Err(KalabootError::NotSupported(
                        "cycle_device: device is already disabled".into(),
                    ));
                }
                set_device_state(hdevinfo, &mut devinfo, false)?;
                std::thread::sleep(std::time::Duration::from_millis(250));
                set_device_state(hdevinfo, &mut devinfo, true)?;
                if devnode_is_disabled(devinfo.DevInst) {
                    return Err(KalabootError::NotSupported(
                        "cycle_device: device did not re-enable (ERROR_DEVICE_REINITIALIZATION_NEEDED)"
                            .into(),
                    ));
                }
                return Ok(());
            }
            Err(KalabootError::NotSupported(format!(
                "cycle_device: device '{device_instance_id}' not found"
            )))
        })();
        let _ = unsafe { SetupDiDestroyDeviceInfoList(hdevinfo) };
        result
    }

    /// Last port-reset time for the 10-second throttle
    /// (Rufus `CyclePort` static `LastReset`).
    static LAST_RESET_MS: AtomicU64 = AtomicU64::new(0);

    /// Windows implementation of hub-port cycling (Rufus `CyclePort`): reset the hub port, throttled to at most once every 10 seconds.
    pub fn cycle_port_impl(hub_path: &str, port: u32) -> Result<()> {
        let now = unsafe { GetTickCount64() };
        let last = LAST_RESET_MS.load(Ordering::Relaxed);
        if !cycle_throttle_ok(now, last) {
            return Err(KalabootError::NotSupported(
                "cycle_port: a port was reset less than 10 seconds ago".into(),
            ));
        }
        let handle = open_handle(
            hub_path,
            GENERIC_WRITE.0,
            FILE_SHARE_WRITE,
            FILE_FLAG_OVERLAPPED,
        )?;
        let params = USB_CYCLE_PORT_PARAMS {
            ConnectionIndex: port,
            StatusReturned: 0,
        };
        let params_bytes = unsafe {
            std::slice::from_raw_parts(
                &params as *const USB_CYCLE_PORT_PARAMS as *const u8,
                std::mem::size_of::<USB_CYCLE_PORT_PARAMS>(),
            )
        };
        let r = ioctl(handle, IOCTL_USB_HUB_CYCLE_PORT, params_bytes, &mut []);
        let _ = unsafe { CloseHandle(handle) };
        r?;
        LAST_RESET_MS.store(now, Ordering::Relaxed);
        Ok(())
    }

    /// Windows implementation: read USB speed, VID/PID and hub port for a device via SetupAPI and its BOS descriptor.
    pub fn get_usb_properties_impl(hub_path: &str, device_id: &str) -> Result<UsbDeviceProps> {
        // `CM_Locate_DevNodeA` + `CM_DRP_ADDRESS` → hub port.
        let id_ansi = to_ansi(device_id);
        let mut dev_inst = 0u32;
        if unsafe {
            CM_Locate_DevNodeA(
                &mut dev_inst,
                PCSTR(id_ansi.as_ptr()),
                CM_LOCATE_DEVNODE_FLAGS(0),
            )
        } != CR_SUCCESS
        {
            return Err(win32_err("get_usb_properties: CM_Locate_DevNodeA"));
        }
        let mut address_len = 4u32;
        let mut address_buf = [0u8; 4];
        if unsafe {
            CM_Get_DevNode_Registry_PropertyA(
                dev_inst,
                CM_DRP_ADDRESS,
                None,
                Some(address_buf.as_mut_ptr() as *mut std::ffi::c_void),
                &mut address_len,
                0,
            )
        } != CR_SUCCESS
        {
            return Err(win32_err(
                "get_usb_properties: CM_Get_DevNode_Registry_PropertyA",
            ));
        }
        let port = u32::from_ne_bytes(address_buf);

        let handle = open_handle(
            hub_path,
            GENERIC_WRITE.0,
            FILE_SHARE_WRITE,
            FILE_FLAG_OVERLAPPED,
        )?;
        let result = (|| {
            // `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX`.
            let mut conn = USB_NODE_CONNECTION_INFORMATION_EX {
                ConnectionIndex: port,
                ..Default::default()
            };
            let conn_bytes = unsafe {
                std::slice::from_raw_parts_mut(
                    &mut conn as *mut USB_NODE_CONNECTION_INFORMATION_EX as *mut u8,
                    std::mem::size_of::<USB_NODE_CONNECTION_INFORMATION_EX>(),
                )
            };
            ioctl_in_place(
                handle,
                IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX,
                conn_bytes,
            )?;
            let mut props = UsbDeviceProps {
                vid: conn.DeviceDescriptor.idVendor,
                pid: conn.DeviceDescriptor.idProduct,
                port,
                max_speed: usb_version_to_speed(conn.DeviceDescriptor.bcdUSB),
                current_speed: usb_speed_from_connection_speed(conn.Speed),
            };

            // SuperSpeedPlus ioctl (Win11 24H2+; Rufus tries it
            // first and falls back on failure).
            let mut ssp = UsbNodeConnectionSuperspeedplusInformation {
                connection_index: port,
                length: std::mem::size_of::<UsbNodeConnectionSuperspeedplusInformation>() as u32,
                ..Default::default()
            };
            let ssp_bytes = unsafe {
                std::slice::from_raw_parts_mut(
                    &mut ssp as *mut UsbNodeConnectionSuperspeedplusInformation as *mut u8,
                    std::mem::size_of::<UsbNodeConnectionSuperspeedplusInformation>(),
                )
            };
            if ioctl_in_place(
                handle,
                IOCTL_USB_GET_NODE_CONNECTION_SUPERSPEEDPLUS_INFORMATION,
                ssp_bytes,
            )
            .is_ok()
            {
                let cur_bps = ssp_link_bps(
                    ssp.rx_superspeedplus,
                    ssp.rx_lane_count,
                    ssp.tx_superspeedplus,
                    ssp.tx_lane_count,
                );
                let cur = bps_to_usb_speed(cur_bps);
                if cur > props.current_speed {
                    props.current_speed = cur;
                }
            } else {
                // `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX_V2`.
                let mut v2 = USB_NODE_CONNECTION_INFORMATION_EX_V2 {
                    ConnectionIndex: port,
                    Length: std::mem::size_of::<USB_NODE_CONNECTION_INFORMATION_EX_V2>() as u32,
                    ..Default::default()
                };
                let v2_bytes = unsafe {
                    std::slice::from_raw_parts_mut(
                        &mut v2 as *mut USB_NODE_CONNECTION_INFORMATION_EX_V2 as *mut u8,
                        std::mem::size_of::<USB_NODE_CONNECTION_INFORMATION_EX_V2>(),
                    )
                };
                if ioctl_in_place(
                    handle,
                    IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX_V2,
                    v2_bytes,
                )
                .is_ok()
                {
                    // `SupportedUsbProtocols` is a union over the
                    // bitfield; Usb300 is bit 2.
                    let usb300 = unsafe { v2.SupportedUsbProtocols.ul } & 0x4 != 0;
                    let flags = unsafe { v2.Flags.ul };
                    let (cur, max) = usb_v2_speeds(flags, usb300);
                    if cur > props.current_speed {
                        props.current_speed = cur;
                    }
                    if max > props.max_speed {
                        props.max_speed = max;
                    }
                }
            }

            // BOS descriptor read (two passes: 5-byte header, then
            // `wTotalLength`, capped at 512 bytes) — Rufus
            // `get_max_bps`.
            let bos_bps = read_bos_max_bps(handle, port);
            if bos_bps > 0 {
                let bos_speed = bps_to_usb_speed(bos_bps);
                if bos_speed > props.max_speed {
                    props.max_speed = bos_speed;
                }
            }
            Ok(props)
        })();
        let _ = unsafe { CloseHandle(handle) };
        result
    }

    /// Read the BOS descriptor through
    /// `IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION` and return
    /// its fastest SuperSpeedPlus bit rate (0 on any failure).
    fn read_bos_max_bps(handle: HANDLE, port: u32) -> u64 {
        let read_bos = |w_length: u16| -> Option<Vec<u8>> {
            let req_size = std::mem::size_of::<USB_DESCRIPTOR_REQUEST>() + w_length as usize;
            let mut buf = vec![0u8; req_size];
            let req = unsafe { &mut *(buf.as_mut_ptr() as *mut USB_DESCRIPTOR_REQUEST) };
            req.ConnectionIndex = port;
            req.SetupPacket.bmRequest = 0x80;
            req.SetupPacket.bRequest = 0x06; // GET_DESCRIPTOR
            req.SetupPacket.wValue = 0x0f << 8; // BOS
            req.SetupPacket.wIndex = 0;
            req.SetupPacket.wLength = w_length;
            let mut out = vec![0u8; req_size];
            ioctl(
                handle,
                IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION,
                &buf,
                &mut out,
            )
            .ok()?;
            // The descriptor bytes start at the `Data` field (offset
            // 12), not after the whole struct.
            let data_off = std::mem::offset_of!(USB_DESCRIPTOR_REQUEST, Data);
            Some(out[data_off..].to_vec())
        };
        let Some(header) = read_bos(5) else {
            return 0;
        };
        if header.len() < 5 {
            return 0;
        }
        let total = u16::from_le_bytes([header[2], header[3]]) as usize;
        if total <= 5 || total > 512 {
            return 0;
        }
        let Some(bos) = read_bos(total as u16) else {
            return 0;
        };
        max_bps_from_bos(&bos)
    }

    /// Windows implementation: find the first inserted optical disc and read its ISO9660 volume label.
    pub fn get_optical_media_impl() -> Result<Option<OpticalMedia>> {
        let hdevinfo = unsafe {
            SetupDiGetClassDevsA(
                Some(&GUID_DEVINTERFACE_CDROM),
                PCSTR::null(),
                None,
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("SetupDiGetClassDevsA: {e}")))?;
        let result = (|| {
            let mut index = 0u32;
            loop {
                let mut iface = SP_DEVICE_INTERFACE_DATA {
                    cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
                    ..Default::default()
                };
                match unsafe {
                    SetupDiEnumDeviceInterfaces(
                        hdevinfo,
                        None,
                        &GUID_DEVINTERFACE_CDROM,
                        index,
                        &mut iface,
                    )
                } {
                    Ok(()) => {}
                    Err(_) => break, // ERROR_NO_MORE_ITEMS
                }
                index += 1;
                // Two-step size query, then the detail buffer.
                let mut required = 0u32;
                let _ = unsafe {
                    SetupDiGetDeviceInterfaceDetailA(
                        hdevinfo,
                        &iface,
                        None,
                        0,
                        Some(&mut required),
                        None,
                    )
                };
                if required == 0 {
                    continue;
                }
                let mut detail_buf = vec![0u8; required as usize];
                let detail = unsafe {
                    &mut *(detail_buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_A)
                };
                detail.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_A>() as u32;
                if unsafe {
                    SetupDiGetDeviceInterfaceDetailA(
                        hdevinfo,
                        &iface,
                        Some(detail),
                        required,
                        None,
                        None,
                    )
                }
                .is_err()
                {
                    continue;
                }
                let path_len = detail_buf
                    .iter()
                    .skip(std::mem::size_of::<u32>())
                    .position(|&b| b == 0)
                    .unwrap_or(detail_buf.len() - 4);
                let device_path =
                    String::from_utf8_lossy(&detail_buf[4..4 + path_len]).into_owned();
                match open_optical_media(&device_path) {
                    Ok(Some(m)) => return Ok(Some(m)),
                    Ok(None) | Err(_) => continue,
                }
            }
            Ok(None)
        })();
        let _ = unsafe { SetupDiDestroyDeviceInfoList(hdevinfo) };
        result
    }

    /// Open one CD-ROM device, read its geometry and its ISO9660
    /// label. `Ok(None)` means "no disc in this drive".
    fn open_optical_media(device_path: &str) -> Result<Option<OpticalMedia>> {
        let handle = open_handle(
            device_path,
            GENERIC_READ.0,
            FILE_SHARE_READ,
            FILE_FLAG_SEQUENTIAL_SCAN,
        )?;
        let result = (|| {
            let mut geo = DISK_GEOMETRY_EX::default();
            let geo_bytes = unsafe {
                std::slice::from_raw_parts_mut(
                    &mut geo as *mut DISK_GEOMETRY_EX as *mut u8,
                    std::mem::size_of::<DISK_GEOMETRY_EX>(),
                )
            };
            ioctl(handle, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[], geo_bytes)?;
            let device_size = geo.DiskSize as u64;
            if !optical_media_has_data(device_size) {
                return Ok(None);
            }
            // Read the ISO9660 primary volume descriptor at 0x8000.
            unsafe {
                SetFilePointerEx(
                    handle,
                    0x8000,
                    None,
                    windows::Win32::Storage::FileSystem::FILE_BEGIN,
                )
            }
            .map_err(|e| KalabootError::NotSupported(format!("SetFilePointerEx: {e}")))?;
            let mut sector = vec![0u8; 2048];
            let mut read = 0u32;
            unsafe { ReadFile(handle, Some(&mut sector), Some(&mut read), None) }
                .map_err(|e| KalabootError::NotSupported(format!("ReadFile: {e}")))?;
            if read as usize != 2048 {
                return Ok(None);
            }
            Ok(Some(OpticalMedia {
                device_path: device_path.to_string(),
                device_size,
                label: optical_label_from_sector(&sector).unwrap_or_default(),
            }))
        })();
        let _ = unsafe { CloseHandle(handle) };
        result
    }
}

#[cfg(not(windows))]
/// Non-Windows stub of the `win` module: the public functions above return `NotSupported` before any of these are called.
///
/// The `win` module exists on every platform so the public
/// functions above can name it; on non-Windows targets the
/// platform gates return `NotSupported` before any of these
/// are called.
pub mod win {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_to_speed_table() {
        assert_eq!(usb_version_to_speed(0x0100), UsbSpeed::Low1_5M);
        assert_eq!(usb_version_to_speed(0x0110), UsbSpeed::Full12M);
        assert_eq!(usb_version_to_speed(0x0200), UsbSpeed::High480M);
        assert_eq!(usb_version_to_speed(0x0201), UsbSpeed::High480M);
        assert_eq!(usb_version_to_speed(0x0210), UsbSpeed::High480M);
        assert_eq!(usb_version_to_speed(0x0300), UsbSpeed::Super5G);
        assert_eq!(usb_version_to_speed(0x0310), UsbSpeed::Super10G);
        assert_eq!(usb_version_to_speed(0x0320), UsbSpeed::Super20G);
        assert_eq!(usb_version_to_speed(0x0400), UsbSpeed::Super40G);
        assert_eq!(usb_version_to_speed(0x0410), UsbSpeed::Super80G);
        assert_eq!(usb_version_to_speed(0x9999), UsbSpeed::Unknown);
    }

    #[test]
    fn speed_bps_and_labels() {
        assert_eq!(UsbSpeed::High480M.bps(), 480_000_000);
        assert_eq!(UsbSpeed::Super5G.bps(), 5_000_000_000);
        assert_eq!(UsbSpeed::Super80G.bps(), 80_000_000_000);
        assert!(UsbSpeed::Super5G > UsbSpeed::High480M);
        assert_eq!(UsbSpeed::Super10G.label(), "USB 3.1 (10 Gbps)");
    }

    #[test]
    fn ssp_to_bps_units() {
        // mantissa 10, unit 3 (Gbps) -> 10 Gbps
        assert_eq!(ssp_to_bps((10 << 16) | (3 << 4)), 10_000_000_000);
        // mantissa 480, unit 2 (Mbps) -> 480 Mbps
        assert_eq!(ssp_to_bps((480 << 16) | (2 << 4)), 480_000_000);
        // mantissa 12, unit 1 (Kbps) -> 12 Kbps
        assert_eq!(ssp_to_bps((12 << 16) | (1 << 4)), 12_000);
        // mantissa 5, unit 0 (bps)
        assert_eq!(ssp_to_bps(5 << 16), 5);
    }

    #[test]
    fn bps_to_speed_buckets() {
        assert_eq!(bps_to_usb_speed(80_000_000_000), UsbSpeed::Super80G);
        assert_eq!(bps_to_usb_speed(40_000_000_000), UsbSpeed::Super40G);
        assert_eq!(bps_to_usb_speed(20_000_000_000), UsbSpeed::Super20G);
        assert_eq!(bps_to_usb_speed(10_000_000_000), UsbSpeed::Super10G);
        assert_eq!(bps_to_usb_speed(5_000_000_000), UsbSpeed::Super5G);
        assert_eq!(bps_to_usb_speed(4_999_999_999), UsbSpeed::Unknown);
    }

    fn bos_with_ssp(ssp_value: u32, lanes: u8) -> Vec<u8> {
        // BOS header: bLength=5, bDescriptorType=0x0F, wTotalLength, bNumDeviceCaps=1
        let mut bos = vec![5u8, 0x0f, 0, 0, 1];
        // SuperSpeedPlus capability: bLength=16, type 0x10, subtype 0x0A,
        // bmAttributes (1 SSA), wFunctionalitySupport (lanes in low nibble
        // = RX min lanes, high nibble = TX min lanes), then one SSA dword.
        bos.extend_from_slice(&[16, 0x10, 0x0a, 0, 1, 0, 0, 0, 0, lanes, 0, 0]);
        bos.extend_from_slice(&ssp_value.to_le_bytes());
        let total = bos.len() as u16;
        bos[2] = total as u8;
        bos[3] = (total >> 8) as u8;
        bos
    }

    #[test]
    fn max_bps_from_bos_parses_ssp() {
        // 10 Gbps, 1 RX lane + 1 TX lane (lanes nibble 0x11), RX direction.
        let bos = bos_with_ssp((10 << 16) | (3 << 4), 0x11);
        assert_eq!(max_bps_from_bos(&bos), 10_000_000_000);
        // TX direction (bit 0x80 set) with 2 TX lanes -> 20 Gbps.
        let bos = bos_with_ssp((10 << 16) | (3 << 4) | 0x80, 0x21);
        assert_eq!(max_bps_from_bos(&bos), 20_000_000_000);
        // Malformed / too short BOS.
        assert_eq!(max_bps_from_bos(&[]), 0);
        assert_eq!(max_bps_from_bos(&[5, 0x0e, 0, 0, 0]), 0);
        // BOS with no SSP capability.
        assert_eq!(max_bps_from_bos(&[5, 0x0f, 5, 0, 0]), 0);
    }

    #[test]
    fn is_vhd_detection() {
        assert!(is_vhd("Msft____Virtual_Disk____", false));
        assert!(is_vhd("SCSI\\DiskArsenal_________Virtual_&Ven", false));
        assert!(is_vhd("BHYVE__________SATA_DISK", false));
        assert!(!is_vhd("VMware__VMware_Virtual_S", false));
        assert!(is_vhd("VMware__VMware_Virtual_S", true));
        assert!(!is_vhd("", false));
        assert!(!is_vhd("Samsung SSD 860", false));
    }

    #[test]
    fn removal_policy() {
        assert!(is_removable_policy(REMOVAL_POLICY_EXPECT_SURPRISE_REMOVAL));
        assert!(is_removable_policy(REMOVAL_POLICY_EXPECT_ORDERLY_REMOVAL));
        assert!(!is_removable_policy(REMOVAL_POLICY_CANNOT_REMOVE));
        assert!(!is_removable_policy(0));
    }

    #[test]
    fn optical_label_parsing() {
        let mut sector = vec![0u8; 2048];
        sector[0] = 1;
        sector[1..6].copy_from_slice(b"CD001");
        sector[6] = 1;
        let label = b"MY_DISC_LABEL";
        sector[0x28..0x28 + label.len()].copy_from_slice(label);
        for b in sector
            .iter_mut()
            .skip(0x28 + label.len())
            .take(32 - label.len())
        {
            *b = b' ';
        }
        assert_eq!(
            optical_label_from_sector(&sector).as_deref(),
            Some("MY_DISC_LABEL")
        );
        // Not a PVD.
        sector[0] = 2;
        assert_eq!(optical_label_from_sector(&sector), None);
        assert_eq!(optical_label_from_sector(&[0u8; 10]), None);
    }

    #[test]
    fn optical_media_size_gate() {
        assert!(!optical_media_has_data(4096));
        assert!(!optical_media_has_data(0));
        assert!(optical_media_has_data(4097));
    }

    #[test]
    fn cycle_throttle() {
        assert!(!cycle_throttle_ok(5_000, 0));
        assert!(!cycle_throttle_ok(9_999, 0));
        assert!(cycle_throttle_ok(10_000, 0));
        assert!(cycle_throttle_ok(25_000, 15_000));
    }

    #[test]
    fn connection_speed_mapping() {
        // USB_DEVICE_SPEED (0 Low … 4 SuperSpeedPlus) → Rufus
        // `current_speed = Speed + 1`.
        assert_eq!(usb_speed_from_connection_speed(0), UsbSpeed::Low1_5M);
        assert_eq!(usb_speed_from_connection_speed(1), UsbSpeed::Full12M);
        assert_eq!(usb_speed_from_connection_speed(2), UsbSpeed::High480M);
        assert_eq!(usb_speed_from_connection_speed(3), UsbSpeed::Super5G);
        assert_eq!(usb_speed_from_connection_speed(4), UsbSpeed::Super10G);
        assert_eq!(usb_speed_from_connection_speed(9), UsbSpeed::Unknown);
    }

    #[test]
    fn ssp_link_bps_picks_fastest_direction() {
        // 10 Gbps RX × 1 lane vs 20 Gbps TX × 1 lane → 20 Gbps.
        let rx = (10u32 << 16) | (3 << 4);
        let tx = (20u32 << 16) | (3 << 4);
        assert_eq!(ssp_link_bps(rx, 0, tx, 0), 20_000_000_000);
        // 10 Gbps × 2 lanes = 20 Gbps.
        assert_eq!(ssp_link_bps(rx, 1, 0, 0), 20_000_000_000);
        assert_eq!(ssp_link_bps(0, 0, 0, 0), 0);
    }

    #[test]
    fn v2_flag_decoding() {
        // Operating at SuperSpeedPlus (bit 2) + capable (bit 3).
        assert_eq!(
            usb_v2_speeds(0x4 | 0x8, true),
            (UsbSpeed::Super10G, UsbSpeed::Super10G)
        );
        // Operating at SuperSpeed (bit 0) + capable (bit 1).
        assert_eq!(
            usb_v2_speeds(0x1 | 0x2, true),
            (UsbSpeed::Super5G, UsbSpeed::Super5G)
        );
        // Not a USB 3 device: nothing to report.
        assert_eq!(
            usb_v2_speeds(0xf, false),
            (UsbSpeed::Unknown, UsbSpeed::Unknown)
        );
    }

    /// On non-Windows targets the SetupAPI / CfgMgr / USB-hub
    /// ioctls do not exist, so the entry points report
    /// NotSupported (platform gate — the real code is the
    /// `#[cfg(windows)]` path, verified by the
    /// x86_64-pc-windows-gnu target check).
    #[cfg(not(windows))]
    #[test]
    fn windows_only_functions_are_platform_gated() {
        assert!(matches!(
            cycle_device("USBSTOR\\DISK&VEN_X"),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            cycle_port("\\\\?\\USB#HUB", 1),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            get_usb_properties("\\\\?\\USB#HUB", "USB\\VID_1234&PID_5678"),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            get_optical_media(),
            Err(KalabootError::NotSupported(_))
        ));
    }

    /// On Windows the entry points must fail cleanly (never panic)
    /// for bogus device paths / IDs — no real device is touched.
    #[cfg(windows)]
    #[test]
    fn windows_only_functions_fail_cleanly_for_bogus_devices() {
        assert!(cycle_device("BOGUS\\DEVICE\\ID").is_err());
        assert!(cycle_port("\\\\.\\BogusHub", 1).is_err());
        assert!(get_usb_properties("\\\\.\\BogusHub", "BOGUS\\ID").is_err());
        // Must not panic even on a machine with no optical drive.
        let _ = get_optical_media();
    }

    #[test]
    fn to_upper_ascii_works() {
        let mut s = "abC-123_x".to_string();
        to_upper_ascii(&mut s);
        assert_eq!(s, "ABC-123_X");
    }
}
