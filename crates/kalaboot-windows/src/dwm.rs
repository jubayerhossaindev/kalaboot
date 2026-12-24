//! DWM / dark title bar — 1:1 port of Rufus `darkmode.c`
//! (`InitDarkMode`, `SetDarkTitleBar`, `InitAccentColor`).
//!
//! Rufus: The Reliable USB Formatting Utility — Copyright © 2011-2025
//! Pete Batard <pete@akeo.ie>, GPLv3. This is an independent Rust
//! re-implementation of the same behaviour (not a copy of the C code);
//! see `NOTICE` for attribution.
//!
//! The implementation lives in [`crate::darkmode_ext`], which already
//! carries the real code: `uxtheme.dll` ordinals 133/135/136
//! (`AllowDarkModeForWindow` / `SetPreferredAppMode` /
//! `FlushMenuThemes`), all three `SetDarkTitleBar` branches
//! (`DwmSetWindowAttribute` on Win11, `SetWindowCompositionAttribute`
//! on Win10 1903+, `SetPropW("UseImmersiveDarkModeColors")` on Win10
//! 1809), `DwmGetColorizationColor` accent handling, `ChangeIconColor`
//! and the control subclass procedures. This module does **not**
//! duplicate any of that — it is the DWM-focused entry point:
//!
//! * the pure constants (uxtheme ordinals, `PreferredAppMode`
//!   values, the `DWMWA_USE_IMMERSIVE_DARK_MODE` attribute number)
//!   that compile on every platform and are unit-tested below;
//! * the single [`apply_dark_mode`] call the app uses, delegating to
//!   `darkmode_ext::apply_dark_mode` on Windows (which runs the full
//!   Rufus sequence: `InitDarkMode` + accent colour + title bar +
//!   per-control dark theme / subclassing). The granular wrappers
//!   below (`set_dark_title_bar`, `init_dark_mode`,
//!   `init_accent_color`) are the same sequence's individual steps
//!   and are called from `darkmode_ext::apply_dark_mode` /
//!   `init_and_set_dark_mode_for_main_dlg`, so they stay live
//!   instead of duplicating the implementation here.

/// `uxtheme.dll` ordinal 133: `AllowDarkModeForWindow(HWND, BOOL)`.
pub const UXTHEME_ORDINAL_ALLOW_DARK_MODE_FOR_WINDOW: u16 = 133;
/// `uxtheme.dll` ordinal 135: `SetPreferredAppMode(PreferredAppMode)`.
pub const UXTHEME_ORDINAL_SET_PREFERRED_APP_MODE: u16 = 135;
/// `uxtheme.dll` ordinal 136: `FlushMenuThemes()`.
pub const UXTHEME_ORDINAL_FLUSH_MENU_THEMES: u16 = 136;

/// `PreferredAppMode::Default` (0) — follow the system setting.
pub const PREFERRED_APP_MODE_DEFAULT: u32 = 0;
/// `PreferredAppMode::AllowDark` (1).
pub const PREFERRED_APP_MODE_ALLOW_DARK: u32 = 1;
/// `PreferredAppMode::ForceDark` (2) — what Rufus passes for dark.
pub const PREFERRED_APP_MODE_FORCE_DARK: u32 = 2;
/// `PreferredAppMode::ForceLight` (3) — what Rufus passes for light.
pub const PREFERRED_APP_MODE_FORCE_LIGHT: u32 = 3;

/// `DWMWA_USE_IMMERSIVE_DARK_MODE` (`dwmapi.h`, value 20) — the
/// attribute `SetDarkTitleBar` passes to `DwmSetWindowAttribute`
/// on Windows 11.
pub const DWMWA_USE_IMMERSIVE_DARK_MODE_VALUE: u32 = 20;

/// `WCA_USEDARKMODECOLORS` (`darkmode.h`, value 26) — the attribute
/// `SetDarkTitleBar` passes to `SetWindowCompositionAttribute` on
/// Windows 10 1903+.
pub const WCA_USEDARKMODECOLORS_VALUE: u32 = 26;

/// `PreferredAppMode` value Rufus passes to `SetPreferredAppMode`
/// (ordinal 135): `ForceDark` for dark, `ForceLight` for light.
/// Implemented as a lookup over the four enum values in order
/// (`Default`, `AllowDark`, `ForceDark`, `ForceLight` — Rufus
/// `darkmode.h`), so every value of the enum is accounted for here;
/// the dark/light choice only ever selects the two forced variants.
pub fn preferred_app_mode(dark: bool) -> u32 {
    const PREFERRED_APP_MODES: [u32; 4] = [
        PREFERRED_APP_MODE_DEFAULT,
        PREFERRED_APP_MODE_ALLOW_DARK,
        PREFERRED_APP_MODE_FORCE_DARK,
        PREFERRED_APP_MODE_FORCE_LIGHT,
    ];
    PREFERRED_APP_MODES[if dark { 2 } else { 3 }]
}

/// Windows-only DWM entry points (delegates to `darkmode_ext`).
#[cfg(windows)]
pub mod win {
    use crate::darkmode_ext::DarkModeError;
    use windows::Win32::Foundation::HWND;

    /// Apply the full Rufus dark-mode sequence to a window
    /// (`darkmode.c` `InitDarkMode` + `SetDarkTitleBar` +
    /// `SetDarkTheme` + per-control subclassing, via
    /// [`crate::darkmode_ext::apply_dark_mode`]).
    pub fn apply_dark_mode(hwnd: HWND, dark: bool) {
        crate::darkmode_ext::apply_dark_mode(hwnd, dark);
    }

    /// Rufus `SetDarkTitleBar` only (the three-branch DWM /
    /// composition-attribute / window-property implementation in
    /// `darkmode_ext`).
    pub fn set_dark_title_bar(hwnd: HWND, dark: bool) -> Result<(), DarkModeError> {
        crate::darkmode_ext::set_dark_title_bar(hwnd, dark)
    }

    /// Rufus `InitDarkMode` only (uxtheme ordinals 133/135/136 in
    /// `darkmode_ext`).
    pub fn init_dark_mode(hwnd: HWND, dark: bool) -> Result<(), DarkModeError> {
        crate::darkmode_ext::init_dark_mode(hwnd, dark)
    }

    /// Rufus `InitAccentColor` only (`DwmGetColorizationColor` in
    /// `darkmode_ext`). Returns whether the accent was usable (not
    /// too dark), like Rufus.
    pub fn init_accent_color() -> Result<bool, DarkModeError> {
        crate::darkmode_ext::init_accent_color()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uxtheme_ordinals_match_rufus() {
        assert_eq!(UXTHEME_ORDINAL_ALLOW_DARK_MODE_FOR_WINDOW, 133);
        assert_eq!(UXTHEME_ORDINAL_SET_PREFERRED_APP_MODE, 135);
        assert_eq!(UXTHEME_ORDINAL_FLUSH_MENU_THEMES, 136);
    }

    #[test]
    fn preferred_app_mode_values() {
        assert_eq!(PREFERRED_APP_MODE_DEFAULT, 0);
        assert_eq!(PREFERRED_APP_MODE_ALLOW_DARK, 1);
        assert_eq!(preferred_app_mode(true), PREFERRED_APP_MODE_FORCE_DARK);
        assert_eq!(preferred_app_mode(true), 2);
        assert_eq!(preferred_app_mode(false), PREFERRED_APP_MODE_FORCE_LIGHT);
        assert_eq!(preferred_app_mode(false), 3);
    }

    #[test]
    fn dwm_attribute_numbers() {
        assert_eq!(DWMWA_USE_IMMERSIVE_DARK_MODE_VALUE, 20);
        assert_eq!(WCA_USEDARKMODECOLORS_VALUE, 26);
    }

    /// Cross-check the attribute number against the real
    /// `windows` binding on Windows.
    #[cfg(windows)]
    #[test]
    fn dwm_attribute_matches_windows_rs() {
        use windows::Win32::Graphics::Dwm::DWMWA_USE_IMMERSIVE_DARK_MODE;
        assert_eq!(
            DWMWA_USE_IMMERSIVE_DARK_MODE.0,
            DWMWA_USE_IMMERSIVE_DARK_MODE_VALUE as i32
        );
    }

    /// The delegate entry points must not panic on a null window.
    #[cfg(windows)]
    #[test]
    fn windows_apply_dark_mode_does_not_panic() {
        use windows::Win32::Foundation::HWND;
        win::apply_dark_mode(HWND::default(), true);
        let _ = win::set_dark_title_bar(HWND::default(), true);
        let _ = win::init_dark_mode(HWND::default(), true);
        let _ = win::init_accent_color();
    }
}
