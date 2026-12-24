//! Virtual Disk Service (VDS) COM — 1:1 port of Rufus `drive.c` (VDS parts)
//! and `format.c` `FormatNativeVds`.
//!
//! Rufus: The Reliable USB Formatting Utility — Copyright © 2011-2025
//! Pete Batard <pete@akeo.ie>, GPLv3. This is an independent Rust
//! re-implementation of the same behaviour (not a copy of the C code);
//! see `NOTICE` for attribution.
//!
//! Covered here (Rufus names in the doc comments):
//! - service bootstrap (`IsVdsAvailable`, `RefreshLayout`, `VdsRescan`)
//! - disk lookup (`GetVdsDiskInterface` — providers → packs → disks,
//!   matched on `\\?\PhysicalDriveN`)
//! - partition delete (`DeletePartition` — `IVdsAdvancedDisk`)
//! - volume listing (`ListVdsVolumes`)
//! - volume format (`FormatNativeVds` — `IVdsVolumeMF3::FormatEx2`,
//!   `IVdsAsync` progress polling)
//! - volume mount / unmount (`IVdsVolumeMF::AddAccessPath` /
//!   `DeleteAccessPath` / `Mount` / `Dismount`) — the VDS way to mount
//!   an ESP at e.g. `S:\`
//! - logical-name lookup (`GetLogicalName` / `AltGetLogicalName` —
//!   `FindFirstVolumeW` + `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`)
//!
//! Platform notes: VDS is a Windows COM service. The real implementation
//! lives behind `#[cfg(windows)]` and makes genuine COM calls
//! (`CoCreateInstance(CLSID_VdsLoader)`, `IVdsServiceLoader::LoadService`,
//! `IVdsService::WaitForServiceReady`, …). On non-Windows targets the
//! same public functions exist but return
//! [`KalabootError::NotSupported`] — VDS does not exist there, so there
//! is nothing to call; the Windows code path is verified with
//! `cargo check --target x86_64-pc-windows-gnu`. Nothing here writes
//! to a real disk on its own: every mutating function takes an explicit
//! drive index / volume path, and callers must gate real-disk writes
//! behind [`crate::is_safe_target`].

use crate::error::{KalabootError, Result};

/// `VDS_RESCAN_REFRESH` (`drive.h`).
pub const VDS_RESCAN_REFRESH: u32 = 0x0000_0001;
/// `VDS_RESCAN_REENUMERATE` (`drive.h`).
pub const VDS_RESCAN_REENUMERATE: u32 = 0x0000_0002;

/// Format flags Rufus passes around (`FP_*`, `drive.h`).
pub const FP_FORCE: u32 = 0x0000_0001;
/// Quick format (`FP_QUICK`).
pub const FP_QUICK: u32 = 0x0000_0002;
/// NTFS compression (`FP_COMPRESSION`).
pub const FP_COMPRESSION: u32 = 0x0000_0004;
/// Duplicate metadata (`FP_DUPLICATE_METADATA`).
pub const FP_DUPLICATE_METADATA: u32 = 0x0000_0008;
/// Force large-FAT32 formatting (`FP_LARGE_FAT32`).
pub const FP_LARGE_FAT32: u32 = 0x0001_0000;
/// Skip writing the partition boot record (`FP_NO_BOOT`).
pub const FP_NO_BOOT: u32 = 0x0002_0000;
/// Create `persistence.conf` (`FP_CREATE_PERSISTENCE_CONF`).
pub const FP_CREATE_PERSISTENCE_CONF: u32 = 0x0004_0000;
/// Suppress progress output (`FP_NO_PROGRESS`).
pub const FP_NO_PROGRESS: u32 = 0x0008_0000;

/// Maximum partitions Rufus handles (`MAX_PARTITIONS`).
pub const MAX_PARTITIONS: usize = 16;

/// VDS device path for a physical drive (Rufus `GetVdsDiskInterface` /
/// `RefreshLayout` build `\\?\PhysicalDrive%lu`).
pub fn physical_drive_path(drive_index: u32) -> String {
    format!(r"\\?\PhysicalDrive{drive_index}")
}

/// Compare two volume GUID paths the way Rufus `FormatNativeVds` does
/// (`wcscmp` — exact, case-sensitive).
pub fn guid_paths_equal(a: &str, b: &str) -> bool {
    a == b
}

/// Build the `FormatEx2` options word from [`crate::format_ext::FormatFlags`]
/// (Rufus `FormatNativeVds` passes the `FP_*` flags straight through).
pub fn format_flags_to_vds_options(
    quick: bool,
    compression: bool,
    large_fat32: bool,
    no_boot: bool,
    no_progress: bool,
) -> u32 {
    let mut options = 0u32;
    if quick {
        options |= FP_QUICK;
    }
    if compression {
        options |= FP_COMPRESSION;
    }
    if large_fat32 {
        options |= FP_LARGE_FAT32;
    }
    if no_boot {
        options |= FP_NO_BOOT;
    }
    if no_progress {
        options |= FP_NO_PROGRESS;
    }
    options
}

/// Alternative logical-name lookup for volumes Windows does not
/// list (Rufus `AltGetLogicalName`): `QueryDosDevice` on
/// `Harddisk{drive}Partition{idx + 1}` returns
/// `\Device\HarddiskVolume#`; the result is prefixed with
/// `\\?\GLOBALROOT` (plus a trailing backslash when requested).
/// `partition_offsets` are the known partition offsets of the disk,
/// in order (index 0 when `partition_offset` is 0). The caller must
/// be looking at the selected drive (Rufus requires
/// `DriveIndex == SelectedDrive.DeviceNumber`).
pub fn alt_get_logical_name_parts(
    drive_index: u32,
    partition_offset: u64,
    partition_offsets: &[u64],
) -> Result<String> {
    let idx = if partition_offset == 0 {
        0usize
    } else {
        match partition_offsets.iter().position(|&o| o == partition_offset) {
            Some(i) => i,
            None => {
                return Err(KalabootError::NotSupported(format!(
                    "alt_get_logical_name: no partition at offset {partition_offset} on drive {drive_index}"
                )))
            }
        }
    };
    Ok(format!("Harddisk{drive_index}Partition{}", idx + 1))
}

/// Custom volume name for extfs formatting (Rufus
/// `GetExtPartitionName`): `\\.\PhysicalDriveN <offset> <size>`,
/// so the partition can be created and accessed on pre-1703 Windows.
pub fn ext_partition_name(drive_index: u32, partition_offset: u64, partition_size: u64) -> String {
    format!(r"\\.\PhysicalDrive{drive_index} {partition_offset} {partition_size}")
}

/// Find the volume whose starting offset matches `partition_offset`
/// (Rufus `GetLogicalName`'s final scan). `offsets` are the starting
/// offsets of the volumes found on the disk, in enumeration order.
/// Returns the index, or `None` when `partition_offset` is 0 (Rufus
/// then takes the first volume) — callers treat `None` as "index 0".
pub fn match_partition_offset(offsets: &[u64], partition_offset: u64) -> Option<usize> {
    if partition_offset == 0 {
        return None;
    }
    offsets.iter().position(|&o| o == partition_offset)
}

/// Information about one VDS volume (Rufus `ListVdsVolumes` prints
/// `VDS_VOLUME_PROP.pwszName` plus the GUID pathnames).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VdsVolumeInfo {
    /// Volume name (`VDS_VOLUME_PROP.pwszName`, e.g. `\\?\Volume{…}\`).
    pub name: String,
    /// GUID pathnames (`IVdsVolumeMF3::QueryVolumeGuidPathnames`).
    pub guid_paths: Vec<String>,
    /// Volume size in bytes (`VDS_VOLUME_PROP.ullSize`).
    pub size: u64,
}

/// One partition as reported by `IVdsAdvancedDisk::QueryPartitions`
/// (Rufus `DeletePartition` reads these to find the offset to delete).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VdsPartitionInfo {
    /// Partition number (`VDS_PARTITION_PROP.ulPartitionNumber`).
    pub number: u32,
    /// Byte offset (`VDS_PARTITION_PROP.ullOffset`).
    pub offset: u64,
    /// Size in bytes (`VDS_PARTITION_PROP.ullSize`).
    pub size: u64,
}

/// Select the partitions `DeletePartition` would delete (Rufus
/// `DeletePartition`): when `partition_offset` is 0 every partition
/// is deleted, otherwise only the one at that offset.
pub fn partitions_to_delete(
    partitions: &[VdsPartitionInfo],
    partition_offset: u64,
) -> Vec<&VdsPartitionInfo> {
    partitions
        .iter()
        .filter(|p| partition_offset == 0 || p.offset == partition_offset)
        .collect()
}

// ---------------------------------------------------------------------------
// Windows: real VDS COM
// ---------------------------------------------------------------------------

#[cfg(windows)]
/// Windows implementation: real VDS COM (`IVdsServiceLoader` / `IVdsService`).
pub mod win {
    use super::*;
    use std::ffi::c_void;
    use windows::core::Interface;
    use windows::core::{HRESULT, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, BOOL, HANDLE, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FindFirstVolumeW, FindNextVolumeW, FindVolumeClose, GetDriveTypeW,
        QueryDosDeviceW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE,
        IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS, OPEN_EXISTING,
    };
    use windows::Win32::Storage::VirtualDiskService::{
        CLSID_VdsLoader, IVdsAdvancedDisk, IVdsAsync, IVdsDisk, IVdsPack, IVdsProvider,
        IVdsService, IVdsServiceLoader, IVdsSwProvider, IVdsVolume, IVdsVolumeMF, IVdsVolumeMF3,
        VDS_DISK_PROP, VDS_PARTITION_PROP, VDS_QUERY_SOFTWARE_PROVIDERS,
        VDS_S_PROPERTIES_INCOMPLETE, VDS_VOLUME_PROP,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoInitializeSecurity, CoTaskMemFree, CLSCTX_LOCAL_SERVER,
        CLSCTX_REMOTE_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, EOAC_NONE,
        RPC_C_AUTHN_LEVEL_CONNECT, RPC_C_IMP_LEVEL_IMPERSONATE,
    };
    use windows::Win32::System::Diagnostics::Debug::{
        FormatMessageW, FORMAT_MESSAGE_FROM_SYSTEM, FORMAT_MESSAGE_IGNORE_INSERTS,
    };
    use windows::Win32::System::Ioctl::{
        DISK_EXTENT, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, VOLUME_DISK_EXTENTS,
    };
    use windows::Win32::System::SystemInformation::GetTickCount64;
    use windows::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOVABLE};
    use windows::Win32::System::IO::DeviceIoControl;

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn pwstr_to_string(p: PWSTR) -> String {
        if p.is_null() {
            return String::new();
        }
        unsafe {
            let mut len = 0usize;
            while *p.0.add(len) != 0 {
                len += 1;
            }
            String::from_utf16_lossy(std::slice::from_raw_parts(p.0, len))
        }
    }

    /// `HRESULT` → message (Rufus `VdsErrorString` /
    /// `WindowsErrorString` — `FormatMessageW`).
    pub fn vds_error_string(hr: HRESULT) -> String {
        unsafe {
            let mut buf = vec![0u16; 512];
            let len = FormatMessageW(
                FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS,
                None,
                hr.0 as u32,
                0,
                PWSTR(buf.as_mut_ptr()),
                buf.len() as u32,
                None,
            );
            if len == 0 {
                format!("HRESULT 0x{:08X}", hr.0 as u32)
            } else {
                let s = String::from_utf16_lossy(&buf[..len as usize]);
                format!("{} (HRESULT 0x{:08X})", s.trim(), hr.0 as u32)
            }
        }
    }

    fn hr_err(context: &str, e: windows::core::Error) -> KalabootError {
        KalabootError::NotSupported(format!("{context}: {}", vds_error_string(e.code())))
    }

    /// Initialise COM the way Rufus does before every VDS call
    /// (`CoInitializeEx(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)`
    /// + `CoInitializeSecurity(RPC_C_AUTHN_LEVEL_CONNECT,
    /// RPC_C_IMP_LEVEL_IMPERSONATE)`). Errors are ignored, like Rufus'
    /// `IGNORE_RETVAL`.
    pub fn com_init() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
            let _ = CoInitializeSecurity(
                None,
                -1,
                None,
                None,
                RPC_C_AUTHN_LEVEL_CONNECT,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                None,
                EOAC_NONE,
                None,
            );
        }
    }

    /// Load the VDS service (Rufus `IsVdsAvailable` / `RefreshLayout` /
    /// `GetVdsDiskInterface` bootstrap): `CoCreateInstance(CLSID_VdsLoader)`
    /// → `IVdsServiceLoader::LoadService("")` → wait until ready.
    /// The caller owns the returned service (COM refcounting drops it).
    pub fn load_vds_service() -> Result<IVdsService> {
        com_init();
        let loader: IVdsServiceLoader = unsafe {
            CoCreateInstance(
                &CLSID_VdsLoader,
                None,
                CLSCTX_LOCAL_SERVER | CLSCTX_REMOTE_SERVER,
            )
        }
        .map_err(|e| hr_err("Could not create VDS Loader Instance", e))?;
        let empty = to_wide("");
        let service = unsafe { loader.LoadService(PCWSTR(empty.as_ptr())) }
            .map_err(|e| hr_err("Could not load VDS Service", e))?;
        unsafe { service.WaitForServiceReady() }
            .map_err(|e| hr_err("VDS Service is not ready", e))?;
        Ok(service)
    }

    /// Check whether VDS is available (Rufus `IsVdsAvailable`): load
    /// the service and release it again. Returns `false` on the Store
    /// version of the app (`LoadService` → `E_ACCESSDENIED`) and on
    /// any other failure.
    pub fn is_vds_available() -> bool {
        match load_vds_service() {
            Ok(service) => {
                drop(service);
                true
            }
            Err(_) => false,
        }
    }

    /// Refresh the drive layout through VDS (Rufus `RefreshLayout`):
    /// `CleanupObsoleteMountPoints`, `Refresh`, `Reenumerate`.
    pub fn refresh_layout() -> Result<()> {
        let service = load_vds_service()?;
        let r = (|| {
            unsafe { service.CleanupObsoleteMountPoints() }
                .map_err(|e| hr_err("Could not clean up VDS mountpoints", e))?;
            unsafe { service.Refresh() }.map_err(|e| hr_err("Could not refresh VDS layout", e))?;
            unsafe { service.Reenumerate() }
                .map_err(|e| hr_err("Could not refresh VDS layout", e))?;
            Ok(())
        })();
        r
    }

    /// Force a VDS rescan (Rufus `VdsRescan`): `Refresh` and/or
    /// `Reenumerate` per `rescan_type` (`VDS_RESCAN_REFRESH` /
    /// `VDS_RESCAN_REENUMERATE`), then sleep `sleep_ms` (0 = no sleep).
    pub fn vds_rescan(rescan_type: u32, sleep_ms: u64) -> Result<()> {
        let service = load_vds_service()?;
        let mut ok = true;
        if rescan_type & VDS_RESCAN_REFRESH != 0 {
            if let Err(e) = unsafe { service.Refresh() } {
                let _ = hr_err("VDS Refresh failed", e);
                ok = false;
            }
        }
        if rescan_type & VDS_RESCAN_REENUMERATE != 0 {
            if let Err(e) = unsafe { service.Reenumerate() } {
                let _ = hr_err("VDS Re-enumeration failed", e);
                ok = false;
            }
        }
        if sleep_ms != 0 {
            std::thread::sleep(std::time::Duration::from_millis(sleep_ms));
        }
        if ok {
            Ok(())
        } else {
            Err(KalabootError::NotSupported(
                "vds_rescan: VDS Refresh / Re-enumeration failed".into(),
            ))
        }
    }

    /// Enumerate one `IEnumVdsObject` into `IUnknown`s (Rufus
    /// `IEnumVdsObject_Next` loop).
    fn enum_vds_objects(
        e: &windows::Win32::Storage::VirtualDiskService::IEnumVdsObject,
    ) -> Vec<windows::core::IUnknown> {
        let mut out = Vec::new();
        loop {
            let mut buf: [Option<windows::core::IUnknown>; 1] = [None];
            let mut fetched = 0u32;
            match unsafe { e.Next(&mut buf, &mut fetched) } {
                Ok(()) if fetched == 1 => {
                    if let Some(unk) = buf[0].take() {
                        out.push(unk);
                    }
                }
                _ => break,
            }
        }
        out
    }

    /// Instantiate a VDS disk interface for a physical drive (Rufus
    /// `GetVdsDiskInterface`): walk software providers → packs →
    /// disks, match `VDS_DISK_PROP.pwszName` against
    /// `\\?\PhysicalDriveN` (case-insensitive, like Rufus'
    /// `_wcsicmp`), and `QueryInterface` for `T`.
    pub fn get_vds_disk_interface<T: Interface>(drive_index: u32) -> Result<T> {
        let service = load_vds_service()?;
        let physical = physical_drive_path(drive_index);
        let result = (|| {
            let providers =
                unsafe { service.QueryProviders(VDS_QUERY_SOFTWARE_PROVIDERS.0 as u32) }
                    .map_err(|e| hr_err("Could not query VDS Service Providers", e))?;
            for provider_unk in enum_vds_objects(&providers) {
                let provider = match provider_unk.cast::<IVdsProvider>() {
                    Ok(p) => p,
                    Err(e) => return Err(hr_err("Could not get VDS Provider", e)),
                };
                let sw_provider = match provider.cast::<IVdsSwProvider>() {
                    Ok(p) => p,
                    Err(e) => return Err(hr_err("Could not get VDS Software Provider", e)),
                };
                let packs = match unsafe { sw_provider.QueryPacks() } {
                    Ok(p) => p,
                    Err(e) => return Err(hr_err("Could not get VDS Software Provider Packs", e)),
                };
                for pack_unk in enum_vds_objects(&packs) {
                    let pack = match pack_unk.cast::<IVdsPack>() {
                        Ok(p) => p,
                        Err(e) => {
                            return Err(hr_err("Could not query VDS Software Provider Pack", e))
                        }
                    };
                    let disks = match unsafe { pack.QueryDisks() } {
                        Ok(d) => d,
                        Err(e) => return Err(hr_err("Could not query VDS disks", e)),
                    };
                    for disk_unk in enum_vds_objects(&disks) {
                        let disk = match disk_unk.cast::<IVdsDisk>() {
                            Ok(d) => d,
                            Err(e) => return Err(hr_err("Could not query VDS Disk Interface", e)),
                        };
                        let mut prop = VDS_DISK_PROP::default();
                        let hr = unsafe { disk.GetProperties(&mut prop) };
                        match hr {
                            Ok(()) => {}
                            Err(e) if e.code() == VDS_S_PROPERTIES_INCOMPLETE => {}
                            Err(e) => return Err(hr_err("Could not query VDS Disk Properties", e)),
                        }
                        let name = pwstr_to_string(prop.pwszName);
                        unsafe { CoTaskMemFree(Some(prop.pwszName.0 as *const c_void)) };
                        if !name.eq_ignore_ascii_case(&physical) {
                            continue;
                        }
                        return disk.cast::<T>().map_err(|e| {
                            hr_err("Could not access the requested Disk interface", e)
                        });
                    }
                }
            }
            Err(KalabootError::NotSupported(format!(
                "get_vds_disk_interface: disk {drive_index} not found in VDS"
            )))
        })();
        result
    }

    /// Query the partitions of a disk (Rufus `DeletePartition`'s
    /// `IVdsAdvancedDisk_QueryPartitions`).
    pub fn query_partitions(drive_index: u32) -> Result<Vec<VdsPartitionInfo>> {
        let advanced: IVdsAdvancedDisk = get_vds_disk_interface(drive_index)?;
        let mut array: *mut VDS_PARTITION_PROP = std::ptr::null_mut();
        let mut count: i32 = 0;
        unsafe { advanced.QueryPartitions(&mut array, &mut count) }
            .map_err(|e| hr_err("Could not query VDS partitions", e))?;
        let mut out = Vec::new();
        if !array.is_null() && count > 0 {
            let slice = unsafe { std::slice::from_raw_parts(array, count as usize) };
            for p in slice {
                out.push(VdsPartitionInfo {
                    number: p.ulPartitionNumber,
                    offset: p.ullOffset,
                    size: p.ullSize,
                });
            }
            unsafe { CoTaskMemFree(Some(array as *const c_void)) };
        }
        Ok(out)
    }

    /// Delete one partition at `partition_offset`, or all partitions
    /// when the offset is 0 (Rufus `DeletePartition`):
    /// `IVdsAdvancedDisk::DeletePartition(offset, TRUE, TRUE)` for
    /// each match. When the disk cannot be found at first, a VDS
    /// rescan is forced and the lookup retried once, like Rufus.
    pub fn delete_partition(drive_index: u32, partition_offset: u64) -> Result<()> {
        let partitions = match query_partitions(drive_index) {
            Ok(p) => p,
            Err(_) => {
                // Windows may have "lost" the disk — force a rescan and retry once.
                let _ = vds_rescan(VDS_RESCAN_REFRESH | VDS_RESCAN_REENUMERATE, 1000);
                query_partitions(drive_index)?
            }
        };
        let to_delete = partitions_to_delete(&partitions, partition_offset);
        if to_delete.is_empty() {
            return Ok(());
        }
        let advanced: IVdsAdvancedDisk = get_vds_disk_interface(drive_index)?;
        for p in to_delete {
            unsafe { advanced.DeletePartition(p.offset, BOOL::from(true), BOOL::from(true)) }
                .map_err(|e| hr_err("Could not delete partition", e))?;
        }
        Ok(())
    }

    /// List every volume VDS knows about (Rufus `ListVdsVolumes`):
    /// providers → packs → volumes, with properties and GUID paths.
    pub fn list_vds_volumes() -> Result<Vec<VdsVolumeInfo>> {
        let service = load_vds_service()?;
        let mut out = Vec::new();
        let result = (|| {
            let providers =
                unsafe { service.QueryProviders(VDS_QUERY_SOFTWARE_PROVIDERS.0 as u32) }
                    .map_err(|e| hr_err("Could not query VDS Service Providers", e))?;
            for provider_unk in enum_vds_objects(&providers) {
                let provider = provider_unk
                    .cast::<IVdsProvider>()
                    .map_err(|e| hr_err("Could not get VDS Provider", e))?;
                let sw_provider = provider
                    .cast::<IVdsSwProvider>()
                    .map_err(|e| hr_err("Could not get VDS Software Provider", e))?;
                let packs = unsafe { sw_provider.QueryPacks() }
                    .map_err(|e| hr_err("Could not get VDS Software Provider Packs", e))?;
                for pack_unk in enum_vds_objects(&packs) {
                    let pack = pack_unk
                        .cast::<IVdsPack>()
                        .map_err(|e| hr_err("Could not query VDS Software Provider Pack", e))?;
                    let volumes = unsafe { pack.QueryVolumes() }
                        .map_err(|e| hr_err("Could not query VDS volumes", e))?;
                    for volume_unk in enum_vds_objects(&volumes) {
                        let volume = volume_unk
                            .cast::<IVdsVolume>()
                            .map_err(|e| hr_err("Could not query VDS Volume Interface", e))?;
                        let mut prop = VDS_VOLUME_PROP::default();
                        let hr = unsafe { volume.GetProperties(&mut prop) };
                        match hr {
                            Ok(()) => {}
                            Err(e) if e.code() == VDS_S_PROPERTIES_INCOMPLETE => {}
                            Err(e) => {
                                return Err(hr_err("Could not query VDS Volume Properties", e))
                            }
                        }
                        let name = pwstr_to_string(prop.pwszName);
                        let size = prop.ullSize;
                        unsafe { CoTaskMemFree(Some(prop.pwszName.0 as *const c_void)) };
                        let mf3 = match volume.cast::<IVdsVolumeMF3>() {
                            Ok(m) => m,
                            Err(e) => {
                                return Err(hr_err("Could not query VDS VolumeMF3 Interface", e))
                            }
                        };
                        let mut path_array: *mut PWSTR = std::ptr::null_mut();
                        let mut n_paths: u32 = 0;
                        unsafe { mf3.QueryVolumeGuidPathnames(&mut path_array, &mut n_paths) }
                            .map_err(|e| hr_err("Could not query VDS VolumeGuidPathnames", e))?;
                        let mut guid_paths = Vec::new();
                        if !path_array.is_null() && n_paths > 0 {
                            let slice =
                                unsafe { std::slice::from_raw_parts(path_array, n_paths as usize) };
                            for p in slice {
                                guid_paths.push(pwstr_to_string(*p));
                                unsafe { CoTaskMemFree(Some(p.0 as *const c_void)) };
                            }
                            unsafe { CoTaskMemFree(Some(path_array as *const c_void)) };
                        }
                        out.push(VdsVolumeInfo {
                            name,
                            guid_paths,
                            size,
                        });
                    }
                }
            }
            Ok(())
        })();
        result.map(|()| out)
    }

    /// Format a volume through VDS (Rufus `FormatNativeVds`):
    /// walk providers/packs/volumes, match the volume by its GUID
    /// pathname, then `IVdsVolumeMF3::FormatEx2` and poll
    /// `IVdsAsync::QueryStatus` every 500 ms. `on_progress` receives
    /// the percent (0–100) and returns `false` to cancel (Rufus
    /// `CHECK_FOR_USER_CANCEL` → `IVdsAsync::Cancel`).
    #[allow(clippy::too_many_arguments)]
    pub fn format_volume_vds(
        volume_guid_path: &str,
        fs_name: &str,
        fs_version: u16,
        cluster_size: u32,
        label: &str,
        options: u32,
        on_progress: &mut dyn FnMut(u32) -> bool,
    ) -> Result<()> {
        com_init();
        let service = load_vds_service()?;
        let cluster_size = if cluster_size < 0x200 {
            0 // 0 is FormatEx's value for default (also what UDF needs)
        } else {
            cluster_size
        };
        let fs_w = to_wide(fs_name);
        let label_w = to_wide(label);
        let result = (|| {
            let providers =
                unsafe { service.QueryProviders(VDS_QUERY_SOFTWARE_PROVIDERS.0 as u32) }
                    .map_err(|e| hr_err("Could not query VDS Service Providers", e))?;
            for provider_unk in enum_vds_objects(&providers) {
                if !on_progress(0) {
                    return Err(KalabootError::Cancelled);
                }
                let provider = provider_unk
                    .cast::<IVdsProvider>()
                    .map_err(|e| hr_err("Could not get VDS Provider", e))?;
                let sw_provider = provider
                    .cast::<IVdsSwProvider>()
                    .map_err(|e| hr_err("Could not get VDS Software Provider", e))?;
                let packs = unsafe { sw_provider.QueryPacks() }
                    .map_err(|e| hr_err("Could not get VDS Software Provider Packs", e))?;
                for pack_unk in enum_vds_objects(&packs) {
                    let pack = pack_unk
                        .cast::<IVdsPack>()
                        .map_err(|e| hr_err("Could not query VDS Software Provider Pack", e))?;
                    let volumes = unsafe { pack.QueryVolumes() }
                        .map_err(|e| hr_err("Could not query VDS volumes", e))?;
                    for volume_unk in enum_vds_objects(&volumes) {
                        let volume = volume_unk
                            .cast::<IVdsVolume>()
                            .map_err(|e| hr_err("Could not query VDS Volume Interface", e))?;
                        let mut prop = VDS_VOLUME_PROP::default();
                        let hr = unsafe { volume.GetProperties(&mut prop) };
                        match hr {
                            Ok(()) => {}
                            Err(e) if e.code() == VDS_S_PROPERTIES_INCOMPLETE => {}
                            Err(_) => continue,
                        }
                        unsafe { CoTaskMemFree(Some(prop.pwszName.0 as *const c_void)) };
                        let mf3 = match volume.cast::<IVdsVolumeMF3>() {
                            Ok(m) => m,
                            Err(_) => continue,
                        };
                        let mut path_array: *mut PWSTR = std::ptr::null_mut();
                        let mut n_paths: u32 = 0;
                        if unsafe { mf3.QueryVolumeGuidPathnames(&mut path_array, &mut n_paths) }
                            .is_err()
                        {
                            continue;
                        }
                        let mut matched = false;
                        if !path_array.is_null() && n_paths > 0 {
                            let slice =
                                unsafe { std::slice::from_raw_parts(path_array, n_paths as usize) };
                            for p in slice {
                                if guid_paths_equal(volume_guid_path, &pwstr_to_string(*p)) {
                                    matched = true;
                                }
                                unsafe { CoTaskMemFree(Some(p.0 as *const c_void)) };
                            }
                            unsafe { CoTaskMemFree(Some(path_array as *const c_void)) };
                        }
                        if !matched {
                            continue;
                        }
                        let async_op: IVdsAsync = unsafe {
                            mf3.FormatEx2(
                                PCWSTR(fs_w.as_ptr()),
                                fs_version,
                                cluster_size,
                                PCWSTR(label_w.as_ptr()),
                                options,
                            )
                        }
                        .map_err(|e| hr_err("Could not format drive", e))?;
                        // Poll the async operation (Rufus: QueryStatus
                        // every 500 ms; VDS_E_OPERATION_PENDING = keep going).
                        loop {
                            let mut hr2 = HRESULT(0);
                            let mut percent = 0u32;
                            unsafe { async_op.QueryStatus(&mut hr2, &mut percent) }
                                .map_err(|e| hr_err("Could not query VDS format status", e))?;
                            if !on_progress(percent.min(100)) {
                                let _ = unsafe { async_op.Cancel() };
                                return Err(KalabootError::Cancelled);
                            }
                            if hr2.0 == 0 {
                                return Ok(());
                            }
                            if hr2 != windows::Win32::Storage::VirtualDiskService::VDS_E_OPERATION_PENDING
                            {
                                return Err(KalabootError::NotSupported(format!(
                                    "format_volume_vds: {}",
                                    vds_error_string(hr2)
                                )));
                            }
                            std::thread::sleep(std::time::Duration::from_millis(500));
                        }
                    }
                }
            }
            Err(KalabootError::NotSupported(format!(
                "format_volume_vds: no VDS volume with GUID path '{volume_guid_path}'"
            )))
        })();
        result
    }

    /// Mount a volume at a path through VDS (Rufus' VDS mount path;
    /// `IVdsVolumeMF::AddAccessPath`). `mount_point` is e.g. `S:\`
    /// (with trailing backslash) for an ESP.
    pub fn mount_volume_vds(volume_guid_path: &str, mount_point: &str) -> Result<()> {
        let service = load_vds_service()?;
        let result = (|| {
            let providers =
                unsafe { service.QueryProviders(VDS_QUERY_SOFTWARE_PROVIDERS.0 as u32) }
                    .map_err(|e| hr_err("Could not query VDS Service Providers", e))?;
            for provider_unk in enum_vds_objects(&providers) {
                let provider = provider_unk
                    .cast::<IVdsProvider>()
                    .map_err(|e| hr_err("Could not get VDS Provider", e))?;
                let sw_provider = provider
                    .cast::<IVdsSwProvider>()
                    .map_err(|e| hr_err("Could not get VDS Software Provider", e))?;
                let packs = unsafe { sw_provider.QueryPacks() }
                    .map_err(|e| hr_err("Could not get VDS Software Provider Packs", e))?;
                for pack_unk in enum_vds_objects(&packs) {
                    let pack = pack_unk
                        .cast::<IVdsPack>()
                        .map_err(|e| hr_err("Could not query VDS Software Provider Pack", e))?;
                    let volumes = unsafe { pack.QueryVolumes() }
                        .map_err(|e| hr_err("Could not query VDS volumes", e))?;
                    for volume_unk in enum_vds_objects(&volumes) {
                        let volume = volume_unk
                            .cast::<IVdsVolume>()
                            .map_err(|e| hr_err("Could not query VDS Volume Interface", e))?;
                        let mf3 = match volume.cast::<IVdsVolumeMF3>() {
                            Ok(m) => m,
                            Err(_) => continue,
                        };
                        let mut guid_array: *mut PWSTR = std::ptr::null_mut();
                        let mut n_guid: u32 = 0;
                        if unsafe { mf3.QueryVolumeGuidPathnames(&mut guid_array, &mut n_guid) }
                            .is_err()
                        {
                            continue;
                        }
                        let mut matched = false;
                        if !guid_array.is_null() && n_guid > 0 {
                            let slice =
                                unsafe { std::slice::from_raw_parts(guid_array, n_guid as usize) };
                            for p in slice {
                                if guid_paths_equal(volume_guid_path, &pwstr_to_string(*p)) {
                                    matched = true;
                                }
                                unsafe { CoTaskMemFree(Some(p.0 as *const c_void)) };
                            }
                            unsafe { CoTaskMemFree(Some(guid_array as *const c_void)) };
                        }
                        if !matched {
                            continue;
                        }
                        let mf = volume
                            .cast::<IVdsVolumeMF>()
                            .map_err(|e| hr_err("Could not query VDS VolumeMF Interface", e))?;
                        let mp_w = to_wide(mount_point);
                        unsafe { mf.AddAccessPath(PCWSTR(mp_w.as_ptr())) }
                            .map_err(|e| hr_err("Could not mount volume", e))?;
                        return Ok(());
                    }
                }
            }
            Err(KalabootError::NotSupported(format!(
                "mount_volume_vds: no VDS volume with GUID path '{volume_guid_path}'"
            )))
        })();
        result
    }

    /// Unmount a volume access path through VDS
    /// (`IVdsVolumeMF::DeleteAccessPath`, `force` = Rufus' `bForce`).
    pub fn unmount_volume_vds(
        volume_guid_path: &str,
        mount_point: &str,
        force: bool,
    ) -> Result<()> {
        let service = load_vds_service()?;
        let result = (|| {
            let providers =
                unsafe { service.QueryProviders(VDS_QUERY_SOFTWARE_PROVIDERS.0 as u32) }
                    .map_err(|e| hr_err("Could not query VDS Service Providers", e))?;
            for provider_unk in enum_vds_objects(&providers) {
                let provider = provider_unk
                    .cast::<IVdsProvider>()
                    .map_err(|e| hr_err("Could not get VDS Provider", e))?;
                let sw_provider = provider
                    .cast::<IVdsSwProvider>()
                    .map_err(|e| hr_err("Could not get VDS Software Provider", e))?;
                let packs = unsafe { sw_provider.QueryPacks() }
                    .map_err(|e| hr_err("Could not get VDS Software Provider Packs", e))?;
                for pack_unk in enum_vds_objects(&packs) {
                    let pack = pack_unk
                        .cast::<IVdsPack>()
                        .map_err(|e| hr_err("Could not query VDS Software Provider Pack", e))?;
                    let volumes = unsafe { pack.QueryVolumes() }
                        .map_err(|e| hr_err("Could not query VDS volumes", e))?;
                    for volume_unk in enum_vds_objects(&volumes) {
                        let volume = volume_unk
                            .cast::<IVdsVolume>()
                            .map_err(|e| hr_err("Could not query VDS Volume Interface", e))?;
                        let mf3 = match volume.cast::<IVdsVolumeMF3>() {
                            Ok(m) => m,
                            Err(_) => continue,
                        };
                        let mut guid_array: *mut PWSTR = std::ptr::null_mut();
                        let mut n_guid: u32 = 0;
                        if unsafe { mf3.QueryVolumeGuidPathnames(&mut guid_array, &mut n_guid) }
                            .is_err()
                        {
                            continue;
                        }
                        let mut matched = false;
                        if !guid_array.is_null() && n_guid > 0 {
                            let slice =
                                unsafe { std::slice::from_raw_parts(guid_array, n_guid as usize) };
                            for p in slice {
                                if guid_paths_equal(volume_guid_path, &pwstr_to_string(*p)) {
                                    matched = true;
                                }
                                unsafe { CoTaskMemFree(Some(p.0 as *const c_void)) };
                            }
                            unsafe { CoTaskMemFree(Some(guid_array as *const c_void)) };
                        }
                        if !matched {
                            continue;
                        }
                        let mf = volume
                            .cast::<IVdsVolumeMF>()
                            .map_err(|e| hr_err("Could not query VDS VolumeMF Interface", e))?;
                        let mp_w = to_wide(mount_point);
                        unsafe { mf.DeleteAccessPath(PCWSTR(mp_w.as_ptr()), BOOL::from(force)) }
                            .map_err(|e| hr_err("Could not unmount volume", e))?;
                        return Ok(());
                    }
                }
            }
            Err(KalabootError::NotSupported(format!(
                "unmount_volume_vds: no VDS volume with GUID path '{volume_guid_path}'"
            )))
        })();
        result
    }

    /// Mount the ESP of a disk through VDS (Rufus `ToggleEsp` mount
    /// side, via `GetLogicalName` + `IVdsVolumeMF::AddAccessPath`).
    pub fn mount_esp_vds(drive_index: u32, partition_offset: u64, mount_point: &str) -> Result<()> {
        let volume = get_logical_name(drive_index, partition_offset, true)?;
        mount_volume_vds(&volume, mount_point)
    }

    /// Unmount the ESP of a disk through VDS.
    pub fn unmount_esp_vds(
        drive_index: u32,
        partition_offset: u64,
        mount_point: &str,
    ) -> Result<()> {
        let volume = get_logical_name(drive_index, partition_offset, true)?;
        unmount_volume_vds(&volume, mount_point, true)
    }

    /// Look up the volume GUID path for a partition (Rufus
    /// `GetLogicalName`): enumerate `FindFirstVolumeW` /
    /// `FindNextVolumeW`, keep removable/fixed volumes whose single
    /// disk extent is on this disk, then match `partition_offset`
    /// (0 = first volume on the disk). `keep_trailing_backslash`
    /// keeps the trailing `\` Rufus sometimes needs.
    pub fn get_logical_name(
        drive_index: u32,
        partition_offset: u64,
        keep_trailing_backslash: bool,
    ) -> Result<String> {
        let mut found_names: Vec<String> = Vec::new();
        let mut found_offsets: Vec<u64> = Vec::new();
        let mut volume_name = vec![0u16; 260];
        let handle = unsafe { FindFirstVolumeW(&mut volume_name) }
            .map_err(|e| hr_err("Could not access first GUID volume", e))?;
        if handle == INVALID_HANDLE_VALUE {
            return Err(KalabootError::NotSupported(
                "get_logical_name: FindFirstVolumeW returned an invalid handle".into(),
            ));
        }
        loop {
            let len = volume_name
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(volume_name.len());
            let name = String::from_utf16_lossy(&volume_name[..len]);
            // Sanity checks (Rufus): `\\?\` prefix, trailing backslash.
            if name.len() > 4 && name.starts_with(r"\\?\") && name.ends_with('\\') {
                let drive_type = unsafe { GetDriveTypeW(PCWSTR(volume_name.as_ptr())) };
                if drive_type == DRIVE_REMOVABLE || drive_type == DRIVE_FIXED {
                    // QueryDosDevice: skip CD-ROM / floppy volumes.
                    let mut path = vec![0u16; 260];
                    let target = name[4..name.len() - 1].to_string();
                    let target_w = to_wide(&target);
                    let path_len =
                        unsafe { QueryDosDeviceW(PCWSTR(target_w.as_ptr()), Some(&mut path)) };
                    let path_str = if path_len > 0 {
                        String::from_utf16_lossy(&path[..(path_len as usize).saturating_sub(1)])
                    } else {
                        String::new()
                    };
                    if !path_str.starts_with(r"\Device\CdRom")
                        && !path_str.starts_with(r"\Device\Floppy")
                    {
                        let open_name = name[..name.len() - 1].to_string();
                        let open_w = to_wide(&open_name);
                        if let Ok(h) = unsafe {
                            CreateFileW(
                                PCWSTR(open_w.as_ptr()),
                                windows::Win32::Foundation::GENERIC_READ.0,
                                FILE_SHARE_READ | FILE_SHARE_WRITE,
                                None,
                                OPEN_EXISTING,
                                FILE_ATTRIBUTE_NORMAL,
                                None,
                            )
                        } {
                            if h != INVALID_HANDLE_VALUE {
                                // VOLUME_DISK_EXTENTS with room for
                                // MAX_PARTITIONS extents (Rufus
                                // VOLUME_DISK_EXTENTS_REDEF).
                                let buf_size = std::mem::size_of::<VOLUME_DISK_EXTENTS>()
                                    + (MAX_PARTITIONS - 1) * std::mem::size_of::<DISK_EXTENT>();
                                let mut buf = vec![0u8; buf_size];
                                let mut returned = 0u32;
                                let ok = unsafe {
                                    DeviceIoControl(
                                        h,
                                        IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
                                        None,
                                        0,
                                        Some(buf.as_mut_ptr() as *mut c_void),
                                        buf.len() as u32,
                                        Some(&mut returned),
                                        None,
                                    )
                                }
                                .is_ok();
                                if ok
                                    && returned as usize
                                        >= std::mem::size_of::<VOLUME_DISK_EXTENTS>()
                                {
                                    let extents =
                                        unsafe { &*(buf.as_ptr() as *const VOLUME_DISK_EXTENTS) };
                                    let n = extents.NumberOfDiskExtents as usize;
                                    if n == 1 {
                                        // More than one extent means RAID —
                                        // Rufus stays well away from it.
                                        let first = &extents.Extents[0];
                                        if first.DiskNumber == drive_index {
                                            found_offsets.push(first.StartingOffset as u64);
                                            found_names.push(name.clone());
                                        }
                                    }
                                }
                                unsafe { CloseHandle(h) }.ok();
                            }
                        }
                    }
                }
            }
            volume_name.fill(0);
            match unsafe { FindNextVolumeW(handle, &mut volume_name) } {
                Ok(()) => continue,
                Err(_) => break,
            }
        }
        let _ = unsafe { FindVolumeClose(handle) };
        if found_names.is_empty() {
            return Err(KalabootError::NotSupported(format!(
                "get_logical_name: no volume found on drive {drive_index}"
            )));
        }
        let idx = match_partition_offset(&found_offsets, partition_offset).unwrap_or(0);
        if idx >= found_names.len() {
            return Err(KalabootError::NotSupported(format!(
                "get_logical_name: no volume at offset {partition_offset} on drive {drive_index}"
            )));
        }
        let mut ret = found_names[idx].clone();
        if !keep_trailing_backslash && ret.ends_with('\\') {
            ret.pop();
        }
        Ok(ret)
    }

    /// Alternative logical-name lookup for volumes Windows does not
    /// list (Rufus `AltGetLogicalName`): `QueryDosDevice` on
    /// `Harddisk{drive}Partition{idx + 1}` returns the
    /// `\Device\HarddiskVolume#` path; the result is
    /// `\\?\GLOBALROOT` + that path (plus a trailing backslash when
    /// requested). `partition_offsets` are the known partition
    /// offsets of the disk, in order (index 0 when
    /// `partition_offset` is 0).
    pub fn alt_get_logical_name(
        drive_index: u32,
        partition_offset: u64,
        partition_offsets: &[u64],
        keep_trailing_backslash: bool,
    ) -> Result<String> {
        let device = alt_get_logical_name_parts(drive_index, partition_offset, partition_offsets)?;
        let dev_w = to_wide(&device);
        let mut path = vec![0u16; 260];
        let len = unsafe { QueryDosDeviceW(PCWSTR(dev_w.as_ptr()), Some(&mut path)) };
        if len == 0 {
            return Err(KalabootError::NotSupported(format!(
                "alt_get_logical_name: could not find a DOS volume name for '{device}'"
            )));
        }
        let mut ret = format!(
            r"\\?\GLOBALROOT{}",
            String::from_utf16_lossy(&path[..(len as usize).saturating_sub(1)])
        );
        if ret.len() < 20 {
            return Err(KalabootError::NotSupported(format!(
                "alt_get_logical_name: DOS volume name for '{device}' is too short"
            )));
        }
        if keep_trailing_backslash {
            ret.push('\\');
        }
        Ok(ret)
    }

    /// Tick count in milliseconds (Rufus `GetTickCount64`, used by
    /// the `CyclePort` 10-second throttle).
    pub fn tick_count_ms() -> u64 {
        unsafe { GetTickCount64() }
    }

    /// Geometry of a volume (Rufus `GetOpticalMedia` /
    /// `GetDriveSize`): `IOCTL_DISK_GET_DRIVE_GEOMETRY_EX` → disk
    /// size in bytes.
    pub fn volume_disk_size(handle: HANDLE) -> Result<u64> {
        let mut buf = vec![0u8; 256];
        let mut returned = 0u32;
        unsafe {
            DeviceIoControl(
                handle,
                IOCTL_DISK_GET_DRIVE_GEOMETRY_EX,
                None,
                0,
                Some(buf.as_mut_ptr() as *mut c_void),
                buf.len() as u32,
                Some(&mut returned),
                None,
            )
        }
        .map_err(|e| hr_err("Could not get drive geometry", e))?;
        if (returned as usize)
            < std::mem::size_of::<windows::Win32::System::Ioctl::DISK_GEOMETRY_EX>()
        {
            return Err(KalabootError::NotSupported(
                "volume_disk_size: short geometry reply".into(),
            ));
        }
        let geo =
            unsafe { &*(buf.as_ptr() as *const windows::Win32::System::Ioctl::DISK_GEOMETRY_EX) };
        Ok(geo.DiskSize as u64)
    }
}

// ---------------------------------------------------------------------------
// Non-Windows: VDS does not exist here — platform gate, not a stub.
// The real implementation is the `#[cfg(windows)]` module above and is
// verified with `cargo check --target x86_64-pc-windows-gnu`.
// ---------------------------------------------------------------------------

#[cfg(not(windows))]
/// Non-Windows stub: VDS COM is Windows-only; every operation returns `NotSupported`.
pub mod win {
    use super::*;

    const MSG: &str = "VDS COM is Windows-only (IVdsServiceLoader / IVdsService)";

    /// Platform gate (Windows: `CoCreateInstance(CLSID_VdsLoader)`).
    pub fn is_vds_available() -> bool {
        false
    }
    /// Platform gate (Windows: `IVdsService::Refresh`/`Reenumerate`).
    pub fn refresh_layout() -> Result<()> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `IVdsService::Refresh`/`Reenumerate`).
    pub fn vds_rescan(_rescan_type: u32, _sleep_ms: u64) -> Result<()> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `IVdsAdvancedDisk::QueryPartitions`).
    pub fn query_partitions(_drive_index: u32) -> Result<Vec<VdsPartitionInfo>> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `IVdsAdvancedDisk::DeletePartition`).
    pub fn delete_partition(_drive_index: u32, _partition_offset: u64) -> Result<()> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: VDS provider/pack/volume enumeration).
    pub fn list_vds_volumes() -> Result<Vec<VdsVolumeInfo>> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `IVdsVolumeMF3::FormatEx2`).
    pub fn format_volume_vds(
        _volume_guid_path: &str,
        _fs_name: &str,
        _fs_version: u16,
        _cluster_size: u32,
        _label: &str,
        _options: u32,
        _on_progress: &mut dyn FnMut(u32) -> bool,
    ) -> Result<()> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `IVdsVolumeMF::AddAccessPath`).
    pub fn mount_volume_vds(_volume_guid_path: &str, _mount_point: &str) -> Result<()> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `IVdsVolumeMF::DeleteAccessPath`).
    pub fn unmount_volume_vds(
        _volume_guid_path: &str,
        _mount_point: &str,
        _force: bool,
    ) -> Result<()> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `GetLogicalName` + `AddAccessPath`).
    pub fn mount_esp_vds(
        _drive_index: u32,
        _partition_offset: u64,
        _mount_point: &str,
    ) -> Result<()> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `GetLogicalName` + `DeleteAccessPath`).
    pub fn unmount_esp_vds(
        _drive_index: u32,
        _partition_offset: u64,
        _mount_point: &str,
    ) -> Result<()> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `FindFirstVolumeW` + disk extents).
    pub fn get_logical_name(
        _drive_index: u32,
        _partition_offset: u64,
        _keep_trailing_backslash: bool,
    ) -> Result<String> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
    /// Platform gate (Windows: `QueryDosDeviceW` on HarddiskVolume#).
    pub fn alt_get_logical_name(
        _drive_index: u32,
        _partition_offset: u64,
        _partition_offsets: &[u64],
        _keep_trailing_backslash: bool,
    ) -> Result<String> {
        Err(KalabootError::NotSupported(MSG.into()))
    }
}

/// Convenience re-exports so callers do not need the `win` module path.
pub use win::{
    delete_partition, format_volume_vds, get_logical_name, is_vds_available, list_vds_volumes,
    mount_esp_vds, mount_volume_vds, query_partitions, refresh_layout, unmount_esp_vds,
    unmount_volume_vds, vds_rescan,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_drive_path_format() {
        assert_eq!(physical_drive_path(0), r"\\?\PhysicalDrive0");
        assert_eq!(physical_drive_path(2), r"\\?\PhysicalDrive2");
    }

    #[test]
    fn guid_path_compare_is_exact() {
        assert!(guid_paths_equal(
            r"\\?\Volume{12345678-1234-1234-1234-123456789012}\",
            r"\\?\Volume{12345678-1234-1234-1234-123456789012}\"
        ));
        assert!(!guid_paths_equal(
            r"\\?\Volume{AAAAAAAA-1234-1234-1234-123456789012}\",
            r"\\?\Volume{aaaaaaaa-1234-1234-1234-123456789012}\"
        ));
    }

    #[test]
    fn vds_format_options_bits() {
        assert_eq!(
            format_flags_to_vds_options(true, false, false, false, false),
            FP_QUICK
        );
        assert_eq!(
            format_flags_to_vds_options(true, true, true, true, true),
            FP_QUICK | FP_COMPRESSION | FP_LARGE_FAT32 | FP_NO_BOOT | FP_NO_PROGRESS
        );
        assert_eq!(
            format_flags_to_vds_options(false, false, false, false, false),
            0
        );
    }

    #[test]
    fn partition_offset_match() {
        let offsets = [1024 * 1024, 2 * 1024 * 1024];
        assert_eq!(match_partition_offset(&offsets, 2 * 1024 * 1024), Some(1));
        assert_eq!(match_partition_offset(&offsets, 3 * 1024 * 1024), None);
        // Offset 0 means "first volume" — caller maps None to index 0.
        assert_eq!(match_partition_offset(&offsets, 0), None);
    }

    #[test]
    fn partitions_to_delete_selection() {
        let parts = vec![
            VdsPartitionInfo {
                number: 1,
                offset: 1024 * 1024,
                size: 1024 * 1024,
            },
            VdsPartitionInfo {
                number: 2,
                offset: 2 * 1024 * 1024,
                size: 1024 * 1024,
            },
        ];
        assert_eq!(partitions_to_delete(&parts, 0).len(), 2);
        let one = partitions_to_delete(&parts, 2 * 1024 * 1024);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].number, 2);
        assert!(partitions_to_delete(&parts, 9 * 1024 * 1024).is_empty());
    }

    #[test]
    fn alt_logical_name_parts() {
        assert_eq!(
            alt_get_logical_name_parts(2, 0, &[1024 * 1024]).unwrap(),
            "Harddisk2Partition1"
        );
        assert_eq!(
            alt_get_logical_name_parts(2, 2 * 1024 * 1024, &[1024 * 1024, 2 * 1024 * 1024])
                .unwrap(),
            "Harddisk2Partition2"
        );
        assert!(alt_get_logical_name_parts(2, 9 * 1024 * 1024, &[1024 * 1024]).is_err());
    }

    #[test]
    fn ext_partition_name_format() {
        assert_eq!(
            ext_partition_name(2, 1024 * 1024, 8 * 1024 * 1024 * 1024),
            r"\\.\PhysicalDrive2 1048576 8589934592"
        );
    }

    #[test]
    fn rescan_flag_values() {
        assert_eq!(VDS_RESCAN_REFRESH, 1);
        assert_eq!(VDS_RESCAN_REENUMERATE, 2);
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_vds_is_unavailable() {
        // VDS is a Windows COM service: on Linux the platform gate
        // reports unavailable / NotSupported, and the real code path
        // is verified by the x86_64-pc-windows-gnu target check.
        assert!(!is_vds_available());
        assert!(matches!(
            delete_partition(0, 0),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            refresh_layout(),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            get_logical_name(0, 0, true),
            Err(KalabootError::NotSupported(_))
        ));
    }

    #[cfg(windows)]
    #[test]
    fn windows_vds_service_loads_or_reports() {
        // On real Windows this exercises the genuine COM bootstrap
        // (CoCreateInstance + LoadService + WaitForServiceReady).
        // It must not panic; availability depends on the machine
        // (Store builds deny VDS), so either outcome is accepted.
        let _ = is_vds_available();
    }
}
