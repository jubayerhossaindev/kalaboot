//! Modal dialogs: WARNING, Windows User Experience, checksum, settings,
//! About, license, selection, list, update policy.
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
    CreateSolidBrush, DeleteObject, FillRect, SetBkMode, SetTextColor, HBRUSH, HDC, HFONT,
    TRANSPARENT,
};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetDlgItem,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, IsDialogMessageW, IsWindow, LoadCursorW,
    LoadIconW, MessageBoxW, RegisterClassExW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow,
    TranslateMessage, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_GROUPBOX, BS_PUSHBUTTON,
    CBS_DROPDOWNLIST, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, ES_MULTILINE, GWLP_USERDATA, HMENU,
    IDC_ARROW, IDI_APPLICATION, MB_ICONWARNING, MSG, SW_SHOW, WM_CLOSE, WM_COMMAND, WM_CTLCOLORBTN,
    WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_DESTROY, WM_ERASEBKGND, WM_NCCREATE, WM_PAINT,
    WNDCLASSEXW, WS_CAPTION, WS_EX_DLGMODALFRAME, WS_POPUP, WS_SYSMENU, WS_VISIBLE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_LEFT, ES_READONLY,
};

use crate::darkmode_ext::{set_dark_mode_for_child, set_dark_mode_for_dlg};
use crate::dialogs_ext::{
    about_info, selection_bitmask, SelectionOptions, SelectionResult, TooltipSpec, UpdatePolicy,
    KALABOOT_URL,
};
use crate::i18n::{t, Lang};
use crate::locales::LOCALES;
use crate::state::{DiskView, WueOptions};
use crate::theme::{colorref, Theme, ThemeMode, KB_DANGER, KB_WARNING, VERSION};
use crate::uia::{build_language_menu_entries, show_language_menu};
use crate::winutil::{
    checkbox_checked, combo_add, combo_get, combo_set, copy_to_clipboard, ctl, dpi_scale, get_text,
    hinstance, make_font, make_font_mono, make_font_symbol, pcw, set_checkbox, sx, wide, ST_BORDER,
    ST_LEFT, ST_TABSTOP, ST_VSCROLL,
};

const ID_OK: u32 = 1;
const ID_CANCEL: u32 = 2;
const ID_COPY_SHA256: u32 = 3;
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
            let fg = data.theme.text;
            let bg_brush = if msg == WM_CTLCOLOREDIT {
                data.field_brush
            } else {
                data.bg_brush
            };
            SetTextColor(hdc, COLORREF(colorref(fg)));
            SetBkMode(hdc, TRANSPARENT);
            LRESULT(bg_brush.0 as isize)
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
                    if let Some(sums) = data.checksums.clone() {
                        copy_to_clipboard(hwnd, &sums.sha256);
                    }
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
    // `w`/`h` are 96-DPI outer pixels, scaled to the current DPI.
    let (w, h) = (sx(w), sx(h));
    let (x, y) = centre_over(parent, w, h);
    let cls = wide("KalaBootDialog");
    let ttl = wide(title);
    let boxed = Box::new(data);
    let ptr = Box::into_raw(boxed);
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_DLGMODALFRAME,
            pcw(&cls),
            pcw(&ttl),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            w,
            h,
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
        // Dark mode (Rufus `SetDarkModeForDlg` + `SetDarkModeForChild`):
        // applied here, after every control exists, so the subclass
        // paint procedures cover the whole dialog.
        if !ptr.is_null() && (*ptr).theme.dark {
            set_dark_mode_for_dlg(dlg);
            set_dark_mode_for_child(dlg);
        }
        let _ = SetForegroundWindow(dlg);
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
            bg_brush: CreateSolidBrush(COLORREF(colorref(theme.bg))),
            field_brush: CreateSolidBrush(COLORREF(colorref(theme.field))),
            header_brush: CreateSolidBrush(COLORREF(colorref(if kind == DialogKind::Warning {
                KB_WARNING
            } else {
                KB_DANGER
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
fn ok_cancel(dlg: HWND, data: &DialogData, y: i32, ok_text: &str) {
    let mut rc = RECT::default();
    let client_w = unsafe {
        let _ = GetClientRect(dlg, &mut rc);
        (rc.right as f32 / dpi_scale()).round() as i32
    };
    ctl(
        "BUTTON",
        ok_text,
        BS_PUSHBUTTON | ST_TABSTOP,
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
        BS_PUSHBUTTON | ST_TABSTOP,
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
pub fn show_warning(parent: HWND, theme: Theme, lang: Lang, disk: &DiskView) -> bool {
    let mut data = new_dialog_data(DialogKind::Warning, theme, parent, lang);
    data.disk = Some(disk.clone());
    let dlg = open_dialog(parent, t(data.lang(), "warning_title"), 520, 300, data);
    if dlg.is_invalid() {
        return false;
    }
    let Some(d) = dialog_data_mut(dlg) else {
        return false;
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
    ctl(
        "STATIC",
        t(d.lang(), "warning_undone"),
        ST_LEFT,
        56,
        180,
        444,
        22,
        dlg,
        0,
        d.font,
    );
    ok_cancel(dlg, d, 220, t(d.lang(), "ok"));
    let Some(out) = run_modal(parent, dlg) else {
        return false;
    };
    out.result_ok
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
    ctl(
        "STATIC",
        t(d.lang(), "wue_cpu_note"),
        ST_LEFT,
        20,
        235,
        520,
        44,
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
        (
            "SHA-512",
            d.checksums
                .as_ref()
                .map(|c| c.sha512.clone())
                .unwrap_or_else(|| none.clone()),
        ),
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
    ctl(
        "BUTTON",
        t(d.lang(), "copy_sha256"),
        BS_PUSHBUTTON | ST_TABSTOP,
        425,
        77,
        88,
        23,
        dlg,
        ID_COPY_SHA256,
        d.font,
    );
    ctl(
        "STATIC",
        t(d.lang(), "checksum_note"),
        ST_LEFT,
        16,
        196,
        495,
        28,
        dlg,
        0,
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
        BS_PUSHBUTTON | ST_TABSTOP,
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
        BS_PUSHBUTTON | ST_TABSTOP,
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
        BS_PUSHBUTTON | ST_TABSTOP,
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
        ctl(
            "STATIC",
            t(d.lang(), "wue_local"),
            ST_LEFT,
            61,
            y,
            240,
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
        BS_PUSHBUTTON | ST_TABSTOP,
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
        BS_PUSHBUTTON | ST_TABSTOP,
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

/// Small helper used by the main window when a plain message is enough.
pub fn warn_box(parent: HWND, title: &str, text: &str) {
    let t = wide(title);
    let m = wide(text);
    unsafe {
        let _ = MessageBoxW(parent, pcw(&m), pcw(&t), MB_ICONWARNING);
    }
}
