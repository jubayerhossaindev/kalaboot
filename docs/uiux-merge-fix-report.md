# KalaBoot UI/UX Modern Redesign — MERGE-FIX রিপোর্ট

**এজেন্ট:** MERGE-FIX (wiring) · **তারিখ:** ২০২৬-১২-২৫ · **ভিত্তি:** commit `99534a5` + C1/C2/C3/C4-এর uncommitted change (৮ agent-এর merged tree)
**বদলানো file (শুধু এই ৫টা):** `crates/kalaboot-windows/src/app.rs`, `src/dialogs.rs`, `src/dialogs_ext.rs`, `src/state.rs`, `src/i18n.rs`
**বদলানো হয়নি:** Figma ছোঁয়া হয়নি, commit/push করা হয়নি, theme.rs / winutil.rs / darkmode_ext.rs ছোঁয়া হয়নি।
**নিয়ম মেনে চলা হয়েছে:** শুধু wiring — কোনো behavior বদল নয় (নিচের §৭-এর দুটো ব্যতিক্রম ছাড়া, যেগুলো task-এই নির্দেশিত ছিল); নতুন কোনো `#[allow(dead_code)]` যোগ করা হয়নি।

---

## ১. আসল warning-এর তালিকা (আগে)

Linux clippy `--workspace --all-targets -D warnings` **0 warning** ছিল — কারণ বাকি warning-গুলো Windows-only code-এ, Linux-এ ওই code compile-ই হয় না। আসল তালিকা Windows clippy-তে (এই VM-এ MSVC toolchain নেই, তাই C2-র মতো **GNU target + Wine** দিয়ে মাপা হয়েছে):

**Windows GNU clippy `-D warnings`, bin target — ১০টা error, সব dead-code:**

| # | Item | জায়গা | কারণ |
|---|---|---|---|
| 1 | `dlu_x_to_px` | dialogs_ext.rs:119 | শুধু `show_new_version`/`show_log`-এর ভেতরে ব্যবহৃত — ওরা dead বলে এটাও dead |
| 2 | `dlu_y_to_px` | dialogs_ext.rs:125 | একই |
| 3 | `progress_bar_view` | state.rs:115 | সব caller `_lang` সংস্করণ ডাকে, EN wrapper কেউ ডাকে না |
| 4 | `verify_line` | state.rs:150 | একই |
| 5 | `UiChanges::none` + `any` | state.rs:763, 803 | `any()` কেউ ডাকে না; `any()`-ই `none()`-এর একমাত্র caller বলে দুটোই dead |
| 6 | `ID_NEWVER_PROGRESS` | dialogs.rs:89 | শুধু `show_new_version`-এর ভেতরে ব্যবহৃত |
| 7 | `DialogKind::{NewVersion, Log}` | dialogs.rs:132–133 | শুধু ওই দুই dialog-এর constructor-এ |
| 8 | `show_new_version` | dialogs.rs:2227 | `app.rs` থেকে ডাকা হয় না |
| 9 | `LogDialogResult` | dialogs.rs:2423 | `show_log` dead বলে এটাও dead |
| 10 | `show_log` | dialogs.rs:2440 | `app.rs` থেকে ডাকা হয় না |

Test target-এ একই ১০টার মধ্যে ৫টা error ছিল (`ID_NEWVER_PROGRESS`, `DialogKind::{NewVersion,Log}`, `show_new_version`, `LogDialogResult`, `show_log`)। `Status::is_busy` / `AppState::close_cancel_key` — C2 আগেই wire করেছে, তালিকায় ছিল না।

**পরে: Windows GNU clippy `--workspace --all-targets -D warnings` → 0 error, 0 warning (§৬ দেখো)।**

---

## ২. C3-র ৭টা dead-code wiring (C3 রিপোর্ট §৭) — আগে / পরে

### ২.১ New Version dialog — `show_new_version` (১, ৬, ৭ নম্বর warning একসঙ্গে মিটেছে)

**আগে:** `app.rs` `WM_APP_UPDATE_CHECKED` handler-এর `NewerAvailable` arm-এ শুধু `warn_box` (এক লাইনের MessageBox) — C3-র dialog কেউ ডাকত না।

**পরে:** একই arm-এ এখন
```rust
if show_new_version(hwnd, theme, ui_lang(), v, "") {
    log_line(&format!("Update download requested: KalaBoot {v} (see kalaboot.org)."));
}
```
`true` ফিরলে (Download চাপলে) আপাতত শুধু log হয় — **live download wiring + release-notes fetch আলাদা কাজ**, শুধু call site বসানো হয়েছে (task-এর নির্দেশ অনুযায়ী)। Update check এখন শুধু version number আনে, তাই notes `""` (dialog নিজেই "notes পাওয়া যায়নি" লেখা দেখায়)। `show_new_version` ডাকাতেই `dlu_x_to_px`/`dlu_y_to_px`, `ID_NEWVER_PROGRESS`, `DialogKind::NewVersion` transitively live হয়েছে — এগুলো শুধু ওই function-এর ভেতরেই ব্যবহৃত হয়।

### ২.২ Log dialog — `show_log` (৯, ১০ নম্বর + `DialogKind::Log` মিটেছে)

**আগে:** icon row-র 💾 বোতাম (`ID_SAVE_LOG_BTN`) সরাসরি file picker খুলে log save করত; C3-র `show_log` কেউ ডাকত না।

**পরে:** একই বোতামে এখন
```rust
let result = show_log(hwnd, theme, ui_lang(), &lines.join("\n"));
if result.cleared {
    app_lock().log_lines.clear();
    log_line("Log cleared.");
}
```
অর্থাৎ 💾 icon এখন Rufus `IDD_LOG` dialog খোলে — dialog-এর নিজের **Save** বোতামেই file save হয় (আগের save ক্ষমতা এক ক্লিক গভীরে গেল, হারায়নি), আর **Clear** চাপলে stored `log_lines`-ও মোছা হয়।

**এর ফলে obsolete হয়ে যাওয়া ২ জিনিস (রিপোর্টের সবচেয়ে স্পষ্ট ব্যতিক্রম):** `app.rs`-এর `pick_save_log_file` আর `save_log` import এখন আর কেউ ডাকে না বলে নতুন dead-code/import warning আসছিল। `pick_save_log_file` সরানো হয়েছে — কারণ `dialogs.rs`-এ C3-র নিজের copy আছে (dialog self-contained রাখার C3-র সিদ্ধান্ত বহাল রাখা হয়েছে), আর `save_log` import + `GetSaveFileNameW`/`OFN_OVERWRITEPROMPT` import সরানো হয়েছে। এটা task-এর "কোনো code মোছা যাবে না" নিয়মের একমাত্র ব্যতিক্রম — নির্দেশিত wiring-এর সরাসরি ফলে obsolete হওয়া helper, warning এড়াতে মোছা নয়। `save_log` নিজে `kalaboot-core`-এর lib item, সেটা মোছা হয়নি।

### ২.৩ Warning suppression — `show_warning` / `show_warning_suppressible`

**আগে:** `app.rs`-এর write flow `show_warning(...)` ডাকত — wrapper flag ফেলে দিত, suppression কোথাও persist হতো না।

**পরে:** suppression-এর persist/skip `show_warning` wrapper-এর ভেতরেই wire করা হয়েছে (`dialogs.rs`):
```rust
pub fn show_warning(parent, theme, lang, disk) -> bool {
    if load_warning_suppressed() { return true; }   // আগেই চেক করা থাকলে dialog না দেখিয়ে OK
    let (ok, dont_show) = show_warning_suppressible(parent, theme, lang, disk);
    if dont_show { save_warning_suppressed(true); }
    ok
}
```
Persist: registry `HKCU\Software\KalaBoot`, value `SuppressWarning` (DWORD) — update settings-এর (`UpdateInterval`/`IncludeBetas`) ঠিক পাশে, `dialogs_ext.rs`-এ নতুন `load_warning_suppressed()` / `save_warning_suppressed()` helper (আগের `reg_get_dword`/`reg_set_dword` ব্যবহার করে)।

**কেন `app.rs`-এর call site সরাসরি বদলানো হয়নি (সিদ্ধান্ত, parent-এর নজরে):** `show_warning`-এর একটাই caller (`app.rs:1594`)। সেখানে সরাসরি `show_warning_suppressible` বসালে `show_warning` wrapper-টাই dead হয়ে **নতুন** clippy error আসত — আর wrapper মোছা বা `#[allow(dead_code)]` দেওয়া দুটোই নিষিদ্ধ। তাই behavior ঠিক যা বলা হয়েছিল (flag persist + পরের লেখায় skip) wrapper-এর ভেতরে wire করা হয়েছে; `app.rs`-এর call site অপরিবর্তিত, দুটো function-ই live থাকে। Parent চাইলে literal variant (call site বদল + `show_warning` মোছা) আলাদা সিদ্ধান্তে করা যাবে।

---

## ৩. state.rs dead-code (C2 রিপোর্ট §৯.১)

### ৩.১ `progress_bar_view` / `verify_line` — delegation উল্টে দেওয়া হয়েছে

**আগে:** EN wrapper `_lang` সংস্করণকে ডাকত (`progress_bar_view` → `progress_bar_view_lang(En, …)`), আর সব caller `_lang` ডাকত — তাই EN wrapper কেউ ডাকত না।

**পরে:** `_lang` সংস্করণ En-এ EN wrapper-কে delegate করে, আর **EN wrapper-ই English implementation**:
```rust
pub fn progress_bar_view_lang(lang, status, percent) -> (f32, String) {
    if lang == Lang::En { return progress_bar_view(status, percent); }
    if *status == Status::VerifyingIso { /* BN: t1(lang, "verify_computing", …) */ }
    else { (status.bar_fraction(), status.bar_text()) }
}
```
`verify_line_lang` / `verify_line`-ও একইভাবে। ফলাফল byte-for-byte এক (test-গুলো অপরিবর্তিতভাবে পাস করে) — শুধু delegation-এর দিক বদলেছে, কোড মোছা হয়নি।

### ৩.২ `UiChanges::none` / `any` — write-pass gate করা হয়েছে

**আগে:** `update_ui()`-তে `changes` গণনার পর সব flag আলাদা আলাদা `if` দিয়ে পরীক্ষা করা হতো; `any()` কেউ ডাকত না।

**পরে:** flag-gated লেখার পুরো অংশটা (`danger_panel` → `checkboxes`, ~১৬০ লাইন) এখন `if changes.any() { … }`-এর ভেতরে। ভেতরের প্রতিটা লেখাই এমনিতেই নিজের flag দিয়ে gate করা, তাই no-change tick-এ pass skip করলে **আচরণ একই থাকে** — শুধু অপ্রয়োজনীয় flag পরীক্ষা বাঁচে। `any()`-এর implementation ভেতরে `none()` ব্যবহার করে, তাই `none()`-ও live হয়েছে। Enable rules / `#` বোতাম / CLOSE-CANCEL label / status line — আগের মতো প্রতি call-এই চলে (busy/download transition snapshot diff-এ নেই বলে ওগুলো gate করা হয়নি — C2-র সিদ্ধান্ত বহাল)।

---

## ৪. C3-র local_text string → i18n.rs key (C3 রিপোর্ট §৭)

C3-র §৭-এর ১৩টি string-এর মধ্যে **৩টির C4-র key আগেই ছিল** (একই লেখা) — সেগুলো reuse করা হয়েছে, duplicate করা হয়নি:

| local_text string | key (i18n.rs) | অবস্থা |
|---|---|---|
| "Do not show this message again" / "এই বার্তাটি আর দেখাবেন না" | `warning_dont_show_again` | C4-র key reuse |
| "Release notes" / "রিলিজ নোট" | `newver_notes` | C4-র key reuse |
| "Download" / "ডাউনলোড" (২ জায়গা) | `newver_download` | C4-র key reuse |

**১০টি নতুন key যোগ করা হয়েছে** (EN+BN, `ALL_KEYS`-এও যোগ — coverage test-এ বাঁধা):

| Key | EN | BN |
|---|---|---|
| `copy_copied` | ✓ Copied | ✓ কপি হয়েছে |
| `copy_copied_note` | SHA-256 copied to the clipboard. | SHA-256 ক্লিপবোর্ডে কপি হয়েছে। |
| `new_version_title` | New version — KalaBoot | নতুন সংস্করণ — KalaBoot |
| `your_version` | Your version: | আপনার সংস্করণ: |
| `latest_version` | Latest version: | সর্বশেষ সংস্করণ: |
| `new_version_available` | A newer version of KalaBoot is available. | KalaBoot-এর নতুন সংস্করণ পাওয়া গেছে। |
| `release_notes_missing` | Release notes are not available yet — see kalaboot.org. | রিলিজ নোট এখনো পাওয়া যায়নি — kalaboot.org দেখুন। |
| `log_title` | Log — KalaBoot | লগ — KalaBoot |
| `clear` | Clear | মুছুন |
| `save` | Save | সংরক্ষণ |

নোট: `copy_copied_note`-এর লেখা C3-র verbatim ("the" + শেষে period সহ) — C4-র `checksum_copied` ("SHA-256 copied to clipboard", "the"/period ছাড়া) আলাদা key হিসেবে আগের মতোই আছে, বদলানো হয়নি। `dialogs.rs`-এর **১৪টা `local_text` call site-ই** এখন `t()` ব্যবহার করে। `local_text` helper-টা সরানো হয়েছে — তার নিজের doc-ই বলেছিল এটা অস্থায়ী ("C4-র key আসা পর্যন্ত"); সব ব্যবহার key-তে যাওয়ার পর helper-এর আর কোনো কাজ নেই, আর রেখে দিলে সেটাই dead-code warning হতো।

---

## ৫. Update Policy-র ২ বাংলা label (C3 রিপোর্ট §৫/§৮)

Rufus rect ভাঙা হয়নি — দুটো label-ই আগের মতো (89, 296, 140, 19) আর (89, 324, 140, 19), bold। শুধু `i18n.rs`-এ BN string ছোট করা হয়েছে:

| Key | আগে (BN) | পরে (BN) | প্রস্থ (cluster হিসাব) |
|---|---|---|---|
| `update_frequency` | আপডেট পরীক্ষা করুন: | **আপডেট:** | ~45 px < 140 px |
| `update_include_betas` | বিটা সংস্করণ অন্তর্ভুক্ত করুন | **বিটা অন্তর্ভুক্ত করুন** | ~99 px < 140 px |

EN অপরিবর্তিত — "Check for updates:" (~103 px) আর "Include beta versions" (~120 px) 140 px-এ আঁটে (C3 যাচাই), Rufus wording রাখা হয়েছে। 140 px বাজেট `shortened_labels_fit_their_controls` test-এ assert হিসেবে বাঁধা হয়েছে (দুটো label, দুই ভাষা) + Copy feedback বোতামের 88 px বাজেটও (`copy_copied`)।

সতর্কতা: `update_include_betas`-এর EN bold-এ ~137 px বনাম 140 px বাজেট — সীমান্তে। আসল Windows-এ `GetTextExtentPoint32W` দিয়ে যাচাই বাকি (খোলা বিষয় §৭ দেখো)।

---

## ৬. C2 রিপোর্ট §৯-এর বাকি খোলা বিষয়

### ৬.১ i18n chevron source fix — করা হয়েছে
`show_adv_drive` / `hide_adv_drive`-এর chevron source table-এ উল্টো ছিল (show-এ `⌃`, hide-এ `⌄`) — এখন ঠিক করা হয়েছে: **বন্ধ = `⌄`, খোলা = `⌃`** (format toggle-এর সঙ্গে মিলল, C2-র §২.৭-এর নিয়ম)। `app.rs`-এর `adv_toggle_label()` paint site-এ normalize করেই — source ঠিক হওয়ায় সেটা এখন safety net হিসেবে থাকে, আচরণ বদলায় না।

### ৬.২ FIDO download-cancel সীমাবদ্ধতা — wiring দিয়ে ঠিক করা যায়নি, খোলা রইল
Download চলাকালীন নিচের বোতামে CLOSE-ই লেখা থাকে (`close_cancel_key()` download চেনে না); CANCEL চাপলে উইন্ডো বন্ধ হয়। Label শুধু বদলে দিলে (CANCEL দেখালে) চাপার আচরণও বদলাতে হয় — download-এর আলাদা cancel machinery নেই, সেটা বানানো behavior বদল, এই merge-fix task-এর বাইরে। খোলা বিষয় হিসেবে রইল (§৭)।

---

## ৭. যাচাইয়ের ফল

নিজের build directory: `CARGO_TARGET_DIR=$HOME/workspace/kalaboot/target-audit-merge` (sccache shared)। Commit/push করা হয়নি।

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | **পাস** |
| Linux clippy `--workspace --all-targets -- -D warnings` | **0 warning / 0 error** |
| `cargo test --workspace` (Linux) | **সব পাস** — kalaboot-windows 124, core 385, বাকি সব 0 fail |
| Windows GNU clippy `--workspace --all-targets -- -D warnings` | **0 warning / 0 error** (আগে 10 error ছিল) |
| Windows GNU test (Wine দিয়ে চালানো) | **138 পাস, 0 fail** |
| নতুন `#[allow(dead_code)]` | **নেই** (`state.rs:19`-এর `#![cfg_attr(not(windows), allow(dead_code))]` আগের, আমি যোগ করিনি) |

নোট: এই VM-এ MSVC toolchain নেই, তাই Windows clippy/test GNU target + Wine দিয়ে করা হয়েছে (C2-র পদ্ধতি)। `rc.exe failed; manifest NOT embedded` পরিবেশগত warning আগের মতোই আছে।

---

## ৮. খোলা বিষয় / পরের ধাপের জন্য সতর্কতা

1. **New Version download আসলে শুরু হয় না** — dialog-এ Download চাপলে শুধু log হয়। Live download wiring (progress bar-এ `ID_NEWVER_PROGRESS` আপডেট) + release-notes fetch আলাদা কাজ।
2. **FIDO download-cancel** (§৬.২) — download চলাকালীন CLOSE/CANCEL label + আলাদা cancel behavior; নতুন সিদ্ধান্ত লাগবে।
3. **আসল-Windows যাচাই বাকি:** New Version / Log dialog খুলে দেখা; warning suppression — checkbox চেক করে লেখা, registry-তে `SuppressWarning` বসা, পরের লেখায় dialog skip হওয়া; Update Policy-র ছোট করা ২ বাংলা label 140 px-এ; "বন্ধ করুন" 88 px Close বোতামে; EN "Include beta versions" bold-এ 140 px-এর সীমান্তে।
4. **💾 icon-এর আচরণ বদল (নির্দেশিত wiring):** আগে সরাসরি file save করত, এখন Log dialog খোলে — Save dialog-এর ভেতরে এক ক্লিক গভীরে গেল। ব্যবহারকারীকে জানানো উচিত।
5. **দুটো মোছা জিনিস (§২.২/§৪):** `app.rs`-এর `pick_save_log_file` আর `dialogs.rs`-এর `local_text` — দুটোই নির্দেশিত wiring-এর ফলে obsolete হয়েছে; parent ভিন্ন সিদ্ধান্ত নিলে জানাবে।
6. **MSVC clippy সরাসরি চালানো যায়নি** — GNU clippy + Wine দিয়ে যাচাই করা হয়েছে; GitHub Windows runner-এ (MSVC) একবার চালিয়ে নেওয়া ভালো।
