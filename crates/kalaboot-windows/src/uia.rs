//! UI Automation + window placement + language menu — 1:1 port of the
//! Rufus `ui.c` pieces that `app.rs` does not already cover (GPLv3).
//!
//! Rufus `ui.c` only has one real accessibility hook:
//! `SetAccessibleName` — it sets the control text and, via COM
//! `IAccPropServices`, the MSAA `Name` property (`Name_Property_GUID`,
//! `OBJID_CLIENT` / `CHILDID_SELF`). Rufus does NOT implement a full
//! `IRawElementProviderSimple` / `WM_GETOBJECT` provider for its custom
//! progress bar or owner-drawn buttons: the standard controls expose
//! themselves through MSAA/UIA automatically, and the custom progress bar
//! is a plain `msctls_progress32` whose value screen readers read via
//! `PBM_GETPOS`.
//!
//! KalaBoot goes one step further than Rufus here, because its progress
//! bar is a custom-drawn window (`app.rs` `KalaBootProgress`) and its
//! START / CANCEL buttons are owner-drawn — neither exposes a value or
//! an Invoke pattern through the default providers. This module therefore
//! ships a real `IRawElementProviderSimple` implementation
//! ([`KalaBootProvider`], via `windows::core::implement`) plus the
//! `WM_GETOBJECT` subclass wiring ([`subclass_accessible_button`],
//! [`handle_wm_getobject`]), on top of the faithful Rufus port:
//!
//! * the pure UIA-facing model — which controls expose what (role,
//!   accessible name, progress value, pattern ids, property values),
//! * window position/size persistence (Rufus itself does NOT persist
//!   the window position — it centres the dialog with `CenterDialog`,
//!   `stdlg.c` — so the settings format here is KalaBoot's own, built
//!   on the same centring geometry),
//! * the language menu — Rufus `ShowLanguageMenu` (`ui.c`): menu-entry
//!   building (including the RTL embedding fix-up) and the vertical
//!   adjust computation, as pure functions, plus the real popup
//!   ([`show_language_menu`]).
//!
//! Pure Rust except for the `#[cfg(windows)]` items; unit-tested on Linux.

/// Kind of control, for UIA role / accessible-name decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiaControlKind {
    /// Push button (START, CANCEL, SELECT, …).
    Button,
    /// Owner-drawn toolbar button (save log, hash, language, …).
    ToolbarButton,
    /// Combo box (device, file system, …).
    ComboBox,
    /// Edit control (volume label, log).
    Edit,
    /// Progress bar (`msctls_progress32`).
    ProgressBar,
}

/// UIA control-type name Rufus' controls surface as. Standard Win32
/// controls expose these automatically via MSAA/UIA; the names here are
/// what a screen reader sees (Rufus relies on the default providers —
/// there is no custom `IRawElementProviderSimple` in Rufus).
pub fn uia_control_type(kind: UiaControlKind) -> &'static str {
    match kind {
        UiaControlKind::Button | UiaControlKind::ToolbarButton => "Button",
        UiaControlKind::ComboBox => "ComboBox",
        UiaControlKind::Edit => "Edit",
        UiaControlKind::ProgressBar => "ProgressBar",
    }
}

/// Does this control kind expose a numeric value to UIA? Only the
/// progress bar does (readers get it via `PBM_GETPOS` / `RangeValue`).
pub fn uia_exposes_value(kind: UiaControlKind) -> bool {
    matches!(kind, UiaControlKind::ProgressBar)
}

/// The UIA control kind a Win32 window class is. Standard controls
/// (`ComboBox`, `Edit`) expose themselves through the default MSAA/UIA
/// provider and need no custom provider; owner-drawn buttons and the
/// custom progress bar (`KalaBootProgress`, `msctls_progress32`) do.
/// Class names compare case-insensitively — `GetClassNameW` returns
/// the name as registered (`"Button"`, not `"BUTTON"`).
/// [`subclass_accessible_control`] uses this to refuse standard
/// controls by their real class.
pub fn uia_kind_from_class_name(class: &str) -> Option<UiaControlKind> {
    if class.eq_ignore_ascii_case("Button") {
        Some(UiaControlKind::Button)
    } else if class.eq_ignore_ascii_case("ToolbarWindow32") {
        Some(UiaControlKind::ToolbarButton)
    } else if class.eq_ignore_ascii_case("ComboBox") {
        Some(UiaControlKind::ComboBox)
    } else if class.eq_ignore_ascii_case("Edit") {
        Some(UiaControlKind::Edit)
    } else if class.eq_ignore_ascii_case("msctls_progress32")
        || class.eq_ignore_ascii_case("KalaBootProgress")
    {
        Some(UiaControlKind::ProgressBar)
    } else {
        None
    }
}

/// Clamp a progress value to a UIA `RangeValue` percent (0–100), the
/// same clamping Rufus `UpdateProgress` applies to the bar.
pub fn progress_percent(done: u64, total: u64) -> u8 {
    if total == 0 {
        0
    } else {
        ((done as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as u8
    }
}

/// Accessible name for a control. Rufus `SetAccessibleName(hCtrl, name)`
/// sets the control's text and its MSAA `Name` property to `name`; when
/// no name is given the control keeps its visible text (`fallback`).
/// Returns the name a screen reader will announce.
pub fn accessible_name(name: Option<&str>, fallback: &str) -> String {
    match name {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => fallback.to_string(),
    }
}

/// The accessible names Rufus assigns in `ui.c` (`SetAccessibleName`
/// calls) — the toolbar buttons and the bad-blocks pass selector have
/// no visible text, so they need explicit names. The `MSG_*` keys are
/// Rufus message IDs; the English strings are the `en-US` values from
/// `locales.rs` (kept here so this module stays standalone).
pub fn rufus_toolbar_accessible_names() -> [(&'static str, &'static str); 6] {
    [
        ("save_toolbar", "Save log"),                                  // MSG_313
        ("hash_toolbar", "SHA-256"),                                   // MSG_314
        ("multi_toolbar", "Select language"),                          // MSG_315
        ("nb_passes", "Number of passes"),                             // MSG_316
        ("advanced_device_toolbar", "Show advanced drive properties"), // MSG_119
        ("advanced_format_toolbar", "Show advanced format options"),   // MSG_120
    ]
}

/// Look up one Rufus toolbar accessible name by its control key
/// (`"save_toolbar"`, `"hash_toolbar"`, …). `None` for anything else —
/// display names (including localized ones) are not keys.
/// [`set_accessible_name_no_text`] resolves keys through this, so a
/// caller may pass a Rufus key instead of a display name.
pub fn rufus_toolbar_accessible_name(key: &str) -> Option<&'static str> {
    rufus_toolbar_accessible_names()
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
}

// ---------------------------------------------------------------------------
// UIA provider model — the values [`KalaBootProvider`] reports, as pure
// functions (the COM implementation in `win32_impl` delegates to these
// decisions; the property/pattern IDs are the documented UIA values,
// identical to `windows::Win32::UI::Accessibility::UIA_*`).
// ---------------------------------------------------------------------------

/// `UIA_NamePropertyId` (30005).
pub const UIA_NAME_PROPERTY_ID: u32 = 30005;
/// `UIA_ControlTypePropertyId` (30003).
pub const UIA_CONTROL_TYPE_PROPERTY_ID: u32 = 30003;
/// `UIA_IsEnabledPropertyId` (30010).
pub const UIA_IS_ENABLED_PROPERTY_ID: u32 = 30010;
/// `UIA_RangeValueValuePropertyId` (30047).
pub const UIA_RANGE_VALUE_VALUE_PROPERTY_ID: u32 = 30047;
/// `UIA_RangeValueMinimumPropertyId` (30049).
pub const UIA_RANGE_VALUE_MINIMUM_PROPERTY_ID: u32 = 30049;
/// `UIA_RangeValueMaximumPropertyId` (30050).
pub const UIA_RANGE_VALUE_MAXIMUM_PROPERTY_ID: u32 = 30050;
/// `UIA_ButtonControlTypeId` (50000).
pub const UIA_BUTTON_CONTROL_TYPE_ID: i32 = 50000;
/// `UIA_ProgressBarControlTypeId` (50012).
pub const UIA_PROGRESS_BAR_CONTROL_TYPE_ID: i32 = 50012;
/// `UIA_InvokePatternId` (10000).
pub const UIA_INVOKE_PATTERN_ID: u32 = 10000;
/// `UIA_RangeValuePatternId` (10003).
pub const UIA_RANGE_VALUE_PATTERN_ID: u32 = 10003;

/// What a UIA `GetPropertyValue` call returns for one property — the
/// pure model behind [`KalaBootProvider::GetPropertyValue`]. `Empty`
/// means "not supported" (UIA `VT_EMPTY`), which is what a provider
/// must return for properties it does not expose.
#[derive(Debug, Clone, PartialEq)]
pub enum ProviderProperty {
    Name(String),
    ControlType(i32),
    Enabled(bool),
    Value(f64),
    Empty,
}

/// The UIA control-type id a [`KalaBootProvider`] reports for a kind:
/// progress bar → 50012, buttons → 50000, anything else → `None`
/// (the default MSAA provider answers for standard controls).
pub fn provider_control_type_id(kind: UiaControlKind) -> Option<i32> {
    match kind {
        UiaControlKind::ProgressBar => Some(UIA_PROGRESS_BAR_CONTROL_TYPE_ID),
        UiaControlKind::Button | UiaControlKind::ToolbarButton => Some(UIA_BUTTON_CONTROL_TYPE_ID),
        _ => None,
    }
}

/// The UIA pattern ids a [`KalaBootProvider`] exposes for a kind:
/// progress bar → `RangeValue` (10003), buttons → `Invoke` (10000),
/// anything else → none.
pub fn provider_pattern_ids(kind: UiaControlKind) -> &'static [u32] {
    match kind {
        UiaControlKind::ProgressBar => &[UIA_RANGE_VALUE_PATTERN_ID],
        UiaControlKind::Button | UiaControlKind::ToolbarButton => &[UIA_INVOKE_PATTERN_ID],
        _ => &[],
    }
}

/// The value [`KalaBootProvider::GetPropertyValue`] returns for
/// `property_id` on a control of `kind` with accessible `name`,
/// progress `value` (0–100) and `enabled` state.
pub fn provider_property_value(
    kind: UiaControlKind,
    name: &str,
    value: f64,
    enabled: bool,
    property_id: u32,
) -> ProviderProperty {
    match property_id {
        UIA_NAME_PROPERTY_ID => ProviderProperty::Name(name.to_string()),
        UIA_CONTROL_TYPE_PROPERTY_ID => match provider_control_type_id(kind) {
            Some(id) => ProviderProperty::ControlType(id),
            None => ProviderProperty::Empty,
        },
        UIA_IS_ENABLED_PROPERTY_ID => ProviderProperty::Enabled(enabled),
        UIA_RANGE_VALUE_VALUE_PROPERTY_ID => {
            if kind == UiaControlKind::ProgressBar {
                ProviderProperty::Value(value.clamp(0.0, 100.0))
            } else {
                ProviderProperty::Empty
            }
        }
        UIA_RANGE_VALUE_MINIMUM_PROPERTY_ID => {
            if kind == UiaControlKind::ProgressBar {
                ProviderProperty::Value(0.0)
            } else {
                ProviderProperty::Empty
            }
        }
        UIA_RANGE_VALUE_MAXIMUM_PROPERTY_ID => {
            if kind == UiaControlKind::ProgressBar {
                ProviderProperty::Value(100.0)
            } else {
                ProviderProperty::Empty
            }
        }
        _ => ProviderProperty::Empty,
    }
}

// ---------------------------------------------------------------------------
// Window placement — centring geometry (Rufus `CenterDialog`, stdlg.c)
// plus KalaBoot settings persistence (Rufus does not persist position).
// ---------------------------------------------------------------------------

/// Simple rectangle (left, top, right, bottom).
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
    /// Rectangle height (`bottom - top`).
    pub const fn height(&self) -> i32 {
        self.bottom - self.top
    }
    /// Build a rectangle from its top-left corner and size.
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        }
    }
}

/// Rufus `CenterDialog(hDlg, hParent)`: centre `dialog` (width `w`,
/// height `h`) inside `parent`; when there is no parent, centre on the
/// screen (`screen_w` × `screen_h`). Returns the top-left position.
pub fn center_position(
    parent: Option<Rect>,
    screen_w: i32,
    screen_h: i32,
    w: i32,
    h: i32,
) -> (i32, i32) {
    let (pw, ph, px, py) = match parent {
        Some(p) => (p.width(), p.height(), p.left, p.top),
        None => (screen_w, screen_h, 0, 0),
    };
    (px + (pw - w) / 2, py + (ph - h) / 2)
}

/// Clamp a window rect so it stays (mostly) on screen — used when
/// restoring a saved placement after a monitor was unplugged. Keeps at
/// least 64 px of the window visible in each dimension.
pub fn clamp_to_screen(rect: Rect, screen: Rect) -> Rect {
    let w = rect.width().max(64);
    let h = rect.height().max(64);
    let mut x = rect.left;
    let mut y = rect.top;
    if x + w > screen.right {
        x = screen.right - w;
    }
    if x < screen.left {
        x = screen.left;
    }
    if y + h > screen.bottom {
        y = screen.bottom - h;
    }
    if y < screen.top {
        y = screen.top;
    }
    Rect::new(x, y, w, h)
}

/// Saved window placement (KalaBoot settings; Rufus has no equivalent —
/// see the module docs). Serialised as `"x,y,w,h,maximized"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowPlacement {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub maximized: bool,
}

impl WindowPlacement {
    /// `"x,y,w,h,0|1"` — the settings-string form.
    pub fn serialize(&self) -> String {
        format!(
            "{},{},{},{},{}",
            self.x, self.y, self.width, self.height, self.maximized as u8
        )
    }

    /// Parse the settings string. Rejects nonsense (non-numeric fields,
    /// non-positive size) the way a settings loader should.
    pub fn parse(s: &str) -> Option<WindowPlacement> {
        let mut it = s.split(',');
        let x: i32 = it.next()?.trim().parse().ok()?;
        let y: i32 = it.next()?.trim().parse().ok()?;
        let width: i32 = it.next()?.trim().parse().ok()?;
        let height: i32 = it.next()?.trim().parse().ok()?;
        let maximized: u8 = it.next()?.trim().parse().ok()?;
        if it.next().is_some() || width <= 0 || height <= 0 || maximized > 1 {
            return None;
        }
        Some(WindowPlacement {
            x,
            y,
            width,
            height,
            maximized: maximized == 1,
        })
    }

    /// This placement as a `Rect`.
    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }
}

// ---------------------------------------------------------------------------
// Language menu — Rufus `ShowLanguageMenu` (ui.c).
// ---------------------------------------------------------------------------

/// One language-menu entry, as Rufus builds it with `InsertMenuU`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageMenuEntry {
    /// Menu command id (`UM_LANGUAGE_MENU + index` in Rufus).
    pub id: u32,
    /// BCP 47 code, e.g. `"fr-FR"`.
    pub code: String,
    /// Display text, with the RTL fix-up applied when needed (below).
    pub display: String,
    /// `MF_CHECKED` when this is the selected locale.
    pub checked: bool,
}

/// Unicode bidi controls Rufus uses for the RTL fix-up (`ui.c`):
/// `LEFT_TO_RIGHT_EMBEDDING` (U+202A) and `POP_DIRECTIONAL_FORMATTING`
/// (U+202C). When the UI is in a right-to-left language, LTR language
/// names are shown as `"(native) Name"` wrapped in these embeddings so
/// the menu renders them correctly.
pub const LTR_EMBEDDING: char = '\u{202A}';
/// Unicode pop-directional-formatting character (U+202C) closing an LTR embedding.
pub const POP_DIRECTIONAL_FORMATTING: char = '\u{202C}';

/// Build the language-menu entries (Rufus `ShowLanguageMenu`).
///
/// `locales` is `(code, display name, is_right_to_left)` per locale, in
/// menu order; `selected_code` is the current locale; `rtl_mode` is
/// Rufus `right_to_left_mode`. `menu_id_base` is `UM_LANGUAGE_MENU`.
///
/// For an RTL UI, an LTR locale name `"French (Français)"` is rewritten
/// as `"\u{202A}(Français) French\u{202C}"` — Rufus splits the display
/// name on `(` / `)` and swaps the parts. Names without parentheses are
/// left as-is.
pub fn build_language_menu_entries(
    locales: &[(&str, &str, bool)],
    selected_code: &str,
    rtl_mode: bool,
    menu_id_base: u32,
) -> Vec<LanguageMenuEntry> {
    locales
        .iter()
        .enumerate()
        .map(|(i, (code, name, rtl))| {
            let display = if rtl_mode && !rtl {
                match name.split_once('(') {
                    Some((l, rest)) => {
                        let r = rest.trim_end_matches(')').trim();
                        format!(
                            "{LTR_EMBEDDING}({r}) {POP_DIRECTIONAL_FORMATTING}{}",
                            l.trim_end()
                        )
                    }
                    None => name.to_string(),
                }
            } else {
                name.to_string()
            };
            LanguageMenuEntry {
                id: menu_id_base + i as u32,
                code: code.to_string(),
                display,
                checked: code.eq_ignore_ascii_case(selected_code),
            }
        })
        .collect()
}

/// Rufus `ShowLanguageMenu` vertical adjust: with fewer than 20 items the
/// menu is shifted up so it is centred on the toolbar —
/// `adjust = toolbar_top - (nb_items * dialog_height_unit) / 2`.
/// Returns 0 when there are 20 or more items.
pub fn language_menu_vertical_adjust(
    nb_items: i64,
    toolbar_top: i64,
    dialog_height_unit: i64,
) -> i64 {
    if nb_items < 20 {
        toolbar_top - (nb_items * dialog_height_unit) / 2
    } else {
        0
    }
}

/// Local error type for the `#[cfg(windows)]` items (see `darkmode_ext.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(windows)]
pub enum UiaError {
    Unsupported(&'static str),
    Win32(u32),
}

#[cfg(windows)]
impl std::fmt::Display for UiaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UiaError::Unsupported(what) => write!(f, "unsupported: {what}"),
            UiaError::Win32(code) => write!(f, "Win32 error {code}"),
        }
    }
}

#[cfg(windows)]
impl std::error::Error for UiaError {}

#[cfg(windows)]
mod win32_impl {
    use super::*;
    use std::ffi::c_void;
    use windows::core::{IUnknown, Interface, BSTR, HRESULT, VARIANT};
    use windows::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::System::Registry::{
        RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    };
    use windows::Win32::UI::Accessibility::{
        CLSID_AccPropServices, IAccPropServices, IInvokeProvider, IInvokeProvider_Vtbl,
        IRangeValueProvider, IRangeValueProvider_Vtbl, IRawElementProviderSimple,
        IRawElementProviderSimple_Vtbl, Name_Property_GUID, ProviderOptions,
        ProviderOptions_ServerSideProvider, UIA_RangeValuePatternId, UiaHostProviderFromHwnd,
        UiaReturnRawElementProvider,
    };
    use windows::Win32::UI::Controls::PBM_GETPOS;
    use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
    // Subclassing via crate::subclass — see darkmode_ext.rs: the comctl32
    // v6 APIs are resolved at runtime (GetProcAddress) with a classic
    // SetWindowLongPtr fallback, never statically imported.
    use crate::subclass::{
        def_subclass_proc as DefSubclassProc, get_window_subclass as GetWindowSubclass,
        remove_window_subclass as RemoveWindowSubclass, set_window_subclass as SetWindowSubclass,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreatePopupMenu, DestroyMenu, GetClassNameW, GetSystemMetrics, InsertMenuW, SendMessageW,
        SetWindowTextW, TrackPopupMenuEx, BM_CLICK, CHILDID_SELF, MF_BYPOSITION, MF_CHECKED,
        MF_STRING, OBJID_CLIENT, SM_CXSCREEN, SM_CYSCREEN, TPMPARAMS, TPM_LEFTALIGN, TPM_RETURNCMD,
        TPM_RIGHTALIGN, TPM_TOPALIGN, WM_GETOBJECT, WM_NCDESTROY,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    // ------------------------------------------------------------------
    // KalaBootProvider — real IRawElementProviderSimple (+ IRangeValue-
    // Provider for the progress bar, IInvokeProvider for buttons).
    //
    // Rufus has no equivalent (its controls use the default providers);
    // KalaBoot needs one because its progress bar is a custom-drawn
    // window and its START/CANCEL buttons are owner-drawn. The provider
    // is created fresh on every WM_GETOBJECT, so the value it reports
    // is always live: progress comes from PBM_GETPOS (the custom
    // progress window in app.rs answers PBM_GETPOS with its fraction),
    // enabled state from IsWindowEnabled.
    // ------------------------------------------------------------------

    /// The UIA provider for one KalaBoot custom control.
    ///
    /// Plain Rust struct holding the provider logic; the COM object
    /// itself is [`ProviderObject`] below, which exposes the three
    /// vtables by hand (see its docs for why the `#[implement]` macro
    /// is not used).
    pub struct KalaBootProvider {
        kind: UiaControlKind,
        name: String,
        hwnd: HWND,
    }

    impl KalaBootProvider {
        /// Build a provider for a control. `kind` must be
        /// [`UiaControlKind::ProgressBar`], [`UiaControlKind::Button`]
        /// or [`UiaControlKind::ToolbarButton`] — other kinds have no
        /// custom provider (the default MSAA provider answers).
        pub fn new(kind: UiaControlKind, name: String, hwnd: HWND) -> Self {
            KalaBootProvider { kind, name, hwnd }
        }

        fn live_value(&self) -> f64 {
            // Only the progress bar exposes a value (see
            // [`uia_exposes_value`]); anything else reports 0.
            if !uia_exposes_value(self.kind) {
                return 0.0;
            }
            // PBM_GETPOS on the custom progress window returns the
            // fraction × 100 (app.rs answers it); on a real
            // msctls_progress32 it returns the bar position (0–100).
            let pos = unsafe { SendMessageW(self.hwnd, PBM_GETPOS, WPARAM(0), LPARAM(0)) };
            (pos.0 as f64).clamp(0.0, 100.0)
        }

        fn live_enabled(&self) -> bool {
            unsafe { IsWindowEnabled(self.hwnd).as_bool() }
        }

        fn provider_options(&self) -> windows::core::Result<ProviderOptions> {
            Ok(ProviderOptions_ServerSideProvider)
        }

        fn pattern_provider(
            &self,
            patternid: windows::Win32::UI::Accessibility::UIA_PATTERN_ID,
        ) -> windows::core::Result<()> {
            // The pure model decides which patterns a kind exposes
            // ([`provider_pattern_ids`]: progress bar → RangeValue,
            // buttons → Invoke, anything else → none); asking for any
            // other pattern is E_NOINTERFACE.
            if provider_pattern_ids(self.kind).contains(&(patternid.0 as u32)) {
                Ok(())
            } else {
                Err(windows::core::Error::from_hresult(E_NOINTERFACE))
            }
        }

        fn property_value(
            &self,
            propertyid: windows::Win32::UI::Accessibility::UIA_PROPERTY_ID,
        ) -> windows::core::Result<VARIANT> {
            let id = propertyid.0 as u32;
            let value = provider_property_value(
                self.kind,
                &self.name,
                self.live_value(),
                self.live_enabled(),
                id,
            );
            Ok(match value {
                ProviderProperty::Name(n) => VARIANT::from(BSTR::from(n.as_str())),
                ProviderProperty::ControlType(ct) => VARIANT::from(ct),
                ProviderProperty::Enabled(e) => VARIANT::from(e),
                ProviderProperty::Value(v) => VARIANT::from(v),
                ProviderProperty::Empty => VARIANT::default(),
            })
        }

        fn host_provider(&self) -> windows::core::Result<IRawElementProviderSimple> {
            unsafe { UiaHostProviderFromHwnd(self.hwnd) }
        }

        // -- IRangeValueProvider (progress bar only) --
        fn range_value(&self) -> windows::core::Result<f64> {
            // The RangeValue the provider reports is the clamped
            // integer percent ([`progress_percent`] — the same
            // clamping Rufus `UpdateProgress` applies), so a screen
            // reader never hears a stale or out-of-range value.
            // `PBM_GETPOS` already returns an integer 0–100, so this
            // is a no-op for the live bar and a guard for anything else.
            Ok(progress_percent(self.live_value() as u64, 100) as f64)
        }

        fn range_set_value(&self, _val: f64) -> windows::core::Result<()> {
            // The progress bar is read-only: the app drives it, UIA
            // clients may not set it (E_FAIL, like a read-only provider).
            Err(windows::core::Error::from_hresult(E_FAIL))
        }

        fn range_is_read_only(&self) -> windows::core::Result<windows::Win32::Foundation::BOOL> {
            Ok(windows::Win32::Foundation::BOOL(1))
        }

        // -- IInvokeProvider (buttons) --
        fn invoke(&self) -> windows::core::Result<()> {
            unsafe {
                let _ = SendMessageW(self.hwnd, BM_CLICK, WPARAM(0), LPARAM(0));
            }
            Ok(())
        }
    }

    /// `E_NOINTERFACE` (`0x80004002`) and `E_FAIL` (`0x80004005`) —
    /// the two HRESULTs the provider thunks return.
    const E_NOINTERFACE: HRESULT = HRESULT(0x8000_4002u32 as i32);
    const E_FAIL: HRESULT = HRESULT(0x8000_4005u32 as i32);
    const S_OK: HRESULT = HRESULT(0);

    /// Manual COM object exposing
    /// [`IRawElementProviderSimple`], [`IRangeValueProvider`] and
    /// [`IInvokeProvider`] for one [`KalaBootProvider`].
    ///
    /// The `#[implement]` macro would generate exactly this, but it
    /// emits `::windows_core::…` paths, which need `windows-core` as a
    /// *direct* dependency — this crate depends only on `windows`
    /// (its `Cargo.toml` is owned by another group), so the vtables
    /// are built by hand instead. Layout is the classic COM trick:
    /// one vtable pointer per interface at the head of the struct, and
    /// `QueryInterface` returns the address of the matching slot (the
    /// thunks subtract the slot offset to reach the object). The
    /// object is heap-allocated with refcount 1; `Release` frees it
    /// at 0. All three interfaces share one refcount, and `IUnknown`
    /// answers with the `IRawElementProviderSimple` slot, so COM
    /// identity holds.
    #[repr(C)]
    struct ProviderObject {
        simple_vtbl: *const IRawElementProviderSimple_Vtbl,
        range_vtbl: *const IRangeValueProvider_Vtbl,
        invoke_vtbl: *const IInvokeProvider_Vtbl,
        ref_count: std::sync::atomic::AtomicU32,
        inner: KalaBootProvider,
    }

    /// `this` points at a vtable slot; recover the object by
    /// subtracting the slot's offset within [`ProviderObject`].
    unsafe fn provider_from_this(this: *mut c_void, slot_offset: usize) -> *mut ProviderObject {
        (this as *mut u8).sub(slot_offset) as *mut ProviderObject
    }

    unsafe extern "system" fn provider_query_interface_inner(
        this: *mut c_void,
        slot_offset: usize,
        iid: *const windows::core::GUID,
        interface: *mut *mut c_void,
    ) -> HRESULT {
        if iid.is_null() || interface.is_null() {
            return HRESULT(0x8000_4003u32 as i32); // E_POINTER
        }
        let obj = provider_from_this(this, slot_offset);
        let slot: *mut c_void = if *iid == <IUnknown as Interface>::IID
            || *iid == <windows::core::IInspectable as Interface>::IID
            || *iid == <IRawElementProviderSimple as Interface>::IID
        {
            &(*obj).simple_vtbl as *const _ as *mut c_void
        } else if *iid == <IRangeValueProvider as Interface>::IID {
            &(*obj).range_vtbl as *const _ as *mut c_void
        } else if *iid == <IInvokeProvider as Interface>::IID {
            &(*obj).invoke_vtbl as *const _ as *mut c_void
        } else {
            *interface = std::ptr::null_mut();
            return E_NOINTERFACE;
        };
        provider_addref_inner(this, slot_offset);
        *interface = slot;
        S_OK
    }

    unsafe extern "system" fn provider_query_interface_simple(
        this: *mut c_void,
        iid: *const windows::core::GUID,
        interface: *mut *mut c_void,
    ) -> HRESULT {
        provider_query_interface_inner(this, 0, iid, interface)
    }

    unsafe extern "system" fn provider_query_interface_range(
        this: *mut c_void,
        iid: *const windows::core::GUID,
        interface: *mut *mut c_void,
    ) -> HRESULT {
        provider_query_interface_inner(
            this,
            std::mem::offset_of!(ProviderObject, range_vtbl),
            iid,
            interface,
        )
    }

    unsafe extern "system" fn provider_query_interface_invoke(
        this: *mut c_void,
        iid: *const windows::core::GUID,
        interface: *mut *mut c_void,
    ) -> HRESULT {
        provider_query_interface_inner(
            this,
            std::mem::offset_of!(ProviderObject, invoke_vtbl),
            iid,
            interface,
        )
    }

    unsafe fn provider_addref_inner(this: *mut c_void, slot_offset: usize) -> u32 {
        let obj = provider_from_this(this, slot_offset);
        (*obj)
            .ref_count
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            + 1
    }

    unsafe extern "system" fn provider_addref_simple(this: *mut c_void) -> u32 {
        provider_addref_inner(this, 0)
    }

    unsafe extern "system" fn provider_addref_range(this: *mut c_void) -> u32 {
        provider_addref_inner(this, std::mem::offset_of!(ProviderObject, range_vtbl))
    }

    unsafe extern "system" fn provider_addref_invoke(this: *mut c_void) -> u32 {
        provider_addref_inner(this, std::mem::offset_of!(ProviderObject, invoke_vtbl))
    }

    unsafe fn provider_release_inner(this: *mut c_void, slot_offset: usize) -> u32 {
        let obj = provider_from_this(this, slot_offset);
        let remaining = (*obj)
            .ref_count
            .fetch_sub(1, std::sync::atomic::Ordering::Release)
            - 1;
        if remaining == 0 {
            std::sync::atomic::fence(std::sync::atomic::Ordering::Acquire);
            let _ = Box::from_raw(obj);
        }
        remaining
    }

    unsafe extern "system" fn provider_release_simple(this: *mut c_void) -> u32 {
        provider_release_inner(this, 0)
    }

    unsafe extern "system" fn provider_release_range(this: *mut c_void) -> u32 {
        provider_release_inner(this, std::mem::offset_of!(ProviderObject, range_vtbl))
    }

    unsafe extern "system" fn provider_release_invoke(this: *mut c_void) -> u32 {
        provider_release_inner(this, std::mem::offset_of!(ProviderObject, invoke_vtbl))
    }

    fn result_to_hresult<T>(r: windows::core::Result<T>, out: *mut T) -> HRESULT {
        match r {
            Ok(v) => {
                if !out.is_null() {
                    unsafe { *out = v };
                }
                S_OK
            }
            Err(e) => e.code(),
        }
    }

    unsafe extern "system" fn provider_simple_options(
        this: *mut c_void,
        out: *mut ProviderOptions,
    ) -> HRESULT {
        let obj = provider_from_this(this, 0);
        result_to_hresult((*obj).inner.provider_options(), out)
    }

    unsafe extern "system" fn provider_simple_get_pattern(
        this: *mut c_void,
        patternid: windows::Win32::UI::Accessibility::UIA_PATTERN_ID,
        out: *mut *mut c_void,
    ) -> HRESULT {
        let obj = provider_from_this(this, 0);
        if out.is_null() {
            return HRESULT(0x8000_4003u32 as i32);
        }
        *out = std::ptr::null_mut();
        match (*obj).inner.pattern_provider(patternid) {
            Ok(()) => {
                // The pattern provider is this same object: hand out
                // the matching vtable slot with a fresh reference.
                let slot: *mut c_void = if patternid == UIA_RangeValuePatternId {
                    &(*obj).range_vtbl as *const _ as *mut c_void
                } else {
                    &(*obj).invoke_vtbl as *const _ as *mut c_void
                };
                provider_addref_simple(this);
                *out = slot;
                S_OK
            }
            Err(e) => e.code(),
        }
    }

    unsafe extern "system" fn provider_simple_get_property(
        this: *mut c_void,
        propertyid: windows::Win32::UI::Accessibility::UIA_PROPERTY_ID,
        out: *mut std::mem::MaybeUninit<VARIANT>,
    ) -> HRESULT {
        let obj = provider_from_this(this, 0);
        if out.is_null() {
            return HRESULT(0x8000_4003u32 as i32);
        }
        match (*obj).inner.property_value(propertyid) {
            Ok(v) => {
                (*out).write(v);
                S_OK
            }
            Err(e) => e.code(),
        }
    }

    unsafe extern "system" fn provider_simple_host(
        this: *mut c_void,
        out: *mut *mut c_void,
    ) -> HRESULT {
        let obj = provider_from_this(this, 0);
        if out.is_null() {
            return HRESULT(0x8000_4003u32 as i32);
        }
        *out = std::ptr::null_mut();
        match (*obj).inner.host_provider() {
            Ok(p) => {
                let raw = Interface::as_raw(&p);
                std::mem::forget(p);
                *out = raw;
                S_OK
            }
            Err(e) => e.code(),
        }
    }

    unsafe extern "system" fn provider_range_set_value(this: *mut c_void, val: f64) -> HRESULT {
        let obj = provider_from_this(this, std::mem::offset_of!(ProviderObject, range_vtbl));
        match (*obj).inner.range_set_value(val) {
            Ok(()) => S_OK,
            Err(e) => e.code(),
        }
    }

    unsafe extern "system" fn provider_range_value(this: *mut c_void, out: *mut f64) -> HRESULT {
        let obj = provider_from_this(this, std::mem::offset_of!(ProviderObject, range_vtbl));
        result_to_hresult((*obj).inner.range_value(), out)
    }

    unsafe extern "system" fn provider_range_is_read_only(
        this: *mut c_void,
        out: *mut windows::Win32::Foundation::BOOL,
    ) -> HRESULT {
        let obj = provider_from_this(this, std::mem::offset_of!(ProviderObject, range_vtbl));
        result_to_hresult((*obj).inner.range_is_read_only(), out)
    }

    unsafe extern "system" fn provider_range_maximum(_this: *mut c_void, out: *mut f64) -> HRESULT {
        if out.is_null() {
            return HRESULT(0x8000_4003u32 as i32);
        }
        *out = 100.0;
        S_OK
    }

    unsafe extern "system" fn provider_range_minimum(_this: *mut c_void, out: *mut f64) -> HRESULT {
        if out.is_null() {
            return HRESULT(0x8000_4003u32 as i32);
        }
        *out = 0.0;
        S_OK
    }

    unsafe extern "system" fn provider_range_large_change(
        _this: *mut c_void,
        out: *mut f64,
    ) -> HRESULT {
        if out.is_null() {
            return HRESULT(0x8000_4003u32 as i32);
        }
        *out = 10.0;
        S_OK
    }

    unsafe extern "system" fn provider_range_small_change(
        _this: *mut c_void,
        out: *mut f64,
    ) -> HRESULT {
        if out.is_null() {
            return HRESULT(0x8000_4003u32 as i32);
        }
        *out = 1.0;
        S_OK
    }

    unsafe extern "system" fn provider_invoke(this: *mut c_void) -> HRESULT {
        let obj = provider_from_this(this, std::mem::offset_of!(ProviderObject, invoke_vtbl));
        match (*obj).inner.invoke() {
            Ok(()) => S_OK,
            Err(e) => e.code(),
        }
    }

    /// The three vtables, sharing one `IUnknown` implementation.
    static SIMPLE_VTBL: IRawElementProviderSimple_Vtbl = IRawElementProviderSimple_Vtbl {
        base__: windows::core::IUnknown_Vtbl {
            QueryInterface: provider_query_interface_simple,
            AddRef: provider_addref_simple,
            Release: provider_release_simple,
        },
        ProviderOptions: provider_simple_options,
        GetPatternProvider: provider_simple_get_pattern,
        GetPropertyValue: provider_simple_get_property,
        HostRawElementProvider: provider_simple_host,
    };
    static RANGE_VTBL: IRangeValueProvider_Vtbl = IRangeValueProvider_Vtbl {
        base__: windows::core::IUnknown_Vtbl {
            QueryInterface: provider_query_interface_range,
            AddRef: provider_addref_range,
            Release: provider_release_range,
        },
        SetValue: provider_range_set_value,
        Value: provider_range_value,
        IsReadOnly: provider_range_is_read_only,
        Maximum: provider_range_maximum,
        Minimum: provider_range_minimum,
        LargeChange: provider_range_large_change,
        SmallChange: provider_range_small_change,
    };
    static INVOKE_VTBL: IInvokeProvider_Vtbl = IInvokeProvider_Vtbl {
        base__: windows::core::IUnknown_Vtbl {
            QueryInterface: provider_query_interface_invoke,
            AddRef: provider_addref_invoke,
            Release: provider_release_invoke,
        },
        Invoke: provider_invoke,
    };

    /// Build the UIA provider for a control (the object behind
    /// [`handle_wm_getobject`]).
    pub fn create_provider(
        hwnd: HWND,
        kind: UiaControlKind,
        name: &str,
    ) -> IRawElementProviderSimple {
        // An empty name falls back to the control-type name
        // ([`accessible_name`] over [`uia_control_type`]: "Button",
        // "ProgressBar", …) so a screen reader never gets an empty
        // accName from a provider.
        let name = accessible_name(Some(name), uia_control_type(kind));
        let obj = Box::new(ProviderObject {
            simple_vtbl: &SIMPLE_VTBL,
            range_vtbl: &RANGE_VTBL,
            invoke_vtbl: &INVOKE_VTBL,
            ref_count: std::sync::atomic::AtomicU32::new(1),
            inner: KalaBootProvider::new(kind, name, hwnd),
        });
        let ptr = Box::into_raw(obj) as *mut c_void;
        // Takes ownership of the initial reference.
        unsafe { IRawElementProviderSimple::from_raw(ptr) }
    }

    /// Answer `WM_GETOBJECT` for a custom control: hand the caller our
    /// provider via `UiaReturnRawElementProvider` (returns its
    /// `LRESULT` — the window procedure returns it directly).
    pub fn handle_wm_getobject(
        hwnd: HWND,
        wparam: WPARAM,
        lparam: LPARAM,
        kind: UiaControlKind,
        name: &str,
    ) -> LRESULT {
        let provider = create_provider(hwnd, kind, name);
        unsafe { UiaReturnRawElementProvider(hwnd, wparam, lparam, &provider) }
    }

    // ------------------------------------------------------------------
    // Accessible-name subclassing — Rufus `SetAccessibleName` + the
    // WM_GETOBJECT hook for owner-drawn controls.
    // ------------------------------------------------------------------

    /// Create COM `IAccPropServices` (Rufus `CreateAccPropServices`,
    /// `ui.c`). Created fresh per call — the interface pointer is not
    /// `Send`/`Sync`, so it is never cached in a static. `None` when
    /// COM creation fails; `set_accessible_name` then falls back to
    /// text only.
    fn acc_prop_services() -> Option<IAccPropServices> {
        unsafe {
            CoCreateInstance::<_, IAccPropServices>(
                &CLSID_AccPropServices,
                None,
                CLSCTX_INPROC_SERVER,
            )
            .ok()
        }
    }

    /// Rufus `SetAccessibleName` — real, both halves: `SetWindowTextW`
    /// sets the control's text (its default MSAA name), then
    /// `IAccPropServices::ClearHwndProps` + `SetHwndPropStr` set the
    /// explicit `Name` property (`Name_Property_GUID`, `OBJID_CLIENT` /
    /// `CHILDID_SELF`). When COM is unavailable the text half still
    /// applies and this returns `Ok`.
    /// Set the accessible name without touching the visible window
    /// text. Use this for the icon-row buttons (`◐`, `i`, `⚙`, `↻`,
    /// `💾`): their glyph *is* the visible label, so `SetWindowTextW`
    /// would replace the glyph with the name and break the approved
    /// UI. Only the `IAccPropServices` `Name` property is set, which
    /// is what screen readers announce.
    ///
    /// A Rufus toolbar key (`"save_toolbar"`, `"hash_toolbar"`, …)
    /// resolves to its canonical English name via
    /// [`rufus_toolbar_accessible_name`]; anything else — the
    /// localized display names `app.rs` passes — is used as-is.
    pub fn set_accessible_name_no_text(hwnd: HWND, name: &str) -> Result<(), UiaError> {
        let name = rufus_toolbar_accessible_name(name).unwrap_or(name);
        unsafe {
            let w = wide(name);
            if let Some(svc) = acc_prop_services() {
                let obj = OBJID_CLIENT.0 as u32;
                let _ = svc.ClearHwndProps(hwnd, obj, CHILDID_SELF, &[Name_Property_GUID]);
                let _ = svc.SetHwndPropStr(
                    hwnd,
                    obj,
                    CHILDID_SELF,
                    Name_Property_GUID,
                    windows::core::PCWSTR(w.as_ptr()),
                );
            }
            Ok(())
        }
    }

    /// Set the accessible name of a window (UI Automation `Name` property) via `SetWindowTextW` and the accessibility property services.
    pub fn set_accessible_name(hwnd: HWND, name: &str) -> Result<(), UiaError> {
        unsafe {
            let w = wide(name);
            let _ = SetWindowTextW(hwnd, windows::core::PCWSTR(w.as_ptr()));
            if let Some(svc) = acc_prop_services() {
                let obj = OBJID_CLIENT.0 as u32;
                let _ = svc.ClearHwndProps(hwnd, obj, CHILDID_SELF, &[Name_Property_GUID]);
                let _ = svc.SetHwndPropStr(
                    hwnd,
                    obj,
                    CHILDID_SELF,
                    Name_Property_GUID,
                    windows::core::PCWSTR(w.as_ptr()),
                );
            }
            Ok(())
        }
    }

    /// Per-control state kept as subclass ref data (freed on
    /// `WM_NCDESTROY`).
    struct AccessibleControlState {
        kind: UiaControlKind,
        name: String,
    }

    /// Subclass id for accessible controls (see `darkmode_ext.rs` 42–48;
    /// this one is KalaBoot's own, above Rufus' range).
    const UIA_SUBCLASS_ID: usize = 0x5549; // 'UI'

    unsafe extern "system" fn accessible_subclass_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _uid: usize,
        dw_ref_data: usize,
    ) -> LRESULT {
        match msg {
            WM_NCDESTROY => {
                let _ = Box::from_raw(dw_ref_data as *mut AccessibleControlState);
                DefSubclassProc(hwnd, msg, wparam, lparam)
            }
            WM_GETOBJECT => {
                // OBJID_CLIENT (-4) is the client area — the only
                // object id a UIA provider answers for.
                if wparam.0 as i32 == OBJID_CLIENT.0 {
                    let state = &*(dw_ref_data as *const AccessibleControlState);
                    handle_wm_getobject(hwnd, wparam, lparam, state.kind, &state.name)
                } else {
                    DefSubclassProc(hwnd, msg, wparam, lparam)
                }
            }
            _ => DefSubclassProc(hwnd, msg, wparam, lparam),
        }
    }

    /// The window class name of `hwnd` (`GetClassNameW`), if it can
    /// be read. Used by [`subclass_accessible_control`] to refuse
    /// standard controls by their real class.
    fn window_class_name(hwnd: HWND) -> Option<String> {
        unsafe {
            let mut buf = [0u16; 64];
            let len = GetClassNameW(hwnd, &mut buf);
            if len > 0 {
                Some(String::from_utf16_lossy(&buf[..len as usize]))
            } else {
                None
            }
        }
    }

    /// Subclass an owner-drawn control (START / CANCEL button, custom
    /// progress bar) so `WM_GETOBJECT` returns a [`KalaBootProvider`].
    /// The subclass (and its state) is removed automatically on
    /// `WM_NCDESTROY`; call [`unsubclass_accessible_control`] to remove
    /// it earlier.
    ///
    /// Standard controls (combo box, edit) are refused with
    /// [`UiaError::Unsupported`]: they already expose themselves
    /// through the default MSAA/UIA provider, and a custom provider
    /// subclass would shadow it. The refusal is by real window class
    /// ([`uia_kind_from_class_name`]), not by the `kind` argument.
    /// Re-subclassing an already-subclassed control is idempotent:
    /// any stale subclass is removed first, so its state is freed
    /// instead of stacking a second subclass entry. On success the
    /// control also gets its Rufus accessible name
    /// ([`set_accessible_name`]: text + MSAA `Name` property),
    /// best-effort — a COM failure must not fail the subclass.
    pub fn subclass_accessible_control(
        hwnd: HWND,
        kind: UiaControlKind,
        name: &str,
    ) -> Result<(), UiaError> {
        if let Some(actual) = window_class_name(hwnd).and_then(|c| uia_kind_from_class_name(&c)) {
            if matches!(actual, UiaControlKind::ComboBox | UiaControlKind::Edit) {
                return Err(UiaError::Unsupported(
                    "standard control: the default MSAA provider answers",
                ));
            }
        }
        let _ = unsubclass_accessible_control(hwnd);
        let state = Box::new(AccessibleControlState {
            kind,
            name: name.to_string(),
        });
        let ptr = Box::into_raw(state) as usize;
        unsafe {
            if SetWindowSubclass(hwnd, Some(accessible_subclass_proc), UIA_SUBCLASS_ID, ptr)
                .as_bool()
            {
                let _ = set_accessible_name(hwnd, name);
                Ok(())
            } else {
                let code = GetLastError().0;
                let _ = Box::from_raw(ptr as *mut AccessibleControlState);
                Err(UiaError::Win32(code))
            }
        }
    }

    /// Remove an accessible subclass installed by
    /// [`subclass_accessible_control`] and free its state.
    pub fn unsubclass_accessible_control(hwnd: HWND) -> Result<(), UiaError> {
        unsafe {
            let mut ref_data: usize = 0;
            if GetWindowSubclass(
                hwnd,
                Some(accessible_subclass_proc),
                UIA_SUBCLASS_ID,
                Some(&mut ref_data),
            )
            .as_bool()
            {
                let _ = RemoveWindowSubclass(hwnd, Some(accessible_subclass_proc), UIA_SUBCLASS_ID);
                if ref_data != 0 {
                    let _ = Box::from_raw(ref_data as *mut AccessibleControlState);
                }
                Ok(())
            } else {
                Err(UiaError::Win32(GetLastError().0))
            }
        }
    }

    /// Registry subkey KalaBoot uses for the saved window placement
    /// (`HKCU\Software\KalaBoot\Window`). Rufus stores its settings
    /// under `HKCU\Software\Rufus` (`registry.h`); KalaBoot uses its
    /// own key.
    const WINDOW_KEY: &str = "Software\\KalaBoot\\Window";

    /// Save the window placement to the registry (`RegSetKeyValueW`,
    /// `Win32_System_Registry`). Only writes when called — tests never
    /// call this. One `REG_SZ` value, `"Placement"`, holds the
    /// settings string ([`WindowPlacement::serialize`]:
    /// `"x,y,w,h,maximized"`); [`load_window_placement`] still reads
    /// the older five-`REG_DWORD` layout for installs that saved it
    /// (those orphaned values are left alone — harmless).
    pub fn save_window_placement(p: &WindowPlacement) -> Result<(), UiaError> {
        unsafe {
            let key = wide(WINDOW_KEY);
            let vname = wide("Placement");
            // NOTE: windows 0.58's `RegSetValueW` sets only the
            // subkey's *default* value (no value name), so named
            // values need `RegSetKeyValueW`.
            let value = wide(&p.serialize());
            let status = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                windows::core::PCWSTR(key.as_ptr()),
                windows::core::PCWSTR(vname.as_ptr()),
                REG_SZ.0,
                Some(value.as_ptr() as *const std::ffi::c_void),
                (value.len() * std::mem::size_of::<u16>()) as u32,
            );
            if status.0 != 0 {
                return Err(UiaError::Win32(status.0));
            }
            Ok(())
        }
    }

    /// Read the current-format placement: one `REG_SZ` `"Placement"`
    /// holding the settings string ([`WindowPlacement::parse`]).
    /// `None` when nothing was saved in this format or it is invalid.
    fn load_placement_string() -> Option<WindowPlacement> {
        unsafe {
            let key = wide(WINDOW_KEY);
            let vname = wide("Placement");
            let mut buf = [0u16; 64];
            let mut size = (buf.len() * std::mem::size_of::<u16>()) as u32;
            let status = RegGetValueW(
                HKEY_CURRENT_USER,
                windows::core::PCWSTR(key.as_ptr()),
                windows::core::PCWSTR(vname.as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut std::ffi::c_void),
                Some(&mut size),
            );
            if status.0 != 0 {
                return None;
            }
            let chars = (size as usize / std::mem::size_of::<u16>()).min(buf.len());
            let s = String::from_utf16_lossy(&buf[..chars]);
            WindowPlacement::parse(s.trim_matches('\0').trim())
        }
    }

    /// Read the legacy placement: five `REG_DWORD` values (`X`, `Y`,
    /// `Width`, `Height`, `Maximized`). `None` when any is missing.
    fn load_placement_dwords() -> Option<WindowPlacement> {
        unsafe {
            let key = wide(WINDOW_KEY);
            let read = |name: &str| -> Option<u32> {
                let vname = wide(name);
                let mut data: u32 = 0;
                let mut size = std::mem::size_of::<u32>() as u32;
                let status = RegGetValueW(
                    HKEY_CURRENT_USER,
                    windows::core::PCWSTR(key.as_ptr()),
                    windows::core::PCWSTR(vname.as_ptr()),
                    RRF_RT_REG_DWORD,
                    None,
                    Some(&mut data as *mut _ as *mut std::ffi::c_void),
                    Some(&mut size),
                );
                if status.0 == 0 {
                    Some(data)
                } else {
                    None
                }
            };
            Some(WindowPlacement {
                x: read("X")? as i32,
                y: read("Y")? as i32,
                width: read("Width")? as i32,
                height: read("Height")? as i32,
                maximized: read("Maximized")? != 0,
            })
        }
    }

    /// Default main-window size, mirroring `app.rs` `WIN_W` / `WIN_H`
    /// (the main window is created at a fixed size). This was
    /// 580×1120 before the fit fix — taller than a 768 px screen,
    /// so a first launch with no saved placement opened a window
    /// whose footer sat behind the taskbar.
    const DEFAULT_WINDOW_WIDTH: i32 = 422;
    const DEFAULT_WINDOW_HEIGHT: i32 = 716;

    /// The default placement: the default-size window centred on the
    /// primary screen ([`center_position`], Rufus `CenterDialog`,
    /// `stdlg.c`). `None` when the screen size cannot be read.
    fn centered_default_placement() -> Option<WindowPlacement> {
        unsafe {
            let (cx, cy) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            if cx <= 0 || cy <= 0 {
                return None;
            }
            let (x, y) = center_position(None, cx, cy, DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT);
            Some(WindowPlacement {
                x,
                y,
                width: DEFAULT_WINDOW_WIDTH,
                height: DEFAULT_WINDOW_HEIGHT,
                maximized: false,
            })
        }
    }

    /// Load the saved window placement (`RegGetValueW`). Tries the
    /// current string format first, then the legacy five-`DWORD`
    /// layout. When nothing was ever saved (fresh install) it returns
    /// the default placement centred on the primary screen — Rufus
    /// `CenterDialog` behaviour — so a first-run window opens centred
    /// instead of at Windows' cascade position; `None` only when even
    /// the screen size cannot be read.
    pub fn load_window_placement() -> Option<WindowPlacement> {
        load_placement_string()
            .or_else(load_placement_dwords)
            .or_else(centered_default_placement)
    }

    /// Rufus `ShowLanguageMenu` popup — real: builds a popup menu from
    /// [`build_language_menu_entries`] output, positions it against the
    /// toolbar rect `exclude` (Rufus `TPMPARAMS.rcExclude`), and returns
    /// the chosen command id, or `None` when the user dismisses the
    /// menu. `dialog_height_unit` is the dialog height unit Rufus
    /// passes (`ddh`) for the <20-items vertical adjust;
    /// `right_to_left` mirrors Rufus `right_to_left_mode` (menu opens
    /// right-aligned). The caller maps the returned id back to a locale
    /// via the entry list (`id - menu_id_base`).
    pub fn show_language_menu(
        hwnd_parent: HWND,
        exclude: Rect,
        entries: &[LanguageMenuEntry],
        dialog_height_unit: i32,
        right_to_left: bool,
    ) -> Option<u32> {
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            for (i, e) in entries.iter().enumerate() {
                let mut flags = MF_BYPOSITION | MF_STRING;
                if e.checked {
                    flags |= MF_CHECKED;
                }
                let w = wide(&e.display);
                if InsertMenuW(
                    menu,
                    i as u32,
                    flags,
                    e.id as usize,
                    windows::core::PCWSTR(w.as_ptr()),
                )
                .is_err()
                {
                    let _ = DestroyMenu(menu);
                    return None;
                }
            }
            let adjust = language_menu_vertical_adjust(
                entries.len() as i64,
                exclude.top as i64,
                dialog_height_unit as i64,
            ) as i32;
            let x = if right_to_left {
                exclude.right
            } else {
                exclude.left
            };
            let y = exclude.top + adjust;
            let tpm = TPMPARAMS {
                cbSize: std::mem::size_of::<TPMPARAMS>() as u32,
                rcExclude: RECT {
                    left: exclude.left,
                    top: exclude.top,
                    right: exclude.right,
                    bottom: exclude.bottom,
                },
            };
            let align = if right_to_left {
                TPM_RIGHTALIGN
            } else {
                TPM_LEFTALIGN
            };
            let flags = (TPM_RETURNCMD | align | TPM_TOPALIGN).0;
            let chosen = TrackPopupMenuEx(menu, flags, x, y, hwnd_parent, Some(&tpm));
            let _ = DestroyMenu(menu);
            if chosen.0 != 0 {
                Some(chosen.0 as u32)
            } else {
                None
            }
        }
    }
}

#[cfg(windows)]
pub use win32_impl::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_types() {
        assert_eq!(uia_control_type(UiaControlKind::ProgressBar), "ProgressBar");
        assert_eq!(uia_control_type(UiaControlKind::ToolbarButton), "Button");
        assert_eq!(uia_control_type(UiaControlKind::ComboBox), "ComboBox");
        assert!(uia_exposes_value(UiaControlKind::ProgressBar));
        assert!(!uia_exposes_value(UiaControlKind::Button));
        assert!(!uia_exposes_value(UiaControlKind::Edit));
    }

    #[test]
    fn class_name_to_kind() {
        assert_eq!(
            uia_kind_from_class_name("Button"),
            Some(UiaControlKind::Button)
        );
        // Class names compare case-insensitively: app.rs creates
        // buttons with "BUTTON", GetClassNameW returns "Button".
        assert_eq!(
            uia_kind_from_class_name("BUTTON"),
            Some(UiaControlKind::Button)
        );
        assert_eq!(
            uia_kind_from_class_name("ToolbarWindow32"),
            Some(UiaControlKind::ToolbarButton)
        );
        assert_eq!(
            uia_kind_from_class_name("ComboBox"),
            Some(UiaControlKind::ComboBox)
        );
        assert_eq!(uia_kind_from_class_name("Edit"), Some(UiaControlKind::Edit));
        assert_eq!(
            uia_kind_from_class_name("msctls_progress32"),
            Some(UiaControlKind::ProgressBar)
        );
        assert_eq!(
            uia_kind_from_class_name("KalaBootProgress"),
            Some(UiaControlKind::ProgressBar)
        );
        assert_eq!(uia_kind_from_class_name("Static"), None);
    }

    #[test]
    fn toolbar_name_lookup() {
        assert_eq!(
            rufus_toolbar_accessible_name("save_toolbar"),
            Some("Save log")
        );
        assert_eq!(
            rufus_toolbar_accessible_name("multi_toolbar"),
            Some("Select language")
        );
        // Display names (including localized ones) are not keys.
        assert_eq!(rufus_toolbar_accessible_name("Save log"), None);
        assert_eq!(rufus_toolbar_accessible_name("nope"), None);
    }

    #[test]
    fn progress_percent_clamps() {
        assert_eq!(progress_percent(0, 100), 0);
        assert_eq!(progress_percent(50, 100), 50);
        assert_eq!(progress_percent(1, 3), 33);
        assert_eq!(progress_percent(0, 0), 0);
        assert_eq!(progress_percent(200, 100), 100);
    }

    #[test]
    fn accessible_names() {
        assert_eq!(accessible_name(Some("Save log"), "…"), "Save log");
        assert_eq!(accessible_name(Some("  "), "Fallback"), "Fallback");
        assert_eq!(accessible_name(None, "Fallback"), "Fallback");
        assert_eq!(accessible_name(Some("  SHA-256 "), "…"), "SHA-256");
        let names = rufus_toolbar_accessible_names();
        assert_eq!(names.len(), 6);
        assert!(names.iter().any(|(k, _)| *k == "save_toolbar"));
    }

    #[test]
    fn centring_geometry() {
        // Centred in a parent dialog.
        let parent = Rect::new(100, 100, 800, 600);
        assert_eq!(
            center_position(Some(parent), 1920, 1080, 400, 300),
            (300, 250)
        );
        // No parent: centred on screen.
        assert_eq!(center_position(None, 1920, 1080, 400, 300), (760, 390));
    }

    #[test]
    fn clamp_keeps_window_visible() {
        let screen = Rect::new(0, 0, 1920, 1080);
        // Way off-screen to the right/bottom.
        let clamped = clamp_to_screen(Rect::new(2000, 1200, 400, 300), screen);
        assert_eq!((clamped.left, clamped.top), (1520, 780));
        // Off-screen to the left/top.
        let clamped = clamp_to_screen(Rect::new(-500, -100, 400, 300), screen);
        assert_eq!((clamped.left, clamped.top), (0, 0));
        // Already on screen: unchanged.
        let r = Rect::new(100, 100, 400, 300);
        assert_eq!(clamp_to_screen(r, screen), r);
    }

    #[test]
    fn placement_serialisation_round_trip() {
        let p = WindowPlacement {
            x: 120,
            y: 80,
            width: 640,
            height: 900,
            maximized: false,
        };
        assert_eq!(p.serialize(), "120,80,640,900,0");
        assert_eq!(WindowPlacement::parse(&p.serialize()), Some(p));
        let m = WindowPlacement {
            maximized: true,
            ..p
        };
        assert_eq!(WindowPlacement::parse("120,80,640,900,1"), Some(m));
        assert_eq!(WindowPlacement::parse("120,80,0,900,0"), None);
        assert_eq!(WindowPlacement::parse("120,80,640"), None);
        assert_eq!(WindowPlacement::parse("120,80,640,900,2"), None);
        assert_eq!(WindowPlacement::parse("x,80,640,900,0"), None);
        assert_eq!(WindowPlacement::parse("120,80,640,900,0,extra"), None);
        assert_eq!(m.rect(), Rect::new(120, 80, 640, 900));
    }

    #[test]
    fn language_menu_entries() {
        let locales = [
            ("en-US", "English (English)", false),
            ("fr-FR", "French (Français)", false),
            ("ar-SA", "Arabic (العربية)", true),
        ];
        let entries = build_language_menu_entries(&locales, "fr-FR", false, 0x8000);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].id, 0x8000);
        assert_eq!(entries[1].id, 0x8001);
        assert!(!entries[0].checked);
        assert!(entries[1].checked);
        assert_eq!(entries[1].display, "French (Français)");
        // RTL UI: LTR names get the embedding fix-up, RTL names don't.
        let rtl = build_language_menu_entries(&locales, "en-US", true, 0x8000);
        assert_eq!(rtl[0].display, "\u{202A}(English) \u{202C}English");
        assert_eq!(rtl[1].display, "\u{202A}(Français) \u{202C}French");
        assert_eq!(rtl[2].display, "Arabic (العربية)");
        // Name without parentheses is left alone even in RTL mode.
        let bare = build_language_menu_entries(&[("xx", "NoParens", false)], "xx", true, 1);
        assert_eq!(bare[0].display, "NoParens");
    }

    #[test]
    fn provider_model() {
        // Pattern ids: progress -> RangeValue, buttons -> Invoke.
        assert_eq!(
            provider_pattern_ids(UiaControlKind::ProgressBar),
            &[UIA_RANGE_VALUE_PATTERN_ID]
        );
        assert_eq!(
            provider_pattern_ids(UiaControlKind::Button),
            &[UIA_INVOKE_PATTERN_ID]
        );
        assert_eq!(
            provider_pattern_ids(UiaControlKind::ToolbarButton),
            &[UIA_INVOKE_PATTERN_ID]
        );
        assert!(provider_pattern_ids(UiaControlKind::ComboBox).is_empty());
        // Control-type ids.
        assert_eq!(
            provider_control_type_id(UiaControlKind::ProgressBar),
            Some(50012)
        );
        assert_eq!(
            provider_control_type_id(UiaControlKind::Button),
            Some(50000)
        );
        assert_eq!(provider_control_type_id(UiaControlKind::Edit), None);
        // Property values.
        let kind = UiaControlKind::ProgressBar;
        assert_eq!(
            provider_property_value(kind, "Writing…", 42.5, true, UIA_NAME_PROPERTY_ID),
            ProviderProperty::Name("Writing…".to_string())
        );
        assert_eq!(
            provider_property_value(kind, "Writing…", 42.5, true, UIA_CONTROL_TYPE_PROPERTY_ID),
            ProviderProperty::ControlType(50012)
        );
        assert_eq!(
            provider_property_value(kind, "Writing…", 42.5, true, UIA_IS_ENABLED_PROPERTY_ID),
            ProviderProperty::Enabled(true)
        );
        assert_eq!(
            provider_property_value(
                kind,
                "Writing…",
                42.5,
                true,
                UIA_RANGE_VALUE_VALUE_PROPERTY_ID
            ),
            ProviderProperty::Value(42.5)
        );
        assert_eq!(
            provider_property_value(
                kind,
                "Writing…",
                42.5,
                true,
                UIA_RANGE_VALUE_MINIMUM_PROPERTY_ID
            ),
            ProviderProperty::Value(0.0)
        );
        assert_eq!(
            provider_property_value(
                kind,
                "Writing…",
                42.5,
                true,
                UIA_RANGE_VALUE_MAXIMUM_PROPERTY_ID
            ),
            ProviderProperty::Value(100.0)
        );
        // Out-of-range values clamp; unknown properties are Empty.
        assert_eq!(
            provider_property_value(kind, "x", 150.0, true, UIA_RANGE_VALUE_VALUE_PROPERTY_ID),
            ProviderProperty::Value(100.0)
        );
        assert_eq!(
            provider_property_value(kind, "x", -5.0, true, UIA_RANGE_VALUE_VALUE_PROPERTY_ID),
            ProviderProperty::Value(0.0)
        );
        assert_eq!(
            provider_property_value(kind, "x", 50.0, true, 99999),
            ProviderProperty::Empty
        );
        // Buttons expose no RangeValue; a button's name/control type work.
        assert_eq!(
            provider_property_value(
                UiaControlKind::Button,
                "Start",
                0.0,
                false,
                UIA_RANGE_VALUE_VALUE_PROPERTY_ID
            ),
            ProviderProperty::Empty
        );
        assert_eq!(
            provider_property_value(
                UiaControlKind::Button,
                "Start",
                0.0,
                false,
                UIA_CONTROL_TYPE_PROPERTY_ID
            ),
            ProviderProperty::ControlType(50000)
        );
    }

    #[test]
    fn language_menu_adjust_values() {
        // 10 items, toolbar at y=100, unit 20: 100 - 10*20/2 = 0.
        assert_eq!(language_menu_vertical_adjust(10, 100, 20), 0);
        assert_eq!(language_menu_vertical_adjust(5, 100, 20), 50);
        assert_eq!(language_menu_vertical_adjust(38, 100, 20), 0);
        assert_eq!(language_menu_vertical_adjust(19, 100, 20), -90);
    }
}
