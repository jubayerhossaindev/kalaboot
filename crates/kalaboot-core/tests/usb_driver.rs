//! Integration tests for the USB driver layer (`dev_ext` — 1:1 port of
//! Rufus `dev.c`: `CycleDevice`, `CyclePort`, `GetUSBProperties`).
//!
//! No real hardware is touched and no driver is installed: every test
//! runs against synthetic data (fake device-instance IDs, hub paths,
//! USB descriptors, BOS blobs, ISO9660 sectors) or against the
//! platform gate, which must report `NotSupported` on non-Windows
//! targets. The real Windows code path lives behind
//! `#[cfg(windows)]` in `dev_ext::win` and is verified by the
//! `x86_64-pc-windows-gnu` target check, not by running it here.

use kalaboot_core::dev_ext::{
    bps_to_usb_speed, cycle_device, cycle_port, cycle_throttle_ok, get_optical_media,
    get_usb_properties, is_vhd, max_bps_from_bos, optical_label_from_sector,
    optical_media_has_data, ssp_link_bps, ssp_to_bps, usb_speed_from_connection_speed,
    usb_v2_speeds, usb_version_to_speed, UsbDeviceProps, UsbSpeed,
};
use kalaboot_core::KalabootError;

// ---------------------------------------------------------------------
// Helpers: parsing synthetic Windows device paths / instance IDs.
// Rufus works with strings like
//   `USB\VID_0781&PID_5591\4C530001100000000000` (device-instance ID)
//   `\\?\USB#VID_0781&PID_5591#4C530001100000000000#{...}` (hub path)
// There is no dedicated parser in `dev_ext` (it passes the strings
// straight to SetupAPI/CfgMgr), so these tests pin down the exact
// shape callers must be able to extract: VID, PID and the hub port.
// ---------------------------------------------------------------------

/// Extract `(vid, pid)` from a `VID_XXXX&PID_XXXX` fragment.
/// Returns `None` when the fragment is absent or malformed.
fn parse_vid_pid(s: &str) -> Option<(u16, u16)> {
    let upper = s.to_ascii_uppercase();
    let vid_at = upper.find("VID_")?;
    let pid_at = upper.find("PID_")?;
    let vid = u16::from_str_radix(upper.get(vid_at + 4..vid_at + 8)?, 16).ok()?;
    let pid = u16::from_str_radix(upper.get(pid_at + 4..pid_at + 8)?, 16).ok()?;
    Some((vid, pid))
}

/// Extract the hub port number from a `CM_DRP_ADDRESS`-style decimal
/// suffix, e.g. the trailing `&3` of a location path
/// `PCIROOT(0)#PCI(1400)#USBROOT(0)#USB(3)`.
fn parse_hub_port(location_path: &str) -> Option<u32> {
    let inner = location_path.rsplit("USB(").next()?;
    let digits: String = inner.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

// ---------------------------------------------------------------------
// 1. Error mapping: unsupported operations on non-Windows targets.
// ---------------------------------------------------------------------

/// On non-Windows targets the SetupAPI / CfgMgr / USB-hub ioctls do
/// not exist, so every entry point must fail with `NotSupported` —
/// never with a panic, an `Io` error, or a silent `Ok`. The message
/// must name the Windows API that is missing, so a caller (and the
/// log) can tell "platform lacks this" apart from "device failed".
#[cfg(not(windows))]
#[test]
fn unsupported_operations_map_to_not_supported() {
    let err = cycle_device(r"USBSTOR\DISK&VEN_SANDISK&PROD_CRUZER").unwrap_err();
    assert!(
        matches!(err, KalabootError::NotSupported(_)),
        "cycle_device must be NotSupported, got: {err}"
    );
    assert!(
        err.to_string().contains("SetupAPI"),
        "cycle_device error must name SetupAPI, got: {err}"
    );

    let err = cycle_port(r"\\?\USB#VID_0781&PID_5591#ROOT_HUB", 2).unwrap_err();
    assert!(matches!(err, KalabootError::NotSupported(_)));
    assert!(
        err.to_string().contains("IOCTL_USB_HUB_CYCLE_PORT"),
        "cycle_port error must name the hub ioctl, got: {err}"
    );

    let err = get_usb_properties(
        r"\\?\USB#VID_0781&PID_5591#ROOT_HUB",
        r"USB\VID_0781&PID_5591\4C530001100000000000",
    )
    .unwrap_err();
    assert!(matches!(err, KalabootError::NotSupported(_)));
    assert!(
        err.to_string().contains("CfgMgr") || err.to_string().contains("USB"),
        "get_usb_properties error must name CfgMgr/USB, got: {err}"
    );

    let err = get_optical_media().unwrap_err();
    assert!(matches!(err, KalabootError::NotSupported(_)));
    assert!(
        err.to_string().contains("GUID_DEVINTERFACE_CDROM"),
        "get_optical_media error must name the CDROM interface, got: {err}"
    );
}

/// `NotSupported` must render with the `not supported: ` prefix so
/// logs and the UI can recognise it (error catalogue KB-E20 style).
#[test]
fn not_supported_error_display() {
    let err = KalabootError::NotSupported("cycle_device: test".to_string());
    assert_eq!(err.to_string(), "not supported: cycle_device: test");
}

/// On Windows the same calls with bogus paths must still fail
/// cleanly (no panic, no real device touched) — the SetupAPI lookup
/// simply finds nothing. This is the Windows counterpart of the
/// platform-gate test above.
#[cfg(windows)]
#[test]
fn bogus_devices_fail_cleanly_on_windows() {
    assert!(cycle_device(r"BOGUS\DEVICE\ID").is_err());
    assert!(cycle_port(r"\\.\BogusHub", 1).is_err());
    assert!(get_usb_properties(r"\\.\BogusHub", r"BOGUS\ID").is_err());
    // Must not panic even on a machine with no optical drive.
    let _ = get_optical_media();
}

// ---------------------------------------------------------------------
// 2. Device-path parsing from synthetic data.
// ---------------------------------------------------------------------

#[test]
fn device_instance_id_vid_pid_parsing() {
    // Real-world shape: USBSTOR / USB instance IDs from Rufus logs.
    assert_eq!(
        parse_vid_pid(r"USB\VID_0781&PID_5591\4C530001100000000000"),
        Some((0x0781, 0x5591))
    );
    assert_eq!(
        parse_vid_pid(r"USBSTOR\DISK&VEN_SANDISK&PROD_CRUZER&REV_1.00\4C530001100000000000&0"),
        None,
        "a USBSTOR ID carries no VID/PID fragment"
    );
    assert_eq!(
        parse_vid_pid(
            r"\\?\USB#VID_0951&PID_1666#0013729B7B9BB1E0#{a5dcbf10-6530-11d2-901f-00c04fb951ed}"
        ),
        Some((0x0951, 0x1666))
    );
    // Lower-case hex must still parse (SetupAPI returns upper-case,
    // but callers must not depend on it).
    assert_eq!(
        parse_vid_pid(r"usb\vid_0781&pid_5591\abc"),
        Some((0x0781, 0x5591))
    );
    // Malformed fragments must not parse.
    assert_eq!(parse_vid_pid(r"USB\VID_ZZZZ&PID_5591\X"), None);
    assert_eq!(parse_vid_pid(r"USB\VID_0781\X"), None);
    assert_eq!(parse_vid_pid(""), None);
}

#[test]
fn hub_location_path_port_parsing() {
    assert_eq!(
        parse_hub_port(r"PCIROOT(0)#PCI(1400)#USBROOT(0)#USB(3)"),
        Some(3)
    );
    assert_eq!(
        parse_hub_port(r"PCIROOT(0)#PCI(1400)#USBROOT(0)#USB(12)"),
        Some(12)
    );
    assert_eq!(parse_hub_port(r"PCIROOT(0)#PCI(1400)"), None);
    assert_eq!(parse_hub_port(""), None);
}

#[test]
fn hardware_id_from_synthetic_instance_id_is_vhd_checked() {
    // A VHD-backed device's hardware ID (Rufus `IsVHD`) extracted
    // from a synthetic instance ID must be recognised; a real USB
    // stick's ID must not be.
    assert!(is_vhd(
        r"SCSI\DISK&VEN_MSFT&PROD_VIRTUAL_DISK\Msft____Virtual_Disk____",
        false
    ));
    assert!(!is_vhd(
        r"USBSTOR\DISK&VEN_SANDISK&PROD_CRUZER&REV_1.00\4C530001100000000000&0",
        false
    ));
    // VMware entry stays off unless the cheat-mode flag is set.
    assert!(!is_vhd("VMware__VMware_Virtual_S", false));
    assert!(is_vhd("VMware__VMware_Virtual_S", true));
}

// ---------------------------------------------------------------------
// 3. USB property parsing from synthetic data.
// ---------------------------------------------------------------------

/// Build a synthetic 18-byte USB device descriptor (as returned by
/// `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX`) and check the
/// VID/PID + `bcdUSB` speed mapping Rufus uses in
/// `GetUSBProperties`.
#[test]
fn device_descriptor_parsing_from_synthetic_bytes() {
    // bcdUSB @ offset 2, idVendor @ 8, idProduct @ 10.
    fn descriptor(bcd_usb: u16, vid: u16, pid: u16) -> [u8; 18] {
        let mut d = [0u8; 18];
        d[0] = 18; // bLength
        d[1] = 1; // bDescriptorType = DEVICE
        d[2..4].copy_from_slice(&bcd_usb.to_le_bytes());
        d[8..10].copy_from_slice(&vid.to_le_bytes());
        d[10..12].copy_from_slice(&pid.to_le_bytes());
        d
    }

    let d = descriptor(0x0320, 0x0781, 0x5591);
    let vid = u16::from_le_bytes([d[8], d[9]]);
    let pid = u16::from_le_bytes([d[10], d[11]]);
    let bcd = u16::from_le_bytes([d[2], d[3]]);
    assert_eq!((vid, pid), (0x0781, 0x5591));
    assert_eq!(usb_version_to_speed(bcd), UsbSpeed::Super20G);

    let props = UsbDeviceProps {
        vid,
        pid,
        port: 3,
        max_speed: usb_version_to_speed(bcd),
        current_speed: usb_speed_from_connection_speed(2), // High
    };
    assert_eq!(props.vid, 0x0781);
    assert_eq!(props.pid, 0x5591);
    assert_eq!(props.port, 3);
    assert_eq!(props.max_speed, UsbSpeed::Super20G);
    assert_eq!(props.current_speed, UsbSpeed::High480M);

    // A USB 2.0 stick reports bcdUSB 0x0200 → High 480 Mbps max.
    let d2 = descriptor(0x0200, 0x0951, 0x1666);
    let bcd2 = u16::from_le_bytes([d2[2], d2[3]]);
    assert_eq!(usb_version_to_speed(bcd2), UsbSpeed::High480M);
    // Unknown bcdUSB (e.g. a future revision) degrades to Unknown,
    // it must never panic or invent a speed.
    assert_eq!(usb_version_to_speed(0x0500), UsbSpeed::Unknown);
}

/// Synthetic BOS descriptor with a SuperSpeedPlus capability, as
/// read back by `IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION` —
/// the `get_max_bps` path of `GetUSBProperties`.
#[test]
fn bos_property_parsing_from_synthetic_bytes() {
    // BOS header (5 bytes) + SSP capability (16 bytes, 1 SSA dword).
    let mut bos = vec![5u8, 0x0f, 21, 0, 1];
    bos.extend_from_slice(&[
        16, 0x10, 0x0a, 0, // bLength, type, subtype, reserved
        1, 0, 0, 0, // bmAttributes: 1 SSA
        0, 0x11, 0, 0, // wFunctionalitySupport: RX 1 lane, TX 1 lane
    ]);
    // SSA: 10 Gbps, RX direction (bit 0x80 clear).
    bos.extend_from_slice(&((10u32 << 16) | (3 << 4)).to_le_bytes());
    assert_eq!(max_bps_from_bos(&bos), 10_000_000_000);
    assert_eq!(bps_to_usb_speed(max_bps_from_bos(&bos)), UsbSpeed::Super10G);

    // TX direction with 2 TX lanes → 20 Gbps.
    // SSA dword starts at offset 17 (bit 0x80 = TX direction, low
    // byte); lane nibbles live at offset 14 (capability byte 9).
    let mut bos_tx = bos.clone();
    bos_tx[17] |= 0x80; // SSA direction bit
    bos_tx[14] = 0x21; // RX 1 lane, TX 2 lanes
    assert_eq!(max_bps_from_bos(&bos_tx), 20_000_000_000);

    // Truncated / wrong-type BOS must yield 0, not a bogus speed.
    assert_eq!(max_bps_from_bos(&[]), 0);
    assert_eq!(max_bps_from_bos(&[5, 0x0e, 0, 0, 0]), 0);
}

/// Synthetic SuperSpeedPlus ioctl result
/// (`MY_USB_NODE_CONNECTION_SUPERSPEEDPLUS_INFORMATION`): the RX/TX
/// sublink speeds and lane counts Rufus feeds to `ssp_link_bps`.
#[test]
fn superspeedplus_property_parsing_from_synthetic_values() {
    // 10 Gbps RX × 1 lane vs 20 Gbps TX × 1 lane → 20 Gbps wins.
    let rx = (10u32 << 16) | (3 << 4);
    let tx = (20u32 << 16) | (3 << 4);
    assert_eq!(ssp_to_bps(rx), 10_000_000_000);
    assert_eq!(ssp_link_bps(rx, 0, tx, 0), 20_000_000_000);
    assert_eq!(
        bps_to_usb_speed(ssp_link_bps(rx, 0, tx, 0)),
        UsbSpeed::Super20G
    );
    // 10 Gbps × 2 lanes = 20 Gbps (lane count is stored as count-1).
    assert_eq!(ssp_link_bps(rx, 1, 0, 0), 20_000_000_000);
    // No SSP data at all → 0, and the caller keeps the EX speed.
    assert_eq!(ssp_link_bps(0, 0, 0, 0), 0);
}

/// Synthetic `USB_NODE_CONNECTION_INFORMATION_EX_V2` fallback:
/// `Flags` bitfield + `SupportedUsbProtocols.Usb300`.
#[test]
fn v2_fallback_property_parsing_from_synthetic_flags() {
    // Operating at SSP (bit 2) + SSP-capable (bit 3), USB 3 present.
    assert_eq!(
        usb_v2_speeds(0x4 | 0x8, true),
        (UsbSpeed::Super10G, UsbSpeed::Super10G)
    );
    // Operating at SuperSpeed (bit 0) + capable (bit 1).
    assert_eq!(
        usb_v2_speeds(0x1 | 0x2, true),
        (UsbSpeed::Super5G, UsbSpeed::Super5G)
    );
    // USB 2 device (Usb300 clear): flags are meaningless → Unknown.
    assert_eq!(
        usb_v2_speeds(0xf, false),
        (UsbSpeed::Unknown, UsbSpeed::Unknown)
    );
    // Capable of SuperSpeed but operating slower: max > current.
    assert_eq!(
        usb_v2_speeds(0x2, true),
        (UsbSpeed::Unknown, UsbSpeed::Super5G)
    );
}

/// Synthetic `USB_NODE_CONNECTION_INFORMATION_EX.Speed`
/// (`USB_DEVICE_SPEED` 0–4) → current speed, as Rufus computes
/// `current_speed = Speed + 1` in its own enum.
#[test]
fn connection_speed_property_parsing() {
    assert_eq!(usb_speed_from_connection_speed(0), UsbSpeed::Low1_5M);
    assert_eq!(usb_speed_from_connection_speed(1), UsbSpeed::Full12M);
    assert_eq!(usb_speed_from_connection_speed(2), UsbSpeed::High480M);
    assert_eq!(usb_speed_from_connection_speed(3), UsbSpeed::Super5G);
    assert_eq!(usb_speed_from_connection_speed(4), UsbSpeed::Super10G);
    assert_eq!(usb_speed_from_connection_speed(255), UsbSpeed::Unknown);
}

// ---------------------------------------------------------------------
// 4. Optical-media label parsing + CyclePort throttle (synthetic).
// ---------------------------------------------------------------------

/// Synthetic ISO9660 primary volume descriptor sector (2048 bytes,
/// as read at offset 0x8000 by `GetOpticalMedia`).
#[test]
fn optical_label_parsing_from_synthetic_sector() {
    let mut sector = vec![0u8; 2048];
    sector[0] = 1; // PVD type
    sector[1..6].copy_from_slice(b"CD001");
    sector[6] = 1; // version
    let label = b"KALABOOT_WIN11";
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
        Some("KALABOOT_WIN11")
    );
    // Wrong descriptor type (e.g. boot record, type 0) → None.
    sector[0] = 0;
    assert_eq!(optical_label_from_sector(&sector), None);
    // Short buffer → None.
    assert_eq!(optical_label_from_sector(&[0u8; 10]), None);
    // Size gate: Rufus skips media with DiskSize <= 4096.
    assert!(!optical_media_has_data(4096));
    assert!(optical_media_has_data(700 * 1024 * 1024));
}

/// `CyclePort` refuses a second reset within 10 s of the previous
/// one (`GetTickCount64` milliseconds, synthetic clock values).
#[test]
fn cycle_port_throttle_from_synthetic_clock() {
    assert!(!cycle_throttle_ok(5_000, 0));
    assert!(!cycle_throttle_ok(9_999, 0));
    assert!(cycle_throttle_ok(10_000, 0));
    assert!(cycle_throttle_ok(25_000, 15_000));
    // Wraparound-safe in practice: a later `now` always passes.
    assert!(cycle_throttle_ok(u64::MAX, u64::MAX - 10_000));
}
