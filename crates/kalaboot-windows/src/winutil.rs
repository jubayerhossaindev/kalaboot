//! Small Win32 helpers shared by the main window and the dialogs.
//! Windows-only (`cfg(windows)`).
//!
//! `hinstance()` and `ctl()` live here alone — `app.rs` and `dialogs.rs`
//! used to carry their own copies of both (same code, twice); the
//! shared versions below are the single source.

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateFontW, DeleteObject, HFONT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{BST_CHECKED, BST_UNCHECKED};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, GetSystemMetrics, GetWindowTextLengthW, GetWindowTextW, SendMessageW,
    SetWindowTextW, SystemParametersInfoW, BM_GETCHECK, BM_SETCHECK, CB_ADDSTRING, CB_GETCURSEL,
    CB_SETCURSEL, HMENU, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_SETFONT, WS_CHILD, WS_VISIBLE,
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
/// NOTE: this is the *system* DPI at startup. If the window is dragged
/// to a monitor with a different DPI, `WM_DPICHANGED` re-layout is
/// still TODO — the window keeps its startup scale until then.
static DPI_SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();

/// Current DPI scale factor (1.0 at 100%).
pub fn dpi_scale() -> f32 {
    *DPI_SCALE.get_or_init(|| {
        let dpi = unsafe { GetDpiForSystem() };
        if dpi == 0 {
            1.0
        } else {
            dpi as f32 / 96.0
        }
    })
}

/// Scale a 96-DPI pixel value to the current DPI (rounds to whole px).
/// Negative values (font heights) scale the same way.
pub fn sx(v: i32) -> i32 {
    (v as f32 * dpi_scale()).round() as i32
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
            sx(w),
            sx(h),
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
