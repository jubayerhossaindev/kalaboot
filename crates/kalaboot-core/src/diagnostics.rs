//! Diagnostics bundle collector (Group 6, 60-agent run 2).
//!
//! Builds a redacted support bundle for bug reports: app version, OS
//! info, the tail of the session log, and a disk list. No Win32 calls
//! are made on Linux — OS info comes from [`std::env::consts`] and
//! environment variables only.
//!
//! Privacy rule: a bundle must never leak a disk serial number or a
//! full path containing a username. Every string that enters the bundle
//! passes through [`redact_text`], and [`RedactedDisk`] drops the serial
//! field entirely instead of masking it.

use crate::disk::{list_disks, Disk};

/// Application version (workspace `Cargo.toml`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How many log lines the bundle keeps by default.
pub const DEFAULT_LOG_TAIL_LINES: usize = 200;

/// Placeholder substituted for anything redacted.
pub const REDACTED: &str = "[REDACTED]";

/// OS information gathered without any platform API calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsInfo {
    /// `std::env::consts::OS` — e.g. `"linux"`, `"windows"`, `"macos"`.
    pub os: String,
    /// `std::env::consts::ARCH` — e.g. `"x86_64"`, `"aarch64"`.
    pub arch: String,
    /// `std::env::consts::FAMILY` — `"unix"` or `"windows"`.
    pub family: String,
    /// `std::env::consts::EXE_SUFFIX` — `".exe"` on Windows, `""` elsewhere.
    pub exe_suffix: String,
    /// Best-effort OS release string from env vars (`OS`, `OSTYPE`,
    /// `PROCESSOR_ARCHITECTURE`); empty when nothing is set.
    pub os_release_hint: String,
}

impl OsInfo {
    /// Collect OS info from `std::env::consts` + environment variables.
    pub fn collect() -> Self {
        let os_release_hint = std::env::var("OS")
            .or_else(|_| std::env::var("OSTYPE"))
            .or_else(|_| std::env::var("PROCESSOR_ARCHITECTURE"))
            .unwrap_or_default();
        OsInfo {
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            family: std::env::consts::FAMILY.to_string(),
            exe_suffix: std::env::consts::EXE_SUFFIX.to_string(),
            os_release_hint: redact_text(&os_release_hint),
        }
    }
}

/// One disk entry safe to include in a bug report.
///
/// Deliberately has **no serial field**: serials are dropped at the
/// source, not masked, so they cannot leak through a formatting bug.
/// `name` is the bare device name (`sdb`, `PhysicalDrive1`), never a
/// full path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactedDisk {
    pub index: u32,
    pub name: String,
    pub size_bytes: u64,
    pub removable: bool,
    pub is_system: bool,
    pub drive_letter: Option<char>,
    pub bus_type: String,
}

/// Build a [`RedactedDisk`] from a [`Disk`], dropping the serial and
/// stripping any path components from the name.
pub fn redact_disk(disk: &Disk) -> RedactedDisk {
    // Keep only the final path component: "/dev/sdb" -> "sdb",
    // "\\.\PhysicalDrive1" -> "PhysicalDrive1".
    let name = disk
        .name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(&disk.name)
        .to_string();
    RedactedDisk {
        index: disk.index,
        name: redact_text(&name),
        size_bytes: disk.size_bytes,
        removable: disk.removable,
        is_system: disk.is_system,
        drive_letter: disk.drive_letter,
        bus_type: redact_text(&disk.bus_type),
    }
}

/// Redact privacy-sensitive material from arbitrary text.
///
/// Removes / masks:
/// - the current user's home directory (`$HOME`, `/home/<user>`,
///   `/Users/<user>`, `C:\Users\<user>`);
/// - serial-number values after `serial`, `serialnumber`, `serial_no`,
///   `sn` keys (`serial=ABC123` -> `serial=[REDACTED]`);
/// - bare `Serial: <value>` / `SN: <value>` lines.
pub fn redact_text(input: &str) -> String {
    let mut out = input.to_string();

    // Home directories (current user first, then the generic patterns).
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            out = out.replace(&home, REDACTED);
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        if !profile.is_empty() {
            out = out.replace(&profile, REDACTED);
        }
    }
    out = redact_user_path(&out, "/home/");
    out = redact_user_path(&out, "/Users/");
    out = redact_user_path(&out, "C:\\Users\\");
    out = redact_user_path(&out, "C:/Users/");

    // Serial values after a key: serial=XYZ, Serial: XYZ, SN=XYZ, ...
    out = redact_key_value(&out);

    out
}

/// Replace `<prefix><username>` (up to the next `/` or `\` or whitespace)
/// with `<prefix>[REDACTED]`.
fn redact_user_path(text: &str, prefix: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(prefix) {
        out.push_str(&rest[..pos + prefix.len()]);
        let after = &rest[pos + prefix.len()..];
        let name_len = after
            .find(|c: char| c == '/' || c == '\\' || c.is_whitespace())
            .unwrap_or(after.len());
        if name_len == 0 {
            out.push_str(after);
            rest = "";
            break;
        }
        out.push_str(REDACTED);
        rest = &after[name_len..];
    }
    out.push_str(rest);
    out
}

/// Mask the value following a serial-number key (`serial`, `serialnumber`,
/// `serial_no`, `sn`) joined by `=` or `:`.
fn redact_key_value(text: &str) -> String {
    const KEYS: [&str; 4] = ["serialnumber", "serial_no", "serial", "sn"];
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        // Find the earliest occurrence of any key (case-insensitive).
        let lower = rest.to_lowercase();
        let mut best: Option<(usize, usize)> = None; // (pos, key_len)
        for key in KEYS {
            if let Some(pos) = lower.find(key) {
                if best.is_none_or(|(bp, _)| pos < bp) {
                    best = Some((pos, key.len()));
                }
            }
        }
        let Some((pos, key_len)) = best else {
            out.push_str(rest);
            break;
        };
        let after_key = &rest[pos + key_len..];
        // Only treat it as a key when followed by '=' or ':' (possibly
        // with spaces). Otherwise it is an ordinary word — keep it.
        let trimmed = after_key.trim_start_matches([' ', '\t']);
        let sep_len = after_key.len() - trimmed.len();
        let is_sep = trimmed.starts_with('=') || trimmed.starts_with(':');
        if !is_sep {
            // Copy past this key occurrence and keep scanning.
            let end = pos + key_len;
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        // Copy key + separator, then mask the value up to the next
        // whitespace / comma / semicolon / quote.
        let value_start = after_key[sep_len + 1..]
            .find(|c: char| !c.is_whitespace())
            .map(|i| sep_len + 1 + i)
            .unwrap_or(after_key.len());
        let value = &after_key[value_start..];
        let value_len = value
            .find(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '"' || c == '\'')
            .unwrap_or(value.len());
        out.push_str(&rest[..pos + key_len]);
        out.push_str(&after_key[..value_start]);
        out.push_str(REDACTED);
        rest = &value[value_len..];
    }
    out
}

/// Return the last `n` lines of `lines`, redacted. Empty input yields
/// an empty tail (never an error, never a placeholder line).
pub fn log_tail(lines: &[String], n: usize) -> Vec<String> {
    if lines.is_empty() || n == 0 {
        return Vec::new();
    }
    let start = lines.len().saturating_sub(n);
    lines[start..].iter().map(|l| redact_text(l)).collect()
}

/// The full diagnostics bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticsBundle {
    pub version: String,
    pub os: OsInfo,
    /// Redacted tail of the session log (most recent lines last).
    pub log_tail: Vec<String>,
    /// Disks with serials removed.
    pub disks: Vec<RedactedDisk>,
}

impl DiagnosticsBundle {
    /// Collect a bundle from in-memory session log lines. Disk
    /// enumeration is read-only (`list_disks`); pass `include_disks =
    /// false` to skip it.
    pub fn collect(log_lines: &[String], include_disks: bool) -> Self {
        let disks = if include_disks {
            list_disks().iter().map(redact_disk).collect()
        } else {
            Vec::new()
        };
        DiagnosticsBundle {
            version: VERSION.to_string(),
            os: OsInfo::collect(),
            log_tail: log_tail(log_lines, DEFAULT_LOG_TAIL_LINES),
            disks,
        }
    }

    /// Render the bundle as plain text for pasting into a bug report.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        s.push_str("KalaBoot diagnostics bundle\n");
        s.push_str(&format!("Version: {}\n", self.version));
        s.push_str(&format!(
            "OS: {} / {} ({})\n",
            self.os.os, self.os.arch, self.os.family
        ));
        if !self.os.os_release_hint.is_empty() {
            s.push_str(&format!("OS hint: {}\n", self.os.os_release_hint));
        }
        s.push_str(&format!("Disks: {}\n", self.disks.len()));
        for d in &self.disks {
            s.push_str(&format!(
                "  [{}] {} size={} removable={} system={} bus={}\n",
                d.index, d.name, d.size_bytes, d.removable, d.is_system, d.bus_type
            ));
        }
        s.push_str(&format!("Log tail ({} lines):\n", self.log_tail.len()));
        for line in &self.log_tail {
            s.push_str(line);
            s.push('\n');
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_serial_key_value() {
        assert_eq!(redact_text("serial=ABC123XYZ"), "serial=[REDACTED]");
        assert_eq!(redact_text("Serial: WD-WX12AB34"), "Serial: [REDACTED]");
        assert_eq!(redact_text("sn=1234abcd"), "sn=[REDACTED]");
    }

    #[test]
    fn redacts_home_path() {
        let home = std::env::var("HOME").unwrap_or_default();
        if !home.is_empty() {
            let line = format!("iso at {home}/Downloads/win11.iso");
            assert!(!redact_text(&line).contains(&home));
            assert!(redact_text(&line).contains(REDACTED));
        }
        assert_eq!(
            redact_text("/home/jubayer/iso/win11.iso"),
            format!("/home/{REDACTED}/iso/win11.iso")
        );
        assert_eq!(
            redact_text("C:\\Users\\Jubayer\\Downloads\\x.iso"),
            format!("C:\\Users\\{REDACTED}\\Downloads\\x.iso")
        );
    }

    #[test]
    fn redact_disk_drops_serial_and_path() {
        let disk = Disk {
            index: 1,
            name: "/dev/sdb".to_string(),
            size_bytes: 16_000_000_000,
            serial: "SECRET-SERIAL-123".to_string(),
            removable: true,
            is_system: false,
            drive_letter: None,
            bus_type: "USB".to_string(),
        };
        let r = redact_disk(&disk);
        assert_eq!(r.name, "sdb");
        assert_eq!(r.size_bytes, 16_000_000_000);
        assert!(r.removable);
        // No serial field exists on RedactedDisk by construction.
        let debug = format!("{r:?}");
        assert!(!debug.contains("SECRET-SERIAL-123"));
    }

    #[test]
    fn empty_log_tail_is_empty() {
        assert!(log_tail(&[], 200).is_empty());
        assert!(log_tail(&["a".to_string()], 0).is_empty());
    }

    #[test]
    fn bundle_has_version_and_os() {
        let b = DiagnosticsBundle::collect(&[], false);
        assert!(!b.version.is_empty());
        assert_eq!(b.version, VERSION);
        assert!(!b.os.os.is_empty());
        assert!(!b.os.arch.is_empty());
        assert!(b.log_tail.is_empty());
        assert!(b.disks.is_empty());
    }
}
