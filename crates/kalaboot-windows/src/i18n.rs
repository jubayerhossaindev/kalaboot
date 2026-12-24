//! Localization — the single source for user-visible strings.
//!
//! Rufus keeps its strings in `localization.c` / `localization_data.h`;
//! this is the KalaBoot equivalent: one `en` + `bn` (Bengali) table,
//! looked up with [`t`]. No user-visible label may be hard-coded in
//! `app.rs` / `dialogs.rs` — new strings go here first, in both
//! languages, or the `all_keys_have_both_languages` test fails.
//!
//! Dynamic messages (log lines, error text, status line) are localized
//! too: the table entries use `%s` placeholders and [`t1`] / [`t2`]
//! substitute them (Rufus `lmprintf` style). For any of the 38 Rufus
//! locales, [`t_code`] looks the string up in the Rufus locale table
//! (`locales.rs`, Group C's `.loc` data) via [`rufus_key_for`]; Bengali
//! always uses KalaBoot's own `bn` table.
//!
//! Pure Rust (no Win32 dependency) so the table is unit-tested on Linux.

/// UI language. `App.language` / dialog settings store the `"en"` /
/// `"bn"` code; this enum is the typed form of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Bn,
}

impl Lang {
    /// `"bn"` (and common aliases) → Bengali; anything else → English.
    pub fn from_code(code: &str) -> Lang {
        match code.trim().to_ascii_lowercase().as_str() {
            "bn" | "bd" | "bengali" | "bangla" => Lang::Bn,
            _ => Lang::En,
        }
    }

    /// Only used by tests for now (settings persistence will use it
    /// when the language choice is saved to disk).
    #[cfg(test)]
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Bn => "bn",
        }
    }
}

/// Look up a UI string. Unknown keys fall back to the key itself so a
/// missing entry is visible (and fails the coverage test) instead of
/// silently showing nothing.
pub fn t(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        // -- Main window -----------------------------------------------
        (Lang::En, "subtitle") => "Bootable USB Creator",
        (Lang::Bn, "subtitle") => "বুটেবল ইউএসবি ক্রিয়েটর",
        (Lang::En, "device") => "Device",
        (Lang::Bn, "device") => "ডিভাইস",
        (Lang::En, "section_drive_properties") => "Drive Properties",
        (Lang::Bn, "section_drive_properties") => "ড্রাইভ প্রোপার্টিজ",
        (Lang::En, "section_format_options") => "Format Options",
        (Lang::Bn, "section_format_options") => "ফরম্যাট অপশন",
        (Lang::En, "boot_selection") => "Boot selection",
        (Lang::Bn, "boot_selection") => "বুট নির্বাচন",
        (Lang::En, "select") => "SELECT",
        (Lang::Bn, "select") => "নির্বাচন",
        (Lang::En, "boot_placeholder") => "Disk or ISO image (Please select)",
        (Lang::Bn, "boot_placeholder") => "ডিস্ক বা ISO ইমেজ (নির্বাচন করুন)",
        (Lang::En, "image_option") => "Image option",
        (Lang::Bn, "image_option") => "ইমেজ অপশন",
        (Lang::En, "std_win_install") => "Standard Windows installation",
        (Lang::Bn, "std_win_install") => "স্ট্যান্ডার্ড Windows ইনস্টলেশন",
        (Lang::En, "std_install") => "Standard installation",
        (Lang::Bn, "std_install") => "স্ট্যান্ডার্ড ইনস্টলেশন",
        (Lang::En, "dd_image") => "DD Image (raw copy)",
        (Lang::Bn, "dd_image") => "DD ইমেজ (র কপি)",
        (Lang::En, "partition_scheme") => "Partition scheme",
        (Lang::Bn, "partition_scheme") => "পার্টিশন স্কিম",
        (Lang::En, "target_system") => "Target system",
        (Lang::Bn, "target_system") => "টার্গেট সিস্টেম",
        (Lang::En, "show_adv_drive") => "⌃  Show advanced drive properties",
        (Lang::Bn, "show_adv_drive") => "⌃  উন্নত ড্রাইভ বৈশিষ্ট্য দেখান",
        (Lang::En, "hide_adv_drive") => "⌄  Hide advanced drive properties",
        (Lang::Bn, "hide_adv_drive") => "⌄  উন্নত ড্রাইভ বৈশিষ্ট্য লুকান",
        (Lang::En, "show_adv_format") => "⌄  Show advanced format options",
        (Lang::Bn, "show_adv_format") => "⌄  উন্নত ফরম্যাট অপশন দেখান",
        (Lang::En, "volume_label") => "Volume label",
        (Lang::Bn, "volume_label") => "ভলিউম লেবেল",
        (Lang::En, "file_system") => "File system",
        (Lang::Bn, "file_system") => "ফাইল সিস্টেম",
        (Lang::En, "cluster_size") => "Cluster size",
        (Lang::Bn, "cluster_size") => "ক্লাস্টার সাইজ",
        (Lang::En, "hide_adv_format") => "⌃  Hide advanced format options",
        (Lang::Bn, "hide_adv_format") => "⌃  উন্নত ফরম্যাট অপশন লুকান",
        (Lang::En, "quick_format") => "Quick format",
        (Lang::Bn, "quick_format") => "কুইক ফরম্যাট",
        (Lang::En, "extended_label") => "Create extended label and icon files",
        (Lang::Bn, "extended_label") => "এক্সটেন্ডেড লেবেল ও আইকন ফাইল তৈরি করুন",
        (Lang::En, "bad_blocks") => "Check device for bad blocks",
        (Lang::Bn, "bad_blocks") => "ডিভাইসে খারাপ ব্লক পরীক্ষা করুন",
        (Lang::En, "bad_passes_1") => "Bad blocks: 1 pass",
        (Lang::Bn, "bad_passes_1") => "খারাপ ব্লক: 1 পাস",
        (Lang::En, "bad_passes_2") => "Bad blocks: 2 passes",
        (Lang::Bn, "bad_passes_2") => "খারাপ ব্লক: 2 পাস",
        (Lang::En, "bad_passes_4") => "Bad blocks: 4 passes",
        (Lang::Bn, "bad_passes_4") => "খারাপ ব্লক: 4 পাস",
        (Lang::En, "verify_select") => "SHA-256: select an ISO to verify",
        (Lang::Bn, "verify_select") => "SHA-256: যাচাই করতে একটি ISO নির্বাচন করুন",
        (Lang::En, "start") => "START",
        (Lang::Bn, "start") => "শুরু",
        (Lang::En, "cancel") => "CANCEL",
        (Lang::Bn, "cancel") => "বাতিল",
        (Lang::En, "danger_blocked") => {
            "BLOCKED — SYSTEM DISK\r\nThis disk holds the operating system. KalaBoot will never write to it. Choose another device."
        }
        (Lang::Bn, "danger_blocked") => {
            "ব্লক করা হয়েছে — সিস্টেম ডিস্ক\r\nএই ডিস্কে অপারেটিং সিস্টেম আছে। KalaBoot এতে কখনও লিখবে না। অন্য ডিভাইস বেছে নিন।"
        }
        // -- Shared dialog buttons --------------------------------------
        (Lang::En, "ok") => "OK",
        (Lang::Bn, "ok") => "ঠিক আছে",
        (Lang::En, "close") => "Close",
        (Lang::Bn, "close") => "বন্ধ করুন",
        // -- WARNING dialog ---------------------------------------------
        (Lang::En, "warning_title") => "WARNING — KalaBoot",
        (Lang::Bn, "warning_title") => "সতর্কতা — KalaBoot",
        (Lang::En, "warning_header") => "  WARNING",
        (Lang::Bn, "warning_header") => "  সতর্কতা",
        (Lang::En, "warning_destroy") => "ALL DATA ON THE SELECTED DISK WILL BE DESTROYED.",
        (Lang::Bn, "warning_destroy") => "নির্বাচিত ডিস্কের সব ডেটা ধ্বংস হয়ে যাবে।",
        (Lang::En, "warning_undone") => {
            "This cannot be undone. Check the disk name, size and serial above."
        }
        (Lang::Bn, "warning_undone") => {
            "এটি ফেরানো যাবে না। উপরে ডিস্কের নাম, আকার ও সিরিয়াল যাচাই করুন।"
        }
        // -- Windows User Experience dialog ------------------------------
        (Lang::En, "wue_title") => "Windows User Experience",
        (Lang::Bn, "wue_title") => "Windows ব্যবহারকারী অভিজ্ঞতা",
        (Lang::En, "wue_intro") => {
            "Windows 11 setup options (optional). These install Windows in an\n\"unsupported\" way — Microsoft may not offer updates for it."
        }
        (Lang::Bn, "wue_intro") => {
            "Windows 11 সেটআপ অপশন (ঐচ্ছিক)। এগুলো Windows ইনস্টল করে\n\"অসমর্থিত\" উপায়ে — Microsoft আপডেট নাও দিতে পারে।"
        }
        (Lang::En, "wue_bypass") => "Remove requirement for 4GB+ RAM, Secure Boot and TPM 2.0",
        (Lang::Bn, "wue_bypass") => "4GB+ RAM, Secure Boot ও TPM 2.0-এর শর্ত তুলে দিন",
        (Lang::En, "wue_online") => "Remove requirement for an online Microsoft account",
        (Lang::Bn, "wue_online") => "অনলাইন Microsoft অ্যাকাউন্টের শর্ত তুলে দিন",
        (Lang::En, "wue_local") => "Create a local account with username:",
        (Lang::Bn, "wue_local") => "ব্যবহারকারীর নাম দিয়ে লোকাল অ্যাকাউন্ট তৈরি করুন:",
        (Lang::En, "wue_regional") => "Set regional options to the same values as this user's",
        (Lang::Bn, "wue_regional") => "আঞ্চলিক অপশন এই ব্যবহারকারীর মতোই রাখুন",
        (Lang::En, "wue_privacy") => "Disable data collection (skip privacy questions)",
        (Lang::Bn, "wue_privacy") => "ডেটা সংগ্রহ বন্ধ করুন (গোপনীয়তা প্রশ্ন এড়িয়ে যান)",
        (Lang::En, "wue_bitlocker") => "Disable BitLocker automatic device encryption",
        (Lang::Bn, "wue_bitlocker") => "BitLocker স্বয়ংক্রিয় ডিভাইস এনক্রিপশন বন্ধ করুন",
        (Lang::En, "wue_cpu_note") => {
            "Note: the CPU requirement (POPCNT / SSE4.2, Windows 11 24H2+)\ncannot be bypassed — by Rufus or by KalaBoot."
        }
        (Lang::Bn, "wue_cpu_note") => {
            "নোট: CPU-এর শর্ত (POPCNT / SSE4.2, Windows 11 24H2+)\nকোনোভাবেই এড়ানো যায় না — Rufus বা KalaBoot, কোনোটাতেই নয়।"
        }
        // -- Checksum dialog ---------------------------------------------
        (Lang::En, "checksum_title") => "Checksum — KalaBoot",
        (Lang::Bn, "checksum_title") => "চেকসাম — KalaBoot",
        (Lang::En, "copy_sha256") => "Copy SHA-256",
        // "SHA-256 কপি করুন" is ~100 px at 12 px and clips in the
        // 88 px Copy button next to the SHA-256 row; "SHA-256 কপি"
        // (~70 px) fits.
        (Lang::Bn, "copy_sha256") => "SHA-256 কপি",
        (Lang::En, "checksum_note") => {
            "All four checksums are computed in one streaming pass when the ISO is verified."
        }
        (Lang::Bn, "checksum_note") => {
            "ISO যাচাই করার সময় চারটি চেকসামই একবারে হিসাব করা হয়।"
        }
        // -- Settings dialog ----------------------------------------------
        (Lang::En, "settings_title") => "Settings — KalaBoot",
        (Lang::Bn, "settings_title") => "সেটিংস — KalaBoot",
        (Lang::En, "settings_theme") => "Theme",
        (Lang::Bn, "settings_theme") => "থিম",
        (Lang::En, "settings_language") => "Language",
        (Lang::Bn, "settings_language") => "ভাষা",
        (Lang::En, "settings_telemetry") => "Send anonymous telemetry (off by default)",
        (Lang::Bn, "settings_telemetry") => "অজ্ঞাত টেলিমেট্রি পাঠান (ডিফল্ট বন্ধ)",
        (Lang::En, "theme_system") => "System (follow Windows)",
        (Lang::Bn, "theme_system") => "সিস্টেম (Windows অনুসরণ করুন)",
        (Lang::En, "theme_black") => "Black",
        (Lang::Bn, "theme_black") => "কালো",
        (Lang::En, "theme_white") => "White",
        (Lang::Bn, "theme_white") => "সাদা",
        (Lang::En, "lang_english") => "English",
        (Lang::Bn, "lang_english") => "English",
        (Lang::En, "lang_bengali") => "বাংলা (Bengali)",
        (Lang::Bn, "lang_bengali") => "বাংলা (Bengali)",
        // -- Log / status lines (localization.c lmprintf / PrintStatus) --
        (Lang::En, "log_starting") => "Starting KalaBoot",
        (Lang::Bn, "log_starting") => "KalaBoot শুরু হচ্ছে",
        (Lang::En, "log_device_found") => "Device found: %s",
        (Lang::Bn, "log_device_found") => "ডিভাইস পাওয়া গেছে: %s",
        (Lang::En, "log_formatting") => "Formatting %s (%s)...",
        (Lang::Bn, "log_formatting") => "%s (%s) ফরম্যাট করা হচ্ছে...",
        (Lang::En, "log_copying") => "Copying files...",
        (Lang::Bn, "log_copying") => "ফাইল কপি করা হচ্ছে...",
        (Lang::En, "log_writing") => "Writing image to device...",
        (Lang::Bn, "log_writing") => "ডিভাইসে ইমেজ লেখা হচ্ছে...",
        (Lang::En, "log_verifying") => "Verifying written data...",
        (Lang::Bn, "log_verifying") => "লেখা ডেটা যাচাই করা হচ্ছে...",
        (Lang::En, "log_checksum_ok") => "Checksum verified.",
        (Lang::Bn, "log_checksum_ok") => "চেকসাম যাচাই হয়েছে।",
        (Lang::En, "log_checksum_mismatch") => "Checksum mismatch!",
        (Lang::Bn, "log_checksum_mismatch") => "চেকসাম মিলছে না!",
        (Lang::En, "log_bad_blocks") => "Checking device for bad blocks...",
        (Lang::Bn, "log_bad_blocks") => "ডিভাইসে খারাপ ব্লক পরীক্ষা করা হচ্ছে...",
        (Lang::En, "log_creating_partition") => "Creating partition %s...",
        (Lang::Bn, "log_creating_partition") => "পার্টিশন তৈরি করা হচ্ছে %s...",
        (Lang::En, "log_downloading") => "Downloading %s",
        (Lang::Bn, "log_downloading") => "%s ডাউনলোড করা হচ্ছে",
        (Lang::En, "log_update_available") => "A newer version is available.",
        (Lang::Bn, "log_update_available") => "একটি নতুন সংস্করণ পাওয়া গেছে।",
        (Lang::En, "log_no_update") => "You are using the latest version.",
        (Lang::Bn, "log_no_update") => "আপনি সর্বশেষ সংস্করণ ব্যবহার করছেন।",
        (Lang::En, "log_done") => "Done.",
        (Lang::Bn, "log_done") => "সম্পন্ন হয়েছে।",
        (Lang::En, "log_failed") => "Operation failed: %s",
        (Lang::Bn, "log_failed") => "কাজ ব্যর্থ হয়েছে: %s",
        (Lang::En, "log_cancelled") => "Operation cancelled by user.",
        (Lang::Bn, "log_cancelled") => "ব্যবহারকারী কাজ বাতিল করেছেন।",
        (Lang::En, "status_ready") => "Ready",
        (Lang::Bn, "status_ready") => "প্রস্তুত",
        (Lang::En, "status_working") => "Working...",
        (Lang::Bn, "status_working") => "কাজ চলছে...",
        (Lang::En, "status_done") => "Done",
        (Lang::Bn, "status_done") => "সম্পন্ন",
        (Lang::En, "status_error") => "Error",
        (Lang::Bn, "status_error") => "ত্রুটি",
        // -- Log lines wired into app.rs (BootCheck / write flow) ------
        (Lang::En, "log_ready") => "KalaBoot %s — Ready.",
        (Lang::Bn, "log_ready") => "KalaBoot %s — প্রস্তুত।",
        (Lang::En, "log_not_admin") => {
            "Not running as administrator — writing to disks may fail."
        }
        (Lang::Bn, "log_not_admin") => {
            "অ্যাডমিনিস্ট্রেটর হিসেবে চলছে না — ডিস্কে লেখা ব্যর্থ হতে পারে।"
        }
        (Lang::En, "log_iso_selected") => "Selected ISO: %s",
        (Lang::Bn, "log_iso_selected") => "ISO নির্বাচিত হয়েছে: %s",
        (Lang::En, "log_iso_analysed") => "ISO analysed: %s",
        (Lang::Bn, "log_iso_analysed") => "ISO বিশ্লেষণ হয়েছে: %s",
        (Lang::En, "log_sha256_pass") => "SHA-256: PASS",
        (Lang::Bn, "log_sha256_pass") => "SHA-256: সফল",
        (Lang::En, "log_sha256_failed") => "SHA-256: FAILED",
        (Lang::Bn, "log_sha256_failed") => "SHA-256: ব্যর্থ",
        (Lang::En, "log_write_failed") => "Write failed: %s",
        (Lang::Bn, "log_write_failed") => "লেখা ব্যর্থ হয়েছে: %s",
        (Lang::En, "log_write_cancelled") => "Write cancelled.",
        (Lang::Bn, "log_write_cancelled") => "লেখা বাতিল হয়েছে।",
        (Lang::En, "log_verify_pass") => "Verify after write: PASSED",
        (Lang::Bn, "log_verify_pass") => "লেখার পর যাচাই: সফল",
        (Lang::En, "log_verify_failed") => "Verify after write: FAILED",
        (Lang::Bn, "log_verify_failed") => "লেখার পর যাচাই: ব্যর্থ",
        (Lang::En, "log_devices_found") => "%s device(s) found.",
        (Lang::Bn, "log_devices_found") => "%sটি ডিভাইস পাওয়া গেছে।",
        (Lang::En, "log_blocked_system_disk") => {
            "System disk selected — writing is blocked."
        }
        (Lang::Bn, "log_blocked_system_disk") => {
            "সিস্টেম ডিস্ক নির্বাচিত হয়েছে — লেখা বন্ধ আছে।"
        }
        (Lang::En, "log_theme_changed") => "Theme: %s",
        (Lang::Bn, "log_theme_changed") => "থিম: %s",
        // -- About / license dialogs ------------------------------------
        (Lang::En, "about_title") => "About KalaBoot",
        (Lang::Bn, "about_title") => "KalaBoot সম্পর্কে",
        (Lang::En, "about_version") => "KalaBoot version %s",
        (Lang::Bn, "about_version") => "KalaBoot সংস্করণ %s",
        (Lang::En, "about_blurb") => {
            "KalaBoot creates bootable USB drives from ISO images — a free, open-source (GPLv3) port of Rufus, written in Rust."
        }
        (Lang::Bn, "about_blurb") => {
            "KalaBoot ISO ইমেজ থেকে বুটেবল USB ড্রাইভ তৈরি করে — Rufus-এর একটি বিনামূল্যের, ওপেন-সোর্স (GPLv3) পোর্ট, Rust-এ লেখা।"
        }
        (Lang::En, "about_license") => "License (GPLv3)",
        (Lang::Bn, "about_license") => "লাইসেন্স (GPLv3)",
        (Lang::En, "about_website") => "Website: https://kalaboot.org",
        (Lang::Bn, "about_website") => "ওয়েবসাইট: https://kalaboot.org",
        (Lang::En, "license_title") => "License — KalaBoot",
        (Lang::Bn, "license_title") => "লাইসেন্স — KalaBoot",
        // -- Update / FIDO dialogs ---------------------------------------
        (Lang::En, "update_title") => "Check for updates",
        (Lang::Bn, "update_title") => "আপডেট পরীক্ষা করুন",
        (Lang::En, "update_check_now") => "Check now",
        // "এখনই পরীক্ষা করুন" is ~97 px at 12 px and clips in the
        // 88 px Check Now button; "যাচাই করুন" (~57 px) fits.
        (Lang::Bn, "update_check_now") => "যাচাই করুন",
        (Lang::En, "update_include_betas") => "Include beta versions",
        (Lang::Bn, "update_include_betas") => "বিটা সংস্করণ অন্তর্ভুক্ত করুন",
        (Lang::En, "update_never") => "Never",
        (Lang::Bn, "update_never") => "কখনও নয়",
        (Lang::En, "update_daily") => "Daily",
        (Lang::Bn, "update_daily") => "প্রতিদিন",
        (Lang::En, "update_weekly") => "Weekly",
        (Lang::Bn, "update_weekly") => "প্রতি সপ্তাহে",
        (Lang::En, "update_monthly") => "Monthly",
        (Lang::Bn, "update_monthly") => "প্রতি মাসে",
        (Lang::En, "update_yes") => "Yes",
        (Lang::Bn, "update_yes") => "হ্যাঁ",
        (Lang::En, "update_no") => "No",
        (Lang::Bn, "update_no") => "না",
        // "Settings" groupbox title in the update dialog (Rufus
        // `IDS_UPDATE_SETTINGS_GRP`).
        (Lang::En, "update_settings_group") => "Settings",
        (Lang::Bn, "update_settings_group") => "সেটিংস",
        // Policy box of the update dialog (Rufus `IDD_UPDATE_POLICY`
        // `IDC_POLICY`): what the update check does. The check only
        // downloads the small version file at kalaboot.org and compares
        // it with the running version — no personal information is sent.
        (Lang::En, "update_policy_text") => "KalaBoot can check for new versions at kalaboot.org. The check downloads a small version file and compares it with the version you are running. No personal information is sent, and the check only runs as often as you choose below.",
        (Lang::Bn, "update_policy_text") => "KalaBoot kalaboot.org থেকে নতুন সংস্করণ পরীক্ষা করতে পারে। এই পরীক্ষায় একটি ছোট সংস্করণ ফাইল ডাউনলোড করে বর্তমান সংস্করণের সঙ্গে তুলনা করা হয়। কোনো ব্যক্তিগত তথ্য পাঠানো হয় না, এবং নিচে নির্বাচিত সময় অনুযায়ীই শুধু পরীক্ষা চলে।",
        (Lang::En, "fido_title") => "FIDO — Windows ISO download",
        (Lang::Bn, "fido_title") => "FIDO — Windows ISO ডাউনলোড",
        (Lang::En, "fido_unavailable") => {
            "FIDO is unavailable (PowerShell or network check failed)."
        }
        (Lang::Bn, "fido_unavailable") => {
            "FIDO পাওয়া যাচ্ছে না (PowerShell বা নেটওয়ার্ক পরীক্ষা ব্যর্থ হয়েছে)।"
        }
        (Lang::En, "fido_downloading") => "Downloading FIDO script...",
        (Lang::Bn, "fido_downloading") => "FIDO স্ক্রিপ্ট ডাউনলোড করা হচ্ছে...",
        (Lang::En, "selection_title") => "Choose an option",
        (Lang::Bn, "selection_title") => "একটি অপশন বেছে নিন",
        (Lang::En, "list_title") => "Select",
        (Lang::Bn, "list_title") => "নির্বাচন করুন",
        // -- Accessible names (icon-row buttons, START / CANCEL) --------
        (Lang::En, "acc_save_log") => "Save log",
        (Lang::Bn, "acc_save_log") => "লগ সংরক্ষণ করুন",
        (Lang::En, "acc_show_checksums") => "Show checksums",
        (Lang::Bn, "acc_show_checksums") => "চেকসাম দেখান",
        (Lang::En, "acc_settings") => "Settings",
        (Lang::Bn, "acc_settings") => "সেটিংস",
        (Lang::En, "acc_refresh") => "Refresh devices",
        (Lang::Bn, "acc_refresh") => "ডিভাইস রিফ্রেশ করুন",
        (Lang::En, "acc_language") => "Select language",
        (Lang::Bn, "acc_language") => "ভাষা নির্বাচন করুন",
        (Lang::En, "acc_theme") => "Toggle theme",
        (Lang::Bn, "acc_theme") => "থিম পরিবর্তন করুন",
        (Lang::En, "acc_start") => "Start",
        (Lang::Bn, "acc_start") => "শুরু",
        (Lang::En, "acc_cancel") => "Cancel",
        (Lang::Bn, "acc_cancel") => "বাতিল",
        // -- Status line (state.rs) ---------------------------------------
        (Lang::En, "status_devices_found") => "%s device(s) found",
        (Lang::Bn, "status_devices_found") => "%sটি ডিভাইস পাওয়া গেছে",
        (Lang::En, "status_remaining") => "%s remaining",
        (Lang::Bn, "status_remaining") => "%s বাকি",
        (Lang::En, "status_calculating") => "calculating…",
        (Lang::Bn, "status_calculating") => "হিসাব করা হচ্ছে…",
        // -- BootCheck notifications --------------------------------------
        (Lang::En, "bootcheck_no_device") => "No device selected.",
        (Lang::Bn, "bootcheck_no_device") => "কোনো ডিভাইস নির্বাচিত হয়নি।",
        (Lang::En, "bootcheck_size_too_large") => {
            "The image is too large for the selected device."
        }
        (Lang::Bn, "bootcheck_size_too_large") => {
            "ইমেজটি নির্বাচিত ডিভাইসের জন্য অনেক বড়।"
        }
        (Lang::En, "bootcheck_not_bootable") => "The image is not bootable.",
        (Lang::Bn, "bootcheck_not_bootable") => "ইমেজটি বুটেবল নয়।",
        (Lang::En, "bootcheck_sb_revoked") => {
            "This image contains a bootloader that has been revoked by Secure Boot. Continue anyway?"
        }
        (Lang::Bn, "bootcheck_sb_revoked") => {
            "এই ইমেজে এমন একটি বুটলোডার আছে যা Secure Boot প্রত্যাহার করেছে। তবুও এগিয়ে যাবেন?"
        }
        (Lang::En, "bootcheck_iso_choice") => {
            "This image can be written in ISO mode or as a raw DD image. Choose how to write it."
        }
        (Lang::Bn, "bootcheck_iso_choice") => {
            "এই ইমেজটি ISO মোডে অথবা র DD ইমেজ হিসেবে লেখা যায়। কীভাবে লিখবেন তা বেছে নিন।"
        }
        (Lang::En, "bootcheck_iso_mode") => "ISO mode (recommended)",
        (Lang::Bn, "bootcheck_iso_mode") => "ISO মোড (প্রস্তাবিত)",
        (Lang::En, "bootcheck_esp_mode") => "Create an EFI System Partition (ESP)",
        (Lang::Bn, "bootcheck_esp_mode") => "EFI System Partition (ESP) তৈরি করুন",
        (Lang::En, "bootcheck_dd_mode") => "DD mode (raw copy)",
        (Lang::Bn, "bootcheck_dd_mode") => "DD মোড (র কপি)",
        (Lang::En, "bootcheck_esp_offer") => {
            "This image can use an EFI System Partition. Create one?"
        }
        (Lang::Bn, "bootcheck_esp_offer") => {
            "এই ইমেজটি EFI System Partition ব্যবহার করতে পারে। একটি তৈরি করবেন?"
        }
        (Lang::En, "bootcheck_esp_create") => "Create EFI System Partition",
        (Lang::Bn, "bootcheck_esp_create") => "EFI System Partition তৈরি করুন",
        (Lang::En, "bootcheck_esp_skip") => "Continue without ESP",
        (Lang::Bn, "bootcheck_esp_skip") => "ESP ছাড়াই এগিয়ে যান",
        (Lang::En, "bootcheck_wintogo_ntfs") => {
            "Windows To Go requires NTFS. Change the file system to NTFS first."
        }
        (Lang::Bn, "bootcheck_wintogo_ntfs") => {
            "Windows To Go-এর জন্য NTFS প্রয়োজন। প্রথমে ফাইল সিস্টেম NTFS করুন।"
        }
        (Lang::En, "wintogo_old_build") => {
            "Windows To Go on a removable GPT drive needs Windows 10 build 15000 or later. This image is older, so the drive may not boot."
        }
        (Lang::Bn, "wintogo_old_build") => {
            "অপসারণযোগ্য GPT ড্রাইভে Windows To Go-এর জন্য Windows 10 বিল্ড 15000 বা তার পরের সংস্করণ প্রয়োজন। এই ইমেজটি পুরনো, তাই ড্রাইভটি বুট নাও হতে পারে।"
        }
        (Lang::En, "wintogo_wpp_notice") => {
            "This Windows build (17763) writes extra boot diagnostics (WppRecorder). Windows To Go will still work."
        }
        (Lang::Bn, "wintogo_wpp_notice") => {
            "এই Windows বিল্ডটি (17763) অতিরিক্ত বুট ডায়াগনস্টিক লেখে (WppRecorder)। Windows To Go তবুও কাজ করবে।"
        }
        (Lang::En, "bootcheck_download_prompt") => "Download %s now?",
        (Lang::Bn, "bootcheck_download_prompt") => "%s এখনই ডাউনলোড করবেন?",
        (Lang::En, "bootcheck_download_failed") => "Download failed: %s",
        (Lang::Bn, "bootcheck_download_failed") => "ডাউনলোড ব্যর্থ হয়েছে: %s",
        (Lang::En, "bootcheck_cancelled") => "Boot check cancelled — nothing was written.",
        (Lang::Bn, "bootcheck_cancelled") => "বুট পরীক্ষা বাতিল হয়েছে — কিছুই লেখা হয়নি।",
        (Lang::En, "bootcheck_general_error") => "Boot check failed — see the log.",
        (Lang::Bn, "bootcheck_general_error") => "বুট পরীক্ষা ব্যর্থ হয়েছে — লগ দেখুন।",
        (Lang::En, "bootcheck_running") => "Boot check running…",
        (Lang::Bn, "bootcheck_running") => "বুট পরীক্ষা চলছে…",
        (Lang::En, "edition_label") => "Edition",
        (Lang::Bn, "edition_label") => "সংস্করণ",
        (Lang::En, "update_frequency") => "Check for updates:",
        (Lang::Bn, "update_frequency") => "আপডেট পরীক্ষা করুন:",
        (_, key) => {
            debug_assert!(false, "missing i18n key: {key}");
            // Fallback: return the key so the gap is visible at runtime.
            // `key` is not 'static; leak is avoided by returning a
            // static placeholder — the coverage test catches this.
            "?"
        }
    }
}

/// Format a localized string, substituting the first `%s` with
/// `arg` (Rufus `lmprintf` style). Extra `%s` are left as-is;
/// missing `%s` leaves `arg` unused.
pub fn t1(lang: Lang, key: &str, arg: &str) -> String {
    t(lang, key).replacen("%s", arg, 1)
}

/// Format a localized string, substituting the first two `%s` with
/// `a` and `b` in order.
pub fn t2(lang: Lang, key: &str, a: &str, b: &str) -> String {
    let once = t(lang, key).replacen("%s", a, 1);
    once.replacen("%s", b, 1)
}

/// Map a KalaBoot key to the Rufus message/control key that carries
/// the same string in the 38-locale table (`locales.rs`). Only keys
/// verified to exist there are mapped; `None` means "use KalaBoot's
/// own `en` table".
pub fn rufus_key_for(key: &str) -> Option<&'static str> {
    Some(match key {
        "device" => "IDS_DEVICE_TXT",
        "start" => "IDC_START",
        "cancel" => "MSG_007",
        "acc_save_log" => "MSG_313",
        "acc_show_checksums" => "MSG_314",
        "acc_language" => "MSG_315",
        "show_adv_drive" => "MSG_119",
        "show_adv_format" => "MSG_120",
        _ => return None,
    })
}

/// Look up a string for a BCP 47 locale code, with an injected Rufus
/// table lookup (`lookup(code, rufus_key) -> Option<String>`). Bengali
/// always uses KalaBoot's own `bn` table (the Rufus `bn` overlay is
/// partial); other locales try the Rufus table first and fall back to
/// KalaBoot's `en` table. Pure, so it is unit-tested on Linux with a
/// fake lookup.
pub fn t_code_with(code: &str, key: &str, lookup: &dyn Fn(&str, &str) -> Option<String>) -> String {
    if Lang::from_code(code) == Lang::Bn {
        return t(Lang::Bn, key).to_string();
    }
    if let Some(rufus_key) = rufus_key_for(key) {
        if let Some(s) = lookup(code, rufus_key) {
            return s;
        }
    }
    t(Lang::En, key).to_string()
}

/// Look up a string for a BCP 47 locale code in the Rufus locale table
/// (`crate::locales::lookup`, Group C's `.loc` data), with the
/// fallback rules of [`t_code_with`]. Pure — available on every
/// platform, so `LocaleSession::text` uses it on Linux too.
pub fn t_code(code: &str, key: &str) -> String {
    t_code_with(code, key, &|c, k| {
        crate::locales::lookup(c, k).map(|s| s.to_string())
    })
}

/// Every key the UI uses. The coverage test asserts each one resolves
/// to a non-empty, non-placeholder string in both languages.
#[cfg(test)]
pub const ALL_KEYS: &[&str] = &[
    "subtitle",
    "device",
    "section_drive_properties",
    "section_format_options",
    "boot_selection",
    "select",
    "boot_placeholder",
    "image_option",
    "std_win_install",
    "std_install",
    "dd_image",
    "partition_scheme",
    "target_system",
    "show_adv_drive",
    "hide_adv_drive",
    "show_adv_format",
    "volume_label",
    "file_system",
    "cluster_size",
    "hide_adv_format",
    "quick_format",
    "extended_label",
    "bad_blocks",
    "bad_passes_1",
    "bad_passes_2",
    "bad_passes_4",
    "verify_select",
    "start",
    "cancel",
    "danger_blocked",
    "ok",
    "close",
    "warning_title",
    "warning_header",
    "warning_destroy",
    "warning_undone",
    "wue_title",
    "wue_intro",
    "wue_bypass",
    "wue_online",
    "wue_local",
    "wue_regional",
    "wue_privacy",
    "wue_bitlocker",
    "wue_cpu_note",
    "checksum_title",
    "copy_sha256",
    "checksum_note",
    "settings_title",
    "settings_theme",
    "settings_language",
    "settings_telemetry",
    "theme_system",
    "theme_black",
    "theme_white",
    "lang_english",
    "lang_bengali",
    "log_starting",
    "log_device_found",
    "log_formatting",
    "log_copying",
    "log_writing",
    "log_verifying",
    "log_checksum_ok",
    "log_checksum_mismatch",
    "log_bad_blocks",
    "log_creating_partition",
    "log_downloading",
    "log_update_available",
    "log_no_update",
    "log_done",
    "log_failed",
    "log_cancelled",
    "status_ready",
    "status_working",
    "status_done",
    "status_error",
    "log_ready",
    "log_not_admin",
    "log_iso_selected",
    "log_iso_analysed",
    "log_sha256_pass",
    "log_sha256_failed",
    "log_write_failed",
    "log_write_cancelled",
    "log_verify_pass",
    "log_verify_failed",
    "log_devices_found",
    "log_blocked_system_disk",
    "log_theme_changed",
    "about_title",
    "about_version",
    "about_blurb",
    "about_license",
    "about_website",
    "license_title",
    "update_title",
    "update_check_now",
    "update_include_betas",
    "update_never",
    "update_daily",
    "update_weekly",
    "update_monthly",
    "update_yes",
    "update_no",
    "update_policy_text",
    "update_settings_group",
    "fido_title",
    "fido_unavailable",
    "fido_downloading",
    "selection_title",
    "list_title",
    "acc_save_log",
    "acc_show_checksums",
    "acc_settings",
    "acc_refresh",
    "acc_language",
    "acc_theme",
    "acc_start",
    "acc_cancel",
    "status_devices_found",
    "status_remaining",
    "status_calculating",
    "bootcheck_no_device",
    "bootcheck_size_too_large",
    "bootcheck_not_bootable",
    "bootcheck_sb_revoked",
    "bootcheck_iso_choice",
    "bootcheck_iso_mode",
    "bootcheck_esp_mode",
    "bootcheck_dd_mode",
    "bootcheck_esp_offer",
    "bootcheck_esp_create",
    "bootcheck_esp_skip",
    "bootcheck_wintogo_ntfs",
    "wintogo_old_build",
    "wintogo_wpp_notice",
    "bootcheck_download_prompt",
    "bootcheck_download_failed",
    "bootcheck_cancelled",
    "bootcheck_general_error",
    "bootcheck_running",
    "edition_label",
    "update_frequency",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_keys_have_both_languages() {
        for key in ALL_KEYS {
            for lang in [Lang::En, Lang::Bn] {
                let s = t(lang, key);
                assert!(!s.is_empty() && s != "?", "missing {key:?} for {lang:?}");
            }
        }
    }

    #[test]
    fn language_codes() {
        assert_eq!(Lang::from_code("en"), Lang::En);
        assert_eq!(Lang::from_code("bn"), Lang::Bn);
        assert_eq!(Lang::from_code("Bengali"), Lang::Bn);
        assert_eq!(Lang::from_code(""), Lang::En);
        assert_eq!(Lang::from_code("fr"), Lang::En);
        assert_eq!(Lang::Bn.code(), "bn");
    }

    #[test]
    fn placeholders_substitute() {
        assert_eq!(
            t1(Lang::En, "log_device_found", "SanDisk (F:)"),
            "Device found: SanDisk (F:)"
        );
        assert_eq!(
            t1(Lang::Bn, "log_device_found", "SanDisk (F:)"),
            "ডিভাইস পাওয়া গেছে: SanDisk (F:)"
        );
        assert_eq!(
            t2(Lang::En, "log_formatting", "F:", "FAT32"),
            "Formatting F: (FAT32)..."
        );
        assert_eq!(
            t2(Lang::Bn, "log_formatting", "F:", "FAT32"),
            "F: (FAT32) ফরম্যাট করা হচ্ছে..."
        );
        // No placeholder: the argument is dropped, the string is intact.
        assert_eq!(t1(Lang::En, "log_done", "x"), "Done.");
        // One placeholder, two args: only the first is used.
        assert_eq!(
            t2(Lang::En, "log_device_found", "A", "B"),
            "Device found: A"
        );
    }

    #[test]
    fn rufus_locale_wiring() {
        assert_eq!(rufus_key_for("device"), Some("IDS_DEVICE_TXT"));
        assert_eq!(rufus_key_for("start"), Some("IDC_START"));
        assert_eq!(rufus_key_for("cancel"), Some("MSG_007"));
        assert_eq!(rufus_key_for("acc_save_log"), Some("MSG_313"));
        assert_eq!(rufus_key_for("subtitle"), None);
        // Fake Rufus table: fr-FR resolves through it, unknown locales
        // and unmapped keys fall back to KalaBoot's en table.
        let lookup = |code: &str, key: &str| -> Option<String> {
            match (code, key) {
                ("fr-FR", "IDS_DEVICE_TXT") => Some("Périphérique".to_string()),
                ("fr-FR", "IDC_START") => Some("Démarrer".to_string()),
                _ => None,
            }
        };
        assert_eq!(t_code_with("fr-FR", "device", &lookup), "Périphérique");
        assert_eq!(t_code_with("fr-FR", "start", &lookup), "Démarrer");
        assert_eq!(
            t_code_with("fr-FR", "subtitle", &lookup),
            "Bootable USB Creator"
        );
        assert_eq!(t_code_with("xx-YY", "device", &lookup), "Device");
        // Bengali never goes through the Rufus table.
        assert_eq!(t_code_with("bn", "device", &lookup), "ডিভাইস");
    }
}
