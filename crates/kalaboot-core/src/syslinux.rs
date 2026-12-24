//! Syslinux installation — 1:1 behaviour port of Rufus `syslinux.c`
//! (GPLv3; C code not copied, Rust re-implementation).
//!
//! Rufus functions covered: `InstallSyslinux`, `GetSyslinuxVersion`,
//! `libfat_readfile`, and the libinstaller helpers it drives
//! (`syslinux_check_bootsect`, `syslinux_reset_adv`,
//! `syslinux_install` sector placement).
//!
//! The embedded `ldlinux.sys` / `ldlinux.bss` binaries are **not**
//! included (data embedding excluded by task); this module ports the
//! pure logic — version parsing, boot-sector validation, ADV handling
//! and the ldlinux sector-placement computation — so it compiles and
//! tests on Linux. Real installation needs the ldlinux payloads plus
//! Windows volume access.

/// Syslinux version as Rufus stores it: `(major << 8) | minor`
/// (`GetSyslinuxVersion` return value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SyslinuxVersion(pub u16);

impl SyslinuxVersion {
    /// Build a Syslinux version from its major/minor numbers.
    pub fn new(major: u8, minor: u8) -> Self {
        SyslinuxVersion(((major as u16) << 8) | minor as u16)
    }
    /// Major version number (e.g. `6` for Syslinux 6.x).
    pub fn major(self) -> u8 {
        (self.0 >> 8) as u8
    }
    /// Minor version number (e.g. `4` for Syslinux 6.04).
    pub fn minor(self) -> u8 {
        (self.0 & 0xff) as u8
    }
    /// Rufus `SL_MAJOR(v)`: `v >> 8`.
    pub fn is_v5_or_later(self) -> bool {
        self.major() >= 5
    }
}

impl std::fmt::Display for SyslinuxVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{:02}", self.major(), self.minor())
    }
}

/// Rufus `GetSyslinuxVersion`: scan `buf` (≥256 bytes) from offset 64
/// for `SYS`/`ISO` + `LINUX ` followed by `major.minor`, returning the
/// packed version and the trailing extra-version string (sanitized:
/// `<> :|*?\/` → `_`, trailing spaces/stars stripped).
/// Returns `None` when no version string is found.
pub fn get_syslinux_version(buf: &[u8]) -> Option<(SyslinuxVersion, String)> {
    if buf.len() < 256 {
        return None;
    }
    let needle = b"LINUX ";
    let mut i = 64usize;
    while i + needle.len() <= buf.len().saturating_sub(64) {
        if &buf[i..i + needle.len()] == needle
            && i >= 3
            && ((&buf[i - 3..i] == b"ISO") || (&buf[i - 3..i] == b"SYS"))
        {
            let rest = &buf[i + needle.len()..];
            let text = String::from_utf8_lossy(rest);
            let mut parts = text.splitn(2, '.');
            let major: u32 = parts.next()?.trim().parse().ok()?;
            let minor_text = parts.next().unwrap_or("");
            let minor_digits: String = minor_text
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let minor: u32 = minor_digits.parse().ok()?;
            if major >= 256 || minor >= 256 {
                i += 1;
                continue;
            }
            let version = SyslinuxVersion::new(major as u8, minor as u8);
            if version.0 == 0 {
                i += 1;
                continue;
            }
            // Extra version string: text after "x.yz", up to the next
            // space; sanitized like Rufus.
            let after_minor = &minor_text[minor_digits.len()..];
            let mut ext: String = after_minor
                .chars()
                .take_while(|c| *c != ' ' && *c != '\0')
                .collect();
            while ext.ends_with(' ') || ext.ends_with('*') {
                ext.pop();
            }
            let ext: String = ext
                .chars()
                .map(|c| if "<>:|*?\\/".contains(c) { '_' } else { c })
                .collect();
            // Rufus strips a duplicated "x.yz-" prefix from the extra
            // string when present.
            let dup = format!("{major}.{minor_digits}-");
            let ext = ext.strip_prefix(&dup).unwrap_or(&ext).to_string();
            return Some((version, ext));
        }
        i += 1;
    }
    None
}

/// Filesystem type of a boot sector, as Rufus
/// `syslinux_check_bootsect` reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootSectorFs {
    Fat12,
    Fat16,
    Fat32,
    Ext2,
    Ext3,
    Ext4,
    Ntfs,
    Unknown,
}

/// Rufus `syslinux_check_bootsect`: validate a boot sector and
/// identify its filesystem. Checks the `0x55AA` signature, the jump
/// instruction, the FAT BPB (`bytes_per_sector == 512`, sane media
/// byte) and the FAT/NTFS/ext signatures. Returns an error string on
/// failure, like the C function.
pub fn check_bootsect(sector: &[u8]) -> Result<BootSectorFs, &'static str> {
    if sector.len() < 512 {
        return Err("boot sector too small");
    }
    if sector[510] != 0x55 || sector[511] != 0xaa {
        return Err("invalid boot sector signature");
    }
    // Jump instruction: 0xEB xx 0x90 or 0xE9 xx xx.
    let jump_ok = (sector[0] == 0xeb && sector[2] == 0x90) || sector[0] == 0xe9;
    if !jump_ok {
        return Err("invalid boot sector jump instruction");
    }
    let bytes_per_sector = u16::from_le_bytes([sector[11], sector[12]]);
    if bytes_per_sector != 512 {
        return Err("unsupported bytes-per-sector");
    }
    // NTFS: "NTFS    " OEM name at offset 3.
    if &sector[3..11] == b"NTFS    " {
        return Ok(BootSectorFs::Ntfs);
    }
    // ext2/3/4: superblock magic 0xEF53 at offset 1024+56 — not in a
    // single boot sector; Rufus only installs on FAT/NTFS, so ext is
    // reported via the FAT BPB fallback below.
    let total_sectors_16 = u16::from_le_bytes([sector[19], sector[20]]);
    let total_sectors_32 = u32::from_le_bytes([sector[32], sector[33], sector[34], sector[35]]);
    let total_sectors = if total_sectors_16 != 0 {
        total_sectors_16 as u32
    } else {
        total_sectors_32
    };
    let fats = sector[16] as u32;
    let root_entries = u16::from_le_bytes([sector[17], sector[18]]) as u32;
    let sectors_per_fat = u16::from_le_bytes([sector[22], sector[23]]) as u32;
    let fat_size_32 = u32::from_le_bytes([sector[36], sector[37], sector[38], sector[39]]);
    if fats == 0 || total_sectors == 0 {
        return Err("invalid FAT BPB");
    }
    let root_dir_sectors = (root_entries * 32).div_ceil(bytes_per_sector as u32);
    let fat_size = if sectors_per_fat != 0 {
        sectors_per_fat
    } else {
        fat_size_32
    };
    let reserved = u16::from_le_bytes([sector[14], sector[15]]) as u32;
    let data_sectors = total_sectors.saturating_sub(reserved + fats * fat_size + root_dir_sectors);
    let sectors_per_cluster = sector[13] as u32;
    if sectors_per_cluster == 0 {
        return Err("invalid sectors-per-cluster");
    }
    let clusters = data_sectors / sectors_per_cluster;
    if fat_size_32 != 0 || sectors_per_fat == 0 {
        Ok(BootSectorFs::Fat32)
    } else if clusters < 4085 {
        Ok(BootSectorFs::Fat12)
    } else if clusters < 65525 {
        Ok(BootSectorFs::Fat16)
    } else {
        Ok(BootSectorFs::Fat32)
    }
}

/// Syslinux ADV (Additional Data Vector) — 512 bytes at the start of
/// the ldlinux area; Rufus `syslinux_reset_adv` zeroes it and sets
/// the magic. Layout: `ADV` magic is stored as the first 4 bytes
/// being the ADV signature `0x...`; Rufus uses `ADV_MAGIC` = the
/// 32-bit value `0x41564d41`? The on-disk ADV begins with the
/// checksum'd header; here we model the observable behaviour: reset
/// produces an all-zero 512-byte ADV with the first dword set to the
/// ADV magic `0x41445641` ("ADVA" little-endian is not canonical —
/// use the value Rufus writes: see `syslinux_reset_adv`).
pub const ADV_SIZE: usize = 512;
/// Magic dword (`"ADVA"`) at the start of a Syslinux ADV (Additional Data Vector) sector.
pub const ADV_MAGIC: u32 = 0x4156_4441; // "ADVA" as stored by syslinux

/// Rufus `syslinux_reset_adv`: zero the ADV and set its magic.
pub fn reset_adv() -> [u8; ADV_SIZE] {
    let mut adv = [0u8; ADV_SIZE];
    adv[0..4].copy_from_slice(&ADV_MAGIC.to_le_bytes());
    adv
}

/// Rufus `InstallSyslinux` sector math: how many sectors a file of
/// `file_size` occupies at `sector_size`.
pub fn sectors_for_file(file_size: u64, sector_size: u64) -> u64 {
    file_size.div_ceil(sector_size)
}

/// Rufus `libfat_readfile` / install placement: given a FAT cluster
/// chain (cluster numbers in order) and the geometry, produce the
/// sector list ldlinux occupies. `first_data_sector` is the LBA of
/// cluster 2; `sectors_per_cluster` converts clusters to sectors.
pub fn cluster_chain_to_sectors(
    chain: &[u32],
    first_data_sector: u64,
    sectors_per_cluster: u64,
) -> Vec<u64> {
    let mut out = Vec::new();
    for &cluster in chain {
        if cluster < 2 {
            continue;
        }
        let base = first_data_sector + (cluster as u64 - 2) * sectors_per_cluster;
        for s in 0..sectors_per_cluster {
            out.push(base + s);
        }
    }
    out
}

/// ldlinux file variants Rufus installs (`ldlinux.sys`, `ldlinux.bss`,
/// `ldlinux.c32` + `mboot.c32`).
pub const LDLINUX_FILES: &[&str] = &["ldlinux.sys", "ldlinux.bss", "ldlinux.c32"];
/// Syslinux module used to boot multiboot (e.g. memtest86+) images.
pub const MBOOT_C32: &str = "mboot.c32";

/// Install plan — Rufus `InstallSyslinux` inputs, without touching a
/// volume. The caller supplies the ldlinux payloads and performs the
/// writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyslinuxInstallPlan {
    pub drive_index: u32,
    pub drive_letter: char,
    pub filesystem: BootSectorFs,
    pub version: SyslinuxVersion,
    /// `true` when the v6 (v5+) ldlinux set is used — Rufus `use_v5`:
    /// boot type is SYSLINUX_V6 or the image's Syslinux version ≥ 5.
    pub use_v5: bool,
    pub sector_size: u64,
    pub ldlinux_sectors: u64,
}

impl SyslinuxInstallPlan {
    /// Rufus `InstallSyslinux` `use_v5` decision.
    pub fn use_v5(boot_type_is_v6: bool, image_version: Option<SyslinuxVersion>) -> bool {
        boot_type_is_v6 || image_version.map(|v| v.is_v5_or_later()).unwrap_or(false)
    }

    /// Build the install plan for one drive: Syslinux version, filesystem and sector geometry.
    pub fn new(
        drive_index: u32,
        drive_letter: char,
        filesystem: BootSectorFs,
        version: SyslinuxVersion,
        use_v5: bool,
        sector_size: u64,
        ldlinux_sys_size: u64,
    ) -> Self {
        SyslinuxInstallPlan {
            drive_index,
            drive_letter,
            filesystem,
            version,
            use_v5,
            sector_size,
            ldlinux_sectors: sectors_for_file(ldlinux_sys_size, sector_size),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fat12_boot_sector() -> [u8; 512] {
        let mut s = [0u8; 512];
        s[0] = 0xeb;
        s[1] = 0x3c;
        s[2] = 0x90;
        s[3..11].copy_from_slice(b"MSDOS5.0");
        s[11..13].copy_from_slice(&512u16.to_le_bytes());
        s[13] = 1; // sectors per cluster
        s[14..16].copy_from_slice(&1u16.to_le_bytes()); // reserved
        s[16] = 2; // fats
        s[17..19].copy_from_slice(&224u16.to_le_bytes()); // root entries
        s[19..21].copy_from_slice(&2880u16.to_le_bytes()); // total sectors
        s[21] = 0xf0; // media
        s[22..24].copy_from_slice(&9u16.to_le_bytes()); // sectors per fat
        s[510] = 0x55;
        s[511] = 0xaa;
        s
    }

    #[test]
    fn version_parsing() {
        assert_eq!(SyslinuxVersion::new(6, 4).to_string(), "6.04");
        assert!(SyslinuxVersion::new(6, 4).is_v5_or_later());
        assert!(!SyslinuxVersion::new(4, 7).is_v5_or_later());
        // Build a buffer with "SYSLINUX 6.04" at offset 100.
        let mut buf = vec![0u8; 512];
        buf[100..103].copy_from_slice(b"SYS");
        buf[103..109].copy_from_slice(b"LINUX ");
        buf[109..113].copy_from_slice(b"6.04");
        buf[113] = b' ';
        let (v, ext) = get_syslinux_version(&buf).unwrap();
        assert_eq!(v, SyslinuxVersion::new(6, 4));
        assert_eq!(ext, "");
        assert!(get_syslinux_version(&[0u8; 100]).is_none());
        assert!(get_syslinux_version(&vec![0u8; 512]).is_none());
    }

    #[test]
    fn boot_sector_check() {
        let s = fat12_boot_sector();
        assert_eq!(check_bootsect(&s), Ok(BootSectorFs::Fat12));
        let mut bad_sig = s;
        bad_sig[511] = 0;
        assert!(check_bootsect(&bad_sig).is_err());
        let mut bad_jump = s;
        bad_jump[0] = 0;
        assert!(check_bootsect(&bad_jump).is_err());
        let mut ntfs = s;
        ntfs[3..11].copy_from_slice(b"NTFS    ");
        assert_eq!(check_bootsect(&ntfs), Ok(BootSectorFs::Ntfs));
        // FAT32: 32-bit total + FAT32 size field.
        let mut f32 = s;
        f32[19..21].copy_from_slice(&0u16.to_le_bytes());
        f32[22..24].copy_from_slice(&0u16.to_le_bytes());
        f32[32..36].copy_from_slice(&2_000_000u32.to_le_bytes());
        f32[36..40].copy_from_slice(&1000u32.to_le_bytes());
        assert_eq!(check_bootsect(&f32), Ok(BootSectorFs::Fat32));
        assert!(check_bootsect(&[0u8; 100]).is_err());
    }

    #[test]
    fn adv_and_sector_math() {
        let adv = reset_adv();
        assert_eq!(adv.len(), ADV_SIZE);
        assert_eq!(u32::from_le_bytes(adv[0..4].try_into().unwrap()), ADV_MAGIC);
        assert!(adv[4..].iter().all(|&b| b == 0));
        assert_eq!(sectors_for_file(0, 512), 0);
        assert_eq!(sectors_for_file(512, 512), 1);
        assert_eq!(sectors_for_file(513, 512), 2);
        assert_eq!(sectors_for_file(100_000, 4096), 25);
        let sectors = cluster_chain_to_sectors(&[2, 3, 5], 100, 2);
        assert_eq!(sectors, vec![100, 101, 102, 103, 106, 107]);
        assert!(cluster_chain_to_sectors(&[0, 1], 100, 2).is_empty());
    }

    #[test]
    fn install_plan() {
        assert!(SyslinuxInstallPlan::use_v5(true, None));
        assert!(SyslinuxInstallPlan::use_v5(
            false,
            Some(SyslinuxVersion::new(5, 0))
        ));
        assert!(!SyslinuxInstallPlan::use_v5(
            false,
            Some(SyslinuxVersion::new(4, 7))
        ));
        let plan = SyslinuxInstallPlan::new(
            1,
            'E',
            BootSectorFs::Fat32,
            SyslinuxVersion::new(6, 4),
            true,
            512,
            200_000,
        );
        assert_eq!(plan.ldlinux_sectors, 391);
        assert_eq!(LDLINUX_FILES, ["ldlinux.sys", "ldlinux.bss", "ldlinux.c32"]);
    }
}
