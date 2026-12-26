//! Modal dialogs: WARNING, Windows User Experience, checksum, settings,
//! About, license, selection, list, update policy, new version, log.
//! Windows-only (`cfg(windows)`).
//!
//! Every dialog is a small popup window with its own message loop; the
//! parent is disabled while it is open (true modal behaviour). Colours
//! come from `theme.rs` — the danger red `#C81E1E` and the warning
//! yellow `#FFC400` are the only accent colours used here.
//!
//! The dialog data lives in [`dialogs_ext`] (About text, version
//! comparison, update policy, FIDO, selection options/results) — this
//! file only builds the windows. Dark mode is applied in [`run_modal`]
//! (after all controls exist) via `darkmode_ext`.
//!
//! Rufus equivalents (`stdlg.c`): `CreateAboutBox` / `AboutCallback`,
//! `LicenseCallback`, `SelectionDialog` / `SelectionCallback`,
//! `ListDialog` / `ListCallback`, `UpdateCallback`.

use std::ffi::c_void;

use kalaboot_core::ChecksumSet;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    BOOL, COLORREF, FALSE, HINSTANCE, HWND, LPARAM, LRESULT, RECT, TRUE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, DrawTextW, FillRect, InvalidateRect, SelectObject, SetBkMode,
    SetTextColor, DT_LEFT, DT_SINGLELINE, DT_VCENTER, HBRUSH, HDC, HFONT, TRANSPARENT,
};
use windows::Win32::UI::Controls::Dialogs::{
    GetSaveFileNameW, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, ODS_DISABLED, ODS_FOCUS, ODS_SELECTED, ODT_BUTTON,
};
use windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, IsWindowEnabled, SetFocus, VK_RETURN,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetClientRect, GetDlgItem, GetMessageW, GetWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowTextW, IsDialogMessageW, IsWindow, LoadCursorW, LoadIconW, MessageBoxW,
    RegisterClassExW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow,
    TranslateMessage, BM_CLICK, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_GROUPBOX, BS_OWNERDRAW,
    CBS_DROPDOWNLIST, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, DC_HASDEFID, DM_GETDEFID, DM_SETDEFID,
    ES_MULTILINE, GWLP_USERDATA, GWL_STYLE, GW_CHILD, HMENU, IDC_ARROW, IDI_APPLICATION,
    MB_ICONWARNING, MSG, SW_SHOW, WM_CLOSE, WM_COMMAND, WM_CTLCOLORBTN, WM_CTLCOLOREDIT,
    WM_CTLCOLORSTATIC, WM_DESTROY, WM_DPICHANGED, WM_DRAWITEM, WM_ERASEBKGND, WM_KEYDOWN,
    WM_NCCREATE, WM_PAINT, WNDCLASSEXW, WS_CAPTION, WS_EX_DLGMODALFRAME, WS_POPUP, WS_SYSMENU,
    WS_VISIBLE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_LEFT, ES_READONLY,
};

use crate::darkmode_ext::{set_dark_mode_for_child, set_dark_mode_for_dlg, set_kb_theme};
use crate::dialogs_ext::{
    about_info, dlu_x_to_px, dlu_y_to_px, load_warning_suppressed, save_warning_suppressed,
    selection_bitmask, SelectionOptions, SelectionResult, TooltipSpec, UpdatePolicy, KALABOOT_URL,
};
use crate::i18n::{t, Lang};
use crate::locales::LOCALES;
use crate::state::{DiskView, WueOptions};
use crate::theme::{colorref, Theme, ThemeMode, VERSION};
use crate::uia::{build_language_menu_entries, show_language_menu};
use crate::winutil::{
    checkbox_checked, combo_add, combo_get, combo_set, copy_to_clipboard, ctl, current_dpi,
    dpi_scale, draw_modern_button, draw_modern_check_box, get_text, handle_dpi_changed, hinstance,
    make_font, make_font_mono, make_font_symbol, pcw, set_checkbox, set_text, sx, wide,
    ControlVisualState, ST_BORDER, ST_LEFT, ST_TABSTOP, ST_VSCROLL,
};

const ID_OK: u32 = 1;
const ID_CANCEL: u32 = 2;
const ID_COPY_SHA256: u32 = 3;
/// Warning dialog "Do not show this message again" checkbox
/// (owner-drawn — see `paint_warning_checkbox`).
const ID_WARNING_DONT_SHOW: u32 = 4;
/// Checksum dialog note static (copy feedback is written here).
const ID_CHECKSUM_NOTE: u32 = 5;
/// Log dialog: the log edit, Clear and Save buttons.
const ID_LOG_EDIT: u32 = 6;
const ID_LOG_CLEAR: u32 = 7;
const ID_LOG_SAVE: u32 = 8;
/// New-version dialog: the website link static and the download
/// progress bar.
const ID_NEWVER_URL: u32 = 9;
const ID_NEWVER_PROGRESS: u32 = 17;
const ID_WUE_BYPASS: u32 = 10;
const ID_WUE_ONLINE: u32 = 11;
const ID_WUE_LOCAL: u32 = 12;
const ID_WUE_LOCAL_NAME: u32 = 13;
const ID_WUE_REGIONAL: u32 = 14;
const ID_WUE_PRIVACY: u32 = 15;
const ID_WUE_BITLOCKER: u32 = 16;
const ID_SETTINGS_THEME: u32 = 21;
const ID_SETTINGS_LANG: u32 = 22;
const ID_SETTINGS_TELEMETRY: u32 = 23;
const ID_SETTINGS_ABOUT: u32 = 30;
const ID_SETTINGS_LANG_MENU: u32 = 31;
const ID_LICENSE_BTN: u32 = 32;
const ID_ABOUT_URL: u32 = 33;
const ID_LICENSE_URL: u32 = 34;
/// Selection choices: `ID_SEL_BASE + i` (i < 16, Rufus `MAX_SELECTION`).
const ID_SEL_BASE: u32 = 40;
const ID_SEL_USERNAME: u32 = 56;
const ID_SEL_EDITION: u32 = 57;
/// List items: `ID_LIST_BASE + i` (i < 16).
const ID_LIST_BASE: u32 = 60;
const ID_UPDATE_FREQ: u32 = 70;
const ID_UPDATE_BETAS: u32 = 71;
const ID_UPDATE_CHECK_NOW: u32 = 72;
/// `SS_NOTIFY` (0x100) — static controls that report clicks.
const SS_NOTIFY: i32 = 0x100;
/// Rufus `MAX_SELECTION` — at most 16 choices per selection dialog.
const MAX_SELECTION_CHOICES: usize = 16;
/// Command-id base for the settings language menu (Rufus `UM_LANGUAGE_MENU`).
const LANGUAGE_MENU_BASE: u32 = 0x8000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogKind {
    Warning,
    Wue,
    Checksum,
    Settings,
    About,
    License,
    Selection,
    List,
    UpdatePolicy,
    NewVersion,
    Log,
}

struct DialogData {
    kind: DialogKind,
    theme: Theme,
    parent: HWND,
    disk: Option<DiskView>,
    checksums: Option<ChecksumSet>,
    wue: WueOptions,
    theme_mode: ThemeMode,
    language: String,
    telemetry: bool,
    result_ok: bool,
    header_hwnd: HWND,
    font: HFONT,
    font_bold: HFONT,
    /// Segoe UI Symbol 12 px — warning/question glyphs in dialogs.
    font_symbol: HFONT,
    /// Consolas 12 px — checksum hex values.
    font_mono: HFONT,
    bg_brush: HBRUSH,
    field_brush: HBRUSH,
    /// Header strip brush: `#FFC400` for WARNING, `#C81E1E` otherwise.
    header_brush: HBRUSH,
    /// Header text colour: black on warning yellow, white on danger red.
    header_fg: u32,
    /// BCP 47 codes behind the settings language combo (index-aligned
    /// with the combo items; built from `locales::LOCALES`).
    language_codes: Vec<String>,
    /// Selection dialog input (cloned so `collect_dialog_result` can
    /// read it back).
    selection_opts: Option<SelectionOptions>,
    /// Selection dialog result (filled on OK).
    selection_result: SelectionResult,
    /// List dialog selection (filled on OK, `-1` = none).
    list_selected: i32,
    /// Update-policy dialog state.
    update_policy: UpdatePolicy,
    include_betas: bool,
    /// "Check now" was pressed in the update-policy dialog.
    check_now: bool,
    /// Tooltip window attached to one control of this dialog
    /// (`attach_tooltip`; `HWND::default()` = none). Popped on
    /// `WM_DESTROY` so no tooltip outlives its dialog.
    tip_hwnd: HWND,
    /// Control id of this dialog's default button (interaction
    /// audit V-03): Enter activates it, `DM_GETDEFID` answers
    /// with it, and the focus lands on it when the dialog opens
    /// (V-04). Every dialog's primary action carries `ID_OK`
    /// (OK / Close / Download), so this is `ID_OK` from creation;
    /// `DM_SETDEFID` may change it.
    default_id: u32,
    /// Warning dialog: "Do not show this message again" (Rufus
    /// `IDD_NOTIFICATION` checkbox, interaction audit V-09).
    /// The checkbox is owner-drawn, so its state lives here, not
    /// in the button control.
    warning_dont_show: bool,
    /// New-version dialog: the Download button was pressed — the
    /// caller starts the download (see `show_new_version`).
    download_requested: bool,
    /// Log dialog: the user pressed Clear — the caller clears its
    /// stored log lines too (see `show_log`).
    log_cleared: bool,
}

impl DialogData {
    fn lang(&self) -> Lang {
        Lang::from_code(&self.language)
    }
}

fn centre_over(parent: HWND, w: i32, h: i32) -> (i32, i32) {
    unsafe {
        let mut r = windows::Win32::Foundation::RECT::default();
        if GetWindowRect(parent, &mut r).is_ok() {
            let x = r.left + (r.right - r.left - w) / 2;
            let y = r.top + (r.bottom - r.top - h) / 2;
            (x.max(0), y.max(0))
        } else {
            (CW_USEDEFAULT, CW_USEDEFAULT)
        }
    }
}

/// Panic guard: like the main `wndproc`, a panic must never unwind
/// across this extern boundary (it would abort the process with no
/// visible error). The panic hook in `crate::startup` already logs
/// the panic and shows a message box.
unsafe extern "system" fn dialog_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        dialog_wndproc_inner(hwnd, msg, wparam, lparam)
    })) {
        Ok(r) => r,
        Err(_) => {
            crate::startup::startup_log(&format!("panic caught in dialog_wndproc (msg={msg})"));
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

unsafe fn dialog_wndproc_inner(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
        let data = (*cs).lpCreateParams as isize;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, data);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DialogData;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let data = &mut *ptr;
    match msg {
        WM_ERASEBKGND => {
            // The dialog class has no background brush, so the default
            // erase paints white — that is why the update dialog showed
            // a white window behind dark controls. Fill with the
            // dialog's theme background instead (matches what
            // `WM_CTLCOLORSTATIC` returns for the labels).
            let hdc = HDC(wparam.0 as *mut c_void);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let _ = FillRect(hdc, &rc, data.bg_brush);
            LRESULT(1)
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let ctl_hwnd = HWND(lparam.0 as *mut c_void);
            if ctl_hwnd == data.header_hwnd {
                SetTextColor(hdc, COLORREF(colorref(data.header_fg)));
                SetBkMode(hdc, TRANSPARENT);
                return LRESULT(data.header_brush.0 as isize);
            }
            // C1 token wiring (redesign tokens §1.5): labels use
            // `theme.label` (not `theme.text`), edits keep
            // `theme.text` on the field brush, and a disabled
            // control's text is `theme.disabled_text` (≥ 3:1 on bg
            // and field — the Rufus palette's `#808080` on
            // `#383838` was 2.97:1). The dark-mode subclass passes
            // these messages through once the KB theme is
            // registered in `run_modal`, so this handler now runs
            // in both modes (color audit V-01).
            let fg = if !IsWindowEnabled(ctl_hwnd).as_bool() {
                data.theme.disabled_text
            } else if msg == WM_CTLCOLOREDIT {
                data.theme.text
            } else {
                data.theme.label
            };
            let bg_brush = if msg == WM_CTLCOLOREDIT {
                data.field_brush
            } else {
                data.bg_brush
            };
            SetTextColor(hdc, COLORREF(colorref(fg)));
            SetBkMode(hdc, TRANSPARENT);
            LRESULT(bg_brush.0 as isize)
        }
        DM_GETDEFID => {
            // Interaction audit V-03: the default button for
            // `IsDialogMessageW`'s Enter handling. Answered here
            // (not by `DefWindowProcW`) because this window is a
            // plain `CreateWindowExW` window, not a dialog-template
            // dialog — `DefWindowProcW` has no default id to give.
            if data.default_id == 0 {
                LRESULT(0)
            } else {
                LRESULT(data.default_id as isize | ((DC_HASDEFID as isize) << 16))
            }
        }
        DM_SETDEFID => {
            data.default_id = (wparam.0 & 0xFFFF) as u32;
            LRESULT(1)
        }
        WM_DPICHANGED => {
            // Layout audit P1-6: the dark-mode subclass already
            // applied the suggested rect + scale before this runs;
            // calling again is idempotent (C1), and in light mode
            // this arm is the only path. Fonts are created at the
            // DPI the dialog opened with and are NOT rebuilt here —
            // a mid-dialog DPI move keeps the old fonts (open
            // limitation, see the redesign report).
            let _ = handle_dpi_changed(hwnd, wparam, lparam);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            // Enter fallback (V-03): keyboard messages normally
            // go to the focused control, and `IsDialogMessageW`
            // routes Enter via `DM_GETDEFID` above — this arm only
            // fires when the dialog window itself receives the key
            // (e.g. focus somehow on the dialog, not a control).
            // A multiline edit keeps Enter for itself (newlines
            // in the About / copyrights / license / policy / log
            // text).
            if wparam.0 as u16 == VK_RETURN.0 {
                let focus = GetFocus();
                let mut multiline = false;
                if !focus.is_invalid() {
                    let style = GetWindowLongPtrW(focus, GWL_STYLE) as i32;
                    multiline = style & ES_MULTILINE != 0;
                }
                if !multiline && data.default_id != 0 {
                    let btn = child_by_id(hwnd, data.default_id);
                    if !btn.is_invalid() {
                        let _ = SendMessageW(btn, BM_CLICK, WPARAM(0), LPARAM(0));
                        return LRESULT(0);
                    }
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_DRAWITEM => {
            // Modern owner-drawn controls (C1 primitives): every
            // dialog push button is `BS_OWNERDRAW` and paints
            // through `draw_modern_button` (small radius, 1 px
            // border, solid 2 px focus ring — no system dotted
            // `DrawFocusRect`), and the Warning suppression
            // checkbox paints through `draw_modern_check_box`.
            // Owner-drawn buttons are not touched by the dark-mode
            // button subclass (`darkmode_ext` only subclasses the
            // `BS_PUSHBUTTON` / checkbox type bits), so this is
            // the only painter in both modes.
            let dis = lparam.0 as *const DRAWITEMSTRUCT;
            if dis.is_null() {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            let dis = &*dis;
            if dis.CtlID == ID_WARNING_DONT_SHOW {
                paint_warning_checkbox(data, dis);
                return LRESULT(1);
            }
            if dis.CtlType != ODT_BUTTON {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            paint_dialog_button(data, dis);
            LRESULT(1)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u32;
            match id {
                ID_OK => {
                    data.result_ok = true;
                    collect_dialog_result(hwnd, data);
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                ID_CANCEL => {
                    data.result_ok = false;
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                ID_COPY_SHA256 => {
                    // Interaction audit V-16: copying was silent.
                    // Now the button itself confirms ("✓ Copied")
                    // and the note line below says so in full, so
                    // the feedback is visible in both languages.
                    if let Some(sums) = data.checksums.clone() {
                        copy_to_clipboard(hwnd, &sums.sha256);
                        let lang = data.lang();
                        let copy_btn = child_by_id(hwnd, ID_COPY_SHA256);
                        if !copy_btn.is_invalid() {
                            set_text(copy_btn, t(lang, "copy_copied"));
                        }
                        let note = child_by_id(hwnd, ID_CHECKSUM_NOTE);
                        if !note.is_invalid() {
                            set_text(note, t(lang, "copy_copied_note"));
                        }
                    }
                    LRESULT(0)
                }
                ID_WARNING_DONT_SHOW => {
                    // Owner-drawn checkbox: the state lives in
                    // `DialogData` — toggle it and repaint the box.
                    data.warning_dont_show = !data.warning_dont_show;
                    let cb = child_by_id(hwnd, ID_WARNING_DONT_SHOW);
                    if !cb.is_invalid() {
                        let _ = InvalidateRect(cb, None, BOOL::from(true));
                    }
                    LRESULT(0)
                }
                ID_LOG_CLEAR => {
                    // Interaction audit V-14 (Rufus `IDD_LOG`
                    // Clear): empty the log view in the dialog and
                    // tell the caller to clear its stored lines too
                    // (`log_cleared`, read after `run_modal`).
                    let edit = child_by_id(hwnd, ID_LOG_EDIT);
                    if !edit.is_invalid() {
                        set_text(edit, "");
                    }
                    data.log_cleared = true;
                    LRESULT(0)
                }
                ID_LOG_SAVE => {
                    // Save the log view to a file (Rufus `IDD_LOG`
                    // Save). The file dialog + write live here so
                    // the dialog is self-contained; the caller only
                    // supplies the text.
                    let edit = child_by_id(hwnd, ID_LOG_EDIT);
                    if !edit.is_invalid() {
                        let text = get_text(edit);
                        if let Some(path) = pick_save_log_file(hwnd) {
                            if let Err(e) = std::fs::write(&path, text) {
                                warn_box(
                                    hwnd,
                                    "KalaBoot — Save Log",
                                    &format!("Could not save log: {e:?}"),
                                );
                            }
                        }
                    }
                    LRESULT(0)
                }
                ID_NEWVER_URL => {
                    open_url(data.parent, KALABOOT_URL);
                    LRESULT(0)
                }
                ID_WUE_LOCAL => {
                    // Enable the username edit only when its checkbox is on.
                    let edit = child_by_id(hwnd, ID_WUE_LOCAL_NAME);
                    if !edit.is_invalid() {
                        let on = checkbox_checked(HWND(lparam.0 as *mut c_void));
                        let _ = EnableWindow(edit, BOOL::from(on));
                    }
                    LRESULT(0)
                }
                ID_LICENSE_BTN => {
                    // License button in the About dialog (Rufus
                    // `AboutCallback`: `IDC_LICENSE`).
                    let parent = data.parent;
                    let theme = data.theme;
                    let lang = data.lang();
                    show_license(parent, theme, lang);
                    LRESULT(0)
                }
                ID_SETTINGS_ABOUT => {
                    let parent = data.parent;
                    let theme = data.theme;
                    let lang = data.lang();
                    show_about(parent, theme, lang);
                    LRESULT(0)
                }
                ID_SETTINGS_LANG_MENU => {
                    // "…" button next to the language combo: pop the
                    // language menu (Rufus `ShowLanguageMenu`) anchored
                    // at the combo box.
                    let combo = child_by_id(hwnd, ID_SETTINGS_LANG);
                    let mut r = windows::Win32::Foundation::RECT::default();
                    let _ = GetWindowRect(combo, &mut r);
                    // Entries + RTL mode from locales.rs (Rufus
                    // `ShowLanguageMenu` / `right_to_left_mode`).
                    let locales = crate::locales::LocaleSession::language_menu_entries();
                    let entries = build_language_menu_entries(
                        &locales,
                        &data.language,
                        crate::locales::is_right_to_left(&data.language),
                        LANGUAGE_MENU_BASE,
                    );
                    let rect = crate::uia::Rect {
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom,
                    };
                    if let Some(id) = show_language_menu(hwnd, rect, &entries, 20, false) {
                        let idx = (id - LANGUAGE_MENU_BASE) as usize;
                        if let Some(code) = data.language_codes.get(idx) {
                            data.language = code.clone();
                            combo_set(combo, idx as i32);
                        }
                    }
                    LRESULT(0)
                }
                ID_UPDATE_CHECK_NOW => {
                    // "Check now" in the update-policy dialog: close
                    // with OK and flag the check (the caller starts it).
                    data.check_now = true;
                    data.result_ok = true;
                    collect_dialog_result(hwnd, data);
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                ID_ABOUT_URL => {
                    open_url(data.parent, KALABOOT_URL);
                    LRESULT(0)
                }
                ID_LICENSE_URL => {
                    open_url(data.parent, "https://www.gnu.org/licenses/gpl-3.0.html");
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
        WM_CLOSE => {
            data.result_ok = false;
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            // Pop any tooltip attached to this dialog (Rufus
            // `PopTooltip`) so it never outlives its dialog.
            if !data.tip_hwnd.is_invalid() {
                crate::dialogs_ext::pop_tooltip(data.tip_hwnd);
            }
            LRESULT(0)
        }
        WM_PAINT => DefWindowProcW(hwnd, msg, wparam, lparam),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn child_by_id(parent: HWND, id: u32) -> HWND {
    unsafe { GetDlgItem(parent, id as i32).unwrap_or_default() }
}

/// Window text of a control, for `WM_DRAWITEM` painting (the
/// owner-drawn buttons carry their label as window text).
fn control_text(hwnd: HWND) -> String {
    unsafe {
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..len.max(0) as usize])
    }
}

/// Paint one owner-drawn dialog push button with the C1 modern
/// primitive: `theme.cancel_bg` fill, `theme.text` label, 1 px
/// border — pressed uses the C1 pressed pair (`cancel_pressed_bg`
/// / `cancel_pressed_text`, the white-mode 4.16:1 fix, color audit
/// V-02). The default button (interaction audit V-03) gets the
/// focus-colour border so it is recognisable before it has
/// keyboard focus; the focus ring itself is drawn by
/// `draw_modern_button` when `ODS_FOCUS` is set. Hover is not
/// tracked here (no `TrackMouseEvent` wiring in dialogs yet —
/// interaction audit V-13, same open item as the main window).
fn paint_dialog_button(data: &DialogData, dis: &DRAWITEMSTRUCT) {
    let pressed = dis.itemState.0 & ODS_SELECTED.0 != 0;
    let focused = dis.itemState.0 & ODS_FOCUS.0 != 0;
    let enabled = dis.itemState.0 & ODS_DISABLED.0 == 0;
    let is_default = dis.CtlID == data.default_id;
    let (fill, text_rgb) = if pressed {
        (data.theme.cancel_pressed_bg, data.theme.cancel_pressed_text)
    } else {
        (data.theme.cancel_bg, data.theme.text)
    };
    let border = if is_default {
        data.theme.focus
    } else {
        data.theme.border
    };
    let state = if enabled {
        ControlVisualState::enabled()
    } else {
        ControlVisualState::disabled()
    }
    .with_pressed(pressed)
    .with_focused(focused);
    let label = control_text(dis.hwndItem);
    let font = if is_default {
        data.font_bold
    } else {
        data.font
    };
    draw_modern_button(
        dis.hDC,
        dis.rcItem,
        fill,
        text_rgb,
        border,
        state,
        &data.theme,
        &label,
        font,
    );
}

/// Paint the Warning dialog's owner-drawn "Do not show this message
/// again" checkbox (C1 `draw_modern_check_box`): a 13 px box plus
/// the label text after it, both in theme colours. The box's focus
/// ring comes from `draw_modern_check_box`; the label is the
/// button's window text, so screen readers still get a name.
fn paint_warning_checkbox(data: &DialogData, dis: &DRAWITEMSTRUCT) {
    let hdc = dis.hDC;
    let rc = dis.rcItem;
    let enabled = dis.itemState.0 & ODS_DISABLED.0 == 0;
    let focused = dis.itemState.0 & ODS_FOCUS.0 != 0;
    let state = if enabled {
        ControlVisualState::enabled()
    } else {
        ControlVisualState::disabled()
    }
    .with_focused(focused);
    // 13 px box @100% (`draw_modern_check_box` contract),
    // vertically centred in the row.
    let box_px = sx(13);
    let box_top = rc.top + (rc.bottom - rc.top - box_px) / 2;
    let box_rect = RECT {
        left: rc.left,
        top: box_top,
        right: rc.left + box_px,
        bottom: box_top + box_px,
    };
    draw_modern_check_box(hdc, box_rect, data.warning_dont_show, state, &data.theme);
    let label = control_text(dis.hwndItem);
    let text_rgb = if enabled {
        data.theme.label
    } else {
        data.theme.disabled_text
    };
    unsafe {
        let old_font = SelectObject(hdc, data.font);
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(colorref(text_rgb)));
        let mut text_w = wide(&label);
        let mut text_rc = RECT {
            left: box_rect.right + sx(6),
            top: rc.top,
            right: rc.right,
            bottom: rc.bottom,
        };
        let _ = DrawTextW(
            hdc,
            &mut text_w,
            &mut text_rc,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(hdc, old_font);
    }
}

/// "Save log" file picker for the Log dialog (same filter and
/// default name as the main window's `pick_save_log_file` in
/// `app.rs` — duplicated here because `app.rs` is not reachable
/// from this module and the dialog must stay self-contained).
fn pick_save_log_file(parent: HWND) -> Option<std::path::PathBuf> {
    let mut buf = [0u16; 260];
    let filter =
        wide("Log files (*.log)\0*.log\0Text files (*.txt)\0*.txt\0All files (*.*)\0*.*\0\0");
    let file = wide("kalaboot.log");
    buf[..file.len().min(259)].copy_from_slice(&file[..file.len().min(259)]);
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: parent,
        lpstrFilter: pcw(&filter),
        nFilterIndex: 1,
        lpstrFile: windows::core::PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    let ok = unsafe { GetSaveFileNameW(&mut ofn).as_bool() };
    if !ok {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(std::path::PathBuf::from(String::from_utf16_lossy(
        &buf[..end],
    )))
}

/// Attach a Rufus-style tooltip (`CreateTooltipEx`, default
/// auto-pop delay) to one control of this dialog and remember it on
/// the dialog data so `WM_DESTROY` can pop it. Best-effort: a failed
/// tooltip never blocks the dialog (Rufus ignores `CreateTooltip`
/// failures the same way). One tooltip per dialog in current use —
/// attaching a second one replaces the remembered handle.
fn attach_tooltip(dlg: HWND, data: &mut DialogData, control_id: u32, message: &str) {
    let control = child_by_id(dlg, control_id);
    if control.is_invalid() {
        return;
    }
    // Tooltip max width is Rufus `150 * fScale` — the real DPI scale,
    // so the tip is readable on high-DPI displays too.
    let spec = TooltipSpec {
        message: message.to_string(),
        duration_ms: -1,
    };
    if let Ok(tip) =
        crate::dialogs_ext::create_tooltip(dlg, control, &spec, crate::winutil::dpi_scale())
    {
        data.tip_hwnd = tip;
    }
}

/// Read checkbox / combo values back into `data` when OK is pressed.
fn collect_dialog_result(hwnd: HWND, data: &mut DialogData) {
    match data.kind {
        DialogKind::Wue => {
            data.wue.bypass_tpm_secure_boot_ram =
                checkbox_checked(child_by_id(hwnd, ID_WUE_BYPASS));
            data.wue.remove_online_account = checkbox_checked(child_by_id(hwnd, ID_WUE_ONLINE));
            let local = checkbox_checked(child_by_id(hwnd, ID_WUE_LOCAL));
            data.wue.local_account_username = if local {
                get_text(child_by_id(hwnd, ID_WUE_LOCAL_NAME))
            } else {
                String::new()
            };
            data.wue.same_regional_options = checkbox_checked(child_by_id(hwnd, ID_WUE_REGIONAL));
            data.wue.disable_data_collection = checkbox_checked(child_by_id(hwnd, ID_WUE_PRIVACY));
            data.wue.disable_bitlocker_auto_encryption =
                checkbox_checked(child_by_id(hwnd, ID_WUE_BITLOCKER));
        }
        DialogKind::Settings => {
            data.theme_mode = match combo_get(child_by_id(hwnd, ID_SETTINGS_THEME)) {
                0 => ThemeMode::System,
                1 => ThemeMode::Black,
                _ => ThemeMode::White,
            };
            let lang = combo_get(child_by_id(hwnd, ID_SETTINGS_LANG));
            data.language = data
                .language_codes
                .get(lang as usize)
                .cloned()
                .unwrap_or_else(|| "en".into());
            data.telemetry = checkbox_checked(child_by_id(hwnd, ID_SETTINGS_TELEMETRY));
        }
        DialogKind::Selection => {
            let mut result = SelectionResult {
                mask: 0,
                username: String::new(),
                edition_index: -1,
                cancelled: false,
            };
            if let Some(opts) = &data.selection_opts {
                // Bitmask of the checked choices (Rufus
                // `SelectionDialog` returns a bitmask, bit `i` =
                // choice `i`).
                let mut selected = Vec::new();
                for i in 0..opts.choices.len().min(MAX_SELECTION_CHOICES) {
                    if checkbox_checked(child_by_id(hwnd, ID_SEL_BASE + i as u32)) {
                        selected.push(i);
                    }
                }
                result.mask = selection_bitmask(&selected);
                if opts.show_username {
                    result.username = get_text(child_by_id(hwnd, ID_SEL_USERNAME));
                }
                if opts.show_editions {
                    result.edition_index = combo_get(child_by_id(hwnd, ID_SEL_EDITION));
                }
            }
            data.selection_result = result;
        }
        DialogKind::List => {
            let mut sel = -1i32;
            for i in 0..MAX_SELECTION_CHOICES {
                if checkbox_checked(child_by_id(hwnd, ID_LIST_BASE + i as u32)) {
                    sel = i as i32;
                    break;
                }
            }
            data.list_selected = sel;
        }
        DialogKind::UpdatePolicy => {
            data.update_policy = match combo_get(child_by_id(hwnd, ID_UPDATE_FREQ)) {
                1 => UpdatePolicy::Daily,
                2 => UpdatePolicy::Weekly,
                3 => UpdatePolicy::Monthly,
                _ => UpdatePolicy::Never,
            };
            data.include_betas = combo_get(child_by_id(hwnd, ID_UPDATE_BETAS)) == 1;
        }
        DialogKind::NewVersion => {
            // The Download button carries `ID_OK`, so OK here
            // means "download requested" — the caller starts the
            // download (the dialog itself never downloads).
            data.download_requested = data.result_ok;
        }
        _ => {}
    }
}

fn register_dialog_class() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let name = wide("KalaBootDialog");
        let cls = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(dialog_wndproc),
            hInstance: hinstance(),
            hCursor: unsafe { LoadCursorW(HINSTANCE::default(), IDC_ARROW).unwrap_or_default() },
            hIcon: unsafe { LoadIconW(HINSTANCE::default(), IDI_APPLICATION).unwrap_or_default() },
            lpszClassName: pcw(&name),
            ..Default::default()
        };
        unsafe {
            RegisterClassExW(&cls);
        }
    });
}

/// `GWLP_USERDATA`-এ রাখা `DialogData`-র mutable রেফারেন্স।
/// `None` যখন পয়েন্টার null — উইন্ডো তৈরি ব্যর্থ হলে, অথবা
/// `WM_NCCREATE` এখনো `USERDATA` না বসালে। null পয়েন্টার
/// dereference (UB) এড়াতে প্রতিটা `show_*` ফাংশন এই helper
/// ব্যবহার করে; `None` পেলে dialog দেখানো বাতিল হয়।
///
/// # Safety
/// ফেরত রেফারেন্স শুধু dialog জীবিত থাকতে, UI thread-এই ব্যবহার
/// করা যাবে — box-টি `open_dialog` বানায়, `run_modal` মুক্ত করে।
/// একই মুহূর্তে দুটি `&mut` কখনো alive থাকে না (সব ব্যবহার
/// একই thread-এ ধারাবাহিক)।
fn dialog_data_mut(dlg: HWND) -> Option<&'static mut DialogData> {
    let ptr = unsafe { GetWindowLongPtrW(dlg, GWLP_USERDATA) as *mut DialogData };
    if ptr.is_null() {
        None
    } else {
        // SAFETY: null নয় (উপরে যাচাই করা); box-টি dialog-এর
        // জীবদ্দশায় alive থাকে — দেখুন `open_dialog` / `run_modal`।
        Some(unsafe { &mut *ptr })
    }
}

fn open_dialog(parent: HWND, title: &str, w: i32, h: i32, data: DialogData) -> HWND {
    register_dialog_class();
    // `w`/`h` are 96-DPI *client* pixels — every control layout in
    // this file positions controls in client coordinates assuming
    // the client area is `w` x `h`.
    //
    // ROOT CAUSE of the clipped dialog bottoms (verification report
    // §7.1: Update Policy "Close" half-cut, About "License"/"OK"
    // missing, Checksum note + "Copy SHA-256" cut, Log Clear/Save/
    // Close not visible): the scaled size used to be passed to
    // `CreateWindowExW` as the *window* (outer) size. With
    // `WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_EX_DLGMODALFRAME`
    // the caption (~29-31 px at 100% DPI) plus the dialog frame
    // shrink the real client area by that much, so the bottom ~30 px
    // of content overflowed below the client area. Convert the
    // desired client rect to a window rect first
    // (`AdjustWindowRectExForDpi`, per-monitor DPI — the process is
    // per-monitor-V2 aware, so the plain `AdjustWindowRectEx`
    // system-DPI metrics would be wrong above 100%), and centre
    // the resulting *window* rect over the parent. This one change
    // fixes every dialog built here (Warning, WUE, Checksum,
    // Settings, About, License, Selection, List, Update Policy,
    // New Version, Log) — they all share this constructor.
    let (cw, ch) = (sx(w), sx(h));
    let style = WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE;
    let ex_style = WS_EX_DLGMODALFRAME;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: cw,
        bottom: ch,
    };
    let adjusted =
        unsafe { AdjustWindowRectExForDpi(&mut rect, style, FALSE, ex_style, current_dpi()) };
    if adjusted.is_err() {
        // Fall back to the DPI-unaware variant; if that fails too,
        // the window keeps the old (clipped) size rather than not
        // opening at all.
        unsafe {
            let _ = AdjustWindowRectEx(&mut rect, style, FALSE, ex_style);
        }
    }
    let (ww, wh) = (rect.right - rect.left, rect.bottom - rect.top);
    let (x, y) = centre_over(parent, ww, wh);
    let cls = wide("KalaBootDialog");
    let ttl = wide(title);
    let boxed = Box::new(data);
    let ptr = Box::into_raw(boxed);
    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            pcw(&cls),
            pcw(&ttl),
            style,
            x,
            y,
            ww,
            wh,
            parent,
            HMENU::default(),
            hinstance(),
            Some(ptr as *const c_void),
        )
        .unwrap_or_default()
    };
    if hwnd.is_invalid() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
    hwnd
}

/// Pump messages until the dialog window is gone. Returns the data
/// box, or `None` when the `DialogData` box could not be recovered
/// (its `USERDATA` pointer was null — the box is then leaked rather
/// than freed from a null pointer, which would be UB).
fn run_modal(parent: HWND, dlg: HWND) -> Option<Box<DialogData>> {
    unsafe {
        let _ = EnableWindow(parent, FALSE);
        let _ = ShowWindow(dlg, SW_SHOW);
        // USERDATA পয়েন্টার উইন্ডো জীবিত থাকতেই ধরে রাখা হয়:
        // `DestroyWindow`-এর পর dead HWND-এ `GetWindowLongPtrW`
        // 0 দিতে পারে, তাই লুপের পরে পড়লে `Box::from_raw(null)`
        // (UB) হতো।
        let ptr = GetWindowLongPtrW(dlg, GWLP_USERDATA) as *mut DialogData;
        // Palette unification (color audit V-01, C1): register the
        // dialog's KB theme before any painting happens, so the
        // dark-mode subclass passes `WM_CTLCOLOR*` through to this
        // file's token-driven handler (Warning yellow, danger red,
        // label / disabled colours) instead of answering with the
        // Rufus palette. The main window already registers the
        // same theme, but a dialog can open first — registering
        // again is harmless (same `Theme` value).
        if !ptr.is_null() {
            set_kb_theme((*ptr).theme);
        }
        // Dark mode (Rufus `SetDarkModeForDlg` + `SetDarkModeForChild`):
        // applied here, after every control exists, so the subclass
        // paint procedures cover the whole dialog.
        if !ptr.is_null() && (*ptr).theme.dark {
            set_dark_mode_for_dlg(dlg);
            set_dark_mode_for_child(dlg);
        }
        let _ = SetForegroundWindow(dlg);
        // Interaction audit V-04: move focus into the modal on
        // open (WAI-ARIA APG `dialog-focus`) — the default button
        // when there is one, otherwise the first child control —
        // so Space / Enter work without a first Tab press, and a
        // screen reader lands inside the dialog.
        if !ptr.is_null() {
            let default_id = (*ptr).default_id;
            let mut target = HWND::default();
            if default_id != 0 {
                target = child_by_id(dlg, default_id);
            }
            if target.is_invalid() {
                target = GetWindow(dlg, GW_CHILD).unwrap_or_default();
            }
            if !target.is_invalid() {
                let _ = SetFocus(target);
            }
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            // Tab / Shift-Tab between dialog controls (IsDialogMessageW).
            if IsDialogMessageW(dlg, &msg).as_bool() {
                if !IsWindow(dlg).as_bool() {
                    break;
                }
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
            if !IsWindow(dlg).as_bool() {
                break;
            }
        }
        let _ = EnableWindow(parent, TRUE);
        let _ = SetForegroundWindow(parent);
        if ptr.is_null() {
            // Box-টি আর উদ্ধার করা যাবে না — leak মেনে নেওয়া হলো,
            // null থেকে `Box::from_raw` করার চেয়ে নিরাপদ।
            return None;
        }
        // The window is destroyed; the box is still alive (freed here).
        let boxed = Box::from_raw(ptr);
        // Clean up GDI objects created for this dialog.
        let _ = DeleteObject(boxed.font);
        let _ = DeleteObject(boxed.font_bold);
        let _ = DeleteObject(boxed.font_symbol);
        let _ = DeleteObject(boxed.font_mono);
        let _ = DeleteObject(boxed.bg_brush);
        let _ = DeleteObject(boxed.field_brush);
        let _ = DeleteObject(boxed.header_brush);
        Some(boxed)
    }
}

fn new_dialog_data(kind: DialogKind, theme: Theme, parent: HWND, lang: Lang) -> DialogData {
    unsafe {
        DialogData {
            kind,
            theme,
            parent,
            disk: None,
            checksums: None,
            wue: WueOptions::default(),
            theme_mode: ThemeMode::System,
            language: match lang {
                Lang::En => "en".into(),
                Lang::Bn => "bn".into(),
            },
            telemetry: false,
            result_ok: false,
            header_hwnd: HWND::default(),
            // Rufus dialog font: Segoe UI Symbol 9pt ≈ 12 px at 100%.
            // The body font is Segoe UI; Segoe UI Symbol is used only
            // for glyph controls (warning/question icons), Consolas
            // only for checksum hex values.
            font: make_font(false, -12),
            font_bold: make_font(true, -12),
            font_symbol: make_font_symbol(false, -12),
            font_mono: make_font_mono(false, -12),
            language_codes: Vec::new(),
            selection_opts: None,
            selection_result: SelectionResult::cancelled(),
            list_selected: -1,
            update_policy: UpdatePolicy::Daily,
            include_betas: false,
            check_now: false,
            tip_hwnd: HWND::default(),
            default_id: ID_OK,
            warning_dont_show: false,
            download_requested: false,
            log_cleared: false,
            // C1 token wiring: the dialog background is
            // `theme.dlg_bg` (one token per mode — the Figma
            // `#161617` value is retired, see `theme.rs`), not
            // the generic `theme.bg` (same value today, but the
            // token is what the audit binds).
            bg_brush: CreateSolidBrush(COLORREF(colorref(theme.dlg_bg))),
            field_brush: CreateSolidBrush(COLORREF(colorref(theme.field))),
            // Header strip: `Theme` fields, not the `KB_WARNING` /
            // `KB_DANGER` consts (C1 API table) — same values, but
            // the theme is the single source of truth, so a future
            // token change flows here too. Warning yellow takes
            // black text (11.82:1), danger red takes white (5.74:1).
            header_brush: CreateSolidBrush(COLORREF(colorref(if kind == DialogKind::Warning {
                theme.warning
            } else {
                theme.danger
            }))),
            header_fg: if kind == DialogKind::Warning {
                0x11_11_11
            } else {
                0xFF_FF_FF
            },
        }
    }
}

/// OK / Cancel pair — Rufus `88×23` px, right-aligned: Cancel 14 px
/// from the dialog's right (client) edge, OK 16 px to its left.
/// The client width comes from `GetClientRect` (unscaled to 96 DPI),
/// so the pair stays right-aligned whatever the dialog width is.
///
/// Both buttons are `BS_OWNERDRAW` and paint through
/// `draw_modern_button` in `WM_DRAWITEM` (C1 modern button, focus
/// ring included). The OK button is the dialog's default button
/// (`DialogData::default_id` = `ID_OK`, interaction audit V-03):
/// Enter activates it via `DM_GETDEFID` / the `WM_KEYDOWN`
/// fallback, and focus lands on it when the dialog opens (V-04).
fn ok_cancel(dlg: HWND, data: &DialogData, y: i32, ok_text: &str) {
    let mut rc = RECT::default();
    let client_w = unsafe {
        let _ = GetClientRect(dlg, &mut rc);
        (rc.right as f32 / dpi_scale()).round() as i32
    };
    ctl(
        "BUTTON",
        ok_text,
        BS_OWNERDRAW | ST_TABSTOP,
        client_w - 206,
        y,
        88,
        23,
        dlg,
        ID_OK,
        data.font_bold,
    );
    ctl(
        "BUTTON",
        t(data.lang(), "cancel"),
        BS_OWNERDRAW | ST_TABSTOP,
        client_w - 102,
        y,
        88,
        23,
        dlg,
        ID_CANCEL,
        data.font,
    );
}

/// WARNING dialog — shown before any write.
/// "ALL DATA WILL BE DESTROYED" + disk name / size / serial + OK / Cancel.
/// Returns `true` only when the user pressed OK.
///
/// The suppression checkbox ("Do not show this message again",
/// Rufus `IDD_NOTIFICATION`) is read through
/// [`show_warning_suppressible`]; this wrapper persists the flag
/// (registry, next to the update settings) and honours it: once the
/// user has checked the box on an earlier write, later writes skip
/// the dialog entirely and return `true` at once — Rufus suppresses
/// the notification the same way. The `app.rs` write flow keeps
/// calling this one function, so the skip needs no call-site change.
pub fn show_warning(parent: HWND, theme: Theme, lang: Lang, disk: &DiskView) -> bool {
    if load_warning_suppressed() {
        return true;
    }
    let (ok, dont_show) = show_warning_suppressible(parent, theme, lang, disk);
    if dont_show {
        save_warning_suppressed(true);
    }
    ok
}

/// WARNING dialog with the suppression flag: returns
/// `(ok_pressed, dont_show_again)`. The caller persists
/// `dont_show_again` (e.g. next to the update settings) and skips
/// the warning on later writes while it is set — Rufus suppresses
/// the notification the same way.
pub fn show_warning_suppressible(
    parent: HWND,
    theme: Theme,
    lang: Lang,
    disk: &DiskView,
) -> (bool, bool) {
    let mut data = new_dialog_data(DialogKind::Warning, theme, parent, lang);
    data.disk = Some(disk.clone());
    let dlg = open_dialog(parent, t(data.lang(), "warning_title"), 520, 300, data);
    if dlg.is_invalid() {
        return (false, false);
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return (false, false);
    };
    let header = ctl(
        "STATIC",
        t(d.lang(), "warning_header"),
        ST_LEFT,
        0,
        0,
        520,
        36,
        dlg,
        0,
        d.font_bold,
    );
    d.header_hwnd = header;
    // Warning triangle glyph (Figma: yellow triangle + black "!";
    // the triangle itself is not drawn yet — the glyph marks the
    // slot at Rufus's icon rect, 35×38 px).
    ctl(
        "STATIC",
        "⚠",
        ST_LEFT,
        20,
        52,
        30,
        30,
        dlg,
        0,
        d.font_symbol,
    );
    ctl(
        "STATIC",
        t(d.lang(), "warning_destroy"),
        ST_LEFT,
        56,
        52,
        444,
        22,
        dlg,
        0,
        d.font_bold,
    );
    let body = format!(
        "Disk: {}\nSize: {}\nSerial: {}\nDrive: {}",
        disk.name,
        crate::state::format_size_gb(disk.size_bytes),
        if disk.serial.is_empty() {
            "(unknown)"
        } else {
            &disk.serial
        },
        disk.drive_letter
            .map(|c| format!("{c}:"))
            .unwrap_or_else(|| "—".to_string()),
    );
    ctl("STATIC", &body, ST_LEFT, 56, 84, 444, 90, dlg, 0, d.font);
    // 40 px tall, not 22: the Bengali text ("এটি ফেরানো যাবে না। …")
    // wraps to two lines at 444 px — a 22 px static cut the second
    // line (Bengali label clipping check, layout audit P1-1 class).
    // English stays one line and leaves the extra space empty.
    ctl(
        "STATIC",
        t(d.lang(), "warning_undone"),
        ST_LEFT,
        56,
        180,
        444,
        40,
        dlg,
        0,
        d.font,
    );
    // Rufus `IDD_NOTIFICATION` checkbox (8,39,248,10 DLU):
    // owner-drawn so it paints with the C1 modern checkbox
    // (`draw_modern_check_box`) instead of the OS box.
    let dont_show_label = t(d.lang(), "warning_dont_show_again");
    ctl(
        "BUTTON",
        dont_show_label,
        BS_OWNERDRAW | ST_TABSTOP,
        56,
        226,
        444,
        19,
        dlg,
        ID_WARNING_DONT_SHOW,
        d.font,
    );
    ok_cancel(dlg, d, 254, t(d.lang(), "ok"));
    let Some(out) = run_modal(parent, dlg) else {
        return (false, false);
    };
    (out.result_ok, out.warning_dont_show)
}

/// Windows User Experience dialog — the 6 LabConfig / OOBE bypass options.
/// All opt-in, all warned. No option claims to bypass the CPU
/// POPCNT / SSE4.2 requirement (Windows 11 24H2+): the dialog says so.
pub fn show_wue(parent: HWND, theme: Theme, lang: Lang, wue: &mut WueOptions) -> bool {
    let mut data = new_dialog_data(DialogKind::Wue, theme, parent, lang);
    data.wue = wue.clone();
    let dlg = open_dialog(parent, t(data.lang(), "wue_title"), 560, 337, data);
    if dlg.is_invalid() {
        return false;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return false;
    };
    ctl(
        "STATIC",
        t(d.lang(), "wue_intro"),
        ST_LEFT,
        20,
        16,
        520,
        44,
        dlg,
        0,
        d.font,
    );
    let labels = [
        (
            ID_WUE_BYPASS,
            t(d.lang(), "wue_bypass"),
            d.wue.bypass_tpm_secure_boot_ram,
        ),
        (
            ID_WUE_ONLINE,
            t(d.lang(), "wue_online"),
            d.wue.remove_online_account,
        ),
        (
            ID_WUE_LOCAL,
            t(d.lang(), "wue_local"),
            !d.wue.local_account_username.is_empty(),
        ),
        (
            ID_WUE_REGIONAL,
            t(d.lang(), "wue_regional"),
            d.wue.same_regional_options,
        ),
        (
            ID_WUE_PRIVACY,
            t(d.lang(), "wue_privacy"),
            d.wue.disable_data_collection,
        ),
        (
            ID_WUE_BITLOCKER,
            t(d.lang(), "wue_bitlocker"),
            d.wue.disable_bitlocker_auto_encryption,
        ),
    ];
    // Rufus pitch 19 px (was 30 px, which made the dialog 470 px
    // tall for 6 options). The username edit sits indented under the
    // 3rd checkbox (local account) at y=129 — the old position
    // (156) overlapped the 4th checkbox (162).
    let mut y = 72;
    let mut name_edit = HWND::default();
    for (i, (id, label, checked)) in labels.iter().enumerate() {
        let cb = ctl(
            "BUTTON",
            label,
            BS_AUTOCHECKBOX | ST_TABSTOP,
            20,
            y,
            520,
            19,
            dlg,
            *id,
            d.font,
        );
        set_checkbox(cb, *checked);
        y += 19;
        if i == 2 {
            name_edit = ctl(
                "EDIT",
                &d.wue.local_account_username,
                ES_LEFT | ES_AUTOHSCROLL | ST_BORDER | ST_TABSTOP,
                44,
                y,
                240,
                26,
                dlg,
                ID_WUE_LOCAL_NAME,
                d.font,
            );
            y += 31; // 26 px edit + 5 px gap
        }
    }
    unsafe {
        let _ = EnableWindow(
            name_edit,
            BOOL::from(!d.wue.local_account_username.is_empty()),
        );
    }
    // 54 px tall, not 44: the Bengali note wraps to three lines
    // at 520 px when the second line overflows — 44 px cut the
    // third line's descenders (Bengali label clipping check).
    // English stays two lines; buttons sit at y=300, so the
    // extra 10 px still leaves an 11 px gap.
    ctl(
        "STATIC",
        t(d.lang(), "wue_cpu_note"),
        ST_LEFT,
        20,
        235,
        520,
        54,
        dlg,
        0,
        d.font,
    );
    ok_cancel(dlg, d, 300, t(d.lang(), "ok"));
    let Some(out) = run_modal(parent, dlg) else {
        return false;
    };
    if out.result_ok {
        *wue = out.wue.clone();
    }
    out.result_ok
}

/// Checksum dialog — MD5 / SHA-1 / SHA-256 / SHA-512 (FR-08).
///
/// All four values come from `kalaboot_core::checksums_file`, computed
/// in a single streaming pass when the ISO was verified. No checksum
/// is shown until it has actually been computed.
///
/// Full-hash display (redesign check): the value edits are 345 px
/// wide in Consolas 12 px (~7.2 px/char) — MD5 (32 chars, ~230 px)
/// and SHA-1 (40 chars, ~288 px) fit on one line; SHA-256 (64 chars)
/// and SHA-512 (128 chars) are multiline and wrap to 2 / 3 lines in
/// their 41 px / 66 px edits, so no hash is ever cut. With no ISO
/// all four show "—" (Rufus has no such state — its dialog only
/// opens after computing — so the note below explains it) and the
/// Copy button is disabled.
pub fn show_checksum(parent: HWND, theme: Theme, lang: Lang, sums: Option<&ChecksumSet>) {
    let mut data = new_dialog_data(DialogKind::Checksum, theme, parent, lang);
    data.checksums = sums.cloned();
    let dlg = open_dialog(parent, t(data.lang(), "checksum_title"), 527, 269, data);
    if dlg.is_invalid() {
        return;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return;
    };
    let none = "—".to_string();
    // D-20 (Figma Step 5 / Rufus `IDD_HASH`): SHA-512 is disabled
    // by default in Rufus and only enabled with <Alt>-<H> in the
    // main window, so its box shows the "Use <Alt>-<H> …" hint
    // instead of a value. The core always computes SHA-512 once an
    // ISO is verified, so the hint shows here exactly when no
    // checksums exist yet (or the value is empty). The <Alt>-<H>
    // enable path itself lives in the main window (`app.rs`), not
    // in this dialog.
    let sha512_value = d
        .checksums
        .as_ref()
        .map(|c| c.sha512.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| t(d.lang(), "checksum_sha512_hint").to_string());
    let rows: [(&str, String); 4] = [
        (
            "MD5",
            d.checksums
                .as_ref()
                .map(|c| c.md5.clone())
                .unwrap_or_else(|| none.clone()),
        ),
        (
            "SHA-1",
            d.checksums
                .as_ref()
                .map(|c| c.sha1.clone())
                .unwrap_or_else(|| none.clone()),
        ),
        (
            "SHA-256",
            d.checksums
                .as_ref()
                .map(|c| c.sha256.clone())
                .unwrap_or_else(|| none.clone()),
        ),
        ("SHA-512", sha512_value),
    ];
    // Rufus `IDD_HASH` rects (see docs/rufus-original-sizes.md):
    // MD5 / SHA-1 are single-line 23 px edits; SHA-256 (64 hex) and
    // SHA-512 (128 hex) are multiline 41 px / 66 px edits. Hash
    // values are monospace (Figma).
    let rects: [(i32, i32, i32, i32, i32, i32, bool); 4] = [
        // (label x, label y, edit x, edit y, edit w, edit h, multiline)
        (16, 19, 70, 17, 345, 23, false),
        (16, 49, 70, 47, 345, 23, false),
        (16, 79, 70, 77, 345, 41, true),
        (16, 129, 70, 126, 345, 66, true),
    ];
    for ((label, value), (lx, ly, ex, ey, ew, eh, multi)) in rows.iter().zip(rects) {
        ctl(
            "STATIC",
            label,
            ST_LEFT,
            lx,
            ly,
            32,
            15,
            dlg,
            0,
            d.font_bold,
        );
        let style = if multi {
            ES_LEFT
                | ES_MULTILINE
                | ES_AUTOVSCROLL
                | ST_BORDER
                | ES_READONLY
                | ST_VSCROLL
                | ST_TABSTOP
        } else {
            ES_LEFT | ES_AUTOHSCROLL | ST_BORDER | ES_READONLY | ST_TABSTOP
        };
        ctl("EDIT", value, style, ex, ey, ew, eh, dlg, 0, d.font_mono);
    }
    let copy_btn = ctl(
        "BUTTON",
        t(d.lang(), "copy_sha256"),
        BS_OWNERDRAW | ST_TABSTOP,
        425,
        77,
        88,
        23,
        dlg,
        ID_COPY_SHA256,
        d.font,
    );
    // No ISO, no hash: there is nothing to copy — disable the
    // button instead of letting it silently do nothing (the
    // four "—" fields + the note below already say why).
    if d.checksums.is_none() {
        unsafe {
            let _ = EnableWindow(copy_btn, BOOL::from(false));
        }
    }
    // 36 px tall at y=192 (was 28 px at y=196): the Bengali note
    // ("ISO যাচাই করার সময় …") wraps to two lines at 495 px —
    // 28 px cut the second line's descenders. Buttons sit at
    // y=232, so the taller note still leaves a 4 px gap.
    ctl(
        "STATIC",
        t(d.lang(), "checksum_note"),
        ST_LEFT,
        16,
        192,
        495,
        36,
        dlg,
        ID_CHECKSUM_NOTE,
        d.font,
    );
    ok_cancel(dlg, d, 232, t(d.lang(), "close"));
    // "Close" is really OK here; Cancel also just closes.
    let _ = run_modal(parent, dlg);
}

/// Settings dialog — theme (System default), language, telemetry (off).
pub fn show_settings(
    parent: HWND,
    theme: Theme,
    lang: Lang,
    mode: &mut ThemeMode,
    language: &mut String,
    telemetry: &mut bool,
) -> bool {
    let mut data = new_dialog_data(DialogKind::Settings, theme, parent, lang);
    data.theme_mode = *mode;
    data.language = language.clone();
    data.telemetry = *telemetry;
    let dlg = open_dialog(parent, t(data.lang(), "settings_title"), 520, 300, data);
    if dlg.is_invalid() {
        return false;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return false;
    };
    ctl(
        "STATIC",
        t(d.lang(), "settings_theme"),
        ST_LEFT,
        20,
        20,
        120,
        22,
        dlg,
        0,
        d.font_bold,
    );
    let theme_cb = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_TABSTOP,
        150,
        18,
        200,
        120,
        dlg,
        ID_SETTINGS_THEME,
        d.font,
    );
    for item in [
        t(d.lang(), "theme_system"),
        t(d.lang(), "theme_black"),
        t(d.lang(), "theme_white"),
    ] {
        combo_add(theme_cb, item);
    }
    combo_set(
        theme_cb,
        match d.theme_mode {
            ThemeMode::System => 0,
            ThemeMode::Black => 1,
            ThemeMode::White => 2,
        },
    );
    ctl(
        "STATIC",
        t(d.lang(), "settings_language"),
        ST_LEFT,
        20,
        60,
        120,
        22,
        dlg,
        0,
        d.font_bold,
    );
    let lang_cb = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_TABSTOP,
        150,
        58,
        200,
        120,
        dlg,
        ID_SETTINGS_LANG,
        d.font,
    );
    // All 38 Rufus locales (locales.rs), not just en/bn: the combo
    // shows the locale display name, `language_codes` keeps the BCP
    // code behind each index. Bengali is one of the 38.
    let codes: Vec<String> = LOCALES.iter().map(|l| l.code.to_string()).collect();
    for loc in LOCALES {
        combo_add(lang_cb, loc.name);
    }
    let sel = codes.iter().position(|c| c == &d.language).unwrap_or(0);
    combo_set(lang_cb, sel as i32);
    d.language_codes = codes;
    // "…" pops the language menu (Rufus `ShowLanguageMenu`) anchored
    // at the combo box.
    ctl(
        "BUTTON",
        "…",
        BS_OWNERDRAW | ST_TABSTOP,
        360,
        58,
        40,
        26,
        dlg,
        ID_SETTINGS_LANG_MENU,
        d.font,
    );
    let tele = ctl(
        "BUTTON",
        t(d.lang(), "settings_telemetry"),
        BS_AUTOCHECKBOX | ST_TABSTOP,
        20,
        104,
        460,
        24,
        dlg,
        ID_SETTINGS_TELEMETRY,
        d.font,
    );
    set_checkbox(tele, d.telemetry);
    ctl(
        "STATIC",
        &format!(
            "KalaBoot v{VERSION} • Portable, no installation.\nSettings are stored locally; nothing is uploaded."
        ),
        ST_LEFT,
        20,
        140,
        460,
        44,
        dlg,
        0,
        d.font,
    );
    ctl(
        "BUTTON",
        t(d.lang(), "about_title"),
        BS_OWNERDRAW | ST_TABSTOP,
        20,
        184,
        160,
        30,
        dlg,
        ID_SETTINGS_ABOUT,
        d.font,
    );
    ok_cancel(dlg, d, 220, t(d.lang(), "ok"));
    let Some(out) = run_modal(parent, dlg) else {
        return false;
    };
    if out.result_ok {
        *mode = out.theme_mode;
        *language = out.language.clone();
        *telemetry = out.telemetry;
    }
    out.result_ok
}

/// Open a URL in the default browser (Rufus `AboutCallback` /
/// `LicenseCallback`: `EN_LINK` → `ShellExecute`).
fn open_url(parent: HWND, url: &str) {
    let op = wide("open");
    let f = wide(url);
    unsafe {
        let _ = ShellExecuteW(
            parent,
            pcw(&op),
            pcw(&f),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

/// About dialog — Rufus `CreateAboutBox` / `AboutCallback`
/// (`stdlg.c`): version line, blurb, copyrights, website link (click
/// opens the browser), License button. The data comes from
/// `dialogs_ext::about_info`.
pub fn show_about(parent: HWND, theme: Theme, lang: Lang) {
    let data = new_dialog_data(DialogKind::About, theme, parent, lang);
    let info = about_info(VERSION);
    // Rufus `IDD_ABOUT` 558×444 px (see docs/rufus-original-sizes.md):
    // blurb (79,13,469,201), copyrights (81,216,467,171), License
    // (81,405,88,23), OK (443,405,88,23). The icon slot (19,15,35,38)
    // stays empty — no icon is drawn yet (documented gap). The
    // website link has no Rufus slot, so the copyrights edit is
    // 21 px shorter (150 px) to make room for it at y=372.
    let dlg = open_dialog(parent, t(data.lang(), "about_title"), 558, 444, data);
    if dlg.is_invalid() {
        return;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return;
    };
    ctl(
        "STATIC",
        &info.version_line,
        ST_LEFT,
        79,
        13,
        469,
        22,
        dlg,
        0,
        d.font_bold,
    );
    ctl(
        "STATIC", info.blurb, ST_LEFT, 79, 39, 469, 162, dlg, 0, d.font,
    );
    ctl(
        "EDIT",
        info.copyrights,
        ES_LEFT | ES_MULTILINE | ES_READONLY | ST_BORDER | ST_VSCROLL,
        81,
        216,
        467,
        150,
        dlg,
        0,
        d.font,
    );
    // Website link (Rufus `EN_LINK` → `ShellExecute`).
    ctl(
        "STATIC",
        info.url,
        ST_LEFT | SS_NOTIFY,
        81,
        372,
        467,
        22,
        dlg,
        ID_ABOUT_URL,
        d.font,
    );
    // Hovering the link shows its destination (the label already is
    // the URL, but the tooltip also covers the underlined/visited
    // states where the text may be truncated).
    attach_tooltip(dlg, &mut *d, ID_ABOUT_URL, info.url);
    ctl(
        "BUTTON",
        t(d.lang(), "about_license"),
        BS_OWNERDRAW | ST_TABSTOP,
        81,
        405,
        88,
        23,
        dlg,
        ID_LICENSE_BTN,
        d.font,
    );
    ok_cancel(dlg, d, 405, t(d.lang(), "close"));
    let _ = run_modal(parent, dlg);
}

/// License dialog — Rufus `LicenseCallback` (`stdlg.c`): the full
/// GPLv3 text (this repo's `LICENSE`) in a read-only multiline edit,
/// plus a link to gnu.org. No RichEdit — a plain EDIT, like the
/// rest of KalaBoot's dialogs.
pub fn show_license(parent: HWND, theme: Theme, lang: Lang) {
    let data = new_dialog_data(DialogKind::License, theme, parent, lang);
    // Rufus `IDD_LICENSE` 586×399 px: text edit (12,13,562,330),
    // Close (487,360,88,23). The GPL URL link has no Rufus slot, so
    // the edit is 20 px shorter (310 px) and the link sits at y=329.
    let dlg = open_dialog(parent, t(data.lang(), "license_title"), 586, 399, data);
    if dlg.is_invalid() {
        return;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return;
    };
    ctl(
        "EDIT",
        include_str!("../../../LICENSE"),
        ES_LEFT | ES_MULTILINE | ES_READONLY | ST_BORDER | ST_VSCROLL,
        12,
        13,
        562,
        310,
        dlg,
        0,
        d.font,
    );
    ctl(
        "STATIC",
        "https://www.gnu.org/licenses/gpl-3.0.html",
        ST_LEFT | SS_NOTIFY,
        12,
        329,
        562,
        22,
        dlg,
        ID_LICENSE_URL,
        d.font,
    );
    // Hovering the link shows its destination.
    attach_tooltip(
        dlg,
        &mut *d,
        ID_LICENSE_URL,
        "https://www.gnu.org/licenses/gpl-3.0.html",
    );
    ok_cancel(dlg, d, 360, t(d.lang(), "close"));
    let _ = run_modal(parent, dlg);
}

/// Selection dialog — Rufus `SelectionDialog` / `SelectionCallback`
/// (`stdlg.c`): radio buttons (single choice) or check boxes
/// (multi-select bitmask), optional username edit and edition combo,
/// warning (`⚠`) or question (`?`) icon. Returns the
/// [`SelectionResult`] (bitmask + username + edition); `cancelled`
/// when the user closed without choosing. At most 16 choices (Rufus
/// `MAX_SELECTION`); extra choices are ignored.
pub fn show_selection(
    parent: HWND,
    theme: &Theme,
    lang: Lang,
    opts: &SelectionOptions,
) -> SelectionResult {
    let mut data = new_dialog_data(DialogKind::Selection, *theme, parent, lang);
    data.selection_opts = Some(opts.clone());
    let n = opts.choices.len().min(MAX_SELECTION_CHOICES);
    // Rufus `IDD_SELECTION` 546 px wide (see
    // docs/rufus-original-sizes.md): icon (11,11,35,38), message
    // (61,9,471,15), choices (61,34+i×24,471,19), buttons 46 px
    // below the last choice. The message box is 40 px tall here
    // (multiline safety), so the buttons sit 22 px below the last
    // choice instead — same total height as Rufus for n ≥ 2.
    let mut buttons_y = 74 + (n as i32) * 24;
    if opts.show_username {
        buttons_y += 56;
    }
    if opts.show_editions {
        buttons_y += 56;
    }
    buttons_y = buttons_y.max(122);
    let h = buttons_y + 34;
    let dlg = open_dialog(parent, &opts.title, 546, h, data);
    if dlg.is_invalid() {
        return SelectionResult::cancelled();
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return SelectionResult::cancelled();
    };
    ctl(
        "STATIC",
        if opts.icon_warning { "⚠" } else { "?" },
        ST_LEFT,
        11,
        11,
        35,
        38,
        dlg,
        0,
        d.font_symbol,
    );
    ctl(
        "STATIC",
        &opts.message,
        ST_LEFT,
        61,
        9,
        471,
        40,
        dlg,
        0,
        d.font,
    );
    let mut y = 57;
    for (i, choice) in opts.choices.iter().enumerate().take(MAX_SELECTION_CHOICES) {
        let style = if opts.multi_select {
            BS_AUTOCHECKBOX
        } else {
            BS_AUTORADIOBUTTON
        };
        let cb = ctl(
            "BUTTON",
            &choice.label,
            style | ST_TABSTOP,
            61,
            y,
            471,
            19,
            dlg,
            ID_SEL_BASE + i as u32,
            d.font,
        );
        set_checkbox(cb, opts.default_selected.contains(&i));
        if !choice.enabled {
            unsafe {
                let _ = EnableWindow(cb, BOOL(0));
            }
        }
        y += 24;
    }
    if opts.show_username {
        // Full-width label (was 240 px): the Bengali text
        // ("ব্যবহারকারীর নাম দিয়ে লোকাল অ্যাকাউন্ট তৈরি করুন:")
        // is ~430 px and clipped at 240 px. The edit below stays
        // 240 px — only the label grows.
        ctl(
            "STATIC",
            t(d.lang(), "wue_local"),
            ST_LEFT,
            61,
            y,
            471,
            22,
            dlg,
            0,
            d.font,
        );
        ctl(
            "EDIT",
            &opts.username,
            ES_LEFT | ES_AUTOHSCROLL | ST_BORDER | ST_TABSTOP,
            61,
            y + 24,
            240,
            26,
            dlg,
            ID_SEL_USERNAME,
            d.font,
        );
        // Hovering the username edit explains what it is for (the
        // local Windows account the installer will create).
        let username_tip = t(d.lang(), "wue_local");
        attach_tooltip(dlg, &mut *d, ID_SEL_USERNAME, username_tip);
        y += 56;
    }
    if opts.show_editions {
        ctl(
            "STATIC",
            t(d.lang(), "edition_label"),
            ST_LEFT,
            61,
            y,
            240,
            22,
            dlg,
            0,
            d.font,
        );
        let cb = ctl(
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST | ST_TABSTOP,
            61,
            y + 24,
            300,
            120,
            dlg,
            ID_SEL_EDITION,
            d.font,
        );
        for e in &opts.editions {
            combo_add(cb, e);
        }
        combo_set(cb, opts.edition_selected as i32);
    }
    ok_cancel(dlg, d, buttons_y, t(d.lang(), "ok"));
    let Some(out) = run_modal(parent, dlg) else {
        return SelectionResult::cancelled();
    };
    if out.result_ok {
        out.selection_result.clone()
    } else {
        SelectionResult::cancelled()
    }
}

/// List dialog — Rufus `ListDialog` / `ListCallback` (`stdlg.c`):
/// a message plus a radio list of items, OK / Cancel. Returns the
/// selected index, or `-1` on cancel. At most 16 items.
pub fn show_list(
    parent: HWND,
    theme: &Theme,
    lang: Lang,
    title: &str,
    message: &str,
    items: &[String],
) -> i32 {
    let data = new_dialog_data(DialogKind::List, *theme, parent, lang);
    let n = items.len().min(MAX_SELECTION_CHOICES);
    // Rufus `IDD_LIST` 546 px wide (see docs/rufus-original-sizes.md):
    // icon (11,11,35,38), message (61,9,471,15), items
    // (61,32+i×21,471,19), OK 24 px below the last item. The message
    // box is 40 px tall here (multiline safety), so the buttons sit
    // 2 px below the last item — same total height as Rufus (±3 px).
    let buttons_y = 57 + (n as i32) * 21;
    let h = buttons_y + 36;
    let dlg = open_dialog(parent, title, 546, h, data);
    if dlg.is_invalid() {
        return -1;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return -1;
    };
    ctl(
        "STATIC",
        "ⓘ",
        ST_LEFT,
        11,
        11,
        35,
        38,
        dlg,
        0,
        d.font_symbol,
    );
    ctl("STATIC", message, ST_LEFT, 61, 9, 471, 40, dlg, 0, d.font);
    let mut y = 57;
    for (i, item) in items.iter().enumerate().take(MAX_SELECTION_CHOICES) {
        let rb = ctl(
            "BUTTON",
            item,
            BS_AUTORADIOBUTTON | ST_TABSTOP,
            61,
            y,
            471,
            19,
            dlg,
            ID_LIST_BASE + i as u32,
            d.font,
        );
        set_checkbox(rb, i == 0);
        y += 21;
    }
    ok_cancel(dlg, d, buttons_y, t(d.lang(), "ok"));
    let Some(out) = run_modal(parent, dlg) else {
        return -1;
    };
    if out.result_ok {
        out.list_selected
    } else {
        -1
    }
}

/// Update-policy dialog — Rufus `UpdateCallback` (`stdlg.c`):
/// frequency combo (Never / Daily / Weekly / Monthly), beta combo
/// (No / Yes), "Check now" button. Returns `true` on OK (the
/// `policy` / `include_betas` / `check_now` out-params are updated);
/// `false` on Cancel (out-params untouched).
/// Update-policy dialog — Rufus `IDD_UPDATE_POLICY` 287×198 DLU
/// → 502×371 px @100% (`UpdateCallback`, `stdlg.c`).
///
/// The old dialog (520×300, labels 120 px wide at 15 px font) clipped
/// "Check for updates:" to "Check for", had no policy text and painted
/// white behind dark controls. This rebuild follows the Rufus rects:
/// policy box (79,15,413,248), Settings groupbox (79,272,289,86),
/// labels 140 px wide, combos at x=233, Check-now groupbox
/// (368,272,124,86) with Check Now (387,296,88,21) and Close
/// (387,324,88,21). The Close button carries `ID_OK` (not
/// `ID_CANCEL`) so the existing OK handler saves the choices — Rufus
/// has no separate OK/Cancel here; closing the dialog applies the
/// settings, and the window's ✕ (WM_CLOSE) discards them.
pub fn show_update_policy(
    parent: HWND,
    theme: &Theme,
    lang: Lang,
    policy: &mut UpdatePolicy,
    include_betas: &mut bool,
    check_now: &mut bool,
) -> bool {
    let mut data = new_dialog_data(DialogKind::UpdatePolicy, *theme, parent, lang);
    data.update_policy = *policy;
    data.include_betas = *include_betas;
    let dlg = open_dialog(parent, t(data.lang(), "update_title"), 502, 371, data);
    if dlg.is_invalid() {
        return false;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return false;
    };
    // Policy text — Rufus `IDC_POLICY` RichEdit (45,8,236,132 DLU);
    // a plain read-only multiline EDIT, like the About dialog (no
    // RichEdit anywhere in the GUI).
    ctl(
        "EDIT",
        t(d.lang(), "update_policy_text"),
        ES_LEFT | ES_MULTILINE | ES_READONLY | ST_BORDER | ST_VSCROLL,
        79,
        15,
        413,
        248,
        dlg,
        0,
        d.font,
    );
    // Settings groupbox (45,145,165,46 DLU) with the two rows inside.
    ctl(
        "BUTTON",
        t(d.lang(), "update_settings_group"),
        BS_GROUPBOX | ST_TABSTOP,
        79,
        272,
        289,
        86,
        dlg,
        0,
        d.font,
    );
    ctl(
        "STATIC",
        t(d.lang(), "update_frequency"),
        ST_LEFT,
        89,
        296,
        140,
        19,
        dlg,
        0,
        d.font_bold,
    );
    // Combo height is the dropdown height (120 px shows all four
    // frequencies); the closed row is font-driven (~19 px).
    let freq = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_TABSTOP,
        233,
        296,
        116,
        120,
        dlg,
        ID_UPDATE_FREQ,
        d.font,
    );
    for item in [
        t(d.lang(), "update_never"),
        t(d.lang(), "update_daily"),
        t(d.lang(), "update_weekly"),
        t(d.lang(), "update_monthly"),
    ] {
        combo_add(freq, item);
    }
    combo_set(
        freq,
        match d.update_policy {
            UpdatePolicy::Never => 0,
            UpdatePolicy::Daily => 1,
            UpdatePolicy::Weekly => 2,
            UpdatePolicy::Monthly => 3,
        },
    );
    ctl(
        "STATIC",
        t(d.lang(), "update_include_betas"),
        ST_LEFT,
        89,
        324,
        140,
        19,
        dlg,
        0,
        d.font_bold,
    );
    let betas = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_TABSTOP,
        233,
        324,
        116,
        120,
        dlg,
        ID_UPDATE_BETAS,
        d.font,
    );
    combo_add(betas, t(d.lang(), "update_no"));
    combo_add(betas, t(d.lang(), "update_yes"));
    combo_set(betas, if d.include_betas { 1 } else { 0 });
    // Check-now groupbox (210,145,71,46 DLU); title empty, like Rufus.
    ctl(
        "BUTTON",
        "",
        BS_GROUPBOX | ST_TABSTOP,
        368,
        272,
        124,
        86,
        dlg,
        0,
        d.font,
    );
    ctl(
        "BUTTON",
        t(d.lang(), "update_check_now"),
        BS_OWNERDRAW | ST_TABSTOP,
        387,
        296,
        88,
        21,
        dlg,
        ID_UPDATE_CHECK_NOW,
        d.font,
    );
    // Close — Rufus `IDCANCEL` position (221,173,50,11 DLU), but with
    // `ID_OK` so the OK handler saves the choices (see doc comment).
    ctl(
        "BUTTON",
        t(d.lang(), "close"),
        BS_OWNERDRAW | ST_TABSTOP,
        387,
        324,
        88,
        21,
        dlg,
        ID_OK,
        d.font_bold,
    );
    let Some(out) = run_modal(parent, dlg) else {
        return false;
    };
    if out.result_ok {
        *policy = out.update_policy;
        *include_betas = out.include_betas;
        *check_now = out.check_now;
    }
    out.result_ok
}

/// New-version dialog — Rufus `IDD_NEW_VERSION` (interaction
/// audit V-07). Until now a newer version was only a one-line
/// `MessageBoxW` (`warn_box` in `app.rs`): no release notes, no
/// download path. This is the real dialog, rects from
/// `docs/rufus-original-sizes.md` §2.9 (DLU → px via
/// `dialogs_ext::dlu_x_to_px` / `dlu_y_to_px`, same rounded values
/// as that doc): 384×268 DLU → 672×503 px, version labels, centred
/// website link, Release Notes groupbox, Download groupbox with
/// the URL edit + progress bar + Download (default button).
///
/// Returns `true` when the user pressed Download — the caller
/// starts the download (the dialog itself never downloads; the
/// progress bar stays at 0% until the caller wires a live
/// download into it, see the redesign report). `release_notes`
/// is the caller-supplied notes text; when it is empty the dialog
/// says the notes are not available yet instead of showing a
/// blank box.
pub fn show_new_version(
    parent: HWND,
    theme: Theme,
    lang: Lang,
    latest_version: &str,
    release_notes: &str,
) -> bool {
    let data = new_dialog_data(DialogKind::NewVersion, theme, parent, lang);
    let dlg = open_dialog(
        parent,
        t(lang, "new_version_title"),
        dlu_x_to_px(384),
        dlu_y_to_px(268),
        data,
    );
    if dlg.is_invalid() {
        return false;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return false;
    };
    let lang = d.lang();
    // The version numbers ride on the same line as their labels
    // (Rufus has one label per line); the label text is localised
    // and the version itself stays verbatim.
    let your_line = format!("{} {VERSION}", t(lang, "your_version"));
    let latest_line = format!("{} {latest_version}", t(lang, "latest_version"));
    ctl(
        "STATIC",
        &your_line,
        ST_LEFT,
        dlu_x_to_px(10),
        dlu_y_to_px(8),
        dlu_x_to_px(366),
        dlu_y_to_px(8),
        dlg,
        0,
        d.font,
    );
    ctl(
        "STATIC",
        &latest_line,
        ST_LEFT,
        dlu_x_to_px(10),
        dlu_y_to_px(19),
        dlu_x_to_px(366),
        dlu_y_to_px(8),
        dlg,
        0,
        d.font,
    );
    ctl(
        "STATIC",
        t(lang, "new_version_available"),
        ST_LEFT,
        dlu_x_to_px(10),
        dlu_y_to_px(32),
        dlu_x_to_px(366),
        dlu_y_to_px(8),
        dlg,
        0,
        d.font_bold,
    );
    // Centred website link (`SS_CENTER` = 1; there is no
    // `ST_CENTER` in `winutil`), click opens the browser
    // (Rufus `EN_LINK` → `ShellExecute`).
    ctl(
        "STATIC",
        KALABOOT_URL,
        1 | SS_NOTIFY,
        dlu_x_to_px(10),
        dlu_y_to_px(49),
        dlu_x_to_px(366),
        dlu_y_to_px(9),
        dlg,
        ID_NEWVER_URL,
        d.font,
    );
    ctl(
        "BUTTON",
        t(lang, "newver_notes"),
        BS_GROUPBOX | ST_TABSTOP,
        dlu_x_to_px(8),
        dlu_y_to_px(63),
        dlu_x_to_px(367),
        dlu_y_to_px(111),
        dlg,
        0,
        d.font,
    );
    let notes = if release_notes.is_empty() {
        t(lang, "release_notes_missing").to_string()
    } else {
        release_notes.to_string()
    };
    ctl(
        "EDIT",
        &notes,
        ES_LEFT | ES_MULTILINE | ES_READONLY | ST_BORDER | ST_VSCROLL | ES_AUTOVSCROLL,
        dlu_x_to_px(15),
        dlu_y_to_px(77),
        dlu_x_to_px(352),
        dlu_y_to_px(88),
        dlg,
        0,
        d.font,
    );
    ctl(
        "BUTTON",
        t(lang, "newver_download"),
        BS_GROUPBOX | ST_TABSTOP,
        dlu_x_to_px(8),
        dlu_y_to_px(177),
        dlu_x_to_px(367),
        dlu_y_to_px(58),
        dlg,
        0,
        d.font,
    );
    ctl(
        "EDIT",
        KALABOOT_URL,
        ES_LEFT | ES_AUTOHSCROLL | ST_BORDER | ES_READONLY | ST_TABSTOP,
        dlu_x_to_px(15),
        dlu_y_to_px(191),
        dlu_x_to_px(351),
        dlu_y_to_px(11),
        dlg,
        0,
        d.font,
    );
    // Native progress bar (Rufus `IDD_NEW_VERSION` progress). The
    // common-controls classes are initialised by the app startup
    // (`InitCommonControlsEx`, `ICC_PROGRESS_CLASS`); idle at 0%
    // until the caller wires a live download into it.
    ctl(
        "msctls_progress32",
        "",
        ST_TABSTOP,
        dlu_x_to_px(15),
        dlu_y_to_px(212),
        dlu_x_to_px(270),
        dlu_y_to_px(11),
        dlg,
        ID_NEWVER_PROGRESS,
        HFONT::default(),
    );
    // Download is the default button (`ID_OK`): Enter starts the
    // download, focus lands here on open (V-03 / V-04).
    ctl(
        "BUTTON",
        t(lang, "newver_download"),
        BS_OWNERDRAW | ST_TABSTOP,
        dlu_x_to_px(293),
        dlu_y_to_px(212),
        dlu_x_to_px(74),
        dlu_y_to_px(11),
        dlg,
        ID_OK,
        d.font_bold,
    );
    ctl(
        "BUTTON",
        t(d.lang(), "close"),
        BS_OWNERDRAW | ST_TABSTOP,
        dlu_x_to_px(167),
        dlu_y_to_px(245),
        dlu_x_to_px(50),
        dlu_y_to_px(12),
        dlg,
        ID_CANCEL,
        d.font,
    );
    let Some(out) = run_modal(parent, dlg) else {
        return false;
    };
    out.download_requested
}

/// Log dialog result — Rufus `IDD_LOG` has Clear / Save / Close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogDialogResult {
    /// The user pressed Clear: the caller clears its stored log
    /// lines too (the dialog only cleared its own view).
    pub cleared: bool,
}

/// Log dialog — Rufus `IDD_LOG` (interaction audit V-14: the log
/// had Save but no Clear). A snapshot of the log in a monospace
/// read-only edit with Clear / Save / Close below it, rects from
/// `docs/rufus-original-sizes.md` §2.4 (366×326 DLU → 641×611 px).
/// The main window keeps its inline log pane (approved UI); this
/// dialog is the Rufus-parity view for a full log — the caller
/// decides which one the log icon opens.
///
/// `log_text` is the snapshot shown (the caller joins its stored
/// lines); new lines logged while the dialog is open do not
/// appear — all KalaBoot dialogs are modal by design.
pub fn show_log(parent: HWND, theme: Theme, lang: Lang, log_text: &str) -> LogDialogResult {
    let data = new_dialog_data(DialogKind::Log, theme, parent, lang);
    let dlg = open_dialog(
        parent,
        t(lang, "log_title"),
        dlu_x_to_px(366),
        dlu_y_to_px(326),
        data,
    );
    if dlg.is_invalid() {
        return LogDialogResult { cleared: false };
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return LogDialogResult { cleared: false };
    };
    let lang = d.lang();
    ctl(
        "EDIT",
        log_text,
        ES_LEFT | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | ST_VSCROLL | ST_TABSTOP,
        dlu_x_to_px(0),
        dlu_y_to_px(0),
        dlu_x_to_px(366),
        dlu_y_to_px(296),
        dlg,
        ID_LOG_EDIT,
        d.font_mono,
    );
    ctl(
        "BUTTON",
        t(lang, "clear"),
        BS_OWNERDRAW | ST_TABSTOP,
        dlu_x_to_px(192),
        dlu_y_to_px(305),
        dlu_x_to_px(50),
        dlu_y_to_px(12),
        dlg,
        ID_LOG_CLEAR,
        d.font,
    );
    ctl(
        "BUTTON",
        t(lang, "save"),
        BS_OWNERDRAW | ST_TABSTOP,
        dlu_x_to_px(249),
        dlu_y_to_px(305),
        dlu_x_to_px(50),
        dlu_y_to_px(12),
        dlg,
        ID_LOG_SAVE,
        d.font,
    );
    // Close is the default button (`ID_OK`): Enter closes, focus
    // lands here on open (V-03 / V-04).
    ctl(
        "BUTTON",
        t(d.lang(), "close"),
        BS_OWNERDRAW | ST_TABSTOP,
        dlu_x_to_px(306),
        dlu_y_to_px(305),
        dlu_x_to_px(50),
        dlu_y_to_px(12),
        dlg,
        ID_OK,
        d.font_bold,
    );
    let Some(out) = run_modal(parent, dlg) else {
        return LogDialogResult { cleared: false };
    };
    LogDialogResult {
        cleared: out.log_cleared,
    }
}

/// Small helper used by the main window when a plain message is enough.
pub fn warn_box(parent: HWND, title: &str, text: &str) {
    let t = wide(title);
    let m = wide(text);
    unsafe {
        let _ = MessageBoxW(parent, pcw(&m), pcw(&t), MB_ICONWARNING);
    }
}
