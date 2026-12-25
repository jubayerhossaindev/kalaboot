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
/// Pressed CANCEL background on black — the border colour (`#6E6E73`).
/// White text on it is 5.07:1 (WCAG AA pass).
pub const KB_CANCEL_PRESSED_BLACK: u32 = 0x6E_6E_73;
/// Pressed CANCEL background on white.
///
/// The old pressed value was the border colour `#767676`, but
/// `#111111` text on it is only 4.16:1 (WCAG 2.2 §1.4.3 FAIL —
/// audit `uiux-audit-color.md` V-02). This darker step keeps the
/// pressed look and puts white text at 6.90:1.
pub const KB_CANCEL_PRESSED_WHITE: u32 = 0x5A_5A_5A;
/// Text on a pressed CANCEL button, both modes (white).
pub const KB_ON_CANCEL_PRESSED: u32 = 0xFF_FF_FF;
/// Field label on black — Figma `--kb-label-black` (`#E3E3E8`,
/// 15.48:1 on `#0A0A0A`). `app.rs` used to paint labels with
/// `theme.text` (`#FFFFFF`); the token is the same contrast class
/// but keeps the Figma label colour available as a token.
pub const KB_LABEL_BLACK: u32 = 0xE3_E3_E8;
/// Field label on white — Figma `--kb-label-white` (`#27272A`,
/// 14.89:1 on `#FFFFFF`).
pub const KB_LABEL_WHITE: u32 = 0x27_27_2A;
/// Divider / separator line on black.
///
/// Figma `--kb-divider-black` (`#333336`) is 1.57:1 on `#0A0A0A` —
/// far below the WCAG 2.2 §1.4.11 non-text minimum of 3:1, so it
/// must never be painted as a separator (audit V-09). The divider
/// token is therefore the border colour, 3.90:1 on the background.
pub const KB_DIVIDER_BLACK: u32 = 0x6E_6E_73;
/// Divider / separator line on white. Figma `--kb-divider-white`
/// (`#D9D9DE`) is 1.41:1 on white (FAIL); the border colour is
/// 4.54:1.
pub const KB_DIVIDER_WHITE: u32 = 0x76_76_76;
/// Dialog background on black — the window background (`#0A0A0A`).
/// Figma `--kb-dlg-black` (`#161617`) never rendered anywhere (the
/// dialog erase painted `theme.bg`, the subclass painted `#202020` —
/// audit V-08); it is retired, and the dialog background is one
/// token per mode, identical to the window background.
pub const KB_DLG_BLACK: u32 = 0x0A_0A_0A;
/// Dialog background on white — the window background (`#FFFFFF`).
pub const KB_DLG_WHITE: u32 = 0xFF_FF_FF;
/// Footer band on black — the window background (`#0A0A0A`). Figma
/// `--kb-footer-black` (`#141414`) is 1.07:1 against the background,
/// i.e. indistinguishable from it, so the footer has no separate
/// band; its text sits on the background (audit V-09).
pub const KB_FOOTER_BLACK: u32 = 0x0A_0A_0A;
/// Footer band on white — the window background (`#FFFFFF`).
/// Figma `--kb-footer-white` (`#F4F4F5`) is 1.10:1 against white
/// and is retired for the same reason as the black one.
pub const KB_FOOTER_WHITE: u32 = 0xFF_FF_FF;
/// Disabled text on black (`#808080`). 5.01:1 on the background and
/// 4.31:1 on the field — above the 3:1 discernibility floor for
/// disabled controls. (The Rufus palette's `#808080` on its
/// `#383838` control background was 2.97:1, below the floor —
/// audit V-01; the KB field `#1C1C1E` fixes that.)
pub const KB_DISABLED_TEXT_BLACK: u32 = 0x80_80_80;
/// Disabled text on white (`#767676`). 4.54:1 on white, 4.13:1 on
/// the `#F4F4F5` field.
pub const KB_DISABLED_TEXT_WHITE: u32 = 0x76_76_76;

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
    /// Focus indicator colour. Read by the paint code:
    /// `darkmode_ext::render_button` and `winutil::draw_focus_ring`
    /// paint a solid ring in this colour (via [`focus_ring_color`],
    /// which falls back to white on surfaces where the token itself
    /// is below 3:1, e.g. the green START button). The old system
    /// `DrawFocusRect` dotted rect is no longer the indicator.
    pub focus: u32,
    pub track: u32,
    pub cancel_bg: u32,
    /// Pressed CANCEL background (V-02: white mode was 4.16:1).
    pub cancel_pressed_bg: u32,
    /// Text on a pressed CANCEL button.
    pub cancel_pressed_text: u32,
    /// Field label colour (Figma `--kb-label-*`).
    pub label: u32,
    /// Divider / separator line colour (≥ 3:1 against the background,
    /// WCAG 2.2 §1.4.11 — the Figma `#333336` / `#D9D9DE` values are
    /// retired, see [`KB_DIVIDER_BLACK`]).
    pub divider: u32,
    /// Dialog background — one token per mode, identical to `bg`
    /// (the Figma `#161617` value is retired, see [`KB_DLG_BLACK`]).
    pub dlg_bg: u32,
    /// Footer band — one token per mode, identical to `bg` (the
    /// Figma `#141414` / `#F4F4F5` values are retired, see
    /// [`KB_FOOTER_BLACK`]).
    pub footer: u32,
    /// Disabled text colour (≥ 3:1 against bg and field).
    pub disabled_text: u32,
    /// Danger / error fill (`KB_DANGER`, both modes).
    pub danger: u32,
    /// Warning header fill (`KB_WARNING`, both modes).
    pub warning: u32,
    /// Verify-line "OK" text: the light tint in dark mode, plain
    /// `KB_GREEN` in light mode (both ≥ 4.5:1 on their background).
    pub verify_ok: u32,
    /// Verify-line "failed" text: the light tint in dark mode, plain
    /// `KB_DANGER` in light mode.
    pub verify_err: u32,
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
            cancel_pressed_bg: KB_CANCEL_PRESSED_BLACK,
            cancel_pressed_text: KB_ON_CANCEL_PRESSED,
            label: KB_LABEL_BLACK,
            divider: KB_DIVIDER_BLACK,
            dlg_bg: KB_DLG_BLACK,
            footer: KB_FOOTER_BLACK,
            disabled_text: KB_DISABLED_TEXT_BLACK,
            danger: KB_DANGER,
            warning: KB_WARNING,
            verify_ok: KB_VERIFY_OK_DARK,
            verify_err: KB_VERIFY_ERR_DARK,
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
            cancel_pressed_bg: KB_CANCEL_PRESSED_WHITE,
            cancel_pressed_text: KB_ON_CANCEL_PRESSED,
            label: KB_LABEL_WHITE,
            divider: KB_DIVIDER_WHITE,
            dlg_bg: KB_DLG_WHITE,
            footer: KB_FOOTER_WHITE,
            disabled_text: KB_DISABLED_TEXT_WHITE,
            danger: KB_DANGER,
            warning: KB_WARNING,
            verify_ok: KB_GREEN,
            verify_err: KB_DANGER,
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

/// WCAG 2.2 relative luminance of a `0xRRGGBB` colour (linearisation
/// threshold 0.04045).
pub fn relative_luminance(rgb: u32) -> f64 {
    let channel = |c: u32| {
        let s = (c as f64) / 255.0;
        if s <= 0.04045 {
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

/// WCAG 2.2 contrast ratio between two `0xRRGGBB` colours.
pub fn contrast_ratio(a: u32, b: u32) -> f64 {
    let (x, y) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if x >= y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

/// Runtime WCAG 2.2 gate for a resolved theme: every token pair
/// that the unit tests pin down, as a predicate. `set_kb_theme`
/// debug-asserts this at registration time, so a future token
/// change that breaks the contrast contract fails loudly in
/// development instead of silently shipping an unreadable theme.
/// (The unit tests in this file pin the same pairs with exact
/// ratios; this is their runtime mirror, not a replacement.)
pub fn theme_meets_wcag(theme: &Theme) -> bool {
    let text_4_5 = contrast_ratio(theme.text, theme.bg) >= 4.5
        && contrast_ratio(theme.text, theme.field) >= 4.5
        && contrast_ratio(theme.muted, theme.bg) >= 4.5
        && contrast_ratio(theme.label, theme.bg) >= 4.5
        && contrast_ratio(theme.cancel_pressed_text, theme.cancel_pressed_bg) >= 4.5
        && contrast_ratio(theme.verify_ok, theme.bg) >= 4.5
        && contrast_ratio(theme.verify_err, theme.bg) >= 4.5
        && contrast_ratio(KB_TEXT_BLACK, theme.danger) >= 4.5
        && contrast_ratio(KB_TEXT_WHITE, theme.warning) >= 4.5
        && contrast_ratio(theme.logo, theme.bg) >= 4.5;
    let non_text_3 = contrast_ratio(theme.border, theme.field) >= 3.0
        && contrast_ratio(theme.border, theme.bg) >= 3.0
        && contrast_ratio(theme.border, theme.cancel_bg) >= 3.0
        && contrast_ratio(theme.divider, theme.bg) >= 3.0
        && contrast_ratio(theme.focus, theme.bg) >= 3.0
        && contrast_ratio(theme.focus, theme.field) >= 3.0
        && contrast_ratio(KB_GREEN, theme.track) >= 3.0
        && contrast_ratio(theme.danger, theme.track) >= 3.0
        && contrast_ratio(theme.disabled_text, theme.bg) >= 3.0
        && contrast_ratio(theme.disabled_text, theme.field) >= 3.0;
    let single_token = theme.dlg_bg == theme.bg && theme.footer == theme.bg;
    text_4_5 && non_text_3 && single_token
}

/// Focus-ring colour for a control sitting on `surface_rgb`.
///
/// WCAG 2.2 §1.4.11 / §2.4.7: the focus indicator needs ≥ 3:1 against
/// the surface next to it. The theme's focus token passes on the
/// window background and on fields in both modes, but **not** on the
/// green START button (`#4DA3FF` on `#0B6E2F` is 2.43:1, `#005FCC`
/// is 1.07:1 — audit V-03). So: use the focus token when it passes,
/// otherwise fall back to whichever of white / near-black passes —
/// white wins on green in both modes (6.39:1). The ring this returns
/// is therefore verifiably ≥ 3:1 on every surface the app paints.
pub fn focus_ring_color(theme: &Theme, surface_rgb: u32) -> u32 {
    if contrast_ratio(theme.focus, surface_rgb) >= 3.0 {
        return theme.focus;
    }
    let white = contrast_ratio(KB_TEXT_BLACK, surface_rgb);
    let black = contrast_ratio(KB_TEXT_WHITE, surface_rgb);
    if white >= black {
        KB_TEXT_BLACK
    } else {
        KB_TEXT_WHITE
    }
}

/// Progress-bar state, as the paint code sees it (audit V-04 / V-05).
/// The mapping from the app's `Status` lives in C2 (`app.rs`):
/// `Ready` → [`ProgressState::Idle`], `Verified` / `Done` →
/// [`ProgressState::Complete`], `VerifyFailed` / `Error` / blocked →
/// [`ProgressState::Error`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProgressState {
    /// Idle / READY: the bar is empty (0%), not full green. A full
    /// green bar before anything ran is a false success signal —
    /// Rufus idle shows an empty dark track with "READY" (video
    /// analysis f_009), and so does Figma (`--pct:0%`).
    Idle,
    /// Work in progress, `0.0..=1.0` (clamped by [`progress_paint`]).
    Fraction(f32),
    /// Finished successfully: full green bar (Rufus keeps the bar
    /// full green after a checksum, f_053).
    Complete,
    /// Error / blocked: full **red** fill with a red border (Figma
    /// `.progress.blocked .fill { background: var(--kb-danger) }`).
    Error,
}

/// What the progress bar paints: fill fraction and colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgressPaint {
    /// Fill fraction, `0.0..=1.0`.
    pub fraction: f32,
    /// Fill colour (`KB_GREEN`, or `KB_DANGER` for [`ProgressState::Error`]).
    pub fill: u32,
    /// Border colour (theme border, or `KB_DANGER` for errors).
    pub border: u32,
}

/// Resolve a [`ProgressState`] to concrete paint values.
pub fn progress_paint(theme: &Theme, state: ProgressState) -> ProgressPaint {
    match state {
        ProgressState::Idle => ProgressPaint {
            fraction: 0.0,
            fill: KB_GREEN,
            border: theme.border,
        },
        ProgressState::Fraction(f) => ProgressPaint {
            fraction: f.clamp(0.0, 1.0),
            fill: KB_GREEN,
            border: theme.border,
        },
        ProgressState::Complete => ProgressPaint {
            fraction: 1.0,
            fill: KB_GREEN,
            border: theme.border,
        },
        ProgressState::Error => ProgressPaint {
            fraction: 1.0,
            fill: KB_DANGER,
            border: KB_DANGER,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2.2 §1.4.11: non-text UI components (field borders, focus
    /// indicators) need at least 3:1 against adjacent colours.
    #[test]
    fn field_borders_meet_3_to_1() {
        // Border against the field it outlines, and against the window
        // background (the separator line is painted in the border colour).
        assert!(contrast_ratio(KB_BORDER_BLACK, KB_FIELD_BLACK) >= 3.0);
        assert!(contrast_ratio(KB_BORDER_BLACK, KB_BG_BLACK) >= 3.0);
        assert!(contrast_ratio(KB_BORDER_WHITE, KB_FIELD_WHITE) >= 3.0);
        assert!(contrast_ratio(KB_BORDER_WHITE, KB_BG_WHITE) >= 3.0);
    }

    /// WCAG 2.2 §1.4.3: normal text at least 4.5:1.
    #[test]
    fn text_meets_4_5_to_1() {
        assert!(contrast_ratio(KB_TEXT_BLACK, KB_FIELD_BLACK) >= 4.5);
        assert!(contrast_ratio(KB_TEXT_BLACK, KB_BG_BLACK) >= 4.5);
        assert!(contrast_ratio(KB_TEXT_WHITE, KB_FIELD_WHITE) >= 4.5);
        assert!(contrast_ratio(KB_TEXT_WHITE, KB_BG_WHITE) >= 4.5);
        assert!(contrast_ratio(KB_MUTED_BLACK, KB_BG_BLACK) >= 4.5);
        assert!(contrast_ratio(KB_MUTED_WHITE, KB_BG_WHITE) >= 4.5);
        assert!(contrast_ratio(KB_ON_GREEN, KB_GREEN) >= 4.5);
    }

    /// Focus indicators at least 3:1 against the background (§1.4.11).
    #[test]
    fn focus_indicators_meet_3_to_1() {
        assert!(contrast_ratio(KB_FOCUS_DARK, KB_BG_BLACK) >= 3.0);
        assert!(contrast_ratio(KB_FOCUS, KB_BG_WHITE) >= 3.0);
    }

    /// Verify-line text in dark mode must use the light tints, not
    /// `KB_GREEN` / `KB_DANGER` (3.10:1 / 3.45:1 on black — FAIL).
    #[test]
    fn verify_dark_tints_meet_4_5_to_1() {
        assert!(contrast_ratio(KB_VERIFY_OK_DARK, KB_BG_BLACK) >= 4.5);
        assert!(contrast_ratio(KB_VERIFY_ERR_DARK, KB_BG_BLACK) >= 4.5);
        // And the plain tokens really do fail there (the test guards
        // the fix, not the palette).
        assert!(contrast_ratio(KB_GREEN, KB_BG_BLACK) < 4.5);
        assert!(contrast_ratio(KB_DANGER, KB_BG_BLACK) < 4.5);
    }

    /// Progress fill vs track, both modes (§1.4.11, ≥ 3:1).
    #[test]
    fn progress_fill_vs_track_meets_3_to_1() {
        assert!(contrast_ratio(KB_GREEN, KB_TRACK_BLACK) >= 3.0);
        assert!(contrast_ratio(KB_GREEN, KB_TRACK_WHITE) >= 3.0);
    }

    /// Pressed CANCEL text, both modes (§1.4.3, ≥ 4.5:1) — audit
    /// V-02. White mode used to be `#111111` on `#767676` (4.16:1,
    /// FAIL); the pressed background is now `#5A5A5A` with white
    /// text (6.90:1).
    #[test]
    fn pressed_cancel_text_meets_4_5_to_1() {
        for theme in [Theme::black(), Theme::white()] {
            assert!(
                contrast_ratio(theme.cancel_pressed_text, theme.cancel_pressed_bg) >= 4.5,
                "pressed CANCEL {:?}: {}",
                theme.dark,
                contrast_ratio(theme.cancel_pressed_text, theme.cancel_pressed_bg)
            );
        }
        // The old white-mode pair really did fail (the test guards
        // the fix, not the palette).
        assert!(contrast_ratio(0x11_11_11, 0x76_76_76) < 4.5);
    }

    /// Disabled button text: white on `#6E6E6E` is 5.10:1, not the
    /// 5.74:1 the doc used to claim (audit V-10 — 5.74:1 is white on
    /// `#C81E1E`). Still a pass, but the number is now exact.
    #[test]
    fn disabled_text_ratio_is_5_10_to_1() {
        let ratio = contrast_ratio(KB_TEXT_BLACK, KB_DISABLED);
        assert!((ratio - 5.10).abs() < 0.05, "ratio is {ratio:.2}");
        assert!(ratio >= 4.5);
    }

    /// Disabled text stays readable (≥ 3:1 discernibility floor) on
    /// the background and the field, both modes.
    #[test]
    fn disabled_text_meets_3_to_1_floor() {
        for theme in [Theme::black(), Theme::white()] {
            assert!(contrast_ratio(theme.disabled_text, theme.bg) >= 3.0);
            assert!(contrast_ratio(theme.disabled_text, theme.field) >= 3.0);
        }
    }

    /// Label / divider / dialog / footer tokens: labels are text
    /// (≥ 4.5:1), dividers are UI components (≥ 3:1 against the
    /// background), dialog and footer are the window background
    /// (one token per mode, audit V-08 / V-09).
    #[test]
    fn label_divider_dialog_footer_tokens() {
        for theme in [Theme::black(), Theme::white()] {
            assert!(contrast_ratio(theme.label, theme.bg) >= 4.5);
            assert!(contrast_ratio(theme.divider, theme.bg) >= 3.0);
            assert_eq!(theme.dlg_bg, theme.bg);
            assert_eq!(theme.footer, theme.bg);
        }
        // The retired Figma divider values really do fail §1.4.11.
        assert!(contrast_ratio(0x33_33_36, KB_BG_BLACK) < 3.0);
        assert!(contrast_ratio(0xD9_D9_DE, KB_BG_WHITE) < 3.0);
    }

    /// Focus-ring colour is verifiably ≥ 3:1 on every surface the
    /// app paints (audit V-03): background, field, CANCEL, and the
    /// green START button — where the raw token fails (2.43:1 dark,
    /// 1.07:1 light) and the fallback must be white (6.39:1).
    #[test]
    fn focus_ring_color_meets_3_to_1_everywhere() {
        for theme in [Theme::black(), Theme::white()] {
            for surface in [theme.bg, theme.field, theme.cancel_bg, KB_GREEN] {
                let ring = focus_ring_color(&theme, surface);
                assert!(
                    contrast_ratio(ring, surface) >= 3.0,
                    "dark={} surface={surface:#08X} ring={ring:#08X}",
                    theme.dark
                );
            }
            // On plain surfaces the token itself is used, not the fallback.
            assert_eq!(focus_ring_color(&theme, theme.bg), theme.focus);
            assert_eq!(focus_ring_color(&theme, theme.field), theme.focus);
            // On green START the fallback is white in both modes.
            assert_eq!(focus_ring_color(&theme, KB_GREEN), KB_TEXT_BLACK);
        }
    }

    /// Progress paint values (audit V-04 / V-05): idle is empty,
    /// complete is full green, error is full red with a red border.
    #[test]
    fn progress_paint_states() {
        let theme = Theme::black();
        let idle = progress_paint(&theme, ProgressState::Idle);
        assert_eq!(idle.fraction, 0.0);
        assert_eq!(idle.fill, KB_GREEN);
        let working = progress_paint(&theme, ProgressState::Fraction(0.222));
        assert!((working.fraction - 0.222).abs() < 0.001);
        assert_eq!(working.fill, KB_GREEN);
        let over = progress_paint(&theme, ProgressState::Fraction(1.5));
        assert_eq!(over.fraction, 1.0);
        let done = progress_paint(&theme, ProgressState::Complete);
        assert_eq!((done.fraction, done.fill), (1.0, KB_GREEN));
        let err = progress_paint(&theme, ProgressState::Error);
        assert_eq!(
            (err.fraction, err.fill, err.border),
            (1.0, KB_DANGER, KB_DANGER)
        );
        // Error fill is distinguishable from the track (§1.4.11).
        assert!(contrast_ratio(KB_DANGER, KB_TRACK_BLACK) >= 3.0);
        assert!(contrast_ratio(KB_DANGER, KB_TRACK_WHITE) >= 3.0);
    }

    /// Verify-line colours resolved per mode: dark tints in dark
    /// mode, plain tokens in light mode — all ≥ 4.5:1 on their
    /// background.
    #[test]
    fn verify_line_colors_resolved_per_mode() {
        let dark = Theme::black();
        assert_eq!(dark.verify_ok, KB_VERIFY_OK_DARK);
        assert_eq!(dark.verify_err, KB_VERIFY_ERR_DARK);
        assert!(contrast_ratio(dark.verify_ok, dark.bg) >= 4.5);
        assert!(contrast_ratio(dark.verify_err, dark.bg) >= 4.5);
        let light = Theme::white();
        assert_eq!(light.verify_ok, KB_GREEN);
        assert_eq!(light.verify_err, KB_DANGER);
        assert!(contrast_ratio(light.verify_ok, light.bg) >= 4.5);
        assert!(contrast_ratio(light.verify_err, light.bg) >= 4.5);
    }

    /// Runtime gate: both resolved themes pass the WCAG contract,
    /// and a theme with a broken pair (e.g. the old pressed-CANCEL
    /// white-mode pair) fails it.
    #[test]
    fn runtime_wcag_gate() {
        assert!(theme_meets_wcag(&Theme::black()));
        assert!(theme_meets_wcag(&Theme::white()));
        let mut broken = Theme::white();
        broken.cancel_pressed_bg = 0x76_76_76;
        broken.cancel_pressed_text = 0x11_11_11;
        assert!(!theme_meets_wcag(&broken));
        let mut broken_divider = Theme::black();
        broken_divider.divider = 0x33_33_36;
        assert!(!theme_meets_wcag(&broken_divider));
    }
}
