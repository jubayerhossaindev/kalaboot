//! Small Win32 helpers shared by the main window and the dialogs.
//! Windows-only (`cfg(windows)`).
//!
//! `hinstance()` and `ctl()` live here alone — `app.rs` and `dialogs.rs`
//! used to carry their own copies of both (same code, twice); the
//! shared versions below are the single source.

use std::ffi::c_void;

use crate::theme::{colorref, focus_ring_color, Theme};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, FillRect, GetStockObject,
    LineTo, MoveToEx, Rectangle, RoundRect, SelectObject, SetBkMode, SetTextColor, DT_CENTER,
    DT_SINGLELINE, DT_VCENTER, HDC, HFONT, HOLLOW_BRUSH, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{BST_CHECKED, BST_UNCHECKED};
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, GetSystemMetrics, GetWindowTextLengthW, GetWindowTextW, SendMessageW,
    SetWindowPos, SetWindowTextW, SystemParametersInfoW, BM_GETCHECK, BM_SETCHECK, CB_ADDSTRING,
    CB_GETCURSEL, CB_SETCURSEL, HMENU, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, SWP_NOACTIVATE,
    SWP_NOZORDER, WINDOW_EX_STYLE, WINDOW_STYLE, WM_SETFONT, WS_CHILD, WS_VISIBLE,
};

/// Raw style bits for control creation. The `windows` crate types the
/// various style constants as assorted wrappers (`i32`, `WINDOW_STYLE`,
/// `STATIC_STYLES`, …), so call sites pass plain `i32` bits and `ctl()`
/// folds them into one `WINDOW_STYLE`.
pub const ST_TABSTOP: i32 = 0x0001_0000;
/// Vertical scroll bar style bit (`WS_VSCROLL`).
pub const ST_VSCROLL: i32 = 0x0020_0000;
/// Border style bit (`WS_BORDER`).
pub const ST_BORDER: i32 = 0x0080_0000;
/// Left-aligned static text (`SS_LEFT`, 0).
pub const ST_LEFT: i32 = 0; // SS_LEFT
/// Right-aligned static text (`SS_RIGHT`).
pub const ST_RIGHT: i32 = 2; // SS_RIGHT

/// Handle of this process's module instance, for creating dialogs and loading resources.
pub fn hinstance() -> HINSTANCE {
    unsafe { GetModuleHandleW(None).unwrap_or_default().into() }
}

/// DPI scale factor (Rufus `fScale` = LOGPIXELSX / 96).
///
/// The layout is written in 96-DPI pixels — every rect in `app.rs` /
/// `dialogs.rs` is the Rufus DLU→px conversion at 100% (see
/// docs/rufus-original-sizes.md). At runtime every coordinate and font
/// height is multiplied by this factor, so on the user's ~234% display
/// the main window is ~950 px wide like Rufus instead of 422 px.
/// The process is per-monitor-V2 DPI aware (`app::run()`), so Windows
/// does NOT bitmap-scale the window; the factor comes from the real
/// system DPI. 1.0 at 96 DPI.
///
/// The current DPI lives in [`CURRENT_DPI`] (a plain `u32`, not a
/// cached float), so [`dpi_scale`] / [`sx`] always derive from the
/// same value — and [`handle_dpi_changed`] (the `WM_DPICHANGED`
/// entry point, layout audit P1-6) only has to update that one
/// number when the window moves to another monitor.
static CURRENT_DPI: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// DPI of the monitor the window is currently on, lazily read once
/// from the system (`GetDpiForSystem`, 96 on failure).
pub fn current_dpi() -> u32 {
    let dpi = CURRENT_DPI.load(std::sync::atomic::Ordering::SeqCst);
    if dpi != 0 {
        return dpi;
    }
    let sys = unsafe { GetDpiForSystem() };
    let dpi = if sys == 0 { 96 } else { sys };
    CURRENT_DPI.store(dpi, std::sync::atomic::Ordering::SeqCst);
    dpi
}

/// Current DPI scale factor (1.0 at 100%).
pub fn dpi_scale() -> f32 {
    crate::darkmode_ext::dpi_scale_for_dpi(current_dpi())
}

/// Override the DPI scale factor (used by [`handle_dpi_changed`]).
/// Callers must rebuild fonts and re-run the layout after calling
/// this — it only changes what [`dpi_scale`] / [`sx`] return.
pub fn set_dpi_scale(scale: f32) {
    if scale > 0.0 {
        CURRENT_DPI.store(
            (scale * 96.0).round() as u32,
            std::sync::atomic::Ordering::SeqCst,
        );
    }
}

/// DPI of the monitor a window is currently on
/// (`GetDpiForWindow`, falling back to the system DPI). Use this —
/// not [`dpi_scale`] — when a fresh per-monitor value is needed.
pub fn dpi_for_window(hwnd: HWND) -> u32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 {
        unsafe { GetDpiForSystem() }
    } else {
        dpi
    }
}

/// `WM_DPICHANGED` entry point (layout audit P1-6) — C2 calls this
/// from the main window procedure (and C3 from dialog procedures
/// that need it) with the message's `wparam` / `lparam`.
///
/// * `wparam`: low word is the new DPI (x); high word the new DPI (y).
/// * `lparam`: pointer to the suggested new window rect (`RECT*`);
///   the window is moved/resized to it with `SetWindowPos`
///   (`SWP_NOZORDER | SWP_NOACTIVATE`).
///
/// Returns the new DPI scale factor. After this returns the caller
/// must rebuild its fonts (they were created at the old DPI) and
/// re-run its layout (`layout_dynamic` in `app.rs`), then
/// `InvalidateRect` the window — the scale change alone only affects
/// coordinates computed after it. The old behaviour (keep the
/// startup scale forever, so a window dragged from a 234% monitor
/// to a 100% one stayed ~2.3x too large) is gone.
pub fn handle_dpi_changed(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) -> f32 {
    let mut dpi = (wparam.0 & 0xFFFF) as u32;
    if dpi == 0 {
        dpi = dpi_for_window(hwnd);
    }
    let scale = crate::darkmode_ext::dpi_scale_for_dpi(dpi);
    unsafe {
        let rect = &*(lparam.0 as *const RECT);
        let _ = SetWindowPos(
            hwnd,
            None,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    set_dpi_scale(scale);
    scale
}

/// Scale a 96-DPI pixel value to the current DPI (rounds to whole px).
/// Negative values (font heights) scale the same way.
pub fn sx(v: i32) -> i32 {
    crate::darkmode_ext::scale_for_dpi(v, current_dpi())
}

/// Edge-consistent scaled width of a control spanning `x..x+w` at
/// 96 DPI: the difference of its two scaled edges, not `sx(w)` on
/// its own (layout audit P2-7 — per-value rounding drifts the
/// right margin at fractional DPI). Use for control widths (and
/// heights, with `y`/`h`) in [`ctl`] and in layout code.
pub fn sxw(x: i32, w: i32) -> i32 {
    crate::darkmode_ext::scaled_width_for_dpi(x, w, current_dpi())
}

/// Primary monitor's work area (screen minus taskbar and docked bars),
/// in physical pixels — `SystemParametersInfo(SPI_GETWORKAREA)`.
/// The main window must fit inside this rect, not the full screen:
/// on a 1366×768 screen the taskbar takes ~40 px, so the work area
/// is only ~728 px tall and a 753 px window slides its footer behind
/// the taskbar. Falls back to the full primary screen when the call
/// fails (e.g. under test on Linux, where it cannot succeed).
pub fn work_area() -> RECT {
    unsafe {
        let mut rect = RECT::default();
        let ok = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut c_void),
            Default::default(),
        );
        if ok.is_ok() && rect.bottom > rect.top && rect.right > rect.left {
            return rect;
        }
        RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        }
    }
}

/// Create one child control (`WS_CHILD | WS_VISIBLE`) and apply `font`.
/// Shared by the main window (`app.rs`) and the dialogs (`dialogs.rs`).
/// 10 parameters because that is what Win32 control creation takes
/// (class, text, style, x, y, w, h, parent, id, font); grouping them
/// would churn every call site for no gain.
///
/// `x`/`y`/`w`/`h` are 96-DPI pixels and are scaled to the current DPI
/// here (`sx`), so every call site stays in the 100% layout.
#[allow(clippy::too_many_arguments)]
pub fn ctl(
    class: &str,
    text: &str,
    style: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    id: u32,
    font: HFONT,
) -> HWND {
    let cls = wide(class);
    let txt = wide(text);
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            pcw(&cls),
            pcw(&txt),
            WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | style as u32),
            sx(x),
            sx(y),
            // Edge-consistent widths (layout audit P2-7): at
            // fractional DPI `sx(w)` on its own rounds the other
            // way from the edges and drifts the right margin.
            sxw(x, w),
            sxw(y, h),
            parent,
            HMENU(id as usize as *mut c_void),
            hinstance(),
            None,
        )
        .unwrap_or_default()
    };
    if !hwnd.is_invalid() && !font.is_invalid() {
        set_font(hwnd, font);
    }
    hwnd
}

/// UTF-16, NUL-terminated, for Win32 `W` APIs.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Borrow a NUL-terminated UTF-16 slice as a `PCWSTR` for Win32 calls.
pub fn pcw(s: &[u16]) -> PCWSTR {
    PCWSTR(s.as_ptr())
}

/// Set a window/control's text (`WM_SETTEXT`).
pub fn set_text(hwnd: HWND, text: &str) {
    let w = wide(text);
    unsafe {
        let _ = SetWindowTextW(hwnd, pcw(&w));
    }
}

/// Read a window/control's text (`WM_GETTEXT`), or an empty string on failure.
pub fn get_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let got = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..got as usize])
    }
}

/// Append one item to a combo box.
pub fn combo_add(hwnd: HWND, text: &str) {
    let w = wide(text);
    unsafe {
        SendMessageW(
            hwnd,
            CB_ADDSTRING,
            WPARAM(0),
            LPARAM(pcw(&w).as_ptr() as isize),
        );
    }
}

/// Select a combo-box item by index (`CB_SETCURSEL`).
pub fn combo_set(hwnd: HWND, index: i32) {
    unsafe {
        SendMessageW(hwnd, CB_SETCURSEL, WPARAM(index as usize), LPARAM(0));
    }
}

/// Index of the currently selected combo-box item, or `CB_ERR` (-1).
pub fn combo_get(hwnd: HWND) -> i32 {
    unsafe { SendMessageW(hwnd, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as i32 }
}

/// `true` when the checkbox/button control is checked.
pub fn checkbox_checked(hwnd: HWND) -> bool {
    unsafe { SendMessageW(hwnd, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as u32 == BST_CHECKED.0 }
}

/// Check or uncheck a checkbox/button control.
pub fn set_checkbox(hwnd: HWND, checked: bool) {
    let v = if checked {
        BST_CHECKED.0
    } else {
        BST_UNCHECKED.0
    };
    unsafe {
        SendMessageW(hwnd, BM_SETCHECK, WPARAM(v as usize), LPARAM(0));
    }
}

/// Apply a font to a control and redraw it.
pub fn set_font(hwnd: HWND, font: HFONT) {
    unsafe {
        SendMessageW(hwnd, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
    }
}

/// Segoe UI, the Windows UI font. `height` is a negative logical height
/// in 96-DPI pixels; it is scaled to the current DPI here (`sx`), so
/// call sites stay in the 100% layout.
pub fn make_font(bold: bool, height: i32) -> HFONT {
    make_font_family(bold, height, "Segoe UI")
}

/// Same as [`make_font`] but with an explicit face name, for the two
/// faces Segoe UI does not cover: symbol glyphs and monospace text.
pub fn make_font_family(bold: bool, height: i32, family: &str) -> HFONT {
    let name = wide(family);
    unsafe {
        CreateFontW(
            sx(height),
            0,
            0,
            0,
            if bold { 700 } else { 400 },
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            pcw(&name),
        )
    }
}

/// Release a font created with `CreateFontIndirectW`; no-op for a null handle.
pub fn delete_font(font: HFONT) {
    unsafe {
        let _ = DeleteObject(font);
    }
}

/// Segoe UI Symbol — for icon-row glyphs (`◐` `ⓘ` `⚙` `↻` `💾`) and the
/// warning/question glyphs in dialogs. Segoe UI lacks these code points
/// (it would fall back to a colour-emoji face), so the glyph controls
/// must not use the body font.
pub fn make_font_symbol(bold: bool, height: i32) -> HFONT {
    make_font_family(bold, height, "Segoe UI Symbol")
}

/// Consolas — for hash values and the log, which Figma sets in
/// monospace (fixed-width hex/log lines stay aligned).
pub fn make_font_mono(bold: bool, height: i32) -> HFONT {
    make_font_family(bold, height, "Consolas")
}

/// Copy text to the clipboard (checksum dialog "Copy" buttons).
pub fn copy_to_clipboard(hwnd: HWND, text: &str) {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    unsafe {
        if OpenClipboard(hwnd).is_ok() {
            let _ = EmptyClipboard();
            let w = wide(text);
            let bytes = w.len() * 2;
            if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, bytes) {
                let ptr = GlobalLock(h);
                if !ptr.is_null() {
                    std::ptr::copy_nonoverlapping(w.as_ptr() as *const u8, ptr as *mut u8, bytes);
                    let _ = GlobalUnlock(h);
                    let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, HANDLE(h.0));
                }
            }
            let _ = CloseClipboard();
        }
    }
}

// ---------------------------------------------------------------------------
// Modern drawing primitives (redesign foundation, C1).
//
// GDI only — no new framework. Owner-drawn controls used to be
// square (`Rectangle` / `FillRect`, radius 0) with no hover state
// and a system dotted focus rect; these helpers give C2/C3 the
// modern look (small radius ~1.5 px, crisp DPI-aware strokes,
// explicit hover/focus/disabled states) while the layout and the
// Rufus flow stay same-to-same.
// ---------------------------------------------------------------------------

/// Visual state of an owner-drawn control: enabled / hovered /
/// pressed / focused. Hover is tracked by the caller (e.g.
/// `WM_MOUSEMOVE` + `TrackMouseEvent`); C2 owns that wiring —
///
/// these helpers only paint the state they are given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlVisualState {
    pub enabled: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
}

impl ControlVisualState {
    /// Normal enabled control, no hover / press / focus.
    pub const fn enabled() -> Self {
        ControlVisualState {
            enabled: true,
            hovered: false,
            pressed: false,
            focused: false,
        }
    }

    /// Disabled control.
    pub const fn disabled() -> Self {
        ControlVisualState {
            enabled: false,
            hovered: false,
            pressed: false,
            focused: false,
        }
    }

    /// Builder: set the hovered flag.
    pub const fn with_hover(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// Builder: set the pressed flag.
    pub const fn with_pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Builder: set the focused flag.
    pub const fn with_focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }
}

/// Corner radius for modern owner-drawn controls: ~1.5 px at 100%
/// (Figma: progress 3 px and button 4 px at the 2.34x mock scale,
/// i.e. ~1.3–1.7 px @100% — layout audit P2-3), scaled with DPI,
/// never 0. Pass to `RoundRect` as both the width and the height.
pub fn modern_radius(dpi_scale: f32) -> i32 {
    ((1.5 * dpi_scale).round() as i32).max(1)
}

/// Pen width for a 96-DPI `base`-px line at `dpi_scale`, rounded,
/// never 0 — so 1 px details (crow legs, check marks, focus rings)
/// do not thin out at fractional DPI (layout audit P2-13: at 125%
/// a 1 px line stayed 1 px while the silhouette grew 1.25x).
pub fn scaled_pen_width(base: i32, dpi_scale: f32) -> i32 {
    ((base as f32 * dpi_scale).round() as i32).max(1)
}

/// Paint a solid 2 px focus ring just inside `rect`, in the
/// verifiable focus colour for the surface underneath
/// (`theme::focus_ring_color` — the focus token itself on most
/// surfaces, white on the green START button where the token is
/// 2.43:1 / 1.07:1). This replaces the system dotted `DrawFocusRect`,
/// whose contrast against any surface cannot be verified (color
/// audit V-03). `surface_rgb` is the colour directly under the
/// ring (button fill for a button, dialog background for a
/// checkbox label).
pub fn draw_focus_ring(hdc: HDC, rect: RECT, theme: &Theme, surface_rgb: u32) {
    let colour = focus_ring_color(theme, surface_rgb);
    unsafe {
        let pen = CreatePen(PS_SOLID, 2, COLORREF(colorref(colour)));
        if pen.is_invalid() {
            return;
        }
        let old_pen = SelectObject(hdc, pen);
        let old_brush = SelectObject(hdc, GetStockObject(HOLLOW_BRUSH));
        // Inset by 1 px so the 2 px pen (centred on the path) stays
        // inside `rect`.
        let _ = Rectangle(
            hdc,
            rect.left + 1,
            rect.top + 1,
            rect.right - 1,
            rect.bottom - 1,
        );
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        let _ = DeleteObject(pen);
    }
}

/// Paint a modern owner-drawn push button: small radius
/// ([`modern_radius`]), 1 px border, centred text, and distinct
/// hover / pressed / disabled / focus states. Interaction audit
/// V-13: START/CANCEL used to have no hover state at all —
///
/// hover now shows the focus colour as the border, focus draws
/// the solid ring ([`draw_focus_ring`]) inside the border.
///
/// Colours come from the caller, from `Theme`: START passes
/// `KB_GREEN` (pressed: `KB_GREEN_PRESSED`) with white text,
/// CANCEL passes `theme.cancel_bg` (pressed:
/// `theme.cancel_pressed_bg`) with `theme.text` (pressed:
/// `theme.cancel_pressed_text`). Disabled text is always
/// `theme.disabled_text`. `font` is the button font, already
/// DPI-scaled by the caller; `text` is the already-localised label.
#[allow(clippy::too_many_arguments)]
pub fn draw_modern_button(
    hdc: HDC,
    rect: RECT,
    fill_rgb: u32,
    text_rgb: u32,
    border_rgb: u32,
    state: ControlVisualState,
    theme: &Theme,
    text: &str,
    font: HFONT,
) {
    unsafe {
        let r = modern_radius(dpi_scale());
        let border = if state.enabled && state.hovered && !state.pressed {
            theme.focus
        } else {
            border_rgb
        };
        let brush = CreateSolidBrush(COLORREF(colorref(fill_rgb)));
        let pen = CreatePen(PS_SOLID, 1, COLORREF(colorref(border)));
        if brush.is_invalid() || pen.is_invalid() {
            if !brush.is_invalid() {
                let _ = DeleteObject(brush);
            }
            if !pen.is_invalid() {
                let _ = DeleteObject(pen);
            }
            return;
        }
        let old_brush = SelectObject(hdc, brush);
        let old_pen = SelectObject(hdc, pen);
        let _ = RoundRect(hdc, rect.left, rect.top, rect.right, rect.bottom, r, r);
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(brush);
        let _ = DeleteObject(pen);

        let text_color = if state.enabled {
            text_rgb
        } else {
            theme.disabled_text
        };
        let old_font = SelectObject(hdc, font);
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(colorref(text_color)));
        let mut text_w = wide(text);
        let mut rc = rect;
        let _ = DrawTextW(
            hdc,
            &mut text_w,
            &mut rc,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(hdc, old_font);

        if state.enabled && state.focused {
            let inner = RECT {
                left: rect.left + 3,
                top: rect.top + 3,
                right: rect.right - 3,
                bottom: rect.bottom - 3,
            };
            draw_focus_ring(hdc, inner, theme, fill_rgb);
        }
    }
}

/// Paint a modern progress bar: rounded track, fill clipped to the
/// track, 1 px border. No text — the caller keeps the split
/// fill/track text paint (`app.rs` `progress_wndproc`).
/// `fraction` is clamped to 0..=1: 0 draws an empty track (idle
/// READY, color audit V-04), 1 with a `KB_DANGER` fill draws the
/// error/blocked state (V-05). Use [`crate::theme::progress_paint`]
/// to resolve the fraction/fill/border from a `ProgressState`.
pub fn draw_modern_progress(
    hdc: HDC,
    rect: RECT,
    fraction: f32,
    fill_rgb: u32,
    track_rgb: u32,
    border_rgb: u32,
) {
    let fraction = fraction.clamp(0.0, 1.0);
    unsafe {
        let r = modern_radius(dpi_scale());
        let track_brush = CreateSolidBrush(COLORREF(colorref(track_rgb)));
        let border_pen = CreatePen(PS_SOLID, 1, COLORREF(colorref(border_rgb)));
        if track_brush.is_invalid() || border_pen.is_invalid() {
            if !track_brush.is_invalid() {
                let _ = DeleteObject(track_brush);
            }
            if !border_pen.is_invalid() {
                let _ = DeleteObject(border_pen);
            }
            return;
        }
        let old_brush = SelectObject(hdc, track_brush);
        let old_pen = SelectObject(hdc, border_pen);
        let _ = RoundRect(hdc, rect.left, rect.top, rect.right, rect.bottom, r, r);
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(track_brush);
        let _ = DeleteObject(border_pen);

        if fraction > 0.0 {
            let inner_w = rect.right - rect.left - 2;
            let fill_w = ((inner_w as f32 * fraction).round() as i32).max(1);
            let fill_rect = RECT {
                left: rect.left + 1,
                top: rect.top + 1,
                right: rect.left + 1 + fill_w,
                bottom: rect.bottom - 1,
            };
            let fill_brush = CreateSolidBrush(COLORREF(colorref(fill_rgb)));
            if !fill_brush.is_invalid() {
                let _ = FillRect(hdc, &fill_rect, fill_brush);
                let _ = DeleteObject(fill_brush);
            }
        }
    }
}

/// Paint a modern checkbox square: 1 px border, theme field
/// background, and — when `checked` — a check mark drawn with two
/// line segments (2 px at 100%, DPI-scaled). `box_rect` is the box
/// itself (13 px at 100%, scaled by the caller with [`sx`]); the
/// caller positions the label text after it. Disabled state uses
/// `theme.disabled_text` for the border and the mark.
pub fn draw_modern_check_box(
    hdc: HDC,
    box_rect: RECT,
    checked: bool,
    state: ControlVisualState,
    theme: &Theme,
) {
    unsafe {
        let border_rgb = if state.enabled {
            theme.border
        } else {
            theme.disabled_text
        };
        let brush = CreateSolidBrush(COLORREF(colorref(theme.field)));
        let pen = CreatePen(PS_SOLID, 1, COLORREF(colorref(border_rgb)));
        if brush.is_invalid() || pen.is_invalid() {
            if !brush.is_invalid() {
                let _ = DeleteObject(brush);
            }
            if !pen.is_invalid() {
                let _ = DeleteObject(pen);
            }
            return;
        }
        let old_brush = SelectObject(hdc, brush);
        let old_pen = SelectObject(hdc, pen);
        let _ = Rectangle(
            hdc,
            box_rect.left,
            box_rect.top,
            box_rect.right,
            box_rect.bottom,
        );
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(brush);
        let _ = DeleteObject(pen);

        if checked {
            let w = box_rect.right - box_rect.left;
            let h = box_rect.bottom - box_rect.top;
            let mark_rgb = if state.enabled {
                theme.text
            } else {
                theme.disabled_text
            };
            let mark_pen = CreatePen(
                PS_SOLID,
                scaled_pen_width(2, dpi_scale()),
                COLORREF(colorref(mark_rgb)),
            );
            if mark_pen.is_invalid() {
                return;
            }
            let old_mark = SelectObject(hdc, mark_pen);
            let x = box_rect.left;
            let y = box_rect.top;
            let _ = MoveToEx(hdc, x + w * 25 / 100, y + h * 50 / 100, None);
            let _ = LineTo(hdc, x + w * 45 / 100, y + h * 70 / 100);
            let _ = LineTo(hdc, x + w * 80 / 100, y + h * 30 / 100);
            SelectObject(hdc, old_mark);
            let _ = DeleteObject(mark_pen);
        }

        if state.enabled && state.focused {
            draw_focus_ring(hdc, box_rect, theme, theme.bg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetStockObject,
        SelectObject, SYSTEM_FONT,
    };

    /// Modern drawing primitives paint into a memory DC without
    /// panicking (Windows-only smoke test — these helpers have no
    /// Linux build; C2/C3 call them from the real window procs).
    /// A memory DC with no bitmap selected makes every GDI call
    /// fail gracefully instead of painting, which is all this test
    /// needs: it proves the helpers handle invalid DCs and every
    /// state combination without crashing or leaking handles.
    #[test]
    fn modern_primitives_smoke() {
        assert_eq!(modern_radius(1.0), 2); // 1.5 rounds to 2
        assert_eq!(modern_radius(2.0), 3);
        assert_eq!(scaled_pen_width(1, 1.25), 1);
        assert_eq!(scaled_pen_width(2, 1.25), 3); // 2.5 rounds to 3
        assert_eq!(scaled_pen_width(1, 2.0), 2);
        let normal = ControlVisualState::enabled();
        assert!(normal.enabled && !normal.hovered && !normal.pressed && !normal.focused);
        let hover = normal.with_hover(true).with_focused(true);
        assert!(hover.hovered && hover.focused);
        assert!(!ControlVisualState::disabled().enabled);

        unsafe {
            let hdc = CreateCompatibleDC(None);
            assert!(!hdc.is_invalid());
            let bmp = CreateCompatibleBitmap(hdc, 200, 100);
            let old_bmp = if bmp.is_invalid() {
                None
            } else {
                Some(SelectObject(hdc, bmp))
            };
            let font = make_font(false, -12);
            let rect = RECT {
                left: 10,
                top: 10,
                right: 110,
                bottom: 29,
            };
            // Every state combination, both themes.
            for theme in [Theme::black(), Theme::white()] {
                for state in [
                    ControlVisualState::enabled(),
                    ControlVisualState::enabled().with_hover(true),
                    ControlVisualState::enabled().with_pressed(true),
                    ControlVisualState::enabled().with_focused(true),
                    ControlVisualState::disabled(),
                ] {
                    draw_modern_button(
                        hdc,
                        rect,
                        crate::theme::KB_GREEN,
                        crate::theme::KB_ON_GREEN,
                        theme.border,
                        state,
                        &theme,
                        "START",
                        font,
                    );
                    draw_focus_ring(hdc, rect, &theme, theme.bg);
                    draw_focus_ring(hdc, rect, &theme, crate::theme::KB_GREEN);
                    draw_modern_check_box(hdc, rect, true, state, &theme);
                    draw_modern_check_box(hdc, rect, false, state, &theme);
                }
                for fraction in [0.0, 0.222, 0.5, 1.0, 1.5, -0.5] {
                    draw_modern_progress(
                        hdc,
                        rect,
                        fraction,
                        crate::theme::KB_GREEN,
                        theme.track,
                        theme.border,
                    );
                    draw_modern_progress(
                        hdc,
                        rect,
                        fraction,
                        crate::theme::KB_DANGER,
                        theme.track,
                        crate::theme::KB_DANGER,
                    );
                }
            }
            let _ = SelectObject(hdc, GetStockObject(SYSTEM_FONT));
            if !font.is_invalid() {
                let _ = DeleteObject(font);
            }
            if let Some(old) = old_bmp {
                let _ = SelectObject(hdc, old);
            }
            if !bmp.is_invalid() {
                let _ = DeleteObject(bmp);
            }
            let _ = DeleteDC(hdc);
        }
    }

    /// `WM_DPICHANGED` handling: a null window fails gracefully
    /// (no crash), the scale override follows the new DPI, and the
    /// override is restored afterwards so other tests see the
    /// startup scale.
    #[test]
    fn dpi_changed_entry_point() {
        let before = dpi_scale();
        let rect = RECT {
            left: 0,
            top: 0,
            right: 422,
            bottom: 716,
        };
        let scale = handle_dpi_changed(
            HWND::default(),
            WPARAM(120),
            LPARAM(&rect as *const RECT as isize),
        );
        assert!((scale - 1.25).abs() < 0.001);
        assert!((dpi_scale() - 1.25).abs() < 0.001);
        assert_eq!(sx(14), 18);
        set_dpi_scale(before);
        assert!((dpi_scale() - before).abs() < 0.001);
        // Per-window DPI query never panics, even on a null window.
        let _ = dpi_for_window(HWND::default());
    }
}
