# KalaBoot GUI Wiring রিপোর্ট — Dead Code এখন আসলেই কাজ করে

**তারিখ:** ২০২৬-১২-২৪
**সিদ্ধান্ত (ব্যবহারকারী, ২০২৬-১২-২৪ ১৫:০৮):** ~১৪৩টি dead-code item মুছে ফেলা হবে না, `#[allow(dead_code)]` দিয়ে লুকানোও হবে না — GUI-তে wire করে আসলেই কাজ করাতে হবে।

## শুরুর অবস্থা

- Windows clippy (`-D warnings`, target `x86_64-pc-windows-msvc`): **১৪১টি error** (সব dead_code; non-dead lint ০টি — আগের agent সেগুলো ঠিক করে গিয়েছিল)
- Linux clippy: ০ error
- আগের agent-এর লাগানো `#[allow(dead_code)]` ১১টি file থেকে সরিয়ে ফেলা হয়েছে — তারপরেই আসল ১৪১টি error দেখা গেছে

## শেষের যাচাই (সব পাস ✅)

| চেক | ফলাফল |
|---|---|
| `cargo fmt --all -- --check` | পাস |
| `cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | **০ error** |
| `cargo clippy --workspace --all-targets -- -D warnings` (Linux) | **০ error** |
| `cargo test --workspace` | **৭৪১ পাস, ০ ফেল, ১ ignored** |
| `cargo check -p kalaboot-windows --target x86_64-pc-windows-msvc` | ০ error |
| `cargo check -p kalaboot-windows --target x86_64-pc-windows-gnu` | ০ error |

- নতুন `#[allow(dead_code)]` যোগ করা হয়নি একটাও (আগে থেকে থাকা ২টি আছে: `state.rs`-এ `cfg_attr(not(windows), …)` আর `wim.rs:978` — দুটোই আগের)
- `locales.rs` টেবিল ডেটা অপরিবর্তিত: ১৬,৮৩০ → ১৭,২১৭ লাইন (+৩৮৯/−২, শুধু যোগ করা কোড আর ১টি lookup বাগ-ফিক্স)
- কোনো commit/push করা হয়নি — কাজ শুধু working tree-তে আছে

## কী wire করা হয়েছে (group অনুযায়ী)

### Group A — Dark mode + DWM + subclassing (৩২টি → ০)
- `darkmode_ext.rs`: registry থেকে dark-mode সিদ্ধান্ত (`HKCU\Software\KalaBoot\DarkMode`), `apply_dark_mode`-এর dark branch থেকে main-dialog init, উইন্ডো আইকন recolour (CopyIcon দিয়ে কপি করে — শেয়ার্ড আইকন নষ্ট হয় না), status-bar / progress-bar subclassing child-enumeration-এ
- `dwm.rs`: uxtheme ordinal (133/135/136), DWM dark title-bar attribute — আসল Win32 কলে ব্যবহৃত
- `subclass.rs`: `comctl_v6_available()` এখন v6/classic fallback-এর dispatch চেক
- app.rs patch লাগেনি — আগের live entry point `apply_dark_mode` দিয়েই সব চলে
- সত্য কথা: বর্তমান UI-তে আসল `msctls_statusbar32` / `msctls_progress32` কন্ট্রোল নেই (progress bar custom owner-drawn), তাই ওই দুটি branch আজ fire করে না — আসল কন্ট্রোল যোগ হলে আপনাআপনি কাজ করবে

### Group B — Dialogs + download/FIDO/speed-test + taskbar (৫৪টি → ০)
- Taskbar progress: `set_taskbar_progress` / `set_taskbar_state` / `TaskbarListHandle` — download/finished state-এ সত্যিকারের taskbar দেখায়
- ISO download: `start_iso_download` এখন worker thread থেকে resumable download চালায়, `WM_APP_DOWNLOAD_PROGRESS` / `WM_APP_DOWNLOAD_DONE` পোস্ট করে
- FIDO: `start_fido_download` — GUID-named pipe, script চালানো, pipe থেকে ISO URL পড়া, তারপর `%USERPROFILE%\Downloads`-এ ISO download
- Speed test: নতুন **"Test speed" বোতাম** (icon row, ID 132) — drive-এর 64 MiB write+read benchmark, `WM_APP_SPEED_TEST_PROGRESS` / `DONE` handler
- BootCheck: `boot_check_download` এখন progress-সহ download করে, retry prompt দেয়; ISOHybrid ESP/DD choice `show_list`-এ; Win-To-Go old-build চেক এখন আসল host build number (`host_windows_build()`, registry) দিয়ে চলে
- Tooltips: About/License/Selection dialog-এ আসল tooltip (`create_tooltip` / `pop_tooltip`); `show_list` / `DialogKind::List` BootCheck prompt দিয়ে wired
- app.rs-এ যোগ হয়েছে: ৫টি `WM_APP_*` handler, `WM_NOTIFY` SELECT split-button dropdown (FIDO), speed-test বোতাম + handler, BootCheck LPARAM cross-check

### Group C — WUE / WinPE / DISM (১৭টি → ০)
- `UnattendOptions::default()` এখন Rufus default selection (bypass + online-account removal)
- Win-To-Go: arch + UI language এখন WIM থেকে আসে (`unattend_arch_from_wim`, `get_ui_language`), `boot.wim`-এ unattend injection চালু (`Some(&boot_wim)`)
- WinPE: `detect_winpe_kind` → `apply_winpe_fixup` — BIOS (MBR) target-এ ISO write-এর পরপরই WinPE fixup চলে (Rufus `SetupWinPE`)
- **Patch 3 প্রয়োগ করা হয়নি:** WUE dialog-এ Rufus default checked থাকা — user-visible আচরণ বদলায় বলে Group C স্পষ্ট অনুমোদন ছাড়া করতে নিষেধ করেছে; সিদ্ধান্ত বাকি

### Group D — Localization (১৯টি → ০)
- নতুন `LocaleSession` — App সারাজীবন ধরে রাখে; WM_CREATE-এ system LCID থেকে locale ধরা হয়, exe-র পাশে `rufus.loc` / `embedded.loc` থাকলে overlay হয় (Rufus `get_loc_data_file` আচরণ)
- `lookup` / `lookup_or_key` / `lookup_with_locfile` / `locale_from_code` / `locale_from_lcid` / `is_right_to_left` / `parse_loc` / `LocFile` — সব Settings-এর ভাষা বদল, RTL layout (`WS_EX_LAYOUTRTL`), group label, ভাষা মেনু দিয়ে wired
- **আসল বাগ ধরা পড়ে ঠিক হয়েছে:** `lookup_with_locfile` আগে `.loc` ফাইলের dialog-control override কখনোই খুঁজে পেত না (group-qualified key `"IDD_DIALOG:IDS_DEVICE_TXT"` বনাম bare key) — এখন মেলে
- বাংলা: সিস্টেম LCID `0x0445`/`0x0845` হলে `bn` overlay-তে ম্যাপ হয়; Settings combo-তে `bn` নেই (৩৮ Rufus locale-এ `bn` নেই — আগের ডিজাইন)

### Group E — UIA accessibility + state (১৫টি → ০)
- UIA provider: progress bar এখন clamped integer percent রিপোর্ট করে, খালি accName-এর fallback, Invoke/RangeValue pattern সিদ্ধান্ত
- Toolbar accessible নাম: Rufus key (`"save_toolbar"` ইত্যাদি) → canonical English নাম
- `status_line` — English status line-এর একটাই implementation
- First-run-এ উইন্ডো এখন cascade-এর বদলে স্ক্রিনের মাঝখানে খোলে (Rufus `CenterDialog`); placement এখন একটাই `REG_SZ` string-এ সেভ হয় (পুরনো DWORD পড়া যায়)
- app.rs patch লাগেনি

### Coordinator (app.rs integration + শেষের ১টি)
- Group B/C/D-র সব app.rs patch apply করা হয়েছে (উপরে তালিকা দেখুন)
- শেষ ১টি error ছিল `i18n::t2` — write-thread-এ "Formatting F: (FAT32)..." লগ এখন `t2` দিয়ে লেখা হয়, তাই `t2` live
- পথে ধরা পড়া সমস্যা: `cargo clippy --fix` (Windows target) `filesystem.rs` test-এর ৩টি import মুছে দিয়েছিল — ওগুলো `#[cfg(not(windows))]` test-এ লাগে; import-গুলো `#[cfg(not(windows))]` দিয়ে ফিরিয়ে আনা হয়েছে (দুটো target-ই এখন ০ error)
- `/tmp` ৫১২ MB ভরে গিয়েছিল বলে test fail হচ্ছিল — `TMPDIR=~/workspace/.kb-tmp` দিয়ে চালানো হয়েছে

## Wire করা যায়নি — একটিও নয়

৫টি group-এর কেউ কোনো item unwirable বলেনি। তবে সৎ সীমা আছে:

- Group A-র status/progress subclass branch আজ fire করে না (আসল কন্ট্রোল নেই)
- FIDO pipe, download, taskbar, speed test — আসল Windows-এ চালিয়ে দেখা হয়নি (এই VM-এ Windows নেই); MSVC-তে compile হয়, আচরণ যাচাই বাকি
- WinPE fixup-এর আগে আসল Windows-এ যাচাই করতে হবে `d.drive_letter` write-এর পরেও target volume-কেই দেখায় কিনা
- `apply_windows_customization`-এ `Some(&boot_wim)` দিলে DISM-ছাড়া সিস্টেমে (Win7) Win-To-Go write fail করবে — KalaBoot Win10/11 target করে, তবু নোট রাখা হলো
- BootCheck-এ `install.wim` এখন ৩ বার পড়া হয় (আগে ২ বার) — ভবিষ্যতে single-read optimization সম্ভব

## বাকি সিদ্ধান্ত

1. **Group C Patch 3:** WUE dialog প্রথমবার খুললে Rufus default (bypass + online-account removal) checked থাকবে কিনা — ব্যবহারকারীর অনুমোদন লাগবে
2. **CI run #3:** এই কাজ commit + push করলে CI চলবে — এখনো push করা হয়নি
3. **আসল Windows-এ যাচাই:** FIDO, download, speed test, WinPE fixup, taskbar — Windows-এ চালিয়ে দেখা বাকি
