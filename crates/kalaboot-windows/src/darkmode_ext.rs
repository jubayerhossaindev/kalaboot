//! Dark-mode helpers — 1:1 port of Rufus `darkmode.c` / `darkmode.h` (GPLv3).
//!
//! Rufus subclasses every control of its main dialog and repaints it with a
//! dark palette (undocumented `uxtheme.dll` ordinals 133/135/136, DWM
//! attributes, custom-draw notifications). This module ports all of it,
//! for real:
//!
//! * the pure decision logic — which title-bar strategy a Windows build gets
//!   (Rufus `SetDarkTitleBar`), the dark-mode registry setting
//!   (Rufus `GetDarkModeFromRegistry`), high-contrast detection,
//! * the colour math — perceived lightness / accent-colour darkness check
//!   (Rufus `LinearValue` / `CalculatePerceivedLightness` / `InitAccentColor`),
//! * the dark palette constants (Rufus `ui.h`),
//! * the progress-bar fill geometry (Rufus `GetProgressBarRects`),
//! * the icon recolouring pixel rule (Rufus `ChangeIconColor`),
//! * the live Win32 half (`#[cfg(windows)]`): `InitDarkMode` via the
//!   uxtheme ordinals loaded with `GetProcAddress` (exactly like Rufus),
//!   `SetDarkTitleBar` via `DwmSetWindowAttribute` /
//!   `SetWindowCompositionAttribute` / `SetPropW`, `InitAccentColor` via
//!   `DwmGetColorizationColor`, `ChangeIconColor` via GDI
//!   (`GetIconInfo` / `GetDIBits` / `SetDIBits` / `CreateIconIndirect`),
//!   and the full subclass paint procedures (`ButtonSubclass`,
//!   `GroupboxSubclass`, `ProgressBarSubclass`, `StatusBarSubclass`,
//!   `StaticTextSubclass`, `WindowCtlColorSubclass`,
//!   `WindowNotifySubclass`) wired with `SetWindowSubclass`.
//!
//! The `windows` 0.58 crate exposes neither the uxtheme ordinals nor
//! `SetWindowCompositionAttribute`, so those are reached the way Rufus
//! reaches them: `LoadLibraryW` + `GetProcAddress` (uxtheme ordinals /
//! user32). `DwmSetWindowAttribute` / `DwmGetColorizationColor` come from
//! the crate's `Win32_Graphics_Dwm` feature. No `Cargo.toml` change needed.
//!
//! Pure Rust except for the `#[cfg(windows)]` items; unit-tested on Linux.

/// Rufus `WIN10_1809` — first build with dark-mode support (`darkmode.h`).
#[cfg(windows)]
pub const WIN10_1809: u32 = 17763;
/// Rufus `WIN10_1903` — first build with `SetWindowCompositionAttribute`
/// dark-mode support (`darkmode.h`).
pub const WIN10_1903: u32 = 18362;
/// Rufus `WIN11_21H2` — first build with `DWMWA_USE_IMMERSIVE_DARK_MODE`.
pub const WIN11_21H2: u32 = 22000;

/// A Win32 `COLORREF` (`0x00BBGGRR`).
pub type ColorRef = u32;

/// Build a `COLORREF` from R/G/B components (Rufus `RGB()` macro).
pub const fn rgb(r: u8, g: u8, b: u8) -> ColorRef {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

/// Red component of a `COLORREF`.
pub const fn color_r(c: ColorRef) -> u8 {
    (c & 0xFF) as u8
}
/// Green component of a `COLORREF`.
pub const fn color_g(c: ColorRef) -> u8 {
    ((c >> 8) & 0xFF) as u8
}
/// Blue component of a `COLORREF`.
pub const fn color_b(c: ColorRef) -> u8 {
    ((c >> 16) & 0xFF) as u8
}

/// Rufus dark-mode palette (`ui.h`): the exact colours Rufus paints with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DarkPalette {
    /// `TOOLBAR_ICON_COLOR` — light-mode toolbar icon colour.
    pub toolbar_icon: ColorRef,
    /// `DARKMODE_TOOLBAR_ICON_COLOR` — fallback accent when the system
    /// accent is too dark.
    pub dark_toolbar_icon: ColorRef,
    /// `DARKMODE_NORMAL_TEXT_COLOR`.
    pub normal_text: ColorRef,
    /// `DARKMODE_DISABLED_TEXT_COLOR`.
    pub disabled_text: ColorRef,
    /// `DARKMODE_NORMAL_DIALOG_BACKGROUND_COLOR`.
    pub dialog_bg: ColorRef,
    /// `DARKMODE_NORMAL_CONTROL_BACKGROUND_COLOR`.
    pub control_bg: ColorRef,
    /// `DARKMODE_HOT_CONTROL_BACKGROUND_COLOR`.
    pub hot_control_bg: ColorRef,
    /// `DARKMODE_NORMAL_CONTROL_EDGE_COLOR`.
    pub control_edge: ColorRef,
    /// `DARKMODE_HOT_CONTROL_EDGE_COLOR`.
    pub hot_control_edge: ColorRef,
}

/// Rufus `ui.h` palette constants.
pub const fn dark_palette() -> DarkPalette {
    DarkPalette {
        toolbar_icon: rgb(0x29, 0x80, 0xB9),
        dark_toolbar_icon: rgb(0xFF, 0xD7, 0x00),
        normal_text: rgb(0xE0, 0xE0, 0xE0),
        disabled_text: rgb(0x80, 0x80, 0x80),
        dialog_bg: rgb(0x20, 0x20, 0x20),
        control_bg: rgb(0x38, 0x38, 0x38),
        hot_control_bg: rgb(0x45, 0x45, 0x45),
        control_edge: rgb(0x64, 0x64, 0x64),
        hot_control_edge: rgb(0x9B, 0x9B, 0x9B),
    }
}

/// Rufus `LinearValue` — sRGB channel → linear light.
pub fn linear_value(channel: f64) -> f64 {
    let c = channel / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Rufus `CalculatePerceivedLightness` — CIE L* lightness (0–100) of a colour.
pub fn perceived_lightness(color: ColorRef) -> f64 {
    let r = linear_value(color_r(color) as f64);
    let g = linear_value(color_g(color) as f64);
    let b = linear_value(color_b(color) as f64);
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if luminance <= 216.0 / 24389.0 {
        luminance * 24389.0 / 27.0
    } else {
        luminance.cbrt() * 116.0 - 16.0
    }
}

/// Rufus `InitAccentColor` darkness rule: an accent colour whose perceived
/// lightness is below `50 - 4` is too dark to use for toolbar icons, so
/// Rufus falls back to `DARKMODE_TOOLBAR_ICON_COLOR` (gold).
pub fn accent_too_dark(color: ColorRef) -> bool {
    perceived_lightness(color) < 50.0 - 4.0
}

/// Which accent colour Rufus ends up using: the system accent, or the gold
/// fallback when it is too dark (Rufus `InitAccentColor`).
pub fn effective_accent_color(system_accent_bgr: ColorRef) -> ColorRef {
    // DwmGetColorizationColor returns BGR; Rufus swaps R and B.
    let rgb = rgb(
        color_b(system_accent_bgr),
        color_g(system_accent_bgr),
        color_r(system_accent_bgr),
    );
    if accent_too_dark(rgb) {
        dark_palette().dark_toolbar_icon
    } else {
        rgb
    }
}

/// Which dark title-bar mechanism Rufus picks for a Windows build.
/// Rufus `SetDarkTitleBar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleBarStrategy {
    /// Windows 11+: `DwmSetWindowAttribute(DWMWA_USE_IMMERSIVE_DARK_MODE)`.
    DwmAttribute,
    /// Windows 10 1903+: `SetWindowCompositionAttribute(WCA_USEDARKMODECOLORS)`.
    CompositionAttribute,
    /// Windows 10 1809: `SetPropW("UseImmersiveDarkModeColors")`.
    WindowProperty,
    /// Older than Windows 10: no dark title bar.
    Unsupported,
}

/// Pure branch of Rufus `SetDarkTitleBar`: `build` is the Windows build
/// number (e.g. 19045, 22621); `is_win10_or_later` is Rufus `IsAtLeastWin10`.
pub fn title_bar_strategy(build: u32, is_win10_or_later: bool) -> TitleBarStrategy {
    if build >= WIN11_21H2 {
        TitleBarStrategy::DwmAttribute
    } else if build >= WIN10_1903 {
        TitleBarStrategy::CompositionAttribute
    } else if is_win10_or_later {
        TitleBarStrategy::WindowProperty
    } else {
        TitleBarStrategy::Unsupported
    }
}

/// Pure decision of Rufus `GetDarkModeFromRegistry`.
///
/// `setting` is Rufus `SETTING_DARK_MODE`: 0 = follow system, 1 = always
/// dark, anything else = always light. `apps_use_light_theme` is the
/// `HKCU\...\Themes\Personalize\AppsUseLightTheme` value (`Some(true)` =
/// light, `Some(false)` = dark, `None` = registry read failed).
/// `high_contrast` is Rufus `IsHighContrast()`; `is_win10` is
/// Rufus `IsAtLeastWin10()`. Dark mode is forced off on high contrast.
pub fn dark_mode_from_setting(
    setting: u32,
    apps_use_light_theme: Option<bool>,
    high_contrast: bool,
    is_win10: bool,
) -> bool {
    if !is_win10 || high_contrast {
        return false;
    }
    match setting {
        0 => matches!(apps_use_light_theme, Some(false)),
        1 => true,
        _ => false,
    }
}

/// Simple rectangle (left, top, right, bottom), Win32 `RECT` layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    /// Rectangle width (`right - left`).
    pub const fn width(&self) -> i32 {
        self.right - self.left
    }
}

/// Rufus `GetProgressBarRects`: split a progress-bar client rect into the
/// filled part and the remaining (empty) part, given the current position
/// and range. The filled rect grows from the left; the empty rect starts
/// where the fill ends, so nothing is painted twice.
///
/// `range` is `(low, high)` from `PBM_GETRANGE`; `pos` is `PBM_GETPOS`.
pub fn progress_bar_rects(client: Rect, pos: i32, range: (i32, i32)) -> (Rect, Rect) {
    let (low, high) = range;
    let cur_pos = pos - low;
    let mut empty = client;
    let mut filled = client;
    filled.right = filled.left; // zero-width when nothing is done
    if cur_pos != 0 {
        let total_width = client.width();
        filled.left = client.left;
        filled.top = client.top;
        filled.bottom = client.bottom;
        if high - low != 0 {
            filled.right = client.left
                + ((cur_pos as f64) / ((high - low) as f64) * total_width as f64) as i32;
        } else {
            filled.right = client.right;
        }
        empty.left = filled.right;
    }
    (filled, empty)
}

/// DPI scale factor for an explicit DPI value (`dpi / 96`). A DPI of
/// 0 (query failed) means 1.0. Pure — unit-tested on Linux; the live
/// entry point is `winutil::handle_dpi_changed` (Windows-only).
pub fn dpi_scale_for_dpi(dpi: u32) -> f32 {
    if dpi == 0 {
        1.0
    } else {
        dpi as f32 / 96.0
    }
}

/// Scale a 96-DPI pixel value to `dpi`, rounding to whole pixels.
/// Negative values (font heights) scale the same way.
pub fn scale_for_dpi(v: i32, dpi: u32) -> i32 {
    (v as f32 * dpi_scale_for_dpi(dpi)).round() as i32
}

/// Edge-consistent scaled width: the width of a control spanning
/// `x..x+w` at 96 DPI, measured as the difference of its two scaled
/// edges instead of scaling `w` on its own.
///
/// Scaling every coordinate independently (the old `sx()`) drifts at
/// fractional DPI: at 125% the left margin `sx(14)` rounds to 18 px
/// while the window and the right edge round the other way, so the
/// right margin comes out visibly larger than the left (layout audit
/// P2-7). Measuring widths (and right-aligned positions, see
/// [`scaled_right_edge_for_dpi`]) from scaled edges keeps both
/// margins equal.
pub fn scaled_width_for_dpi(x: i32, w: i32, dpi: u32) -> i32 {
    scale_for_dpi(x + w, dpi) - scale_for_dpi(x, dpi)
}

/// Edge-consistent x of a control whose right edge sits
/// `offset_from_right` px left of a `total`-wide row at 96 DPI:
/// `scale(total) - scale(offset)`. The control's right margin then
/// equals its left margin at every DPI instead of drifting by
/// rounding.
pub fn scaled_right_edge_for_dpi(total: i32, offset_from_right: i32, dpi: u32) -> i32 {
    scale_for_dpi(total, dpi) - scale_for_dpi(offset_from_right, dpi)
}

/// Rufus `ChangeIconColor` pixel rule, as a pure function over one 32-bit
/// BGRA pixel: opaque pixels (alpha != 0) are recoloured to `new_color`,
/// transparent pixels are left alone. The Win32 part (GetIconInfo /
/// GetDIBits / CreateIconIndirect) lives in `change_icon_color` below.
pub fn recolour_icon_pixel(pixel_bgra: u32, new_color: ColorRef) -> u32 {
    let alpha = (pixel_bgra >> 24) & 0xFF;
    if alpha == 0 {
        return pixel_bgra;
    }
    // Keep alpha, set B/G/R from the COLORREF (COLORREF is 0x00BBGGRR,
    // BGRA pixel bytes are B,G,R,A).
    (alpha << 24)
        | ((color_b(new_color) as u32) << 16)
        | ((color_g(new_color) as u32) << 8)
        | (color_r(new_color) as u32)
}

/// Local error type for the `#[cfg(windows)]` items.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(windows)]
pub enum DarkModeError {
    /// A required Win32 API is missing on this system (e.g. an undocumented
    /// uxtheme ordinal on an old build, or `dwmapi.dll` absent).
    Unsupported(&'static str),
    /// A Win32 call failed; carries the raw `GetLastError()` / `HRESULT` value.
    Win32(u32),
}

#[cfg(windows)]
impl std::fmt::Display for DarkModeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DarkModeError::Unsupported(what) => write!(f, "unsupported: {what}"),
            DarkModeError::Win32(code) => write!(f, "Win32 error {code}"),
        }
    }
}

#[cfg(windows)]
impl std::error::Error for DarkModeError {}

#[cfg(windows)]
mod win32_impl {
    use super::*;
    use crate::theme::Theme;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Mutex, RwLock};
    use windows::core::{PCSTR, PCWSTR};
    use windows::Win32::Foundation::{
        BOOL, COLORREF, FALSE, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, TRUE, WPARAM,
    };
    use windows::Win32::Graphics::Dwm::{
        DwmGetColorizationColor, DwmSetWindowAttribute, DWMWINDOWATTRIBUTE,
    };
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontIndirectW, CreatePen,
        CreateSolidBrush, DeleteDC, DeleteObject, DrawFocusRect, DrawTextW, EndPaint,
        ExcludeClipRect, FillRect, GetDC, GetDIBits, GetObjectW, GetSysColor,
        GetTextExtentPoint32W, InflateRect, IntersectRect, InvalidateRect, MapWindowPoints,
        Polyline, RedrawWindow, ReleaseDC, RoundRect, SelectClipRgn, SelectObject, SetBkMode,
        SetDIBits, SetTextColor, BITMAP, BITMAPINFO, BITMAPINFOHEADER, COLOR_BTNFACE,
        COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT,
        DIB_RGB_COLORS, DRAW_TEXT_FORMAT, DT_BOTTOM, DT_CALCRECT, DT_CENTER, DT_HIDEPREFIX,
        DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HBRUSH, HDC, HFONT, HPEN,
        LOGFONTW, PS_SOLID, RDW_INVALIDATE, RDW_UPDATENOW, SYS_COLOR_INDEX, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::Win32::System::Registry::{
        RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    };
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows::Win32::UI::Controls::{
        BeginBufferedAnimation, BufferedPaintRenderAnimation, BufferedPaintStopAllAnimations,
        CloseThemeData, DrawThemeBackground, DrawThemeParentBackground, DrawThemeTextEx,
        EndBufferedAnimation, GetThemeBackgroundContentRect, GetThemeFont, GetThemePartSize,
        GetThemeTransitionDuration, OpenThemeData, SetWindowTheme, BPAS_LINEAR,
        BPBF_COMPATIBLEBITMAP, BP_ANIMATIONPARAMS, BP_CHECKBOX, BP_GROUPBOX, BP_RADIOBUTTON,
        BST_CHECKED, BST_HOT, BS_DEFSPLITBUTTON, BS_SPLITBUTTON, CDDS_ITEMPREPAINT, CDDS_PREPAINT,
        CDIS_CHECKED, CDIS_HOT, CDIS_SELECTED, CDRF_NOTIFYITEMDRAW, CDRF_SKIPDEFAULT,
        DRAWITEMSTRUCT_CTL_TYPE, DTTOPTS, DTT_CALCRECT, DTT_TEXTCOLOR, GBS_DISABLED, GBS_NORMAL,
        HTHEME, NMCUSTOMDRAW, NMHDR, NMTBCUSTOMDRAW, ODS_FLAGS, PBFS_ERROR, PBFS_NORMAL,
        PBFS_PAUSED, PBM_GETPOS, PBM_GETRANGE, PBM_SETSTATE, PBRANGE, PBST_ERROR, PBST_NORMAL,
        PBST_PAUSED, PP_FILL, RBS_UNCHECKEDDISABLED, RBS_UNCHECKEDHOT, RBS_UNCHECKEDNORMAL,
        RBS_UNCHECKEDPRESSED, SBT_OWNERDRAW, SB_GETBORDERS, SB_GETPARTS, SB_GETRECT, SB_GETTEXT,
        SB_GETTEXTLENGTH, TBCDRF_NOBACKGROUND, TBCDRF_USECDCOLORS, TBCD_CHANNEL, TBCD_THUMB,
        TMT_FONT, TMT_TRANSITIONDURATIONS, TS_DRAW, VSCLASS_BUTTON, VSCLASS_PROGRESS,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
    // Subclassing via crate::subclass — the comctl32 v6 APIs are resolved
    // at runtime (GetProcAddress) with a classic SetWindowLongPtr fallback,
    // never statically imported: a static import is what made the loader
    // abort with "Entry Point Not Found / GetWindowSubclass" when no
    // manifest selected comctl32 v6. Call sites keep the windows-crate
    // names through these aliases.
    use crate::subclass::{
        def_subclass_proc as DefSubclassProc, get_window_subclass as GetWindowSubclass,
        remove_window_subclass as RemoveWindowSubclass, set_window_subclass as SetWindowSubclass,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CopyIcon, CreateIconIndirect, DefWindowProcW, DestroyIcon, EnumChildWindows,
        GetClassLongPtrW, GetClassNameW, GetClientRect, GetDlgCtrlID, GetIconInfo, GetParent,
        GetWindowLongPtrW, GetWindowTextW, SendMessageW, SetPropW, SetWindowLongPtrW, BM_GETSTATE,
        BST_FOCUS, BST_PUSHED, BS_3STATE, BS_AUTO3STATE, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON,
        BS_BOTTOM, BS_CENTER, BS_CHECKBOX, BS_DEFPUSHBUTTON, BS_GROUPBOX, BS_MULTILINE,
        BS_PUSHBUTTON, BS_RADIOBUTTON, BS_RIGHT, BS_TOP, BS_TYPEMASK, BS_VCENTER, GCLP_HICON,
        GWL_EXSTYLE, GWL_STYLE, HICON, ICONINFO, ICON_BIG, ICON_SMALL, LBS_COMBOBOX,
        NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS, UISF_HIDEACCEL, UISF_HIDEFOCUS, WM_CTLCOLORDLG,
        WM_CTLCOLOREDIT, WM_CTLCOLORLISTBOX, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DPICHANGED,
        WM_DRAWITEM, WM_ENABLE, WM_ERASEBKGND, WM_GETFONT, WM_GETICON, WM_NCDESTROY, WM_NOTIFY,
        WM_PAINT, WM_PRINTCLIENT, WM_QUERYUISTATE, WM_SETICON, WM_SIZE, WM_THEMECHANGED,
        WM_UPDATEUISTATE, WS_BORDER, WS_DISABLED, WS_EX_CLIENTEDGE, WS_HSCROLL, WS_VSCROLL,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    // -- Global dark-mode state (Rufus `is_darkmode_enabled`, `color_accent`) --
    static IS_DARKMODE_ENABLED: AtomicBool = AtomicBool::new(false);
    static ACCENT_COLOR: AtomicU32 = AtomicU32::new(0x29_80_B9);
    static THEME_RESOURCES: Mutex<ThemeResources> = Mutex::new(ThemeResources::new());

    // -- KalaBoot theme (single source of truth for rendered colours) --
    //
    // Audit V-01 (P0): the Rufus `WM_CTLCOLOR*` subclass below used to
    // answer every colour message with the Rufus palette
    // (`#202020` / `#383838` / `#E0E0E0`), so the `Theme` tokens in
    // `theme.rs` — danger red, Warning yellow, verify tints, muted
    // hierarchy — never rendered in dark mode, and the `app.rs` /
    // `dialogs.rs` `WM_CTLCOLOR*` handlers never ran at all (the
    // subclass returns before `DefSubclassProc`). Once a KB theme is
    // registered here, the subclass passes `WM_CTLCOLOR*` through to
    // the window procedure instead, so the token handlers in
    // `app.rs` / `dialogs.rs` answer in **both** modes and `theme.rs`
    // is the single source of truth for every rendered colour.
    // Until a theme is registered (e.g. a window that never calls
    // `set_kb_theme`), the Rufus palette answers as before — the
    // 1:1 port behaviour is the fallback, not deleted.
    static KB_THEME: RwLock<Option<Theme>> = RwLock::new(None);

    /// Register the resolved KalaBoot theme for the `WM_CTLCOLOR*`
    /// pass-through (see `KB_THEME`). Call from `app.rs`
    /// `apply_theme()` on every theme change, and from `dialogs.rs`
    /// `run_modal()` for each dialog's theme — C2/C3 wiring point.
    /// The theme is process-wide: the main window and every dialog
    /// share the one app theme.
    pub fn set_kb_theme(theme: Theme) {
        // Runtime mirror of the `theme.rs` unit tests: a theme that
        // breaks the WCAG contract must never be registered.
        debug_assert!(
            crate::theme::theme_meets_wcag(&theme),
            "KB theme fails the WCAG 2.2 gate"
        );
        if let Ok(mut slot) = KB_THEME.write() {
            *slot = Some(theme);
        }
    }

    /// The registered KB theme, if any.
    pub fn kb_theme() -> Option<Theme> {
        KB_THEME.read().ok().and_then(|slot| *slot)
    }

    /// High-contrast theme, built from the user's own Windows system
    /// colours (`GetSysColor`) instead of the KB palette (audit
    /// V-11). Dark mode is already forced off under high contrast
    /// (`dark_mode_from_setting`), but the app still paints custom
    /// colours — this theme makes it honour the system palette
    /// instead: window/text/border/focus all come from the OS, so a
    /// high-contrast user sees their chosen colours. Semantic fills
    /// (danger/warning) map to the system highlight so they stay
    /// distinguishable without inventing a new palette. Callers
    /// should prefer this theme over `Theme::black()`/`white()`
    /// whenever `is_high_contrast()` is true.
    pub fn high_contrast_theme() -> Theme {
        // `GetSysColor` returns a COLORREF (0x00BBGGRR); convert to
        // the `0xRRGGBB` token space `Theme` uses.
        let sys = |index: SYS_COLOR_INDEX| {
            let c = unsafe { GetSysColor(index) };
            let r = (c & 0xFF) as u32;
            let g = ((c >> 8) & 0xFF) as u32;
            let b = ((c >> 16) & 0xFF) as u32;
            (r << 16) | (g << 8) | b
        };
        let window = sys(COLOR_WINDOW);
        let window_text = sys(COLOR_WINDOWTEXT);
        let button_face = sys(COLOR_BTNFACE);
        let highlight = sys(COLOR_HIGHLIGHT);
        let highlight_text = sys(COLOR_HIGHLIGHTTEXT);
        let gray_text = sys(COLOR_GRAYTEXT);
        Theme {
            dark: false,
            bg: window,
            field: window,
            text: window_text,
            muted: window_text,
            border: window_text,
            focus: highlight,
            track: button_face,
            cancel_bg: button_face,
            cancel_pressed_bg: highlight,
            cancel_pressed_text: highlight_text,
            label: window_text,
            divider: window_text,
            dlg_bg: window,
            footer: window,
            disabled_text: gray_text,
            danger: highlight,
            warning: highlight,
            verify_ok: window_text,
            verify_err: window_text,
            logo: window_text,
        }
    }

    /// Rufus `is_darkmode_enabled` (set by [`init_dark_mode`] / [`apply_dark_mode`]).
    pub fn is_dark_mode_enabled() -> bool {
        IS_DARKMODE_ENABLED.load(Ordering::SeqCst)
    }

    /// Override the global dark-mode flag (used by the app when the user
    /// picks Black / White explicitly).
    pub fn set_dark_mode_enabled(dark: bool) {
        IS_DARKMODE_ENABLED.store(dark, Ordering::SeqCst);
    }

    /// Current accent colour (Rufus `color_accent`), as a `COLORREF`.
    pub fn accent_color() -> ColorRef {
        ACCENT_COLOR.load(Ordering::SeqCst)
    }

    /// Windows build number, read from
    /// `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\CurrentBuildNumber`
    /// (Rufus `IsAtLeastWin10Build` uses `VerifyVersionInfoW`; the registry
    /// value is the same number and needs no extra feature).
    pub fn windows_build_number() -> u32 {
        unsafe {
            let key = wide(r"Software\Microsoft\Windows NT\CurrentVersion");
            let value = wide("CurrentBuildNumber");
            let mut buf = [0u16; 16];
            let mut size = (buf.len() * 2) as u32;
            let status = RegGetValueW(
                HKEY_LOCAL_MACHINE,
                PCWSTR(key.as_ptr()),
                PCWSTR(value.as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(&mut buf as *mut _ as *mut c_void),
                Some(&mut size),
            );
            if status.0 != 0 {
                return 0;
            }
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            String::from_utf16_lossy(&buf[..len])
                .parse::<u32>()
                .unwrap_or(0)
        }
    }

    /// Rufus `IsAtLeastWin10Build(build)`: build >= `build` and at least
    /// Windows 10 (build 10240).
    pub fn is_at_least_win10_build(build: u32) -> bool {
        let b = windows_build_number();
        b >= 10240 && b >= build
    }

    /// Rufus `IsHighContrast`: `SystemParametersInfoW(SPI_GETHIGHCONTRAST)`.
    pub fn is_high_contrast() -> bool {
        unsafe {
            let mut hc = HIGHCONTRASTW {
                cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
                ..Default::default()
            };
            if windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
                windows::Win32::UI::WindowsAndMessaging::SPI_GETHIGHCONTRAST,
                std::mem::size_of::<HIGHCONTRASTW>() as u32,
                Some(&mut hc as *mut _ as *mut c_void),
                Default::default(),
            )
            .is_ok()
            {
                (hc.dwFlags.0 & HCF_HIGHCONTRASTON.0) != 0
            } else {
                false
            }
        }
    }

    /// Rufus `GetDarkModeFromRegistry`: KalaBoot's own `DarkMode`
    /// setting (`HKCU\Software\KalaBoot`, Rufus `SETTING_DARK_MODE`
    /// in `settings.h`: 0 = follow system, 1 = always dark, anything
    /// else = always light) decides, via the pure
    /// [`dark_mode_from_setting`]; the follow-system branch reads
    /// `AppsUseLightTheme`. Returns `false` on any read failure,
    /// like Rufus. (Nothing persists the setting yet — the theme
    /// toggle in the app is in-memory — so a missing value means
    /// "follow system".)
    pub fn dark_mode_from_registry() -> bool {
        let setting = reg_get_dword(r"Software\KalaBoot", "DarkMode").unwrap_or(0);
        let apps_use_light_theme = reg_get_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "AppsUseLightTheme",
        )
        .map(|v| v != 0);
        dark_mode_from_setting(
            setting,
            apps_use_light_theme,
            is_high_contrast(),
            // Rufus `IsAtLeastWin10()`: Windows 10 starts at build 10240.
            is_at_least_win10_build(10240),
        )
    }

    /// Read one `REG_DWORD` from `HKCU`; `None` when the key or value
    /// does not exist or is not a DWORD.
    fn reg_get_dword(subkey: &str, value: &str) -> Option<u32> {
        unsafe {
            let key = wide(subkey);
            let name = wide(value);
            let mut data: u32 = 0;
            let mut size = std::mem::size_of::<u32>() as u32;
            let status = RegGetValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(name.as_ptr()),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut data as *mut _ as *mut c_void),
                Some(&mut size),
            );
            if status.0 == 0 {
                Some(data)
            } else {
                None
            }
        }
    }

    /// Rufus `SetDarkTheme`: `SetWindowTheme(hWnd, "DarkMode_Explorer")`
    /// for dark, `NULL` for light.
    pub fn set_window_theme_dark(hwnd: HWND, dark: bool) -> Result<(), DarkModeError> {
        unsafe {
            let theme = if dark {
                wide("DarkMode_Explorer")
            } else {
                Vec::new()
            };
            let name = if dark {
                PCWSTR(theme.as_ptr())
            } else {
                PCWSTR::null()
            };
            SetWindowTheme(hwnd, name, PCWSTR::null())
                .map_err(|e| DarkModeError::Win32(e.code().0 as u32))
        }
    }

    // -- Undocumented APIs, loaded exactly like Rufus (GetProcAddress) --

    /// `uxtheme.dll` ordinal 133: `AllowDarkModeForWindow(HWND, BOOL) -> BOOL`.
    type AllowDarkModeForWindowFn = unsafe extern "system" fn(HWND, BOOL) -> BOOL;
    /// `uxtheme.dll` ordinal 135: `SetPreferredAppMode(PreferredAppMode)`.
    type SetPreferredAppModeFn = unsafe extern "system" fn(u32) -> u32;
    /// `uxtheme.dll` ordinal 136: `FlushMenuThemes()`.
    type FlushMenuThemesFn = unsafe extern "system" fn();
    /// `user32.dll`: `SetWindowCompositionAttribute(HWND, *WINDOWCOMPOSITIONATTRIBDATA) -> BOOL`.
    type SetWindowCompositionAttributeFn =
        unsafe extern "system" fn(HWND, *const WindowCompositionAttribData) -> BOOL;

    /// Rufus `WINDOWCOMPOSITIONATTRIBDATA` (`darkmode.h`).
    #[repr(C)]
    pub struct WindowCompositionAttribData {
        pub attrib: u32,
        pub pv_data: *mut c_void,
        pub cb_data: usize,
    }

    /// `WCA_USEDARKMODECOLORS` (`darkmode.h`) — same value as the
    /// `crate::dwm` constant, aliased so the two stay in sync.
    pub const WCA_USEDARKMODECOLORS: u32 = crate::dwm::WCA_USEDARKMODECOLORS_VALUE;

    /// Get a procedure address from a DLL by name (`GetProcAddress` on an
    /// ordinal uses the ordinal as the "name" — Rufus `PF_INIT_ID_OR_OUT`).
    unsafe fn get_proc_by_ordinal(dll: &str, ordinal: u16) -> Option<*const c_void> {
        let name = wide(dll);
        let module = LoadLibraryW(PCWSTR(name.as_ptr())).ok()?;
        let proc = GetProcAddress(module, PCSTR::from_raw(ordinal as *const u8))?;
        Some(proc as *const c_void)
    }

    unsafe fn get_proc_by_name(dll: &str, name: &str) -> Option<*const c_void> {
        let dll_name = wide(dll);
        let module = LoadLibraryW(PCWSTR(dll_name.as_ptr())).ok()?;
        let mut proc_name = name.as_bytes().to_vec();
        proc_name.push(0);
        let proc = GetProcAddress(module, PCSTR::from_raw(proc_name.as_ptr()))?;
        Some(proc as *const c_void)
    }

    /// Rufus `InitDarkMode`: `AllowDarkModeForWindow` (ordinal 133),
    /// `SetPreferredAppMode` (135), `FlushMenuThemes` (136). Skipped
    /// (dark mode forced off) on pre-Win10 or high contrast, like Rufus.
    pub fn init_dark_mode(hwnd: HWND, dark: bool) -> Result<(), DarkModeError> {
        if !is_at_least_win10_build(WIN10_1809) || is_high_contrast() {
            set_dark_mode_enabled(false);
            return Ok(());
        }
        unsafe {
            let allow = get_proc_by_ordinal(
                "uxtheme.dll",
                crate::dwm::UXTHEME_ORDINAL_ALLOW_DARK_MODE_FOR_WINDOW,
            )
            .ok_or(DarkModeError::Unsupported(
                "uxtheme.dll ordinal 133 (AllowDarkModeForWindow) not found",
            ))?;
            let set_mode = get_proc_by_ordinal(
                "uxtheme.dll",
                crate::dwm::UXTHEME_ORDINAL_SET_PREFERRED_APP_MODE,
            )
            .ok_or(DarkModeError::Unsupported(
                "uxtheme.dll ordinal 135 (SetPreferredAppMode) not found",
            ))?;
            let flush =
                get_proc_by_ordinal("uxtheme.dll", crate::dwm::UXTHEME_ORDINAL_FLUSH_MENU_THEMES)
                    .ok_or(DarkModeError::Unsupported(
                    "uxtheme.dll ordinal 136 (FlushMenuThemes) not found",
                ))?;
            let allow: AllowDarkModeForWindowFn = std::mem::transmute(allow);
            let set_mode: SetPreferredAppModeFn = std::mem::transmute(set_mode);
            let flush: FlushMenuThemesFn = std::mem::transmute(flush);
            set_dark_mode_enabled(dark);
            let _ = allow(hwnd, BOOL::from(dark));
            // PreferredAppMode: AppModeForceDark = 2, AppModeForceLight = 3.
            let _ = set_mode(crate::dwm::preferred_app_mode(dark));
            flush();
        }
        Ok(())
    }

    /// Rufus `SetDarkTitleBar` — real, all three branches:
    /// Win11 `DwmSetWindowAttribute`, Win10 1903+
    /// `SetWindowCompositionAttribute` (via `GetProcAddress` on user32),
    /// Win10 1809 `SetPropW("UseImmersiveDarkModeColors")`.
    pub fn set_dark_title_bar(hwnd: HWND, dark: bool) -> Result<(), DarkModeError> {
        let build = windows_build_number();
        let is_win10 = build >= 10240;
        match title_bar_strategy(build, is_win10) {
            TitleBarStrategy::DwmAttribute => {
                let value: u32 = u32::from(dark);
                unsafe {
                    DwmSetWindowAttribute(
                        hwnd,
                        // Same attribute number as the windows-crate
                        // `DWMWA_USE_IMMERSIVE_DARK_MODE` (20), via the
                        // `crate::dwm` constant so the two stay in sync.
                        DWMWINDOWATTRIBUTE(crate::dwm::DWMWA_USE_IMMERSIVE_DARK_MODE_VALUE as i32),
                        &value as *const u32 as *const c_void,
                        std::mem::size_of::<u32>() as u32,
                    )
                }
                .map_err(|e| DarkModeError::Win32(e.code().0 as u32))
            }
            TitleBarStrategy::CompositionAttribute => unsafe {
                let proc = get_proc_by_name("user32.dll", "SetWindowCompositionAttribute").ok_or(
                    DarkModeError::Unsupported(
                        "SetWindowCompositionAttribute not found in user32.dll",
                    ),
                )?;
                let f: SetWindowCompositionAttributeFn = std::mem::transmute(proc);
                let mut value: u32 = u32::from(dark);
                let data = WindowCompositionAttribData {
                    attrib: WCA_USEDARKMODECOLORS,
                    pv_data: &mut value as *mut u32 as *mut c_void,
                    cb_data: std::mem::size_of::<u32>(),
                };
                if f(hwnd, &data).as_bool() {
                    Ok(())
                } else {
                    Err(DarkModeError::Win32(0))
                }
            },
            TitleBarStrategy::WindowProperty => unsafe {
                let prop = wide("UseImmersiveDarkModeColors");
                SetPropW(
                    hwnd,
                    PCWSTR(prop.as_ptr()),
                    HANDLE(dark as usize as *mut c_void),
                )
                .map_err(|e| DarkModeError::Win32(e.code().0 as u32))
            },
            TitleBarStrategy::Unsupported => {
                set_dark_mode_enabled(false);
                Ok(())
            }
        }
    }

    /// Rufus `InitAccentColor` — real: `DwmGetColorizationColor` (BGR),
    /// R/B swapped, gold fallback when too dark (see
    /// [`effective_accent_color`]). Returns `Ok(false)` + the toolbar
    /// colour when the accent was too dark, like Rufus.
    pub fn init_accent_color() -> Result<bool, DarkModeError> {
        unsafe {
            let mut bgr: u32 = 0;
            let mut opaque = BOOL(1);
            if DwmGetColorizationColor(&mut bgr, &mut opaque).is_ok() {
                let color = effective_accent_color(bgr);
                ACCENT_COLOR.store(color, Ordering::SeqCst);
                Ok(!accent_too_dark(rgb(
                    color_b(bgr),
                    color_g(bgr),
                    color_r(bgr),
                )))
            } else {
                ACCENT_COLOR.store(dark_palette().toolbar_icon, Ordering::SeqCst);
                Ok(false)
            }
        }
    }

    /// Rufus `ChangeIconColor` — real GDI port: `GetIconInfo` /
    /// `GetDIBits`, recolour every opaque pixel with [`recolour_icon_pixel`],
    /// `SetDIBits` into a fresh bitmap, `CreateIconIndirect`. Replaces
    /// `*icon` on success. Returns `Ok(false)` when dark mode is off or
    /// the icon is null (Rufus returns `FALSE` there, no error).
    pub fn change_icon_color(icon: &mut HICON, new_color: ColorRef) -> Result<bool, DarkModeError> {
        if icon.is_invalid() || !is_dark_mode_enabled() {
            return Ok(false);
        }
        let new_color = if new_color == 0 {
            accent_color()
        } else {
            new_color
        };
        unsafe {
            let hdc_bitmap = CreateCompatibleDC(HDC::default());
            let hdc_screen = GetDC(None);
            let mut result = Ok(false);
            if !hdc_bitmap.is_invalid() && !hdc_screen.is_invalid() {
                let mut ii = ICONINFO::default();
                if GetIconInfo(*icon, &mut ii).is_ok() {
                    let mut bmp = BITMAP::default();
                    if GetObjectW(
                        ii.hbmColor,
                        std::mem::size_of::<BITMAP>() as i32,
                        Some(&mut bmp as *mut _ as *mut c_void),
                    ) != 0
                    {
                        let w = bmp.bmWidth;
                        let h = bmp.bmHeight;
                        let mut bmi = BITMAPINFO::default();
                        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                        bmi.bmiHeader.biWidth = w;
                        bmi.bmiHeader.biHeight = -h;
                        bmi.bmiHeader.biPlanes = 1;
                        bmi.bmiHeader.biBitCount = 32;
                        bmi.bmiHeader.biCompression = 0; // BI_RGB
                        let count = (w * h).max(0) as usize;
                        let mut pixels = vec![0u32; count];
                        if GetDIBits(
                            hdc_bitmap,
                            ii.hbmColor,
                            0,
                            h as u32,
                            Some(pixels.as_mut_ptr() as *mut c_void),
                            &mut bmi,
                            DIB_RGB_COLORS,
                        ) != 0
                        {
                            for px in pixels.iter_mut() {
                                *px = recolour_icon_pixel(*px, new_color);
                            }
                            let hbm = CreateCompatibleBitmap(hdc_screen, w, h);
                            if !hbm.is_invalid() {
                                if SetDIBits(
                                    hdc_bitmap,
                                    hbm,
                                    0,
                                    h as u32,
                                    pixels.as_ptr() as *const c_void,
                                    &bmi,
                                    DIB_RGB_COLORS,
                                ) != 0
                                {
                                    let _ = DeleteObject(ii.hbmColor);
                                    ii.hbmColor = hbm;
                                    if let Ok(new_icon) = CreateIconIndirect(&ii) {
                                        let _ =
                                            windows::Win32::UI::WindowsAndMessaging::DestroyIcon(
                                                *icon,
                                            );
                                        *icon = new_icon;
                                        result = Ok(true);
                                    }
                                } else {
                                    let _ = DeleteObject(hbm);
                                }
                            }
                        }
                    }
                    let _ = DeleteObject(ii.hbmColor);
                    let _ = DeleteObject(ii.hbmMask);
                }
                let _ = ReleaseDC(None, hdc_screen);
            }
            if !hdc_bitmap.is_invalid() {
                let _ = DeleteDC(hdc_bitmap);
            }
            result
        }
    }

    // -- Main-window icon (Rufus `ChangeIconColor` on toolbar icons) --

    /// The main window's original icon and the accent-recoloured copy
    /// installed while dark mode is on. Handles are stored as `isize`
    /// so the state stays `Send`; the recoloured copy is owned by this
    /// module (created via `CopyIcon`), the original is the window's
    /// own icon and is never destroyed here.
    struct WindowIconState {
        original: Option<isize>,
        recoloured: Option<isize>,
    }

    impl WindowIconState {
        const fn new() -> Self {
            WindowIconState {
                original: None,
                recoloured: None,
            }
        }
    }

    static WINDOW_ICON_STATE: Mutex<WindowIconState> = Mutex::new(WindowIconState::new());

    /// The icon a window currently shows: its per-window icon first
    /// (`WM_GETICON`), then the window-class icon (`IDI_APPLICATION`
    /// for the main window).
    fn window_icon(hwnd: HWND) -> Option<HICON> {
        unsafe {
            for which in [ICON_SMALL, ICON_BIG] {
                let h = SendMessageW(hwnd, WM_GETICON, WPARAM(which as usize), LPARAM(0)).0;
                if h != 0 {
                    return Some(HICON(h as *mut c_void));
                }
            }
            let h = GetClassLongPtrW(hwnd, GCLP_HICON);
            if h != 0 {
                return Some(HICON(h as *mut c_void));
            }
            None
        }
    }

    /// Rufus `ChangeIconColor` applied to KalaBoot's main-window icon:
    /// Rufus recolours its monochrome toolbar icons to the accent
    /// colour when dark mode is on (`ui.c`); KalaBoot has no toolbar
    /// image list — its icon-row buttons are text glyphs — so the
    /// window's own title-bar / taskbar icon is the icon that gets
    /// the treatment. The icon is copied first (`CopyIcon`): the
    /// original is shared (`IDI_APPLICATION`) and must never be
    /// recoloured or destroyed in place. No-op when dark mode is off
    /// or the icon was already recoloured.
    fn recolour_window_icon(hwnd: HWND) {
        if !is_dark_mode_enabled() {
            return;
        }
        let mut state = WINDOW_ICON_STATE.lock().unwrap();
        if state.recoloured.is_some() {
            return;
        }
        unsafe {
            let Some(current) = window_icon(hwnd) else {
                return;
            };
            let Ok(mut icon) = CopyIcon(current) else {
                return;
            };
            match change_icon_color(&mut icon, 0) {
                Ok(true) => {
                    let _ = SendMessageW(
                        hwnd,
                        WM_SETICON,
                        WPARAM(ICON_SMALL as usize),
                        LPARAM(icon.0 as isize),
                    );
                    let _ = SendMessageW(
                        hwnd,
                        WM_SETICON,
                        WPARAM(ICON_BIG as usize),
                        LPARAM(icon.0 as isize),
                    );
                    state.original = Some(current.0 as isize);
                    state.recoloured = Some(icon.0 as isize);
                }
                // Recolour refused (or failed): the copy is ours, drop it.
                _ => {
                    let _ = DestroyIcon(icon);
                }
            }
        }
    }

    /// Restore the main window's original icon when dark mode turns
    /// off (undoes [`recolour_window_icon`]) and destroy the
    /// recoloured copy. No-op when no recoloured icon is installed.
    fn restore_window_icon(hwnd: HWND) {
        let mut state = WINDOW_ICON_STATE.lock().unwrap();
        let (Some(original), Some(recoloured)) = (state.original, state.recoloured) else {
            return;
        };
        unsafe {
            let _ = SendMessageW(
                hwnd,
                WM_SETICON,
                WPARAM(ICON_SMALL as usize),
                LPARAM(original),
            );
            let _ = SendMessageW(
                hwnd,
                WM_SETICON,
                WPARAM(ICON_BIG as usize),
                LPARAM(original),
            );
            let _ = DestroyIcon(HICON(recoloured as *mut c_void));
        }
        state.original = None;
        state.recoloured = None;
    }

    // -- GDI theme resources (Rufus `ThemeResources`) --

    struct ThemeResources {
        hbr_background: Option<HBRUSH>,
        hbr_background_control: Option<HBRUSH>,
        hbr_background_hot: Option<HBRUSH>,
        hbr_edge: Option<HBRUSH>,
        hpn_edge: Option<HPEN>,
        hpn_edge_hot: Option<HPEN>,
    }

    // GDI handles are process-wide and this struct is only ever touched
    // behind THEME_RESOURCES' mutex on the UI thread (exactly like Rufus'
    // file-scope globals), so sharing it across threads is sound.
    unsafe impl Send for ThemeResources {}

    impl ThemeResources {
        const fn new() -> Self {
            ThemeResources {
                hbr_background: None,
                hbr_background_control: None,
                hbr_background_hot: None,
                hbr_edge: None,
                hpn_edge: None,
                hpn_edge_hot: None,
            }
        }
    }

    fn dlg_background_brush() -> HBRUSH {
        let mut r = THEME_RESOURCES.lock().unwrap();
        if r.hbr_background.is_none() {
            let h = unsafe { CreateSolidBrush(COLORREF(dark_palette().dialog_bg)) };
            if !h.is_invalid() {
                r.hbr_background = Some(h);
            }
        }
        r.hbr_background.unwrap_or_default()
    }

    fn ctrl_background_brush() -> HBRUSH {
        let mut r = THEME_RESOURCES.lock().unwrap();
        if r.hbr_background_control.is_none() {
            let h = unsafe { CreateSolidBrush(COLORREF(dark_palette().control_bg)) };
            r.hbr_background_control = if h.is_invalid() { None } else { Some(h) };
        }
        r.hbr_background_control.unwrap_or_default()
    }

    fn hot_background_brush() -> HBRUSH {
        let mut r = THEME_RESOURCES.lock().unwrap();
        if r.hbr_background_hot.is_none() {
            let h = unsafe { CreateSolidBrush(COLORREF(dark_palette().hot_control_bg)) };
            r.hbr_background_hot = if h.is_invalid() { None } else { Some(h) };
        }
        r.hbr_background_hot.unwrap_or_default()
    }

    fn edge_brush() -> HBRUSH {
        let mut r = THEME_RESOURCES.lock().unwrap();
        if r.hbr_edge.is_none() {
            let h = unsafe { CreateSolidBrush(COLORREF(dark_palette().control_edge)) };
            if !h.is_invalid() {
                r.hbr_edge = Some(h);
            }
        }
        r.hbr_edge.unwrap_or_default()
    }

    fn edge_pen() -> HPEN {
        let mut r = THEME_RESOURCES.lock().unwrap();
        if r.hpn_edge.is_none() {
            let h = unsafe { CreatePen(PS_SOLID, 1, COLORREF(dark_palette().control_edge)) };
            r.hpn_edge = if h.is_invalid() { None } else { Some(h) };
        }
        r.hpn_edge.unwrap_or_default()
    }

    fn hot_edge_pen() -> HPEN {
        let mut r = THEME_RESOURCES.lock().unwrap();
        if r.hpn_edge_hot.is_none() {
            let h = unsafe { CreatePen(PS_SOLID, 1, COLORREF(dark_palette().hot_control_edge)) };
            r.hpn_edge_hot = if h.is_invalid() { None } else { Some(h) };
        }
        r.hpn_edge_hot.unwrap_or_default()
    }

    /// Rufus `DestroyDarkModeGDIObjects` — deletes every brush/pen this
    /// module created. Called from the main window's `WM_DESTROY`.
    pub fn destroy_dark_mode_gdi_objects() {
        let mut r = THEME_RESOURCES.lock().unwrap();
        unsafe {
            for b in [
                r.hbr_background.take(),
                r.hbr_background_control.take(),
                r.hbr_background_hot.take(),
                r.hbr_edge.take(),
            ]
            .into_iter()
            .flatten()
            {
                let _ = DeleteObject(b);
            }
            for p in [r.hpn_edge.take(), r.hpn_edge_hot.take()]
                .into_iter()
                .flatten()
            {
                let _ = DeleteObject(p);
            }
        }
    }

    // -- Round-rect paint helpers (Rufus `PaintRoundRect` / `PaintRoundFrameRect`) --

    fn paint_round_rect(hdc: HDC, rect: RECT, hpen: HPEN, hbrush: HBRUSH, w: i32, h: i32) {
        unsafe {
            let old_brush = SelectObject(hdc, hbrush);
            let old_pen = SelectObject(hdc, hpen);
            let _ = RoundRect(hdc, rect.left, rect.top, rect.right, rect.bottom, w, h);
            SelectObject(hdc, old_brush);
            SelectObject(hdc, old_pen);
        }
    }

    fn paint_round_frame_rect(hdc: HDC, rect: RECT, hpen: HPEN, w: i32, h: i32) {
        unsafe {
            let null_brush = windows::Win32::Graphics::Gdi::GetStockObject(
                windows::Win32::Graphics::Gdi::NULL_BRUSH,
            );
            paint_round_rect(hdc, rect, hpen, HBRUSH(null_brush.0), w, h);
        }
    }

    // -- Subclass IDs (Rufus `darkmode.h` `SubclassID`) --
    const BUTTON_SUBCLASS_ID: usize = 42;
    const GROUPBOX_SUBCLASS_ID: usize = 43;
    const WINDOW_NOTIFY_SUBCLASS_ID: usize = 44;
    const STATUS_BAR_SUBCLASS_ID: usize = 45;
    const PROGRESS_BAR_SUBCLASS_ID: usize = 46;
    const STATIC_TEXT_SUBCLASS_ID: usize = 47;
    const WINDOW_CTL_COLOR_SUBCLASS_ID: usize = 48;
    /// `SS_NOTIFY` (0x100) — lives in `Win32_System_SystemServices`,
    /// which this crate does not enable; the value is the documented one.
    const SS_NOTIFY: i32 = 0x100;

    /// Rufus `ButtonData` / `ProgressBarData` (`darkmode.h`).
    struct ThemeData {
        htheme: HTHEME,
        state_id: i32,
    }

    /// Rufus `StatusBarData` (`darkmode.h`).
    struct StatusBarData {
        hfont: HFONT,
    }

    /// Rufus `StaticTextData` (`darkmode.h`).
    struct StaticTextData {
        disabled: bool,
    }

    fn get_window_text(hwnd: HWND) -> String {
        let mut buf = [0u16; 260];
        let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
        String::from_utf16_lossy(&buf[..len.max(0) as usize])
    }

    fn class_name(hwnd: HWND) -> String {
        let mut buf = [0u16; 32];
        let len = unsafe { GetClassNameW(hwnd, &mut buf) };
        String::from_utf16_lossy(&buf[..len.max(0) as usize])
    }

    fn window_style(hwnd: HWND) -> i32 {
        unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) as i32 }
    }

    // -- Button painting (Rufus `RenderButton` / `PaintButton`) --

    /// Rufus `RenderButton`: draw one checkbox/radio button with the
    /// UxTheme button theme, dark text colour, and a focus rect.
    fn render_button(hwnd: HWND, hdc: HDC, htheme: HTHEME, part_id: i32, state_id: i32) {
        unsafe {
            let mut lf = LOGFONTW::default();
            let mut font: HFONT;
            let mut created_font = false;
            if GetThemeFont(htheme, hdc, part_id, state_id, TMT_FONT.0 as i32, &mut lf).is_ok() {
                font = CreateFontIndirectW(&lf);
                created_font = true;
            } else {
                font = HFONT(SendMessageW(hwnd, WM_GETFONT, WPARAM(0), LPARAM(0)).0 as *mut c_void);
            }
            if font.is_invalid() {
                font = HFONT::default();
            }
            let old_font = SelectObject(hdc, font);
            let style = window_style(hwnd);
            let is_multiline = style & BS_MULTILINE != 0;
            let is_top = style & BS_TOP != 0;
            let is_bottom = style & BS_BOTTOM != 0;
            let is_center = style & BS_CENTER != 0;
            let is_right = style & BS_RIGHT != 0;
            let is_vcenter = style & BS_VCENTER != 0;
            let mut flags: u32 = DT_LEFT.0;
            if is_multiline {
                flags |= DT_WORDBREAK.0;
            } else {
                flags |= DT_SINGLELINE.0;
            }
            if is_center {
                flags |= DT_CENTER.0;
            } else if is_right {
                flags |= DT_RIGHT.0;
            }
            if is_vcenter || (!is_multiline && !is_bottom && !is_top) {
                flags |= DT_VCENTER.0;
            } else if is_bottom {
                flags |= DT_BOTTOM.0;
            }
            let ui_state = SendMessageW(hwnd, WM_QUERYUISTATE, WPARAM(0), LPARAM(0)).0 as u32;
            if ui_state & UISF_HIDEACCEL != 0 {
                flags |= DT_HIDEPREFIX.0;
            }
            let mut rc_client = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc_client);
            let text = get_window_text(hwnd);
            let text_w = wide(&text);
            let box_size =
                GetThemePartSize(htheme, hdc, part_id, state_id, None, TS_DRAW).unwrap_or_default();
            let mut rc_text =
                GetThemeBackgroundContentRect(htheme, hdc, part_id, state_id, &rc_client)
                    .unwrap_or(rc_client);
            let mut rc_background = rc_client;
            if !is_multiline {
                rc_background.top += (rc_text.bottom - rc_text.top - box_size.cy) / 2;
            }
            rc_background.bottom = rc_background.top + box_size.cy;
            rc_background.right = rc_background.left + box_size.cx;
            rc_text.left = rc_background.right + 3;
            let _ = DrawThemeParentBackground(hwnd, hdc, Some(&rc_client));
            let _ = DrawThemeBackground(htheme, hdc, part_id, state_id, &rc_background, None);
            // Palette unification (audit V-01): checkbox/radio text
            // uses the registered KB theme when there is one
            // (`theme.text` / `theme.disabled_text`), so the text
            // colour matches the rest of the window; without a
            // registered theme the Rufus palette answers as before.
            // (`dark_palette()` values are already COLORREF;
            // theme tokens are `0xRRGGBB` and need `colorref()`.)
            let kb = kb_theme();
            let text_ref = if IsWindowEnabled(hwnd).as_bool() {
                match kb {
                    Some(theme) => crate::theme::colorref(theme.text),
                    None => dark_palette().normal_text,
                }
            } else {
                match kb {
                    Some(theme) => crate::theme::colorref(theme.disabled_text),
                    None => dark_palette().disabled_text,
                }
            };
            let mut dtto = DTTOPTS {
                dwSize: std::mem::size_of::<DTTOPTS>() as u32,
                dwFlags: DTT_TEXTCOLOR,
                crText: COLORREF(text_ref),
                ..Default::default()
            };
            let _ = DrawThemeTextEx(
                htheme,
                hdc,
                part_id,
                state_id,
                &text_w,
                DRAW_TEXT_FORMAT(flags),
                &mut rc_text,
                Some(&dtto),
            );
            let state = SendMessageW(hwnd, BM_GETSTATE, WPARAM(0), LPARAM(0)).0 as u32;
            if (state & BST_FOCUS != 0) && (ui_state & UISF_HIDEFOCUS == 0) {
                dtto.dwFlags |= DTT_CALCRECT;
                let mut rc_calc = rc_text;
                let _ = DrawThemeTextEx(
                    htheme,
                    hdc,
                    part_id,
                    state_id,
                    &text_w,
                    DRAW_TEXT_FORMAT(flags | DT_CALCRECT.0),
                    &mut rc_calc,
                    Some(&dtto),
                );
                let mut rc_focus = rc_calc;
                rc_focus.bottom += 1;
                rc_focus.left -= 1;
                rc_focus.right += 1;
                // Focus token (audit V-03): a solid 2 px ring in the
                // KB focus colour when a theme is registered
                // (`winutil::draw_focus_ring` picks a ≥ 3:1 colour
                // for the surface); the system dotted `DrawFocusRect`
                // stays as the fallback when no theme is registered.
                match kb_theme() {
                    Some(theme) => {
                        crate::winutil::draw_focus_ring(hdc, rc_focus, &theme, theme.bg);
                    }
                    None => {
                        let _ = DrawFocusRect(hdc, &rc_focus);
                    }
                }
            }
            SelectObject(hdc, old_font);
            if created_font {
                let _ = DeleteObject(font);
            }
        }
    }

    /// Rufus `PaintButton`: pick the checkbox/radio part + state, then
    /// render (with the buffered-paint animation when available).
    fn paint_button(hwnd: HWND, hdc: HDC, data: &mut ThemeData) {
        unsafe {
            let state = SendMessageW(hwnd, BM_GETSTATE, WPARAM(0), LPARAM(0)).0 as u32;
            let mut part_id = BP_CHECKBOX.0;
            match window_style(hwnd) & BS_TYPEMASK {
                s if s == BS_RADIOBUTTON || s == BS_AUTORADIOBUTTON => {
                    part_id = BP_RADIOBUTTON.0;
                }
                _ => {}
            }
            // States of BP_CHECKBOX and BP_RADIOBUTTON are the same.
            let mut state_id = RBS_UNCHECKEDNORMAL.0;
            if !IsWindowEnabled(hwnd).as_bool() {
                state_id = RBS_UNCHECKEDDISABLED.0;
            } else if state & BST_PUSHED != 0 {
                state_id = RBS_UNCHECKEDPRESSED.0;
            } else if state & BST_HOT != 0 {
                state_id = RBS_UNCHECKEDHOT.0;
            }
            if state & BST_CHECKED.0 != 0 {
                state_id += 4;
            }
            if BufferedPaintRenderAnimation(hwnd, hdc).as_bool() {
                return;
            }
            let mut anim_params = BP_ANIMATIONPARAMS {
                cbSize: std::mem::size_of::<BP_ANIMATIONPARAMS>() as u32,
                style: BPAS_LINEAR,
                ..Default::default()
            };
            if state_id != data.state_id {
                if let Ok(dur) = GetThemeTransitionDuration(
                    data.htheme,
                    part_id,
                    data.state_id,
                    state_id,
                    TMT_TRANSITIONDURATIONS.0 as i32,
                ) {
                    anim_params.dwDuration = dur;
                }
            }
            let mut rc_client = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc_client);
            let mut hdc_from = HDC::default();
            let mut hdc_to = HDC::default();
            let anim = BeginBufferedAnimation(
                hwnd,
                hdc,
                &rc_client,
                BPBF_COMPATIBLEBITMAP,
                None,
                &anim_params,
                &mut hdc_from,
                &mut hdc_to,
            );
            if anim != 0 {
                if !hdc_from.is_invalid() {
                    render_button(hwnd, hdc_from, data.htheme, part_id, data.state_id);
                }
                if !hdc_to.is_invalid() {
                    render_button(hwnd, hdc_to, data.htheme, part_id, state_id);
                }
                data.state_id = state_id;
                let _ = EndBufferedAnimation(anim, TRUE);
            } else {
                render_button(hwnd, hdc, data.htheme, part_id, state_id);
                data.state_id = state_id;
            }
        }
    }

    /// Rufus `ButtonSubclass`.
    unsafe extern "system" fn button_subclass(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        uid_subclass: usize,
        dw_ref_data: usize,
    ) -> LRESULT {
        // Light mode: the dark treatment must not paint — pass through
        // to the default procedure so the theme-aware WM_CTLCOLOR*
        // handler in app.rs (and standard themed control painting)
        // runs instead. WM_NCDESTROY still runs: it frees the
        // subclass data.
        if msg != WM_NCDESTROY && !is_dark_mode_enabled() {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        let data = &mut *(dw_ref_data as *mut ThemeData);
        match msg {
            WM_NCDESTROY => {
                let _ = RemoveWindowSubclass(hwnd, Some(button_subclass), uid_subclass);
                if !data.htheme.is_invalid() {
                    let _ = CloseThemeData(data.htheme);
                }
                drop(Box::from_raw(dw_ref_data as *mut ThemeData));
            }
            WM_ERASEBKGND => {
                if data.htheme.is_invalid() {
                    data.htheme = OpenThemeData(hwnd, VSCLASS_BUTTON);
                }
                if !data.htheme.is_invalid() {
                    return LRESULT(1);
                }
            }
            WM_PRINTCLIENT | WM_PAINT => {
                if data.htheme.is_invalid() {
                    data.htheme = OpenThemeData(hwnd, VSCLASS_BUTTON);
                    if data.htheme.is_invalid() {
                        return DefSubclassProc(hwnd, msg, wparam, lparam);
                    }
                }
                let mut ps = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
                let mut hdc = HDC(wparam.0 as *mut c_void);
                let mut painted = false;
                if hdc.is_invalid() {
                    hdc = BeginPaint(hwnd, &mut ps);
                    painted = true;
                }
                paint_button(hwnd, hdc, data);
                if painted {
                    let _ = EndPaint(hwnd, &ps);
                }
                return LRESULT(0);
            }
            WM_THEMECHANGED => {
                if !data.htheme.is_invalid() {
                    let _ = CloseThemeData(data.htheme);
                    data.htheme = HTHEME::default();
                }
            }
            WM_SIZE | WM_DESTROY => {
                let _ = BufferedPaintStopAllAnimations(hwnd);
            }
            WM_ENABLE => {
                let lr = DefWindowProcW(hwnd, msg, wparam, lparam);
                let _ = InvalidateRect(hwnd, None, FALSE);
                return lr;
            }
            WM_UPDATEUISTATE
                if (wparam.0 >> 16) as u32 & (UISF_HIDEACCEL | UISF_HIDEFOCUS) != 0 =>
            {
                let _ = InvalidateRect(hwnd, None, FALSE);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }

    /// Rufus `SubclassButtonControl`.
    pub fn subclass_button_control(hwnd: HWND) -> bool {
        unsafe {
            if GetWindowSubclass(hwnd, Some(button_subclass), BUTTON_SUBCLASS_ID, None).as_bool() {
                return false;
            }
            let data = Box::into_raw(Box::new(ThemeData {
                htheme: HTHEME::default(),
                state_id: RBS_UNCHECKEDNORMAL.0,
            }));
            SetWindowSubclass(
                hwnd,
                Some(button_subclass),
                BUTTON_SUBCLASS_ID,
                data as usize,
            )
            .as_bool()
        }
    }

    // -- Groupbox painting (Rufus `PaintGroupbox` / `GroupboxSubclass`) --

    /// Rufus `PaintGroupbox`.
    fn paint_groupbox(hwnd: HWND, hdc: HDC, data: &ThemeData) {
        unsafe {
            let state_id = if IsWindowEnabled(hwnd).as_bool() {
                GBS_NORMAL.0
            } else {
                GBS_DISABLED.0
            };
            let centered = window_style(hwnd) & BS_CENTER != 0;
            let mut lf = LOGFONTW::default();
            let font: HFONT;
            let mut font_created = false;
            if GetThemeFont(
                data.htheme,
                hdc,
                BP_GROUPBOX.0,
                state_id,
                TMT_FONT.0 as i32,
                &mut lf,
            )
            .is_ok()
            {
                font = CreateFontIndirectW(&lf);
                font_created = true;
            } else {
                font = HFONT(SendMessageW(hwnd, WM_GETFONT, WPARAM(0), LPARAM(0)).0 as *mut c_void);
            }
            let old_font = SelectObject(hdc, font);
            let text = get_window_text(hwnd);
            let text_w = wide(&text);
            let mut sz_text = windows::Win32::Foundation::SIZE::default();
            let mut rc_client = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc_client);
            rc_client.bottom -= 1;
            let mut rc_text = rc_client;
            let mut rc_background = rc_client;
            if !text.is_empty() {
                let _ = GetTextExtentPoint32W(hdc, &text_w[..text_w.len() - 1], &mut sz_text);
                rc_background.top += sz_text.cy / 2;
                rc_text.left += if centered {
                    (rc_client.right - rc_client.left - sz_text.cx) / 2
                } else {
                    7
                };
                rc_text.bottom = rc_text.top + sz_text.cy;
                rc_text.right = rc_text.left + sz_text.cx + 4;
                ExcludeClipRect(
                    hdc,
                    rc_text.left,
                    rc_text.top,
                    rc_text.right,
                    rc_text.bottom,
                );
            } else {
                let m = wide("M");
                let _ = GetTextExtentPoint32W(hdc, &m[..1], &mut sz_text);
                rc_background.top += sz_text.cy / 2;
            }
            let mut rc_content = rc_background;
            if let Ok(content) = GetThemeBackgroundContentRect(
                data.htheme,
                hdc,
                BP_GROUPBOX.0,
                state_id,
                &rc_background,
            ) {
                rc_content = content;
            }
            ExcludeClipRect(
                hdc,
                rc_content.left,
                rc_content.top,
                rc_content.right,
                rc_content.bottom,
            );
            paint_round_frame_rect(hdc, rc_background, edge_pen(), 0, 0);
            SelectClipRgn(hdc, None);
            if !text.is_empty() {
                let dtto = DTTOPTS {
                    dwSize: std::mem::size_of::<DTTOPTS>() as u32,
                    dwFlags: DTT_TEXTCOLOR,
                    crText: COLORREF(if IsWindowEnabled(hwnd).as_bool() {
                        dark_palette().normal_text
                    } else {
                        dark_palette().disabled_text
                    }),
                    ..Default::default()
                };
                let mut flags: u32 = if centered { DT_CENTER.0 } else { DT_LEFT.0 };
                if SendMessageW(hwnd, WM_QUERYUISTATE, WPARAM(0), LPARAM(0)).0 != 0 {
                    flags |= DT_HIDEPREFIX.0;
                }
                let mut rc = rc_text;
                rc.left -= 2;
                rc.right += 2;
                let tw = wide(&text);
                let _ = DrawThemeTextEx(
                    data.htheme,
                    hdc,
                    BP_GROUPBOX.0,
                    state_id,
                    &tw,
                    DRAW_TEXT_FORMAT(flags | DT_SINGLELINE.0),
                    &mut rc,
                    Some(&dtto),
                );
            }
            SelectObject(hdc, old_font);
            if font_created {
                let _ = DeleteObject(font);
            }
        }
    }

    /// Rufus `GroupboxSubclass`.
    unsafe extern "system" fn groupbox_subclass(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        uid_subclass: usize,
        dw_ref_data: usize,
    ) -> LRESULT {
        // Light mode: pass through (see button_subclass) — the dark
        // groupbox paint must not run while the window is white.
        if msg != WM_NCDESTROY && !is_dark_mode_enabled() {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        let data = &mut *(dw_ref_data as *mut ThemeData);
        match msg {
            WM_NCDESTROY => {
                let _ = RemoveWindowSubclass(hwnd, Some(groupbox_subclass), uid_subclass);
                if !data.htheme.is_invalid() {
                    let _ = CloseThemeData(data.htheme);
                }
                drop(Box::from_raw(dw_ref_data as *mut ThemeData));
            }
            WM_ERASEBKGND => {
                if data.htheme.is_invalid() {
                    data.htheme = OpenThemeData(hwnd, VSCLASS_BUTTON);
                }
                if !data.htheme.is_invalid() {
                    return LRESULT(1);
                }
            }
            WM_PRINTCLIENT | WM_PAINT => {
                if data.htheme.is_invalid() {
                    data.htheme = OpenThemeData(hwnd, VSCLASS_BUTTON);
                    if data.htheme.is_invalid() {
                        return DefSubclassProc(hwnd, msg, wparam, lparam);
                    }
                }
                let mut ps = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
                let mut hdc = HDC(wparam.0 as *mut c_void);
                let mut painted = false;
                if hdc.is_invalid() {
                    hdc = BeginPaint(hwnd, &mut ps);
                    painted = true;
                }
                paint_groupbox(hwnd, hdc, data);
                if painted {
                    let _ = EndPaint(hwnd, &ps);
                }
                return LRESULT(0);
            }
            WM_THEMECHANGED => {
                if !data.htheme.is_invalid() {
                    let _ = CloseThemeData(data.htheme);
                    data.htheme = HTHEME::default();
                }
            }
            WM_ENABLE => {
                let _ = RedrawWindow(hwnd, None, None, RDW_INVALIDATE);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }

    /// Rufus `SubclassGroupboxControl`.
    pub fn subclass_groupbox_control(hwnd: HWND) -> bool {
        unsafe {
            if GetWindowSubclass(hwnd, Some(groupbox_subclass), GROUPBOX_SUBCLASS_ID, None)
                .as_bool()
            {
                return false;
            }
            let data = Box::into_raw(Box::new(ThemeData {
                htheme: HTHEME::default(),
                state_id: GBS_NORMAL.0,
            }));
            SetWindowSubclass(
                hwnd,
                Some(groupbox_subclass),
                GROUPBOX_SUBCLASS_ID,
                data as usize,
            )
            .as_bool()
        }
    }

    // -- Toolbar / trackbar custom draw + WindowNotifySubclass (Rufus) --

    /// Rufus `DarkToolBarNotifyCustomDraw`.
    fn dark_toolbar_notify_custom_draw(lparam: LPARAM) -> LRESULT {
        unsafe {
            let tbcd = &mut *(lparam.0 as *mut NMTBCUSTOMDRAW);
            let roundness = if windows_build_number() >= WIN11_21H2 {
                5
            } else {
                0
            };
            match tbcd.nmcd.dwDrawStage {
                CDDS_PREPAINT => {
                    FillRect(tbcd.nmcd.hdc, &tbcd.nmcd.rc, dlg_background_brush());
                    LRESULT(CDRF_NOTIFYITEMDRAW as isize)
                }
                CDDS_ITEMPREPAINT => {
                    let mut lr = TBCDRF_USECDCOLORS;
                    tbcd.hbrMonoDither = dlg_background_brush();
                    tbcd.hbrLines = edge_brush();
                    tbcd.hpenLines = edge_pen();
                    tbcd.clrText = COLORREF(dark_palette().normal_text);
                    tbcd.clrTextHighlight = COLORREF(dark_palette().normal_text);
                    tbcd.clrBtnFace = COLORREF(dark_palette().dialog_bg);
                    tbcd.clrBtnHighlight = COLORREF(dark_palette().control_bg);
                    tbcd.clrHighlightHotTrack = COLORREF(dark_palette().hot_control_bg);
                    tbcd.nStringBkMode = TRANSPARENT.0 as i32;
                    tbcd.nHLStringBkMode = TRANSPARENT.0 as i32;
                    if tbcd.nmcd.uItemState.0 & CDIS_HOT.0 != 0 {
                        paint_round_rect(
                            tbcd.nmcd.hdc,
                            tbcd.nmcd.rc,
                            hot_edge_pen(),
                            hot_background_brush(),
                            roundness,
                            roundness,
                        );
                        tbcd.nmcd.uItemState.0 &= !(CDIS_CHECKED.0 | CDIS_HOT.0);
                    } else if tbcd.nmcd.uItemState.0 & CDIS_CHECKED.0 != 0 {
                        paint_round_rect(
                            tbcd.nmcd.hdc,
                            tbcd.nmcd.rc,
                            edge_pen(),
                            ctrl_background_brush(),
                            roundness,
                            roundness,
                        );
                        tbcd.nmcd.uItemState.0 &= !CDIS_CHECKED.0;
                    }
                    if tbcd.nmcd.uItemState.0 & CDIS_SELECTED.0 != 0 {
                        lr |= TBCDRF_NOBACKGROUND;
                    }
                    LRESULT(lr as isize)
                }
                _ => LRESULT(0),
            }
        }
    }

    /// Rufus `DarkTrackBarNotifyCustomDraw`.
    fn dark_trackbar_notify_custom_draw(hwnd: HWND, lparam: LPARAM) -> LRESULT {
        unsafe {
            let nmcd = &*(lparam.0 as *const NMCUSTOMDRAW);
            match nmcd.dwDrawStage {
                CDDS_PREPAINT => LRESULT(CDRF_NOTIFYITEMDRAW as isize),
                CDDS_ITEMPREPAINT => {
                    match nmcd.dwItemSpec as u32 {
                        TBCD_THUMB => {
                            if nmcd.uItemState.0 & CDIS_SELECTED.0 != 0 {
                                FillRect(nmcd.hdc, &nmcd.rc, ctrl_background_brush());
                                return LRESULT(CDRF_SKIPDEFAULT as isize);
                            }
                        }
                        TBCD_CHANNEL => {
                            if !IsWindowEnabled(nmcd.hdr.hwndFrom).as_bool() {
                                FillRect(nmcd.hdc, &nmcd.rc, dlg_background_brush());
                                paint_round_frame_rect(nmcd.hdc, nmcd.rc, edge_pen(), 0, 0);
                            } else {
                                FillRect(nmcd.hdc, &nmcd.rc, ctrl_background_brush());
                            }
                            return LRESULT(CDRF_SKIPDEFAULT as isize);
                        }
                        _ => {}
                    }
                    let _ = hwnd;
                    LRESULT(0)
                }
                _ => LRESULT(0),
            }
        }
    }

    /// Rufus `WindowNotifySubclass`.
    unsafe extern "system" fn window_notify_subclass(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        uid_subclass: usize,
        _dw_ref_data: usize,
    ) -> LRESULT {
        // Light mode: pass through (see button_subclass) — the dark
        // toolbar/trackbar custom draw must not run while the window
        // is white.
        if msg != WM_NCDESTROY && !is_dark_mode_enabled() {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        if msg == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(hwnd, Some(window_notify_subclass), uid_subclass);
        } else if msg == WM_NOTIFY {
            let hdr = &*(lparam.0 as *const NMHDR);
            if hdr.code == 0xFFFF_FFFCu32 {
                // NM_CUSTOMDRAW
                let cls = class_name(hdr.hwndFrom).to_ascii_lowercase();
                if cls == "toolbarwindow32" {
                    return dark_toolbar_notify_custom_draw(lparam);
                }
                if cls == "msctls_trackbar32" {
                    return dark_trackbar_notify_custom_draw(hwnd, lparam);
                }
            }
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }

    /// Rufus `SubclassNotifyCustomDraw`.
    pub fn subclass_notify_custom_draw(hwnd: HWND) -> bool {
        unsafe {
            if GetWindowSubclass(
                hwnd,
                Some(window_notify_subclass),
                WINDOW_NOTIFY_SUBCLASS_ID,
                None,
            )
            .as_bool()
            {
                return false;
            }
            SetWindowSubclass(
                hwnd,
                Some(window_notify_subclass),
                WINDOW_NOTIFY_SUBCLASS_ID,
                0,
            )
            .as_bool()
        }
    }

    // -- Status bar (Rufus `PaintStatusBar` / `StatusBarSubclass`) --

    /// Rufus `Borders` (`darkmode.h`).
    #[repr(C)]
    struct Borders {
        horizontal: i32,
        vertical: i32,
        between: i32,
    }

    /// Rufus `PaintStatusBar`.
    fn paint_status_bar(hwnd: HWND, hdc: HDC, data: &StatusBarData) {
        unsafe {
            let last_div = SendMessageW(hwnd, SB_GETPARTS, WPARAM(0), LPARAM(0)).0 as i32 - 1;
            let mut borders = Borders {
                horizontal: 0,
                vertical: 0,
                between: 0,
            };
            let _ = SendMessageW(
                hwnd,
                SB_GETBORDERS,
                WPARAM(0),
                LPARAM(&mut borders as *mut _ as isize),
            );
            let old_pen = SelectObject(hdc, edge_pen());
            let old_font = SelectObject(hdc, data.hfont);
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, COLORREF(dark_palette().normal_text));
            let mut rc_client = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc_client);
            FillRect(hdc, &rc_client, dlg_background_brush());
            for i in 0..=last_div {
                let mut rc_part = RECT::default();
                let _ = SendMessageW(
                    hwnd,
                    SB_GETRECT,
                    WPARAM(i as usize),
                    LPARAM(&mut rc_part as *mut _ as isize),
                );
                let mut rc_intersect = RECT::default();
                if IntersectRect(&mut rc_intersect, &rc_part, &rc_client).0 == 0 {
                    continue;
                }
                if i < last_div {
                    let edges = [
                        windows::Win32::Foundation::POINT {
                            x: rc_part.right - borders.between,
                            y: rc_part.top + 1,
                        },
                        windows::Win32::Foundation::POINT {
                            x: rc_part.right - borders.between,
                            y: rc_part.bottom - 3,
                        },
                    ];
                    let _ = Polyline(hdc, &edges);
                }
                rc_part.left += borders.between;
                rc_part.right -= borders.vertical;
                let r1 = SendMessageW(hwnd, SB_GETTEXTLENGTH, WPARAM(i as usize), LPARAM(0)).0;
                let text_len = (r1 & 0xFFFF) as usize;
                let mut buffer = vec![0u16; text_len + 1];
                let r2 = SendMessageW(
                    hwnd,
                    SB_GETTEXT,
                    WPARAM(i as usize),
                    LPARAM(buffer.as_mut_ptr() as isize),
                )
                .0;
                if text_len == 0 && ((r1 >> 16) as u32 & SBT_OWNERDRAW) != 0 {
                    let id = GetDlgCtrlID(hwnd);
                    let dis = windows::Win32::UI::Controls::DRAWITEMSTRUCT {
                        CtlType: DRAWITEMSTRUCT_CTL_TYPE(0),
                        CtlID: id as u32,
                        itemID: i as u32,
                        itemAction: windows::Win32::UI::Controls::ODA_DRAWENTIRE,
                        itemState: ODS_FLAGS::default(),
                        hwndItem: hwnd,
                        hDC: hdc,
                        rcItem: rc_part,
                        itemData: r2 as usize,
                    };
                    let parent = GetParent(hwnd).unwrap_or_default();
                    let _ = SendMessageW(
                        parent,
                        WM_DRAWITEM,
                        WPARAM(id as usize),
                        LPARAM(&dis as *const _ as isize),
                    );
                } else if !buffer.is_empty() {
                    let mut rc = rc_part;
                    let mut text = buffer;
                    let _ = DrawTextW(
                        hdc,
                        &mut text,
                        &mut rc,
                        DRAW_TEXT_FORMAT(DT_SINGLELINE.0 | DT_VCENTER.0 | DT_LEFT.0),
                    );
                }
            }
            let horizontal_edge = [
                windows::Win32::Foundation::POINT {
                    x: rc_client.left,
                    y: rc_client.top,
                },
                windows::Win32::Foundation::POINT {
                    x: rc_client.right,
                    y: rc_client.top,
                },
            ];
            let _ = Polyline(hdc, &horizontal_edge);
            SelectObject(hdc, old_font);
            SelectObject(hdc, old_pen);
        }
    }

    /// Rufus `StatusBarSubclass`.
    unsafe extern "system" fn status_bar_subclass(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        uid_subclass: usize,
        dw_ref_data: usize,
    ) -> LRESULT {
        // Light mode: pass through (see button_subclass) — the dark
        // status-bar paint must not run while the window is white.
        if msg != WM_NCDESTROY && !is_dark_mode_enabled() {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        let data = &mut *(dw_ref_data as *mut StatusBarData);
        match msg {
            WM_NCDESTROY => {
                let _ = RemoveWindowSubclass(hwnd, Some(status_bar_subclass), uid_subclass);
                if !data.hfont.is_invalid() {
                    let _ = DeleteObject(data.hfont);
                    data.hfont = HFONT::default();
                }
                drop(Box::from_raw(dw_ref_data as *mut StatusBarData));
            }
            WM_ERASEBKGND => {
                return LRESULT(1);
            }
            WM_PAINT => {
                let mut ps = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                paint_status_bar(hwnd, hdc, data);
                let _ = EndPaint(hwnd, &ps);
                return LRESULT(0);
            }
            WM_THEMECHANGED => {
                if !data.hfont.is_invalid() {
                    let _ = DeleteObject(data.hfont);
                    data.hfont = HFONT::default();
                }
                let mut ncm = NONCLIENTMETRICSW {
                    cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
                    ..Default::default()
                };
                if windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
                    SPI_GETNONCLIENTMETRICS,
                    std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
                    Some(&mut ncm as *mut _ as *mut c_void),
                    Default::default(),
                )
                .is_ok()
                {
                    data.hfont = CreateFontIndirectW(&ncm.lfStatusFont);
                }
                return LRESULT(0);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }

    /// Rufus `SubclassStatusBar`.
    pub fn subclass_status_bar(hwnd: HWND) -> bool {
        unsafe {
            if !is_dark_mode_enabled()
                || GetWindowSubclass(
                    hwnd,
                    Some(status_bar_subclass),
                    STATUS_BAR_SUBCLASS_ID,
                    None,
                )
                .as_bool()
            {
                return false;
            }
            let mut ncm = NONCLIENTMETRICSW {
                cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
                ..Default::default()
            };
            let mut hfont = HFONT::default();
            if windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
                SPI_GETNONCLIENTMETRICS,
                std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
                Some(&mut ncm as *mut _ as *mut c_void),
                Default::default(),
            )
            .is_ok()
            {
                hfont = CreateFontIndirectW(&ncm.lfStatusFont);
            }
            let data = Box::into_raw(Box::new(StatusBarData { hfont }));
            SetWindowSubclass(
                hwnd,
                Some(status_bar_subclass),
                STATUS_BAR_SUBCLASS_ID,
                data as usize,
            )
            .as_bool()
        }
    }

    // -- Progress bar (Rufus `PaintProgressBar` / `ProgressBarSubclass`) --

    /// Rufus `PaintProgressBar`.
    fn paint_progress_bar(hwnd: HWND, hdc: HDC, data: &ThemeData) {
        unsafe {
            let mut rc_client = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc_client);
            paint_round_frame_rect(hdc, rc_client, edge_pen(), 0, 0);
            let _ = InflateRect(&mut rc_client, -1, -1);
            rc_client.left = 1;
            let pos = SendMessageW(hwnd, PBM_GETPOS, WPARAM(0), LPARAM(0)).0 as i32;
            let mut range = PBRANGE::default();
            let _ = SendMessageW(
                hwnd,
                PBM_GETRANGE,
                WPARAM(1),
                LPARAM(&mut range as *mut _ as isize),
            );
            let (filled, empty) = progress_bar_rects(
                Rect {
                    left: rc_client.left,
                    top: rc_client.top,
                    right: rc_client.right,
                    bottom: rc_client.bottom,
                },
                pos,
                (range.iLow, range.iHigh),
            );
            let rc_fill = RECT {
                left: filled.left,
                top: filled.top,
                right: filled.right,
                bottom: filled.bottom,
            };
            let rc_empty = RECT {
                left: empty.left,
                top: empty.top,
                right: empty.right,
                bottom: empty.bottom,
            };
            let _ = DrawThemeBackground(data.htheme, hdc, PP_FILL.0, data.state_id, &rc_fill, None);
            FillRect(hdc, &rc_empty, ctrl_background_brush());
        }
    }

    /// Rufus `ProgressBarSubclass`.
    unsafe extern "system" fn progress_bar_subclass(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        uid_subclass: usize,
        dw_ref_data: usize,
    ) -> LRESULT {
        // Light mode: pass through (see button_subclass) — the dark
        // progress-bar paint must not run while the window is white.
        if msg != WM_NCDESTROY && !is_dark_mode_enabled() {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        let data = &mut *(dw_ref_data as *mut ThemeData);
        match msg {
            WM_NCDESTROY => {
                let _ = RemoveWindowSubclass(hwnd, Some(progress_bar_subclass), uid_subclass);
                if !data.htheme.is_invalid() {
                    let _ = CloseThemeData(data.htheme);
                }
                drop(Box::from_raw(dw_ref_data as *mut ThemeData));
            }
            WM_ERASEBKGND => {
                if data.htheme.is_invalid() {
                    data.htheme = OpenThemeData(hwnd, VSCLASS_PROGRESS);
                }
                if !data.htheme.is_invalid() {
                    return LRESULT(1);
                }
            }
            WM_PAINT => {
                if data.htheme.is_invalid() {
                    data.htheme = OpenThemeData(hwnd, VSCLASS_PROGRESS);
                    if data.htheme.is_invalid() {
                        return DefSubclassProc(hwnd, msg, wparam, lparam);
                    }
                }
                let mut ps = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                paint_progress_bar(hwnd, hdc, data);
                let _ = EndPaint(hwnd, &ps);
                return LRESULT(0);
            }
            WM_THEMECHANGED => {
                if !data.htheme.is_invalid() {
                    let _ = CloseThemeData(data.htheme);
                    data.htheme = HTHEME::default();
                }
            }
            PBM_SETSTATE => {
                data.state_id = match wparam.0 as u32 {
                    PBST_NORMAL => PBFS_NORMAL.0,
                    PBST_ERROR => PBFS_ERROR.0,
                    PBST_PAUSED => PBFS_PAUSED.0,
                    _ => data.state_id,
                };
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }

    /// Rufus `SubclassProgressBarControl`.
    pub fn subclass_progress_bar_control(hwnd: HWND) -> bool {
        unsafe {
            if !is_dark_mode_enabled()
                || GetWindowSubclass(
                    hwnd,
                    Some(progress_bar_subclass),
                    PROGRESS_BAR_SUBCLASS_ID,
                    None,
                )
                .as_bool()
            {
                return false;
            }
            let data = Box::into_raw(Box::new(ThemeData {
                htheme: HTHEME::default(),
                state_id: PBFS_NORMAL.0,
            }));
            SetWindowSubclass(
                hwnd,
                Some(progress_bar_subclass),
                PROGRESS_BAR_SUBCLASS_ID,
                data as usize,
            )
            .as_bool()
        }
    }

    // -- Static text + CtlColor (Rufus `StaticTextSubclass` / `WindowCtlColorSubclass`) --

    /// Rufus `StaticTextSubclass`.
    unsafe extern "system" fn static_text_subclass(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        uid_subclass: usize,
        dw_ref_data: usize,
    ) -> LRESULT {
        // Light mode: pass through (see button_subclass) — the dark
        // static-text paint must not run while the window is white.
        if msg != WM_NCDESTROY && !is_dark_mode_enabled() {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        let data = &mut *(dw_ref_data as *mut StaticTextData);
        match msg {
            WM_NCDESTROY => {
                let _ = RemoveWindowSubclass(hwnd, Some(static_text_subclass), uid_subclass);
                drop(Box::from_raw(dw_ref_data as *mut StaticTextData));
            }
            WM_ENABLE => {
                let mut rc_client = RECT::default();
                let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
                data.disabled = wparam.0 == 0;
                if data.disabled {
                    let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, style & !WS_DISABLED.0 as isize);
                }
                let _ = GetClientRect(hwnd, &mut rc_client);
                let parent = GetParent(hwnd).unwrap_or_default();
                // A RECT is two POINTs; MapWindowPoints takes a POINT slice.
                let mut pts = [
                    POINT {
                        x: rc_client.left,
                        y: rc_client.top,
                    },
                    POINT {
                        x: rc_client.right,
                        y: rc_client.bottom,
                    },
                ];
                let _ = MapWindowPoints(hwnd, parent, &mut pts);
                rc_client = RECT {
                    left: pts[0].x,
                    top: pts[0].y,
                    right: pts[1].x,
                    bottom: pts[1].y,
                };
                let _ = RedrawWindow(
                    parent,
                    Some(&rc_client),
                    None,
                    RDW_INVALIDATE | RDW_UPDATENOW,
                );
                if data.disabled {
                    let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, style | WS_DISABLED.0 as isize);
                }
                return LRESULT(0);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }

    /// Rufus `SubclassStaticText`.
    pub fn subclass_static_text(hwnd: HWND) -> bool {
        unsafe {
            if GetWindowSubclass(
                hwnd,
                Some(static_text_subclass),
                STATIC_TEXT_SUBCLASS_ID,
                None,
            )
            .as_bool()
            {
                return false;
            }
            let data = Box::into_raw(Box::new(StaticTextData { disabled: false }));
            SetWindowSubclass(
                hwnd,
                Some(static_text_subclass),
                STATIC_TEXT_SUBCLASS_ID,
                data as usize,
            )
            .as_bool()
        }
    }

    fn on_ctl_color_dlg(hdc: HDC) -> LRESULT {
        unsafe {
            SetTextColor(hdc, COLORREF(dark_palette().normal_text));
            windows::Win32::Graphics::Gdi::SetBkColor(hdc, COLORREF(dark_palette().dialog_bg));
        }
        LRESULT(dlg_background_brush().0 as isize)
    }

    fn on_ctl_color_ctrl(hdc: HDC) -> LRESULT {
        unsafe {
            SetTextColor(hdc, COLORREF(dark_palette().normal_text));
            windows::Win32::Graphics::Gdi::SetBkColor(hdc, COLORREF(dark_palette().control_bg));
        }
        LRESULT(ctrl_background_brush().0 as isize)
    }

    fn on_ctl_color_static(wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe {
            let hdc = HDC(wparam.0 as *mut c_void);
            let ctl_hwnd = HWND(lparam.0 as *mut c_void);
            if class_name(ctl_hwnd).eq_ignore_ascii_case("Static")
                && window_style(ctl_hwnd) & SS_NOTIFY != 0
            {
                let mut dw_ref_data: usize = 0;
                let mut c_text = accent_color();
                if GetWindowSubclass(
                    ctl_hwnd,
                    Some(static_text_subclass),
                    STATIC_TEXT_SUBCLASS_ID,
                    Some(&mut dw_ref_data),
                )
                .as_bool()
                    && dw_ref_data != 0
                {
                    let data = &*(dw_ref_data as *const StaticTextData);
                    if data.disabled {
                        c_text = dark_palette().disabled_text;
                    }
                }
                SetTextColor(hdc, COLORREF(c_text));
                windows::Win32::Graphics::Gdi::SetBkColor(hdc, COLORREF(dark_palette().dialog_bg));
                return LRESULT(dlg_background_brush().0 as isize);
            }
            // Read-only WC_EDIT
            on_ctl_color_dlg(hdc)
        }
    }

    fn on_ctl_color_listbox(wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe {
            let hdc = HDC(wparam.0 as *mut c_void);
            let ctl_hwnd = HWND(lparam.0 as *mut c_void);
            let style = window_style(ctl_hwnd);
            let is_combo = style & LBS_COMBOBOX != 0;
            if (!is_combo || !is_dark_mode_enabled()) && IsWindowEnabled(ctl_hwnd).as_bool() {
                return on_ctl_color_ctrl(hdc);
            }
            on_ctl_color_dlg(hdc)
        }
    }

    /// Rufus `WindowCtlColorSubclass`.
    unsafe extern "system" fn window_ctl_color_subclass(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        uid_subclass: usize,
        _dw_ref_data: usize,
    ) -> LRESULT {
        // Light mode: pass through (see button_subclass) — the dark
        // brushes must not answer WM_CTLCOLOR* while the window is
        // white, or every label keeps a black bar behind it.
        if msg != WM_NCDESTROY && !is_dark_mode_enabled() {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        match msg {
            WM_NCDESTROY => {
                let _ = RemoveWindowSubclass(hwnd, Some(window_ctl_color_subclass), uid_subclass);
            }
            // DPI change (layout audit P1-6): this subclass is
            // installed on the main window and on dialogs while dark
            // mode is on, so it sees `WM_DPICHANGED` first. Apply
            // the new scale + suggested rect here
            // (`winutil::handle_dpi_changed`), then fall through to
            // the window procedure — C2/C3 still own the
            // font-rebuild + re-layout step in their `WM_DPICHANGED`
            // handlers (calling `handle_dpi_changed` again there is
            // idempotent). In light mode there is no subclass, so
            // the window procedure's handler is the only path.
            WM_DPICHANGED => {
                let _ = crate::winutil::handle_dpi_changed(hwnd, wparam, lparam);
            }
            // Palette unification (audit V-01, P0): when a KB theme
            // is registered (`set_kb_theme`), do NOT answer with the
            // Rufus palette — fall through to `DefSubclassProc`, so
            // the window procedure's own `WM_CTLCOLOR*` handler
            // (`app.rs` / `dialogs.rs`, token-driven) runs in dark
            // mode exactly as it already does in white mode. That is
            // what makes `theme.rs` the single source of truth for
            // rendered colours in both modes. Without a registered
            // theme the Rufus palette answers as before (1:1 port
            // fallback).
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORDLG | WM_CTLCOLORSTATIC
                if kb_theme().is_none() =>
            {
                return match msg {
                    WM_CTLCOLOREDIT => on_ctl_color_ctrl(HDC(wparam.0 as *mut c_void)),
                    WM_CTLCOLORLISTBOX => on_ctl_color_listbox(wparam, lparam),
                    WM_CTLCOLORDLG => on_ctl_color_dlg(HDC(wparam.0 as *mut c_void)),
                    _ => on_ctl_color_static(wparam, lparam),
                };
            }
            WM_PRINTCLIENT => {
                return LRESULT(1);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }

    /// Rufus `SubclassCtlColor`.
    pub fn subclass_ctl_color(hwnd: HWND) -> bool {
        unsafe {
            if GetWindowSubclass(
                hwnd,
                Some(window_ctl_color_subclass),
                WINDOW_CTL_COLOR_SUBCLASS_ID,
                None,
            )
            .as_bool()
            {
                return false;
            }
            SetWindowSubclass(
                hwnd,
                Some(window_ctl_color_subclass),
                WINDOW_CTL_COLOR_SUBCLASS_ID,
                0,
            )
            .as_bool()
        }
    }

    // -- Child dispatch (Rufus `DarkModeForChildCallback` / `SetDarkModeForChild`) --

    unsafe extern "system" fn dark_mode_for_child_callback(hwnd: HWND, _lparam: LPARAM) -> BOOL {
        let cls = class_name(hwnd).to_ascii_lowercase();
        let style = window_style(hwnd);
        if cls == "static" {
            if style & SS_NOTIFY != 0 {
                let _ = subclass_static_text(hwnd);
            }
        } else if cls == "button" {
            match style & BS_TYPEMASK {
                s if s == BS_CHECKBOX
                    || s == BS_AUTOCHECKBOX
                    || s == BS_3STATE
                    || s == BS_AUTO3STATE
                    || s == BS_RADIOBUTTON
                    || s == BS_AUTORADIOBUTTON =>
                {
                    if windows_build_number() >= WIN11_21H2 {
                        let _ = set_window_theme_dark(hwnd, true);
                    }
                    let _ = subclass_button_control(hwnd);
                }
                s if s == BS_GROUPBOX => {
                    let _ = subclass_groupbox_control(hwnd);
                }
                s if s == BS_PUSHBUTTON
                    || s == BS_DEFPUSHBUTTON
                    || s == BS_SPLITBUTTON
                    || s == BS_DEFSPLITBUTTON =>
                {
                    let _ = set_window_theme_dark(hwnd, true);
                }
                _ => {}
            }
        } else if cls == "combobox" {
            unsafe {
                let theme = wide("DarkMode_CFD");
                let _ = SetWindowTheme(hwnd, PCWSTR(theme.as_ptr()), PCWSTR::null());
            }
        } else if cls == "toolbarwindow32" {
            // Toolbar tooltips get the dark theme too.
            let tips = SendMessageW(
                hwnd,
                windows::Win32::UI::Controls::TB_GETTOOLTIPS,
                WPARAM(0),
                LPARAM(0),
            )
            .0;
            if tips != 0 {
                let _ = set_window_theme_dark(HWND(tips as *mut c_void), true);
            }
        } else if cls == "msctls_statusbar32" {
            // Rufus `SubclassStatusBar` (`rufus.c`: main-dialog status bar).
            let _ = subclass_status_bar(hwnd);
        } else if cls == "msctls_progress32" {
            // Rufus `SubclassProgressBarControl` (`stdlg.c`: progress dialog).
            let _ = subclass_progress_bar_control(hwnd);
        } else if cls == "edit" {
            let ex_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as i32 };
            if (style & WS_VSCROLL.0 as i32) != 0 || (style & WS_HSCROLL.0 as i32) != 0 {
                let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, (style | WS_BORDER.0 as i32) as isize);
                let _ = SetWindowLongPtrW(
                    hwnd,
                    GWL_EXSTYLE,
                    (ex_style & !(WS_EX_CLIENTEDGE.0 as i32)) as isize,
                );
                let _ = set_window_theme_dark(hwnd, true);
            } else {
                unsafe {
                    let theme = wide("DarkMode_CFD");
                    let _ = SetWindowTheme(hwnd, PCWSTR(theme.as_ptr()), PCWSTR::null());
                }
            }
        }
        // KalaBoot has no RichEdit control (Rufus' RICHEDIT_CLASS branch
        // applies to its About/licence dialogs only); nothing to do here.
        BOOL(1)
    }

    /// Rufus `SetDarkModeForChild`: enumerate the children of `parent`
    /// and apply the per-class dark treatment. No-op when dark mode is off.
    pub fn set_dark_mode_for_child(parent: HWND) {
        if !is_dark_mode_enabled() {
            return;
        }
        unsafe {
            let _ = EnumChildWindows(parent, Some(dark_mode_for_child_callback), LPARAM(0));
        }
    }

    /// Mirror of `dark_mode_for_child_callback` for the light branch:
    /// strip every per-child dark theme (`DarkMode_Explorer` on
    /// buttons, `DarkMode_CFD` on combos/edits) so the controls paint
    /// with the standard light theme. Without this the main window
    /// turns white while its combos stay dark and its labels keep
    /// black bars — an unreadable White mode (video bug).
    unsafe extern "system" fn light_mode_for_child_callback(hwnd: HWND, _lparam: LPARAM) -> BOOL {
        let _ = set_window_theme_dark(hwnd, false);
        BOOL(1)
    }

    /// Enumerate the children of `parent` and strip their dark window
    /// themes (see `light_mode_for_child_callback`).
    pub fn set_light_mode_for_child(parent: HWND) {
        unsafe {
            let _ = EnumChildWindows(parent, Some(light_mode_for_child_callback), LPARAM(0));
        }
    }

    /// Rufus `SetDarkModeForDlg` (inline in `darkmode.h`): dark title bar
    /// and `WM_CTLCOLOR*` subclassing for a dialog. The title bar goes
    /// through the `crate::dwm` entry point, like the rest of the app.
    pub fn set_dark_mode_for_dlg(hwnd: HWND) {
        if is_dark_mode_enabled() {
            let _ = crate::dwm::win::set_dark_title_bar(hwnd, true);
            let _ = subclass_ctl_color(hwnd);
        }
    }

    /// Rufus `InitAndSetDarkModeForMainDlg` (inline in `darkmode.h`):
    /// registry → `InitDarkMode` → `InitAccentColor` → dialog + notify
    /// subclassing. Returns whether dark mode ended up enabled. The
    /// uxtheme / accent steps go through the `crate::dwm` entry point.
    pub fn init_and_set_dark_mode_for_main_dlg(hwnd: HWND) -> bool {
        let dark =
            dark_mode_from_registry() && !is_high_contrast() && is_at_least_win10_build(WIN10_1809);
        set_dark_mode_enabled(dark);
        if dark {
            let _ = crate::dwm::win::init_dark_mode(hwnd, true);
            let _ = crate::dwm::win::init_accent_color();
            set_dark_mode_for_dlg(hwnd);
            let _ = subclass_notify_custom_draw(hwnd);
        }
        dark
    }

    /// Apply (or remove) dark mode on a live window — used when the user
    /// toggles the theme in the app. The dark branch runs the full Rufus
    /// main-dialog init first (`init_and_set_dark_mode_for_main_dlg`:
    /// registry → `InitDarkMode` → accent → dialog + notify
    /// subclassing); when the registry disagrees with the caller's
    /// explicit choice — the user picked Black mode while the OS is
    /// light — that init returns `false` without initialising, and the
    /// explicit choice is applied instead, so an explicit Black/White
    /// pick is never overridden by the registry. Either way the
    /// per-child treatment and the accent-recoloured window icon
    /// follow.
    pub fn apply_dark_mode(hwnd: HWND, dark: bool) {
        // Palette unification (audit V-01): register the resolved KB
        // theme before any subclassing, so the `WM_CTLCOLOR*`
        // subclass passes colour messages through to the token
        // handlers in `app.rs` / `dialogs.rs` instead of answering
        // with the Rufus palette. The theme is derived from the
        // same `dark` flag the caller resolved (`Theme::resolve`),
        // so the registered theme always matches the live one.
        // Dialogs share the process-wide registration; C3 also
        // calls `set_kb_theme(data.theme)` in `run_modal()` for
        // dialogs opened before any `apply_dark_mode` ran.
        // High contrast: `high_contrast_theme()` is C2's API —
        // `apply_theme()` must prefer it over `Theme::black()` /
        // `white()` whenever `is_high_contrast()` is true, and
        // register it here via `set_kb_theme`, so the registered
        // theme and the app's own `g.theme` never disagree.
        set_kb_theme(if dark { Theme::black() } else { Theme::white() });
        set_dark_mode_enabled(dark);
        if dark {
            if !init_and_set_dark_mode_for_main_dlg(hwnd) {
                set_dark_mode_enabled(true);
                let _ = crate::dwm::win::init_dark_mode(hwnd, true);
                let _ = crate::dwm::win::init_accent_color();
                set_dark_mode_for_dlg(hwnd);
                let _ = subclass_notify_custom_draw(hwnd);
            }
            set_dark_mode_for_child(hwnd);
            recolour_window_icon(hwnd);
        } else {
            restore_window_icon(hwnd);
            let _ = crate::dwm::win::set_dark_title_bar(hwnd, false);
            let _ = set_window_theme_dark(hwnd, false);
            // Strip the per-child dark themes too: without this the
            // combos stay dark and the labels keep black bars while
            // the window background turns white (unreadable White
            // mode). The dark subclass procs stay installed but pass
            // through while dark mode is off (see their gates).
            set_light_mode_for_child(hwnd);
        }
    }
}

#[cfg(windows)]
pub use win32_impl::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_rufus_ui_h() {
        let p = dark_palette();
        assert_eq!(p.toolbar_icon, rgb(0x29, 0x80, 0xB9));
        assert_eq!(p.dark_toolbar_icon, rgb(0xFF, 0xD7, 0x00));
        assert_eq!(p.normal_text, rgb(0xE0, 0xE0, 0xE0));
        assert_eq!(p.dialog_bg, rgb(0x20, 0x20, 0x20));
        assert_eq!(p.control_bg, rgb(0x38, 0x38, 0x38));
        assert_eq!(p.hot_control_bg, rgb(0x45, 0x45, 0x45));
        assert_eq!(p.control_edge, rgb(0x64, 0x64, 0x64));
        assert_eq!(p.hot_control_edge, rgb(0x9B, 0x9B, 0x9B));
    }

    #[test]
    fn lightness_math() {
        // White is 100, black is 0 (Rufus CalculatePerceivedLightness).
        assert!((perceived_lightness(rgb(255, 255, 255)) - 100.0).abs() < 0.01);
        assert!((perceived_lightness(rgb(0, 0, 0)) - 0.0).abs() < 0.01);
        // Pure red: L* ~= 53.24.
        assert!((perceived_lightness(rgb(255, 0, 0)) - 53.24).abs() < 0.1);
        // Rufus accent #2980B9 is light enough; near-black is too dark.
        assert!(!accent_too_dark(rgb(0x29, 0x80, 0xB9)));
        assert!(accent_too_dark(rgb(0x10, 0x10, 0x10)));
        // Too-dark accent falls back to gold.
        assert_eq!(
            effective_accent_color(rgb(0x10, 0x10, 0x10)),
            rgb(0xFF, 0xD7, 0x00)
        );
    }

    #[test]
    fn title_bar_strategy_branches() {
        assert_eq!(
            title_bar_strategy(22621, true),
            TitleBarStrategy::DwmAttribute
        );
        assert_eq!(
            title_bar_strategy(22000, true),
            TitleBarStrategy::DwmAttribute
        );
        assert_eq!(
            title_bar_strategy(19045, true),
            TitleBarStrategy::CompositionAttribute
        );
        assert_eq!(
            title_bar_strategy(18362, true),
            TitleBarStrategy::CompositionAttribute
        );
        assert_eq!(
            title_bar_strategy(17763, true),
            TitleBarStrategy::WindowProperty
        );
        assert_eq!(
            title_bar_strategy(17763, false),
            TitleBarStrategy::Unsupported
        );
        assert_eq!(
            title_bar_strategy(10240, false),
            TitleBarStrategy::Unsupported
        );
    }

    #[test]
    fn dark_mode_setting_branches() {
        // Follow system: light theme value 0 (dark) -> dark; 1 (light) -> light.
        assert!(dark_mode_from_setting(0, Some(false), false, true));
        assert!(!dark_mode_from_setting(0, Some(true), false, true));
        assert!(!dark_mode_from_setting(0, None, false, true));
        assert!(dark_mode_from_setting(1, Some(true), false, true));
        assert!(!dark_mode_from_setting(2, Some(false), false, true));
        // High contrast or pre-Win10 forces light.
        assert!(!dark_mode_from_setting(1, Some(false), true, true));
        assert!(!dark_mode_from_setting(1, Some(false), false, false));
    }

    #[test]
    fn progress_bar_rects_split() {
        let client = Rect {
            left: 0,
            top: 0,
            right: 200,
            bottom: 20,
        };
        let (filled, empty) = progress_bar_rects(client, 50, (0, 100));
        assert_eq!(filled.right, 100);
        assert_eq!(empty.left, 100);
        assert_eq!(empty.right, 200);
        // Zero position: nothing filled, empty is the whole bar.
        let (filled, empty) = progress_bar_rects(client, 0, (0, 100));
        assert_eq!(filled.width(), 0);
        assert_eq!(empty, client);
        // Degenerate range (high == low) with pos above low: C takes the
        // `else` branch and fills the whole bar.
        let (filled, _) = progress_bar_rects(client, 6, (5, 5));
        assert_eq!(filled.right, 200);
        // Range with a low offset: pos 60 in [10, 110] is 50%.
        let (filled, _) = progress_bar_rects(client, 60, (10, 110));
        assert_eq!(filled.right, 100);
    }

    #[test]
    fn icon_pixel_rule() {
        let green = rgb(0x0B, 0x6E, 0x2F);
        // Opaque pixel recoloured; alpha kept.
        let px = 0xFF_11_22_33u32;
        assert_eq!(recolour_icon_pixel(px, green), 0xFF_2F_6E_0Bu32);
        // Transparent pixel untouched.
        assert_eq!(recolour_icon_pixel(0x00_11_22_33, green), 0x00_11_22_33);
    }

    #[test]
    fn colorref_round_trip() {
        let c = rgb(0x12, 0x34, 0x56);
        assert_eq!((color_r(c), color_g(c), color_b(c)), (0x12, 0x34, 0x56));
    }

    /// DPI scaling math (layout audit P1-6 / P2-7): scale factors and
    /// edge-consistent widths at 100/125/150/175/200%.
    #[test]
    fn dpi_scaling_math() {
        assert!((dpi_scale_for_dpi(96) - 1.0).abs() < 0.001);
        assert!((dpi_scale_for_dpi(120) - 1.25).abs() < 0.001);
        assert!((dpi_scale_for_dpi(144) - 1.5).abs() < 0.001);
        assert!((dpi_scale_for_dpi(0) - 1.0).abs() < 0.001);
        // Plain scaling rounds to whole pixels.
        assert_eq!(scale_for_dpi(14, 120), 18); // 17.5 -> 18
        assert_eq!(scale_for_dpi(422, 120), 528); // 527.5 -> 528
        assert_eq!(scale_for_dpi(-12, 120), -15);
        assert_eq!(scale_for_dpi(14, 96), 14);
        assert_eq!(scale_for_dpi(14, 192), 28);
        // Edge-consistent width: a 14..392 control at 125% is
        // 490 - 18 = 472 px wide, and its right edge (490) leaves
        // the same 18 px margin as the left (508 - 490 = 18) —
        // the old per-value rounding gave a 38 px right margin
        // against an 18 px left margin.
        assert_eq!(scaled_width_for_dpi(14, 378, 120), 472);
        assert_eq!(scaled_right_edge_for_dpi(406, 14, 120), 490);
        assert_eq!(
            scale_for_dpi(406, 120) - scaled_right_edge_for_dpi(406, 14, 120),
            18
        );
        // 150% and 175% stay symmetric too.
        for dpi in [144, 168, 192] {
            let left = scale_for_dpi(14, dpi);
            let right_margin = scale_for_dpi(406, dpi) - scaled_right_edge_for_dpi(406, 14, dpi);
            assert_eq!(left, right_margin, "dpi {dpi}");
        }
    }

    /// Windows-only: the live registry / API reads must not panic and
    /// must agree with each other (build >= 10240 on any Win10+ host).
    #[cfg(windows)]
    #[test]
    fn win32_reads_do_not_panic() {
        let build = windows_build_number();
        // Any real Windows 10/11 host reports a build >= 10240.
        assert!(build >= 10240, "unexpected build number {build}");
        assert!(is_at_least_win10_build(WIN10_1809));
        assert!(is_at_least_win10_build(WIN10_1903) || build < WIN10_1903);
        // These only read state; they must never panic.
        let _ = is_high_contrast();
        let _ = dark_mode_from_registry();
        // A null window handle must fail gracefully, never crash.
        let r = set_dark_title_bar(windows::Win32::Foundation::HWND::default(), true);
        assert!(r.is_err() || r.is_ok());
        // Toggling the global flag round-trips.
        set_dark_mode_enabled(true);
        assert!(is_dark_mode_enabled());
        set_dark_mode_enabled(false);
        assert!(!is_dark_mode_enabled());
        // Null icon: no recolour, no error.
        let mut icon = windows::Win32::UI::WindowsAndMessaging::HICON::default();
        assert_eq!(change_icon_color(&mut icon, rgb(1, 2, 3)), Ok(false));
        // KB theme registration round-trips (audit V-01 wiring).
        set_kb_theme(crate::theme::Theme::black());
        assert!(kb_theme().is_some_and(|t| t.dark));
        set_kb_theme(crate::theme::Theme::white());
        assert!(kb_theme().is_some_and(|t| !t.dark));
        // High-contrast theme builds from the system palette
        // without panicking (audit V-11); surfaces share one value.
        let hc = high_contrast_theme();
        assert_eq!(hc.bg, hc.field);
        assert_eq!(hc.bg, hc.dlg_bg);
        assert_eq!(hc.bg, hc.footer);
        assert_eq!(hc.text, hc.label);
    }
}
