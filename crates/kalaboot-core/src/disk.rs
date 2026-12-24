//! Disk detection and safety gating.
//!
//! FR-02 / FR-03 / FR-04 (PRD §5.1): list removable USB disks with name,
//! size, serial and drive letter; the system disk is never a safe target.
//!
//! Safety (risk R7): [`is_safe_target`] is the single gate — a disk is a
//! safe write target only when it is removable **and** not the system disk.
//! Every write path in this crate refuses anything else.

use std::path::PathBuf;

/// One physical disk as seen by the OS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disk {
    /// OS disk number (Windows `PhysicalDriveN`; Linux: enumeration order).
    pub index: u32,
    /// OS device name, e.g. `sdb` (Linux) or `PhysicalDrive1` (Windows).
    /// A leading `/` means the name is already an absolute device/file
    /// path — used only by tests (temp-file targets), never in production.
    pub name: String,
    /// Total size in bytes (0 when the OS would not report it).
    pub size_bytes: u64,
    /// Device serial number as reported by the OS (may be empty).
    pub serial: String,
    /// `true` when the OS reports the device as removable media.
    pub removable: bool,
    /// `true` when the running OS lives on this disk.
    pub is_system: bool,
    /// Assigned drive letter, if any (Windows only; `None` on Linux).
    pub drive_letter: Option<char>,
    /// Bus type as reported by the OS: `USB`, `SATA`, `NVMe`, `MMC`, ...
    pub bus_type: String,
}

/// The single safety gate for every write in KalaBoot.
///
/// `false` when the disk is the system disk **or** not removable.
/// A disk that merely fails to report its serial/size is still gated by
/// these two checks — unknown devices are never treated as safe.
pub fn is_safe_target(disk: &Disk) -> bool {
    !disk.is_system && disk.removable
}

/// List all physical disks the OS reports.
///
/// On Linux the system/root disk is included in the list (so the UI can
/// show *why* it is blocked) but [`is_safe_target`] is `false` for it —
/// it must never be written to. Callers must still check
/// [`is_safe_target`] before any write; [`crate::write_dd`] enforces it.
pub fn list_disks() -> Vec<Disk> {
    imp::list_disks()
}

/// Resolve the OS device path for a disk (e.g. `/dev/sdb`,
/// `\\.\PhysicalDrive1`). A name that is an absolute path on the
/// current platform is used verbatim: this is the test hook that lets
/// unit tests point a [`Disk`] at a temp file instead of a real
/// device. Production disk names are never absolute paths
/// (`sdb`, `PhysicalDrive1`).
pub(crate) fn device_path(disk: &Disk) -> PathBuf {
    if std::path::Path::new(&disk.name).is_absolute() {
        return PathBuf::from(&disk.name);
    }
    imp::device_path(disk)
}

#[cfg(unix)]
mod imp {
    use super::Disk;
    use std::fs;
    use std::path::{Path, PathBuf};

    pub fn device_path(disk: &Disk) -> PathBuf {
        PathBuf::from(format!("/dev/{}", disk.name))
    }

    pub fn list_disks() -> Vec<Disk> {
        let mut disks = Vec::new();
        let sys_block = Path::new("/sys/block");
        if let Ok(entries) = fs::read_dir(sys_block) {
            let mut names: Vec<String> = entries
                .flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .collect();
            names.sort();
            let system_disk = system_disk_name();
            for (i, name) in names.iter().enumerate() {
                if skip_device(name) {
                    continue;
                }
                let base = sys_block.join(name);
                let size_bytes = read_size(&base)
                    .unwrap_or_else(|| size_from_proc_partitions(name).unwrap_or(0));
                let removable = read_trim(&base.join("removable")).as_deref() == Some("1");
                let serial = read_trim(&base.join("device/serial")).unwrap_or_default();
                let bus_type = bus_type(&base, name);
                disks.push(Disk {
                    index: i as u32,
                    name: name.clone(),
                    size_bytes,
                    serial,
                    removable,
                    is_system: system_disk.as_deref() == Some(name.as_str()),
                    drive_letter: None,
                    bus_type,
                });
            }
        }
        // Fallback: no /sys/block (containers, minimal systems) — use
        // /proc/partitions, whole disks only.
        if disks.is_empty() {
            if let Ok(text) = fs::read_to_string("/proc/partitions") {
                let system_disk = system_disk_name();
                for (i, line) in text.lines().enumerate() {
                    let cols: Vec<&str> = line.split_whitespace().collect();
                    if cols.len() != 4 {
                        continue;
                    }
                    let name = cols[3];
                    if skip_device(name) || is_partition_name(name) {
                        continue;
                    }
                    let blocks: u64 = cols[2].parse().unwrap_or(0);
                    disks.push(Disk {
                        index: i as u32,
                        name: name.to_string(),
                        size_bytes: blocks * 1024,
                        serial: String::new(),
                        removable: false,
                        is_system: system_disk.as_deref() == Some(name),
                        drive_letter: None,
                        bus_type: "Unknown".to_string(),
                    });
                }
            }
        }
        disks
    }

    /// Devices that are never write targets: loop/ram devices, device-mapper
    /// nodes, optical drives, network/rbd block devices.
    fn skip_device(name: &str) -> bool {
        name.starts_with("loop")
            || name.starts_with("ram")
            || name.starts_with("dm-")
            || name.starts_with("zram")
            || name.starts_with("sr")
            || name.starts_with("nbd")
            || name.starts_with("rbd")
    }

    /// Heuristic: in /proc/partitions a partition name has a trailing
    /// digit (sda1) or `pN` suffix (nvme0n1p2, mmcblk0p1).
    fn is_partition_name(name: &str) -> bool {
        if name.starts_with("nvme") || name.starts_with("mmcblk") {
            name.rsplit('p')
                .next()
                .is_some_and(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
                && name.contains('p')
        } else {
            name.chars().last().is_some_and(|c| c.is_ascii_digit())
        }
    }

    fn read_trim(path: &Path) -> Option<String> {
        fs::read_to_string(path).ok().map(|s| s.trim().to_string())
    }

    fn read_size(base: &Path) -> Option<u64> {
        // /sys/block/<dev>/size is the size in 512-byte sectors.
        let sectors: u64 = read_trim(&base.join("size"))?.parse().ok()?;
        Some(sectors.saturating_mul(512))
    }

    fn size_from_proc_partitions(name: &str) -> Option<u64> {
        let text = fs::read_to_string("/proc/partitions").ok()?;
        for line in text.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() == 4 && cols[3] == name {
                let blocks: u64 = cols[2].parse().ok()?;
                return Some(blocks * 1024);
            }
        }
        None
    }

    fn bus_type(base: &Path, name: &str) -> String {
        if let Ok(target) = fs::read_link(base) {
            let t = target.to_string_lossy();
            if t.contains("/usb") {
                return "USB".to_string();
            }
            if t.contains("nvme") {
                return "NVMe".to_string();
            }
            if t.contains("mmc") {
                return "MMC".to_string();
            }
            if t.contains("ata") || t.contains("scsi") {
                return "SATA".to_string();
            }
        }
        if name.starts_with("nvme") {
            "NVMe".to_string()
        } else if name.starts_with("mmcblk") {
            "MMC".to_string()
        } else if name.starts_with("sd") || name.starts_with("hd") || name.starts_with("vd") {
            "SATA".to_string()
        } else {
            "Unknown".to_string()
        }
    }

    /// Find the whole-disk name that hosts the root filesystem (`/`).
    /// Returns e.g. `Some("sda")` for `/dev/sda2`, `Some("nvme0n1")`
    /// for `/dev/nvme0n1p2`. Best effort — `None` when it cannot be
    /// determined (then no disk is marked system by this path).
    fn system_disk_name() -> Option<String> {
        let mounts = fs::read_to_string("/proc/mounts").ok()?;
        for line in mounts.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 2 && cols[1] == "/" {
                // Only return when the source resolves to a disk; an
                // unresolvable source (e.g. overlayfs in a container/VM)
                // must fall through to the cmdline fallback below instead
                // of wrongly reporting "no system disk".
                if let Some(disk) = disk_name_of_source(cols[0]) {
                    return Some(disk);
                }
            }
        }
        // Fallback: root= on the kernel command line.
        let cmdline = fs::read_to_string("/proc/cmdline").ok()?;
        for part in cmdline.split_whitespace() {
            if let Some(root) = part.strip_prefix("root=") {
                return disk_name_of_source(root);
            }
        }
        None
    }

    fn disk_name_of_source(source: &str) -> Option<String> {
        // UUID=/LABEL= — resolve through /dev/disk/by-uuid etc.
        let dev_path: PathBuf = if let Some(uuid) = source.strip_prefix("UUID=") {
            let link = Path::new("/dev/disk").join("by-uuid").join(uuid);
            fs::canonicalize(link).ok()?
        } else if let Some(label) = source.strip_prefix("LABEL=") {
            let link = Path::new("/dev/disk").join("by-label").join(label);
            fs::canonicalize(link).ok()?
        } else {
            let rest = source.strip_prefix("/dev/")?;
            PathBuf::from(format!("/dev/{rest}"))
        };
        let base = dev_path.file_name()?.to_string_lossy().into_owned();
        // /dev/mapper/* or dm-N: find the underlying disk via slaves.
        if base.starts_with("dm-") || source.starts_with("/dev/mapper/") {
            let dm = if base.starts_with("dm-") {
                base.clone()
            } else {
                // Resolve the mapper name to its dm-N node.
                let sys = Path::new("/sys/block").join(&base);
                let link = fs::read_link(sys).ok()?;
                link.file_name()?.to_string_lossy().into_owned()
            };
            let slaves = Path::new("/sys/block").join(&dm).join("slaves");
            if let Ok(entries) = fs::read_dir(&slaves) {
                for e in entries.flatten() {
                    if let Ok(n) = e.file_name().into_string() {
                        // A slave may itself be a partition; strip suffix.
                        if let Some(d) = strip_partition_suffix(&n) {
                            return Some(d);
                        }
                    }
                }
            }
            return None;
        }
        strip_partition_suffix(&base)
    }

    /// `sda2` -> `sda`, `nvme0n1p2` -> `nvme0n1`, `mmcblk0p1` -> `mmcblk0`.
    fn strip_partition_suffix(name: &str) -> Option<String> {
        if name.starts_with("nvme") || name.starts_with("mmcblk") {
            let (disk, part) = name.rsplit_once('p')?;
            if !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()) && !disk.is_empty() {
                return Some(disk.to_string());
            }
            return Some(name.to_string());
        }
        let stripped = name.trim_end_matches(|c: char| c.is_ascii_digit());
        if stripped.is_empty() {
            None
        } else {
            Some(stripped.to_string())
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::Disk;
    use std::path::PathBuf;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
        OPEN_EXISTING,
    };
    use windows::Win32::System::Ioctl::{
        PropertyStandardQuery, StorageDeviceProperty, DISK_GEOMETRY_EX,
        IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_STORAGE_QUERY_PROPERTY, STORAGE_PROPERTY_QUERY,
    };
    use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
    use windows::Win32::System::IO::DeviceIoControl;

    /// Windows implementation: the `\\.\PhysicalDriveN` device path for a disk.
    pub fn device_path(disk: &Disk) -> PathBuf {
        PathBuf::from(format!(r"\\.\PhysicalDrive{}", disk.index))
    }

    /// Windows implementation: enumerate `PhysicalDrive0..63` via the volume/disk IOCTLs.
    pub fn list_disks() -> Vec<Disk> {
        let mut disks = Vec::new();
        let system_disk = system_disk_number();
        let letters = drive_letters_by_disk();
        for index in 0u32..64 {
            let path = format!(r"\\.\PhysicalDrive{index}");
            let Some(handle) = open_device(&path) else {
                continue;
            };
            let size = geometry_size(handle).unwrap_or(0);
            let (serial, removable, bus_type) = device_descriptor(handle);
            let _ = unsafe { CloseHandle(handle) };
            disks.push(Disk {
                index,
                name: format!("PhysicalDrive{index}"),
                size_bytes: size,
                serial,
                removable,
                is_system: system_disk == Some(index),
                drive_letter: letters.get(&index).copied(),
                bus_type,
            });
        }
        disks
    }

    fn wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open_device(path: &str) -> Option<HANDLE> {
        let w = wide_null(path);
        let handle = unsafe {
            CreateFileW(
                PCWSTR(w.as_ptr()),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                Default::default(),
                None,
            )
        };
        match handle {
            Ok(h) if !h.is_invalid() => Some(h),
            _ => None,
        }
    }

    fn geometry_size(handle: HANDLE) -> Option<u64> {
        let mut out = DISK_GEOMETRY_EX::default();
        let mut returned: u32 = 0;
        let ok = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_DISK_GET_DRIVE_GEOMETRY_EX,
                None,
                0,
                Some(&mut out as *mut _ as *mut std::ffi::c_void),
                std::mem::size_of::<DISK_GEOMETRY_EX>() as u32,
                Some(&mut returned),
                None,
            )
        }
        .is_ok();
        if ok && out.DiskSize > 0 {
            Some(out.DiskSize as u64)
        } else {
            None
        }
    }

    /// `IOCTL_STORAGE_QUERY_PROPERTY` → (serial, removable, bus type).
    fn device_descriptor(handle: HANDLE) -> (String, bool, String) {
        let query = STORAGE_PROPERTY_QUERY {
            PropertyId: StorageDeviceProperty,
            QueryType: PropertyStandardQuery,
            AdditionalParameters: [0; 1],
        };
        let mut buf = vec![0u8; 4096];
        let mut returned: u32 = 0;
        let ok = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_STORAGE_QUERY_PROPERTY,
                Some(&query as *const _ as *const std::ffi::c_void),
                std::mem::size_of::<STORAGE_PROPERTY_QUERY>() as u32,
                Some(buf.as_mut_ptr() as *mut std::ffi::c_void),
                buf.len() as u32,
                Some(&mut returned),
                None,
            )
        }
        .is_ok();
        if !ok || (returned as usize) < std::mem::size_of::<u32>() * 2 {
            return (String::new(), false, "Unknown".to_string());
        }
        // STORAGE_DEVICE_DESCRIPTOR layout: read the fields we need from
        // the raw buffer (avoids depending on the struct's exact shape).
        let removable = buf.get(6).copied().unwrap_or(0) != 0;
        let bus = buf.get(8).copied().unwrap_or(0);
        let bus_type = match bus {
            7 => "USB",
            11 => "SATA",
            17 => "NVMe",
            13 => "MMC",
            12 => "SD",
            3 | 2 => "ATA",
            1 => "SCSI",
            _ => "Unknown",
        }
        .to_string();
        let serial_off = u32::from_le_bytes(buf[12..16].try_into().unwrap_or([0; 4])) as usize;
        let serial = if serial_off > 0 && serial_off < buf.len() {
            let end = buf[serial_off..]
                .iter()
                .position(|&b| b == 0)
                .map(|p| serial_off + p)
                .unwrap_or(buf.len());
            String::from_utf8_lossy(&buf[serial_off..end])
                .trim()
                .to_string()
        } else {
            String::new()
        };
        (serial, removable, bus_type)
    }

    /// `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` on an open volume handle →
    /// the physical disk numbers behind it. Empty on any failure.
    /// Shared by [`system_disk_number`] and [`drive_letters_by_disk`],
    /// which used to carry this ioctl block twice.
    fn volume_disk_numbers(handle: HANDLE) -> Vec<u32> {
        let mut out = vec![0u8; 4096];
        let mut returned: u32 = 0;
        let ok = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
                None,
                0,
                Some(out.as_mut_ptr() as *mut std::ffi::c_void),
                out.len() as u32,
                Some(&mut returned),
                None,
            )
        }
        .is_ok();
        if !ok || returned < 8 {
            return Vec::new();
        }
        // VOLUME_DISK_EXTENTS: u32 count, then DISK_EXTENT entries
        // (DiskNumber u32, StartingOffset i64, ExtentLength i64).
        // SAFETY (Group 4, FFI audit): `count` comes from the driver,
        // not from us — never trust it for allocation. The buffer only
        // holds `(returned - 4) / 24` whole entries, so clamp to that;
        // an inflated count used to drive `Vec::with_capacity(count)`
        // straight into a multi-GiB allocation attempt.
        let raw_count = u32::from_le_bytes(out[0..4].try_into().unwrap_or([0; 4])) as usize;
        let max_entries = (returned as usize).saturating_sub(4) / 24;
        let count = raw_count.min(max_entries);
        let mut disks = Vec::with_capacity(count);
        for i in 0..count {
            let off = 4 + i * 24;
            if off + 4 <= out.len() {
                disks.push(u32::from_le_bytes(
                    out[off..off + 4].try_into().unwrap_or([0; 4]),
                ));
            }
        }
        disks
    }

    /// Physical disk number that hosts the Windows system directory.
    fn system_disk_number() -> Option<u32> {
        let mut buf = [0u16; 260];
        let len = unsafe { GetSystemDirectoryW(Some(&mut buf[..])) };
        if len == 0 {
            return None;
        }
        let sysdir = String::from_utf16_lossy(&buf[..len as usize]);
        let letter = sysdir.chars().next()?;
        let vol_path = format!(r"\\.\{letter}:");
        let handle = open_device(&vol_path)?;
        let disks = volume_disk_numbers(handle);
        let _ = unsafe { CloseHandle(handle) };
        disks.into_iter().next()
    }

    /// Map physical disk number → first drive letter found on it.
    fn drive_letters_by_disk() -> std::collections::HashMap<u32, char> {
        let mut map = std::collections::HashMap::new();
        for letter in 'A'..='Z' {
            let vol_path = format!(r"\\.\{letter}:");
            let Some(handle) = open_device(&vol_path) else {
                continue;
            };
            let disks = volume_disk_numbers(handle);
            let _ = unsafe { CloseHandle(handle) };
            for disk in disks {
                map.entry(disk).or_insert(letter);
            }
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk(removable: bool, is_system: bool) -> Disk {
        Disk {
            index: 0,
            name: "sdb".to_string(),
            size_bytes: 8_000_000_000,
            serial: "TEST123".to_string(),
            removable,
            is_system,
            drive_letter: None,
            bus_type: "USB".to_string(),
        }
    }

    #[test]
    fn safe_target_requires_removable_and_not_system() {
        assert!(is_safe_target(&disk(true, false)));
        assert!(!is_safe_target(&disk(false, false))); // non-removable
        assert!(!is_safe_target(&disk(true, true))); // system disk
        assert!(!is_safe_target(&disk(false, true)));
    }

    #[test]
    fn device_path_uses_test_hook_for_absolute_names() {
        let d = disk(true, false);
        // The platform device path for a bare name differs per OS.
        #[cfg(unix)]
        assert_eq!(device_path(&d).to_string_lossy(), "/dev/sdb");
        #[cfg(windows)]
        assert_eq!(device_path(&d).to_string_lossy(), r"\\.\PhysicalDrive0");
        // The test hook is any absolute path on the current platform
        // (temp_dir is absolute on both Unix and Windows).
        let mut t = d.clone();
        t.name = std::env::temp_dir()
            .join("kalaboot-test-target.img")
            .to_string_lossy()
            .into_owned();
        assert_eq!(device_path(&t).to_string_lossy(), t.name);
    }
}
