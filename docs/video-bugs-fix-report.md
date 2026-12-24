# ভিডিও Bug Fix রিপোর্ট — KalaBoot (ভিডিও ১ + ভিডিও ২)

**তারিখ:** ২০২৬-১২-২৪ রাত
**ভিডিও ২:** `~/workspace/user/media_library/video/e3/e31a1dd3259dc4737e6cc7b650cc53f1f3b6bb0d39e977bac85aa9d4c3de2d6d.mp4` (৮৯.৭ সেকেন্ড, 1364×768) — নতুন build (a53b7c2, CI green)
**ভিডিও ১:** `~/workspace/user/media_library/video/f4/f4dfa790a8a9c97b14f2159aa4e658a0f1793f22acdfafb45ef201d06576747b.mp4` (১২৬ সেকেন্ড) — পুরনো build
**নিয়ম মেনে চলা হয়েছে:** শুধু এই bug-গুলোই ঠিক করা হয়েছে, কোনো code মোছা হয়নি (একটি redundant hash সরানো ছাড়া — নিচে ব্যাখ্যা আছে), নতুন `#[allow]` নেই, commit/push করা হয়নি।

---

## ভিডিও ২ থেকে প্রমাণ (frame ধরে ধরে)

| সময় | যা দেখা গেছে |
|---|---|
| ~১০–১৫ সেকেন্ড | নতুন build চালু, startup-এ "Administrator required" dialog **একবার** (frame 003)। Volume label `WINDOWS11_23H2` (startup default)। |
| ~২৫–৩০ সেকেন্ড | Win10_22H2 ISO বাছা হয়েছে, label তখনো `WINDOWS11_23H2`, "SHA-256: Verifying…", timer 00:00:16, কোনো % নেই (frame 006)। |
| ~৩৫–৪০ সেকেন্ড | Win11_25H2 ISO বাছার জন্য file picker খোলা; পেছনে তখনো "Verifying SHA-256…" (frame 008)। |
| ~৪৫–৭০ সেকেন্ড | Win11_25H2 বাছা, Volume label **খালি**, "SHA-256: Verifying…" একই, timer 00:00:36 → 00:00:56, কোনো progress নেই (frame 010, 012, 014)। |
| ~৭৫–৮০ সেকেন্ড | Cursor theme toggle (◐) icon-এ (frame 016)। |
| ~৮০–৮৫ সেকেন্ড | **White mode চালু** — পুরো main window সাদা, কিন্তু label-গুলোতে কালো বার, combo গাঢ়; Checksum dialog খোলা, সব field "—" ফাঁকা (frame 017)। |

---

## Bug ১ — সাদা flash / theme toggle

### এটা feature, paint bug নয় — নিশ্চিত করা হয়েছে

Icon row-র প্রথম icon-টাই theme toggle। Code:

- `app.rs` icon row: `ctl("BUTTON", "◐", …, ID_THEME_BTN, …)` — "Icon row: theme, checksum/info, settings, refresh, save log"।
- Click handler: `(ID_THEME_BTN, BN_CLICKED) => cycle_theme()` → `cycle_theme()` theme mode বদলে `apply_theme()` ডাকে → `dwm::win::apply_dark_mode(hwnd, theme.dark)` + `InvalidateRect`।
- ভিডিও ২-এর frame 016-এ ব্যবহারকারী ◐ icon-এ click করেছেন বলেই window সাদা (White mode) হয়েছে — এটাই theme toggle-এর কাজ। আবার click করলে কালো হয়।

### Tooltip ছিল না — যোগ করা হয়েছে

আগে icon button-গুলোতে শুধু screen reader-এর জন্য accessible name ছিল (`init_accessibility`: `acc_theme` = "Toggle theme" / "থিম পরিবর্তন করুন"), কিন্তু **hover করলে কোনো tooltip দেখাত না**। চোখে দেখা user-এর বোঝার কোনো উপায় ছিল না ◐ বোতামটা কী করে — তাই সাদা হওয়াটাকে paint bug মনে হয়েছে।

**Fix (`app.rs`, `init_accessibility`):** ৫টা icon button-এই একই acc_* লেখা দিয়ে hover tooltip বসানো হয়েছে — `dialogs_ext::create_tooltip` (Rufus `CreateTooltipEx`, আগে SELECT button-এ ব্যবহৃত helper) দিয়ে, `TooltipSpec { message, duration_ms: -1 }`, DPI scale সহ। এখন ◐-তে hover করলে "Toggle theme" / "থিম পরিবর্তন করুন" দেখাবে।

### Checksum dialog সাদা — dark mode-এ আলাদা করে যাচাই করা হয়েছে

- ভিডিও ২-এর frame 017-এ checksum dialog সাদা, কারণ ওই মুহূর্তে **White mode-ই চালু ছিল** — dialog theme অনুসরণ করেছে, এটা ঠিক আচরণ।
- Dark mode-এ যাচাই: ভিডিও ১-এর frame ৭০-এ (dark mode) checksum dialog **কালো** ছিল — ঠিক আছে।
- Code-এ: `show_checksum` (`dialogs.rs:893`) অন্য সব dialog-এর মতো একই `open_dialog` path ব্যবহার করে, আর `dialog_wndproc_inner`-এর `WM_ERASEBKGND` (`dialogs.rs:206`) dialog-এর theme background দিয়ে ভরে। অর্থাৎ checksum dialog দুই mode-এই ঠিক — কোনো fix লাগেনি।

### White mode আসলে ভাঙা ছিল — সেটা ঠিক করা হয়েছে

"Flash-টা feature" — এটা ঠিক। কিন্তু ভিডিও ২-এর frame 017 আর ভিডিও ১-এর frame ৫৬-এ দেখা গেছে, White mode-এ গেলে main window **অপাঠ্য** হয়ে যায়: window background সাদা, অথচ combo/button গাঢ়, label-এর পেছনে কালো বার। কারণ:

- `apply_dark_mode`-এর light branch (`darkmode_ext.rs`) শুধু title bar আর main window-এর theme reset করত; child control-দের `DarkMode_Explorer` / `DarkMode_CFD` theme কখনো সরানো হতো না।
- Dark subclass-গুলো (`window_ctl_color_subclass`, `window_notify_subclass`, `button_subclass`, `groupbox_subclass`, `static_text_subclass`, `status_bar_subclass`, `progress_bar_subclass`) light mode-এও dark brush/palette দিয়ে আঁকত — `is_dark_mode_enabled()` check ছিল না। ফলে app.rs-এর theme-aware `WM_CTLCOLOR*` handler চলতেই পারত না।

**Fix (`darkmode_ext.rs`):**

1. ৭টা subclass proc-এর গোড়ায় pass-through gate: `msg != WM_NCDESTROY && !is_dark_mode_enabled()` হলে `DefSubclassProc` — অর্থাৎ light mode-এ standard themed painting চলে। `WM_NCDESTROY` এখনো চলে (subclass data free হয়, leak নেই)। Dark mode-এর আচরণ একদম আগের মতোই।
2. `apply_dark_mode`-এর light branch-এ নতুন `set_light_mode_for_child(hwnd)`: সব child control-এ `SetWindowTheme(child, NULL, NULL)` করে dark theme সরিয়ে দেয় (dark branch-এর `dark_mode_for_child_callback`-এর আয়না)। `SetWindowTheme` নিজেই `WM_THEMECHANGED` পাঠায়, তাই প্রতিটা control আবার light theme-এ repaint হয়।

---

## Bug ২ — SHA-256 verify আটকে থাকে (সবচেয়ে বড় bug, অগ্রাধিকার)

### কারণ — দুটো আলাদা defect একসঙ্গে

**Defect A (মূল কারণ): `analyse_iso` পুরো ISO hash করে বসে থাকত।**

`crates/kalaboot-core/src/iso.rs`-এর `analyse_iso` PVD/El Torito/directory walk-এর পর এই লাইনটি চালাত:

```rust
let sha256 = sha256_file(path, &mut |_, _| {})?;
```

অর্থাৎ ৫–৭ GB Windows ISO-র **পুরো file-এর SHA-256** হিসাব করত, progress callback ফাঁকা (`|_, _| {}`) — কোনো feedback নেই। ধীর drive-এ (ভিডিওতে E:) এতে কয়েক মিনিট লাগে। আর এই hash শেষ না হওয়া পর্যন্ত:

- `WM_APP_ISO_ANALYSED` message পোস্ট হয় না,
- volume label update হয় না (Bug ৩-এরও কারণ),
- `start_verify` ডাকাই হয় না (ওটা ISO_ANALYSED handler থেকে ডাকা হয়),
- UI-তে শুধু "Verifying SHA-256…" ০%-এ বসে থাকে।

আরও খারাপ: এই hash-এর ফল (`IsoInfo.sha256`) Windows app কোথাও ব্যবহারই করে না — আসল verify worker (`checksums_file`) পরে MD5+SHA1+SHA256+SHA512 **আবার এক pass-এ** হিসাব করে। অর্থাৎ একই file দুইবার hash হতো, প্রথমবার কোনো progress ছাড়া।

**Defect B: verify progress দেখানোর code-ই UI-তে পৌঁছাত না।**

- `WM_APP_VERIFY_PROGRESS` handler (`app.rs`) `state.percent` সেট করে verify line-এ `%` লিখত, কিন্তু পরের timer tick-এ `update_ui()` verify line আবার static লেখায় ফিরিয়ে দিত: `(Status::VerifyingIso, _) => "SHA-256: Verifying…"`।
- Progress bar-ও static ছিল: `Status::bar_fraction()` `VerifyingIso`-র জন্য **0.0** ফেরত দেয়, `bar_text()` static "Verifying SHA-256…"। তাই bar কখনো ভরত না, %/MB/s/ETA কোথাও দেখাত না।
- Verify শেষ হলে checksum dialog-এ hash বসার code আগে থেকেই ছিল (`WM_APP_VERIFY_DONE` → `iso_checksums`); verify শেষই হতো না বলে dialog ফাঁকা ("—") দেখাত। UI thread block হচ্ছিল না — timer/dialog/click সব কাজ করছিল; worker thread-ই আটকে ছিল hash-এ।

### Fix

**১. `analyse_iso` এখন fast metadata pass (`iso.rs`):**

- পুরো file hash-এর লাইন সরানো হয়েছে; `IsoInfo.sha256` field রাখা হয়েছে (কোনো struct field মোছা হয়নি), তবে এখন `String::new()` থাকে — field-এর doc-এ contract লেখা আছে: digest হিসাব করে verify pass (`checksums_file`), একবার, progress সহ।
- `analyse_iso` এখন শুধু PVD + El Torito + directory walk করে — কয়েকটা sector read, ~১ সেকেন্ডেরও কম। ISO বাছার সঙ্গে সঙ্গে `WM_APP_ISO_ANALYSED` আসে, label update হয়, `start_verify` শুরু হয়।
- এই পরিবর্তনের কারণে ৩টা test-এর assertion বদলাতে হয়েছে (`iso.rs` unit test, `tests/fixtures.rs`, `tests/g5_fuzz_inputs.rs`): আগে `info.sha256.len() == 64` চাইত, এখন `info.sha256.is_empty()` চায় — নতুন contract-এর assertion, কোনো test দুর্বল করা হয়নি, কোনো assertion মোছা হয়নি।

**২. Verify progress এখন দেখা যায় (`state.rs` + `app.rs`):**

- নতুন pure helper `state::progress_bar_view(status, percent)`: `VerifyingIso` হলে `(percent/100, "Verifying SHA-256… {percent:.1}%")`, অন্য status-এ আগের `bar_fraction`/`bar_text`। `update_ui()` আর `apply_theme()` — দুই জায়গাতেই এটা ব্যবহার হয়, তাই theme toggle করলেও bar reset হয় না।
- নতুন pure helper `state::verify_line(percent, bytes_per_sec, eta_secs)`: `SHA-256: Verifying… 42.5% • 128 MB/s • ETA 00:00:23` — প্রথম progress-এর আগে plain "SHA-256: Verifying…", ETA না জানা থাকলে ETA অংশ বাদ যায় (ভুল `00:00:00` দেখায় না)। `format_speed`/`format_eta` আগের helper-ই ব্যবহার হয়েছে।
- `VerifyProgressMsg`-এ `bytes_per_sec: f64` ও `eta_secs: u64` যোগ হয়েছে; `start_verify`-র worker thread elapsed time থেকে speed/ETA হিসাব করে প্রতি chunk-এ পাঠায়।
- `WM_APP_VERIFY_PROGRESS` handler এখন percent + speed + ETA state-এ রেখে `update_ui()` ডাকে (আগের direct `set_text` paint সরানো হয়েছে — `update_ui` এখন verify-aware, তাই timer tick আর `%` মুছে ফেলতে পারে না)।
- দুটো নতুন unit test: `verify_progress_bar_fills_with_live_percent`, `verify_line_shows_percent_speed_eta`।

### ফল (code অনুযায়ী)

ISO বাছার ~১ সেকেন্ডের মধ্যে label + boot flag update হয়, verify worker সঙ্গে সঙ্গে শুরু হয়, আর verify line + progress bar-এ live `%`, MB/s, ETA দেখায়। Verify শেষ হলে checksum dialog-এ ৪টা hash বসে (আগের code-ই, এখন শেষ পর্যন্ত পৌঁছায় বলে কাজ করবে)।

---

## Bug ৩ — Volume label যাচাই + log

### Update path code পড়ে যাচাই করা হয়েছে — path ঠিক আছে

`WM_APP_ISO_ANALYSED` handler (`app.rs`):

```rust
let raw_label = if !info.volume_label.is_empty() {
    info.volume_label.clone()          // ISO-র PVD volume id আগে
} else {
    path.file_stem()…                  // না থাকলে file name fallback
};
// শুধু ASCII alphanumeric + '_' রেখে, UPPERCASE করে, 11 অক্ষরে কেটে
// g.state.format.volume_label-এ বসায়, তারপর update_ui()
```

Path ঠিক। ভিডিওতে label update হয়নি, কারণ Bug ২-এর Defect A: `analyse_iso` hash-এ আটকে থাকায় handler-টাই চলেনি।

- প্রথম ISO (Win10_22H2)-তে দেখা `WINDOWS11_23H2` ছিল **startup default** (`WM_CREATE`-এ বসানো), ISO-র PVD label নয় — handler চললে label বদলে যেত।
- দ্বিতীয় ISO (Win11_25H2)-তে label **খালি** হয়ে গিয়েছিল। Code-এ label খালি করার কোনো path নেই — `EN_CHANGE` handler user-এর edit state-এ রাখে, আর `update_ui` state-ই আবার দেখায়। সবচেয়ে সম্ভাব্য ব্যাখ্যা: frame 006-এ volume field-এ focus/caret দেখা গেছে — user নিজে field-টা খালি করে থাকতে পারেন, আর analyse শেষ না হওয়ায় app আর কখনো refill করেনি। Fix-এর পর ISO বাছলেই ~১ সেকেন্ডে handler চলে label refill করবে; user-এর নিজের edit-কে timer overwrite করে না (আগের মতোই)।

### Detected label এখন `kalaboot.log`-এ লেখা হয়

ISO_ANALYSED handler-এ (Ok branch) যোগ হয়েছে:

- `startup_log` (exe-র পাশে `kalaboot.log`-এ লেখে):
  - PVD label থাকলে: `ISO volume label: PVD '<pvd>' -> '<applied>' (<file>)`
  - PVD খালি থাকলে: `ISO volume label: PVD empty, fell back to file stem -> '<applied>' (<file>)`
- `log_line` (app-এর log pane-তেও দেখায়): `ISO volume label: '<applied>'`

পরের build-এ user `kalaboot.log` খুলে দেখতে পারবেন আসলে কী label পড়েছে — আর "label update হলো কিনা" নিয়ে ভিডিও দেখে আন্দাজ করতে হবে না।

---

## Bug ৪ — "Administrator required" dialog দুইবার

### কারণ (সৎভাবে)

Dialog-এর source code-এ মাত্র দুটো:

1. `WM_APP_STARTUP_CHECKS` handler (`app.rs`): `!is_elevated()` হলে log + `warn_box("KalaBoot — Administrator required", …)`। `WM_CREATE` থেকে একবার post হয়।
2. `on_start_clicked`-এর elevation pre-check: disk selected থাকলে। ভিডিওতে কোনো disk ছিল না, START click হয়নি — এটা ভিডিওর dialog নয়।

ভিডিও ১-এ CANCEL চাপার পর reset form + আবার admin dialog দেখা গেছে। কিন্তু code পড়ে এর **in-process কোনো path পাওয়া যায়নি**:

- `on_cancel_clicked` (write চলছে না) → `DestroyWindow(hwnd)` — window বন্ধ হয়ে process শেষ হয়।
- `run()`-এ কোনো restart loop নেই — একবার `CreateWindowExW` + message loop, `WM_QUIT`-এই শেষ।
- `WM_CLOSE`/`WM_DESTROY`-এ admin dialog নেই, কোনো reset/startup-check path নেই।

অর্থাৎ ভিডিও ১-এর দ্বিতীয় dialog সবচেয়ে সম্ভাব্য ব্যাখ্যায় **নতুন process** থেকে এসেছে (CANCEL-এ app বন্ধ হওয়ার পর exe আবার চালানো হয়েছে — নতুন session, তাই startup dialog আবার আসা স্বাভাবিক)। Cursor CANCEL-এর ওপর থাকা অবস্থায় এটা কীভাবে হলো, ভিডিও থেকে তা নিশ্চিত করা যায়নি।

### Fix — এক session-এ একবারের গ্যারান্টি

`App`-এ নতুন flag `admin_warning_shown: bool` (`App::new`-এ `false`)। `WM_APP_STARTUP_CHECKS` handler-এ:

```rust
let already_shown = { /* lock-এর ভেতরে flag পড়ে true করে দেওয়া */ };
if !already_shown { log_line(…); warn_box(…); }
```

Flag modal dialog দেখানোর **আগেই** lock-এর ভেতরে set করা হয়, তাই একই process-এ startup-check যতবারই post হোক, dialog একবারের বেশি আসতে পারে না। নতুন process চালালে সেটা নতুন session — সেখানে একবার আসবে, সেটাই সঠিক আচরণ।

`on_start_clicked`-এর elevation pre-check আলাদা trigger (user নিজে START চেপে write করতে চাইলে) — ওটা যেমন ছিল তেমনই আছে; ভিডিওতে ওই path-এর dialog আসেনি।

---

## START-এর state (আগের brief-এর Bug ৪)

Code আগেই ঠিক ছিল, কোনো change লাগেনি:

- `UiState::start_enabled()` (`state.rs`) false দেয় যদি writing চলে, disk blocked হয়, কোনো disk selected না থাকে, ISO না থাকে, অথবা ISO verified না হয়।
- `update_ui()` `EnableWindow(hd_start, …)` করে; `WM_DRAWITEM` disabled হলে `KB_DISABLED` background আঁকে।
- ভিডিও ২-এর সব frame-এ 0 device অবস্থায় START grey দেখাচ্ছে — code আর ভিডিও মিলেছে।

---

## যাচাই (সব পাস)

| চেক | ফল |
|---|---|
| `cargo fmt --check` | পাস |
| Linux clippy (`--workspace --all-targets -- -D warnings`) | **০ error / ০ warning** |
| Windows MSVC clippy (`--target x86_64-pc-windows-msvc --workspace --all-targets -- -D warnings`) | **০ error / ০ warning** (শুধু পরিচিত `rc.exe` manifest warning — Linux box-এ `rc.exe` নেই বলে, এটা error নয়) |
| `cargo test --workspace` (Linux) | **৭৪৫ passed, ০ failed** (৩৮টা test binary সব ok) |
| নতুন test | `verify_progress_bar_fills_with_live_percent`, `verify_line_shows_percent_speed_eta` — পাস |

নতুন `#[allow]` যোগ হয়নি। Commit/push করা হয়নি।

### বদলানো file (শুধু এই task-এর)

- `crates/kalaboot-core/src/iso.rs` — `analyse_iso` থেকে blocking full-file hash সরানো, field contract doc।
- `crates/kalaboot-core/tests/fixtures.rs`, `crates/kalaboot-core/tests/g5_fuzz_inputs.rs` — sha256 assertion নতুন contract অনুযায়ী।
- `crates/kalaboot-windows/src/state.rs` — `progress_bar_view`, `verify_line` + ২টা test।
- `crates/kalaboot-windows/src/app.rs` — verify progress (%, MB/s, ETA), volume-label log, admin once-per-session flag, icon-row tooltip।
- `crates/kalaboot-windows/src/darkmode_ext.rs` — light-mode pass-through gate (৭টা subclass) + child theme reset।

**নোট:** একই tree-তে Figma parity agent-ও কাজ করেছে (`theme.rs`, `dialogs.rs`, `i18n.rs`, `winutil.rs`, `app.rs`-এর layout অংশ, `docs/ui/design-tokens.md`) — ওগুলো ওই agent-এর কাজ, আমি ছুঁইনি। আমার diff ওই file-গুলোর সঙ্গে মেশেনি।

---

## এখনো বাকি — আসল Windows-এ যাচাই (CI-র নতুন exe দিয়ে)

Linux-এ compile/test/clippy সব পাস, কিন্তু আসল Windows-এ চোখে দেখা যাচাই এখনো বাকি — user-কে নতুন exe দিয়ে দেখতে হবে:

1. ISO বাছার ~১ সেকেন্ডে volume label বদলায় কিনা, আর `kalaboot.log`-এ `ISO volume label: PVD '…' -> '…'` লাইন আসে কিনা।
2. Verify চলার সময় `%`, MB/s, ETA দেখায় কিনা, আর শেষে checksum dialog-এ ৪টা hash বসে কিনা।
3. ◐ icon-এ hover করলে "Toggle theme" tooltip আসে কিনা; White mode-এ গেলে window পড়া যায় কিনা (কালো বার/গাঢ় combo আর থাকার কথা নয়), আবার Black-এ ফিরলে ঠিক থাকে কিনা।
4. Admin dialog এক session-এ একবারই আসে কিনা।
5. 0 device-এ START disabled থাকে কিনা (আগেও ছিল)।
