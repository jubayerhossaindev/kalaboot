//! Native Win32 main window — the approved KalaBoot UI, same-to-same.
//! Windows-only (`cfg(windows)`).
//!
//! Layout (approved images + Figma, tall window):
//! header (crow logo + "KalaBoot" / "Bootable USB Creator" + v1.0.0),
//! Device, Boot selection (+ SELECT), Image option, Partition scheme /
//! Target system, advanced drive properties, Volume label, File system /
//! Cluster size, advanced format options, Quick format / extended label /
//! bad blocks, SHA-256 verify line, red danger panel (system disk),
//! rectangular green progress bar, START (left, `#0B6E2F`) / CANCEL
//! (right), icon row, log area, bottom file path + timer, version footer.
//!
//! No web UI, no Tauri, no egui — raw Win32 controls via the `windows` crate.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use kalaboot_core::{
    analyse_iso, check_bad_blocks, checksums_file, is_elevated, list_disks,
    require_elevation_for_disk, save_log,
    speed::{GuiSpeedTestSpec, SpeedTestConfig, SpeedTestUiState},
    verify_after_write, write_dd, write_iso_mode, ChecksumSet, Disk, IsoFileSystem, IsoInfo,
    IsoModeOptions, Progress, WueOptions as CoreWueOptions,
};
use windows::Win32::Foundation::{
    GetLastError, BOOL, COLORREF, FALSE, HINSTANCE, HWND, LPARAM, LRESULT, RECT, SIZE, TRUE, WPARAM,
};
use windows::Win32::Globalization::GetUserDefaultLCID;
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawFocusRect, DrawTextW,
    Ellipse, EndPaint, FillRect, GetStockObject, GetTextExtentPoint32W, IntersectClipRect,
    InvalidateRect, LineTo, MoveToEx, Polygon, Rectangle, RestoreDC, SaveDC, SelectObject,
    SetBkMode, SetTextColor, DT_CENTER, DT_SINGLELINE, DT_VCENTER, HBRUSH, HDC, HFONT,
    HOLLOW_BRUSH, PAINTSTRUCT, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
    OPENFILENAMEW,
};
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::Controls::{BCN_DROPDOWN, NMHDR};
use windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext;
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetDlgItem,
    GetMessageW, GetWindowLongPtrW, GetWindowPlacement, IsDialogMessageW, KillTimer, LoadCursorW,
    LoadIconW, PostMessageW, RegisterClassExW, SendMessageW, SetTimer, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, TranslateMessage, BS_AUTOCHECKBOX, BS_FLAT, BS_OWNERDRAW,
    BS_PUSHBUTTON, CBS_DROPDOWNLIST, CB_RESETCONTENT, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT,
    ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_LEFT, ES_MULTILINE, ES_READONLY, GWL_EXSTYLE, HMENU,
    IDC_ARROW, IDI_APPLICATION, MSG, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SW_HIDE, SW_SHOW, SW_SHOWDEFAULT, SW_SHOWMAXIMIZED, WINDOWPLACEMENT,
    WINDOW_EX_STYLE, WM_APP, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_CTLCOLORBTN, WM_CTLCOLOREDIT,
    WM_CTLCOLORLISTBOX, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DRAWITEM, WM_ERASEBKGND, WM_NOTIFY,
    WM_PAINT, WM_TIMER, WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_CLIPSIBLINGS, WS_EX_LAYOUTRTL,
    WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_VISIBLE,
};

use crate::darkmode_ext;
use crate::dialogs::{show_checksum, show_settings, show_warning, show_wue, warn_box};
use crate::dialogs_ext::{
    create_tooltip, set_taskbar_state, speed_test_progress_text, start_boot_check,
    start_fido_download, start_speed_test, take_boot_check_outcome, take_download_outcome,
    take_download_progress, take_fido_outcome, take_fido_progress, take_speed_test_done,
    take_speed_test_progress, take_update_outcome, taskbar_state_for_download, BootCheck,
    BootCheckInput, BootCheckOutcome, BootType, DownloadOutcome, TooltipSpec,
};
use crate::i18n::{t, t1, t2, Lang};
use crate::locales::LocaleSession;
use crate::state::{
    format_size_gb, join_workers_timeout, progress_bar_view, status_line_lang, verify_line,
    AppState, Checksums, ClusterSize, DiskView, FileSystem, PartitionScheme, Status,
    StatusLineInput, TargetSystem, WorkerKind, WorkerRegistry, WriteMode,
};
use crate::theme::{
    colorref, Theme, ThemeMode, KB_DANGER, KB_DISABLED, KB_GREEN, KB_GREEN_PRESSED, KB_ON_GREEN,
    KB_VERIFY_ERR_DARK, KB_VERIFY_OK_DARK, VERSION,
};
use crate::uia::{self, UiaControlKind};
use crate::winutil::{
    checkbox_checked, combo_add, combo_get, combo_set, ctl, delete_font, dpi_scale, get_text,
    hinstance, make_font, make_font_mono, make_font_symbol, pcw, set_checkbox, set_text, sx, wide,
    ST_BORDER, ST_LEFT, ST_RIGHT, ST_TABSTOP, ST_VSCROLL,
};
use crate::wue_ext;

// Win32 notification codes (raw values — the `windows` crate exposes them
// as plain constants, so compare numerically).
const BN_CLICKED: u32 = 0;
const CBN_SELCHANGE: u32 = 1;
const EN_CHANGE: u32 = 0x0300;
// DRAWITEMSTRUCT itemState bits (ODS_SELECTED = 1, ODS_FOCUS = 16).

// ---------------------------------------------------------------------------
// Control ids
// ---------------------------------------------------------------------------
const ID_DEVICE: u32 = 100;
const ID_BOOT: u32 = 101;
const ID_SELECT: u32 = 102;
const ID_IMAGE_OPTION: u32 = 103;
const ID_PARTITION: u32 = 104;
const ID_TARGET: u32 = 105;
const ID_ADV_DRIVE: u32 = 106;
const ID_ADV_DRIVE_INFO: u32 = 107;
const ID_VOLUME_LABEL: u32 = 108;
const ID_FILE_SYSTEM: u32 = 109;
const ID_CLUSTER: u32 = 110;
const ID_ADV_FORMAT: u32 = 111;
const ID_QUICK_FORMAT: u32 = 112;
const ID_EXTENDED_LABEL: u32 = 113;
const ID_BAD_BLOCKS: u32 = 114;
const ID_BAD_PASSES: u32 = 115;
const ID_VERIFY: u32 = 116;
const ID_DANGER: u32 = 117;
const ID_PROGRESS: u32 = 118;
const ID_START: u32 = 119;
const ID_CANCEL: u32 = 120;
const ID_THEME_BTN: u32 = 121;
const ID_INFO_BTN: u32 = 122;
const ID_SETTINGS_BTN: u32 = 123;
const ID_REFRESH_BTN: u32 = 124;
const ID_SAVE_LOG_BTN: u32 = 131;
const ID_SPEED_TEST: u32 = 132;
const ID_LOG: u32 = 125;
const ID_STATUS_LINE: u32 = 126;
const ID_FOOTER: u32 = 127;
const ID_TITLE: u32 = 128;
const ID_SUBTITLE: u32 = 129;
const ID_VERSION: u32 = 130;
const ID_SECTION_DRIVE: u32 = 133;
const ID_SECTION_FORMAT: u32 = 134;

const WM_APP_PROGRESS: u32 = WM_APP + 1;
const WM_APP_VERIFY_PROGRESS: u32 = WM_APP + 2;
const WM_APP_VERIFY_DONE: u32 = WM_APP + 3;
const WM_APP_ISO_ANALYSED: u32 = WM_APP + 4;
const WM_APP_WRITE_DONE: u32 = WM_APP + 5;
const WM_APP_LOG: u32 = WM_APP + 6;
const WM_APP_VERIFY_AFTER_WRITE_START: u32 = WM_APP + 7;
const WM_APP_VERIFY_AFTER_WRITE_DONE: u32 = WM_APP + 8;
// Posted from WM_CREATE once the window exists: runs the first-run
// checks (admin warning, update policy) AFTER the main window is
// shown, so no modal dialog can block the window from appearing.
// (Wine repro: the first-run update dialog used to run inside
// WM_CREATE, so the main window stayed hidden until the user found
// and dismissed a small dialog — "open hoina, kichu show korena".)
const WM_APP_STARTUP_CHECKS: u32 = WM_APP + 9;
// Worker-thread disk enumeration result (see `refresh_disks`).
const WM_APP_DISKS: u32 = WM_APP + 10;
// `WM_GETOBJECT` (61) — answered by the custom progress control so
// screen readers get the live UIA provider (`crate::uia`).
const WM_GETOBJECT: u32 = 61;
// `PBM_GETPOS` (1032) — the progress-bar position message; the UIA
// provider reads it live, so it must return `fraction * 100`.
const PBM_GETPOS: u32 = 1032;

const TIMER_ID: usize = 1;
// Main window (outer) size — Rufus `IDD_DIALOG` 232×326 DLU, dialog
// font Segoe UI Symbol 9pt (base unit X=7, Y=15 @96 DPI: px =
// DLU_x × 7/4, py = DLU_y × 15/8), so the Rufus client is 406×611 px
// @100%. KalaBoot adds its own 44 px crow header above the Rufus
// body, two 20 px section headers inside it, and the icon row + log
// + status + footer below the buttons, so the client is 406×677 px
// @100% (406×627 with the 50 px danger slot hidden);
// `layout_dynamic` collapses the danger slot back to 627 (outer 666).
//
// The window MUST fit the work area, not the screen: on a 1366×768
// display the taskbar leaves ~728 px usable, and the old 753 px
// window slid its footer behind the taskbar (see
// docs/ui-size-fit-report.md). The fit is bought with tighter
// section headers (23→20 px), a one-line log (28→18 px), a smaller
// progress→START gap (23→11 px), a 44 px danger panel (was 48) and a
// 4 px bottom margin (was 6) — no control is dropped and no label
// is clipped. `fitted_layout` shrinks the log further (down to
// LOG_MIN_H) when the work area is shorter still.
const WIN_W: i32 = 422;
/// Non-client height (title bar + borders) in 96-DPI px, from the
/// measured 753−714 on the old layout: client = outer − 39.
const NONCLIENT_H: i32 = 39;
/// Bottom margin below the footer, in the client (was 6 px).
const BOTTOM_MARGIN: i32 = 4;
/// Section-header row height (was 23 px — the 12 px bold label fits
/// in 20 px with room, even in Bengali).
const SECTION_H: i32 = 20;
/// Danger panel height (was 48 px — its two lines of 12 px bold fit
/// in 44 px).
const DANGER_H: i32 = 44;
/// Log height (was 28 px — one Consolas line + border fits in 18 px).
const LOG_H: i32 = 18;
/// Smallest usable log height, for the work-area shrink.
const LOG_MIN_H: i32 = 14;
/// The danger slot `layout_dynamic` collapses when the panel is
/// hidden: panel height + the gap between it and the progress bar.
const DANGER_SLOT: i32 = DANGER_H + 6;
/// Header separator line (WM_PAINT), and the header height.
const HEADER_SEP_Y: i32 = 44;
/// Full-layout Y positions (96-DPI px, client) of the controls
/// `layout_dynamic` moves — the single source of truth, used by both
/// `create_controls` and `layout_dynamic` so they can never drift
/// apart. `shift` (−DANGER_SLOT when the danger panel is hidden)
/// is added to each; the log shrink is subtracted from the status
/// line and footer as well (see `fitted_layout`).
const PROGRESS_Y: i32 = 546;
const START_Y: i32 = 574;
const ICON_ROW_Y: i32 = 597;
const LOG_Y: i32 = 623;
const STATUS_Y: i32 = 643;
const FOOTER_Y: i32 = 659;
/// Header text rects — title −22 px (was −24: the −24 font's line box
/// overflowed its 26 px static, so the title glyphs sat on the
/// subtitle) and subtitle one row higher, so the glyphs sit ~6 px
/// apart with ~3 px clear of the separator (measured on the user
/// screenshot, docs/ui-size-fit-report.md).
const TITLE_Y: i32 = 2;
const TITLE_H: i32 = 24;
const SUBTITLE_Y: i32 = 26;
const SUBTITLE_H: i32 = 14;
/// Main window (outer) height, derived from the bottom chain so the
/// two can never drift apart: footer + bottom margin + non-client
/// chrome. Evaluates to 716 px — the fit target for a 768 px screen.
const WIN_H: i32 = FOOTER_Y + 14 + BOTTOM_MARGIN + NONCLIENT_H;

// ---------------------------------------------------------------------------
// Shared state
// ---------------------------------------------------------------------------

struct Handles {
    device: HWND,
    boot: HWND,
    image_option: HWND,
    partition: HWND,
    target: HWND,
    adv_drive: HWND,
    adv_drive_info: HWND,
    volume_label: HWND,
    file_system: HWND,
    cluster: HWND,
    adv_format: HWND,
    quick_format: HWND,
    extended_label: HWND,
    bad_blocks: HWND,
    bad_passes: HWND,
    verify: HWND,
    danger: HWND,
    progress: HWND,
    start: HWND,
    cancel: HWND,
    log: HWND,
    status_line: HWND,
    footer: HWND,
}

struct App {
    hwnd: HWND,
    state: AppState,
    /// The real core disks, parallel to `state.disks`.
    core_disks: Vec<Disk>,
    theme: Theme,
    theme_mode: ThemeMode,
    language: String,
    /// Live locale session (locales.rs): built from the system
    /// LCID at startup, rebuilt on language change in Settings.
    locale_session: LocaleSession,
    telemetry: bool,
    handles: Option<Handles>,
    font: HFONT,
    font_bold: HFONT,
    font_title: HFONT,
    font_subtitle: HFONT,
    /// Segoe UI Symbol 12 px — icon-row glyphs only.
    font_symbol: HFONT,
    /// Consolas 12 px — the log edit only.
    font_mono: HFONT,
    bg_brush: HBRUSH,
    field_brush: HBRUSH,
    danger_brush: HBRUSH,
    cancel_flag: std::sync::Arc<AtomicBool>,
    /// Worker-thread bookkeeping (P0 fix): every `std::thread::spawn`
    /// in this file registers its `JoinHandle` here, so a second
    /// write can be refused while one is running and shutdown can
    /// join the threads instead of detaching them. (The BootCheck /
    /// FIDO / update threads live in `dialogs_ext`, which owns their
    /// handles — those are guarded by the `boot_check_pending` flag
    /// instead; see `start_boot_check_for`.)
    workers: WorkerRegistry,
    /// Generation counter for ISO analysis + verification: each
    /// `on_iso_chosen` bumps it, and the `WM_APP_ISO_ANALYSED` /
    /// `WM_APP_VERIFY_*` handlers ignore results from an older
    /// generation (the user picked another ISO meanwhile).
    iso_analysis_seq: u64,
    /// Accumulated log lines, for the Save Log button (FR-20).
    log_lines: Vec<String>,
    started: Instant,
    /// The "Administrator required" startup warning has already been
    /// shown once this session — it must not pop up again (e.g. after
    /// the window is recreated), one session = one warning.
    admin_warning_shown: bool,
    danger_visible: bool,
    adv_drive_open: bool,
    adv_format_open: bool,
    /// FIDO script URL found by the background FIDO check (`None`
    /// until `WM_APP_FIDO_READY` reports one); the SELECT button
    /// becomes a split button when this is set.
    fido_url: Option<String>,
    /// A BootCheck is running on its worker thread.
    boot_check_pending: bool,
    /// USB speed-test UI state (core `SpeedTestUiState`).
    speed_test: SpeedTestUiState,
    /// A speed test is running on its worker thread.
    speed_test_pending: bool,
    /// Drive letter of the ISO mounted for Windows To Go (`None`
    /// when nothing is mounted); dismounted after the write.
    mounted_iso_letter: Option<char>,
}

impl App {
    fn new(hwnd: HWND) -> App {
        let os_dark = os_is_dark();
        let theme = Theme::resolve(ThemeMode::System, os_dark);
        App {
            hwnd,
            state: AppState::default(),
            core_disks: Vec::new(),
            theme,
            theme_mode: ThemeMode::System,
            language: "en".into(),
            locale_session: LocaleSession::from_code("en"),
            telemetry: false,
            handles: None,
            font: HFONT::default(),
            font_bold: HFONT::default(),
            font_title: HFONT::default(),
            font_subtitle: HFONT::default(),
            font_symbol: HFONT::default(),
            font_mono: HFONT::default(),
            bg_brush: HBRUSH::default(),
            field_brush: HBRUSH::default(),
            danger_brush: HBRUSH::default(),
            cancel_flag: std::sync::Arc::new(AtomicBool::new(false)),
            workers: WorkerRegistry::new(),
            iso_analysis_seq: 0,
            log_lines: Vec::new(),
            started: Instant::now(),
            admin_warning_shown: false,
            danger_visible: false,
            adv_drive_open: false,
            adv_format_open: true,
            fido_url: None,
            boot_check_pending: false,
            speed_test: SpeedTestUiState::default(),
            speed_test_pending: false,
            mounted_iso_letter: None,
        }
    }
}

// SAFETY: every `App` handle (HWND/HFONT/HBRUSH) is only ever touched on
// the UI thread. Worker threads never lock `APP`; they only `PostMessageW`
// progress back to the window. That makes `Send` sound here.
unsafe impl Send for App {}

static APP: OnceLock<Mutex<App>> = OnceLock::new();

fn app() -> &'static Mutex<App> {
    APP.get().expect("APP not initialised")
}

/// Poison-tolerant lock on the global `App` (P1 fix). `Mutex::lock`
/// poisons when a thread panics while holding it; `unwrap()` would
/// then panic on every later access and kill the whole UI. Recovering
/// the guard with `into_inner()` keeps the UI alive after a worker
/// or handler panic — the state is whatever it was, which is strictly
/// better than a dead app. Use this everywhere instead of
/// `app().lock().unwrap()`.
fn app_lock() -> std::sync::MutexGuard<'static, App> {
    app().lock().unwrap_or_else(|e| e.into_inner())
}

/// Poison-tolerant lock on the progress-bar view (same rule as
/// [`app_lock`]).
fn progress_lock() -> std::sync::MutexGuard<'static, ProgressView> {
    PROGRESS_VIEW.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ask every registered worker to stop (cancel flag) and join them
/// with a bounded wait. Called from `WM_CLOSE`; see
/// [`join_workers_timeout`] for the timeout behaviour.
fn shutdown_workers(timeout: Duration) {
    app_lock().cancel_flag.store(true, Ordering::SeqCst);
    let total = app_lock().workers.alive_count();
    let handles = app_lock().workers.take_all();
    let still_running = join_workers_timeout(handles, timeout);
    if still_running > 0 {
        crate::startup::startup_log(&format!(
            "shutdown: {still_running} of {total} worker thread(s) still running after timeout — detaching"
        ));
    }
}

/// Current UI language. Call only when the `App` lock is not held
/// (it locks `APP`); handlers that already hold `g` must use
/// `Lang::from_code(&g.language)` instead.
fn ui_lang() -> Lang {
    Lang::from_code(&app_lock().language)
}

/// Progress-bar view, read by the custom progress control's paint code.
struct ProgressView {
    fraction: f32,
    text: String,
    dark: bool,
    /// Track colour, taken from the resolved theme (`Theme::track`) —
    /// the paint code must not hard-code the track hex again.
    track: u32,
    /// Border colour, taken from the resolved theme (`Theme::border`).
    border: u32,
}
static PROGRESS_VIEW: LazyLock<Mutex<ProgressView>> = LazyLock::new(|| {
    Mutex::new(ProgressView {
        fraction: 1.0,
        text: "READY".to_string(),
        dark: true,
        track: 0x00_00_00,
        border: 0x6E_6E_73,
    })
});

fn set_progress_view(fraction: f32, text: String, dark: bool, track: u32, border: u32) {
    if let Ok(mut v) = PROGRESS_VIEW.lock() {
        v.fraction = fraction.clamp(0.0, 1.0);
        v.text = text;
        v.dark = dark;
        v.track = track;
        v.border = border;
    }
}

// ---------------------------------------------------------------------------
// Small Win32 helpers (control creation lives in winutil::ctl)
// ---------------------------------------------------------------------------

fn os_is_dark() -> bool {
    // HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize
    // AppsUseLightTheme = 0 → dark, 1 → light. Default to dark on error.
    unsafe {
        let subkey = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        let value = wide("AppsUseLightTheme");
        let mut data: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let r = RegGetValueW(
            HKEY_CURRENT_USER,
            pcw(&subkey),
            pcw(&value),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut c_void),
            Some(&mut size),
        );
        if r.0 == 0 {
            data == 0
        } else {
            true
        }
    }
}

fn append_log(hwnd: HWND, text: &str) {
    let w = wide(&format!("{text}\r\n"));
    unsafe {
        // Move caret to the end, then replace the (empty) selection.
        SendMessageW(
            hwnd,
            0x00B1, /* EM_SETSEL */
            WPARAM(usize::MAX),
            LPARAM(-1),
        );
        SendMessageW(
            hwnd,
            0x00C2, /* EM_REPLACESEL */
            WPARAM(0),
            LPARAM(pcw(&w).as_ptr() as isize),
        );
    }
}

fn log_line(text: &str) {
    {
        let mut g = app_lock();
        g.log_lines.push(text.to_string());
    }
    let hwnd = {
        let g = app_lock();
        g.handles.as_ref().map(|h| h.log)
    };
    if let Some(h) = hwnd {
        append_log(h, text);
    }
}

// ---------------------------------------------------------------------------
// Disk refresh + ISO flow
// ---------------------------------------------------------------------------

fn disk_to_view(d: &Disk) -> DiskView {
    DiskView {
        index: d.index,
        name: d.name.clone(),
        size_bytes: d.size_bytes,
        serial: d.serial.clone(),
        removable: d.removable,
        is_system: d.is_system,
        drive_letter: d.drive_letter,
        bus_type: d.bus_type.clone(),
    }
}

/// Refresh the device list. Disk enumeration (`list_disks`) opens
/// every physical drive and can block on a slow or unresponsive
/// device (a card reader with no media, a failing disk) — so it
/// runs on a worker thread and posts the result back as
/// `WM_APP_DISKS`. It must NEVER run on the UI thread during
/// startup: a blocked `WM_CREATE` means the main window never
/// appears at all (Wine repro: log stopped after "window class
/// registered" while the first-run dialog blocked `WM_CREATE`).
fn refresh_disks() {
    // One enumeration at a time: a second refresh while one is
    // running would only stack another slow `list_disks()` on top
    // of the same result.
    if app_lock().workers.is_alive(WorkerKind::DiskRefresh) {
        return;
    }
    let hwnd = app_lock().hwnd;
    let addr = hwnd_addr(hwnd);
    let handle = std::thread::spawn(move || {
        let disks = list_disks();
        post(hwnd_from_addr(addr), WM_APP_DISKS, disks);
    });
    app_lock().workers.register(WorkerKind::DiskRefresh, handle);
}

/// Apply an enumerated disk list on the UI thread (called from the
/// `WM_APP_DISKS` handler). This is the old `refresh_disks` body,
/// minus the enumeration itself.
fn apply_disks(disks: Vec<Disk>) {
    let views: Vec<DiskView> = disks.iter().map(disk_to_view).collect();
    let count = views.len();
    let mut g = app_lock();
    g.core_disks = disks;
    g.state.disks = views;
    // Keep the selection if the disk is still there.
    if let Some(sel) = g.state.selected_disk {
        if sel >= g.state.disks.len() {
            g.state.selected_disk = None;
        }
    }
    if g.state.selected_disk.is_none() {
        // Prefer the first safe (removable, non-system) disk.
        g.state.selected_disk = g.state.disks.iter().position(crate::state::is_safe_target);
    }
    let combo = g.handles.as_ref().map(|h| h.device);
    let sel = g.state.selected_disk;
    drop(g);
    if let Some(combo) = combo {
        unsafe {
            SendMessageW(combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        }
        let g = app_lock();
        for d in &g.state.disks {
            combo_add(combo, &d.display());
        }
        drop(g);
        if let Some(i) = sel {
            combo_set(combo, i as i32);
        }
    }
    log_line(&t1(ui_lang(), "log_devices_found", &count.to_string()));
    update_ui();
}

fn pick_save_log_file(parent: HWND) -> Option<PathBuf> {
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
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..end])))
}

fn pick_iso_file(parent: HWND) -> Option<PathBuf> {
    let filter = wide("ISO Images (*.iso;*.img)\0*.iso;*.img\0All Files (*.*)\0*.*\0\0");
    let title = wide("Select boot image");
    let mut file_buf = vec![0u16; 512];
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: parent,
        lpstrFilter: pcw(&filter),
        lpstrFile: windows::core::PWSTR(file_buf.as_mut_ptr()),
        nMaxFile: 512,
        lpstrTitle: pcw(&title),
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    let ok = unsafe { GetOpenFileNameW(&mut ofn).as_bool() };
    if !ok {
        return None;
    }
    let len = file_buf.iter().position(|&c| c == 0).unwrap_or(0);
    let path = String::from_utf16_lossy(&file_buf[..len]);
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}

struct IsoAnalysedMsg {
    result: Result<IsoInfo, String>,
    /// Generation at spawn time — the handler drops results from an
    /// older generation (user picked another ISO meanwhile).
    seq: u64,
}
struct VerifyDoneMsg {
    result: Result<ChecksumSet, String>,
    /// Generation at spawn time (see `IsoAnalysedMsg::seq`).
    seq: u64,
}
struct VerifyProgressMsg {
    done: u64,
    total: u64,
    /// Live hash speed (bytes/s) and ETA (seconds), computed on the
    /// worker thread from the elapsed time — the verify line shows
    /// `% • MB/s • ETA`, Rufus-style.
    bytes_per_sec: f64,
    eta_secs: u64,
    /// Generation at spawn time (see `IsoAnalysedMsg::seq`).
    seq: u64,
}
struct ProgressMsg {
    percent: f32,
    bytes_per_sec: f64,
    eta_secs: Option<u64>,
    current_file: String,
    current_file_size: u64,
}
struct WriteDoneMsg {
    result: Result<(), String>,
}
struct VerifyAfterWriteDoneMsg {
    ok: bool,
}
struct LogMsg {
    text: String,
}

fn post<T>(hwnd: HWND, msg: u32, payload: T) {
    let boxed = Box::new(payload);
    unsafe {
        let _ = PostMessageW(hwnd, msg, WPARAM(0), LPARAM(Box::into_raw(boxed) as isize));
    }
}

/// HWNDs are raw pointers and not `Send`; worker threads carry the address
/// as a `usize` and rebuild the HWND inside the thread.
fn hwnd_addr(hwnd: HWND) -> usize {
    hwnd.0 as usize
}

fn hwnd_from_addr(addr: usize) -> HWND {
    HWND(addr as *mut c_void)
}

fn on_iso_chosen(hwnd: HWND, path: PathBuf) {
    {
        let mut g = app_lock();
        g.state.on_iso_selected(path.to_string_lossy().into_owned());
    }
    log_line(&t1(
        ui_lang(),
        "log_iso_selected",
        &path.display().to_string(),
    ));
    update_ui();
    // Analyse on a worker thread — ISO parsing must never freeze the UI.
    let hwnd_addr = hwnd_addr(hwnd);
    let seq = {
        let mut g = app_lock();
        g.iso_analysis_seq += 1;
        g.iso_analysis_seq
    };
    let handle = std::thread::spawn(move || {
        let hwnd = hwnd_from_addr(hwnd_addr);
        let result = analyse_iso(&path).map_err(|e| format!("{e:?}"));
        post(hwnd, WM_APP_ISO_ANALYSED, IsoAnalysedMsg { result, seq });
    });
    app_lock().workers.register(WorkerKind::IsoAnalyse, handle);
}

fn start_verify(hwnd: HWND, path: PathBuf) {
    let hwnd_addr = hwnd_addr(hwnd);
    // The generation this verify belongs to; its progress/done
    // messages are ignored once a newer ISO is chosen.
    let seq = app_lock().iso_analysis_seq;
    let handle = std::thread::spawn(move || {
        let hwnd = hwnd_from_addr(hwnd_addr);
        let started = Instant::now();
        let result = checksums_file(&path, &mut |done, total| {
            let elapsed = started.elapsed().as_secs_f64();
            let bytes_per_sec = if elapsed > 0.0 {
                done as f64 / elapsed
            } else {
                0.0
            };
            let eta_secs = if bytes_per_sec > 0.0 && total > done {
                ((total - done) as f64 / bytes_per_sec) as u64
            } else {
                0
            };
            post(
                hwnd,
                WM_APP_VERIFY_PROGRESS,
                VerifyProgressMsg {
                    done,
                    total,
                    bytes_per_sec,
                    eta_secs,
                    seq,
                },
            );
        })
        .map_err(|e| format!("{e:?}"));
        post(hwnd, WM_APP_VERIFY_DONE, VerifyDoneMsg { result, seq });
    });
    app_lock().workers.register(WorkerKind::Verify, handle);
}

// ---------------------------------------------------------------------------
// Write flow
// ---------------------------------------------------------------------------

fn on_start_clicked(hwnd: HWND) {
    let (disk_view, iso_path, write_mode, file_system) = {
        let g = app_lock();
        if !g.state.start_enabled() {
            return;
        }
        let disk = g.state.selected_disk().cloned();
        let iso = g.state.iso_path.clone();
        (disk, iso, g.state.write_mode, g.state.format.file_system)
    };
    let (Some(disk_view), Some(iso)) = (disk_view, iso_path) else {
        return;
    };
    // FR-05 elevation pre-check: a non-elevated user gets a clear
    // "run as Administrator" message before anything is written.
    let core_disk = app_lock()
        .core_disks
        .iter()
        .find(|d| d.index == disk_view.index)
        .cloned();
    if let Some(ref d) = core_disk {
        if let Err(e) = require_elevation_for_disk(d) {
            log_line(&format!("{e}"));
            warn_box(hwnd, "KalaBoot — Administrator required", &format!("{e}"));
            return;
        }
    }
    // NTFS is not available in ISO mode yet (OS format path +
    // uefi-ntfs.img) — say so now, not after the warning dialog.
    if write_mode == WriteMode::Iso && file_system == FileSystem::Ntfs {
        let msg = "NTFS is not available in ISO mode yet: it needs the Windows OS format path and the UEFI:NTFS bootloader (uefi-ntfs.img). Pick FAT32, or switch to DD mode.";
        log_line(msg);
        warn_box(hwnd, "KalaBoot — NTFS in ISO mode", msg);
        return;
    }
    // 1 — BootCheck (Rufus `BootCheckThread`): validates the
    // combination, asks the ISO/ESP/DD and Win-To-Go questions and
    // downloads any needed BIOS files, on a worker thread. The write
    // itself starts in `proceed_after_boot_check` when the thread
    // posts `WM_APP_BOOTCHECK` with `BootCheck::Proceed`.
    start_boot_check_for(hwnd, &disk_view, &iso, write_mode, file_system);
}

/// Build the `BootCheckInput` from the current state and run Rufus'
/// `BootCheckThread` on a worker thread.
fn start_boot_check_for(
    hwnd: HWND,
    disk_view: &DiskView,
    iso: &str,
    write_mode: WriteMode,
    file_system: FileSystem,
) {
    // One BootCheck at a time: its worker thread lives in
    // `dialogs_ext` (which owns the JoinHandle), so the pending flag
    // is the guard here — a second START while one runs is refused.
    {
        let mut g = app_lock();
        if g.boot_check_pending {
            log_line("A boot check is already running — ignoring the second START.");
            return;
        }
        g.boot_check_pending = true;
    }
    let lang = ui_lang();
    let (theme_dark, partition_gpt, target_uefi, iso_uefi, iso_bios, is_windows, cluster) = {
        let g = app_lock();
        (
            g.theme.dark,
            g.state.partition_scheme == PartitionScheme::Gpt,
            matches!(
                g.state.target_system,
                TargetSystem::UefiNonCsm | TargetSystem::UefiCsm
            ),
            g.state.iso_is_uefi_bootable,
            g.state.iso_is_bios_bootable,
            g.state.iso_is_windows,
            g.state.format.cluster_size,
        )
    };
    let iso_size = std::fs::metadata(iso).map(|m| m.len()).unwrap_or(0);
    let image_on_target = match disk_view.drive_letter {
        Some(dl) => {
            let mut chars = iso.chars();
            chars.next().is_some_and(|c| c.eq_ignore_ascii_case(&dl)) && chars.next() == Some(':')
        }
        None => false,
    };
    let fs_name = match file_system {
        FileSystem::Ntfs => "NTFS".to_string(),
        FileSystem::Fat32 => "FAT32".to_string(),
    };
    let cluster_size = match cluster {
        ClusterSize::Default4096 => 4096,
        ClusterSize::Bytes512 => 512,
        ClusterSize::Bytes1024 => 1024,
        ClusterSize::Bytes2048 => 2048,
        ClusterSize::Bytes8192 => 8192,
        ClusterSize::Bytes16384 => 16384,
        ClusterSize::Bytes32768 => 32768,
    };
    // Windows To Go needs the WIM inside the ISO: mount it first and
    // pass the path in, so the edition dialog can list editions.
    let mut wim_path = None;
    if write_mode == WriteMode::WindowsToGo {
        match mount_iso(iso) {
            Some(letter) => {
                let wim = format!("{letter}:\\sources\\install.wim");
                let esd = format!("{letter}:\\sources\\install.esd");
                if std::path::Path::new(&wim).exists() {
                    wim_path = Some(wim);
                } else if std::path::Path::new(&esd).exists() {
                    wim_path = Some(esd);
                } else {
                    log_line("Windows To Go: no install.wim/install.esd found in the ISO.");
                    dismount_iso(iso);
                    return;
                }
                let mut g = app_lock();
                g.mounted_iso_letter = Some(letter);
            }
            None => {
                log_line("Windows To Go: could not mount the ISO.");
                return;
            }
        }
    }
    let small_image = iso_size < 512 * 1024 * 1024;
    let input = BootCheckInput {
        parent: hwnd_addr(hwnd),
        theme_dark,
        lang,
        device_selected: true,
        zero_drive: false,
        non_bootable: !iso_uefi && !iso_bios,
        image_on_target_drive: image_on_target,
        size_check: true,
        image_projected_size: iso_size,
        target_disk_size: disk_view.size_bytes,
        secure_boot_revoked: false,
        is_iso: write_mode != WriteMode::Dd,
        // The core ISO analysis does not detect ISOHybrid images, so
        // the ISO/ESP/DD choice is only offered via `small_image`.
        is_dd_bootable: false,
        persistence_size: 0,
        small_image,
        partition_gpt,
        fs_fat: file_system == FileSystem::Fat32,
        is_windows_to_go: write_mode == WriteMode::WindowsToGo,
        fs_name,
        removable: disk_view.removable,
        windows_build: host_windows_build(),
        target_uefi,
        has_efi_boot: iso_uefi,
        is_windows_1x: is_windows,
        is_windows_11: false,
        has_panther_unattend: false,
        kolibri_os: false,
        has_file_over_4gb: false,
        esp_eligible: partition_gpt && file_system == FileSystem::Fat32 && small_image,
        boot_type: BootType::Image,
        cluster_size,
        grub2_version: String::new(),
        syslinux_version: String::new(),
        wim_path,
        host_edition_suffix: host_edition_suffix(),
    };
    // `boot_check_pending` was already set by the guard at the top
    // of this function.
    log_line(t(lang, "bootcheck_running"));
    start_boot_check(input);
}

/// Host Windows edition suffix for the Win-To-Go default edition
/// (`Professional` → `Pro`, `Core` → `Home`, …), read from the
/// registry like Rufus' host-edition match.
/// "Test speed" button (core `GuiSpeedTestSpec::BUTTON_LABEL`):
/// benchmark the selected drive on a worker thread (never the UI
/// thread — a 64 MiB write+read blocks for seconds on a slow stick).
/// One test at a time; the `WM_APP_SPEED_TEST_DONE` handler clears
/// the flag. The drive letter comes from the selected disk; without
/// one there is nothing to test.
fn on_speed_test_clicked(hwnd: HWND) {
    let letter = {
        let g = app_lock();
        g.state.selected_disk().and_then(|d| d.drive_letter)
    };
    let Some(letter) = letter else {
        log_line("Select a drive with a drive letter first to test its speed.");
        return;
    };
    {
        let mut g = app_lock();
        if g.speed_test_pending {
            log_line("A speed test is already running.");
            return;
        }
        g.speed_test_pending = true;
        g.speed_test.start();
    }
    let dir = PathBuf::from(format!("{letter}:\\"));
    start_speed_test(hwnd, dir, SpeedTestConfig::default());
}

/// Host Windows build number (Rufus `WindowsVersion.BuildNumber`),
/// read from the registry like [`host_edition_suffix`]. Used by the
/// BootCheck Win-To-Go old-build check (UEFI + GPT + removable
/// needs build 15000+). `0` when unreadable — the check is then
/// skipped.
fn host_windows_build() -> u32 {
    unsafe {
        let subkey = wide(r"Software\Microsoft\Windows NT\CurrentVersion");
        let value = wide("CurrentBuildNumber");
        let mut buf = [0u16; 16];
        let mut size = (buf.len() * 2) as u32;
        let r = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            pcw(&subkey),
            pcw(&value),
            RRF_RT_REG_SZ,
            None,
            Some(&mut buf as *mut u16 as *mut c_void),
            Some(&mut size),
        );
        if r.0 != 0 {
            return 0;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
            .trim()
            .parse::<u32>()
            .unwrap_or(0)
    }
}

fn host_edition_suffix() -> String {
    unsafe {
        let subkey = wide(r"Software\Microsoft\Windows NT\CurrentVersion");
        let value = wide("EditionID");
        let mut buf = [0u16; 64];
        let mut size = (buf.len() * 2) as u32;
        let r = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            pcw(&subkey),
            pcw(&value),
            RRF_RT_REG_SZ,
            None,
            Some(&mut buf as *mut u16 as *mut c_void),
            Some(&mut size),
        );
        if r.0 != 0 {
            return String::new();
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let edition = String::from_utf16_lossy(&buf[..end]);
        match edition.as_str() {
            "Professional" => "Pro".to_string(),
            "Core" | "CoreSingleLanguage" => "Home".to_string(),
            other => other.to_string(),
        }
    }
}

/// Mount an ISO with PowerShell (`Mount-DiskImage`) and return its
/// drive letter, or `None` on failure. Used for Windows To Go, which
/// needs `install.wim` out of the ISO before the write starts.
fn mount_iso(iso_path: &str) -> Option<char> {
    let out = std::env::temp_dir().join("kalaboot-mount-letter.txt");
    let _ = std::fs::remove_file(&out);
    let escaped = iso_path.replace('\'', "''");
    let cmd = format!(
        "powershell -NoProfile -Command \"Mount-DiskImage -ImagePath '{escaped}' | Out-Null; (Get-DiskImage -ImagePath '{escaped}' | Get-Volume).DriveLetter | Out-File -FilePath '{}' -Encoding ascii\"",
        out.to_string_lossy()
    );
    if !matches!(crate::dialogs_ext::run_command(&cmd), Ok(0)) {
        return None;
    }
    let text = std::fs::read_to_string(&out).ok()?;
    let _ = std::fs::remove_file(&out);
    text.trim().chars().next()
}

/// Dismount an ISO previously mounted by [`mount_iso`].
fn dismount_iso(iso_path: &str) {
    let escaped = iso_path.replace('\'', "''");
    let cmd =
        format!("powershell -NoProfile -Command \"Dismount-DiskImage -ImagePath '{escaped}'\"");
    let _ = crate::dialogs_ext::run_command(&cmd);
}

/// Continue after a successful BootCheck: warning → WUE → write
/// thread. `outcome` carries the BootCheck decisions (DD switch,
/// ESP request, Win-To-Go index).
fn proceed_after_boot_check(hwnd: HWND, outcome: BootCheckOutcome) {
    // Double-write guard (P0): never start a second write while one
    // is running — two threads writing the same disk would corrupt
    // it. Both the `writing` flag and the live Write worker are
    // checked: the flag covers the window between spawn and the
    // first progress message, the handle covers a write whose flag
    // was already cleared by a stale `WM_APP_WRITE_DONE`.
    if app_lock().state.writing || app_lock().workers.is_alive(WorkerKind::Write) {
        log_line("A write is already in progress — ignoring the second START.");
        return;
    }
    let (
        disk_view,
        iso_path,
        is_windows,
        write_mode,
        file_system,
        volume_label,
        wue,
        do_bad_blocks,
        bad_block_passes,
        partition_scheme,
    ) = {
        let g = app_lock();
        let disk = g.state.selected_disk().cloned();
        let iso = g.state.iso_path.clone();
        (
            disk,
            iso,
            g.state.iso_is_windows,
            g.state.write_mode,
            g.state.format.file_system,
            g.state.format.volume_label.clone(),
            g.state.wue.clone(),
            g.state.format.check_bad_blocks,
            g.state.format.bad_block_passes,
            g.state.partition_scheme,
        )
    };
    let (Some(disk_view), Some(iso)) = (disk_view, iso_path) else {
        return;
    };
    // BootCheck may have switched the mode (ISOHybrid → DD image).
    let write_mode = if outcome.write_as_image {
        WriteMode::Dd
    } else {
        write_mode
    };
    if outcome.write_as_esp {
        log_line("Boot check: an EFI System Partition will be created by the partition step.");
    }
    // 1 — WARNING: all data will be destroyed.
    let theme = app_lock().theme;
    let lang = ui_lang();
    if !show_warning(hwnd, theme, lang, &disk_view) {
        log_line("Write cancelled at the warning dialog.");
        return;
    }
    // 2 — Windows User Experience (Windows ISOs only), opt-in.
    // In DD mode the options cannot be applied (raw copy) — the log
    // says so; in ISO mode they are injected as autounattend.xml.
    if is_windows {
        let mut wue = wue.clone();
        if !show_wue(hwnd, theme, lang, &mut wue) {
            log_line("Write cancelled at the Windows User Experience dialog.");
            return;
        }
        if wue.any_enabled() {
            if write_mode == WriteMode::Iso {
                log_line("Windows User Experience options selected — will inject autounattend.xml (ISO mode).");
            } else {
                log_line("Windows User Experience options selected, but DD mode copies the image raw — bypasses are NOT applied. Switch to ISO mode to apply them.");
            }
        }
        app_lock().state.wue = wue.clone();
    }
    // 3 — Write on a worker thread; progress arrives as window messages.
    let disk_index = disk_view.index;
    let iso_path = PathBuf::from(iso);
    let cancel = app_lock().cancel_flag.clone();
    cancel.store(false, Ordering::SeqCst);
    {
        let mut g = app_lock();
        g.state.writing = true;
        g.state.status = Status::Writing { percent: 0.0 };
        g.started = Instant::now();
    }
    log_line(&format!(
        "Writing {} to {} ({} mode) …",
        iso_path.display(),
        disk_view.display(),
        match write_mode {
            WriteMode::Dd => "DD",
            WriteMode::Iso => "ISO",
            WriteMode::WindowsToGo => "Windows To Go",
        }
    ));
    update_ui();
    // Windows To Go needs the mounted ISO letter + the edition index
    // the BootCheck dialog picked, plus the WUE flags for the
    // unattend customizations.
    let mounted_iso_letter = app_lock().mounted_iso_letter;
    let wintogo_index = outcome.wintogo_index;
    let wue_flags = {
        let mut f = 0u32;
        if wue.bypass_tpm_secure_boot_ram {
            f |= wue_ext::UNATTEND_SECUREBOOT_TPM_MINRAM;
        }
        if wue.remove_online_account {
            f |= wue_ext::UNATTEND_NO_ONLINE_ACCOUNT;
        }
        if wue.disable_data_collection {
            f |= wue_ext::UNATTEND_NO_DATA_COLLECTION;
        }
        if wue.same_regional_options {
            f |= wue_ext::UNATTEND_DUPLICATE_LOCALE;
        }
        if !wue.local_account_username.trim().is_empty() {
            f |= wue_ext::UNATTEND_SET_USER;
        }
        if wue.disable_bitlocker_auto_encryption {
            f |= wue_ext::UNATTEND_DISABLE_BITLOCKER;
        }
        f
    };
    let hwnd_addr = hwnd_addr(hwnd);
    // Rufus `FormatThread`: BIOS (MBR) target + WinPE image ->
    // `SetupWinPE` right after ISO extraction.
    let is_bios_target = partition_scheme == PartitionScheme::Mbr;
    let handle = std::thread::spawn(move || {
        let hwnd = hwnd_from_addr(hwnd_addr);
        let disk = list_disks().into_iter().find(|d| d.index == disk_index);
        let result = match disk {
            Some(d) => {
                let mut cb = |p: Progress| {
                    post(
                        hwnd,
                        WM_APP_PROGRESS,
                        ProgressMsg {
                            percent: p.percent,
                            bytes_per_sec: p.bytes_per_sec,
                            eta_secs: p.eta_secs,
                            current_file: p.current_file.clone(),
                            current_file_size: p.total_bytes,
                        },
                    );
                };
                // "Formatting F: (FAT32)..." — the write starts here.
                if let Some(letter) = d.drive_letter {
                    log_post(
                        hwnd,
                        &t2(
                            ui_lang(),
                            "log_formatting",
                            &format!("{letter}:"),
                            file_system.label(),
                        ),
                    );
                }
                match write_mode {
                    WriteMode::Dd => {
                        // FR-21 bad-block check first when enabled.
                        let mut result = Ok(());
                        if do_bad_blocks {
                            log_post(
                                hwnd,
                                &format!(
                                    "Checking device for bad blocks ({bad_block_passes} pass) …"
                                ),
                            );
                            match check_bad_blocks(
                                &d,
                                bad_block_passes,
                                &mut |_, _| {},
                                cancel.as_ref(),
                            ) {
                                Ok(report) if report.is_clean() => {
                                    log_post(hwnd, "Bad-block check: no bad blocks found.");
                                }
                                Ok(report) => {
                                    result = Err(format!(
                                        "bad-block check found {} bad bytes in {} range(s) — refusing to write to this disk",
                                        report.bad_bytes(),
                                        report.bad_ranges.len()
                                    ));
                                }
                                Err(e) => result = Err(format!("{e:?}")),
                            }
                        }
                        if result.is_ok() {
                            result = write_dd(&iso_path, &d, &mut cb, cancel.as_ref())
                                .map_err(|e| format!("{e:?}"));
                        }
                        if result.is_ok() {
                            // FR-19 verify-after-write (DD mode only:
                            // ISO mode holds files, not a raw image).
                            post(hwnd, WM_APP_VERIFY_AFTER_WRITE_START, ());
                            log_post(hwnd, "Write complete. Verifying after write …");
                            match verify_after_write(&iso_path, &d) {
                                Ok(true) => {
                                    post(
                                        hwnd,
                                        WM_APP_VERIFY_AFTER_WRITE_DONE,
                                        VerifyAfterWriteDoneMsg { ok: true },
                                    );
                                }
                                Ok(false) => {
                                    result = Err(
                                        "verify after write FAILED — the target does not match the ISO; do not use this disk as boot media".to_string(),
                                    );
                                    post(
                                        hwnd,
                                        WM_APP_VERIFY_AFTER_WRITE_DONE,
                                        VerifyAfterWriteDoneMsg { ok: false },
                                    );
                                }
                                Err(e) => {
                                    result = Err(format!("verify after write failed: {e:?}"));
                                    post(
                                        hwnd,
                                        WM_APP_VERIFY_AFTER_WRITE_DONE,
                                        VerifyAfterWriteDoneMsg { ok: false },
                                    );
                                }
                            }
                        }
                        result
                    }
                    WriteMode::Iso => {
                        let options = IsoModeOptions {
                            volume_label,
                            file_system: match file_system {
                                FileSystem::Ntfs => IsoFileSystem::Ntfs,
                                FileSystem::Fat32 => IsoFileSystem::Fat32,
                            },
                            wue: CoreWueOptions {
                                bypass_tpm_secure_boot_ram: wue.bypass_tpm_secure_boot_ram,
                                remove_online_account: wue.remove_online_account,
                                local_account_username: wue.local_account_username.clone(),
                                same_regional_options: wue.same_regional_options,
                                disable_data_collection: wue.disable_data_collection,
                                disable_bitlocker_auto_encryption: wue
                                    .disable_bitlocker_auto_encryption,
                                locale: None,
                            },
                            check_bad_blocks: do_bad_blocks,
                            bad_block_passes,
                        };
                        let mut result =
                            write_iso_mode(&iso_path, &d, &options, &mut cb, cancel.as_ref())
                                .map_err(|e| format!("{e:?}"));
                        if result.is_ok() && is_bios_target {
                            // Rufus `FormatThread`: BIOS target + WinPE
                            // image -> `SetupWinPE` right after
                            // extraction. Safe no-op (`Ok(false)`) when
                            // the image is not WinPE.
                            if let Some(letter) = d.drive_letter {
                                let root = std::path::PathBuf::from(format!("{letter}:\\"));
                                result = wue_ext::apply_winpe_fixup(letter, &root)
                                    .map(|_| ())
                                    .map_err(|e| format!("WinPE setup failed: {e}"));
                            } else {
                                log_post(
                                    hwnd,
                                    "WinPE fixup skipped: target volume has no drive letter.",
                                );
                            }
                        }
                        result
                    }
                    WriteMode::WindowsToGo => {
                        let result = (|| -> Result<(), String> {
                            let letter =
                                mounted_iso_letter.ok_or("ISO is not mounted for Windows To Go")?;
                            let wim = format!("{letter}:\\sources\\install.wim");
                            let wim = if std::path::Path::new(&wim).exists() {
                                wim
                            } else {
                                format!("{letter}:\\sources\\install.esd")
                            };
                            let drive_letter = d.drive_letter.ok_or(
                                "target disk has no drive letter — Windows To Go needs a mounted target volume",
                            )?;
                            log_post(hwnd, "Applying Windows image (DISM) …");
                            wue_ext::setup_win_to_go(
                                drive_letter,
                                &wim,
                                wintogo_index.max(0) as u32,
                                None,
                            )
                            .map_err(|e| format!("{e}"))?;
                            // BIOS boot files onto the same partition
                            // (no separate ESP — the partition step
                            // owns ESP creation for UEFI).
                            let code = crate::dialogs_ext::run_command(&format!(
                                "C:\\Windows\\System32\\bcdboot.exe {drive_letter}:\\Windows /s {drive_letter}: /f BIOS"
                            ))
                            .map_err(|e| format!("{e:?}"))?;
                            if code != 0 {
                                return Err(format!("bcdboot failed with exit code {code}"));
                            }
                            // WUE customizations (unattend + LabConfig).
                            // Arch + UI language come from the image
                            // itself (Rufus: CreateUnattendXml(arch, …)
                            // + GetUILanguage()), not from defaults.
                            let wim_index = wintogo_index.max(0) as u32;
                            let boot_wim = wue_ext::boot_wim_path_for(&wim);
                            let opts = wue_ext::UnattendOptions {
                                flags: wue_flags,
                                username: wue.local_account_username.clone(),
                                edition_index: wim_index,
                                arch: wue_ext::unattend_arch_from_wim(
                                    &wim,
                                    // 0-based image position (the WIM
                                    // INDEX attribute is 1-based).
                                    (wim_index.max(1) - 1) as usize,
                                )
                                .unwrap_or(wue_ext::UnattendArch::Amd64),
                                ui_language: wue_ext::get_ui_language(&boot_wim)
                                    .unwrap_or_else(|_| "en-US".to_string()),
                                ..Default::default()
                            };
                            if let Some(xml) = wue_ext::create_unattend_xml(&opts) {
                                let xml_path =
                                    std::env::temp_dir().join("KalaBoot").join("unattend.xml");
                                if let Some(parent) = xml_path.parent() {
                                    let _ = std::fs::create_dir_all(parent);
                                }
                                std::fs::write(&xml_path, xml).map_err(|e| format!("{e}"))?;
                                let xml_str = xml_path.to_string_lossy().into_owned();
                                wue_ext::apply_windows_customization(
                                    drive_letter,
                                    wue_flags,
                                    Some(&xml_str),
                                    None,
                                    Some(&boot_wim),
                                )
                                .map_err(|e| format!("{e}"))?;
                            }
                            Ok(())
                        })();
                        dismount_iso(&iso_path.to_string_lossy());
                        result
                    }
                }
            }
            None => Err("Selected disk disappeared.".to_string()),
        };
        post(hwnd, WM_APP_WRITE_DONE, WriteDoneMsg { result });
    });
    // The JoinHandle is kept so a second write can be refused while
    // this one runs and shutdown can join it (P0).
    app_lock().workers.register(WorkerKind::Write, handle);
}

/// Post a log line to the UI thread from a worker thread.
fn log_post(hwnd: HWND, text: &str) {
    post(
        hwnd,
        WM_APP_LOG,
        LogMsg {
            text: text.to_string(),
        },
    );
}

fn on_cancel_clicked(hwnd: HWND) {
    let writing = app_lock().state.writing;
    if writing {
        app_lock().cancel_flag.store(true, Ordering::SeqCst);
        log_line(t(ui_lang(), "log_write_cancelled"));
    } else {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

// ---------------------------------------------------------------------------
// UI refresh
// ---------------------------------------------------------------------------

/// Pure work-area shrink: how many 96-DPI px the log loses so a
/// `desired`-tall window fits an `avail`-tall work area. The log is
/// the only elastic element, and it never shrinks below LOG_MIN_H.
fn shrink_for(desired: i32, avail: i32) -> i32 {
    (desired - avail).clamp(0, LOG_H - LOG_MIN_H)
}

/// Outer height (96-DPI px) + log height the layout wants right now,
/// after shrinking the log just enough for the window to fit the
/// work area. On the user's 1366×768 screen the work area is ~728 px
/// and the full layout (716 px) needs no shrink; on a shorter work
/// area the log gives up to LOG_H − LOG_MIN_H px before the window
/// itself would have to clip.
fn fitted_layout(danger: bool) -> (i32, i32) {
    let shift = if danger { 0 } else { -DANGER_SLOT };
    let desired = WIN_H + shift;
    let wa = crate::winutil::work_area();
    let avail = ((wa.bottom - wa.top) as f32 / crate::winutil::dpi_scale()).floor() as i32;
    let shrink = shrink_for(desired, avail);
    (desired - shrink, LOG_H - shrink)
}

/// Reposition the lower half (and the window height) when the danger
/// panel appears/disappears, so no empty gap is left behind.
fn layout_dynamic() {
    let (danger, hwnd) = {
        let g = app_lock();
        (g.danger_visible, g.hwnd)
    };
    // Danger visible → full height; hidden → DANGER_SLOT px shorter.
    let shift: i32 = if danger { 0 } else { -DANGER_SLOT };
    let (outer_h, log_h) = fitted_layout(danger);
    // The log absorbed `shrink` px of the work-area fit, so the
    // status line and footer sit that much higher too.
    let shrink = (WIN_H + shift) - outer_h;
    let g = app_lock();
    let Some(hd) = g.handles.as_ref() else { return };
    // BUG FIX (Wine repro): this used to pass x=0 without
    // `SWP_NOMOVE`, so every call moved the progress bar, START,
    // CANCEL and all four icon-row buttons to x=0 — they piled on
    // top of each other and START vanished under CANCEL. Only the
    // Y position moves here; X must stay where `create_controls`
    // put the control. `y` is a 96-DPI value, scaled here.
    let move_to = |hwnd: HWND, y: i32| unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0,
            sx(y),
            0,
            0,
            SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOMOVE,
        );
    };
    move_to(hd.progress, PROGRESS_Y + shift);
    move_to(hd.start, START_Y + shift);
    move_to(hd.cancel, START_Y + shift);
    // The log is the elastic element: it moves AND resizes. Its X and
    // width are the design values (14 / 378) — passing them explicitly
    // is safe, unlike the old x=0 bug above, because they are the
    // values `create_controls` used.
    unsafe {
        let _ = SetWindowPos(
            hd.log,
            HWND::default(),
            sx(14),
            sx(LOG_Y + shift),
            sx(378),
            sx(log_h),
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    move_to(hd.status_line, STATUS_Y + shift - shrink);
    move_to(hd.footer, FOOTER_Y + shift - shrink);
    // The icon row moves too — all six buttons, including save-log
    // and speed-test (they were missing here, so they stayed behind
    // when the window collapsed).
    for id in [
        ID_THEME_BTN,
        ID_INFO_BTN,
        ID_SETTINGS_BTN,
        ID_REFRESH_BTN,
        ID_SAVE_LOG_BTN,
        ID_SPEED_TEST,
    ] {
        if let Ok(btn) = unsafe { GetDlgItem(g.hwnd, id as i32) } {
            move_to(btn, ICON_ROW_Y + shift);
        }
    }
    unsafe {
        let _ = ShowWindow(hd.danger, if danger { SW_SHOW } else { SW_HIDE });
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0,
            0,
            sx(WIN_W),
            sx(outer_h),
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let _ = InvalidateRect(hwnd, None, TRUE);
    }
}

fn update_ui() {
    let snapshot = {
        let g = app_lock();
        let s = &g.state;
        (
            s.start_enabled(),
            s.selected_disk_blocked(),
            s.status.clone(),
            s.iso_path.clone(),
            s.iso_verified,
            s.iso_sha256.clone(),
            s.partition_scheme,
            s.target_system,
            s.format.file_system,
            s.format.cluster_size,
            s.format.quick_format,
            s.format.create_extended_label,
            s.format.check_bad_blocks,
            s.format.volume_label.clone(),
            s.image_option.clone(),
            s.iso_is_windows,
            s.current_file.clone(),
            s.current_file_size,
            s.percent,
            s.bytes_per_sec,
            s.eta_secs,
            s.disks.len(),
            s.elapsed_secs,
            g.theme.dark,
            g.theme.track,
            g.theme.border,
            g.danger_visible,
            g.hwnd,
        )
    };
    let (
        start_enabled,
        blocked,
        status,
        iso_path,
        iso_verified,
        iso_sha256,
        partition,
        target,
        fs,
        cluster,
        quick,
        extended,
        bad_blocks,
        volume_label,
        image_option,
        is_windows,
        current_file,
        current_file_size,
        percent,
        bytes_per_sec,
        eta_secs,
        device_count,
        elapsed_secs,
        dark,
        track,
        border,
        danger_was_visible,
        hwnd,
    ) = snapshot;

    let (
        hd_start,
        hd_verify,
        hd_boot,
        hd_status,
        hd_partition,
        hd_target,
        hd_fs,
        hd_cluster,
        hd_image,
        hd_volume,
        hd_quick,
        hd_extended,
        hd_bad,
        hd_bad_passes,
        hd_danger,
        hd_progress,
    ) = {
        let mut g = app_lock();
        let Some(hd) = g.handles.as_ref() else {
            return;
        };
        // Copy the HWNDs out first (they are `Copy`), then mutate the state.
        let copied = (
            hd.start,
            hd.verify,
            hd.boot,
            hd.status_line,
            hd.partition,
            hd.target,
            hd.file_system,
            hd.cluster,
            hd.image_option,
            hd.volume_label,
            hd.quick_format,
            hd.extended_label,
            hd.bad_blocks,
            hd.bad_passes,
            hd.danger,
            hd.progress,
        );
        let danger_now = blocked;
        if danger_now != danger_was_visible {
            g.danger_visible = danger_now;
        }
        copied
    };
    let danger_now = blocked;
    let need_layout = danger_now != danger_was_visible;

    unsafe {
        let _ = EnableWindow(hd_start, BOOL::from(start_enabled));
    }
    // Danger panel.
    set_text(hd_danger, t(ui_lang(), "danger_blocked"));
    // Verify line.
    let verify_text = match (&status, iso_verified) {
        (Status::VerifyingIso, _) => verify_line(percent, bytes_per_sec, eta_secs),
        (Status::VerifyFailed(e), _) => format!("SHA-256: FAILED — {e}"),
        (_, true) => format!(
            "SHA-256: PASS ✓  {}",
            iso_sha256.clone().unwrap_or_default()
        ),
        _ => {
            if iso_path.is_some() {
                "SHA-256: not verified yet".to_string()
            } else {
                t(ui_lang(), "verify_select").to_string()
            }
        }
    };
    set_text(hd_verify, &verify_text);
    // Boot combo shows the ISO file name, with ✓ once verified.
    if let Some(path) = &iso_path {
        let name = PathBuf::from(path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone());
        let shown = if iso_verified {
            format!("✓  {name}")
        } else {
            name
        };
        unsafe {
            SendMessageW(hd_boot, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        }
        combo_add(hd_boot, &shown);
        combo_set(hd_boot, 0);
    }
    // Combos / fields follow the state (Auto Mode may have changed them).
    combo_set(
        hd_partition,
        match partition {
            PartitionScheme::Gpt => 0,
            PartitionScheme::Mbr => 1,
        },
    );
    combo_set(
        hd_target,
        match target {
            TargetSystem::UefiNonCsm => 0,
            TargetSystem::Bios => 1,
            TargetSystem::UefiCsm => 2,
        },
    );
    combo_set(
        hd_fs,
        match fs {
            FileSystem::Ntfs => 0,
            FileSystem::Fat32 => 1,
        },
    );
    combo_set(
        hd_cluster,
        match cluster {
            ClusterSize::Default4096 => 0,
            ClusterSize::Bytes512 => 1,
            ClusterSize::Bytes1024 => 2,
            ClusterSize::Bytes2048 => 3,
            ClusterSize::Bytes8192 => 4,
            ClusterSize::Bytes16384 => 5,
            ClusterSize::Bytes32768 => 6,
        },
    );
    set_text(hd_volume, &volume_label);
    // Image option combo: ISO (file-copy) vs DD (raw copy).
    let write_mode = {
        let g = app_lock();
        g.state.write_mode
    };
    unsafe {
        SendMessageW(hd_image, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
    }
    // Item 0 is the ISO-mode label ("Standard Windows installation"
    // for Windows ISOs, "Standard installation" otherwise).
    combo_add(
        hd_image,
        match write_mode {
            WriteMode::Iso => &image_option,
            WriteMode::Dd => "Standard Windows installation",
            WriteMode::WindowsToGo => "Standard Windows installation",
        },
    );
    combo_add(hd_image, "DD Image (raw copy)");
    // Windows ISOs offer a third choice: Windows To Go (DISM apply).
    if is_windows {
        combo_add(hd_image, "Windows To Go");
    }
    combo_set(
        hd_image,
        match write_mode {
            WriteMode::Dd => 1,
            WriteMode::WindowsToGo => 2,
            WriteMode::Iso => 0,
        },
    );
    set_checkbox(hd_quick, quick);
    set_checkbox(hd_extended, extended);
    set_checkbox(hd_bad, bad_blocks);
    unsafe {
        let _ = EnableWindow(hd_bad_passes, BOOL::from(bad_blocks));
    }
    // Progress bar + bottom status line. While an ISO hash runs the
    // bar fills with the live verify percent (a static 0.0 would leave
    // it empty for the whole hash — the video bug).
    let (bar_fraction, bar_text) = progress_bar_view(&status, percent);
    set_progress_view(bar_fraction, bar_text.clone(), dark, track, border);
    // Keep the progress control's accessible name in sync with what it
    // paints: screen readers announce the window text (MSAA accName).
    set_text(hd_progress, &bar_text);
    unsafe {
        let _ = InvalidateRect(hd_progress, None, TRUE);
    }
    // Taskbar progress (Rufus `UpdateProgress`, rufus.c:3067-3216).
    let (tb_state, tb_percent) = crate::taskbar::progress_for_status(&status, percent);
    let _ = crate::taskbar::win::set_progress_percent(hwnd, tb_state, tb_percent);
    set_text(
        hd_status,
        &status_line_lang(StatusLineInput {
            lang: ui_lang(),
            current_file: &current_file,
            current_file_size,
            percent,
            bytes_per_sec,
            eta_secs,
            device_count,
            elapsed_secs,
        }),
    );
    if need_layout {
        layout_dynamic();
    }
}

// ---------------------------------------------------------------------------
// Main window creation
// ---------------------------------------------------------------------------

/// Build every main-window control and return their handles.
///
/// Takes only the values creation needs (fonts, language, locale) —
/// NOT a lock on `App`. Rufus builds its dialog with no lock held,
/// and neither do we: a control message that re-enters the window
/// procedure while creation is in progress must be able to lock
/// `App`, or the UI deadlocks before it ever appears.
fn create_controls(
    hwnd: HWND,
    fonts: (HFONT, HFONT, HFONT, HFONT, HFONT, HFONT),
    lang: Lang,
    locale: &LocaleSession,
) -> Handles {
    // Tab order = creation order (top to bottom); every interactive
    // control carries WS_TABSTOP and the message loop routes Tab via
    // IsDialogMessageW — see run(). Static labels are not tab stops.
    // All labels come from the i18n table (en/bn), never hard-coded.
    let font = fonts.0;
    let font_bold = fonts.1;
    let font_title = fonts.2;
    let font_subtitle = fonts.3;
    let font_symbol = fonts.4;
    let font_mono = fonts.5;
    // Rufus `IDD_DIALOG` geometry (see docs/rufus-original-sizes.md):
    // dialog font Segoe UI Symbol 9pt → base unit X=7, Y=15 @96 DPI,
    // px = DLU_x × 7/4, py = DLU_y × 15/8. Client 406×677 px @100%
    // (406×627 with the danger slot collapsed). Margins 14 px,
    // label→field gap 2 px, field→label gap 6 px, checkbox pitch
    // 19 px, half-column width 168 px, right column x=224 (gap
    // 42 px). KalaBoot keeps its own 44 px crow header above the
    // Rufus body, the full-width Device/Image combos and the icon
    // row + log + status + footer below the buttons; the danger
    // slot (DANGER_H px + 6 px gap) is hidden by default and
    // `layout_dynamic` collapses it. Two section headers
    // ("Drive Properties" / "Format Options", SECTION_H rows)
    // sit inside the body.
    let m = 14;
    let w = 378;

    // Crow header (44 px): crow 12..68, title to its right.
    ctl(
        "STATIC", "KalaBoot", ST_LEFT, 78, TITLE_Y, 220, TITLE_H, hwnd, ID_TITLE, font_title,
    );
    ctl(
        "STATIC",
        t(lang, "subtitle"),
        ST_LEFT,
        80,
        SUBTITLE_Y,
        240,
        SUBTITLE_H,
        hwnd,
        ID_SUBTITLE,
        font_subtitle,
    );
    ctl(
        "STATIC",
        &format!("v{VERSION}"),
        ST_RIGHT,
        318,
        10,
        74,
        16,
        hwnd,
        ID_VERSION,
        font,
    );

    // Section header "Drive Properties" (Figma + Rufus `IDD_DIALOG`):
    // bold label on the left, divider line to its right (painted in
    // WM_PAINT). 23 px row; everything below shifts down 24 px.
    ctl(
        "STATIC",
        t(lang, "section_drive_properties"),
        ST_LEFT,
        m,
        48,
        378,
        SECTION_H,
        hwnd,
        ID_SECTION_DRIVE,
        font_bold,
    );

    ctl(
        "STATIC",
        &locale.text("device"),
        ST_LEFT,
        m,
        73,
        168,
        15,
        hwnd,
        0,
        font,
    );
    let device = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        m,
        90,
        w,
        140,
        hwnd,
        ID_DEVICE,
        font,
    );
    crate::startup::startup_log("create_controls: device combo created");

    ctl(
        "STATIC",
        &locale.text("boot_selection"),
        ST_LEFT,
        m,
        115,
        168,
        15,
        hwnd,
        0,
        font,
    );
    let boot = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        m,
        132,
        259,
        140,
        hwnd,
        ID_BOOT,
        font,
    );
    combo_add(boot, t(lang, "boot_placeholder"));
    combo_set(boot, 0);
    ctl(
        "BUTTON",
        t(lang, "select"),
        BS_PUSHBUTTON | ST_TABSTOP,
        315,
        132,
        79,
        19,
        hwnd,
        ID_SELECT,
        font_bold,
    );
    crate::startup::startup_log("create_controls: boot row done");

    ctl(
        "STATIC",
        t(lang, "image_option"),
        ST_LEFT,
        m,
        157,
        168,
        15,
        hwnd,
        0,
        font,
    );
    let image_option = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        m,
        174,
        w,
        140,
        hwnd,
        ID_IMAGE_OPTION,
        font,
    );
    combo_add(image_option, t(lang, "std_win_install"));
    combo_add(image_option, t(lang, "dd_image"));
    combo_set(image_option, 0);
    crate::startup::startup_log("create_controls: image option done");

    ctl(
        "STATIC",
        &locale.text("partition_scheme"),
        ST_LEFT,
        m,
        199,
        168,
        15,
        hwnd,
        0,
        font,
    );
    ctl(
        "STATIC",
        &locale.text("target_system"),
        ST_LEFT,
        224,
        199,
        168,
        15,
        hwnd,
        0,
        font,
    );
    let partition = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        m,
        216,
        168,
        140,
        hwnd,
        ID_PARTITION,
        font,
    );
    combo_add(partition, PartitionScheme::Gpt.label());
    combo_add(partition, PartitionScheme::Mbr.label());
    combo_set(partition, 0);
    let target = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        224,
        216,
        168,
        140,
        hwnd,
        ID_TARGET,
        font,
    );
    combo_add(target, TargetSystem::UefiNonCsm.label());
    combo_add(target, TargetSystem::Bios.label());
    combo_add(target, TargetSystem::UefiCsm.label());
    combo_set(target, 0);
    crate::startup::startup_log("create_controls: partition/target done");

    let adv_drive = ctl(
        "BUTTON",
        t(lang, "show_adv_drive"),
        BS_FLAT | ST_TABSTOP,
        m,
        241,
        300,
        19,
        hwnd,
        ID_ADV_DRIVE,
        font,
    );
    let adv_drive_info = ctl(
        "STATIC",
        "",
        ST_LEFT,
        m,
        262,
        w,
        15,
        hwnd,
        ID_ADV_DRIVE_INFO,
        font,
    );
    unsafe {
        let _ = ShowWindow(adv_drive_info, SW_HIDE);
    }
    crate::startup::startup_log("create_controls: adv drive done");

    // Section header "Format Options": SECTION_H row at y=279 (2 px below
    // the advanced-drive info line); Volume label and everything
    // below shift down with it.
    ctl(
        "STATIC",
        t(lang, "section_format_options"),
        ST_LEFT,
        m,
        279,
        378,
        SECTION_H,
        hwnd,
        ID_SECTION_FORMAT,
        font_bold,
    );

    ctl(
        "STATIC",
        &locale.text("volume_label"),
        ST_LEFT,
        m,
        304,
        168,
        15,
        hwnd,
        0,
        font,
    );
    let volume_label = ctl(
        "EDIT",
        "WINDOWS11_23H2",
        ES_LEFT | ES_AUTOHSCROLL | ST_BORDER | ST_TABSTOP,
        m,
        321,
        w,
        19,
        hwnd,
        ID_VOLUME_LABEL,
        font,
    );
    crate::startup::startup_log("create_controls: volume label done");

    ctl(
        "STATIC",
        &locale.text("file_system"),
        ST_LEFT,
        m,
        350,
        168,
        15,
        hwnd,
        0,
        font,
    );
    ctl(
        "STATIC",
        &locale.text("cluster_size"),
        ST_LEFT,
        224,
        350,
        168,
        15,
        hwnd,
        0,
        font,
    );
    let file_system = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        m,
        367,
        168,
        140,
        hwnd,
        ID_FILE_SYSTEM,
        font,
    );
    combo_add(file_system, FileSystem::Ntfs.label());
    combo_add(file_system, FileSystem::Fat32.label());
    combo_set(file_system, 0);
    crate::startup::startup_log("create_controls: file system done");
    let cluster = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        224,
        367,
        168,
        140,
        hwnd,
        ID_CLUSTER,
        font,
    );
    // Cluster sizes — same order as `ClusterSize::label()` / `update_ui`.
    for size in [
        ClusterSize::Default4096,
        ClusterSize::Bytes512,
        ClusterSize::Bytes1024,
        ClusterSize::Bytes2048,
        ClusterSize::Bytes8192,
        ClusterSize::Bytes16384,
        ClusterSize::Bytes32768,
    ] {
        combo_add(cluster, size.label());
    }
    combo_set(cluster, 0);
    crate::startup::startup_log("create_controls: cluster done");

    let adv_format = ctl(
        "BUTTON",
        t(lang, "hide_adv_format"),
        BS_FLAT | ST_TABSTOP,
        m,
        392,
        320,
        19,
        hwnd,
        ID_ADV_FORMAT,
        font,
    );
    let quick_format = ctl(
        "BUTTON",
        t(lang, "quick_format"),
        BS_AUTOCHECKBOX | ST_TABSTOP,
        m,
        417,
        w,
        19,
        hwnd,
        ID_QUICK_FORMAT,
        font,
    );
    set_checkbox(quick_format, true);
    let extended_label = ctl(
        "BUTTON",
        t(lang, "extended_label"),
        BS_AUTOCHECKBOX | ST_TABSTOP,
        m,
        436,
        w,
        19,
        hwnd,
        ID_EXTENDED_LABEL,
        font,
    );
    set_checkbox(extended_label, true);
    let bad_blocks = ctl(
        "BUTTON",
        t(lang, "bad_blocks"),
        BS_AUTOCHECKBOX | ST_TABSTOP,
        m,
        455,
        196,
        19,
        hwnd,
        ID_BAD_BLOCKS,
        font,
    );
    let bad_passes = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        224,
        455,
        168,
        140,
        hwnd,
        ID_BAD_PASSES,
        font,
    );
    combo_add(bad_passes, t(lang, "bad_passes_1"));
    combo_add(bad_passes, t(lang, "bad_passes_2"));
    combo_add(bad_passes, t(lang, "bad_passes_4"));
    combo_set(bad_passes, 0);
    unsafe {
        let _ = EnableWindow(bad_passes, FALSE);
    }
    crate::startup::startup_log("create_controls: format options done");

    let verify = ctl(
        "STATIC",
        t(lang, "verify_select"),
        ST_LEFT,
        m,
        480,
        w,
        14,
        hwnd,
        ID_VERIFY,
        font,
    );
    let danger = ctl(
        "STATIC", "", ST_LEFT, m, 496, w, DANGER_H, hwnd, ID_DANGER, font_bold,
    );
    unsafe {
        let _ = ShowWindow(danger, SW_HIDE);
    }
    crate::startup::startup_log("create_controls: verify/danger done");

    crate::startup::startup_log("create_controls: before progress bar");
    // Rufus READY bar is 17 px tall; the 19 px bar was 2 px too tall.
    let progress = create_progress(hwnd, m, PROGRESS_Y, w, 17);
    crate::startup::startup_log("create_controls: progress bar created");
    let start = ctl(
        "BUTTON",
        t(lang, "start"),
        BS_OWNERDRAW | ST_TABSTOP,
        217,
        START_Y,
        79,
        19,
        hwnd,
        ID_START,
        font_bold,
    );
    let cancel = ctl(
        "BUTTON",
        t(lang, "cancel"),
        BS_OWNERDRAW | ST_TABSTOP,
        312,
        START_Y,
        79,
        19,
        hwnd,
        ID_CANCEL,
        font_bold,
    );

    // Icon row: theme, checksum/info, settings, refresh, save log.
    // Glyph buttons use the Segoe UI Symbol font — Segoe UI lacks
    // these code points (it would fall back to a colour-emoji face).
    ctl(
        "BUTTON",
        "◐",
        BS_PUSHBUTTON | ST_TABSTOP,
        m,
        ICON_ROW_Y,
        24,
        24,
        hwnd,
        ID_THEME_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        "ⓘ",
        BS_PUSHBUTTON | ST_TABSTOP,
        46,
        ICON_ROW_Y,
        24,
        24,
        hwnd,
        ID_INFO_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        "⚙",
        BS_PUSHBUTTON | ST_TABSTOP,
        78,
        ICON_ROW_Y,
        24,
        24,
        hwnd,
        ID_SETTINGS_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        "↻",
        BS_PUSHBUTTON | ST_TABSTOP,
        110,
        ICON_ROW_Y,
        24,
        24,
        hwnd,
        ID_REFRESH_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        "💾",
        BS_PUSHBUTTON | ST_TABSTOP,
        142,
        ICON_ROW_Y,
        24,
        24,
        hwnd,
        ID_SAVE_LOG_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        GuiSpeedTestSpec::BUTTON_LABEL,
        BS_PUSHBUTTON | ST_TABSTOP,
        182,
        ICON_ROW_Y,
        92,
        24,
        hwnd,
        ID_SPEED_TEST,
        font,
    );

    let log = ctl(
        "EDIT",
        "",
        ES_LEFT | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | ST_BORDER | ST_VSCROLL | ST_TABSTOP,
        m,
        LOG_Y,
        w,
        LOG_H,
        hwnd,
        ID_LOG,
        font_mono,
    );
    let status_line_ctl = ctl(
        "STATIC",
        "0 devices found • 00:00:00",
        ST_LEFT,
        m,
        STATUS_Y,
        w,
        14,
        hwnd,
        ID_STATUS_LINE,
        font,
    );
    let footer = ctl(
        "STATIC",
        &format!("KalaBoot v{VERSION}  •  WCAG 2.2 AA  •  Gate: WCAG 2.2, APCA supplementary"),
        ST_LEFT,
        m,
        FOOTER_Y,
        w,
        14,
        hwnd,
        ID_FOOTER,
        font,
    );

    Handles {
        device,
        boot,
        image_option,
        partition,
        target,
        adv_drive,
        adv_drive_info,
        volume_label,
        file_system,
        cluster,
        adv_format,
        quick_format,
        extended_label,
        bad_blocks,
        bad_passes,
        verify,
        danger,
        progress,
        start,
        cancel,
        log,
        status_line: status_line_ctl,
        footer,
    }
}

// ---------------------------------------------------------------------------
// Custom rectangular progress bar (owner-drawn child window)
// ---------------------------------------------------------------------------

fn create_progress(parent: HWND, x: i32, y: i32, w: i32, h: i32) -> HWND {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let name = wide("KalaBootProgress");
        let cls = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(progress_wndproc),
            hInstance: hinstance(),
            hCursor: unsafe { LoadCursorW(HINSTANCE::default(), IDC_ARROW).unwrap_or_default() },
            lpszClassName: pcw(&name),
            ..Default::default()
        };
        unsafe {
            RegisterClassExW(&cls);
        }
    });
    let cls = wide("KalaBootProgress");
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            pcw(&cls),
            pcw(&wide("READY")),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
            sx(x),
            sx(y),
            sx(w),
            sx(h),
            parent,
            HMENU(ID_PROGRESS as usize as *mut c_void),
            hinstance(),
            None,
        )
        .unwrap_or_default()
    }
}

unsafe extern "system" fn progress_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Same rule as `wndproc`: a panic must never unwind across the
    // extern boundary — it would kill the process silently.
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        progress_wndproc_inner(hwnd, msg, wparam, lparam)
    })) {
        Ok(r) => r,
        Err(_) => {
            crate::startup::startup_log(&format!("panic caught in progress_wndproc (msg={msg})"));
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

unsafe fn progress_wndproc_inner(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let view = progress_lock();
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let track = view.track;
            let track_brush = CreateSolidBrush(COLORREF(colorref(track)));
            FillRect(hdc, &rect, track_brush);
            let _ = DeleteObject(track_brush);
            let fill_w = ((rect.right - rect.left) as f32 * view.fraction) as i32;
            if fill_w > 0 {
                let mut fill = rect;
                fill.right = fill.left + fill_w;
                let green = CreateSolidBrush(COLORREF(colorref(KB_GREEN)));
                FillRect(hdc, &fill, green);
                let _ = DeleteObject(green);
            }
            // 1 px border in the theme border colour (Figma: the track
            // is a bordered field, not a bare rectangle).
            let pen = CreatePen(PS_SOLID, 1, COLORREF(colorref(view.border)));
            let old_pen = SelectObject(hdc, pen);
            let old_brush = SelectObject(hdc, GetStockObject(HOLLOW_BRUSH));
            let _ = Rectangle(hdc, rect.left, rect.top, rect.right, rect.bottom);
            SelectObject(hdc, old_brush);
            SelectObject(hdc, old_pen);
            let _ = DeleteObject(pen);
            // Centred text, split at the fill boundary so it stays
            // readable on both halves (Figma behaviour): white over
            // the green fill, theme text over the unfilled track
            // (white in dark mode — the track is black there).
            let font = CreateFontW(
                sx(-12),
                0,
                0,
                0,
                700,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                pcw(&wide("Segoe UI")),
            );
            let old = SelectObject(hdc, font);
            SetBkMode(hdc, TRANSPARENT);
            if fill_w > 0 {
                let _ = SaveDC(hdc);
                let _ =
                    IntersectClipRect(hdc, rect.left, rect.top, rect.left + fill_w, rect.bottom);
                SetTextColor(hdc, COLORREF(colorref(0xFF_FF_FF)));
                let mut text = wide(&view.text);
                let mut rc = rect;
                DrawTextW(
                    hdc,
                    &mut text,
                    &mut rc,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
                let _ = RestoreDC(hdc, -1);
            }
            if fill_w < rect.right - rect.left {
                let _ = SaveDC(hdc);
                let _ =
                    IntersectClipRect(hdc, rect.left + fill_w, rect.top, rect.right, rect.bottom);
                SetTextColor(
                    hdc,
                    COLORREF(colorref(if view.dark { 0xFF_FF_FF } else { 0x11_11_11 })),
                );
                let mut text = wide(&view.text);
                let mut rc = rect;
                DrawTextW(
                    hdc,
                    &mut text,
                    &mut rc,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
                let _ = RestoreDC(hdc, -1);
            }
            SelectObject(hdc, old);
            let _ = DeleteObject(font);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_GETOBJECT => {
            // Only the client object gets the UIA provider; everything
            // else falls through to the default handler.
            if lparam.0 as i32 == -4 {
                let name = {
                    let view = progress_lock();
                    view.text.clone()
                };
                return uia::handle_wm_getobject(
                    hwnd,
                    wparam,
                    lparam,
                    UiaControlKind::ProgressBar,
                    &name,
                );
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        PBM_GETPOS => {
            // The UIA provider reads the live value from here
            // (`fraction * 100`), so the progress percentage must
            // never be a stale copy.
            let view = progress_lock();
            LRESULT((view.fraction * 100.0) as isize)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ---------------------------------------------------------------------------
// Crow logo (drawn with GDI — KalaBoot's own mark, no copied assets)
// ---------------------------------------------------------------------------

fn draw_crow(hdc: HDC, theme: Theme) {
    // All GDI calls here are unsafe; the geometry is fixed and the handles
    // come from the window's own paint cycle.
    unsafe {
        draw_crow_inner(hdc, theme);
    }
}

unsafe fn draw_crow_inner(hdc: HDC, theme: Theme) {
    let brush = CreateSolidBrush(COLORREF(colorref(theme.logo)));
    let old = SelectObject(hdc, brush);
    let pen = CreatePen(PS_SOLID, 1, COLORREF(colorref(theme.logo)));
    let old_pen = SelectObject(hdc, pen);
    // Crow silhouette — a perched crow in profile, facing right.
    // Whole crow is 56×26 px at 100% (x 12..68, y 8..34): it sits left
    // of the title in the 44 px header, vertically centred, never
    // overlapping it (title starts at x=78). Coordinates are 96-DPI
    // values, scaled with `sx` like every other rect.
    //
    // The outline is the Figma crow (`#crow-shape` in
    // `~/workspace/ts-spaces/kalaboot-figma-ui/index.html`), the single
    // source of truth for the mark: one closed Bézier path in the
    // 56×26 box — head high at the right with a stout, slightly
    // down-hooked beak and mouth line, back sloping down-left into a
    // long wedge tail, plump chest and belly, folded-wing seam and a
    // tail-feather line cut in the background colour, small eye, two
    // legs with feet. The path is sampled into a polygon here (each
    // cubic at t = 0.25/0.5/0.75/1.0, 45 points), translated by (12, 8)
    // from box coordinates into window coordinates and rounded to
    // integers. The wing seam is the same path's thin crescent, the
    // legs/feet/tail line/mouth line/eye are its other elements.
    // Rendered at 1×/2×/3× the result reads as a crow at every scale
    // and matches the Figma outline point for point
    // (see docs/crow-port-report.md).
    //
    // The previous drawing (tapered teardrop body + fanned tail) also
    // read as a bird, but its outline differed from Figma's; this
    // version follows Figma exactly so app and design stay same-to-same.
    // Silhouette — Figma `#crow-shape` path, sampled and translated.
    let silhouette = [
        (66, 18),
        (64, 16),
        (63, 14),
        (61, 13),
        (59, 12),
        (58, 11),
        (56, 10),
        (55, 10),
        (53, 10),
        (51, 10),
        (49, 12),
        (48, 13),
        (47, 15),
        (42, 16),
        (37, 18),
        (32, 20),
        (28, 22),
        (24, 23),
        (21, 24),
        (17, 25),
        (14, 26),
        (14, 27),
        (14, 29),
        (15, 30),
        (16, 31),
        (19, 30),
        (23, 29),
        (26, 28),
        (28, 27),
        (31, 28),
        (34, 29),
        (37, 30),
        (41, 30),
        (45, 30),
        (49, 29),
        (52, 27),
        (54, 24),
        (55, 23),
        (56, 21),
        (57, 20),
        (57, 19),
        (59, 19),
        (61, 19),
        (64, 18),
        (66, 18),
    ]
    .map(|(x, y)| windows::Win32::Foundation::POINT { x: sx(x), y: sx(y) });
    let _ = Polygon(hdc, &silhouette);
    // Legs — two short legs under the belly (Figma stroke 1.5 → 2 px pen).
    let leg_pen = CreatePen(PS_SOLID, 2, COLORREF(colorref(theme.logo)));
    SelectObject(hdc, leg_pen);
    let _ = MoveToEx(hdc, sx(40), sx(30), None);
    let _ = LineTo(hdc, sx(40), sx(33));
    let _ = MoveToEx(hdc, sx(46), sx(30), None);
    let _ = LineTo(hdc, sx(46), sx(33));
    SelectObject(hdc, pen);
    let _ = DeleteObject(leg_pen);
    // Feet — three toes per foot, fanned out from the leg bottom.
    let _ = MoveToEx(hdc, sx(40), sx(33), None);
    let _ = LineTo(hdc, sx(38), sx(34));
    let _ = MoveToEx(hdc, sx(40), sx(33), None);
    let _ = LineTo(hdc, sx(40), sx(34));
    let _ = MoveToEx(hdc, sx(40), sx(33), None);
    let _ = LineTo(hdc, sx(42), sx(34));
    let _ = MoveToEx(hdc, sx(46), sx(33), None);
    let _ = LineTo(hdc, sx(44), sx(34));
    let _ = MoveToEx(hdc, sx(46), sx(33), None);
    let _ = LineTo(hdc, sx(45), sx(34));
    let _ = MoveToEx(hdc, sx(46), sx(33), None);
    let _ = LineTo(hdc, sx(47), sx(34));
    // Background-colour details — wing seam, tail-feather line, mouth
    // line, eye — cut into the silhouette with the theme background
    // colour, so they read as holes/lines in both themes.
    let bg_brush = CreateSolidBrush(COLORREF(colorref(theme.bg)));
    let bg_pen = CreatePen(PS_SOLID, 1, COLORREF(colorref(theme.bg)));
    SelectObject(hdc, bg_brush);
    SelectObject(hdc, bg_pen);
    // Wing seam — thin crescent across the body (Figma `#crow-shape`
    // seam path, sampled the same way).
    let seam = [
        (47, 18),
        (42, 20),
        (38, 22),
        (34, 24),
        (31, 25),
        (35, 24),
        (39, 22),
        (43, 21),
        (46, 19),
    ]
    .map(|(x, y)| windows::Win32::Foundation::POINT { x: sx(x), y: sx(y) });
    let _ = Polygon(hdc, &seam);
    // Tail-feather line.
    let _ = MoveToEx(hdc, sx(15), sx(28), None);
    let _ = LineTo(hdc, sx(17), sx(28));
    let _ = LineTo(hdc, sx(20), sx(27));
    let _ = LineTo(hdc, sx(22), sx(27));
    let _ = LineTo(hdc, sx(24), sx(26));
    // Mouth line.
    let _ = MoveToEx(hdc, sx(65), sx(18), None);
    let _ = LineTo(hdc, sx(63), sx(18));
    let _ = LineTo(hdc, sx(61), sx(18));
    let _ = LineTo(hdc, sx(59), sx(18));
    let _ = LineTo(hdc, sx(58), sx(18));
    // Eye (background colour, so it reads as a hole).
    let _ = Ellipse(hdc, sx(55), sx(13), sx(57), sx(15));
    SelectObject(hdc, pen);
    let _ = DeleteObject(bg_pen);
    SelectObject(hdc, brush);
    let _ = DeleteObject(bg_brush);
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(pen);
    SelectObject(hdc, old);
    let _ = DeleteObject(brush);
}

/// Accessible names + UIA subclasses for the main window (Rufus
/// `ui.c` `SetAccessibleName` + `WM_GETOBJECT` provider).
fn init_accessibility(hwnd: HWND) {
    let lang = ui_lang();
    // Icon-row buttons: the glyph *is* the visible label, so only the
    // `IAccPropServices` name is set (visible text untouched).
    let icons: [(u32, &str); 5] = [
        (ID_THEME_BTN, t(lang, "acc_theme")),
        (ID_INFO_BTN, t(lang, "acc_show_checksums")),
        (ID_SETTINGS_BTN, t(lang, "acc_settings")),
        (ID_REFRESH_BTN, t(lang, "acc_refresh")),
        (ID_SAVE_LOG_BTN, t(lang, "acc_save_log")),
    ];
    for (id, name) in icons {
        if let Ok(btn) = unsafe { GetDlgItem(hwnd, id as i32) } {
            let _ = uia::set_accessible_name_no_text(btn, name);
            // Hover tooltip with the same text: the glyph alone does
            // not say what the button does (the theme toggle was
            // mistaken for a paint bug — the user had no way to know
            // the ◐ button switches Dark/Light). The tooltip window
            // is a child of the main window and lives as long as it
            // does; the HWND needs no storing.
            let spec = TooltipSpec {
                message: name.to_string(),
                duration_ms: -1,
            };
            let _ = create_tooltip(hwnd, btn, &spec, dpi_scale());
        }
    }
    // START / CANCEL are owner-drawn: their window text is the
    // accessible name already, and they get a UIA provider.
    let (start, cancel, progress) = {
        let g = app_lock();
        let h = g.handles.as_ref();
        (
            h.map(|h| h.start),
            h.map(|h| h.cancel),
            h.map(|h| h.progress),
        )
    };
    if let Some(h) = start {
        let _ = uia::subclass_accessible_control(h, UiaControlKind::Button, t(lang, "acc_start"));
    }
    if let Some(h) = cancel {
        let _ = uia::subclass_accessible_control(h, UiaControlKind::Button, t(lang, "acc_cancel"));
    }
    if let Some(h) = progress {
        let name = progress_lock().text.clone();
        let _ = uia::subclass_accessible_control(h, UiaControlKind::ProgressBar, &name);
    }
}

// ---------------------------------------------------------------------------
// Main window procedure
// ---------------------------------------------------------------------------

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // A panic must never unwind across this extern boundary: in a
    // `windows_subsystem` binary there is no console, so an uncaught
    // panic kills the process silently and the user sees nothing —
    // the "open hoina, kichu show korena" report. The panic hook in
    // `crate::startup` already logged the panic and showed a message
    // box, so here we only fail cleanly: WM_CREATE returns -1 (the
    // window is destroyed, `CreateWindowExW` fails, and `run()`
    // reports it) and every other message is dropped.
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        wndproc_inner(hwnd, msg, wparam, lparam)
    })) {
        Ok(r) => r,
        Err(_) => {
            crate::startup::startup_log(&format!("panic caught in wndproc (msg={msg})"));
            if msg == WM_CREATE {
                LRESULT(-1)
            } else {
                LRESULT(0)
            }
        }
    }
}

unsafe fn wndproc_inner(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            crate::startup::startup_log("WM_CREATE: begin");
            // One App instance, owned by the APP static for the whole run.
            let _ = APP.set(Mutex::new(App::new(hwnd)));
            crate::startup::startup_log("WM_CREATE: App created");
            // Fonts/brushes under a SHORT lock, then drop it: Rufus
            // holds no lock while its dialog builds its controls,
            // and neither do we — a control message that re-enters
            // the window procedure while creation is in progress
            // must be able to lock `App`, or the UI deadlocks
            // before it ever appears.
            let (fonts, lang, locale) = {
                let mut g = app_lock();
                g.font = make_font(false, -12);
                g.font_bold = make_font(true, -12);
                g.font_title = make_font(true, -22);
                g.font_subtitle = make_font(false, -14);
                g.font_symbol = make_font_symbol(false, -12);
                g.font_mono = make_font_mono(false, -12);
                g.bg_brush = CreateSolidBrush(COLORREF(colorref(g.theme.bg)));
                g.field_brush = CreateSolidBrush(COLORREF(colorref(g.theme.field)));
                g.danger_brush = CreateSolidBrush(COLORREF(colorref(KB_DANGER)));
                g.state.format.volume_label = "WINDOWS11_23H2".to_string();
                (
                    (
                        g.font,
                        g.font_bold,
                        g.font_title,
                        g.font_subtitle,
                        g.font_symbol,
                        g.font_mono,
                    ),
                    Lang::from_code(&g.language),
                    g.locale_session.clone(),
                )
            };
            crate::startup::startup_log("WM_CREATE: fonts and brushes ready");
            let handles = create_controls(hwnd, fonts, lang, &locale);
            crate::startup::startup_log("WM_CREATE: controls created");
            let device_hwnd = {
                let mut g = app_lock();
                let device = handles.device;
                g.handles = Some(handles);
                device
            };
            if !device_hwnd.is_invalid() {
                unsafe {
                    let _ = SetFocus(device_hwnd);
                }
            }
            let _ = SetTimer(hwnd, TIMER_ID, 1000, None);
            crate::startup::startup_log("WM_CREATE: controls created, timer set");
            // Dark title bar + per-control dark theme (Rufus
            // `InitDarkMode` / `SetDarkTitleBar`, via `crate::dwm`).
            let dark = app_lock().theme.dark;
            crate::dwm::win::apply_dark_mode(hwnd, dark);
            crate::startup::startup_log("WM_CREATE: dark mode applied");
            init_accessibility(hwnd);
            crate::startup::startup_log("WM_CREATE: accessibility initialised");
            // Disk enumeration runs on a worker thread (see
            // `refresh_disks`): a slow drive must not block the
            // window from appearing.
            refresh_disks();
            crate::startup::startup_log("WM_CREATE: disk refresh started on worker thread");
            // Locale detection (Rufus `get_locale_from_lcid`): the
            // system LCID picks the UI locale; a `rufus.loc` /
            // `embedded.loc` next to the exe overlays it, exactly
            // like Rufus `get_loc_data_file`.
            {
                let lcid = unsafe { GetUserDefaultLCID() };
                let mut session = LocaleSession::from_system_lcid(lcid);
                match crate::locales::find_loc_file_text() {
                    Some((path, text)) => match session.load_loc_file(&text) {
                        Ok(report) => log_line(&format!(
                            "{}: {} — {report} ({} embedded strings)",
                            session.rufus_text("MSG_138"),
                            path.display(),
                            session.embedded_string_count(),
                        )),
                        Err(e) => log_line(&format!(
                            "{}: {e}",
                            session.log_fmt("MSG_322", &[&path.display().to_string()]),
                        )),
                    },
                    None => log_line(&format!(
                        "{}: {} ({})",
                        session.rufus_text("MSG_138"),
                        session.display_name(),
                        session.code(),
                    )),
                }
                // Right-to-left locales mirror the main dialog
                // (Rufus `right_to_left_mode`).
                if session.is_rtl() {
                    apply_rtl_layout(hwnd);
                }
                app_lock().locale_session = session;
            }
            log_line(&t1(ui_lang(), "log_ready", VERSION));
            layout_dynamic();
            crate::startup::startup_log("WM_CREATE: layout done — posting startup checks");
            // First-run checks (admin warning, update policy) run
            // AFTER the main window is shown, via a posted message:
            // they used to run here, inside WM_CREATE, so on first
            // run a small modal dialog blocked the main window from
            // ever appearing ("open hoina, kichu show korena").
            unsafe {
                let _ = PostMessageW(hwnd, WM_APP_STARTUP_CHECKS, WPARAM(0), LPARAM(0));
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let g = app_lock();
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            FillRect(hdc, &rect, g.bg_brush);
            LRESULT(1)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let (theme, lang, font_bold) = {
                let g = app_lock();
                (g.theme, Lang::from_code(&g.language), g.font_bold)
            };
            draw_crow(hdc, theme);
            // Separator under the header.
            let pen = CreatePen(PS_SOLID, 1, COLORREF(colorref(theme.border)));
            let old_pen = SelectObject(hdc, pen);
            let _ = MoveToEx(hdc, sx(14), sx(HEADER_SEP_Y), None);
            let _ = LineTo(hdc, sx(392), sx(HEADER_SEP_Y));
            // Section-header dividers (Figma: label left, rule right):
            // a line from 8 px past the end of the header text to the
            // right margin, vertically centred in the SECTION_H px
            // header row.
            let old_font = SelectObject(hdc, font_bold);
            for (label, y) in [
                (t(lang, "section_drive_properties"), 48),
                (t(lang, "section_format_options"), 279),
            ] {
                let w = wide(label);
                let mut size = SIZE::default();
                if unsafe { GetTextExtentPoint32W(hdc, &w[..w.len() - 1], &mut size) }.as_bool() {
                    let _ = MoveToEx(hdc, sx(14) + size.cx + sx(8), sx(y + 10), None);
                    let _ = LineTo(hdc, sx(392), sx(y + 10));
                }
            }
            SelectObject(hdc, old_font);
            SelectObject(hdc, old_pen);
            let _ = DeleteObject(pen);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let ctl_hwnd = HWND(lparam.0 as *mut c_void);
            let g = app_lock();
            let Some(hd) = g.handles.as_ref() else {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            };
            if ctl_hwnd == hd.danger {
                SetTextColor(hdc, COLORREF(colorref(0xFF_FF_FF)));
                SetBkMode(hdc, TRANSPARENT);
                return LRESULT(g.danger_brush.0 as isize);
            }
            if ctl_hwnd == hd.verify {
                let (ok, failed) = match g.state.status {
                    Status::Verified => (true, false),
                    Status::VerifyFailed(_) => (false, true),
                    _ => (false, false),
                };
                // Dark mode: plain green/red as text is 3.10:1 /
                // 3.45:1 on black (WCAG normal-text FAIL) — use the
                // light tints (11.04:1 / 8.67:1). Light mode keeps the
                // plain tokens (both pass on white).
                let colour = if ok {
                    if g.theme.dark {
                        KB_VERIFY_OK_DARK
                    } else {
                        KB_GREEN
                    }
                } else if failed {
                    if g.theme.dark {
                        KB_VERIFY_ERR_DARK
                    } else {
                        KB_DANGER
                    }
                } else {
                    g.theme.text
                };
                SetTextColor(hdc, COLORREF(colorref(colour)));
                SetBkMode(hdc, TRANSPARENT);
                return LRESULT(g.bg_brush.0 as isize);
            }
            // Secondary text (Figma `--muted`): subtitle, status line,
            // footer, and the read-only log edit (read-only edits get
            // WM_CTLCOLORSTATIC, not WM_CTLCOLOREDIT). The log sits on
            // the field background like Figma's log area; the labels
            // sit on the window background.
            if ctl_hwnd == hd.log {
                SetTextColor(hdc, COLORREF(colorref(g.theme.muted)));
                SetBkMode(hdc, TRANSPARENT);
                return LRESULT(g.field_brush.0 as isize);
            }
            let is_subtitle = msg == WM_CTLCOLORSTATIC
                && unsafe { GetDlgItem(hwnd, ID_SUBTITLE as i32) } == Ok(ctl_hwnd);
            if ctl_hwnd == hd.status_line || ctl_hwnd == hd.footer || is_subtitle {
                SetTextColor(hdc, COLORREF(colorref(g.theme.muted)));
                SetBkMode(hdc, TRANSPARENT);
                return LRESULT(g.bg_brush.0 as isize);
            }
            if msg == WM_CTLCOLOREDIT {
                SetTextColor(hdc, COLORREF(colorref(g.theme.text)));
                SetBkMode(hdc, TRANSPARENT);
                return LRESULT(g.field_brush.0 as isize);
            }
            if msg == WM_CTLCOLORLISTBOX {
                SetTextColor(hdc, COLORREF(colorref(g.theme.text)));
                SetBkMode(hdc, TRANSPARENT);
                return LRESULT(g.field_brush.0 as isize);
            }
            SetTextColor(hdc, COLORREF(colorref(g.theme.text)));
            SetBkMode(hdc, TRANSPARENT);
            LRESULT(g.bg_brush.0 as isize)
        }
        WM_DRAWITEM => {
            let dis = lparam.0 as *const DRAWITEMSTRUCT;
            if dis.is_null() {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            let dis = &*dis;
            let id = dis.CtlID;
            if id != ID_START && id != ID_CANCEL {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            let g = app_lock();
            let enabled = IsWindowEnabled(dis.hwndItem).as_bool();
            let pressed = dis.itemState.0 & 1 != 0;
            let (bg, fg) = if id == ID_START {
                if !enabled {
                    (KB_DISABLED, KB_ON_GREEN)
                } else if pressed {
                    (KB_GREEN_PRESSED, KB_ON_GREEN)
                } else {
                    (KB_GREEN, KB_ON_GREEN)
                }
            } else if pressed {
                (g.theme.border, g.theme.text)
            } else {
                (g.theme.cancel_bg, g.theme.text)
            };
            let brush = CreateSolidBrush(COLORREF(colorref(bg)));
            FillRect(dis.hDC, &dis.rcItem, brush);
            let _ = DeleteObject(brush);
            SetTextColor(dis.hDC, COLORREF(colorref(fg)));
            SetBkMode(dis.hDC, TRANSPARENT);
            let old = SelectObject(dis.hDC, g.font_bold);
            let label = if id == ID_START {
                t(Lang::from_code(&g.language), "start")
            } else {
                t(Lang::from_code(&g.language), "cancel")
            };
            let mut text = wide(label);
            let mut rc = dis.rcItem;
            DrawTextW(
                dis.hDC,
                &mut text,
                &mut rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            SelectObject(dis.hDC, old);
            if dis.itemState.0 & 16 != 0 {
                // Focus rectangle (WCAG 2.2, ≥ 3:1 focus indicator).
                let _ = DrawFocusRect(dis.hDC, &dis.rcItem);
            }
            LRESULT(1)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u32;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
            let ctl_hwnd = HWND(lparam.0 as *mut c_void);
            match (id, code) {
                (ID_SELECT, BN_CLICKED) => {
                    if let Some(path) = pick_iso_file(hwnd) {
                        on_iso_chosen(hwnd, path);
                    }
                    LRESULT(0)
                }
                (ID_START, BN_CLICKED) => {
                    on_start_clicked(hwnd);
                    LRESULT(0)
                }
                (ID_CANCEL, BN_CLICKED) => {
                    on_cancel_clicked(hwnd);
                    LRESULT(0)
                }
                (ID_THEME_BTN, BN_CLICKED) => {
                    cycle_theme();
                    LRESULT(0)
                }
                (ID_INFO_BTN, BN_CLICKED) => {
                    let (theme, sums) = {
                        let g = app_lock();
                        let sums = g.state.iso_checksums.as_ref().map(|c| ChecksumSet {
                            md5: c.md5.clone(),
                            sha1: c.sha1.clone(),
                            sha256: c.sha256.clone(),
                            sha512: c.sha512.clone(),
                        });
                        (g.theme, sums)
                    };
                    show_checksum(hwnd, theme, ui_lang(), sums.as_ref());
                    LRESULT(0)
                }
                (ID_SAVE_LOG_BTN, BN_CLICKED) => {
                    if let Some(path) = pick_save_log_file(hwnd) {
                        let lines = app_lock().log_lines.clone();
                        match save_log(&path, &lines) {
                            Ok(()) => log_line(&format!("Log saved to {}.", path.display())),
                            Err(e) => {
                                log_line(&format!("Could not save log: {e:?}"));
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
                (ID_IMAGE_OPTION, CBN_SELCHANGE) => {
                    let sel = combo_get(ctl_hwnd);
                    let mut g = app_lock();
                    g.state.set_write_mode(match sel {
                        1 => WriteMode::Dd,
                        2 => WriteMode::WindowsToGo,
                        _ => WriteMode::Iso,
                    });
                    drop(g);
                    update_ui();
                    LRESULT(0)
                }
                (ID_SETTINGS_BTN, BN_CLICKED) => {
                    let theme = app_lock().theme;
                    let mut mode = app_lock().theme_mode;
                    let mut lang = app_lock().language.clone();
                    let mut tele = app_lock().telemetry;
                    let cur = Lang::from_code(&lang);
                    if show_settings(hwnd, theme, cur, &mut mode, &mut lang, &mut tele) {
                        // Rebuild the locale session from the new
                        // language (Rufus `get_locale_from_name`)
                        // and log the change in the new locale.
                        // `log_line` locks APP, so it runs before
                        // the lock below is taken.
                        let session = LocaleSession::from_code(&lang);
                        let rtl = session.is_rtl();
                        log_line(&format!(
                            "{}: {} — {}",
                            session.rufus_text("MSG_138"),
                            session.display_name(),
                            session.log("MSG_273"),
                        ));
                        {
                            let mut g = app_lock();
                            g.theme_mode = mode;
                            g.language = lang;
                            g.telemetry = tele;
                            g.locale_session = session;
                        }
                        if rtl {
                            apply_rtl_layout(hwnd);
                        }
                        apply_theme();
                    }
                    LRESULT(0)
                }
                (ID_REFRESH_BTN, BN_CLICKED) => {
                    refresh_disks();
                    LRESULT(0)
                }
                (ID_SPEED_TEST, BN_CLICKED) => {
                    on_speed_test_clicked(hwnd);
                    LRESULT(0)
                }
                (ID_ADV_DRIVE, BN_CLICKED) => {
                    let mut g = app_lock();
                    g.adv_drive_open = !g.adv_drive_open;
                    let open = g.adv_drive_open;
                    let info = g.handles.as_ref().map(|h| h.adv_drive_info);
                    let btn = g.handles.as_ref().map(|h| h.adv_drive);
                    let detail = g
                        .state
                        .selected_disk()
                        .map(|d| {
                            format!(
                                "Serial: {}  •  Bus: {}  •  Size: {}",
                                if d.serial.is_empty() {
                                    "(unknown)"
                                } else {
                                    &d.serial
                                },
                                d.bus_type,
                                format_size_gb(d.size_bytes),
                            )
                        })
                        .unwrap_or_default();
                    drop(g);
                    if let Some(b) = btn {
                        set_text(
                            b,
                            if open {
                                t(ui_lang(), "hide_adv_drive")
                            } else {
                                t(ui_lang(), "show_adv_drive")
                            },
                        );
                    }
                    if let Some(info) = info {
                        set_text(info, &detail);
                        unsafe {
                            let _ = ShowWindow(info, if open { SW_SHOW } else { SW_HIDE });
                        }
                    }
                    LRESULT(0)
                }
                (ID_ADV_FORMAT, BN_CLICKED) => {
                    let mut g = app_lock();
                    g.adv_format_open = !g.adv_format_open;
                    let open = g.adv_format_open;
                    let btn = g.handles.as_ref().map(|h| h.adv_format);
                    let controls = g
                        .handles
                        .as_ref()
                        .map(|h| [h.quick_format, h.extended_label, h.bad_blocks, h.bad_passes]);
                    drop(g);
                    if let Some(b) = btn {
                        set_text(
                            b,
                            if open {
                                t(ui_lang(), "hide_adv_format")
                            } else {
                                t(ui_lang(), "show_adv_format")
                            },
                        );
                    }
                    if let Some(cs) = controls {
                        for c in cs {
                            unsafe {
                                let _ = ShowWindow(c, if open { SW_SHOW } else { SW_HIDE });
                            }
                        }
                    }
                    LRESULT(0)
                }
                (ID_DEVICE, CBN_SELCHANGE) => {
                    let sel = combo_get(ctl_hwnd);
                    if sel >= 0 {
                        let mut g = app_lock();
                        g.state.selected_disk = Some(sel as usize);
                        let disk = g.state.selected_disk().cloned();
                        drop(g);
                        if let Some(d) = disk {
                            if !crate::state::is_safe_target(&d) {
                                log_line(&format!(
                                    "{}: {}",
                                    t(ui_lang(), "log_blocked_system_disk"),
                                    d.name
                                ));
                            }
                        }
                        update_ui();
                    }
                    LRESULT(0)
                }
                (ID_PARTITION, CBN_SELCHANGE) => {
                    let sel = combo_get(ctl_hwnd);
                    let mut g = app_lock();
                    g.state.partition_scheme = if sel == 1 {
                        PartitionScheme::Mbr
                    } else {
                        PartitionScheme::Gpt
                    };
                    // Rufus-like coupling: GPT ↔ UEFI, MBR ↔ BIOS.
                    g.state.target_system = if sel == 1 {
                        TargetSystem::Bios
                    } else {
                        TargetSystem::UefiNonCsm
                    };
                    drop(g);
                    update_ui();
                    LRESULT(0)
                }
                (ID_TARGET, CBN_SELCHANGE) => {
                    let sel = combo_get(ctl_hwnd);
                    let mut g = app_lock();
                    g.state.target_system = match sel {
                        1 => TargetSystem::Bios,
                        2 => TargetSystem::UefiCsm,
                        _ => TargetSystem::UefiNonCsm,
                    };
                    drop(g);
                    update_ui();
                    LRESULT(0)
                }
                (ID_FILE_SYSTEM, CBN_SELCHANGE) => {
                    let sel = combo_get(ctl_hwnd);
                    let mut g = app_lock();
                    g.state.format.file_system = if sel == 1 {
                        FileSystem::Fat32
                    } else {
                        FileSystem::Ntfs
                    };
                    drop(g);
                    update_ui();
                    LRESULT(0)
                }
                (ID_CLUSTER, CBN_SELCHANGE) => {
                    let sel = combo_get(ctl_hwnd);
                    let mut g = app_lock();
                    g.state.format.cluster_size = match sel {
                        1 => ClusterSize::Bytes512,
                        2 => ClusterSize::Bytes1024,
                        3 => ClusterSize::Bytes2048,
                        4 => ClusterSize::Bytes8192,
                        5 => ClusterSize::Bytes16384,
                        6 => ClusterSize::Bytes32768,
                        _ => ClusterSize::Default4096,
                    };
                    drop(g);
                    LRESULT(0)
                }
                (ID_BAD_PASSES, CBN_SELCHANGE) => {
                    let sel = combo_get(ctl_hwnd);
                    let mut g = app_lock();
                    g.state.format.bad_block_passes = match sel {
                        1 => 2,
                        2 => 4,
                        _ => 1,
                    };
                    drop(g);
                    LRESULT(0)
                }
                (ID_QUICK_FORMAT, BN_CLICKED) => {
                    let mut g = app_lock();
                    g.state.format.quick_format = checkbox_checked(ctl_hwnd);
                    drop(g);
                    LRESULT(0)
                }
                (ID_EXTENDED_LABEL, BN_CLICKED) => {
                    let mut g = app_lock();
                    g.state.format.create_extended_label = checkbox_checked(ctl_hwnd);
                    drop(g);
                    LRESULT(0)
                }
                (ID_BAD_BLOCKS, BN_CLICKED) => {
                    let checked = checkbox_checked(ctl_hwnd);
                    let mut g = app_lock();
                    g.state.format.check_bad_blocks = checked;
                    let passes = g.handles.as_ref().map(|h| h.bad_passes);
                    drop(g);
                    if let Some(p) = passes {
                        unsafe {
                            let _ = EnableWindow(p, BOOL::from(checked));
                        }
                    }
                    LRESULT(0)
                }
                (ID_VOLUME_LABEL, EN_CHANGE) => {
                    let text = get_text(ctl_hwnd);
                    let mut g = app_lock();
                    g.state.format.volume_label = text;
                    drop(g);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
        WM_NOTIFY => {
            // SELECT split button (Rufus `CheckForFidoThread` turns
            // it into a split button when a FIDO URL is found): the
            // dropdown arrow starts the FIDO download. The main
            // button click still opens the file picker (see the
            // `ID_SELECT` `WM_COMMAND` arm). Only one action exists,
            // so no popup menu — the dropdown starts the download
            // directly.
            let hdr = unsafe { &*(lparam.0 as *const NMHDR) };
            if hdr.idFrom as u32 == ID_SELECT && hdr.code == BCN_DROPDOWN {
                match app_lock().fido_url.clone() {
                    Some(url) => {
                        log_line("Downloading Windows ISO via FIDO…");
                        start_fido_download(hwnd, url);
                    }
                    None => {
                        log_line("FIDO is not available (no script URL found).");
                    }
                }
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_ID {
                let mut g = app_lock();
                if g.state.writing || g.state.status == Status::VerifyingIso {
                    g.state.elapsed_secs = g.started.elapsed().as_secs();
                }
                drop(g);
                update_ui();
            }
            LRESULT(0)
        }
        WM_APP_PROGRESS => {
            let msg_box = unsafe { Box::from_raw(lparam.0 as *mut ProgressMsg) };
            let mut g = app_lock();
            g.state.percent = msg_box.percent;
            g.state.bytes_per_sec = msg_box.bytes_per_sec;
            g.state.eta_secs = msg_box.eta_secs;
            g.state.current_file = msg_box.current_file.clone();
            g.state.current_file_size = msg_box.current_file_size;
            g.state.status = Status::Writing {
                percent: msg_box.percent,
            };
            drop(g);
            update_ui();
            LRESULT(0)
        }
        WM_APP_VERIFY_PROGRESS => {
            let msg_box = unsafe { Box::from_raw(lparam.0 as *mut VerifyProgressMsg) };
            // Stale progress from an older ISO — ignore it.
            if msg_box.seq != app_lock().iso_analysis_seq {
                return LRESULT(0);
            }
            let pct = if msg_box.total > 0 {
                msg_box.done as f32 / msg_box.total as f32 * 100.0
            } else {
                0.0
            };
            let mut g = app_lock();
            g.state.percent = pct;
            g.state.bytes_per_sec = msg_box.bytes_per_sec;
            // 0 means "not known yet" on the worker thread — store
            // None so the verify line leaves the ETA out instead of
            // showing 00:00:00.
            g.state.eta_secs = if msg_box.eta_secs > 0 {
                Some(msg_box.eta_secs)
            } else {
                None
            };
            drop(g);
            // update_ui repaints the verify line AND the progress bar
            // from the live percent (state::progress_bar_view /
            // state::verify_line), so the timer tick can no longer
            // clobber the `%` back to a static "Verifying…".
            update_ui();
            LRESULT(0)
        }
        WM_APP_VERIFY_DONE => {
            let msg_box = unsafe { Box::from_raw(lparam.0 as *mut VerifyDoneMsg) };
            // Stale result: the user picked another ISO while this
            // verify was running — it must not mark the new ISO.
            if msg_box.seq != app_lock().iso_analysis_seq {
                return LRESULT(0);
            }
            let mut g = app_lock();
            match msg_box.result {
                Ok(sums) => {
                    let sha = sums.sha256.clone();
                    g.state.iso_checksums = Some(Checksums {
                        md5: sums.md5.clone(),
                        sha1: sums.sha1.clone(),
                        sha256: sums.sha256.clone(),
                        sha512: sums.sha512.clone(),
                    });
                    g.state.iso_sha256 = Some(sha.clone());
                    g.state.iso_verified = true;
                    g.state.status = Status::Verified;
                    drop(g);
                    let lang = ui_lang();
                    log_line(&format!("{}: {sha}", t(lang, "log_sha256_pass")));
                    log_line(&format!("MD5: {}", sums.md5));
                    log_line(&format!("SHA-1: {}", sums.sha1));
                    log_line(&format!("SHA-512: {}", sums.sha512));
                }
                Err(e) => {
                    g.state.iso_verified = false;
                    g.state.status = Status::VerifyFailed(e.clone());
                    drop(g);
                    log_line(&format!("{}: {e}", t(ui_lang(), "log_sha256_failed")));
                }
            }
            update_ui();
            LRESULT(0)
        }
        WM_APP_ISO_ANALYSED => {
            let msg_box = unsafe { Box::from_raw(lparam.0 as *mut IsoAnalysedMsg) };
            // Stale result: the user picked another ISO while this
            // analysis was running — ignore it, the newer generation
            // owns the UI.
            if msg_box.seq != app_lock().iso_analysis_seq {
                return LRESULT(0);
            }
            match msg_box.result {
                Ok(info) => {
                    let path = info.path.clone();
                    let mut g = app_lock();
                    g.state.apply_iso_auto(
                        info.is_windows,
                        info.is_uefi_bootable,
                        info.is_bios_bootable,
                    );
                    // Volume label, Rufus-style: first the ISO's own
                    // volume id (PVD, read by analyse_iso), falling
                    // back to the file name only when the image
                    // carries no volume id.
                    let raw_label = if !info.volume_label.is_empty() {
                        info.volume_label.clone()
                    } else {
                        path.file_stem()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    };
                    if !raw_label.is_empty() {
                        let mut lbl: String = raw_label
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                            .collect();
                        lbl = lbl.to_uppercase();
                        lbl.truncate(11);
                        if !lbl.is_empty() {
                            g.state.format.volume_label = lbl;
                        }
                    }
                    let applied = g.state.format.volume_label.clone();
                    let pvd = info.volume_label.clone();
                    drop(g);
                    // Proof for the next build: the detected PVD label
                    // and the label actually applied go to kalaboot.log
                    // (startup_log, next to the exe) and to the in-app
                    // log, so a video can no longer leave "did the
                    // label update?" unanswered.
                    if pvd.is_empty() {
                        crate::startup::startup_log(&format!(
                            "ISO volume label: PVD empty, fell back to file stem -> '{applied}' ({})",
                            path.display()
                        ));
                    } else {
                        crate::startup::startup_log(&format!(
                            "ISO volume label: PVD '{pvd}' -> '{applied}' ({})",
                            path.display()
                        ));
                    }
                    log_line(&format!("ISO volume label: '{applied}'"));
                    log_line(&t1(
                        ui_lang(),
                        "log_iso_analysed",
                        &format!(
                            "Windows={}, UEFI={}, BIOS={}, {} bytes",
                            info.is_windows,
                            info.is_uefi_bootable,
                            info.is_bios_bootable,
                            info.size_bytes
                        ),
                    ));
                    update_ui();
                    start_verify(hwnd, path);
                }
                Err(e) => {
                    let mut g = app_lock();
                    g.state.status = Status::Error(e.clone());
                    drop(g);
                    log_line(&format!("ISO analyse failed: {e}"));
                    update_ui();
                }
            }
            LRESULT(0)
        }
        WM_APP_VERIFY_AFTER_WRITE_START => {
            let mut g = app_lock();
            g.state.status = Status::VerifyingAfterWrite;
            drop(g);
            update_ui();
            LRESULT(0)
        }
        WM_APP_VERIFY_AFTER_WRITE_DONE => {
            let msg_box = unsafe { Box::from_raw(lparam.0 as *mut VerifyAfterWriteDoneMsg) };
            if msg_box.ok {
                log_line(t(ui_lang(), "log_verify_pass"));
            } else {
                log_line(t(ui_lang(), "log_verify_failed"));
            }
            LRESULT(0)
        }
        WM_APP_WRITE_DONE => {
            let msg_box = unsafe { Box::from_raw(lparam.0 as *mut WriteDoneMsg) };
            let mut g = app_lock();
            g.state.writing = false;
            // The ISO mount (Windows To Go) is released by the write
            // thread; drop the stale letter here too.
            g.mounted_iso_letter = None;
            match msg_box.result {
                Ok(()) => {
                    g.state.status = Status::Done;
                    g.state.percent = 100.0;
                    drop(g);
                    log_line(t(ui_lang(), "log_done"));
                    log_line("READY.");
                }
                Err(e) => {
                    let cancelled = g.cancel_flag.load(Ordering::SeqCst);
                    if cancelled {
                        g.state.status = Status::Cancelled;
                        drop(g);
                        log_line(&format!(
                            "{} — the disk is INCOMPLETE, do not use it as boot media.",
                            t(ui_lang(), "log_write_cancelled")
                        ));
                    } else {
                        g.state.status = Status::Error(e.clone());
                        drop(g);
                        log_line(&t1(ui_lang(), "log_write_failed", &e));
                    }
                }
            }
            // The write thread posted its done message and is exiting
            // — drop its finished handle.
            app_lock().workers.prune();
            update_ui();
            LRESULT(0)
        }
        WM_APP_LOG => {
            let msg_box = unsafe { Box::from_raw(lparam.0 as *mut LogMsg) };
            log_line(&msg_box.text);
            LRESULT(0)
        }
        WM_APP_DISKS => {
            // Disk enumeration finished on the worker thread — apply
            // the list on the UI thread.
            let disks = unsafe { *Box::from_raw(lparam.0 as *mut Vec<Disk>) };
            crate::startup::startup_log(&format!(
                "disk refresh finished: {} device(s)",
                disks.len()
            ));
            apply_disks(disks);
            LRESULT(0)
        }
        WM_APP_STARTUP_CHECKS => {
            // Runs after the main window is shown (posted from
            // WM_CREATE): the admin warning and the first-run update
            // policy dialog appear OVER the visible main window
            // instead of blocking it from ever appearing.
            if !is_elevated() {
                // Once per session: set the flag under the lock BEFORE
                // showing the modal box, so a second startup-check
                // post can never show it again in this process.
                let already_shown = {
                    let mut g = app_lock();
                    let shown = g.admin_warning_shown;
                    g.admin_warning_shown = true;
                    shown
                };
                if !already_shown {
                    let lang = ui_lang();
                    log_line(t(lang, "log_not_admin"));
                    warn_box(
                        hwnd,
                        "KalaBoot — Administrator required",
                        t(lang, "log_not_admin"),
                    );
                }
            }
            // Update + FIDO checks (Rufus `SetUpdateCheck` /
            // `SetFidoCheck`): first run asks the update policy,
            // then the FIDO check runs on its own thread.
            {
                let (theme, lang) = {
                    let g = app_lock();
                    (g.theme, Lang::from_code(&g.language))
                };
                let select_btn = unsafe { GetDlgItem(hwnd, ID_SELECT as i32) }.unwrap_or_default();
                let _ = crate::dialogs_ext::set_update_check(hwnd, select_btn, &theme, lang);
            }
            LRESULT(0)
        }
        crate::dialogs_ext::WM_APP_FIDO_READY => {
            let outcome = unsafe { take_fido_outcome(wparam) };
            if let Some(url) = outcome.fido_url {
                log_line(&format!("FIDO script available: {url}"));
                let mut g = app_lock();
                g.fido_url = Some(url);
            } else {
                log_line("FIDO check finished — no script URL found.");
            }
            log_line(&format!(
                "SBAT: {} lines, {} active, {} revoked",
                outcome.sbat_lines, outcome.sb_active_lines, outcome.sb_revoked_lines
            ));
            LRESULT(0)
        }
        crate::dialogs_ext::WM_APP_UPDATE_CHECKED => {
            let outcome = unsafe { take_update_outcome(wparam) };
            match *outcome {
                crate::dialogs_ext::UpdateCheckOutcome::UpToDate => {
                    log_line("Update check: KalaBoot is up to date.");
                }
                crate::dialogs_ext::UpdateCheckOutcome::NewerAvailable(ref v) => {
                    log_line(&format!(
                        "Update available: KalaBoot {v} — see kalaboot.org."
                    ));
                    warn_box(
                        hwnd,
                        "KalaBoot — Update available",
                        &format!("A newer KalaBoot version is available: {v}."),
                    );
                }
                crate::dialogs_ext::UpdateCheckOutcome::CheckFailed(ref e) => {
                    log_line(&format!("Update check failed: {e}"));
                }
            }
            LRESULT(0)
        }
        crate::dialogs_ext::WM_APP_BOOTCHECK => {
            let outcome = unsafe { take_boot_check_outcome(wparam) };
            // The worker posts the BootCheck code as LPARAM too
            // (see dialogs_ext::start_boot_check); it must agree
            // with the boxed outcome.
            let raw = crate::dialogs_ext::BootCheck::from_raw(lparam.0 as i32);
            if raw != outcome.result {
                log_line(&format!(
                    "BootCheck LPARAM/result mismatch: {raw:?} vs {:?}",
                    outcome.result
                ));
            }
            {
                let mut g = app_lock();
                g.boot_check_pending = false;
            }
            match outcome.result {
                BootCheck::Proceed => {
                    proceed_after_boot_check(hwnd, *outcome);
                }
                BootCheck::Cancel => {
                    log_line(t(ui_lang(), "bootcheck_cancelled"));
                }
                BootCheck::DownloadError => {
                    log_line(t(ui_lang(), "bootcheck_download_failed"));
                    update_ui();
                }
                BootCheck::GeneralError => {
                    log_line(t(ui_lang(), "bootcheck_general_error"));
                    update_ui();
                }
            }
            LRESULT(0)
        }
        crate::dialogs_ext::WM_APP_DOWNLOAD_PROGRESS => {
            let p = unsafe { take_download_progress(wparam) };
            let text = p.display_text();
            {
                let mut g = app_lock();
                g.state.percent = p.percent();
                g.state.bytes_per_sec = p.bytes_per_sec;
                g.state.eta_secs = p.eta_secs();
            }
            // Show the download in the main progress bar + status line
            // without changing Status (there is no Downloading variant
            // yet — state.rs work): mirrors the WM_APP_VERIFY_PROGRESS
            // handler, which also paints directly instead of calling
            // update_ui (update_ui would repaint the bar from Status
            // and erase the download progress).
            let (dark, track, border, hd_progress, hd_status) = {
                let g = app_lock();
                (
                    g.theme.dark,
                    g.theme.track,
                    g.theme.border,
                    g.handles.as_ref().map(|h| h.progress),
                    g.handles.as_ref().map(|h| h.status_line),
                )
            };
            if let (Some(hd_progress), Some(hd_status)) = (hd_progress, hd_status) {
                set_progress_view(p.percent() / 100.0, text.clone(), dark, track, border);
                set_text(hd_progress, &text);
                unsafe {
                    let _ = InvalidateRect(hd_progress, None, TRUE);
                }
                set_text(hd_status, &text);
            }
            let _ = crate::taskbar::win::set_progress_percent(
                hwnd,
                crate::dialogs_ext::TaskbarProgressState::Normal,
                p.percent() as u32,
            );
            LRESULT(0)
        }
        crate::dialogs_ext::WM_APP_DOWNLOAD_DONE => {
            let outcome = unsafe { take_download_outcome(wparam) };
            let tb_state = taskbar_state_for_download(&outcome);
            let _ = set_taskbar_state(hwnd, tb_state);
            match &*outcome {
                DownloadOutcome::Completed { bytes } => {
                    log_line(&format!("Download finished: {bytes} bytes."));
                }
                DownloadOutcome::Failed(e) => {
                    log_line(&format!("Download failed: {e}"));
                }
                DownloadOutcome::Cancelled => {
                    log_line("Download cancelled.");
                }
            }
            update_ui();
            LRESULT(0)
        }
        crate::dialogs_ext::WM_APP_FIDO_PROGRESS => {
            let p = unsafe { take_fido_progress(wparam) };
            let text = p.display_text();
            log_line(&text);
            if let Some(hd_status) = app_lock().handles.as_ref().map(|h| h.status_line) {
                set_text(hd_status, &text);
            }
            LRESULT(0)
        }
        crate::dialogs_ext::WM_APP_SPEED_TEST_PROGRESS => {
            let msg = unsafe { take_speed_test_progress(wparam) };
            let text = {
                let mut g = app_lock();
                g.speed_test.on_progress(msg.progress, msg.phase);
                speed_test_progress_text(&g.speed_test)
            };
            if let Some(hd_status) = app_lock().handles.as_ref().map(|h| h.status_line) {
                set_text(hd_status, &text);
            }
            LRESULT(0)
        }
        crate::dialogs_ext::WM_APP_SPEED_TEST_DONE => {
            let msg = unsafe { take_speed_test_done(wparam) };
            {
                let mut g = app_lock();
                g.speed_test_pending = false;
                if let Some(result) = &msg.result {
                    g.speed_test.finish(result.clone());
                } else if let Some(e) = &msg.error {
                    g.speed_test.fail(e.clone());
                }
            }
            let text = msg.display_text();
            log_line(&text);
            if let Some(hd_status) = app_lock().handles.as_ref().map(|h| h.status_line) {
                set_text(hd_status, &text);
            }
            if msg.is_success() {
                if let Some(follow_up) = app_lock().speed_test.recommended_follow_up() {
                    log_line(follow_up);
                }
            }
            update_ui();
            LRESULT(0)
        }
        WM_CLOSE => {
            // Graceful shutdown (P0): ask every worker to stop via
            // the cancel flag, then wait a bounded time for them to
            // finish. The old code refused to close at all while a
            // write was running; the new code cancels, waits up to
            // 5 s for the write (2 s otherwise), and then closes
            // anyway — a stuck disk thread must not hang the process
            // forever. Workers still running past the timeout are
            // detached; they only PostMessageW back, which fails
            // harmlessly once the window is gone.
            let writing = app_lock().state.writing;
            if writing {
                log_line(t(ui_lang(), "log_write_cancelled"));
            }
            if app_lock().workers.any_alive() {
                shutdown_workers(Duration::from_secs(if writing { 5 } else { 2 }));
            } else {
                app_lock().cancel_flag.store(true, Ordering::SeqCst);
            }
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            // Persist the window placement for the next launch
            // (KalaBoot setting; Rufus has no equivalent).
            save_current_placement(hwnd);
            {
                let g = app_lock();
                delete_font(g.font);
                delete_font(g.font_bold);
                delete_font(g.font_title);
                delete_font(g.font_subtitle);
                delete_font(g.font_symbol);
                delete_font(g.font_mono);
            }
            unsafe {
                let _ = KillTimer(hwnd, TIMER_ID);
            }
            // Best-effort final drain: join any worker that already
            // finished; anything still running is detached (its
            // cancel flag was set in WM_CLOSE).
            {
                let handles = app_lock().workers.take_all();
                let _ = join_workers_timeout(handles, Duration::from_millis(0));
            }
            // Release the dark-mode GDI objects (brushes/pens).
            darkmode_ext::destroy_dark_mode_gdi_objects();
            windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Cycle System → Black → White and re-apply the theme.
fn cycle_theme() {
    let next = {
        let mut g = app_lock();
        g.theme_mode = g.theme_mode.next();
        g.theme_mode
    };
    apply_theme();
    let label = next.label();
    log_line(&t1(ui_lang(), "log_theme_changed", label));
}

/// Mirror the main dialog for right-to-left locales (Rufus
/// `right_to_left_mode`): set `WS_EX_LAYOUTRTL` on the main window
/// and force a frame recalculation. Called from `WM_CREATE` after
/// locale detection and after a language change in Settings.
fn apply_rtl_layout(hwnd: HWND) {
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_LAYOUTRTL.0 as isize);
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
        );
    }
}

/// Re-resolve the theme from the mode + OS setting and repaint everything.
fn apply_theme() {
    let (mode, os_dark) = {
        let g = app_lock();
        (g.theme_mode, os_is_dark())
    };
    let theme = Theme::resolve(mode, os_dark);
    let mut g = app_lock();
    unsafe {
        let _ = DeleteObject(g.bg_brush);
        let _ = DeleteObject(g.field_brush);
        g.bg_brush = CreateSolidBrush(COLORREF(colorref(theme.bg)));
        g.field_brush = CreateSolidBrush(COLORREF(colorref(theme.field)));
    }
    g.theme = theme;
    let hwnd = g.hwnd;
    // Same live-percent view as update_ui: toggling the theme mid-hash
    // must not reset the bar to the static 0.0 for VerifyingIso.
    let (bar_fraction, bar_text) = progress_bar_view(&g.state.status, g.state.percent);
    set_progress_view(
        bar_fraction,
        bar_text,
        theme.dark,
        theme.track,
        theme.border,
    );
    drop(g);
    // Dark title bar + per-control dark theme (Rufus `InitDarkMode` /
    // `SetDarkTitleBar`, via `crate::dwm`).
    crate::dwm::win::apply_dark_mode(hwnd, theme.dark);
    unsafe {
        let _ = InvalidateRect(hwnd, None, TRUE);
    }
    update_ui();
}

// ---------------------------------------------------------------------------
// Window placement persistence (KalaBoot setting; Rufus has no
// equivalent — the registry read/write lives in `crate::uia`).
// ---------------------------------------------------------------------------

/// Restore the saved window placement from the registry, clamped to
/// the primary screen so a position saved on a removed monitor never
/// strands the window off-screen. Returns whether the window was
/// maximised when it was saved.
///
/// The saved rect can be stale — taller (or wider) than the current
/// layout, e.g. 753 px saved before the fit fix, or 580×1120 from the
/// old default. Its height is capped at the fitted layout height and
/// its width at WIN_W, so a stale save can never resurrect a window
/// taller than the work area. A rect that had to move or shrink is
/// re-centred in the work area instead of being left stuck at the
/// top (y=0); a saved position that still fits is kept as-is.
fn apply_saved_placement(hwnd: HWND) -> bool {
    let Some(p) = crate::uia::load_window_placement() else {
        return false;
    };
    let wa = crate::winutil::work_area();
    let wa_rect = crate::uia::Rect::new(wa.left, wa.top, wa.right - wa.left, wa.bottom - wa.top);
    let (outer_h, _) = fitted_layout(app_lock().danger_visible);
    let max_h_px = crate::winutil::sx(outer_h);
    let max_w_px = crate::winutil::sx(WIN_W);
    let mut rect = p.rect();
    let mut changed = false;
    if rect.height() > max_h_px {
        rect = crate::uia::Rect::new(rect.left, rect.top, rect.width(), max_h_px);
        changed = true;
    }
    if rect.width() > max_w_px {
        rect = crate::uia::Rect::new(rect.left, rect.top, max_w_px, rect.height());
        changed = true;
    }
    let clamped = crate::uia::clamp_to_screen(rect, wa_rect);
    if clamped.left != rect.left
        || clamped.top != rect.top
        || clamped.width() != rect.width()
        || clamped.height() != rect.height()
    {
        changed = true;
    }
    let (x, y, w, h) = if changed {
        let (cx, cy) =
            crate::uia::center_position(Some(wa_rect), 0, 0, clamped.width(), clamped.height());
        (cx, cy, clamped.width(), clamped.height())
    } else {
        (clamped.left, clamped.top, clamped.width(), clamped.height())
    };
    unsafe {
        let _ = SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
    p.maximized
}

/// Save the current window placement to the registry (best-effort;
/// failures are ignored, like any other settings write).
fn save_current_placement(hwnd: HWND) {
    unsafe {
        let mut wp = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        if GetWindowPlacement(hwnd, &mut wp).is_ok() {
            let placement = crate::uia::WindowPlacement {
                x: wp.rcNormalPosition.left,
                y: wp.rcNormalPosition.top,
                width: wp.rcNormalPosition.right - wp.rcNormalPosition.left,
                height: wp.rcNormalPosition.bottom - wp.rcNormalPosition.top,
                maximized: wp.showCmd == SW_SHOWMAXIMIZED.0 as u32,
            };
            let _ = crate::uia::save_window_placement(&placement);
        }
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

/// Application entry point: install the panic hook, start logging, build the main window and run the message loop; returns the process exit code.
pub fn run() -> i32 {
    // First thing: make every later failure visible. Without the
    // panic hook + log + message boxes, a startup failure kills this
    // `windows_subsystem` process silently (no console) and the user
    // sees nothing at all.
    crate::startup::install_panic_hook();
    crate::startup::startup_log("KalaBoot starting");
    unsafe {
        let _ = SetProcessDpiAwarenessContext(
            windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
    }
    let class_name = wide("KalaBootMain");
    let cls = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wndproc),
        hInstance: hinstance(),
        hCursor: unsafe { LoadCursorW(HINSTANCE::default(), IDC_ARROW).unwrap_or_default() },
        hIcon: unsafe { LoadIconW(HINSTANCE::default(), IDI_APPLICATION).unwrap_or_default() },
        lpszClassName: pcw(&class_name),
        ..Default::default()
    };
    // The old code ignored this result: if registration failed,
    // `CreateWindowExW` failed too and `run()` returned 1 silently.
    let atom = unsafe { RegisterClassExW(&cls) };
    if atom == 0 {
        let code = unsafe { GetLastError() }.0;
        let msg = format!(
            "KalaBoot could not register its window class (Win32 error {code}).\n\nDetails were written to kalaboot.log next to the exe."
        );
        crate::startup::startup_log(&msg);
        crate::startup::show_fatal(&msg);
        return 1;
    }
    crate::startup::startup_log("window class registered");
    // Common controls (COMBOBOX, progress bar, …) must be
    // initialised before any of them is created — Rufus does this
    // in `InitCommonControlsEx` too. Without it, control creation
    // on a real machine can misbehave.
    {
        use windows::Win32::UI::Controls::{
            InitCommonControlsEx, ICC_PROGRESS_CLASS, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
        };
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_PROGRESS_CLASS,
        };
        let ok = unsafe { InitCommonControlsEx(&icc) };
        crate::startup::startup_log(&format!("common controls initialised: {}", ok.as_bool()));
    }
    let title = wide("KalaBoot — Bootable USB Creator");
    crate::startup::startup_log("creating main window...");
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            pcw(&class_name),
            pcw(&title),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            // 96-DPI outer size, scaled to the real DPI (Rufus
            // `fScale`): ~950 px wide on the user's ~234% display.
            sx(WIN_W),
            sx(WIN_H),
            HWND::default(),
            HMENU::default(),
            hinstance(),
            None,
        )
    };
    let hwnd = match hwnd {
        Ok(h) if !h.is_invalid() => h,
        Ok(_) => {
            let msg = "KalaBoot could not create its main window (CreateWindowExW returned an invalid window).\n\nDetails were written to kalaboot.log next to the exe.";
            crate::startup::startup_log(msg);
            if !crate::startup::STARTUP_PANIC.load(std::sync::atomic::Ordering::SeqCst) {
                // No panic fired, so no message box has been shown yet.
                crate::startup::show_fatal(msg);
            }
            return 1;
        }
        Err(e) => {
            let msg = format!(
                "KalaBoot could not create its main window (Win32 error {}).\n\nDetails were written to kalaboot.log next to the exe.",
                e.code().0
            );
            crate::startup::startup_log(&msg);
            if !crate::startup::STARTUP_PANIC.load(std::sync::atomic::Ordering::SeqCst) {
                // A panic in WM_CREATE already showed a message box
                // via the panic hook; do not show a second one.
                crate::startup::show_fatal(&msg);
            }
            return 1;
        }
    };
    crate::startup::startup_log("main window created");
    // Restore the saved window placement (clamped to the primary
    // screen), then the Rufus startup sequence: taskbar list
    // (`CreateTaskbarList`, rufus.c:2210) + dark title bar.
    let maximized = apply_saved_placement(hwnd);
    let _ = crate::taskbar::win::init();
    let _ = crate::taskbar::win::set_progress(
        hwnd,
        crate::dialogs_ext::TaskbarProgressState::Normal,
        0,
        crate::taskbar::MAX_PROGRESS,
    );
    let dark = app_lock().theme.dark;
    crate::dwm::win::apply_dark_mode(hwnd, dark);
    unsafe {
        let _ = ShowWindow(
            hwnd,
            if maximized {
                SW_SHOWMAXIMIZED
            } else {
                SW_SHOWDEFAULT
            },
        );
        // Force a full repaint before the message loop: under Wine
        // the middle controls stayed black until the first modal
        // dialog was dismissed, because nothing had ever forced
        // their initial WM_PAINT through. (`UpdateWindow` is not
        // exposed by windows 0.58, so invalidate everything and let
        // the loop paint it on the first iteration.)
        let _ = InvalidateRect(hwnd, None, TRUE);
    }
    crate::startup::startup_log("main window shown — entering message loop");
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            // Without this, Tab never moves focus between controls in a
            // plain (non-dialog) Win32 window — the pre-fix bug.
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        msg.wParam.0 as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compile-time layout invariants: if a control moves and the
    // chain no longer adds up, the build fails here instead of the
    // footer sliding behind the taskbar at runtime. (Plain `assert!`
    // in a test would trip clippy's `assertions_on_constants` —
    // these are constant by design, so they live in a const block.)
    const _: () = {
        // Bottom chain: the gaps between log, status and footer, and
        // the footer to the window bottom (WIN_H is derived from
        // this chain, so these also pin the window height).
        assert!(STATUS_Y == LOG_Y + LOG_H + 2);
        assert!(FOOTER_Y == STATUS_Y + 14 + 2);
        // Collapsed (danger hidden) height, and both states fit a
        // 768 px screen's work area (~728 px).
        assert!(DANGER_SLOT == DANGER_H + 6);
        assert!(WIN_H - DANGER_SLOT == 666);
        assert!(WIN_H <= 720);
        assert!(WIN_H <= 728);
        assert!(WIN_H - DANGER_SLOT <= 728);
        // Header text must not touch: the title rect ends where the
        // subtitle rect starts, and the subtitle ends above the
        // header separator (the old −24 px title's glyphs sat on
        // the subtitle and the subtitle sat on the separator).
        assert!(TITLE_Y + TITLE_H <= SUBTITLE_Y);
        assert!(SUBTITLE_Y + SUBTITLE_H < HEADER_SEP_Y);
        assert!(HEADER_SEP_Y == 44);
    };

    /// The work-area shrink only ever takes from the log, never more
    /// than the log can give, and never on a tall enough screen.
    #[test]
    fn shrink_for_only_takes_from_the_log() {
        assert_eq!(shrink_for(716, 728), 0);
        assert_eq!(shrink_for(716, 714), 2);
        assert_eq!(shrink_for(716, 712), 4);
        assert_eq!(shrink_for(716, 700), LOG_H - LOG_MIN_H);
        assert_eq!(shrink_for(666, 728), 0);
    }
}
