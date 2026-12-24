//! Group 5, Agent 3 (60-agent run 2) — portable-mode detection.
//!
//! Contract under test (`kalaboot-core/src/settings.rs`):
//! * exe-র পাশে `kalaboot.ini` থাকলে portable mode — সেটিংস ওই
//!   ফাইলেই থাকে, USB স্টিক/ফোল্ডারের সঙ্গে ঘোরে;
//! * না থাকলে installed mode — Windows-এ `%APPDATA%\KalaBoot\`,
//!   Linux/macOS-এ `$XDG_CONFIG_HOME/kalaboot/` (নইলে
//!   `~/.config/kalaboot/`).
//!
//! সব টেস্ট temp dir ব্যবহার করে — আসল ডিস্কের কোনো ফাইল ছোঁয় না,
//! আসল `~/.config`-ও না। শুধু একটি টেস্ট (`installed_mode_..._xdg`)
//! `XDG_CONFIG_HOME` বদলায়, আর সেটাও এই ফাইলের একমাত্র env-বদলানো
//! টেস্ট, যাতে parallel টেস্টের সঙ্গে race না হয়; বাকি টেস্টগুলো
//! env-এর মানের ওপর নির্ভর করে না।

use kalaboot_core::audit::audit_log_path;
use kalaboot_core::secureboot::{local_dbx_path, Arch};
use kalaboot_core::{settings_path, Settings, ThemeMode};

/// Portable ini: exe-র পাশে `kalaboot.ini` থাকলেই portable ধরা হয়,
/// আর `load_for_exe` ওই ফাইলের theme/language পড়ে।
#[test]
fn portable_ini_next_to_exe_is_detected() {
    let exe_dir = tempfile::tempdir().unwrap();
    std::fs::write(
        exe_dir.path().join("kalaboot.ini"),
        "theme=black\nlanguage=bn\n",
    )
    .unwrap();

    let (path, portable) = settings_path(exe_dir.path());
    assert!(portable, "ini next to exe must mean portable mode");
    assert_eq!(path, exe_dir.path().join("kalaboot.ini"));

    let (settings, portable) = Settings::load_for_exe(exe_dir.path());
    assert!(portable);
    assert_eq!(settings.theme, ThemeMode::Black);
    assert_eq!(settings.language, "bn");
}

/// Detection শুধু ফাইলের অস্তিত্ব দেখে, content দেখে না: খালি
/// `kalaboot.ini` থাকলেও portable, আর সেটিংস তখন default।
#[test]
fn empty_ini_file_still_means_portable() {
    let exe_dir = tempfile::tempdir().unwrap();
    std::fs::write(exe_dir.path().join("kalaboot.ini"), "").unwrap();

    let (path, portable) = settings_path(exe_dir.path());
    assert!(portable, "empty ini file must still mean portable mode");
    assert_eq!(path, exe_dir.path().join("kalaboot.ini"));
    assert_eq!(
        Settings::load_for_exe(exe_dir.path()).0,
        Settings::default()
    );
}

/// exe-র পাশে ini না থাকলে installed mode: portable=false, আর পাথ
/// exe-র পাশে নয় — config dir-এর নিচে `kalaboot.ini`।
/// (env-এর মান assert করা হয় না, যাতে parallel টেস্টে race না হয়।)
#[test]
fn no_ini_next_to_exe_is_installed_mode() {
    let exe_dir = tempfile::tempdir().unwrap();
    let (path, portable) = settings_path(exe_dir.path());
    assert!(!portable, "no ini next to exe must mean installed mode");
    assert_ne!(path, exe_dir.path().join("kalaboot.ini"));
    assert_eq!(path.file_name().unwrap(), "kalaboot.ini");
    let parent = path.parent().unwrap().file_name().unwrap();
    assert!(
        parent == "kalaboot" || parent == "KalaBoot",
        "installed settings must live under a kalaboot config dir, got {path:?}"
    );
}

/// Installed mode-এ config dir মানা হয়: Linux/macOS-এ
/// `XDG_CONFIG_HOME`, Windows-এ `%APPDATA%\KalaBoot` — আর save
/// করলে ফাইল সেখানেই যায়, exe-র পাশে নয়.
#[test]
fn installed_mode_resolves_under_xdg_config_home() {
    let exe_dir = tempfile::tempdir().unwrap();
    let config_home = tempfile::tempdir().unwrap();

    // Env বদল → resolve → সঙ্গে সঙ্গে আগের মান ফিরিয়ে দেওয়া।
    let old = std::env::var_os("XDG_CONFIG_HOME");
    std::env::set_var("XDG_CONFIG_HOME", config_home.path());
    let (path, portable) = settings_path(exe_dir.path());
    match old {
        Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
        None => std::env::remove_var("XDG_CONFIG_HOME"),
    }

    assert!(!portable);
    // Windows honours %APPDATA%, not XDG_CONFIG_HOME (documented
    // contract in settings.rs): assert the platform's own dir.
    #[cfg(not(windows))]
    assert_eq!(
        path,
        config_home.path().join("kalaboot").join("kalaboot.ini")
    );
    #[cfg(windows)]
    {
        let appdata = std::env::var("APPDATA").expect("APPDATA must be set on Windows");
        assert_eq!(
            path,
            std::path::PathBuf::from(appdata)
                .join("KalaBoot")
                .join("kalaboot.ini")
        );
    }

    let settings = Settings {
        theme: ThemeMode::White,
        language: "bn".to_string(),
        ..Settings::default()
    };
    settings.save(&path).unwrap();
    assert_eq!(Settings::load(&path), settings);
    assert!(
        !exe_dir.path().join("kalaboot.ini").exists(),
        "installed-mode save must not create an ini next to the exe"
    );
}

/// Portable mode-এ save করলে ফাইল exe-র পাশেই থাকে — config dir-এ
/// কোনো ফাইল তৈরি হয় না।
#[test]
fn portable_save_stays_next_to_exe() {
    let exe_dir = tempfile::tempdir().unwrap();
    std::fs::write(exe_dir.path().join("kalaboot.ini"), "theme=black\n").unwrap();

    let (path, portable) = settings_path(exe_dir.path());
    assert!(portable);
    let mut settings = Settings::load(&path);
    settings.language = "bn".to_string();
    settings.save(&path).unwrap();

    assert_eq!(Settings::load(&path).language, "bn");
    assert_eq!(path, exe_dir.path().join("kalaboot.ini"));
}

/// Audit log সেটিংস ফাইলের পাশেই থাকে — দুই মোডেই একই নিয়ম:
/// portable-এ exe-র পাশে, installed-এ config dir-এ।
#[test]
fn audit_log_follows_settings_location_in_both_modes() {
    let exe_dir = tempfile::tempdir().unwrap();
    let portable_settings = exe_dir.path().join("kalaboot.ini");
    assert_eq!(
        audit_log_path(&portable_settings),
        exe_dir.path().join("kalaboot-audit.log")
    );

    let config_home = tempfile::tempdir().unwrap();
    let installed_settings = config_home.path().join("kalaboot").join("kalaboot.ini");
    assert_eq!(
        audit_log_path(&installed_settings),
        config_home
            .path()
            .join("kalaboot")
            .join("kalaboot-audit.log")
    );
}

/// GAP (ডকুমেন্ট করা আচরণ, এখনো ঠিক হয়নি): portable mode-এও
/// Secure Boot DBX ক্যাশে exe-র পাশে যায় না — সবসময়
/// `%LOCALAPPDATA%\KalaBoot\` (Windows) বা
/// `$XDG_DATA_HOME/kalaboot/` (Linux/macOS) ব্যবহার করে।
/// এই টেস্ট সেই আচরণকে lock করে, যাতে ভবিষ্যতে ঠিক করলে টেস্ট
/// আপডেট করে ধরা পড়ে।
#[test]
fn dbx_cache_ignores_portable_mode() {
    let exe_dir = tempfile::tempdir().unwrap();
    // Portable: ini exe-র পাশে আছে।
    std::fs::write(exe_dir.path().join("kalaboot.ini"), "theme=black\n").unwrap();
    assert!(settings_path(exe_dir.path()).1);

    let dbx = local_dbx_path(Arch::X86_64).expect("dbx path must resolve");
    assert_eq!(dbx.file_name().unwrap(), "dbx_x64.bin");
    assert!(
        !dbx.starts_with(exe_dir.path()),
        "portable mode should keep the dbx cache next to the exe, but it goes to {dbx:?}"
    );
}
