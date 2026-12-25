# KalaBoot UI/UX Modern Redesign — State & Strings (C4) রিপোর্ট

**এজেন্ট:** C4 (state & strings) · **তারিখ:** ২০২৬-১২-২৫ · **ভিত্তি:** commit `99534a5` + C1-এর uncommitted change
**Spec:** `docs/uiux-redesign-tokens.md` (C1), `docs/uiux-audit-layout.md`, `docs/uiux-audit-interaction.md`, `docs/uiux-video-analysis.md`
**বদলানো file (শুধু এই ২টা):** `crates/kalaboot-windows/src/state.rs`, `src/i18n.rs`
**বদলানো হয়নি:** `app.rs` / `dialogs.rs` / `theme.rs` / `winutil.rs` / `darkmode_ext.rs` ছোঁয়া হয়নি, Figma ছোঁয়া হয়নি, commit/push করা হয়নি। কোনো code মোছা হয়নি, নতুন `#[allow(dead_code)]` যোগ করা হয়নি।

## ০. প্রস্থের হিসাবের পদ্ধতি (সব সংখ্যার ভিত্তি)

- **EN (Segoe UI 12px):** গড় ~6.2 px/অক্ষর, bold ~6.5 px/অক্ষর (audit-এর 5.7–6.2 px/অক্ষর অনুযায়ী)।
- **BN (Nirmala UI 12px):** গড় ~9.6 px/**grapheme cluster** (~0.8em)। যুক্তাক্ষর (ক্ষ, ব্ল) একটাই cluster; ি/ী/ু/ূ/া/্ (hasant) আলাদা advance নেয় না — তাই code point গুনে হিসাব করলে (audit-এর পুরনো পদ্ধতি) প্রস্থ অনেক বেশি দেখায়। এই রিপোর্টের সব BN হিসাব cluster-ভিত্তিক।
- **অনিশ্চয়তা ±২০%** — আসল প্রস্থ শুধু আসল Windows-এ `GetTextExtentPoint32W` দিয়ে মাপা যাবে। এই রিপোর্টের সংখ্যা আনুমানিক; বাজেট test-গুলো (`i18n.rs`-এ `approx_width_px`) সেই পদ্ধতিই কোডে বেঁধে রেখেছে, যাতে ভবিষ্যতে কেউ লেখা লম্বা করলে build-ই fail করে।
- **পরীক্ষার ফলাফল ছাড়া কোনো সংখ্যাকে নিশ্চিত বলা হয়নি** — যেখানে margin কম, সেখানে "যাচাই বাকি" লেখা আছে।

## ১. নতুন / বদলানো key-র তালিকা (EN + BN)

প্রতিটা নতুন key দুই ভাষাতেই আছে — `all_keys_have_both_languages` test-এ বাঁধা। মোট **২৫টি নতুন key**, **২টি key-র লেখা ছোট করা হয়েছে**।

### ১.১ Verify / status লেখা — Rufus wording (video D-03, interaction V-15, D-06)

| Key | EN | BN | প্রস্থ / মন্তব্য |
|---|---|---|---|
| `verify_computing` | `Computing image checksums: %s` | `ইমেজ চেকসাম হিসাব করা হচ্ছে: %s` | `%s` = শতাংশ, এক দশমিক (`42.5%`)। Bar + verify line দুই জায়গাতেই একই লেখা, Rufus-এর মতো। 378 px লাইনে EN ~198 px, BN ~212 px — আঁটে। |
| `verify_computing_start` | `Computing image checksums…` | `ইমেজ চেকসাম হিসাব করা হচ্ছে…` | প্রথম progress report-এর আগে (শতাংশ ছাড়া) — যাতে `0.0% • 0 B/s` না দেখায়। BN ~175 px। |
| `verify_pass` | `SHA-256: PASS ✓  %s` | `SHA-256: সফল ✓  %s` | `%s` = পুরো 64-অক্ষরের hash। 378 px লাইনে hash কাটবেই (V-11) — hash রাখা না ছোট করা, সেটা C2-র সিদ্ধান্ত; hash Log + Checksum dialog-এ থাকেই। |
| `verify_failed` | `SHA-256: FAILED — %s` | `SHA-256: ব্যর্থ — %s` | `%s` = error। BN ~144 px + error। |
| `verify_not_yet` | `SHA-256: not verified yet` | `SHA-256: এখনও যাচাই হয়নি` | ISO আছে, verify হয়নি। BN ~164 px। |
| `status_using_image` | `Using image: %s` | `ব্যবহৃত ইমেজ: %s` | `%s` = ISO **ফাইলের নাম** (পুরো path নয়)। Rufus status bar-এর বাম pane (video f_010/f_024)। লম্বা নামে BN ~275 px < 378 px। |
| `section_status` | `Status` | `স্ট্যাটাস` | Progress bar-এর ওপরের section header (Rufus-এ আছে, KalaBoot-এ ছিল না — video D-06)। C2 ব্যবহার করবে। |

**ইংরেজি path-এ Rufus wording এখনই live:** `state.rs`-এর `verify_line()` / `progress_bar_view()` / `Status::bar_text()` (VerifyingIso) এখন "Computing image checksums…" লেখে — `app.rs` আগে থেকেই এই helper-গুলো ডাকে, তাই EN UI-তে লেখা বদলে গেছে। BN-তে দেখাতে C2-কে `verify_line_lang()` / `progress_bar_view_lang()` / `verify_line_for_state()` ডাকতে হবে (§৩ দেখো)। MB/s + ETA KalaBoot-এর অতিরিক্ত তথ্য হিসেবে রাখা হয়েছে (video D-30, INTENDED)।

### ১.২ CLOSE / CANCEL — state অনুযায়ী লেবেল (interaction V-06, video D-09)

| Key | EN | BN | মন্তব্য |
|---|---|---|---|
| `close_button` | `CLOSE` | `বন্ধ করুন` | **নতুন key।** Idle অবস্থায় নিচের ডান বোতামে `CLOSE`; কাজ চললে একই বোতামে `CANCEL`। আগের `close` key (`Close` / `বন্ধ করুন`, title case) dialog-এর বোতামের — সেটা বদলানো হয়নি, দুটো আলাদা বোতাম। |

State নিয়ম `state.rs`-এ (§২.১): `Status::is_busy()` + `AppState::close_cancel_key()`। ক্লিকের আচরণ (`on_cancel_clicked`) বদলানো হয়নি — শুধু লেবেলের key দেওয়া হয়েছে।

### ১.৩ Tooltip লেখা (interaction V-10, P2)

Tooltip নিজের লেখা অনুযায়ী চওড়া হয়, তাই এখানে প্রস্থের বাজেট নেই — শুধু সংক্ষিপ্ত রাখা হয়েছে।

| Key | EN | BN | কোথায় (C3 বসাবে) |
|---|---|---|---|
| `acc_speed_test` | `Test drive speed` | `ড্রাইভের গতি পরীক্ষা করুন` | Speed-test বোতামের tooltip — এতদিন কোনো key-ই ছিল না। |
| `acc_adv_toggle` | `Toggle advanced options` | `উন্নত অপশনগুলি দেখান বা লুকান` | দুই advanced toggle-ই (drive + format) একই tooltip দেখায় — Rufus-ও তাই করে (video f_015)। |
| `acc_partition_scheme` | `Partition scheme` | `পার্টিশন স্কিম` | Partition combo tooltip। |
| `acc_target_system` | `Target system` | `টার্গেট সিস্টেম` | Target combo tooltip। |
| `acc_file_system` | `File system` | `ফাইল সিস্টেম` | File system combo tooltip। |
| `acc_cluster_size` | `Cluster size` | `ক্লাস্টার সাইজ` | Cluster combo tooltip। |
| `acc_select` | `Click to select or download an image...` | `ইমেজ নির্বাচন বা ডাউনলোড করতে ক্লিক করুন...` | SELECT বোতামের tooltip — Rufus-এর লেখাই (video f_009)। |
| `acc_checksum` | `Compute image checksums` | `ইমেজ চেকসাম হিসাব করুন` | `#` checksum বোতামের tooltip। বোতামটা এখনো KalaBoot-এ নেই (video D-07) — বোতাম বানানো C2-র কাজ, লেখাটা এখানে তৈরি। |

### ১.৪ Warning dialog — "Do not show again" (interaction V-09)

| Key | EN | BN | মন্তব্য |
|---|---|---|---|
| `warning_dont_show_again` | `Do not show this message again` | `এই বার্তাটি আর দেখাবেন না` | Rufus `IDD_NOTIFICATION`-এর checkbox। BN ~150 px; Warning dialog 520 px চওড়া, checkbox row-এ আঁটে। Default off; suppression-এর সংরক্ষণ C3-র dialog-এর কাজ। |

### ১.৫ New Version dialog — সব string (interaction V-07)

Rufus `IDD_NEW_VERSION`-এর সমতুল্য; KalaBoot-এ এতদিন শুধু এক লাইনের MessageBox ছিল।

| Key | EN | BN | মন্তব্য |
|---|---|---|---|
| `newver_title` | `New version available` | `নতুন সংস্করণ পাওয়া গেছে` | Dialog title। BN ~163 px। |
| `newver_available` | `A newer version of KalaBoot is available: %s` | `KalaBoot-এর নতুন সংস্করণ পাওয়া গেছে: %s` | `%s` = নতুন সংস্করণ (`v1.1.0`)। |
| `newver_notes` | `Release notes` | `রিলিজ নোট` | Scrollable notes বাক্সের label। |
| `newver_download` | `Download` | `ডাউনলোড` | Download বোতাম। |
| `newver_downloading` | `Downloading update…` | `আপডেট ডাউনলোড করা হচ্ছে…` | Download চলাকালীন লেখা। |

Close বোতামে আগের `close` key-ই ব্যবহার হবে; "already latest" লাইনে আগের `log_no_update` key-ই ব্যবহার হবে — দুটোই duplicate করা হয়নি। Dialog-এর layout/আচরণ (download progress, release notes box) C3-র কাজ।

### ১.৬ "Test speed" — hard-coded ইংরেজি থেকে i18n key (layout P2-5)

| Key | EN | BN | প্রস্থ |
|---|---|---|---|
| `speed_test` | `Test speed` | `গতি পরীক্ষা` | বোতাম 92 px: EN ~62 px, BN ~64 px — দুটোই আঁটে। |
| `checksum_copied` | `SHA-256 copied to clipboard` | `SHA-256 ক্লিপবোর্ডে কপি হয়েছে` | Copy SHA-256 চাপার feedback (interaction V-16 — বোতামটা এতদিন নীরব ছিল)। C3 দেখাবে। |

`speed_test` key-টা `i18n.rs`-এ যোগ করা হয়েছে; `core` `speed.rs`-এর `BUTTON_LABEL = "Test speed"` আর `app.rs:2362`-এর ব্যবহার বদলানো C2-র কাজ (core আমার owned file নয়)।

### ১.৭ বাংলা label ছোট করা (layout P1) — বদলানো ২টি key

| Key / জায়গা | আগে | পরে | প্রস্থের হিসাব |
|---|---|---|---|
| `bad_blocks` BN (checkbox, 196 px — P1-1) | `ডিভাইসে খারাপ ব্লক পরীক্ষা করুন` — 19 cluster ≈ 182 px + বাক্স/gap ~17 px ≈ **199 px > 196 px, কাটে** | `খারাপ ব্লক পরীক্ষা করুন` — 14 cluster ≈ 134 px + 17 px ≈ **151 px < 196 px** | "ডিভাইসে" বাদ দেওয়া হয়েছে — checkbox-টা Format Options-এ, নির্বাচিত ডিভাইসের প্রসঙ্গেই আছে, তাই অর্থ বদলায় না। EN `Check device for bad blocks` বদলানো হয়নি (~184 px সহ বাক্স, আঁটে)। |
| `danger_blocked` EN+BN, লাইন ২ (danger panel 378×44 px, bold 12 px — P1-3) | EN: `This disk holds the operating system. KalaBoot will never write to it. Choose another device.` — ~577 px bold; BN: `এই ডিস্কে অপারেটিং সিস্টেম আছে। KalaBoot এতে কখনও লিখবে না। অন্য ডিভাইস বেছে নিন।` — ~547 px। লাইন ২ দুই লাইনে wrap হয়ে মোট ৩ লাইন × ~18 px ≈ 54 px > 44 px — **শেষ লাইন কাটে** (EN-ও 1 px ওভার ছিল)। | EN: `KalaBoot never writes here. Choose another device.` — **~325 px bold < 378 px**; BN: `লেখা বন্ধ। অন্য ডিভাইস বেছে নিন।` — **~197 px < 378 px** | দুই লাইনই এখন এক লাইনে আঁটে: মোট ২ লাইন × ~18 px ≈ 36 px < 44 px। লাইন ১ (`BLOCKED — SYSTEM DISK` / `ব্লক করা হয়েছে — সিস্টেম ডিস্ক`, BN ~184 px) বদলানো হয়নি। |
| `footer_text` — নতুন key (footer 378 px — P1-2) | Hard-coded `app.rs`-এ: `KalaBoot v1.0.0  •  WCAG 2.2 AA  •  Gate: WCAG 2.2, APCA supplementary` — 70 অক্ষর ≈ **434 px > 378 px, কাটে** | `KalaBoot v%s  •  WCAG 2.2 AA  •  Gate: WCAG 2.2` — **~310 px < 378 px** | `, APCA supplementary` footer থেকে বাদ দেওয়া হয়েছে (দাবিটা ডকেই থাকে); `%s` = সংস্করণ (`1.0.0`)। লেখাটা Latin-only বলে EN আর BN একই string — ইচ্ছাকৃত। Footer-এ key বসানো C2-র কাজ। |
| `copy_sha256` BN (88 px বোতাম) | `SHA-256 কপি` — ~69 px | **বদলানো হয়নি — আগেই আঁটে** | EN `Copy SHA-256` ~74 px, BN ~69 px — দুটোই 88 px-এ আঁটে (আগের comment-এর ~70 px হিসাব মিলেছে)। |

**যাচাই বাকি (আসল Windows):** উপরের সব প্রস্থ Nirmala UI-র গড় advance ধরে হিসাব — `GetTextExtentPoint32W` দিয়ে মাপা হয়নি। বিশেষ করে `bad_blocks` BN (margin ~36 px) আর danger EN লাইন ২ (bold, margin ~53 px) আসল Windows-এ বাংলা screenshot দিয়ে যাচাই করতে হবে।

## ২. State helper — `state.rs`

### ২.১ CLOSE / CANCEL

```rust
impl Status {
    /// কাজ চলছে কিনা: VerifyingIso | Writing | VerifyingAfterWrite
    pub fn is_busy(&self) -> bool;
}
impl AppState {
    /// নিচের ডান বোতামের i18n key: কাজ চললে "cancel", idle-তে "close_button"
    pub fn close_cancel_key(&self) -> &'static str;
}
```

`close_cancel_key()` `writing` flag-ও দেখে (belt & braces — status ইতিমধ্যে `Writing` হলেও)।

### ২.২ Verify লেখার localized helper

```rust
pub fn verify_line_lang(lang, percent, bytes_per_sec, eta_secs) -> String;
pub fn verify_line(percent, bytes_per_sec, eta_secs) -> String; // EN form, আগের মতোই ডাকা যায়
pub fn progress_bar_view_lang(lang, status, percent) -> (f32, String);
pub fn progress_bar_view(status, percent) -> (f32, String);     // EN form
pub fn verify_line_for_state(lang, state: &AppState) -> String;
```

- `verify_line_lang` / `progress_bar_view_lang`: শুধু verify-চলাকালীন শাখাটাই localized (`verify_computing` key)। বাকি bar লেখা (`READY`, `SHA-256 PASS`, `Copying ISO files: …` ইত্যাদি) এখনো ইংরেজি — সেগুলোর BN এই ধাপের scope নয়, follow-up হিসেবে খোলা আছে।
- `verify_line_for_state`: `update_ui()`-তে inline লেখা verify-line `match`-টাই pure helper হিসেবে তোলা — C2 এটা ডাকলে verify line পুরো বাংলায় আসে (আগের inline form PASS/FAILED/`not verified yet` hard-coded ইংরেজি লিখত)।

### ২.৩ Dirty-check helper — `UiSnapshot` / `UiChanges` (interaction V-01)

`update_ui()`-র সমস্যা: প্রতি timer tick আর প্রতি progress message-এ সবকিছু আবার লেখে — Boot + Image-option combo-তে `CB_RESETCONTENT` (খোলা dropdown বন্ধ হয়ে যায়), volume edit-এ `SetWindowTextW` (টাইপ করার সময় caret শুরুতে লাফায়)। Fix: শুধু বদলানো অংশ লিখতে হবে।

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct UiSnapshot {
    pub lang: crate::i18n::Lang,
    pub start_enabled: bool, pub danger_visible: bool,
    pub status: Status, pub iso_verified: bool, pub iso_sha256: Option<String>,
    pub iso_selected: bool, pub iso_path: Option<String>,
    pub image_option: String, pub write_mode: WriteMode, pub iso_is_windows: bool,
    pub partition_scheme: PartitionScheme, pub target_system: TargetSystem,
    pub file_system: FileSystem, pub cluster_size: ClusterSize,
    pub volume_label: String,
    pub quick_format: bool, pub create_extended_label: bool, pub check_bad_blocks: bool,
    pub current_file: String, pub current_file_size: u64,
    pub percent: f32, pub bytes_per_sec: f64, pub eta_secs: Option<u64>,
    pub device_count: usize, pub elapsed_secs: u64,
}
impl UiSnapshot {
    pub fn capture(state: &AppState, lang: Lang) -> Self;
    pub fn diff(&self, prev: &Self) -> UiChanges;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiChanges {
    pub start_enabled: bool, pub danger_panel: bool, pub verify_line: bool,
    pub boot_combo: bool, pub image_combo: bool,
    pub partition_combo: bool, pub target_combo: bool,
    pub fs_combo: bool, pub cluster_combo: bool,
    pub volume_label: bool, pub checkboxes: bool,
    pub progress: bool, pub status_line: bool,
}
impl UiChanges {
    pub const fn none() -> Self;   // কিছুই বদলায়নি — কিছু লিখবে না
    pub const fn all() -> Self;    // সব বদলেছে — প্রথম paint / ভাষা বদল
    pub fn any(&self) -> bool;
}
```

শুধু input রাখা হয়েছে — `update_ui()` যা যা আঁকে, তার প্রতিটা লেখাই এই input + ভাষার pure function, তাই input তুলনা করলেই আঁকা লেখা তুলনা করা হয় (test-গুলো rendered string-এর সঙ্গে cross-check করে)।

**দুটো সূক্ষ্ম নিয়ম (ইচ্ছাকৃত):**
- Verify line `percent` / `bytes_per_sec` / `eta_secs` পড়ে শুধু `VerifyingIso` অবস্থায় — লেখা চলার সময় একই field বদলালেও verify line `SHA-256: PASS`-ই থাকে, তাই progress তুলনা status-এর ওপর gate করা। Status বদলালে (যেমন verify শেষে) line এমনিতেই refresh হয়।
- Status line progress field পড়ে শুধু ফাইল কপি চললে (`current_file` খালি নয়); idle-তে শুধু `device_count` + `elapsed_secs` পড়ে — তাই verify chunk-এ idle status line আবার লেখা হয় না।

**Contract — C2 `app.rs`-এ যা করবে (আমি `app.rs` ছুঁইনি, `update_ui()` বদলাইনি):**
1. `App`-এ আগের snapshot রাখবে (`Option<UiSnapshot>`, প্রথমে `None`)।
2. প্রতিটা `update_ui()`-তে নতুন snapshot `capture` করবে, `new.diff(old)` নেবে (আগের snapshot না থাকলে `UiChanges::all()`), শুধু flag ওঠা অংশগুলো লিখবে, তারপর নতুন snapshot store করবে — কিছু না লিখলেও store করবে, যাতে পরের call সর্বশেষ state-এর সঙ্গে তুলনা করে।
3. Timer tick-এ তাহলে শুধু status line (elapsed সেকেন্ড) আর চলমান কাজের progress bar আবার লেখা হবে — combo বা volume edit কখনো নয়; খোলা dropdown খোলা থাকবে, caret যেখানে আছে সেখানেই থাকবে।
4. ভাষা বদলালে `diff` নিজেই `UiChanges::all()` ফেরত দেয় — পূর্ণ refresh।
5. Float তুলনা exact: একই percent/speed মানেই একই আঁকা লেখা। NaN এলে সবসময় unequal ধরা হবে (নিরাপদ দিকে — অপ্রয়োজনীয় লেখা, বাসি লেখা নয়); progress মান upstream-এ 0–100-এ clamp করা থাকে, তাই NaN আশা করা হয় না।

## ৩. C2 / C3-র জন্য wiring তালিকা

| কাজ | কার | Call / key |
|---|---|---|
| Verify line পুরো localized করা | C2 | `verify_line_for_state(ui_lang(), &state)` — `update_ui()`-র inline match-এর বদলে |
| Verify line শুধু (state ছাড়া) | C2 | `verify_line_lang(lang, percent, bytes_per_sec, eta_secs)` |
| Bar text BN-তে | C2 | `progress_bar_view_lang(lang, status, percent)` |
| CLOSE/CANCEL লেবেল | C2 | `t(lang, state.close_cancel_key())` — `WM_DRAWITEM`-এ `t(lang, "cancel")`-এর বদলে |
| `update_ui()` dirty-check | C2 | `UiSnapshot::capture` + `diff` (§২.৩-এর contract অনুযায়ী); snapshot `App`-এ রাখবে |
| Status bar "Using image:" | C2 | `t1(lang, "status_using_image", file_name)` — ISO ফাইলের নাম দিয়ে (V-15; status line-এর বাম pane) |
| "Status" section header | C2 | `t(lang, "section_status")` |
| Footer | C2 | `t1(lang, "footer_text", VERSION)` — `app.rs:2399`-এর hard-coded format-এর বদলে |
| "Test speed" বোতাম | C2 | `t(lang, "speed_test")` — `core` `BUTTON_LABEL`-এর বদলে (label) |
| Speed-test tooltip | C3 | `t(lang, "acc_speed_test")` |
| Advanced toggle tooltip (দুটোই) | C3 | `t(lang, "acc_adv_toggle")` |
| Combo tooltip (৪টা) | C3 | `acc_partition_scheme` / `acc_target_system` / `acc_file_system` / `acc_cluster_size` |
| SELECT tooltip | C3 | `t(lang, "acc_select")` |
| `#` বোতাম + tooltip | C2 বোতাম, C3 tooltip | বোতাম C2 বানাবে; tooltip `t(lang, "acc_checksum")` |
| Warning "Do not show again" checkbox | C3 | `t(lang, "warning_dont_show_again")` — checkbox + suppression সংরক্ষণ |
| New Version dialog | C3 | `newver_title` / `newver_available` / `newver_notes` / `newver_download` / `newver_downloading`; Close-এ `close`, "already latest"-এ `log_no_update` |
| Copy SHA-256 feedback | C3 | `t(lang, "checksum_copied")` |

## ৪. Figma change spec নোট (লেখা-সংক্রান্ত বদল)

Figma file ছোঁয়া হয়নি — শুধু লেখা/টোকেন মান, Figma builder-এর জন্য:

| জায়গা | Figma-তে কী বদলাবে |
|---|---|
| Bad-blocks checkbox (BN) | `ডিভাইসে খারাপ ব্লক পরীক্ষা করুন` → `খারাপ ব্লক পরীক্ষা করুন` (196 px checkbox-এ আঁটাতে)। |
| Danger panel (EN + BN) | লাইন ২: EN `KalaBoot never writes here. Choose another device.`; BN `লেখা বন্ধ। অন্য ডিভাইস বেছে নিন।` — দুই লাইনেই আঁটে, panel 44 px-ই থাকে। |
| Footer | `KalaBoot v1.0.0 • WCAG 2.2 AA • Gate: WCAG 2.2` — `, APCA supplementary` বাদ। |
| Verify line / bar (verify চললে) | `Computing image checksums: X%` (Rufus wording) — KalaBoot-এর MB/s + ETA তার পরে থাকে (`• 59 MB/s • ETA 00:01:20` ধাঁচে)। |
| Status section | Progress bar-এর ওপরে `Status` header যোগ (Rufus-এর মতো, বোল্ড + ডানে rule line)। |
| Status bar | ISO থাকলে বাম pane-এ `Using image: <ফাইলের নাম>`; ডান pane-এ timer (শুধু operation চললে)। |
| নিচের ডান বোতাম | Idle-তে `CLOSE`, কাজ চললে `CANCEL` (একই বোতাম, লেবেল বদলায়)। |
| Warning dialog | `Do not show this message again` checkbox যোগ (OK/Cancel row-এর ওপরে/নিচে, Rufus `IDD_NOTIFICATION`-এর মতো)। |
| New Version dialog | নতুন screen: title `New version available`, সংস্করণ লাইন, `Release notes` scroll box, `Download` বোতাম, download progress। Figma-তে এই screen ছিল না (10 screen-এ নেই)। |
| Checksum dialog | Copy চাপলে feedback লেখা (`SHA-256 copied to clipboard` / `SHA-256 ক্লিপবোর্ডে কপি হয়েছে`) — Figma-তে feedback state যোগ। |
| Icon row | Speed-test বোতামে `Test speed` (EN) / `গতি পরীক্ষা` (BN) label; tooltip `Test drive speed`। |

## ৫. যাচাইয়ের ফল

Build directory: `CARGO_TARGET_DIR=$HOME/workspace/kalaboot/target-audit-c4` (sccache shared)। Commit/push করা হয়নি।

| যাচাই | ফল |
|---|---|
| `rustfmt --check` (শুধু আমার ২ file) | **পাস** |
| Linux clippy `-p kalaboot-windows --all-targets -- -D warnings` | **0 warning** |
| `cargo test -p kalaboot-windows --bin kalaboot` | **১২৩ পাস, 0 fail** (আগে ১১০ — নতুন ১৩: i18n ২ + state ১১) |
| `cargo fmt --all -- --check` (workspace) | **শুধু `dialogs.rs`-এ fail** — ওটা C3-র file, C3 এখন সেটা edit করছে (concurrent কাজ); আমি ছুঁইনি, তাই ঠিকও করিনি। আমার ২ file পাস। |

**নতুন test-গুলো যা বাঁধে:** সব নতুন key দুই ভাষায় আছে + placeholder বসে; ছোট করা ৪ জায়গার প্রস্থের বাজেট (bad-blocks, danger ২ লাইন, footer, Copy SHA-256, Test speed, verify লেখা, Using image, Warning checkbox); Rufus wording EN+BN; verify line-এর ৫ রূপ (select/not-yet/verifying/pass/failed); CLOSE/CANCEL নিয়ম (idle/busy/writing flag); `UiSnapshot::diff` — volume-শুধু বদল, timer tick-এ শুধু status line, verify chunk-এ verify+progress (status line নয়), ISO বদলে boot combo+verify+progress, danger toggle-এ শুধু danger panel, ভাষা বদলে full refresh, আর rendered string-এর সঙ্গে cross-check।

**Windows clippy / cross-check — এই মুহূর্তে মাপা যায়নি:** `cargo check --target x86_64-pc-windows-msvc` এখন ৫টি error দেয় — সব `dialogs.rs`-এ (C3-র চলমান edit: `KB_WARNING`/`KB_DANGER`, `dlu_x_to_px`, `DialogData` field) — আমার file-এ একটাও নয়। আমার file-গুলো stash করে (C1-এর change-সহ) একই check চালিয়েও একই error পাওয়া গেছে — অর্থাৎ error-গুলো আগে থেকেই ছিল, আমার বদলে আসেনি। C3-র `dialogs.rs` শেষ হলে Windows check আবার চালাতে হবে; তখন আমার নতুন API-গুলো (C2/C3 wire না করা পর্যন্ত) C1-এর ১২টার মতোই dead-code হিসেবে দেখাবে — নতুন `#[allow(dead_code)]` যোগ করা হয়নি, wire করলেই মিটবে। নতুন dead-code item-গুলো: `verify_line_lang`, `progress_bar_view_lang`, `verify_line_for_state`, `Status::is_busy`, `AppState::close_cancel_key`, `UiSnapshot`, `UiChanges` (+ methods)।

## ৬. যা করা হয়নি / খোলা বিষয়

- **`app.rs` / `dialogs.rs`-এ কিছুই wire করা হয়নি** — সব key/helper C2/C3-র wiring-এর অপেক্ষায় (§৩-এর তালিকা)। EN verify wording ব্যতিক্রম: `verify_line()`/`progress_bar_view()` `app.rs` আগে থেকেই ডাকে বলে EN-তে Rufus wording এখনই live।
- **Bar লেখার BN:** শুধু verify-চলাকালীন শাখাটাই localized; `READY` / `SHA-256 PASS` / `Copying ISO files: …` / `CANCELLED — INCOMPLETE` / `ERROR` এখনো ইংরেজি — follow-up।
- **প্রস্থ যাচাই বাকি:** সব প্রস্থ cluster-গড় ধরে হিসাব (±২০%) — আসল Windows-এ `GetTextExtentPoint32W` + বাংলা screenshot দিয়ে যাচাই করতে হবে (bad-blocks, danger panel, footer)।
- **Boot combo tooltip দেওয়া হয়নি** — boot combo-তে ISO-র নামই tooltip হিসেবে dynamic দেখানো উচিত, সেটা C2-র সিদ্ধান্ত।
- **`locales.rs`-এর Rufus locale table ছোঁয়া হয়নি** — `("IDC_BAD_BLOCKS", "ডিভাইসে খারাপ ব্লক পরীক্ষা করুন")` ওখানে আগের মতোই আছে; ওটা Rufus-এর `.loc` ডেটা, KalaBoot-এর নিজের BN table (`i18n.rs`) আলাদা — `t()` BN-তে সবসময় `i18n.rs`-ই পড়ে।
- **C3-র চলমান `dialogs.rs` edit-এর সঙ্গে সংঘাত নেই** — আমার file দুটো আলাদা; তবে C3 শেষ না করা পর্যন্ত Windows cross-check / Windows clippy-র ফল মাপা যাবে না।
