# KalaBoot UI/UX Modern Redesign — Foundation (C1) রিপোর্ট

**এজেন্ট:** C1 (foundation) · **তারিখ:** ২০২৬-১২-২৫ · **ভিত্তি:** commit `99534a5`
**Spec:** `docs/uiux-audit-color.md`, `docs/uiux-audit-layout.md`, `docs/uiux-video-analysis.md`, `docs/uiux-audit-interaction.md`
**বদলানো file (শুধু এই ৪টা):** `crates/kalaboot-windows/src/theme.rs`, `src/darkmode_ext.rs`, `src/winutil.rs`, `docs/ui/design-tokens.md`
**বদলানো হয়নি:** `app.rs` / `dialogs.rs` / `state.rs` / `i18n.rs` ছোঁয়া হয়নি, Figma ছোঁয়া হয়নি, commit/push করা হয়নি।

## ১. কী বদলালো — আগে / পরে

### ১.১ Palette unification — P0, color V-01 (সবচেয়ে বড় বদল)

**আগে:** dark mode-এ `darkmode_ext.rs`-এর `window_ctl_color_subclass` প্রতিটা
`WM_CTLCOLOR*` মেসেজ নিজেই Rufus প্যালেট (`#202020` dialog bg, `#383838`
control bg, `#E0E0E0` লেখা) দিয়ে জবাব দিত — `DefSubclassProc` ডাকা হতো না,
তাই `app.rs` / `dialogs.rs`-এর token-driven handler কখনো চলত না। ফলে dark
mode-এ (অর্থাৎ default থিমে) danger প্যানেলের লাল, Warning হেডারের হলুদ,
verify tint (`#7ED491` / `#FF8A80`), muted hierarchy — কিছুই render হতো না।
Rufus প্যালেটের নিজের fail-গুলোও live হতো: edge `#646464` 2.75:1/1.98:1
(§1.4.11 FAIL), disabled লেখা `#808080` on `#383838` 2.97:1 (3:1 floor FAIL),
control/dialog bg পার্থক্য 1.39:1।

**পরে:** `darkmode_ext::set_kb_theme(theme)`-এ একবার theme register করলেই
subclass `WM_CTLCOLOR*` pass-through দেয় — `app.rs` / `dialogs.rs`-এর
handler দুই mode-এই চলে, `theme.rs`-ই rendered রঙের single source of truth।
Register না করা থাকলে Rufus প্যালেটই জবাব দেয় (1:1 port fallback — কোড মোছা
হয়নি)। Registration-টা `darkmode_ext::apply_dark_mode()`-এর ভেতরেই wire করা
আছে (`app.rs` `apply_theme()` → `dwm::win::apply_dark_mode` → এখানে), তাই
মেইন উইন্ডোর জন্য C2-কে আলাদা কিছু করতে হবে না — শুধু dialog-এর জন্য C3
`run_modal()`-এ `set_kb_theme(data.theme)` ডাকবে (নিচে §২ দেখো)।

**আরও দুই জায়গায় একই unification:**
- `render_button` (checkbox/radio subclass paint): লেখার রঙ এখন registered
  KB theme থেকে (`theme.text` / `theme.disabled_text`), নইলে Rufus প্যালেট।
- `ctl()`-এর width এখন edge-consistent (`sxw`, নিচে §১.৬)।

### ১.২ Focus token — color V-03

**আগে:** `KB_FOCUS` / `Theme.focus` ছিল, কিন্তু `#[allow(dead_code)]` —
paint code পড়ত না। আসল indicator ছিল system `DrawFocusRect` (dotted rect),
যার contrast কোনো surface-এর সঙ্গে যাচাই করা যায় না। আর টোকেন নিজেও সব
surface-এ পাস করে না: `#4DA3FF` on START `#0B6E2F` = 2.43:1, `#005FCC` =
1.07:1।

**পরে:**
- `theme::focus_ring_color(theme, surface_rgb) -> u32` — টোকেন ≥3:1 হলে
  টোকেনই, নইলে সাদা/কালোর মধ্যে যেটা পাস করে সেটা (সবুজ START-এ দুই mode-এই
  সাদা, 6.39:1)। সব surface-এ ≥3:1 যাচাইযোগ্য (test-সহ)।
- `winutil::draw_focus_ring(hdc, rect, theme, surface_rgb)` — 2 px solid
  ring আঁকে। `render_button`-এর focus এখন এটাই (theme register থাকলে);
  নইলে পুরনো `DrawFocusRect` fallback।
- `Theme.focus`-এর `#[allow(dead_code)]` সরানো হয়েছে — নতুন কোনো
  `#[allow(dead_code)]` যোগ করা হয়নি।

### ১.৩ Contrast fix — color V-02 + V-10

**আগে:** চাপা CANCEL white mode-এ `#111111` on `#767676` = **4.16:1** (AA
FAIL)। ডকে disabled ratio ভুল 5.74:1 লেখা ছিল।

**পরে:** নতুন টোকেন `KB_CANCEL_PRESSED_WHITE #5A5A5A` + সাদা লেখা
`KB_ON_CANCEL_PRESSED` = **6.90:1**; dark mode-এ `#6E6E73` + সাদা =
5.07:1। `Theme` field: `cancel_pressed_bg`, `cancel_pressed_text` (দুই
mode-এই test-এ ≥4.5:1 বাঁধা)। ডকের 5.74:1 → আসল **5.10:1** ঠিক করা হয়েছে
(সাদা on `#6E6E6E`; 5.74:1 আসলে সাদা on `#C81E1E`-এর সংখ্যা ছিল)।

### ১.৪ State token — progress bar, color V-04 / V-05

**আগে:** READY-তে বার পুরো সবুজ ভরা (false success — Rufus idle-তে খালি
track + "READY", Figma `--pct:0%`); error/blocked-এ বার খালি থাকত, লাল fill
ছিল না।

**পরে:** `theme::progress_paint(theme, state: ProgressState) -> ProgressPaint`
— `Idle → fraction 0.0`, `Fraction(f) → f` (clamp 0..1), `Complete → 1.0`
সবুজ, `Error → 1.0` লাল fill (`KB_DANGER`) + লাল border। বার আঁকার code
`app.rs`-এই থাকবে — C2 শুধু এই helper-এর মান ব্যবহার করবে (mapping §২ দেখো)।

### ১.৫ Token drift — color V-08 / V-09 / V-11

**আগে:** dialog bg তিন রকম (`#161617` ডক-only / `#0A0A0A` erase /
`#202020` subclass); label/divider/footer টোকেন ডকে ছিল, কোডে ছিল না;
divider `#333336`/`#D9D9DE` UI component হিসেবে 1.57:1/1.41:1 (3:1-এর অনেক
নিচে); high-contrast কলাম ছিল না।

**পরে (প্রতি mode-এ একটাই token):**

| Token | Black | White | সিদ্ধান্ত |
|---|---|---|---|
| `label` (`KB_LABEL_*`) | `#E3E3E8` (15.48:1) | `#27272A` (14.89:1) | ডক/Figma থেকে আনা |
| `divider` (`KB_DIVIDER_*`) | `#6E6E73` (3.90:1) | `#767676` (4.54:1) | Figma `#333336`/`#D9D9DE` **retired** — 1.4.11 ফেল; border রঙই divider |
| `dlg_bg` (`KB_DLG_*`) | `#0A0A0A` | `#FFFFFF` | = window bg; Figma `#161617` **retired** — কখনো render হয়নি |
| `footer` (`KB_FOOTER_*`) | `#0A0A0A` | `#FFFFFF` | = window bg; Figma `#141414`/`#F4F4F5` **retired** — bg থেকে 1.07:1/1.10:1, আলাদা করা যায় না |
| `disabled_text` (`KB_DISABLED_TEXT_*`) | `#808080` (bg-তে 5.01:1, field-এ 4.31:1) | `#767676` (4.54:1) | Rufus `#808080` on `#383838` 2.97:1 ফেল ছিল — KB field `#1C1C1E`-এ পাস |
| `danger` / `warning` | `#C81E1E` / `#FFC400` | একই | `Theme` field হিসেবে আনা |
| `verify_ok` / `verify_err` | `#7ED491` / `#FF8A80` | `#0B6E2F` / `#C81E1E` | mode অনুযায়ী resolve হয় `Theme::black()`/`white()`-এ |

- `design-tokens.md`-এ high-contrast কলাম/সেকশন যোগ হয়েছে (§৫ দেখো)।
- `theme::theme_meets_wcag(theme) -> bool` — সব টোকেন-জোড়ার runtime gate
  (unit test-গুলোর mirror); `set_kb_theme` এটা debug-assert করে, যাতে
  ভবিষ্যতে কোনো টোকেন বদলে contrast ভাঙলে development-এই ধরা পড়ে।

### ১.৬ DPI — layout P1-6 / P2-7

**আগে:** `dpi_scale()` startup system DPI-তে OnceLock — window অন্য DPI-র
monitor-এ গেলে scale বদলাত না (`WM_DPICHANGED` TODO ছিল); `sx()` প্রতিটা
মান আলাদা round করত — 125%-এ ডান margin 38 px বনাম বাম 18 px।

**পরে:**
- DPI state এখন একটাই `u32` (`CURRENT_DPI`): `current_dpi()`,
  `dpi_scale()`, `sx()` সব সেখান থেকে derive হয়।
- `winutil::handle_dpi_changed(hwnd, wparam, lparam) -> f32` —
  `WM_DPICHANGED` entry point: suggested rect-এ `SetWindowPos`, scale
  আপডেট, নতুন scale ফেরত দেয়। C2/C3 font rebuild + re-layout করবে
  (ডাকা আবার idempotent)।
- Dark mode-এ `window_ctl_color_subclass` `WM_DPICHANGED` দেখে আগেই
  `handle_dpi_changed` ডাকে, তারপর window proc-এ pass-through দেয় (light
  mode-এ শুধু window proc-এর handler-ই পথ)।
- Edge-consistent মাপ: `darkmode_ext::scale_for_dpi` /
  `scaled_width_for_dpi` / `scaled_right_edge_for_dpi` (pure, Linux-এ
  testable) + `winutil::sxw(x, w)`। `ctl()` এখন width/height-এ `sxw`
  ব্যবহার করে — 125%-এ 14..392 control 472 px, দুই margin-ই 18 px।
- `dpi_for_window(hwnd)` — `GetDpiForWindow` (wparam-এ DPI 0 হলে fallback)।

### ১.৭ Modern drawing primitives — GDI মাত্র

`winutil.rs`-এ নতুন helper (C2/C3 ব্যবহার করবে):
- `ControlVisualState` — `enabled / hovered / pressed / focused`
  (constructor `enabled()`, `disabled()`, builder `with_hover` /
  `with_pressed` / `with_focused`)।
- `modern_radius(dpi_scale) -> i32` — ~1.5 px @100% (Figma button 4 px /
  progress 3 px ÷ 2.34 ≈ 1.3–1.7 px), DPI-aware, কখনো 0 নয়।
- `scaled_pen_width(base, dpi_scale) -> i32` — 1 px detail fractional
  DPI-তে পাতলা হয় না (layout P2-13)।
- `draw_focus_ring(hdc, rect, theme, surface_rgb)` — §১.২ দেখো।
- `draw_modern_button(hdc, rect, fill, text, border, state, theme, text, font)` —
  ছোট radius, 1 px border, hover-এ focus-রঙের border, pressed/disabled/
  focus state আলাদা, লেখা centered। রঙ caller দেয় (`Theme` থেকে)।
- `draw_modern_progress(hdc, rect, fraction, fill, track, border)` —
  rounded track + fill, 1 px border, লেখা নয় (split-text paint `app.rs`-এই
  থাকবে)।
- `draw_modern_check_box(hdc, box_rect, checked, state, theme)` — 13 px
  box @100%, 2 px check mark, disabled/focus state।

## ২. C2 / C3 / C4-এর জন্য API

সব signature `0xRRGGBB` টোকেন ব্যবহার করে (`COLORREF`-এ নিতে
`theme::colorref`); `Theme` `Copy`।

### C2 (`app.rs`) — অবশ্যই করবে

| কাজ | Call |
|---|---|
| Theme বদলে register (যদি `apply_theme()`-এ সরাসরি করতে চায়; না করলেও `apply_dark_mode` ইতিমধ্যে করে) | `darkmode_ext::set_kb_theme(theme: Theme)` |
| High contrast-এ system প্যালেট (V-11) | `apply_theme()`-এ: `if is_high_contrast() { high_contrast_theme() } else { Theme::resolve(mode, os_dark) }`, তারপর `set_kb_theme(theme)` |
| `WM_DPICHANGED` handler | `let scale = winutil::handle_dpi_changed(hwnd, wparam, lparam);` তারপর font rebuild + `layout_dynamic()` + `InvalidateRect` (scale-টাই ফেরত আসে; আবার ডাকলে idempotent) |
| Progress bar paint (`progress_wndproc`) | `let paint = theme::progress_paint(&theme, state);` — `paint.fraction` / `paint.fill` / `paint.border` ব্যবহার করবে। Mapping: `Status::Ready → ProgressState::Idle`, `VerifyingIso/Writing/Verifying… → ProgressState::Fraction(percent)`, `Verified/Done → ProgressState::Complete`, `VerifyFailed(_)/Error/blocked → ProgressState::Error` |
| START/CANCEL `WM_DRAWITEM` | `winutil::draw_modern_button(hdc, rc, fill, text, border, state, &theme, label, font)` — START: fill `KB_GREEN` / pressed `KB_GREEN_PRESSED`, text `KB_ON_GREEN`; CANCEL: fill `theme.cancel_bg` / pressed `theme.cancel_pressed_bg`, text `theme.text` / pressed `theme.cancel_pressed_text`। `state` বানাবে `ControlVisualState::enabled().with_hover(..).with_pressed(..).with_focused(..)` — hover track করতে `WM_MOUSEMOVE` + `TrackMouseEvent` লাগবে (আগে hover ছিল না, interaction V-13)। Focus ring ভেতরে আঁকা হয় — আলাদা `DrawFocusRect` আর ডাকবে না |
| Progress bar | `winutil::draw_modern_progress(hdc, rect, paint.fraction, paint.fill, theme.track, paint.border)` — লেখার split paint আগের মতোই `app.rs`-এ |
| Right-aligned control (যেমন SELECT/CANCEL-এর x) | `darkmode_ext::scaled_right_edge_for_dpi(total, offset_from_right, dpi)` — `winutil::current_dpi()` দিয়ে DPI নেবে |
| Edge-consistent width | `winutil::sxw(x, w)` (ctl-এ ইতিমধ্যে ব্যবহৃত) |

### C3 (`dialogs.rs`) — অবশ্যই করবে

| কাজ | Call |
|---|---|
| প্রতিটা dialog-এর theme register | `run_modal()`-এ `set_dark_mode_for_dlg(dlg)`-এর আগে/পরে `darkmode_ext::set_kb_theme(data.theme)` — মেইন উইন্ডো ইতিমধ্যে register করেছে, তবে dialog আগে খুললে এটা লাগবে |
| Dialog-এর `WM_DPICHANGED` | `winutil::handle_dpi_changed(hwnd, wparam, lparam)` + font/layout rebuild (মেইন উইন্ডোর মতো) |
| Dialog button/checkbox (owner-draw হলে) | `draw_modern_button` / `draw_modern_check_box` (§১.৭) — label-এর রঙ `theme.label`, divider `theme.divider`, dialog bg `theme.dlg_bg`, footer `theme.footer` |
| Warning header / danger | `theme.warning` (লেখা `#111111`), `theme.danger` (সাদা লেখা) — const `KB_WARNING`/`KB_DANGER` নয়, `Theme` field ব্যবহার করবে |
| Verify লেখা | `theme.verify_ok` / `theme.verify_err` — mode-ভেদে `if theme.dark` শাখা আর লাগবে না |

### C4 (`state.rs` + `i18n.rs`) — জেনে রাখবে

- `Theme` struct-এ নতুন field এসেছে (নিচে) — `Theme::black()` /
  `white()` ছাড়া আর কোথাও `Theme { … }` literal নেই, তাই C4-এর
  কিছু ভাঙবে না। নতুন field: `cancel_pressed_bg`,
  `cancel_pressed_text`, `label`, `divider`, `dlg_bg`, `footer`,
  `disabled_text`, `danger`, `warning`, `verify_ok`, `verify_err`।
- `theme::contrast_ratio(a, b) -> f64` ও `relative_luminance(rgb) -> f64`
  এখন public (WCAG 2.2 threshold 0.04045 — পুরনো test-এর 0.03928 ঠিক
  করা হয়েছে)। i18n-এর কোনো বদল নেই।

### Function signature তালিকা (সব)

```rust
// theme.rs
pub fn colorref(rgb: u32) -> u32;
pub fn relative_luminance(rgb: u32) -> f64;
pub fn contrast_ratio(a: u32, b: u32) -> f64;
pub fn theme_meets_wcag(theme: &Theme) -> bool;
pub fn focus_ring_color(theme: &Theme, surface_rgb: u32) -> u32;
pub enum ProgressState { Idle, Fraction(f32), Complete, Error }
pub struct ProgressPaint { pub fraction: f32, pub fill: u32, pub border: u32 }
pub fn progress_paint(theme: &Theme, state: ProgressState) -> ProgressPaint;

// darkmode_ext.rs
pub fn set_kb_theme(theme: Theme);
pub fn kb_theme() -> Option<Theme>;
pub fn high_contrast_theme() -> Theme;
pub fn dpi_scale_for_dpi(dpi: u32) -> f32;
pub fn scale_for_dpi(v: i32, dpi: u32) -> i32;
pub fn scaled_width_for_dpi(x: i32, w: i32, dpi: u32) -> i32;
pub fn scaled_right_edge_for_dpi(total: i32, offset_from_right: i32, dpi: u32) -> i32;

// winutil.rs
pub fn current_dpi() -> u32;
pub fn dpi_scale() -> f32;
pub fn set_dpi_scale(scale: f32);
pub fn dpi_for_window(hwnd: HWND) -> u32;
pub fn sx(v: i32) -> i32;
pub fn sxw(x: i32, w: i32) -> i32;
pub fn handle_dpi_changed(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) -> f32;
pub struct ControlVisualState { pub enabled: bool, pub hovered: bool, pub pressed: bool, pub focused: bool }
impl ControlVisualState { pub const fn enabled() -> Self; pub const fn disabled() -> Self;
    pub const fn with_hover(mut self, hovered: bool) -> Self;
    pub const fn with_pressed(mut self, pressed: bool) -> Self;
    pub const fn with_focused(mut self, focused: bool) -> Self; }
pub fn modern_radius(dpi_scale: f32) -> i32;
pub fn scaled_pen_width(base: i32, dpi_scale: f32) -> i32;
pub fn draw_focus_ring(hdc: HDC, rect: RECT, theme: &Theme, surface_rgb: u32);
pub fn draw_modern_button(hdc: HDC, rect: RECT, fill_rgb: u32, text_rgb: u32, border_rgb: u32,
    state: ControlVisualState, theme: &Theme, text: &str, font: HFONT);
pub fn draw_modern_progress(hdc: HDC, rect: RECT, fraction: f32, fill_rgb: u32, track_rgb: u32, border_rgb: u32);
pub fn draw_modern_check_box(hdc: HDC, box_rect: RECT, checked: bool, state: ControlVisualState, theme: &Theme);
```

**API স্থিতিশীলতার নোট:** উপরের নাম/signature-ই contract। C2/C3 এগুলো
ডাকলেই Windows clippy-র dead-code warning মিটবে (নিচে §৪ দেখো) — কোনো
নাম বদলাবে না।

## ৩. Figma change spec নোট

Figma file ছোঁয়া হয়নি — শুধু token মান, Figma builder-এর জন্য:

| Token (Figma নাম) | Black | White | Figma-তে কী বদলাবে |
|---|---|---|---|
| `--kb-divider-*` | `#6E6E73` | `#767676` | Figma-র `#333336` / `#D9D9DE` বদলে border রঙ ব্যবহার করবে (1.57:1/1.41:1 → 3.90:1/4.54:1) |
| `--kb-dlg-*` | `#0A0A0A` | `#FFFFFF` | `#161617` সরিয়ে window bg-ই dialog bg |
| `--kb-footer-*` | `#0A0A0A` | `#FFFFFF` | `#141414` / `#F4F4F5` footer band সরিয়ে bg-ই |
| `--kb-cancel-pressed-white` | — | `#5A5A5A` (সাদা লেখা) | চাপা CANCEL white mode-এ `#767676` বদলে `#5A5A5A` |
| `--kb-disabled-text-*` | `#808080` | `#767676` | নতুন টোকেন |
| `--kb-label-*` | `#E3E3E8` | `#27272A` | মান একই, এখন কোডেও wire করা |
| `--kb-progress-idle` | fill 0% | fill 0% | READY বার খালি (Figma-তে আগেই 0% ছিল — app-কে মেলানো হলো) |
| `--kb-progress-error` | `#C81E1E` fill 100% + border | একই | Blocked/error বার লাল ভরা |
| Focus ring | `#4DA3FF` (bg/field-এ), সবুজ START-এ সাদা | `#005FCC`, সবুজ START-এ সাদা | 2 px solid ring; START-এর ওপর টোকেন রঙ নয়, সাদা |
| Button/progress radius | ~1.5 px @100% | একই | Square থেকে ~1.5 px radius |
| High contrast | `GetSysColor` মান (§১.৫) | একই | Figma-তে HC কলাম যোগ (ডকে লেখা আছে) |
| `--kb-on-disabled` | 5.10:1 (ডকে ঠিক করা) | — | সংখ্যা-ভুল ঠিক, রঙ একই |

OKLCH tonal টেবিলের মান approximate/unverified (ডকে নোট যোগ করা হয়েছে) —
Hex-ই সত্যের উৎস।

## ৪. যাচাইয়ের ফল

Build directory: `CARGO_TARGET_DIR=$HOME/workspace/kalaboot/target-audit-c1`
(sccache shared)। Commit/push করা হয়নি।

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | **পাস** |
| Linux clippy `--workspace --all-targets` | **0 warning** |
| `cargo test --workspace` (Linux) | **সব পাস** — kalaboot-windows 110 (আগে 97, নতুন 13: theme 7 + darkmode DPI 1 + gate 1 + winutil smoke/DPI 2 + বিদ্যমান), core 385, বাকি সব 0 fail |
| `cargo check -p kalaboot-windows --target x86_64-pc-windows-msvc --all-targets` | **কম্পাইল হয়** (শুধু `rc.exe failed; manifest NOT embedded` — Linux cross-compile-এর পরিবেশগত warning, আগেও ছিল) |
| Windows MSVC clippy `-- -D warnings` | **12টা dead-code error বাকি** — শুধু C2/C3-র এখনো-না-লাগানো API-তে (নিচে)। `cargo check` (warning হিসেবে) কম্পাইল হয় |

**Windows clippy-তে বাকি 12 (সবই dead-code, C2/C3 লাগালেই মিটবে):**
`draw_modern_button`, `draw_modern_progress`, `draw_modern_check_box`,
`ControlVisualState` (+ methods), `modern_radius`, `scaled_pen_width`,
`progress_paint`, `ProgressState`, `ProgressPaint`, `high_contrast_theme`,
`scaled_right_edge_for_dpi`। এগুলো ইচ্ছাকৃতভাবে C2/C3-র জন্য রাখা API —
কোনোটা মোছা হয়নি, কোনো `#[allow(dead_code)]` যোগ করা হয়নি। C2 §২-এর
টেবিল অনুযায়ী ডাকলেই warning শূন্য হবে; C3 dialog-এ
`draw_modern_check_box` + `set_kb_theme` ডাকলে বাকিটাও মিটবে।

**নতুন test-গুলো যা বাঁধে:** pressed CANCEL ≥4.5:1 দুই mode-এ; disabled
5.10:1 exact; disabled text 3:1 floor; label/divider/dlg/footer টোকেন;
focus ring ≥3:1 সব surface-এ (START-এ সাদা fallback-সহ); progress paint
state; verify রঙ per-mode; runtime WCAG gate; DPI math 100/125/150/175/200%
(margin symmetry); `handle_dpi_changed` entry point; memory-DC-তে modern
primitive smoke test (Windows-only)।

**যা যাচাই হয়নি (আসল Windows লাগবে):** dark mode-এ danger লাল / Warning
হলুদ / verify tint আসলে render হচ্ছে কিনা (screenshot); White mode
পড়া যায় কিনা (V-07 — আগের মতোই খোলা); High Contrast-এ system প্যালেট;
multi-monitor-এ `WM_DPICHANGED`-এ font rebuild + layout; 125%/150%-এ
margin symmetry চোখে দেখা; hover state (C2-র `TrackMouseEvent` wiring-এর
পর)।

## ৫. Native Win32-এ যা সত্যিই সম্ভব নয় / করা হয়নি (সৎ তালিকা)

- **Combo box-এর modern frame:** combo/dropdown OS theme-এ আঁকে
  (`DarkMode_CFD`); owner-draw frame বানালে OS-এর dropdown list-এর সঙ্গে
  লড়াই হয়। তাই combo-র জন্য কোনো modern helper দেওয়া হয়নি — C2/C3
  combo-তে OS frame-ই রাখবে।
- **Smooth animation / transition:** GDI immediate-mode paint-এ CSS-এর
  মতো transition নেই — expand/collapse, theme বদল, dialog open সব snap
  হয় (Rufus-ও তাই)। এটা সীমাবদ্ধতা নয়, platform-এর বৈশিষ্ট্য।
- **Sub-pixel rendering:** fractional DPI-তে GDI-তে sub-pixel নেই —
  integer rounding-ই একমাত্র উপায় (edge-consistent মাপে drift কমানো
  হয়েছে, পুরোপুরি দূর করা যায় না)।
- **Backdrop blur / rounded window / toast:** native Win32 dialog-এ
  নেই (Rufus-ও ব্যবহার করে না)।
- **Disabled control-এ tooltip:** Win32 tooltip disabled window-এ fire
  করে না — disabled START-এর ওপর hover করে "কেন disabled" বোঝানো সরাসরি
  সম্ভব নয় (verify line / danger panel-ই কারণ জানায়)।
- **Dynamic Type (system text scaling):** Win32-এ SPI দিয়ে পড়া যায়,
  কিন্তু Rufus-ও করে না — করলে পুরো layout rebuild লাগে; এই ধাপের
  বাইরে।
- **44 px touch target:** 19 px button-ই Rufus parity — WCAG 2.2
  target-size 24 px-এর সঙ্গে tension আগের মতোই আছে (layout audit P2-2)।
- **Color-blindness (tritanopia সবুজ-লাল 1.49:1):** টোকেন বদলে ঠিক
  করা হয়নি — অর্থ সব জায়গায় লেখা/গ্লিফেও আছে বলে SC 1.4.1 লঙ্ঘন নয়;
  V-06 সতর্কতা হিসেবেই থাকল।
- **APCA body-tier মিস (muted −73.7, verify tint −70.3/−58.5):** APCA
  সম্পূরক মাত্র, WCAG-ই গেট — violation নয়, তাই বদলানো হয়নি।
- **Rufus প্যালেটের অবশিষ্টাংশ:** `dark_palette()` ও তার brush/pen এখনো
  আছে — fallback হিসেবে (theme register না থাকলে) আর checkbox/radio-র
  UxTheme অংশে। পুরোপুরি সরানো হয়নি, কারণ 1:1 port-এর fallback
  ইচ্ছাকৃতভাবে রাখা হয়েছে।
- **Video audit-এর আচরণগত পার্থক্য (D-01…D-28):** যেমন volume label
  কাটা, checksum অটো-স্টার্ট, device ছাড়া combo ভরা, CLOSE/CANCEL
  লেবেল — এগুলো behavior, এই C1 ধাপের scope (visual/token/drawing)
  নয়; C2/C3/C4-র জন্য খোলা আছে।

## ৬. খোলা বিষয় / পরের এজেন্টদের জন্য সতর্কতা

1. **C2 অবশ্যই `WM_DPICHANGED` handler যোগ করবে** — subclass শুধু
   scale + rect ঠিক করে; font rebuild + `layout_dynamic` না করলে
   window সঠিক size-এ আসবে কিন্তু font/layout পুরনো DPI-তেই থাকবে।
2. **C2 `apply_theme()`-এ HC check যোগ করবে** (§২) — নইলে
   `high_contrast_theme()` dead-ই থাকবে।
3. **C2 hover tracking যোগ করবে** (`TrackMouseEvent`) — নইলে
   `draw_modern_button`-এর hover state কখনো দেখা যাবে না।
4. **Windows clippy `-D warnings` C1-এর পরেও 12 error দেয়** (§৪) —
   এটা C2/C3-র wiring-এর অপেক্ষায় থাকা API, কোনো ভাঙা code নয়।
5. `ctl()`-এর width এখন edge-consistent (`sxw`) — 100%/200%-এ
   আগের মতোই, fractional DPI-তে ±1 px বদলাতে পারে (সেটাই fix)।
6. `Theme` field বেড়েছে — `Theme { … }` literal আর কোথাও নেই বলে
   কিছু ভাঙেনি; C4 নতুন field-গুলো পড়তে পারবে।
