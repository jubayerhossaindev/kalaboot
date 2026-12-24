//! Group 5, Agent 4 (Settings Agent) — run 2.
//!
//! Audit-driven tests for `kalaboot_core::settings`. These complement the
//! unit tests inside `settings.rs` and the i18n agent's
//! `g5_i18n_settings.rs` (theme round-trip, old-file load, save/load):
//! this file pins down the audit findings — per-field invalid-value
//! handling, missing-file defaults, the (implicit, header-less)
//! migration contract, duplicate keys, bool spellings, and the
//! invalid-UTF-8 whole-file fallback.

use kalaboot_core::{Settings, ThemeMode};

// --- 1. Round-trip: save to disk (nested dirs created) and load back ---

#[test]
fn settings_roundtrip_save_load_all_fields() {
    let dir = tempfile::tempdir().unwrap();
    // save() must create missing parent directories.
    let path = dir.path().join("nested").join("deep").join("kalaboot.ini");
    let s = Settings {
        theme: ThemeMode::Black,
        language: "bn".to_string(),
        show_tutorial: false,
        verify_iso: false,
        quick_format: false,
        create_extended_label: false,
        check_bad_blocks: true,
        bad_block_passes: 4,
        update_check: true,
        log_level: "debug".to_string(),
    };
    s.save(&path).unwrap();
    assert!(path.exists(), "save must create parent dirs");
    let back = Settings::load(&path);
    assert_eq!(back, s);
    // The saved file is plain key=value text with the v1 header.
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("# KalaBoot settings v1\n"));
    assert!(text.contains("theme=black\n"));
    assert!(text.contains("bad_block_passes=4\n"));
}

// --- 2. Invalid values: every field keeps its safe default ---

#[test]
fn settings_invalid_values_keep_defaults() {
    let s = Settings::from_text(
        "theme=sepia\n\
         show_tutorial=maybe\n\
         verify_iso=banana\n\
         quick_format=2\n\
         bad_block_passes=0\n\
         log_level=trace\n\
         update_check=perhaps\n",
    );
    let d = Settings::default();
    assert_eq!(s.theme, ThemeMode::System);
    assert_eq!(s.show_tutorial, d.show_tutorial);
    assert_eq!(s.verify_iso, d.verify_iso);
    assert_eq!(s.quick_format, d.quick_format);
    // 0 is out of the 1..=4 range for bad-block passes.
    assert_eq!(s.bad_block_passes, 1);
    // "trace" is not one of error/info/debug.
    assert_eq!(s.log_level, "info");
    assert_eq!(s.update_check, d.update_check);
}

#[test]
fn settings_bad_block_passes_bounds() {
    // In range: accepted. Out of range / unparsable: default (1).
    assert_eq!(
        Settings::from_text("bad_block_passes=1\n").bad_block_passes,
        1
    );
    assert_eq!(
        Settings::from_text("bad_block_passes=4\n").bad_block_passes,
        4
    );
    assert_eq!(
        Settings::from_text("bad_block_passes=5\n").bad_block_passes,
        1
    );
    assert_eq!(
        Settings::from_text("bad_block_passes=255\n").bad_block_passes,
        1
    );
    assert_eq!(
        Settings::from_text("bad_block_passes=-1\n").bad_block_passes,
        1
    );
    assert_eq!(
        Settings::from_text("bad_block_passes=two\n").bad_block_passes,
        1
    );
}

// --- 3. Missing file → defaults ---

#[test]
fn settings_missing_file_gives_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let s = Settings::load(&dir.path().join("does-not-exist.ini"));
    assert_eq!(s, Settings::default());
    assert_eq!(s.theme, ThemeMode::System);
    assert!(s.verify_iso && s.quick_format && s.create_extended_label);
    assert!(!s.check_bad_blocks && !s.update_check);
}

// --- 4. Migration: no explicit migrator exists; the contract is ---
// --- implicit forward-compat: unknown keys ignored, missing keys ---
// --- defaulted, header not checked. Pin that behaviour. ---

#[test]
fn settings_old_file_migration_implicit() {
    // A file from an older KalaBoot with only 2 keys and no header,
    // plus a key from a newer version this build does not know yet:
    // it must load, unknown keys ignored, missing keys defaulted.
    let s = Settings::from_text("theme=white\nlanguage=en\nfuture_option=42\n");
    assert_eq!(s.theme, ThemeMode::White);
    assert_eq!(s.language, "en");
    assert!(s.verify_iso, "missing verify_iso defaults ON");
    assert!(s.quick_format, "missing quick_format defaults ON");
    assert!(!s.update_check, "missing update_check defaults OFF");
    assert_eq!(s.bad_block_passes, 1);
    assert_eq!(s.log_level, "info");
}

#[test]
fn settings_no_legacy_theme_aliases() {
    // Audit finding: there is NO legacy alias handling. "dark"/"light"
    // (plausible names from an older scheme) do NOT map to Black/White;
    // they fall back to the System default. Pinned so a future
    // migration, if added, must update this test deliberately.
    assert_eq!(Settings::from_text("theme=dark\n").theme, ThemeMode::System);
    assert_eq!(
        Settings::from_text("theme=light\n").theme,
        ThemeMode::System
    );
    assert_eq!(Settings::from_text("theme=auto\n").theme, ThemeMode::System);
}

// --- 5. Theme parsing ---

#[test]
fn settings_theme_parsing() {
    assert_eq!(ThemeMode::parse_opt("system"), Some(ThemeMode::System));
    assert_eq!(ThemeMode::parse_opt("BLACK"), Some(ThemeMode::Black));
    assert_eq!(ThemeMode::parse_opt("  White  "), Some(ThemeMode::White));
    assert_eq!(ThemeMode::parse_opt(""), None);
    assert_eq!(ThemeMode::parse_opt("sepia"), None);
    // as_str is the stable on-disk spelling; never rename.
    assert_eq!(ThemeMode::System.as_str(), "system");
    assert_eq!(ThemeMode::Black.as_str(), "black");
    assert_eq!(ThemeMode::White.as_str(), "white");
    // Theme survives a full Settings round-trip for every variant.
    for mode in [ThemeMode::System, ThemeMode::Black, ThemeMode::White] {
        let s = Settings {
            theme: mode,
            ..Default::default()
        };
        assert_eq!(Settings::from_text(&s.to_text()).theme, mode);
    }
}

// --- Extra: bool spellings, duplicate keys, comments/whitespace ---

#[test]
fn settings_bool_spellings_and_duplicate_keys() {
    // parse_bool accepts true/1/yes/on and false/0/no/off (any case).
    let s = Settings::from_text(
        "show_tutorial=YES\nverify_iso=On\nquick_format=1\n\
         create_extended_label=TRUE\ncheck_bad_blocks=off\nupdate_check=NO\n",
    );
    assert!(s.show_tutorial && s.verify_iso && s.quick_format);
    assert!(s.create_extended_label);
    assert!(!s.check_bad_blocks && !s.update_check);

    // Duplicate keys: last one wins (single-pass parse).
    let s = Settings::from_text("theme=black\ntheme=white\n");
    assert_eq!(s.theme, ThemeMode::White);

    // Comments, blank lines, surrounding whitespace, and lines
    // without '=' are all skipped, not errors.
    let s =
        Settings::from_text("# comment\n\n   theme = black  \n# another\njunk line\ntheme=white\n");
    assert_eq!(s.theme, ThemeMode::White);
}

// --- Audit finding: invalid UTF-8 anywhere loses the WHOLE file ---
// --- (read_to_string fails -> load() returns defaults), not just ---
// --- the bad line. Pinned as current behaviour. ---

#[test]
fn settings_invalid_utf8_file_falls_back_to_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kalaboot.ini");
    // Valid theme line, but invalid UTF-8 bytes elsewhere in the file.
    std::fs::write(&path, b"theme=black\n\xff\xfe\nlanguage=bn\n").unwrap();
    let loaded = Settings::load(&path);
    assert_eq!(
        loaded,
        Settings::default(),
        "invalid UTF-8 anywhere currently discards the whole file"
    );
}
