//! Group 5 — Localization/i18n + Windows GUI state agents.
//! Settings/theme/language round-trip (the GUI reads these at startup);
//! the en/bn string-table coverage itself is checked in g5_sbom_ci
//! (file-level) and here via the Settings persistence contract.

use kalaboot_core::{Settings, ThemeMode};

#[test]
fn g5_theme_mode_roundtrip() {
    for (s, mode) in [
        ("system", ThemeMode::System),
        ("black", ThemeMode::Black),
        ("white", ThemeMode::White),
        ("BLACK", ThemeMode::Black),
        ("  white  ", ThemeMode::White),
    ] {
        assert_eq!(ThemeMode::parse_opt(s), Some(mode), "parse_opt({s:?})");
        assert_eq!(mode.as_str(), s.trim().to_ascii_lowercase());
    }
    assert_eq!(ThemeMode::parse_opt(""), None);
    assert_eq!(ThemeMode::parse_opt("sepia"), None);
    assert_eq!(
        Settings::default().theme,
        ThemeMode::System,
        "default follows OS"
    );
}

#[test]
fn g5_settings_text_roundtrip_keeps_every_field() {
    let s = Settings {
        theme: ThemeMode::Black,
        language: "bn".to_string(),
        show_tutorial: false,
        verify_iso: true,
        quick_format: false,
        create_extended_label: false,
        check_bad_blocks: true,
        bad_block_passes: 3,
        update_check: false,
        log_level: "debug".to_string(),
    };
    let back = Settings::from_text(&s.to_text());
    assert_eq!(back, s);
}

#[test]
fn g5_settings_old_file_still_loads() {
    // v1 file with only two keys: missing keys must take safe defaults.
    let s = Settings::from_text("theme=white\nlanguage=en\n");
    assert_eq!(s.theme, ThemeMode::White);
    assert_eq!(s.language, "en");
    assert!(s.verify_iso, "missing verify_iso must default ON");
    assert!(s.quick_format, "missing quick_format must default ON");
    assert!(!s.update_check, "missing update_check must default OFF");
    assert_eq!(s.bad_block_passes, 1);
}

#[test]
fn g5_settings_save_load_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kalaboot.ini");
    let s = Settings {
        theme: ThemeMode::White,
        language: "bn".to_string(),
        ..Default::default()
    };
    s.save(&path).unwrap();
    assert_eq!(Settings::load(&path), s);
    // Corrupt file must not panic: load falls back to defaults
    // (default theme is System, per settings.rs).
    std::fs::write(&path, b"\x00\xff\xfe garbage\ntheme=black\n").unwrap();
    let loaded = Settings::load(&path);
    assert_eq!(loaded.theme, ThemeMode::System);
}

#[test]
fn g5_bengali_language_code_survives_roundtrip() {
    let mut s = Settings {
        language: "bn".to_string(),
        ..Default::default()
    };
    let back = Settings::from_text(&s.to_text());
    assert_eq!(back.language, "bn");
    // Unknown language codes are stored verbatim (GUI falls back to en).
    s.language = "xx".to_string();
    assert_eq!(Settings::from_text(&s.to_text()).language, "xx");
}
