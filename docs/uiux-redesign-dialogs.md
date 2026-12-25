# KalaBoot UI/UX Modern Redesign — Dialogs (C3) রিপোর্ট

**এজেন্ট:** C3 (dialogs) · **তারিখ:** ২০২৬-১২-২৫ · **ভিত্তি:** commit `99534a5` + C1 foundation-এর uncommitted change
**Spec:** `docs/uiux-redesign-tokens.md` (C1), `docs/uiux-audit-layout.md`, `docs/uiux-audit-color.md`, `docs/uiux-audit-interaction.md`, `docs/uiux-video-analysis.md`, `docs/rufus-original-sizes.md`
**বদলানো file (শুধু এই ২টা):** `crates/kalaboot-windows/src/dialogs.rs` (+837/−42), `src/dialogs_ext.rs` (+56/−0)
**বদলানো হয়নি:** `app.rs` / `state.rs` / `i18n.rs` / `theme.rs` / `winutil.rs` / `darkmode_ext.rs` ছোঁয়া হয়নি, Figma ছোঁয়া হয়নি, commit/push করা হয়নি।
**নোট:** কাজের সময় C2 সমান্তরালে `app.rs` / `state.rs` / `i18n.rs` বদলাচ্ছিল (git status-এ ওই file-গুলো modified দেখা গেছে) — সেগুলো C2-র কাজ, C3 ছোঁয়নি। `cargo fmt --all` চালানোয় ওই file-গুলোর formatting normalize হয়েছে মাত্র।

## ০. সারাংশ — এক নজরে

| বিষয় | ফল |
|---|---|
| Dialog সংখ্যা | ১০টা — About, Checksum, Warning, WUE, License, Update Policy, Selection, List, **New Version (নতুন)**, **Log (নতুন)** |
| V-03/V-04 (default button + focus) | সব ১০টা dialog-এ — `DM_GETDEFID`/`DM_SETDEFID` + Enter fallback + খোলার সময় focus |
| Modern button | সব dialog push button `BS_OWNERDRAW` → C1 `draw_modern_button` (radius, focus ring, pressed pair) |
| Modern checkbox | Warning-এর নতুন "Do not show again" checkbox → C1 `draw_modern_check_box` |
| Token | `theme.label` / `theme.dlg_bg` / `theme.disabled_text` / `theme.warning` / `theme.danger` — সব dialog-এ; `run_modal`-এ `set_kb_theme` register |
| C1-এর ১২ dead-code-র হিসাব | **৫টা মিটেছে** C3-র কাজে (§৬ দেখো); বাকি ৭টা C2-র (progress/HC/hover) |
| নতুন dead-code (অস্থায়ী) | **৭টা** — শুধু ২টা নতুন dialog-এর `app.rs` wiring বাকি বলে (§৭ দেখো) |
| বাংলা clipping যাচাই | ৩টা fix করা হয়েছে (Warning undone, WUE cpu_note, Checksum note, Selection username label); **২টা খোলা** — Update Policy-র ২ label (C4-র string ছোট করা লাগবে, §৫ দেখো) |
| Behavior বদল | **নেই** — flow/ক্রম একই; কোনো code মোছা হয়নি; নতুন `#[allow(dead_code)]` নেই; Rufus rect/size same-to-same |

## ১. সবার জন্য প্রযোজ্য বদল (সব dialog-এ একইভাবে)

### ১.১ V-03 — Default button: Enter কাজ করে

**আগে:** কোনো dialog-এ `BS_DEFPUSHBUTTON` ছিল না — Enter চাপলে কিছুই হতো না (interaction audit V-03)।

**পরে (তিন স্তরে):**
1. `DialogData.default_id` — প্রতিটা dialog-এর primary action `ID_OK` (OK / Close / Download) বহন করে; `new_dialog_data`-এ `ID_OK` দিয়ে শুরু হয়।
2. `dialog_wndproc_inner`-এ `DM_GETDEFID` / `DM_SETDEFID` arm — এই window `CreateWindowExW`-এর plain window (dialog-template নয়), তাই `DefWindowProcW`-এর কাছে default id নেই; wndproc নিজেই জবাব দেয় (`DM_GETDEFID` → `MAKELONG(id, DC_HASDEFID)`)। `run_modal`-এর loop-এ `IsDialogMessageW` Enter-কে এই id-র button-এ পাঠিয়ে `BM_CLICK` করে — standard Win32 mechanism।
3. `WM_KEYDOWN` fallback — keyboard message সাধারণত focused control-এ যায়, dialog-এ নয়; dialog নিজে key পেলে (focus কোনো control-এ নেই এমন edge case) Enter-এ default button-কে `BM_CLICK` করা হয়। Multiline edit-এ focus থাকলে Enter edit-এরই থাকে (newline)।

### ১.২ V-04 — Dialog খুললে focus ভেতরে যায়

**আগে:** `run_modal`-এ কোনো `SetFocus` ছিল না — প্রথম Tab না চাপা পর্যন্ত Space/Enter অচল ছিল (V-04)।

**পরে:** `run_modal`-এ `SetForegroundWindow`-এর পরেই default button-এ `SetFocus` (না থাকলে প্রথম child control)। ফলে: About/License/Checksum/Log-এ Close-এ, Warning/WUE/Settings/Selection/List-এ OK-তে, New Version-এ Download-এ, Update Policy-তে Close-এ focus যায়।

### ১.৩ Modern button — সব push button owner-drawn

**আগে:** সব dialog button `BS_PUSHBUTTON` (OS-painted, 1 px dotted `DrawFocusRect` focus)।

**পরে:** সব push button `BS_OWNERDRAW` (`ok_cancel` + Copy SHA-256 + Settings "…" / About + About License + Update Policy Check Now / Close + New Version Download / Close + Log Clear / Save / Close) — `WM_DRAWITEM` arm-এ `paint_dialog_button` → C1 `draw_modern_button` দিয়ে আঁকে:
- fill `theme.cancel_bg`, লেখা `theme.text`, 1 px border `theme.border`, radius ~1.5 px;
- চাপা অবস্থায় C1 pressed pair (`cancel_pressed_bg` / `cancel_pressed_text` — color audit V-02-এর white-mode 4.16:1 fix);
- default button-এর border `theme.focus` (চেনা যায়), focus-এ ভেতরে 2 px solid focus ring (`draw_focus_ring` — `draw_modern_button`-এর ভেতর দিয়ে);
- disabled-এ লেখা `theme.disabled_text`।
- Owner-drawn button-কে dark-mode subclass ছোঁয় না (`darkmode_ext` শুধু `BS_PUSHBUTTON`/checkbox type bit-গুলো subclass করে) — তাই দুই mode-এ একই painter।

**খোলা:** hover state নেই — `TrackMouseEvent` wiring dialogs-এ হয়নি (interaction V-13, main window-এর মতোই C2-র open item)। `ControlVisualState::with_hover` তাই এখনো dead (C2-র)।

### ১.৪ Token wiring — C1 palette unification dialog-এ

**আগে:** `WM_CTLCOLORSTATIC`-এ সব label `theme.text` দিয়ে আঁকা হতো; `bg_brush` ছিল `theme.bg`; header `KB_WARNING`/`KB_DANGER` const দিয়ে। Dark mode-এ subclass Rufus প্যালেট দিয়ে জবাব দিত বলে handler-ই চলত না (color V-01)।

**পরে:**
- `run_modal`-এ `set_kb_theme(data.theme)` — paint শুরু হওয়ার আগেই register, তাই dark-mode subclass `WM_CTLCOLOR*` pass-through দেয় আর এই file-এর handler দুই mode-এই চলে। Main window একই theme register করে, dialog আগে খুললেও তাই সমস্যা নেই।
- Label/static: `theme.label` (`#E3E3E8` / `#27272A`); edit: `theme.text` on `theme.field`; disabled control (যেকোনো class): `theme.disabled_text` — `IsWindowEnabled` দিয়ে যাচাই করে (Rufus `#808080` on `#383838` 2.97:1 fail-এর বদলে)।
- Dialog bg brush: `theme.dlg_bg` (C1 §1.5 — `theme.bg`-র সঙ্গে মান একই, token-টাই সঠিক)।
- Header strip: `theme.warning` (Warning) / `theme.danger` (অন্য সব) — const নয়, `Theme` field (C1 API table অনুযায়ী); লেখা `#111111` on yellow (11.82:1) / সাদা on red (5.74:1) আগের মতোই। Dark mode-এ Warning হেডারের হলুদ এখন সত্যিই render হয় (C1 unification + এই register)।
- Checkbox/radio (WUE, Settings telemetry, Selection, List): owner-draw করা হয়নি — ওগুলো dark-mode subclass-এর `render_button` (UxTheme) আঁকে, আর C1-এর register-এর পর লেখার রঙ registered KB theme (`theme.text` / `theme.disabled_text`) থেকে আসে। তাই ওদের জন্য আলাদা paint লাগেনি।

### ১.৫ `WM_DPICHANGED` (layout P1-6)

`dialog_wndproc_inner`-এ নতুন arm: `winutil::handle_dpi_changed` (suggested rect + scale)। Dark mode-এ subclass আগেই ডাকে (আবার ডাকা idempotent, C1); light mode-এ এই arm-ই একমাত্র পথ। **সীমা:** font/layout rebuild করা হয়নি — dialog-এর font খোলার সময়ের DPI-তেই থাকে; মাঝ-dialog-এ monitor বদলালে font পুরনো size-এ থাকবে (report-এর §৮ দেখো)।

### ১.৬ নতুন string — `local_text` helper

নতুন UI লেখা (Warning checkbox, Copy feedback, New Version, Log) `i18n.rs`-এ key হিসেবে নেই, আর `i18n.rs` C4-র file (C3 ছুঁতে পারবে না)। `t()` অচেনা key-তে key-টাই ফেরত দেয় (আর coverage test fail করে) — তাই `dialogs.rs`-এ ছোট `local_text(lang, en, bn)` helper-এ en/bn পাশাপাশি রাখা হয়েছে। **C4-কে এগুলো `i18n.rs`-এ key হিসেবে নিতে হবে** (key-র তালিকা §৭-এ)।

## ২. Dialog-by-dialog — আগে / পরে

### ২.১ Warning — V-09 checkbox + হলুদ হেডার + বাংলা fix

| বিষয় | আগে | পরে |
|---|---|---|
| "Do not show again" checkbox | ছিল না (V-09) | আছে — Rufus `IDD_NOTIFICATION` rect (56,226,444,19); owner-drawn, C1 `draw_modern_check_box` (13 px box + label); state `DialogData.warning_dont_show`-এ |
| Return value | `show_warning(...) -> bool` | একই signature বহাল (app.rs compat) + নতুন `show_warning_suppressible(...) -> (bool, bool)` — `(ok, dont_show_again)`; caller flag persist করে পরের লেখায় warning skip করবে (§৭) |
| Undone লেখা | (56,180,444,22) — বাংলা ২ লাইনে wrap হয়ে ২য় লাইন কাটা যেত | (56,180,444,**40**) — ২ লাইন ধরে; English ১ লাইনই থাকে |
| Buttons | y=220 | y=**254** (checkbox-এর জায়গা; dialog 300 px, নিচে margin 23 px) |
| হেডার হলুদ | dark mode-এ render হতো না (V-01) | `set_kb_theme` + `theme.warning` field — দুই mode-এই `#FFC400` + `#111111` |
| Default/focus | Enter অচল, focus বাইরে | OK default, focus OK-তে |

### ২.২ Checksum — V-16 Copy feedback + hash পুরোটা + "—" যাচাই

| বিষয় | আগে | পরে |
|---|---|---|
| Copy SHA-256 feedback | চাপলে কিছুই বোঝা যেত না (V-16) | Button-এর লেখা বদলে "✓ Copied" / "✓ কপি হয়েছে" + নিচের note লাইনে "SHA-256 copied to the clipboard." / "SHA-256 ক্লিপবোর্ডে কপি হয়েছে।" |
| Copy button (ISO ছাড়া) | চাপলে নীরবে কিছু হতো না | Disabled (ISO নেই = কপি করার কিছু নেই; ৪টা "—" + note-ই কারণ জানায়) |
| Note লেখা | (16,196,495,28) — বাংলা ২ লাইনে wrap হয়ে ২য় লাইনের descender কাটা যেত | (16,**192**,495,**36**) — ২ লাইন ধরে; button y=232-এর সঙ্গে gap 4 px |
| Hash পুরোটা দেখানো | — | যাচাই করা হয়েছে (হিসাব §৫): MD5 32 অক্ষর ~230 px, SHA-1 40 অক্ষর ~288 px — 345 px edit-এ ১ লাইনে ধরে; SHA-256 64 অক্ষর multiline edit-এ ২ লাইনে wrap, SHA-512 128 অক্ষর ৩ লাইনে wrap (41 px / 66 px edit) — কোনো hash কাটে না |
| "—" state | ৪টা "—" | যাচাই: Rufus-এ এই state নেই (তার dialog শুধু হিসাবের পর খোলে) — KalaBoot-এর "—" + note-ই meaningful empty state (V-18-এর fix-দিক); রাখা হয়েছে, Copy disable-ও যোগ হয়েছে |
| Button | `BS_PUSHBUTTON` | `BS_OWNERDRAW` (modern); Close default (ok_cancel) |

### ২.৩ Update Policy — Check Now/Close + label 140 px যাচাই

| বিষয় | আগে | পরে |
|---|---|---|
| Check Now / Close | `BS_PUSHBUTTON` | `BS_OWNERDRAW` (modern); Close (`ID_OK`) default, focus Close-এ |
| ডান groupbox | আগেই ঠিক ছিল (commit `7b04de4`: policy RichEdit + ২ groupbox + 140 px label) | একই — Rufus-এর ভিডিওতে প্রথমবার ডান groupbox খালি ছিল (f_005), সেটা Rufus-এর quirk; KalaBoot-এ Check Now/Close সবসময় থাকে (task-এর নির্দেশ অনুযায়ী) |
| Label 140 px | English আঁটে ("Check for updates:" ~103 px, "Include beta versions" ~120 px) | English ঠিক আছে — **কিন্তু বাংলা ২টা label-ই 140 px-এ কাটে** (§৫, খোলা বিষয়) — Rufus rect ভেঙে ঠিক করা হয়নি, C4-র string ছোট করা লাগবে |

### ২.৪ WUE — token + বাংলা note

- ৬ checkbox + username edit + note: layout একই (Rufus pitch 19 px); button OK/Cancel owner-drawn; intro/cpu-note static `theme.label`।
- **বাংলা fix:** cpu_note (20,235,520,**54**) — আগে 44 px; বাংলা ২য় লাইন overflow হলে ৩ লাইন হতো আর ৩য় লাইনের descender কাটত; এখন ৩ লাইন ধরে (button y=300, gap 11 px)। Intro 44 px-ই আছে (বাংলা ২ লাইনে ধরে — যাচাই §৫)।
- ৬টা checkbox label-ই 520 px-এ ধরে (সবচেয়ে লম্বা privacy ~480 px codepoint-হিসাবে, cluster-হিসাবে ~330 px)।

### ২.৫ License / About — token + modern button

- **License:** GPL edit + gnu.org link + Close — Close default (ok_cancel, owner-drawn); link static `theme.label`; আর কিছু বদলায়নি (rect Rufus same-to-same: 586×399)।
- **About:** version/blurb/copyrights/URL/License button — License button owner-drawn, Close default; blurb/copyrights English-only (`about_info`), তাই বাংলা clipping নেই। URL link-এর রঙ theme text-ই আছে — link-এর জন্য `Theme`-এ কোনো token নেই, তাই নীল করা হয়নি (C1-এর token-এর বাইরে; সিদ্ধান্ত parent-এর)।

### ২.৬ Selection / List — token + বাংলা label fix

- দুটোতেই OK/Cancel owner-drawn, OK default, message static `theme.label`, radio/checkbox subclass-painted (KB theme text)।
- **বাংলা fix (Selection):** username label (61,y,**471**,22) — আগে 240 px; বাংলা "ব্যবহারকারীর নাম দিয়ে লোকাল অ্যাকাউন্ট তৈরি করুন:" ~430 px বলে 240 px-এ কাটত। Edit নিচে 240 px-ই আছে — শুধু label চওড়া হয়েছে। Edition label "সংস্করণ" ছোট, ঠিক আছে।
- List: message + radio list — বাংলা message caller-এর; 40 px message box ২ লাইন ধরে (SS_LEFT wrap)।

### ২.৭ Settings — token + modern button

- Theme/language combo, telemetry checkbox, "…" language-menu button, About button — "…" আর About button owner-drawn; OK/Cancel owner-drawn (OK default); label static `theme.label`।
- বাংলা: "থিম" / "ভাষা" ছোট; telemetry "অজ্ঞাত টেলিমেট্রি পাঠান (ডিফল্ট বন্ধ)" ~346 px < 460 px ✓; About button "KalaBoot সম্পর্কে" ~130 px < 160 px ✓।

### ২.৮ New Version — V-07, নতুন dialog (আগে শুধু MessageBox)

**আগে:** `app.rs:3763` `NewerAvailable` হলে শুধু `warn_box` (MessageBoxW) — release notes নেই, download-এর UI path নেই (V-07)। Figma-তেও screen নেই।

**পরে:** আসল dialog `show_new_version(parent, theme, lang, latest_version, release_notes) -> bool` (`dialogs.rs`) — Rufus `IDD_NEW_VERSION` 384×268 DLU → **672×503 px** (`docs/rufus-original-sizes.md` §2.9, DLU→px `dialogs_ext::dlu_x_to_px`/`dlu_y_to_px` দিয়ে, test-সহ):

| Control | DLU rect | px @100% |
|---|---|---|
| Your version label | (10,8,366,8) | (18,15,641,15) |
| Latest version label | (10,19,366,8) | (18,36,641,15) |
| "A newer version…" (bold) | (10,32,366,8) | (18,60,641,15) |
| Website link (centered, click → browser) | (10,49,366,9) | (18,92,641,17) |
| Release Notes groupbox | (8,63,367,111) | (14,118,642,208) |
| Release notes edit | (15,77,352,88) | (26,144,616,165) |
| Download groupbox | (8,177,367,58) | (14,332,642,109) |
| Download URL edit (`https://kalaboot.org`) | (15,191,351,11) | (26,358,614,21) |
| Download progress (`msctls_progress32`) | (15,212,270,11) | (26,398,473,21) |
| **Download (default button)** | (293,212,74,11) | (513,398,130,21) |
| Close | (167,245,50,12) | (292,459,88,23) |

- Download চাপলে `true` ফেরে — **caller-ই download শুরু করবে** (dialog নিজে download করে না); progress bar আপাতত 0%-এ থাকে, live download wiring বাকি (§৭)।
- `release_notes` খালি থাকলে (বর্তমান update check শুধু version number আনে, notes আনে না) dialog "Release notes are not available yet — see kalaboot.org." দেখায়, ফাঁকা box নয়।
- Download default button — Enter-এ download, focus Download-এ।

### ২.৯ Log — V-14, নতুন dialog (Rufus `IDD_LOG`)

**আগে:** Log শুধু main window-এর inline pane (approved UI) — Save icon আছে, **Clear নেই** (V-14)। `dialogs.rs`-এ কোনো Log dialog ছিল না।

**পরে:** `show_log(parent, theme, lang, log_text) -> LogDialogResult` — Rufus `IDD_LOG` 366×326 DLU → **641×611 px** (§2.4):

| Control | DLU rect | px @100% |
|---|---|---|
| Log edit (monospace, readonly, full-bleed) | (0,0,366,296) | (0,0,641,555) |
| Clear | (192,305,50,12) | (336,572,88,23) |
| Save (file picker + write, নিজেই করে) | (249,305,50,12) | (436,572,88,23) |
| Close (default button) | (306,305,50,12) | (536,572,88,23) |

- Clear চাপলে dialog-এর view খালি হয় + `LogDialogResult.cleared = true` — caller তার stored log line-গুলোও মুছবে (§৭)।
- Save `GetSaveFileNameW` ("Log files (*.log)", default `kalaboot.log`) দিয়ে নিজেই লেখে — main window-এর `pick_save_log_file`/`save_log` (`app.rs`, private) থেকে duplicate করা হয়েছে, কারণ dialog self-contained থাকতে হয়।
- `log_text` snapshot — dialog modal থাকায় খোলা অবস্থায় নতুন log line আসে না (সব KalaBoot dialog-ই modal)। Main window-এর inline pane approved UI অনুযায়ী থাকছে — log icon কোনটা খুলবে, সেটা parent-এর সিদ্ধান্ত (§৭)।

## ৩. C1 API — কোনটা কোথায় ব্যবহার হলো

| C1 API | ব্যবহার |
|---|---|
| `darkmode_ext::set_kb_theme(theme)` | `run_modal`-এ প্রতিটা dialog-এর জন্য (dark + light দুই mode-এই) — color V-01-এর render-পথ |
| `winutil::draw_modern_button` | `WM_DRAWITEM` → `paint_dialog_button` — সব dialog push button |
| `winutil::draw_modern_check_box` | `WM_DRAWITEM` → `paint_warning_checkbox` — Warning suppression checkbox |
| `winutil::ControlVisualState` (+ `enabled`/`disabled`/`with_pressed`/`with_focused`) | দুই paint helper-এই |
| `winutil::handle_dpi_changed` | `WM_DPICHANGED` arm (সব dialog) |
| `theme::focus_ring_color` / `winutil::draw_focus_ring` | সরাসরি ডাকা হয়নি — `draw_modern_button` / `draw_modern_check_box`-এর ভেতর দিয়ে চলে (focus ring-এর উৎস ওরাই) |
| `theme.label` / `theme.dlg_bg` / `theme.disabled_text` | `WM_CTLCOLOR*` handler + `new_dialog_data` (bg brush) |
| `theme.warning` / `theme.danger` | header brush (`KB_WARNING`/`KB_DANGER` const-এর বদলে `Theme` field) |
| `theme.cancel_pressed_bg` / `theme.cancel_pressed_text` | `paint_dialog_button`-এ pressed state |
| `theme.verify_ok` / `theme.verify_err` | Dialog-এ verify লেখা নেই — ব্যবহার হয়নি (main window-এর, C2-র) |
| `theme::progress_paint` / `draw_modern_progress` | ব্যবহার হয়নি — New Version-এর progress native `msctls_progress32` control; C2-র main-window bar-এর জন্য |
| `darkmode_ext::high_contrast_theme` / `scaled_right_edge_for_dpi` | ব্যবহার হয়নি — C2-র (`apply_theme` HC check / main-window right edge) |

## ৪. Figma change spec নোট (প্রতিটা dialog-এর বদল)

Figma file ছোঁয়া হয়নি — builder-এর জন্য spec:

| Dialog | Figma-তে কী বদলাবে |
|---|---|
| সব dialog | Button: radius ~1.5 px @100%, 1 px border, pressed = cancel-pressed pair, default button-এর border focus রঙ (`#4DA3FF` dark / `#005FCC` light), focus-এ 2 px solid ring (dotted rect নয়)। Dialog bg = window bg (`#0A0A0A` / `#FFFFFF` — Figma `#161617` retired)। Label `#E3E3E8` / `#27272A`। Disabled লেখা `#808080` / `#767676`। |
| Warning | নতুন checkbox "Do not show this message again" — 13 px box + label, message-এর নিচে, button-এর ওপরে। হেডার হলুদ `#FFC400` + কালো লেখা dark mode-এও (আগে dark-এ হারাত)। Undone লেখার box 2 লাইনের (বাংলা)। Button row y=254 (আগে 220)। |
| Checksum | Copy button-এ "✓ Copied" state (button লেখা বদলায় + note লাইনে confirmation)। ISO ছাড়া Copy disabled। Note লেখার box 2 লাইনের। ৪ hash পুরোটা (SHA-256 ২ লাইনে wrap, SHA-512 ৩ লাইনে) — Figma-তেও hash field-এর wrap দেখাতে হবে। |
| Update Policy | Check Now / Close সবসময় থাকে (Rufus-এর প্রথমবারের খালি groupbox Figma-তে আনবে না)। Label 140 px — বাংলা label ২টা Figma-তে 140 px-এ কাটে (§৫) — Figma-তে বাংলা string ছোট করা বা label চওড়া করার সিদ্ধান্ত C4-র সঙ্গে। |
| WUE | CPU note box 3 লাইনের (বাংলা)। বাকি layout একই। |
| Selection | Username label full-width (471 px) — আগে 240 px-এ বাংলা কাটত। |
| New Version | **নতুন screen** — Figma-তে নেই (১০ screen-এর বাইরে): 672×503 px, version label ২টা + "newer version" লাইন + centered website link + Release Notes groupbox (notes edit) + Download groupbox (URL edit + progress bar + Download button) + Close। |
| Log | **নতুন screen** — Figma-তে নেই: 641×611 px, monospace log edit full-bleed + Clear / Save / Close (Rufus `IDD_LOG`)। Inline pane-টা main window-এই থাকে — এই dialog আলাদা view। |
| About / License / Settings | শুধু button style (modern, §৪ প্রথম row) + label token — layout/rect একই। |

## ৫. বাংলা label clipping যাচাই (audit-এর ~9.6 px/codepoint @12 px Nirmala UI হিসাবে, ±20%)

| জায়গা | বাংলা লেখা | হিসাব | ফল |
|---|---|---|---|
| Warning undone | "এটি ফেরানো যাবে না। উপরে ডিস্কের নাম, আকার ও সিরিয়াল যাচাই করুন।" (~66 codepoint) | ~630 px > 444 px, 22 px = ১ লাইন | **কাটত — fix: 40 px (২ লাইন)** |
| Warning destroy | "নির্বাচিত ডিস্কের সব ডেটা ধ্বংস হয়ে যাবে।" | ~365 px < 444 px | ঠিক আছে |
| Warning checkbox (নতুন) | "এই বার্তাটি আর দেখাবেন না" | ~240 px + box/gap ~17 px < 444 px | ঠিক আছে |
| WUE cpu_note | ২য় লাইন "কোনোভাবেই এড়ানো যায় না — Rufus বা KalaBoot, কোনোটাতেই নয়।" | overflow হলে ৩ লাইন, 44 px-এ ৩য় লাইন কাটত | **fix: 54 px (৩ লাইন)** |
| WUE intro | ২ লাইন (explicit `\n`) | ~36 px < 44 px | ঠিক আছে |
| WUE ৬ checkbox | সবচেয়ে লম্বা privacy ~480 px (codepoint) / ~330 px (cluster) | < 520 px | ঠিক আছে |
| Checksum note | "ISO যাচাই করার সময় চারটি চেকসামই একবারে হিসাব করা হয়।" (~53 codepoint) | ~510 px > 495 px → ২ লাইনে wrap | **fix: 36 px, y=192** |
| Selection username label | "ব্যবহারকারীর নাম দিয়ে লোকাল অ্যাকাউন্ট তৈরি করুন:" ~430 px | 240 px-এ কাটত | **fix: 471 px** |
| Settings telemetry | "অজ্ঞাত টেলিমেট্রি পাঠান (ডিফল্ট বন্ধ)" ~346 px | < 460 px | ঠিক আছে |
| Settings About button | "KalaBoot সম্পর্কে" ~130 px | < 160 px | ঠিক আছে |
| Update Policy "Check for updates:" | "আপডেট পরীক্ষা করুন:" ~173 px | **> 140 px — কাটে** | **খোলা (§৮)** |
| Update Policy "Include beta versions" | "বিটা সংস্করণ অন্তর্ভুক্ত করুন" ~259 px | **> 140 px — কাটে** | **খোলা (§৮)** |
| New Version label | "আপনার সংস্করণ: 1.0.0" ~192 px | < 641 px | ঠিক আছে |
| Log Clear / Save | "মুছুন" / "সংরক্ষণ" | < 88 px | ঠিক আছে |
| Close button ("বন্ধ করুন") | ~86 px | 88 px button-এ ~2 px margin — সীমান্তে | নজরে রাখতে হবে (আসল Windows-এ যাচাই) |

## ৬. যাচাইয়ের ফল

Build directory: `CARGO_TARGET_DIR=$HOME/workspace/kalaboot/target-audit-c3` (sccache shared)। Commit/push করা হয়নি।

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | **পাস** |
| Linux clippy `--workspace --all-targets` | **0 warning / 0 error** |
| `cargo test -p kalaboot-windows --bin kalaboot` (Linux) | **124 passed, 0 failed** — নতুন test `dialogs_ext::tests::dlu_to_px_matches_rufus_sizes_doc` পাস (DLU→px মান `rufus-original-sizes.md`-এর সঙ্গে হুবহু মেলে) |
| `cargo check -p kalaboot-windows --target x86_64-pc-windows-msvc --all-targets` | **কম্পাইল হয়** (শুধু `rc.exe failed; manifest NOT embedded` — Linux cross-compile-এর পরিবেশগত warning, C1-এর সময়েও ছিল) |
| Windows MSVC clippy `-- -D warnings` | **21 error** — সব dead-code; ভাঙা code নয় (নিচে হিসাব) |

**Windows clippy 21-এর হিসাব:**
- **C3-র ৭টা (অস্থায়ী — wiring বাকি, §৭):** `show_new_version`, `show_log`, `LogDialogResult`, `DialogKind::{NewVersion, Log}`, `ID_NEWVER_PROGRESS`, `dlu_x_to_px`, `dlu_y_to_px` — ৭টাই একটাই কারণে dead: ২টা নতুন dialog-কে `app.rs` থেকে এখনো ডাকা হয় না; wiring হলেই ৭টাই একসঙ্গে মিটবে (DLU helper-দুটো Linux test-এ live — test target-এ ওরা dead নয়)।
- **C2-র ১৪টা (C3-র file নয়):** `progress_paint`, `ProgressState`, `ProgressPaint`, `draw_modern_progress`, `high_contrast_theme`, `scaled_right_edge_for_dpi`, `with_hover`, `UiSnapshot`/`UiChanges` (+ `capture`/`diff`, `none`/`all`/`any`), `is_busy`, `close_cancel_key`, `verify_line_for_state` (`state.rs` / `theme.rs` / `winutil.rs` / `darkmode_ext.rs`)।
- **C1-এর ১২টার মধ্যে C3 মিটিয়েছে ৫টা:** `draw_modern_button`, `draw_modern_check_box`, `ControlVisualState` (শুধু `with_hover` বাকি), `modern_radius`, `scaled_pen_width`। বাকি ৭টা C2-র (progress bar / high contrast / hover tracking) — আগের তালিকায় আছে।
- `unnecessary unsafe` ১টা ছিল (`run_modal`-এর ভেতরের block) — **ঠিক করা হয়েছে**।

**যা যাচাই হয়নি (আসল Windows লাগবে):** dialog খুলে Enter-এ default button আসলে চলে কিনা (`DM_GETDEFID` + `IsDialogMessageW` পথ); focus ring চোখে দেখা; dark mode-এ Warning হলুদ / danger লাল / label token আসলে render হচ্ছে কিনা (screenshot); Update Policy-র বাংলা label কাটা; "✓ কপি হয়েছে" 88 px button-এ ধরে কিনা; "বন্ধ করুন" 88 px button-এ; 125%/150% DPI-তে owner-drawn button/checkbox; `WM_DPICHANGED`-এ dialog-এর আচরণ।

## ৭. Parent / C2-র জন্য wiring (app.rs — C3 ছুঁতে পারবে না)

1. **New Version dialog** — `app.rs` `WM_APP_UPDATE_CHECKED` handler (`NewerAvailable` arm, বর্তমানে `warn_box`): বদলে `show_new_version(hwnd, theme, ui_lang(), v, /* release_notes */ "")` ডাকতে হবে; `true` ফিরলে download শুরু করতে হবে (URL: `KALABOOT_URL`; progress bar live wiring + release-notes fetch — update check এখন শুধু version number আনে — আলাদা কাজ)।
2. **Log dialog** — log icon-এর handler থেকে `show_log(hwnd, theme, ui_lang(), &log_lines.join("\n"))` ডাকতে হবে; ফেরত `cleared == true` হলে stored `log_lines` মুছতে হবে। অথবা inline pane-ই রাখার সিদ্ধান্ত হলে এই dialog ব্যবহার হবে না (তখন `show_log` dead-ই থাকবে — সিদ্ধান্ত parent-এর)।
3. **Warning suppression** — `show_warning`-এর বদলে `show_warning_suppressible` ডেকে `dont_show_again` persist করতে হবে (update settings-এর পাশে) আর set থাকলে পরের লেখায় warning skip করতে হবে। `show_warning` wrapper আগের signature-ই রাখে, তাই না বদলালেও compile ভাঙবে না।
4. **i18n key (C4)** — `local_text`-এর string-গুলো `i18n.rs`-এ key হিসেবে নিতে হবে: `warning_dont_show` ("Do not show this message again" / "এই বার্তাটি আর দেখাবেন না"), `copy_copied` ("✓ Copied" / "✓ কপি হয়েছে"), `copy_copied_note` ("SHA-256 copied to the clipboard." / "SHA-256 ক্লিপবোর্ডে কপি হয়েছে।"), `new_version_title` / `your_version` / `latest_version` / `new_version_available` / `release_notes` / `release_notes_missing` / `download` / `log_title` / `clear` / `save`।

## ৮. খোলা বিষয় / পরের ধাপের জন্য সতর্কতা

1. **Update Policy-র ২ বাংলা label কাটে** (§৫): "আপডেট পরীক্ষা করুন:" (~173 px) আর "বিটা সংস্করণ অন্তর্ভুক্ত করুন" (~259 px) — 140 px label-এ। Rufus rect (label 80 DLU = 140 px, combo x=133) ভেঙে ঠিক করা হয়নি। Fix-এর পথ: C4 বাংলা string ছোট করা (যেমন "আপডেট:" / "বিটা অন্তর্ভুক্ত:") — `i18n.rs` C4-র, C3 ছুঁতে পারে না। Label চওড়া করে combo সরালে dialog-এর Rufus geometry ভাঙে।
2. **৭টা dead-code (§৬)** — `app.rs` wiring (§৭) হলেই মিটবে; `#[allow(dead_code)]` দেওয়া হয়নি।
3. **Hover state নেই** (V-13) — dialog button-এ `TrackMouseEvent` wiring হয়নি; `with_hover` dead-ই আছে (C2-র hover কাজের সঙ্গে একসঙ্গে হওয়া উচিত)।
4. **`WM_DPICHANGED`-এ font rebuild নেই** — dialog মাঝপথে অন্য DPI-র monitor-এ গেলে rect/scale ঠিক হবে, font পুরনো size-এ থাকবে। Full rebuild মানে প্রতিটা dialog-এর layout code আবার চালানো — এই ধাপের বাইরে।
5. **About URL link-এর রঙ** theme text-ই আছে (নীল নয়) — `Theme`-এ link token নেই; নীল করতে হলে নতুন token সিদ্ধান্ত লাগবে।
6. **"বন্ধ করুন" / "✓ কপি হয়েছে" button প্রস্থ সীমান্তে** (§৫) — আসল Windows-এ Nirmala UI-র আসল advance দিয়ে যাচাই বাকি; এখানকার সংখ্যা audit-এর আনুমানিক হিসাব (±20%)।
7. **New Version progress bar 0%-এ থাকে** — live download wiring (`§৭.১`) না হওয়া পর্যন্ত শুধু rect-ই আছে, কাজ নয়।
8. **C2 সমান্তরালে কাজ করছে** — `i18n.rs` / `state.rs` / `app.rs`-এ C2-র uncommitted change আছে; এই রিপোর্টের `cargo test` 124 passed-এর মধ্যে C2-র নতুন test-ও আছে (C1-এর সময় ছিল 110)।
