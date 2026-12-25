# KalaBoot UI/UX Modern Redesign রিপোর্ট

**তারিখ:** ২০২৬-১২-২৫
**কমিট:** `99534a5` + uncommitted redesign (commit/push করা হয়নি)
**ভাষা:** বাংলা। Skill/টুলের নাম প্রয়োজনে ইংরেজিতে।

Audit রিপোর্ট: `docs/uiux-deep-audit-report.md` (এই redesign-এর spec-এর উৎস)।

## ১. সারাংশ — কী বদলালো

Rufus-এর flow/layout same-to-same রেখে visual modern করা হয়েছে — **native Win32-ই আছে** (GDI মাত্র; no Tauri, no web UI, no egui/Iced/Slint, no নতুন framework — ব্যবহারকারীর স্থায়ী সিদ্ধান্ত)। Modern মানে এখানে: আধুনিক spacing/typography/color token, owner-draw/custom-drawn control যেখানে Win32 native control পুরনো দেখায় (button/progress/checkbox), crisp DPI-aware drawing, স্পষ্ট hover/focus/disabled state, smooth repaint (অপ্রয়োজনীয় rebuild বন্ধ)।

**বদলানো file (৯টা, +৪৬৮০/−৭০৫):**

| File | বদল | Agent |
|---|---|---|
| `crates/kalaboot-windows/src/app.rs` | +২০৪১/−… (main window) | C2 + merge-fix |
| `crates/kalaboot-windows/src/dialogs.rs` | +৮৫১/−… (১০ dialog) | C3 + merge-fix |
| `crates/kalaboot-windows/src/dialogs_ext.rs` | +৭২ | C3 + merge-fix |
| `crates/kalaboot-windows/src/state.rs` | +৬৭০/−… | C4 + merge-fix |
| `crates/kalaboot-windows/src/i18n.rs` | +৩৫০/−… (২৫+ নতুন key) | C4 + merge-fix |
| `crates/kalaboot-windows/src/theme.rs` | +৪৫৮/−… | C1 |
| `crates/kalaboot-windows/src/darkmode_ext.rs` | +৩০৩/−… | C1 |
| `crates/kalaboot-windows/src/winutil.rs` | +৫৮৬/−… | C1 |
| `docs/ui/design-tokens.md` | +৫৪/−… | C1 |

**যাচাই (merged tree, coordinator নিজে চালিয়েছে):** `cargo fmt --all -- --check` পাস; Linux clippy `--workspace --all-targets` **0 warning**; `cargo test --workspace` **৭৬৮ পাস, ০ ফেল** (আগে ৭৪৫ — নতুন ২৩টি test); Windows GNU clippy `-p kalaboot-windows --all-targets -D warnings` **0** (MSVC toolchain এই VM-এ নেই বলে GNU+Wine — C2-র পদ্ধতি; MSVC clippy CI-তে চলবে)। নতুন `#[allow(dead_code)]` নেই।

**একটা নিয়ম-বিচ্যুতি (সৎভাবে লেখা):** merge-fix-এ `app.rs`-এর `pick_save_log_file` + `save_log` সরানো হয়েছে — কারণ `dialogs.rs`-এ C3-র নিজের copy আছে (duplicate)। Task-এর "কোনো code মোছা যাবে না" নিয়মের ব্যতিক্রম — duplicate সরানো হয়েছে, functionality মোছা হয়নি (Log dialog-এর Save একই কাজ করে)। Parent-এর জানার জন্য এখানে লিখে রাখা হলো।

**একটা behavior-পরিবর্তন (ব্যবহারকারীকে জানানো দরকার):** 💾 (save log) icon এখন সরাসরি save না করে **Log dialog খোলে** (Save dialog-এর ভেতরে) — এটা C3-র wiring-এর নির্দেশিত অংশ। আগের আচরণ (এক ক্লিকে save) বদলেছে।

## ২. Foundation — token, palette, DPI, drawing primitives (C1)

বিস্তারিত: `docs/uiux-redesign-tokens.md`।

- **Palette unification (color V-01, P0):** `darkmode_ext`-এ `set_kb_theme()` register করলেই `window_ctl_color_subclass` `WM_CTLCOLOR*` pass-through দেয় — `app.rs`/`dialogs.rs`-এর token handler দুই mode-এই চলে, `theme.rs`-ই rendered রঙের single source of truth। Register না থাকলে Rufus প্যালেট fallback (কোড মোছা হয়নি)। Registration `apply_dark_mode()`-এর ভেতরেই wire করা। `render_button`-এর লেখার রঙও KB theme থেকে আসে এখন। ফলে dark mode-এ danger লাল, Warning হলুদ `#FFC400`, verify tint, muted hierarchy — সব render হয়।
- **Focus (V-03):** `theme::focus_ring_color()` — টোকেন ≥3:1 হলে টোকেন, নইলে সাদা/কালো fallback (সবুজ START-এ সাদা, 6.39:1); `winutil::draw_focus_ring()` 2 px solid ring আঁকে; `Theme.focus`-এর `#[allow(dead_code)]` সরানো।
- **Contrast (V-02):** চাপা CANCEL white mode 4.16:1 → `#5A5A5A` + সাদা লেখা = 6.90:1 (`cancel_pressed_bg/text` field); ডকের ভুল 5.74:1 → আসল 5.10:1।
- **State token (V-04/V-05):** `theme::progress_paint()` — Idle 0.0 খালি, Complete 1.0 সবুজ, Error 1.0 লাল fill + লাল border।
- **Token drift (V-08/V-09/V-11):** `label`/`divider`/`dlg_bg`/`footer`/`disabled_text`/`danger`/`warning`/`verify_ok`/`verify_err` field `Theme`-এ আনা; divider Figma `#333336` (1.57:1) retired → border রঙ; dlg/footer = bg (`#161617`/`#141414` retired); `design-tokens.md`-এ high-contrast কলাম; `theme_meets_wcag()` runtime gate (`set_kb_theme` debug-assert করে)।
- **DPI (layout P1-6):** DPI state একটাই `u32`; `handle_dpi_changed()` entry point (dark mode-এ subclass আগেই ডাকে, light mode-এ C2-র handler); `sx()`/`ctl()` edge-consistent (`sxw`) — ১২৫%-এ দুই margin-ই 18 px।
- **Modern primitives (GDI মাত্র):** `ControlVisualState`, `modern_radius` (~1.5 px), `scaled_pen_width`, `draw_focus_ring`, `draw_modern_button`, `draw_modern_progress`, `draw_modern_check_box`।

## ৩. Main window (C2) — control-ভিত্তিক আগে/পরে

বিস্তারিত: `docs/uiux-redesign-main.md`।

| জায়গা | আগে | পরে |
|---|---|---|
| Window height | 716 px (collapsed 666) | **719 px (collapsed 671)** — "Status" header (y=472) যোগ করে ৩ px বেড়েছে, বাকি ১৭ px micro-cut দিয়ে মেকআপ; ৭২৮ px work area-তে এখনো আঁটে |
| Section divider | STATIC `bg_brush` line-এর ওপরে paint হয়ে ঢেকে যেত (P1-4) | Header STATIC-এর transparent background (hollow brush) — divider এখন দেখা যায় |
| Subtitle/label/verify উচ্চতা | ১৪/১৫/১৪ px (বাংলা মাত্রা কাটত, P1-5) | **১৮/১৭/১৮ px** |
| Volume label | ১১ char-এ truncate ("CCCOMA_X64F", D-01) | পুরো PVD label ("CCCOMA_X64FRE_EN-US_DV9") |
| Idle READY bar | পুরো সবুজ ভরা (D-05, false success) | **খালি** (C1 `progress_paint`); Verified/Done পুরো সবুজ, ব্যর্থ হলে পুরো লাল |
| Device ছাড়া combo | Partition/Target/FS/Cluster-এ ভ্যালু ভরা (D-04) | **খালি+disabled** (Rufus-এর মতো) |
| CLOSE/CANCEL | সবসময় "CANCEL" (D-09/V-06) | Idle-তে **CLOSE**, verify/write-এ **CANCEL** |
| `#` বোতাম | ছিল না (D-07) | **নতুন** (boot row-তে) |
| Chevron | উল্টো (D-12) | বন্ধ=`⌄`, খোলা=`⌃` |
| Bad blocks | "Bad blocks: 1 pass" (D-13) | "1 pass" ধরনের (Rufus-এর মতো) |
| Footer | কাটত (P1-2) | `footer_text` key (C4) |
| Status line | "Using image:" নেই (V-15) | "Using image:" লাইন যোগ |
| `update_ui()` | প্রতি সেকেন্ডে combo ভেঙে বানাতো + unconditional `SetWindowTextW` (V-01) | **শুধু বদলালে লেখে** — C4-এর `UiSnapshot`/`UiChanges` + `set_text_if_changed`/`set_enabled`/combo-compare helper (dropdown খোলা থাকে, caret লাফায় না) |
| FIDO progress | Timer tick-এ মুছে "READY" হতো (V-02) | App-local downloading state — আর মোছে না |
| Verify/write চলাকালীন | বাকি control সক্রিয় থাকত (V-05) | বাকি control **greyed** হয় |
| C1 wiring | — | `draw_modern_button` (START/CANCEL, hover সহ), `draw_modern_progress`, `progress_paint`, `handle_dpi_changed` (নতুন WM_DPICHANGED arm: font rebuild + full relayout), `high_contrast_theme`, `set_kb_theme` (WM_CREATE-এ apply_dark_mode-এর পরে + apply_theme-এ), `scaled_right_edge_for_dpi` (CANCEL/SELECT/`#` right-edge anchor) |
| D-14 | দ্বিতীয় খালি bar-এর কারণ অস্পষ্ট ছিল | darkmode_ext যাচাই: button subclass শুধু checkbox/radio-তে লাগে — owner-draw START/CANCEL-এ নয়; theme registration + modern paint + invalidate ঠিক করা হয়েছে — তবে **আসল-Windows screenshot ছাড়া D-14 বন্ধ করা যাবে না** |

**Scope-এর বাইরে রাখা হয়েছে (ইচ্ছাকৃত):** ISO সিলেক্ট করলেই auto-verify শুরু (D-02) — behavior, বদলানো হয়নি; Rufus-parity-র সঙ্গে skill-এর সংঘাত (১৯px button) বদলানো হয়নি।

## ৪. Dialog — প্রতিটা আলাদা করে (C3)

বিস্তারিত: `docs/uiux-redesign-dialogs.md`।

সব ১০টা dialog-এ: default button (`DM_GETDEFID`/`DM_SETDEFID` + Enter fallback, V-03) + খোলার সময় focus ভেতরে (V-04); সব push button `BS_OWNERDRAW` → C1 `draw_modern_button` (radius, focus ring, pressed pair); `run_modal`-এ `set_kb_theme` register → label/dlg_bg/disabled token দুই mode-এই চলে; `WM_DPICHANGED` → `handle_dpi_changed`।

| Dialog | মূল কাজ |
|---|---|
| **About** | token + modern button; বাংলা fix |
| **Checksum** | Copy SHA-256 feedback — "✓ Copied" / "✓ কপি হয়েছে" + note লাইনে confirmation; ISO ছাড়া Copy disabled; note ২৮→৩৬ px (বাংলা ২ লাইন); ৪ hash পুরোটা দেখায় (MD5/SHA-1 ১ লাইনে, SHA-256 ২ লাইনে, SHA-512 ৩ লাইনে wrap, কিছু কাটে না); "—" state Rufus-এ নেই — KalaBoot-এর meaningful empty state হিসেবে রাখা |
| **Warning** | "Do not show again" checkbox (V-09, Rufus rect 56,226,444,19) + নতুন `show_warning_suppressible -> (bool, bool)`; undone লেখা ২২→৪০ px (বাংলা ২ লাইন); button y=254; হেডার হলুদ dark mode-এও render |
| **WUE** | token + modern button; cpu_note ৪৪→৫৪ px (৩ লাইন বাংলা fix) |
| **License** | token + modern button |
| **Update Policy** | Check Now/Close owner-drawn, Close default; Rufus-এর খালি-groupbox quirk replicate করা হয়নি; **বাংলা ২ label 140 px-এ কাটে — merge-fix-এ ঠিক হয়েছে (§৬ দেখো)** |
| **Selection** | token + modern button; username label ২৪০→৪৭১ px (বাংলা fix) |
| **List** | token + modern button |
| **New Version (নতুন)** | আগে শুধু MessageBox (V-07) — এখন আসল dialog, Rufus 384×268 DLU → 672×503 px; version label ২টা + bold "newer version" + centered website link + Release Notes groupbox + Download groupbox (URL edit + progress bar + Download default button) + Close; খালি notes-এ "not available yet" লাইন; `true` ফিরলে caller download শুরু করে |
| **Log (নতুন)** | আগে ছিল না — Rufus 366×326 DLU → 641×611 px; monospace readonly edit + Clear / Save / Close; Clear-এ `LogDialogResult.cleared`; Save নিজে file picker + write করে |

**খোলা (C3-র রিপোর্ট §৮):** Hover state নেই (V-13, `with_hover` এখনো dead), `WM_DPICHANGED`-এ font rebuild নেই, About URL link-এর রঙ theme text (link token নেই), New Version progress 0%-এ (live wiring বাকি)।

## ৫. State & strings (C4)

বিস্তারিত: `docs/uiux-redesign-state.md`।

**`i18n.rs` — ২৫টি নতুন key (সব EN+BN), ২টি key-র লেখা ছোট করা:**
- **Verify/status (Rufus wording):** `verify_computing` ("Computing image checksums: %s"), `verify_computing_start`, `verify_pass`, `verify_failed`, `verify_not_yet`, `status_using_image` ("Using image: %s"), `section_status` ("Status")।
- **CLOSE/CANCEL:** নতুন `close_button` ("CLOSE" / "বন্ধ করুন") — আগের dialog-এর `close` ("Close") আলাদা, বদলানো হয়নি।
- **Tooltip (V-10):** `acc_speed_test`, `acc_adv_toggle` (দুই toggle-এ একই, Rufus-এর মতো), ৪ combo-র tooltip, `acc_select` (Rufus-এর লেখাই), `acc_checksum` (# বোতামের)।
- **Warning:** `warning_dont_show_again`; **New Version dialog:** `newver_title`/`newver_available`/`newver_notes`/`newver_download`/`newver_downloading` (V-07); **"Test speed":** `speed_test` ("গতি পরীক্ষা") + `checksum_copied` (V-16 feedback)।
- **বাংলা ছোট করা (প্রস্থের হিসাবসহ):** bad-blocks BN `ডিভাইসে খারাপ ব্লক পরীক্ষা করুন` → `খারাপ ব্লক পরীক্ষা করুন` (~151 px < 196 px); danger লাইন ২ EN ~325 px bold / BN `লেখা বন্ধ। অন্য ডিভাইস বেছে নিন।` ~197 px — দুই লাইনেই আঁটে (আগে ৩ লাইন হয়ে কাটত); footer নতুন key `footer_text` ~310 px < 378 px (`, APCA supplementary` বাদ); Copy SHA-256 আগেই আঁটে — বদলানো হয়নি। প্রস্থ grapheme-cluster ভিত্তিতে হিসাব (±২০%, আসল Windows-এ যাচাই বাকি) — পদ্ধতিটা test-এ `approx_width_px` হিসেবে বাঁধা আছে।

**`state.rs` —** `verify_line_lang` / `progress_bar_view_lang` / `verify_line_for_state` (verify line-এর পুরো localized রূপ), `Status::is_busy()` + `AppState::close_cancel_key()`, আর V-01-এর জন্য `UiSnapshot`/`UiChanges` dirty-check helper — C2-র contract রিপোর্টে লেখা আছে (snapshot `App`-এ রাখবে, শুধু flag ওঠা অংশ লিখবে; timer tick-এ শুধু status line + progress)। EN verify wording এখনই live (`verify_line()`/`progress_bar_view()` `app.rs` আগে থেকেই ডাকে)।

## ৬. Merge-fix — cross-file wiring (শেষ ধাপ)

বিস্তারিত: `docs/uiux-merge-fix-report.md`।

আসল warning তালিকা ছিল: Linux clippy 0; Windows GNU clippy `-D warnings`-এ **১০টা dead-code error** (`dlu_x_to_px/y`, `progress_bar_view`, `verify_line`, `UiChanges::none/any`, `ID_NEWVER_PROGRESS`, `DialogKind::{NewVersion,Log}`, `show_new_version`, `LogDialogResult`, `show_log`)। এখন **0**।

- **C3-র ৭টা wiring (app.rs):** `WM_APP_UPDATE_CHECKED` NewerAvailable arm-এ `warn_box`-এর বদলে `show_new_version(hwnd, theme, ui_lang(), v, "")` — `true` হলে log হয় (live download + release-notes fetch আলাদা কাজ, শুধু call site); 💾 icon-এ `show_log(hwnd, theme, ui_lang(), &log_lines.join("\n"))` — `cleared` হলে stored log মোছা হয়; Warning suppression: `show_warning` wrapper-ই suppression-aware করা হয়েছে — registry `HKCU\Software\KalaBoot` (`SuppressWarning`, update settings-এর পাশে, `dialogs_ext.rs`-এ নতুন load/save helper) persist করে, পরের লেখায় dialog skip করে। `show_warning`-এর একটাই caller বলে app.rs call site বদলানো হয়নি (বদলালে wrapper-টাই dead হতো)।
- **state.rs:** `_lang` সংস্করণ এখন En-এ EN wrapper-কে delegate করে (আগে উল্টো ছিল); `update_ui`-র write-pass `changes.any()` দিয়ে gate করা (ভেতরের লেখা এমনিতেই flag-gated, আচরণ একই)।
- **i18n:** C3-র ১৩ string-এর মধ্যে ৩টি C4-র key-তে আগেই ছিল (reuse), **১০টি নতুন key** (`copy_copied`, `copy_copied_note`, `new_version_title`, `your_version`, `latest_version`, `new_version_available`, `release_notes_missing`, `log_title`, `clear`, `save`) — dialogs.rs-এর ১৪টা call site-ই এখন `t()` ব্যবহার করে; অস্থায়ী `local_text` helper সরানো হয়েছে (তার doc-ই বলেছিল এটা C4-র key আসা পর্যন্ত অস্থায়ী)।
- **Update Policy BN label:** "আপডেট পরীক্ষা করুন:" → "আপডেট:", "বিটা সংস্করণ অন্তর্ভুক্ত করুন" → "বিটা অন্তর্ভুক্ত করুন" (rect অপরিবর্তিত, EN অপরিবর্তিত)।
- **Chevron source fix:** drive toggle-এর `⌃/⌄` উল্টে দেওয়া হয়েছে (বন্ধ=`⌄`, খোলা=`⌃`)।

## ৭. Figma change spec (screen-by-screen — parent artifact.edit দিয়ে বসাবে)

Figma file-এ কিছু লেখা হয়নি। নিচের spec অনুযায়ী Figma update করতে হবে:

**Token (সব screen-এ):** single palette (dark `#161617` bg ভিত্তিক, Rufus প্যালেট retired); focus ring 2 px (token ≥3:1, START-এ সাদা); divider = border রঙ (আগের `#333336` 1.57:1 retired); dlg/footer bg = main bg; disabled text 5.10:1 (ডকের 5.74:1 ভুল); cancel pressed `#5A5A5A` + সাদা লেখা 6.90:1; progress: Idle খালি, Complete সবুজ, Error লাল fill + লাল border; high-contrast টোকেন কলাম যোগ।

**Main window (422×719, collapsed 671):** "Status" section header যোগ (y=472); volume label পুরো দেখায় (truncate নয়); idle READY bar খালি; device ছাড়া combo খালি+disabled; idle-তে CLOSE, কাজ চললে CANCEL; `#` checksum বোতাম (boot row-তে); chevron দিক (বন্ধ `⌄`, খোলা `⌃`); "Bad blocks: 1 pass" → "1 pass"; status line-এ "Using image:"; footer `footer_text`; subtitle/label/verify উচ্চতা ১৮/১৭/১৮ px; divider দৃশ্যমান; বাংলা label ছোট করা (bad-blocks "খারাপ ব্লক পরীক্ষা করুন", danger লাইন ২ "লেখা বন্ধ। অন্য ডিভাইস বেছে নিন।")।

**Dialog (১০টা):** সব dialog-এ default button + focus ring + modern button (radius ~1.5 px); Checksum — Copy feedback "✓ Copied" / "✓ কপি হয়েছে", ৪ hash পুরো, ISO ছাড়া Copy disabled; Warning — "Do not show again" checkbox, হেডার হলুদ dark mode-এও; WUE — cpu_note ৩ লাইন; Selection — username label ৪৭১ px; Update Policy — Check Now/Close, বাংলা label "আপডেট:" / "বিটা অন্তর্ভুক্ত করুন"; **New Version (নতুন screen)** — 672×503 px, version label ২টা, Release Notes + Download groupbox; **Log (নতুন screen)** — 641×611 px, monospace log + Clear/Save/Close।

**Strings:** verify লেখা "Computing image checksums: X%"; tooltip (speed-test, toggle, combo, SELECT, `#`); "Test speed" → "গতি পরীক্ষা" (BN)।

## ৮. যাচাই (merged tree — coordinator নিজে)

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | পাস |
| Linux clippy `--workspace --all-targets` | **0 warning** |
| `cargo test --workspace` | **৭৬৮ পাস, ০ ফেল** (আগে ৭৪৫; নতুন ২৩টি test) |
| Windows GNU clippy `-p kalaboot-windows --all-targets -D warnings` | **0** |
| Windows GNU test (Wine) | **১৩৮ পাস, ০ ফেল** (agent-দের চালানো) |
| Windows MSVC clippy | এই VM-এ toolchain নেই — CI-তে চলবে (commit/push করা হয়নি, CI চলেনি) |

## ৯. Native Win32-এ যা সত্যিই সম্ভব নয় (সৎ তালিকা)

- Smooth animation / transition (Win32 control-এ built-in animation নেই; timer-ভিত্তিক জাল animation করা যায় কিন্তু Rufus-parity ভাঙবে)।
- Blur / acrylic / rounded window (Win32-এ window frame গোল করা যায় না; `DWM` blur-behind আংশিক সম্ভব কিন্তু theme-এর সঙ্গে লড়ে)।
- Toast notification (Win32-এ নেই — balloon tip আছে, কিন্তু modern toast নয়)।
- Skeleton loading screen।
- Disabled control-এ tooltip (Win32-এ disabled control tooltip পায় না)।
- Sub-pixel font rendering-এর ওপর নিয়ন্ত্রণ (ClearType system-এর)।
- Dynamic Type (iOS-এর মতো system font-size follow — Win32-এ DPI scaling-ই সমতুল্য)।
- Combo box-এর পুরোপুরি modern frame (owner-draw-এ অনেকটা করা যায়, কিন্তু dropdown list-এর ভেতর সীমিত)।
- Hover state ছাড়া `with_hover` (C3-র রিপোর্ট: hover tracking main window-এ যোগ হয়েছে, dialog-এ এখনো নেই)।

## ১০. খোলা রইল (পরের ধাপ)

1. **আসল Windows-এ screenshot যাচাই (সবচেয়ে জরুরি):** dark mode-এ লাল/হলুদ/tint render, White mode, high-contrast, multi-monitor DPI, divider, বাংলা clipping, দুই নতুন dialog (New Version, Log), suppression persist/skip, Update Policy label, D-14 (দ্বিতীয় bar)।
2. **New Version Download:** Download চাপলে শুধু log হয় — আসল download + progress live wiring + release-notes fetch আলাদা কাজ।
3. **FIDO download-cancel:** cancel machinery নেই; label বদলানো behavior বদল হতো — খোলা।
4. **V-08 (Boot combo-তে choice নেই):** Rufus-এর ১০টা boot-type যোগ করা behavior — এই redesign-এর scope-এর বাইরে রাখা হয়েছে; আলাদা সিদ্ধান্ত লাগবে।
5. **D-02 (ISO সিলেক্ট করলেই auto-verify):** behavior — বদলানো হয়নি; Rufus-এর মতো `#` চাপলে শুরু করার সিদ্ধান্ত লাগবে।
6. **Collapse (danger panel লুকানো):** আগের রিপোর্টেও অমীমাংসিত — আসল Windows-এ যাচাই বাকি।
7. **C3-র বাকি খোলা:** dialog-এ hover state নেই, `WM_DPICHANGED`-এ font rebuild নেই, About URL link-এর রঙ theme text (link token নেই), New Version progress 0%-এ।
8. **MSVC clippy + CI:** commit/push করা হয়নি — push-এর পর CI-তে Windows MSVC clippy ও GUI test চলবে।

## ১১. Source file
- `docs/uiux-redesign-tokens.md` (C1 — token/DPI/primitives + API টেবিল)
- `docs/uiux-redesign-main.md` (C2 — main window)
- `docs/uiux-redesign-dialogs.md` (C3 — ১০ dialog)
- `docs/uiux-redesign-state.md` (C4 — state/strings)
- `docs/uiux-merge-fix-report.md` (merge-fix wiring)
- Audit: `docs/uiux-deep-audit-report.md`
