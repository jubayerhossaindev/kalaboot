//! KalaBoot design tokens — single source of truth.
//!
//! Source: `docs/ui/design-tokens.md` (KB-UI-05 / KB-UI-08 / KB-UI-20).
//! Only `#0B6E2F` is ever used for START / progress. White text on it is
//! 6.39:1 (WCAG AA pass). The banned greens (`#00BD23`, `#239654`,
//! `#009238`, `#2FFF7C`, `#22C55E`, …) must never appear anywhere.
//!
//! Same non-Windows note as `state.rs`: on Linux this module is
//! compiled only for tests, so the token palette reads as dead code
//! there; silenced Windows-only, live and linted on Windows.
#![cfg_attr(not(windows), allow(dead_code))]

/// Green — START button and the filled part of the progress bar, both themes.
pub const KB_GREEN: u32 = 0x0B_6E_2F;
/// Pressed START button — `--kb-green-700` tonal step (design-tokens.md).
pub const KB_GREEN_PRESSED: u32 = 0x09_5A_27;
/// White text on green.
pub const KB_ON_GREEN: u32 = 0xFF_FF_FF;
/// Black-mode background.
pub const KB_BG_BLACK: u32 = 0x0A_0A_0A;
/// White-mode background.
pub const KB_BG_WHITE: u32 = 0xFF_FF_FF;
/// Black-mode field background.
pub const KB_FIELD_BLACK: u32 = 0x1C_1C_1E;
/// White-mode field background.
pub const KB_FIELD_WHITE: u32 = 0xFF_FF_FF;
/// Black-mode text.
pub const KB_TEXT_BLACK: u32 = 0xFF_FF_FF;
/// White-mode text.
pub const KB_TEXT_WHITE: u32 = 0x11_11_11;
/// Muted text on black — Figma `--muted` (`#C7C7CC`).
pub const KB_MUTED_BLACK: u32 = 0xC7_C7_CC;
/// Muted text on white — Figma `--muted` (`#3F3F46`).
pub const KB_MUTED_WHITE: u32 = 0x3F_3F_46;
/// Field border on black — Figma `--border` (`#6E6E73`).
///
/// `#6E6E73` on the `#1C1C1E` field is 3.36:1 and on the `#0A0A0A`
/// background 3.90:1 — both above the WCAG 2.2 non-text 3:1 minimum.
/// The old `#757575` was 3.69:1 / 4.30:1.
pub const KB_BORDER_BLACK: u32 = 0x6E_6E_73;
/// Field border on white.
///
/// `#767676` on white is 4.54:1 — above the WCAG 2.2 non-text 3:1
/// minimum. The old `#9A9A9A` was only 2.81:1 (FAIL, fixed 2026-12-24).
pub const KB_BORDER_WHITE: u32 = 0x76_76_76;
/// Focus indicator (light theme value; dark theme uses `#4DA3FF`).
pub const KB_FOCUS: u32 = 0x00_5F_CC;
/// Focus indicator on black.
pub const KB_FOCUS_DARK: u32 = 0x4D_A3_FF;
/// Danger / error / wrong-disk panel. White text on it is 5.74:1 (AA).
pub const KB_DANGER: u32 = 0xC8_1E_1E;
/// Warning. `#111111` text on it is 11.82:1 (AAA).
pub const KB_WARNING: u32 = 0xFF_C4_00;
/// Verify-line "OK" text on a black background. `KB_GREEN` (`#0B6E2F`)
/// as text on `#0A0A0A` is only 3.10:1 (WCAG normal-text FAIL), so the
/// dark-mode verify line uses this light tint instead: 11.04:1.
pub const KB_VERIFY_OK_DARK: u32 = 0x7E_D4_91;
/// Verify-line "failed" text on a black background. `KB_DANGER`
/// (`#C81E1E`) as text on `#0A0A0A` is only 3.45:1 (FAIL); this light
/// tint is 8.67:1. Light mode keeps `KB_GREEN` / `KB_DANGER` (both
/// pass on white).
pub const KB_VERIFY_ERR_DARK: u32 = 0xFF_8A_80;
/// Info. Reserved token (design-tokens.md `--kb-info`); no info-coloured
/// text is painted yet, so this is kept for the token palette, not removed.
#[allow(dead_code)]
pub const KB_INFO: u32 = 0x00_5F_CC;
/// Disabled control (never used for text).
pub const KB_DISABLED: u32 = 0x6E_6E_6E;
/// Progress-bar track on black — Figma `--field` is `#1C1C1E`, but the
/// track must read as a separate component from the green fill
/// (WCAG 2.2 §1.4.11, ≥ 3:1): pure black is 3.29:1 against `#0B6E2F`.
pub const KB_TRACK_BLACK: u32 = 0x00_00_00;
/// Progress-bar track on white — Figma `--field` (`#FFFFFF`); the
/// 1 px border keeps the track visible, and the fill is 6.39:1
/// against it.
pub const KB_TRACK_WHITE: u32 = 0xFF_FF_FF;
/// CANCEL button background on black — Figma `--field2` (`#242426`).
pub const KB_CANCEL_BLACK: u32 = 0x24_24_26;
/// CANCEL button background on white — Figma `--field2` (`#F4F4F5`).
pub const KB_CANCEL_WHITE: u32 = 0xF4_F4_F5;

/// App version — single source (KB-UI-14): the `kalaboot-windows`
/// package version in `Cargo.toml`, not a second hard-coded string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Theme mode. Default is System (follows the OS light/dark setting);
/// the user can override to Black or White.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Black,
    White,
}

impl ThemeMode {
    /// Next mode in the toggle cycle: System → Black → White → System.
    pub fn next(self) -> ThemeMode {
        match self {
            ThemeMode::System => ThemeMode::Black,
            ThemeMode::Black => ThemeMode::White,
            ThemeMode::White => ThemeMode::System,
        }
    }

    /// UI label for the theme mode (`"System"`, `"Black"`, `"White"`).
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::System => "System",
            ThemeMode::Black => "Black",
            ThemeMode::White => "White",
        }
    }
}

/// Resolved (concrete) theme colours for one mode.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub bg: u32,
    pub field: u32,
    pub text: u32,
    /// Muted (secondary) text — subtitle, status line, footer, log.
    pub muted: u32,
    pub border: u32,
    /// Focus indicator colour. Part of the resolved-theme contract;
    /// `DrawFocusRect` paints the system focus rect, so this is not
    /// read by the paint code yet.
    #[allow(dead_code)]
    pub focus: u32,
    pub track: u32,
    pub cancel_bg: u32,
    /// Crow-logo colour: white on black, black on white.
    pub logo: u32,
}

impl Theme {
    /// The resolved KalaBoot black theme (dark background, white text and crow logo).
    pub fn black() -> Theme {
        Theme {
            dark: true,
            bg: KB_BG_BLACK,
            field: KB_FIELD_BLACK,
            text: KB_TEXT_BLACK,
            muted: KB_MUTED_BLACK,
            border: KB_BORDER_BLACK,
            focus: KB_FOCUS_DARK,
            track: KB_TRACK_BLACK,
            cancel_bg: KB_CANCEL_BLACK,
            logo: 0xFF_FF_FF,
        }
    }

    /// The resolved KalaBoot white theme (light background, dark text and crow logo).
    pub fn white() -> Theme {
        Theme {
            dark: false,
            bg: KB_BG_WHITE,
            field: KB_FIELD_WHITE,
            text: KB_TEXT_WHITE,
            muted: KB_MUTED_WHITE,
            border: KB_BORDER_WHITE,
            focus: KB_FOCUS,
            track: KB_TRACK_WHITE,
            cancel_bg: KB_CANCEL_WHITE,
            logo: 0x00_00_00,
        }
    }

    /// Resolve a [`ThemeMode`] against "is the OS in dark mode?".
    pub fn resolve(mode: ThemeMode, os_dark: bool) -> Theme {
        match mode {
            ThemeMode::Black => Theme::black(),
            ThemeMode::White => Theme::white(),
            ThemeMode::System => {
                if os_dark {
                    Theme::black()
                } else {
                    Theme::white()
                }
            }
        }
    }
}

/// Convert a `0xRRGGBB` token to a Win32 `COLORREF` (`0x00BBGGRR`).
pub fn colorref(rgb: u32) -> u32 {
    let r = (rgb >> 16) & 0xFF;
    let g = (rgb >> 8) & 0xFF;
    let b = rgb & 0xFF;
    (b << 16) | (g << 8) | r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG relative luminance of a `0xRRGGBB` colour.
    fn luminance(rgb: u32) -> f64 {
        let channel = |c: u32| {
            let s = (c as f64) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        let r = channel((rgb >> 16) & 0xFF);
        let g = channel((rgb >> 8) & 0xFF);
        let b = channel(rgb & 0xFF);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// WCAG contrast ratio between two `0xRRGGBB` colours.
    fn contrast(a: u32, b: u32) -> f64 {
        let (hi, lo) = {
            let (x, y) = (luminance(a), luminance(b));
            if x >= y {
                (x, y)
            } else {
                (y, x)
            }
        };
        (hi + 0.05) / (lo + 0.05)
    }

    /// WCAG 2.2 §1.4.11: non-text UI components (field borders, focus
    /// indicators) need at least 3:1 against adjacent colours.
    #[test]
    fn field_borders_meet_3_to_1() {
        // Border against the field it outlines, and against the window
        // background (the separator line is painted in the border colour).
        assert!(contrast(KB_BORDER_BLACK, KB_FIELD_BLACK) >= 3.0);
        assert!(contrast(KB_BORDER_BLACK, KB_BG_BLACK) >= 3.0);
        assert!(contrast(KB_BORDER_WHITE, KB_FIELD_WHITE) >= 3.0);
        assert!(contrast(KB_BORDER_WHITE, KB_BG_WHITE) >= 3.0);
    }

    /// WCAG 2.2 §1.4.3: normal text at least 4.5:1.
    #[test]
    fn text_meets_4_5_to_1() {
        assert!(contrast(KB_TEXT_BLACK, KB_FIELD_BLACK) >= 4.5);
        assert!(contrast(KB_TEXT_BLACK, KB_BG_BLACK) >= 4.5);
        assert!(contrast(KB_TEXT_WHITE, KB_FIELD_WHITE) >= 4.5);
        assert!(contrast(KB_TEXT_WHITE, KB_BG_WHITE) >= 4.5);
        assert!(contrast(KB_MUTED_BLACK, KB_BG_BLACK) >= 4.5);
        assert!(contrast(KB_MUTED_WHITE, KB_BG_WHITE) >= 4.5);
        assert!(contrast(KB_ON_GREEN, KB_GREEN) >= 4.5);
    }

    /// Focus indicators at least 3:1 against the background (§1.4.11).
    #[test]
    fn focus_indicators_meet_3_to_1() {
        assert!(contrast(KB_FOCUS_DARK, KB_BG_BLACK) >= 3.0);
        assert!(contrast(KB_FOCUS, KB_BG_WHITE) >= 3.0);
    }

    /// Verify-line text in dark mode must use the light tints, not
    /// `KB_GREEN` / `KB_DANGER` (3.10:1 / 3.45:1 on black — FAIL).
    #[test]
    fn verify_dark_tints_meet_4_5_to_1() {
        assert!(contrast(KB_VERIFY_OK_DARK, KB_BG_BLACK) >= 4.5);
        assert!(contrast(KB_VERIFY_ERR_DARK, KB_BG_BLACK) >= 4.5);
        // And the plain tokens really do fail there (the test guards
        // the fix, not the palette).
        assert!(contrast(KB_GREEN, KB_BG_BLACK) < 4.5);
        assert!(contrast(KB_DANGER, KB_BG_BLACK) < 4.5);
    }

    /// Progress fill vs track, both modes (§1.4.11, ≥ 3:1).
    #[test]
    fn progress_fill_vs_track_meets_3_to_1() {
        assert!(contrast(KB_GREEN, KB_TRACK_BLACK) >= 3.0);
        assert!(contrast(KB_GREEN, KB_TRACK_WHITE) >= 3.0);
    }
}
