//! Settings (Group 5, Agent 4) — persistent user settings for KalaBoot.
//!
//! Format: a plain `key=value` text file, one setting per line, with a
//! `# KalaBoot settings v1` header. No new dependency (no serde/toml):
//! the file must stay readable and hand-editable, and a corrupt line is
//! skipped instead of wiping the user's settings.
//!
//! Location (Agent 3, portable mode):
//! * portable — a file named `kalaboot.ini` sits next to the exe, so the
//!   settings travel with the USB stick / folder;
//! * installed (Windows) — `%APPDATA%\KalaBoot\kalaboot.ini`;
//! * installed (Linux/macOS) — `$XDG_CONFIG_HOME/kalaboot/kalaboot.ini`
//!   or `~/.config/kalaboot/kalaboot.ini`.
//!
//! Defaults mirror the approved UI: theme follows the OS (System),
//! ISO SHA-256 verification ON, Quick format ON, extended label/icon
//! files ON, bad-block check OFF. Nothing here is ever sent anywhere:
//! settings are local-only, and `update_check` defaults to OFF so
//! KalaBoot makes no network request unless the user opts in.

use std::path::PathBuf;

/// Theme choice. `System` is the default (user decision 2026-12-24).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Black,
    White,
}

impl ThemeMode {
    /// Short stable string used in the settings file (`"system"` /
    /// `"black"` / `"white"`). Never rename: old files must keep loading.
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Black => "black",
            ThemeMode::White => "white",
        }
    }

    /// Parse a settings-file value. Unknown values return `None`
    /// (the caller keeps the default) — never panics on bad input.
    /// (Use the `FromStr` impl below; this wrapper keeps call sites
    /// short.)
    pub fn parse_opt(s: &str) -> Option<Self> {
        <Self as std::str::FromStr>::from_str(s).ok()
    }
}

impl std::str::FromStr for ThemeMode {
    type Err = ();

    /// Parse a settings-file value (`"system"` / `"black"` /
    /// `"white"`, case-insensitive); unknown values are `Err(())`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "system" => Ok(ThemeMode::System),
            "black" => Ok(ThemeMode::Black),
            "white" => Ok(ThemeMode::White),
            _ => Err(()),
        }
    }
}

/// All user settings. New fields MUST get a default here and a
/// `key=value` line in [`Settings::to_text`] / [`Settings::from_text`]
/// so old files keep loading (unknown keys are ignored, missing keys
/// take the default).
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Theme: system / black / white.
    pub theme: ThemeMode,
    /// UI language code, e.g. "en" or "bn". Empty = OS language.
    pub language: String,
    /// Show the first-run interactive tutorial.
    pub show_tutorial: bool,
    /// Verify ISO SHA-256 before START is enabled.
    pub verify_iso: bool,
    /// Quick format (default ON, as in the approved UI).
    pub quick_format: bool,
    /// Create extended label and icon files (default ON).
    pub create_extended_label: bool,
    /// Check the device for bad blocks (default OFF).
    pub check_bad_blocks: bool,
    /// Bad-block passes, 1–4 (only used when `check_bad_blocks`).
    pub bad_block_passes: u8,
    /// Check for updates on startup. Default OFF: no network by default.
    pub update_check: bool,
    /// Log verbosity: "error" | "info" | "debug".
    pub log_level: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: ThemeMode::System,
            language: String::new(),
            show_tutorial: true,
            verify_iso: true,
            quick_format: true,
            create_extended_label: true,
            check_bad_blocks: false,
            bad_block_passes: 1,
            update_check: false,
            log_level: "info".to_string(),
        }
    }
}

impl Settings {
    /// Parse settings text. Unknown/malformed lines are ignored;
    /// a missing key keeps its default. Never panics on bad input.
    pub fn from_text(text: &str) -> Self {
        let mut s = Settings::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "theme" => {
                    if let Some(t) = ThemeMode::parse_opt(v) {
                        s.theme = t;
                    }
                }
                "language" => s.language = v.to_string(),
                "show_tutorial" => s.show_tutorial = parse_bool(v, s.show_tutorial),
                "verify_iso" => s.verify_iso = parse_bool(v, s.verify_iso),
                "quick_format" => s.quick_format = parse_bool(v, s.quick_format),
                "create_extended_label" => {
                    s.create_extended_label = parse_bool(v, s.create_extended_label)
                }
                "check_bad_blocks" => s.check_bad_blocks = parse_bool(v, s.check_bad_blocks),
                "bad_block_passes" => {
                    if let Ok(n) = v.parse::<u8>() {
                        if (1..=4).contains(&n) {
                            s.bad_block_passes = n;
                        }
                    }
                }
                "update_check" => s.update_check = parse_bool(v, s.update_check),
                "log_level" if ["error", "info", "debug"].contains(&v) => {
                    s.log_level = v.to_string();
                }
                _ => {} // forward-compatible: ignore unknown keys
            }
        }
        s
    }

    /// Serialise to the on-disk format.
    pub fn to_text(&self) -> String {
        format!(
            "# KalaBoot settings v1\n\
             theme={}\n\
             language={}\n\
             show_tutorial={}\n\
             verify_iso={}\n\
             quick_format={}\n\
             create_extended_label={}\n\
             check_bad_blocks={}\n\
             bad_block_passes={}\n\
             update_check={}\n\
             log_level={}\n",
            self.theme.as_str(),
            self.language,
            self.show_tutorial,
            self.verify_iso,
            self.quick_format,
            self.create_extended_label,
            self.check_bad_blocks,
            self.bad_block_passes,
            self.update_check,
            self.log_level,
        )
    }

    /// Load from `path`; missing file → defaults. A corrupt file also
    /// yields defaults for the bad lines, never an error to the user.
    pub fn load(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => Settings::from_text(&text),
            Err(_) => Settings::default(),
        }
    }

    /// Startup wiring helper (GUI `app.rs`, Group 3): resolve where
    /// the settings live for this install and load them in one call.
    /// Returns `(settings, portable)`. This is the single call the
    /// GUI makes at startup — theme/language from the result must be
    /// applied before the main window is shown (previously the GUI
    /// hardcoded `ThemeMode::System` and never loaded the file).
    pub fn load_for_exe(exe_dir: &std::path::Path) -> (Self, bool) {
        let (path, portable) = settings_path(exe_dir);
        (Settings::load(&path), portable)
    }

    /// Save to `path`, creating parent directories as needed.
    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(path, self.to_text())
    }
}

fn parse_bool(v: &str, fallback: bool) -> bool {
    match v.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => true,
        "false" | "0" | "no" | "off" => false,
        _ => fallback,
    }
}

/// Resolve where the settings file lives.
///
/// `exe_dir` is the directory holding the executable. If
/// `kalaboot.ini` exists next to the exe, KalaBoot is in portable mode
/// and that file is used. Otherwise the platform config directory is
/// used (see module docs). Returns `(path, portable)`.
pub fn settings_path(exe_dir: &std::path::Path) -> (PathBuf, bool) {
    let portable = exe_dir.join("kalaboot.ini");
    if portable.exists() {
        return (portable, true);
    }
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return (
                PathBuf::from(appdata).join("KalaBoot").join("kalaboot.ini"),
                false,
            );
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.is_empty() {
                return (
                    PathBuf::from(xdg).join("kalaboot").join("kalaboot.ini"),
                    false,
                );
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return (
                PathBuf::from(home)
                    .join(".config")
                    .join("kalaboot")
                    .join("kalaboot.ini"),
                false,
            );
        }
    }
    // Last resort: next to the exe (portable behaviour).
    (portable, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_approved_ui() {
        let s = Settings::default();
        assert_eq!(s.theme, ThemeMode::System);
        assert!(s.verify_iso && s.quick_format && s.create_extended_label);
        assert!(!s.check_bad_blocks && !s.update_check);
        assert_eq!(s.bad_block_passes, 1);
    }

    #[test]
    fn round_trip_preserves_values() {
        let s = Settings {
            theme: ThemeMode::Black,
            language: "bn".to_string(),
            bad_block_passes: 4,
            check_bad_blocks: true,
            ..Settings::default()
        };
        let back = Settings::from_text(&s.to_text());
        assert_eq!(back, s);
    }

    #[test]
    fn corrupt_lines_do_not_wipe_settings() {
        let s = Settings::from_text(
            "theme=banana\nbad_block_passes=99\nshow_tutorial=no\n### junk\nno-equals-here\n",
        );
        assert_eq!(s.theme, ThemeMode::System); // invalid → default
        assert_eq!(s.bad_block_passes, 1); // out of range → default
        assert!(!s.show_tutorial);
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("kalaboot.ini");
        let s = Settings {
            theme: ThemeMode::White,
            ..Settings::default()
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        assert!(Settings::load(&dir.path().join("missing.ini")).theme == ThemeMode::System);
    }

    #[test]
    fn portable_ini_next_to_exe_wins() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("kalaboot.ini"), "theme=black\n").unwrap();
        let (path, portable) = settings_path(dir.path());
        assert!(portable);
        assert_eq!(path, dir.path().join("kalaboot.ini"));
        assert_eq!(Settings::load(&path).theme, ThemeMode::Black);
    }

    #[test]
    fn load_for_exe_uses_portable_ini_when_present() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("kalaboot.ini"),
            "theme=white\nlanguage=bn\n",
        )
        .unwrap();
        let (s, portable) = Settings::load_for_exe(dir.path());
        assert!(portable);
        assert_eq!(s.theme, ThemeMode::White);
        assert_eq!(s.language, "bn");
    }

    #[test]
    fn load_for_exe_without_ini_gives_defaults() {
        // No kalaboot.ini next to the exe: installed-mode path. Point
        // XDG_CONFIG_HOME at an empty temp dir so the test is hermetic
        // (a real ~/.config/kalaboot/kalaboot.ini on a dev machine
        // must not make this test fail). Same env-mutation precedent
        // as the feature_flags env test in this crate.
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("XDG_CONFIG_HOME", dir.path());
        let (s, portable) = Settings::load_for_exe(dir.path());
        std::env::remove_var("XDG_CONFIG_HOME");
        assert!(!portable);
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn saved_file_keeps_v1_header() {
        let s = Settings::default();
        assert!(s.to_text().starts_with("# KalaBoot settings v1\n"));
        assert_eq!(Settings::from_text(&s.to_text()), s);
    }
}
