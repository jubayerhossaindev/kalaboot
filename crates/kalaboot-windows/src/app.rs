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
    require_elevation_for_disk,
    speed::{GuiSpeedTestSpec, SpeedTestConfig, SpeedTestUiState},
    verify_after_write, write_dd, write_iso_mode, ChecksumSet, Disk, IsoFileSystem, IsoInfo,
    IsoModeOptions, Progress, WueOptions as CoreWueOptions,
};
use windows::Win32::Foundation::{
    GetLastError, BOOL, COLORREF, FALSE, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, TRUE,
    WPARAM,
};
use windows::Win32::Globalization::GetUserDefaultLCID;
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, Ellipse,
    EndPaint, FillRect, GetStockObject, GetTextExtentPoint32W, IntersectClipRect, InvalidateRect,
    LineTo, MapWindowPoints, MoveToEx, Polygon, RestoreDC, SaveDC, SelectObject, SetBkMode,
    SetTextColor, DT_CENTER, DT_SINGLELINE, DT_VCENTER, HBRUSH, HDC, HFONT, HOLLOW_BRUSH,
    PAINTSTRUCT, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::Controls::{BCN_DROPDOWN, NMHDR};
use windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, IsWindowEnabled, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_H,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetDlgItem,
    GetMessageW, GetWindowLongPtrW, GetWindowPlacement, GetWindowRect, IsDialogMessageW, KillTimer,
    LoadCursorW, LoadIconW, PostMessageW, RegisterClassExW, SendMessageW, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, BS_AUTOCHECKBOX, BS_FLAT,
    BS_OWNERDRAW, BS_PUSHBUTTON, CBS_DROPDOWNLIST, CB_RESETCONTENT, CS_HREDRAW, CS_VREDRAW,
    CW_USEDEFAULT, ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_LEFT, ES_MULTILINE, ES_READONLY, GWL_EXSTYLE,
    HMENU, IDC_ARROW, IDI_APPLICATION, MSG, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOW, SW_SHOWDEFAULT, SW_SHOWMAXIMIZED, WINDOWPLACEMENT,
    WINDOW_EX_STYLE, WM_APP, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_CTLCOLORBTN, WM_CTLCOLOREDIT,
    WM_CTLCOLORLISTBOX, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DPICHANGED, WM_DRAWITEM, WM_ERASEBKGND,
    WM_MOUSEMOVE, WM_NOTIFY, WM_PAINT, WM_SETFONT, WM_SYSKEYDOWN, WM_TIMER, WNDCLASSEXW,
    WS_CAPTION, WS_CHILD, WS_CLIPSIBLINGS, WS_DISABLED, WS_EX_LAYOUTRTL, WS_MAXIMIZEBOX,
    WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_VISIBLE,
};

use crate::darkmode_ext;
use crate::dialogs::{
    show_checksum, show_log, show_new_version, show_settings, show_warning, show_wue, warn_box,
};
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
    format_eta, format_size_gb, join_workers_timeout, progress_bar_view_lang, status_line_lang,
    verify_line_for_state, AppState, Checksums, ClusterSize, DiskView, FileSystem, PartitionScheme,
    Status, StatusLineInput, TargetSystem, UiChanges, UiSnapshot, WorkerKind, WorkerRegistry,
    WriteMode,
};
use crate::subclass::{
    def_subclass_proc as DefSubclassProc, set_window_subclass as SetWindowSubclass,
};
use crate::theme::{
    colorref, progress_paint, ProgressState, Theme, ThemeMode, KB_DISABLED, KB_GREEN,
    KB_GREEN_PRESSED, KB_ON_GREEN, KB_TEXT_BLACK, KB_TEXT_WHITE, VERSION,
};
use crate::uia::{self, UiaControlKind};
use crate::winutil::{
    checkbox_checked, combo_add, combo_get, combo_set, ctl, current_dpi, delete_font, dpi_scale,
    draw_modern_button, draw_modern_progress, get_text, handle_dpi_changed, hinstance, make_font,
    make_font_mono, make_font_symbol, pcw, set_checkbox, set_text, sx, sxw, wide,
    ControlVisualState, ST_BORDER, ST_LEFT, ST_RIGHT, ST_TABSTOP, ST_VSCROLL,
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
const ID_SECTION_STATUS: u32 = 135;
const ID_HASH_BTN: u32 = 136;
/// "?" help button next to Target system (Figma spec (357, 218, 14,
/// 14); S10): explains UEFI / BIOS / CSM. It floats over the right
/// end of the target combo, like Rufus's help button.
const ID_TARGET_HELP: u32 = 137;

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
// `WM_MOUSELEAVE` (0x02A3) — the `windows` crate does not expose it
// as a named constant here, so the hover subclass defines it raw
// like the other raw codes in this file (`EN_CHANGE` above).
const WM_MOUSELEAVE: u32 = 0x02A3;
/// Combo-box messages used by the change-only helpers in `update_ui`
/// (V-01): read the item count / one item's text without rebuilding.
const CB_GETCOUNT: u32 = 0x0146;
const CB_GETLBTEXT: u32 = 0x0148;
/// Subclass id for the START/CANCEL hover-tracking proc (`'HO'`).
/// UIA uses `0x5549` (`'UI'`), so this cannot collide with it.
const HOVER_SUBCLASS_ID: usize = 0x484F;

const TIMER_ID: usize = 1;
// Main window (outer) size — Rufus `IDD_DIALOG` 232×326 DLU, dialog
// font Segoe UI Symbol 9pt (base unit X=7, Y=15 @96 DPI: px =
// DLU_x × 7/4, py = DLU_y × 15/8), so the Rufus client is 406×611 px
// @100%. KalaBoot adds its own 44 px crow header above the Rufus
// body, three 18 px section headers inside it ("Drive Properties" /
// "Format Options" / "Status" — the Status header is new in the
// UI/UX redesign, video D-06), and the icon row + log + status +
// footer below the buttons, so the client is 406×680 px @100%
// (406×632 with the 48 px danger slot hidden);
// `layout_dynamic` collapses the danger slot back to 632 (outer 671).
//
// The window MUST fit the work area, not the screen: on a 1366×768
// display the taskbar leaves ~728 px usable, and the old 753 px
// window slid its footer behind the taskbar (see
// docs/ui-size-fit-report.md). The fit is bought with tighter
// section headers (23→18 px), a one-line log (28→18 px), a smaller
// progress→START gap (23→4 px), a 44 px danger panel (was 48) and a
// 2 px bottom margin (was 6) — no control is dropped and no label
// is clipped. `fitted_layout` shrinks the log further (down to
// LOG_MIN_H) when the work area is shorter still.
//
// Bengali line height (audit P1-5): Nirmala UI 12 px needs ~18 px
// and 14 px needs ~21 px, so field labels are 17 px tall and the
// subtitle 18 px; the 12 px glyphs are top-aligned in their statics,
// so a label rect that ends exactly where its field starts still
// leaves ~3 px of visible gap.
const WIN_W: i32 = 422;
/// Non-client height (title bar + borders) in 96-DPI px, from the
/// measured 753−714 on the old layout: client = outer − 39.
const NONCLIENT_H: i32 = 39;
/// Bottom margin below the footer, in the client (was 6 px, then 4).
const BOTTOM_MARGIN: i32 = 2;
/// Section-header row height (was 23 px, then 20 — the 12 px bold
/// label fits in 18 px with room, even in Bengali).
const SECTION_H: i32 = 18;
/// Danger panel height (was 48 px — its two lines of 12 px bold fit
/// in 44 px).
const DANGER_H: i32 = 44;
/// Log height (was 28 px — one Consolas line + border fits in 18 px).
const LOG_H: i32 = 18;
/// Smallest usable log height, for the work-area shrink.
const LOG_MIN_H: i32 = 14;
/// The danger slot `layout_dynamic` collapses when the panel is
/// hidden: panel height + the gap between it and the progress bar.
const DANGER_SLOT: i32 = DANGER_H + 4;
/// Header separator line (WM_PAINT), and the header height.
const HEADER_SEP_Y: i32 = 44;
/// Full-layout Y positions (96-DPI px, client) of the controls —
/// the single source of truth, used by both `create_controls` and
/// `layout_dynamic` so they can never drift apart. The bottom half
/// also takes `shift` (−DANGER_SLOT when the danger panel is
/// hidden); the log shrink is subtracted from the status line and
/// footer as well (see `fitted_layout`).
///
/// Figma step 1 (`docs/ui-reference/spec.json`) is the target for
/// the collapsed, no-ISO, format-closed state: section headers at
/// 66 / 293 / 471, Device 117, Boot 165, Partition/Target 214,
/// adv-drive 246, Volume 344, FS/Cluster 391, adv-format 424,
/// progress 506, START/CLOSE + icons 539, footer band 591. The app
/// cannot hit every Figma y exactly: its client is 15 px taller
/// than Figma's 617 px frame (it carries a status line + a version
/// footer where Figma has one footer band), and the window height
/// is fixed at 719/671 — so the collapsed footer lands at 616
/// (+25) and the status line at 590 (≈ Figma's footer, +1).
/// Two rows exist only when something is open, and shift everything
/// below them (see `IMAGE_SLOT` / `FMT_SLOT`): the Image option row
/// (Windows ISO only, S1) and the three advanced-format rows (S2).
const SECTION_DRIVE_Y: i32 = 66;
const DEVICE_LABEL_Y: i32 = 97;
const DEVICE_Y: i32 = 117;
const BOOT_LABEL_Y: i32 = 145;
const BOOT_Y: i32 = 165;
/// Image option row — only placed (and shown) when a Windows ISO is
/// chosen (S1); otherwise hidden and the partition row moves up by
/// `IMAGE_SLOT`. Label 17 + gap 3 + combo 24 + gap 5.
const IMAGE_LABEL_Y: i32 = 194;
const IMAGE_Y: i32 = 214;
const PART_LABEL_Y: i32 = 194;
const PART_Y: i32 = 214;
const ADV_DRIVE_Y: i32 = 246;
const ADV_INFO_Y: i32 = 271;
const SECTION_FORMAT_Y: i32 = 293;
const VOL_LABEL_Y: i32 = 324;
const VOL_Y: i32 = 344;
const FS_LABEL_Y: i32 = 371;
const FS_Y: i32 = 391;
const ADV_FORMAT_Y: i32 = 424;
/// Advanced-format rows — only placed (and shown) when the section
/// is open (S2, default closed). Expander ends 448, first row at
/// 452; the Status header then sits at `BAD_Y + 19 + 6`.
const QUICK_Y: i32 = 452;
const EXTENDED_Y: i32 = 471;
const BAD_Y: i32 = 490;
const SECTION_STATUS_Y: i32 = 471;
const VERIFY_Y: i32 = 491;
const DANGER_Y: i32 = 511;
/// Progress 558: collapsed 510 vs Figma 506 (+4 — the danger panel
/// + verify line above it leave no room for 506 without a 1 px
///   section gap, so the danger→progress gap is 3 px, not 4).
const PROGRESS_Y: i32 = 558;
/// START/icons 586: collapsed 538 vs Figma START 539 (−1) and icons
/// 542 (−4). Progress is 24 px (Figma 25) and START/CLOSE 25 px
/// (Figma 25) — the old 17/19 px sizes were Rufus parity, Figma wins.
const START_Y: i32 = 586;
/// Icon row shares the START/CLOSE row (Figma: icons and buttons on
/// one row at 539 collapsed), it is not a row below them.
const ICON_ROW_Y: i32 = 586;
/// Inline one-line log pane (S7/D-14): hidden — Figma step 1 has no
/// inline log (the log lives in its own dialog, step 11) and the
/// empty bordered box it left under the icon row was the single
/// most visible Figma gap. The control is still created (its rect
/// is kept in the chain so a future re-show is sane) and `log_line`
/// still writes to it; the Log dialog reads `log_lines`.
const LOG_Y: i32 = 620;
const STATUS_Y: i32 = 640;
const FOOTER_Y: i32 = 664;
/// Height the Image option row adds when a Windows ISO is chosen:
/// the partition row moves from 194 to 243 (image label 194, image
/// combo 214–238, partition label 243). Everything from the
/// partition row down shifts by this, and the window grows by it.
const IMAGE_SLOT: i32 = 49;
/// Height the three advanced-format rows add when open: the Status
/// header moves from 471 to `BAD_Y + 19 + 6` (515). Everything from
/// the Status header down shifts by this, and the window grows by
/// it. Combined with `IMAGE_SLOT` the window can reach 719 + 49 +
/// 44 = 812 px on a 768 px screen — past the ~728 px work area, so
/// the footer hides until the user closes an expander or drags the
/// window up (same overflow the old code already accepted on short
/// screens; see `fitted_layout`).
const FMT_SLOT: i32 = 44;
/// Header text rects — title −22 px (was −24: the −24 font's line box
/// overflowed its 26 px static, so the title glyphs sat on the
/// subtitle). The title starts at y=0 and the subtitle at y=24 with
/// an 18 px rect, so the subtitle's Bengali descenders fit and it
/// still ends 2 px above the separator (measured on the user
/// screenshot, docs/ui-size-fit-report.md).
const TITLE_Y: i32 = 0;
const TITLE_H: i32 = 24;
const SUBTITLE_Y: i32 = 24;
const SUBTITLE_H: i32 = 18;
/// Main window (outer) height, derived from the bottom chain so the
/// two can never drift apart: footer + bottom margin + non-client
/// chrome. Evaluates to 719 px — the fit target for a 768 px screen.
const WIN_H: i32 = FOOTER_Y + 14 + BOTTOM_MARGIN + NONCLIENT_H;

// ---------------------------------------------------------------------------
// Shared state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Handles {
    device: HWND,
    boot: HWND,
    /// `#` checksum button in the boot row (video D-07).
    hash_btn: HWND,
    image_option: HWND,
    partition: HWND,
    target: HWND,
    /// "?" help button floating over the right end of the target
    /// combo (S10, Figma spec (357, 218, 14, 14)).
    target_help: HWND,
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
    /// Section headers — needed by `layout_dynamic` (full relayout
    /// on DPI change) and by `WM_CTLCOLORSTATIC` (transparent
    /// background so the WM_PAINT divider shows through, P1-4).
    section_drive: HWND,
    section_format: HWND,
    section_status: HWND,
    /// Field labels — no control ids of their own, so they are kept
    /// here for the full relayout on DPI change.
    device_label: HWND,
    boot_label: HWND,
    image_label: HWND,
    partition_label: HWND,
    target_label: HWND,
    volume_label_label: HWND,
    fs_label: HWND,
    cluster_label: HWND,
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
    /// Extra hashes (SHA-512) — Rufus `IDD_HASH` / MSG_312: off by
    /// default, enabled with <Alt>-<H> in the main window. The core
    /// always computes SHA-512 once an ISO is verified, but the
    /// Checksum dialog only shows the value while this is set —
    /// otherwise its SHA-512 box shows the "Use <Alt>-<H> …" hint
    /// (`checksum_sha512_hint`). Session-only, not persisted.
    extra_hashes: bool,
    danger_visible: bool,
    adv_drive_open: bool,
    /// Advanced format options start COLLAPSED (S2, Figma step 1):
    /// the three checkboxes only appear from the "Show advanced
    /// format options" button. (Was `true` — the old build opened
    /// with Quick format / extended label / bad blocks visible.)
    adv_format_open: bool,
    /// "No new version" note (D-18): set when an update check comes
    /// back up-to-date, shown in the status line (not just the log)
    /// until the user picks an ISO, refreshes devices, starts a
    /// write, or 120 s pass. Empty = no note.
    update_note: String,
    /// `started`-relative seconds when `update_note` was set (for
    /// the 120 s expiry — the note must not hide the device count
    /// forever).
    update_note_elapsed: u64,
    /// Hover state for the owner-drawn START/CANCEL buttons
    /// (interaction V-13): set by the hover subclass proc
    /// (`hover_subclass_proc`), read by `WM_DRAWITEM`.
    hover_start: bool,
    hover_cancel: bool,
    /// Last UI snapshot for the change-only `update_ui()` (V-01):
    /// `None` until the first paint, then the snapshot the previous
    /// call stored (see `UiSnapshot::diff` in `state.rs`).
    last_ui_snapshot: Option<UiSnapshot>,
    /// FIDO download in progress (there is no `Status::Downloading`
    /// variant — `state.rs` work): while set, `update_ui()` paints
    /// the bar / status line from these stored values instead of
    /// from `Status`, so the 1 s timer tick can no longer clobber
    /// the download progress back to READY (V-02).
    downloading: bool,
    download_fraction: f32,
    download_text: String,
    /// Which label the bottom-right button currently paints
    /// (`false` = CLOSE, `true` = CANCEL): `update_ui()` invalidates
    /// the button only when this flips, so the label follows
    /// `AppState::close_cancel_key()` (V-06).
    cancel_label_is_cancel: bool,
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
        // High contrast wins over the OS dark/light setting: the
        // user asked Windows for their own system palette, so the
        // app honours it from the first paint (C1 `high_contrast_theme`).
        let theme = if darkmode_ext::is_high_contrast() {
            darkmode_ext::high_contrast_theme()
        } else {
            Theme::resolve(ThemeMode::System, os_dark)
        };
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
            extra_hashes: false,
            danger_visible: false,
            adv_drive_open: false,
            adv_format_open: false,
            update_note: String::new(),
            update_note_elapsed: 0,
            hover_start: false,
            hover_cancel: false,
            last_ui_snapshot: None,
            downloading: false,
            download_fraction: 0.0,
            download_text: String::new(),
            cancel_label_is_cancel: false,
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
    /// Border colour, taken from the resolved theme (`Theme::border`),
    /// or `KB_DANGER` for the error state (see [`progress_paint`]).
    border: u32,
    /// Fill colour (`KB_GREEN`, or `KB_DANGER` for the error state) —
    /// resolved by [`progress_paint`], never hard-coded in the paint code.
    fill: u32,
}
static PROGRESS_VIEW: LazyLock<Mutex<ProgressView>> = LazyLock::new(|| {
    Mutex::new(ProgressView {
        // Idle READY is an EMPTY bar (0%), not a full green one:
        // a full green bar before anything ran is a false success
        // signal (Rufus idle shows an empty track, video f_009).
        fraction: 0.0,
        text: "READY".to_string(),
        dark: true,
        track: 0x00_00_00,
        border: 0x6E_6E_73,
        fill: KB_GREEN,
    })
});

fn set_progress_view(fraction: f32, text: String, dark: bool, track: u32, border: u32, fill: u32) {
    if let Ok(mut v) = PROGRESS_VIEW.lock() {
        v.fraction = fraction.clamp(0.0, 1.0);
        v.text = text;
        v.dark = dark;
        v.track = track;
        v.border = border;
        v.fill = fill;
    }
}

// ---------------------------------------------------------------------------
// Change-only helpers (interaction V-01) + small label normalisers
// ---------------------------------------------------------------------------

/// `SetWindowTextW` only when the text actually differs: an
/// unconditional write on the volume edit throws the caret back to
/// the start while the user types, and on a static it is a redundant
/// paint. The comparison is the guarantee — callers may compute the
/// text every tick and still write only on change.
fn set_text_if_changed(hwnd: HWND, text: &str) {
    if get_text(hwnd) != text {
        set_text(hwnd, text);
    }
}

/// `EnableWindow` only when the state actually differs (V-01/V-05):
/// a redundant enable call is cheap, but a state change is the only
/// thing that must repaint — and the check documents the intent.
fn set_enabled(hwnd: HWND, enable: bool) {
    unsafe {
        if IsWindowEnabled(hwnd).as_bool() != enable {
            let _ = EnableWindow(hwnd, BOOL::from(enable));
        }
    }
}

/// Item count of a combo box (`CB_GETCOUNT`).
fn combo_count(hwnd: HWND) -> i32 {
    unsafe { SendMessageW(hwnd, CB_GETCOUNT, WPARAM(0), LPARAM(0)).0 as i32 }
}

/// Section-header label with its Figma number badge (S3): "① Drive
/// Properties" / "② Format Options" / "③ Status". The circled digits
/// (U+2460…) are not in Segoe UI itself — Win32 font linking falls
/// back to Segoe UI Symbol, which carries them; the same mechanism
/// already renders the ⓘ / ⚙ icon glyphs (U+24D8, same enclosed
/// block), so a missing-glyph box is not expected. Bengali headers
/// fall back to Nirmala UI for the text and Segoe UI Symbol for the
/// badge. Single source of truth — `create_controls` and the
/// `WM_PAINT` divider measurement must use the same string, or the
/// divider would start under the badge instead of after the text.
fn section_header_label(lang: Lang, key: &str, badge: char) -> String {
    format!("{badge} {}", t(lang, key))
}

/// Text of combo-box item `index`, or an empty string. Labels are
/// short (the longest is the ISO file name, ~200 chars), so a fixed
/// 512-char buffer is plenty — no length query needed.
fn combo_item_text(hwnd: HWND, index: i32) -> String {
    unsafe {
        let mut buf = vec![0u16; 512];
        let got = SendMessageW(
            hwnd,
            CB_GETLBTEXT,
            WPARAM(index as usize),
            LPARAM(buf.as_mut_ptr() as isize),
        )
        .0 as i32;
        if got <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..(got as usize).min(buf.len())])
    }
}

/// `true` when the combo's items are exactly `items`, in order.
fn combo_items_match(hwnd: HWND, items: &[&str]) -> bool {
    if combo_count(hwnd) as usize != items.len() {
        return false;
    }
    items
        .iter()
        .enumerate()
        .all(|(i, want)| combo_item_text(hwnd, i as i32) == *want)
}

/// Rebuild a combo's items only when they actually differ (V-01):
/// `CB_RESETCONTENT` closes an open dropdown, so rebuilding every
/// timer tick is what made the dropdown snap shut mid-use. The
/// selection is set only when it differs, for the same reason.
fn rebuild_combo_if_changed(hwnd: HWND, items: &[&str], sel: i32) {
    if !combo_items_match(hwnd, items) {
        unsafe {
            SendMessageW(hwnd, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        }
        for item in items {
            combo_add(hwnd, item);
        }
    }
    if combo_get(hwnd) != sel {
        combo_set(hwnd, sel);
    }
}

/// Add `items` to an empty combo (the no-device restore: the items
/// were cleared while no device was present, and must come back when
/// one appears — video D-04). Returns `true` when items were added,
/// so the caller knows the selection must be re-synced.
fn ensure_combo_items(hwnd: HWND, items: &[&str]) -> bool {
    if combo_count(hwnd) == 0 {
        for item in items {
            combo_add(hwnd, item);
        }
        true
    } else {
        false
    }
}

/// Force an advanced-toggle chevron to the state it describes
/// (video D-12): closed → `⌄` (opens downward), open → `⌃`.
/// The i18n strings for the drive toggle are swapped at the source
/// ("show" carries `⌃`, "hide" carries `⌄` — the format toggle is
/// already right), so the chevron is normalised here, at the paint
/// site, instead of trusting the string. Idempotent: applying it
/// twice yields the same label. (The i18n table itself is C4-owned
/// and should be fixed there too.)
fn adv_toggle_label(raw: &str, open: bool) -> String {
    let want = if open { '⌃' } else { '⌄' };
    let mut chars = raw.chars();
    match chars.next() {
        Some(c) if c == '⌃' || c == '⌄' => {
            let mut out = String::with_capacity(raw.len());
            out.push(want);
            out.push_str(chars.as_str());
            out
        }
        _ => raw.to_string(),
    }
}

/// Strip the "Bad blocks: " / "খারাপ ব্লক: " prefix from a bad-passes
/// item (video D-13): the checkbox already says it, so the combo
/// reads "1 pass" / "2 passes" / "4 passes" instead of repeating it.
fn short_pass_label(raw: &str) -> String {
    raw.strip_prefix("Bad blocks: ")
        .or_else(|| raw.strip_prefix("খারাপ ব্লক: "))
        .unwrap_or(raw)
        .to_string()
}

/// Map the app `Status` to the paint state C1's `progress_paint`
/// resolves (`theme::ProgressState`): idle READY is empty, a
/// finished hash / write is full green, a failure is full red
/// (video D-05 / D-19, audit V-04 / V-05).
fn progress_state_for(status: &Status, percent: f32) -> ProgressState {
    match status {
        Status::Ready => ProgressState::Idle,
        Status::VerifyingIso | Status::Writing { .. } | Status::VerifyingAfterWrite => {
            ProgressState::Fraction((percent / 100.0).clamp(0.0, 1.0))
        }
        Status::Verified | Status::Done => ProgressState::Complete,
        Status::VerifyFailed(_) | Status::Error(_) | Status::Cancelled => ProgressState::Error,
    }
}

/// Register the resolved theme with the dark-mode subclass, so its
/// `WM_CTLCOLOR*` pass-through answers with the KalaBoot palette
/// instead of the Rufus one (C1 contract). Must run AFTER
/// `apply_dark_mode`, which registers `Theme::black()`/`white()` on
/// its own — under high contrast that registration is wrong (the
/// high-contrast theme is neither), so the exact resolved theme is
/// re-registered here.
fn register_theme() {
    darkmode_ext::set_kb_theme(app_lock().theme);
}

/// Open the Checksum dialog for the current ISO (the `#` button and
/// the info button share this — video D-07). SHA-512 is only passed
/// through while `extra_hashes` is set (<Alt>-<H> in the main
/// window); otherwise an empty SHA-512 makes the dialog show the
/// "Use <Alt>-<H> …" hint instead of a value (Rufus `IDD_HASH`).
fn show_checksums_for_current_iso(hwnd: HWND) {
    let (theme, sums) = {
        let g = app_lock();
        let sums = g.state.iso_checksums.as_ref().map(|c| ChecksumSet {
            md5: c.md5.clone(),
            sha1: c.sha1.clone(),
            sha256: c.sha256.clone(),
            sha512: if g.extra_hashes {
                c.sha512.clone()
            } else {
                String::new()
            },
        });
        (g.theme, sums)
    };
    show_checksum(hwnd, theme, ui_lang(), sums.as_ref());
}

/// Install the hover-tracking subclass on START/CANCEL (V-13).
/// Uses `crate::subclass` (runtime-resolved comctl32 v6, classic
/// fallback) — never the windows-crate `SetWindowSubclass` directly:
/// a static import of it is what made the loader abort with
/// "Entry Point Not Found / GetWindowSubclass" on the user's PC.
fn install_hover_subclass(start: HWND, cancel: HWND) {
    unsafe {
        let _ = SetWindowSubclass(
            start,
            Some(hover_subclass_proc),
            HOVER_SUBCLASS_ID,
            ID_START as usize,
        );
        let _ = SetWindowSubclass(
            cancel,
            Some(hover_subclass_proc),
            HOVER_SUBCLASS_ID,
            ID_CANCEL as usize,
        );
    }
}

/// Hover-tracking subclass proc for START/CANCEL: `WM_MOUSEMOVE`
/// sets the hover flag and arms `TrackMouseEvent` for `WM_MOUSELEAVE`,
/// which clears it again. The button is invalidated on each flip so
/// `WM_DRAWITEM` repaints with the hover border (`draw_modern_button`
/// shows the focus colour as the border while hovered). Everything
/// else forwards to `DefSubclassProc`; the `App` lock is never held
/// across that call. `dw_ref_data` is the button id (`ID_START` /
/// `ID_CANCEL`).
unsafe extern "system" fn hover_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid_subclass: usize,
    dw_ref_data: usize,
) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            let id = dw_ref_data as u32;
            let already_hovering = {
                let g = app_lock();
                if id == ID_START {
                    g.hover_start
                } else {
                    g.hover_cancel
                }
            };
            if !already_hovering {
                {
                    let mut g = app_lock();
                    if id == ID_START {
                        g.hover_start = true;
                    } else {
                        g.hover_cancel = true;
                    }
                }
                unsafe {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    let _ = InvalidateRect(hwnd, None, TRUE);
                }
            }
            DefSubclassProc(hwnd, msg, wparam, lparam)
        }
        WM_MOUSELEAVE => {
            let id = dw_ref_data as u32;
            {
                let mut g = app_lock();
                if id == ID_START {
                    g.hover_start = false;
                } else {
                    g.hover_cancel = false;
                }
            }
            unsafe {
                let _ = InvalidateRect(hwnd, None, TRUE);
            }
            DefSubclassProc(hwnd, msg, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, msg, wparam, lparam),
    }
}

/// Rebuild all six fonts at the current DPI and re-apply them to
/// every control (`WM_DPICHANGED` handler). New fonts are created
/// first and the old ones deleted last, so no control is ever left
/// font-less; no Win32 call runs while the `App` lock is held (see
/// the WM_CREATE deadlock note in `create_controls`).
fn rebuild_fonts(hwnd: HWND) {
    let new_fonts = (
        make_font(false, -12),
        make_font(true, -12),
        make_font(true, -22),
        make_font(false, -14),
        make_font_symbol(false, -12),
        make_font_mono(false, -12),
    );
    let (old_fonts, mut targets) = {
        let mut g = app_lock();
        let old = (
            g.font,
            g.font_bold,
            g.font_title,
            g.font_subtitle,
            g.font_symbol,
            g.font_mono,
        );
        g.font = new_fonts.0;
        g.font_bold = new_fonts.1;
        g.font_title = new_fonts.2;
        g.font_subtitle = new_fonts.3;
        g.font_symbol = new_fonts.4;
        g.font_mono = new_fonts.5;
        let Some(hd) = g.handles.as_ref() else {
            return;
        };
        // (control, font) — every control `create_controls` built,
        // with the same font it was created with.
        let font = new_fonts.0;
        let font_bold = new_fonts.1;
        let font_mono = new_fonts.5;
        let targets: Vec<(HWND, HFONT)> = vec![
            (hd.device_label, font),
            (hd.boot_label, font),
            (hd.image_label, font),
            (hd.partition_label, font),
            (hd.target_label, font),
            (hd.volume_label_label, font),
            (hd.fs_label, font),
            (hd.cluster_label, font),
            (hd.device, font),
            (hd.boot, font),
            (hd.hash_btn, font),
            (hd.image_option, font),
            (hd.partition, font),
            (hd.target, font),
            (hd.target_help, font),
            (hd.adv_drive, font),
            (hd.adv_drive_info, font),
            (hd.volume_label, font),
            (hd.file_system, font),
            (hd.cluster, font),
            (hd.adv_format, font),
            (hd.quick_format, font),
            (hd.extended_label, font),
            (hd.bad_blocks, font),
            (hd.bad_passes, font),
            (hd.verify, font),
            (hd.danger, font_bold),
            (hd.section_drive, font_bold),
            (hd.section_format, font_bold),
            (hd.section_status, font_bold),
            (hd.start, font_bold),
            (hd.cancel, font_bold),
            (hd.log, font_mono),
            (hd.status_line, font),
            (hd.footer, font),
        ];
        (old, targets)
    };
    // Controls looked up by id (title / subtitle / version / SELECT /
    // icon row) — `GetDlgItem` needs no lock.
    let font = new_fonts.0;
    let font_bold = new_fonts.1;
    let font_title = new_fonts.2;
    let font_subtitle = new_fonts.3;
    let font_symbol = new_fonts.4;
    for (id, f) in [
        (ID_TITLE, font_title),
        (ID_SUBTITLE, font_subtitle),
        (ID_VERSION, font),
        (ID_SELECT, font_bold),
        (ID_THEME_BTN, font_symbol),
        (ID_INFO_BTN, font_symbol),
        (ID_SETTINGS_BTN, font_symbol),
        (ID_REFRESH_BTN, font_symbol),
        (ID_SAVE_LOG_BTN, font_symbol),
        (ID_SPEED_TEST, font),
    ] {
        if let Ok(ctl_hwnd) = unsafe { GetDlgItem(hwnd, id as i32) } {
            targets.push((ctl_hwnd, f));
        }
    }
    for (ctl_hwnd, f) in targets {
        unsafe {
            let _ = SendMessageW(ctl_hwnd, WM_SETFONT, WPARAM(f.0 as usize), LPARAM(1));
        }
    }
    delete_font(old_fonts.0);
    delete_font(old_fonts.1);
    delete_font(old_fonts.2);
    delete_font(old_fonts.3);
    delete_font(old_fonts.4);
    delete_font(old_fonts.5);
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
    // D-18: a changed device list replaces the update note.
    g.update_note.clear();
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
    // D-18: a write replaces the update note.
    app_lock().update_note.clear();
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
/// work area. `desired` already includes every shift the caller
/// computed (danger slot, image row, open format rows — see
/// `layout_dynamic`). On the user's 1366×768 screen the work area
/// is ~728 px and the base layout (719 px) needs no shrink; on a
/// shorter work area the log gives up to LOG_H − LOG_MIN_H px
/// before the window itself would have to clip — and with the image
/// row + open format rows the desired height can pass the work area
/// outright (719 + 49 + 44 = 812 px), in which case the window
/// extends below the screen until the user closes an expander (the
/// title bar stays visible, so it can still be dragged up).
fn fitted_layout(desired: i32) -> (i32, i32) {
    let wa = crate::winutil::work_area();
    let avail = ((wa.bottom - wa.top) as f32 / crate::winutil::dpi_scale()).floor() as i32;
    let shrink = shrink_for(desired, avail);
    (desired - shrink, LOG_H - shrink)
}

/// Whether `ctl` already sits at the given parent-client rect
/// (`x`/`y`/`w`/`h` in physical pixels).
///
/// `layout_dynamic` skips the `SetWindowPos` when this is true:
/// re-asserting an unchanged rect on a visible window blocks the UI
/// thread — the call never returns (Wine: it waits inside
/// `NtUserSetWindowPos` for a server reply that never comes; on
/// real Windows the same call path is what froze the 449df7a build
/// at startup, empty window, Not Responding). The pre-redesign
/// layout only moved the bottom half and never re-placed the top
/// controls, so it never hit this. The visual result is identical —
/// the control is already where it belongs — and a real move (danger
/// toggle, DPI change) still goes through because the rects differ
/// then. `false` on any query failure, so a control we cannot read
/// is always (re)placed.
fn rect_matches(ctl: HWND, parent: HWND, x: i32, y: i32, w: i32, h: i32) -> bool {
    let mut r = RECT::default();
    if unsafe { GetWindowRect(ctl, &mut r) }.is_err() {
        return false;
    }
    let mut pts = [
        POINT {
            x: r.left,
            y: r.top,
        },
        POINT {
            x: r.right,
            y: r.bottom,
        },
    ];
    unsafe {
        MapWindowPoints(HWND::default(), parent, &mut pts);
    }
    pts[0].x == x && pts[0].y == y && pts[1].x - pts[0].x == w && pts[1].y - pts[0].y == h
}

/// Reposition the whole window (and its height) when the danger
/// panel appears/disappears, the Image option row appears (Windows
/// ISO, S1), the advanced format rows open (S2), and on DPI change —
/// every control is placed from the layout constants, so
/// `create_controls` and this function can never drift apart. Three
/// shifts stack: `img` (+IMAGE_SLOT while a Windows ISO is chosen)
/// moves the partition row and everything below it down; `fmt`
/// (+FMT_SLOT while the advanced format rows are open) moves the
/// Status section and everything below it down; `shift`
/// (−DANGER_SLOT when the danger panel is hidden) moves the bottom
/// half up. The window grows by the same total, and the log shrink
/// is subtracted from the status line and footer as well (see
/// `fitted_layout`).
fn layout_dynamic() {
    let (danger, adv_format_open, show_image, hwnd) = {
        let g = app_lock();
        (
            g.danger_visible,
            g.adv_format_open,
            g.state.iso_is_windows,
            g.hwnd,
        )
    };
    // Danger visible → full height; hidden → DANGER_SLOT px shorter.
    let shift: i32 = if danger { 0 } else { -DANGER_SLOT };
    // Image row visible → partition row and everything below it sit
    // IMAGE_SLOT px lower; format rows open → Status section and
    // everything below it sit FMT_SLOT px lower.
    let img: i32 = if show_image { IMAGE_SLOT } else { 0 };
    let fmt: i32 = if adv_format_open { FMT_SLOT } else { 0 };
    let desired_outer = WIN_H + img + fmt + shift;
    let (outer_h, log_h) = fitted_layout(desired_outer);
    // The log absorbed `shrink` px of the work-area fit, so the
    // status line and footer sit that much higher too.
    let shrink = desired_outer - outer_h;
    // Copy the handles out and release the lock BEFORE any Win32
    // call: every `SetWindowPos` below sends messages synchronously
    // to the controls, and a re-entrant handler that locks `App`
    // would deadlock the UI thread on the very lock this function
    // used to hold (the ecf7aa0 WM_CREATE deadlock, reached here
    // through `update_ui` instead of creation). `Handles` is plain
    // HWNDs, so the copy is cheap and the controls outlive the call.
    let hd = {
        let g = app_lock();
        let Some(hd) = g.handles.as_ref() else {
            return;
        };
        *hd
    };
    // Place a control at its 96-DPI rect, edge-consistent at
    // fractional DPI (layout audit P2-7): `sxw` keeps the right
    // margin from drifting by rounding, like `ctl` does at creation.
    // (The old code passed x=0 without `SWP_NOMOVE` here, so every
    // call moved the bottom controls to x=0 and they piled on top of
    // each other — START vanished under CANCEL. Every rect here is
    // explicit, so that bug cannot come back.)
    // A control already at its target rect is skipped (see
    // `rect_matches`): no synchronous `SetWindowPos`, no hang.
    let place = |ctl: HWND, x: i32, y: i32, w: i32, h: i32| unsafe {
        let (tx, ty, tw, th) = (sx(x), sx(y), sxw(x, w), sxw(y, h));
        if rect_matches(ctl, hwnd, tx, ty, tw, th) {
            return;
        }
        let _ = SetWindowPos(
            ctl,
            HWND::default(),
            tx,
            ty,
            tw,
            th,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    };
    // Right-edge-anchored buttons (C1 `scaled_right_edge_for_dpi`):
    // the left x is the scaled right edge minus the width, so the
    // right margin equals the left margin at every DPI instead of
    // drifting by rounding. CANCEL's right edge is 29 px from the
    // window's right edge (422 − (314 + 79)), SELECT's 29 px
    // (422 − (310 + 83)), `#`'s 118 px (422 − (280 + 24)).
    let dpi = current_dpi();
    let cancel_x = darkmode_ext::scaled_right_edge_for_dpi(WIN_W, 29 + 79, dpi);
    let select_x = darkmode_ext::scaled_right_edge_for_dpi(WIN_W, 29 + 83, dpi);
    let hash_x = darkmode_ext::scaled_right_edge_for_dpi(WIN_W, 118 + 24, dpi);
    let place_anchored = |ctl: HWND, x_px: i32, lx: i32, y: i32, w: i32, h: i32| unsafe {
        let (ty, tw, th) = (sx(y), sxw(lx, w), sxw(y, h));
        if rect_matches(ctl, hwnd, x_px, ty, tw, th) {
            return;
        }
        let _ = SetWindowPos(
            ctl,
            HWND::default(),
            x_px,
            ty,
            tw,
            th,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    };
    // Header.
    if let Ok(title) = unsafe { GetDlgItem(hwnd, ID_TITLE as i32) } {
        place(title, 78, TITLE_Y, 220, TITLE_H);
    }
    if let Ok(subtitle) = unsafe { GetDlgItem(hwnd, ID_SUBTITLE as i32) } {
        place(subtitle, 80, SUBTITLE_Y, 240, SUBTITLE_H);
    }
    if let Ok(version) = unsafe { GetDlgItem(hwnd, ID_VERSION as i32) } {
        place(version, 318, 10, 74, 16);
    }
    // Drive section — controls at the Figma 28 px margin, 366 px
    // wide; section headers at 16 px, 390 px wide (Figma section
    // rect 16.4 / 389.1). Combo height 140 is the dropdown list;
    // the visible field is font-height (~24 px, Figma 24).
    place(hd.section_drive, 16, SECTION_DRIVE_Y, 390, SECTION_H);
    place(hd.device_label, 28, DEVICE_LABEL_Y, 168, 17);
    place(hd.device, 28, DEVICE_Y, 366, 140);
    place(hd.boot_label, 28, BOOT_LABEL_Y, 168, 17);
    place(hd.boot, 28, BOOT_Y, 246, 140);
    place_anchored(hd.hash_btn, hash_x, 280, BOOT_Y, 24, 24);
    if let Ok(select) = unsafe { GetDlgItem(hwnd, ID_SELECT as i32) } {
        place_anchored(select, select_x, 310, BOOT_Y, 83, 24);
    }
    // Image option row (S1) — only when a Windows ISO is chosen;
    // otherwise hidden and everything below moves up by IMAGE_SLOT
    // (the partition row lands at 194/214, Figma's 214).
    place(hd.image_label, 28, IMAGE_LABEL_Y, 168, 17);
    place(hd.image_option, 28, IMAGE_Y, 366, 140);
    place(hd.partition_label, 28, PART_LABEL_Y + img, 168, 17);
    place(hd.target_label, 216, PART_LABEL_Y + img, 168, 17);
    place(hd.partition, 28, PART_Y + img, 177, 140);
    place(hd.target, 216, PART_Y + img, 177, 140);
    // "?" help button (S10): floats over the right end of the
    // target combo, 4 px below its top (Figma (357, 218, 14, 14)).
    place(hd.target_help, 357, PART_Y + 4 + img, 14, 14);
    place(hd.adv_drive, 28, ADV_DRIVE_Y + img, 366, 24);
    place(hd.adv_drive_info, 28, ADV_INFO_Y + img, 366, 17);
    // Format section.
    place(
        hd.section_format,
        16,
        SECTION_FORMAT_Y + img,
        390,
        SECTION_H,
    );
    place(hd.volume_label_label, 28, VOL_LABEL_Y + img, 168, 17);
    place(hd.volume_label, 28, VOL_Y + img, 366, 24);
    place(hd.fs_label, 28, FS_LABEL_Y + img, 168, 17);
    place(hd.cluster_label, 216, FS_LABEL_Y + img, 168, 17);
    place(hd.file_system, 28, FS_Y + img, 177, 140);
    place(hd.cluster, 216, FS_Y + img, 177, 140);
    place(hd.adv_format, 28, ADV_FORMAT_Y + img, 366, 24);
    // Advanced-format rows (S2) — only when open; the Status
    // section below moves down by FMT_SLOT with them.
    place(hd.quick_format, 28, QUICK_Y + img, 366, 19);
    place(hd.extended_label, 28, EXTENDED_Y + img, 366, 19);
    place(hd.bad_blocks, 28, BAD_Y + img, 196, 19);
    place(hd.bad_passes, 216, BAD_Y + img, 177, 140);
    // Status section.
    place(
        hd.section_status,
        16,
        SECTION_STATUS_Y + img + fmt,
        390,
        SECTION_H,
    );
    place(hd.verify, 28, VERIFY_Y + img + fmt, 366, 18);
    place(hd.danger, 28, DANGER_Y + img + fmt, 366, DANGER_H);
    // Bottom half — shifted up when the danger panel is hidden,
    // down by the image / format slots above it.
    let bot = img + fmt + shift;
    place(hd.progress, 28, PROGRESS_Y + bot, 366, 24);
    place(hd.start, 212, START_Y + bot, 96, 25);
    place_anchored(hd.cancel, cancel_x, 314, START_Y + bot, 79, 25);
    // Icon row — Figma's four (info / settings / refresh / log),
    // 20 px at pitch 22, on the START row. The theme toggle and the
    // speed test are hidden (S5): the theme override lives in
    // Settings, and Rufus has no speed-test button; both controls
    // stay created so the choice is reversible.
    for (id, x) in [
        (ID_INFO_BTN, 32),
        (ID_SETTINGS_BTN, 54),
        (ID_REFRESH_BTN, 76),
        (ID_SAVE_LOG_BTN, 98),
    ] {
        if let Ok(btn) = unsafe { GetDlgItem(hwnd, id as i32) } {
            place(btn, x, ICON_ROW_Y + bot, 20, 20);
        }
    }
    // The log is the elastic element: it moves AND resizes. Its X
    // and width are the design values (28 / 366). It stays hidden
    // (S7) — placed so its rect is sane if it is ever re-shown.
    place(hd.log, 28, LOG_Y + bot, 366, log_h);
    place(hd.status_line, 28, STATUS_Y + bot - shrink, 366, 14);
    place(hd.footer, 28, FOOTER_Y + bot - shrink, 366, 14);
    unsafe {
        let _ = ShowWindow(hd.danger, if danger { SW_SHOW } else { SW_HIDE });
        // Conditional rows (S1 / S2 / S5 / S7): shown or hidden here,
        // in the one place that owns the layout, so a toggle can never
        // leave a visible row in the wrong slot.
        let _ = ShowWindow(hd.image_label, if show_image { SW_SHOW } else { SW_HIDE });
        let _ = ShowWindow(hd.image_option, if show_image { SW_SHOW } else { SW_HIDE });
        for c in [
            hd.quick_format,
            hd.extended_label,
            hd.bad_blocks,
            hd.bad_passes,
        ] {
            let _ = ShowWindow(c, if adv_format_open { SW_SHOW } else { SW_HIDE });
        }
        let _ = ShowWindow(hd.log, SW_HIDE);
        if let Ok(theme) = GetDlgItem(hwnd, ID_THEME_BTN as i32) {
            let _ = ShowWindow(theme, SW_HIDE);
        }
        if let Ok(speed) = GetDlgItem(hwnd, ID_SPEED_TEST as i32) {
            let _ = ShowWindow(speed, SW_HIDE);
        }
        // Resize the main window only when its outer size actually
        // differs (same rule as `rect_matches` above — a redundant
        // resize of a visible window is a synchronous round-trip
        // that can block the UI thread).
        let mut wr = RECT::default();
        let size_matches = GetWindowRect(hwnd, &mut wr).is_ok()
            && wr.right - wr.left == sx(WIN_W)
            && wr.bottom - wr.top == sx(outer_h);
        if !size_matches {
            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                0,
                0,
                sx(WIN_W),
                sx(outer_h),
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        let _ = InvalidateRect(hwnd, None, TRUE);
    }
}

fn update_ui() {
    // Snapshot the paint inputs under one short lock, then work from
    // the copies: no Win32 call below runs while `App` is locked.
    // The state clone and the snapshot are taken together, so the
    // verify line (`verify_line_for_state`, which reads `AppState`)
    // and the diff can never disagree about the state.
    let (
        lang,
        theme,
        dark,
        track,
        hwnd,
        writing,
        downloading,
        download_fraction,
        download_text,
        want_cancel,
        state,
        snapshot,
        update_note,
        update_note_elapsed,
    ) = {
        let g = app_lock();
        let lang = Lang::from_code(&g.language);
        let state = g.state.clone();
        let snapshot = UiSnapshot::capture(&state, lang);
        (
            lang,
            g.theme,
            g.theme.dark,
            g.theme.track,
            g.hwnd,
            state.writing,
            g.downloading,
            g.download_fraction,
            g.download_text.clone(),
            state.close_cancel_key() == "cancel",
            state,
            snapshot,
            g.update_note.clone(),
            g.update_note_elapsed,
        )
    };
    // Copy the handles out (HWND is `Copy`), then update the danger
    // flag under the lock.
    let hd = {
        let mut g = app_lock();
        let Some(h) = g.handles.as_ref() else {
            return;
        };
        let hd = (
            h.start,
            h.cancel,
            h.device,
            h.boot,
            h.hash_btn,
            h.image_option,
            h.partition,
            h.target,
            h.target_help,
            h.file_system,
            h.cluster,
            h.volume_label,
            h.quick_format,
            h.extended_label,
            h.bad_blocks,
            h.bad_passes,
            h.verify,
            h.danger,
            h.progress,
            h.status_line,
            h.adv_drive,
            h.adv_format,
        );
        if snapshot.danger_visible != g.danger_visible {
            g.danger_visible = snapshot.danger_visible;
        }
        hd
    };
    let (
        hd_start,
        hd_cancel,
        hd_device,
        hd_boot,
        hd_hash,
        hd_image,
        hd_partition,
        hd_target,
        hd_target_help,
        hd_fs,
        hd_cluster,
        hd_volume,
        hd_quick,
        hd_extended,
        hd_bad,
        hd_bad_passes,
        hd_verify,
        hd_danger,
        hd_progress,
        hd_status,
        hd_adv_drive,
        hd_adv_format,
    ) = hd;
    // Which parts changed since the last call (C4 `UiSnapshot::diff`;
    // `UiChanges::all()` on the first call or a language switch).
    // The new snapshot is stored even when nothing was written, so
    // the next call still compares against the latest state.
    let changes = {
        let mut g = app_lock();
        let changes = match &g.last_ui_snapshot {
            Some(old) => snapshot.diff(old),
            None => UiChanges::all(),
        };
        g.last_ui_snapshot = Some(snapshot.clone());
        // D-18 note expiry (120 s backstop — the event clears in
        // `apply_disks` / `on_start_clicked` / `changes.boot_combo`
        // cover the normal case, so the note never hides the device
        // count forever if the user just stares at the window).
        if !g.update_note.is_empty()
            && snapshot.elapsed_secs.saturating_sub(g.update_note_elapsed) > 120
        {
            g.update_note.clear();
        }
        changes
    };
    let has_device = snapshot.device_count > 0;

    // Write pass — only when something actually changed
    // (`UiChanges::any()`); every write below is itself
    // flag-gated, so skipping the pass on a no-change tick
    // changes nothing. The enable rules below still run on
    // every call (busy/download transitions are not in the
    // snapshot diff).
    if changes.any() {
        // Danger panel: text + layout shift, only when its visibility
        // (or the language) changed.
        if changes.danger_panel {
            set_text_if_changed(hd_danger, t(lang, "danger_blocked"));
        }

        // Verify line, localised (`verify_line_for_state`). The PASS form
        // keeps the short form — the full 64-char hash clips in the
        // 378 px line; it stays in the Log and the Checksum dialog
        // (interaction V-11, C2 decision).
        if changes.verify_line {
            let mut line = verify_line_for_state(lang, &state);
            if state.iso_verified {
                if let Some(pos) = line.find('✓') {
                    line.truncate(pos + '✓'.len_utf8());
                }
            }
            set_text_if_changed(hd_verify, &line);
        }

        // Boot combo shows the ISO file name, with ✓ once verified —
        // rebuilt only when the ISO or its verified state changed, so
        // an open dropdown never snaps shut on a timer tick (V-01).
        if changes.boot_combo {
            let shown = match &snapshot.iso_path {
                Some(path) => {
                    let name = PathBuf::from(path)
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.clone());
                    if snapshot.iso_verified {
                        format!("✓  {name}")
                    } else {
                        name
                    }
                }
                None => t(lang, "boot_placeholder").to_string(),
            };
            rebuild_combo_if_changed(hd_boot, &[&shown], 0);
        }

        // Image option combo: ISO (file-copy) vs DD (raw copy).
        if changes.image_combo {
            // Item 0 is the ISO-mode label ("Standard Windows installation"
            // for Windows ISOs, "Standard installation" otherwise).
            let item0: &str = match snapshot.write_mode {
                WriteMode::Iso => &snapshot.image_option,
                WriteMode::Dd => "Standard Windows installation",
                WriteMode::WindowsToGo => "Standard Windows installation",
            };
            let mut items: Vec<&str> = vec![item0, "DD Image (raw copy)"];
            // Windows ISOs offer a third choice: Windows To Go (DISM apply).
            if snapshot.iso_is_windows {
                items.push("Windows To Go");
            }
            let sel = match snapshot.write_mode {
                WriteMode::Dd => 1,
                WriteMode::WindowsToGo => 2,
                WriteMode::Iso => 0,
            };
            rebuild_combo_if_changed(hd_image, &items, sel);
        }

        // Partition / Target / File system / Cluster (video D-04): with
        // no device Rufus shows them empty and disabled; when a device
        // appears the items come back and the selection is restored.
        // The items are fixed (set at creation), so only the selection
        // is synced — and only when it differs.
        let part_items: [&str; 2] = [PartitionScheme::Gpt.label(), PartitionScheme::Mbr.label()];
        let target_items: [&str; 3] = [
            TargetSystem::UefiNonCsm.label(),
            TargetSystem::Bios.label(),
            TargetSystem::UefiCsm.label(),
        ];
        let fs_items: [&str; 2] = [FileSystem::Ntfs.label(), FileSystem::Fat32.label()];
        let cluster_items: [&str; 7] = [
            ClusterSize::Default4096.label(),
            ClusterSize::Bytes512.label(),
            ClusterSize::Bytes1024.label(),
            ClusterSize::Bytes2048.label(),
            ClusterSize::Bytes8192.label(),
            ClusterSize::Bytes16384.label(),
            ClusterSize::Bytes32768.label(),
        ];
        if has_device {
            let restored_part = ensure_combo_items(hd_partition, &part_items);
            let restored_target = ensure_combo_items(hd_target, &target_items);
            let restored_fs = ensure_combo_items(hd_fs, &fs_items);
            let restored_cluster = ensure_combo_items(hd_cluster, &cluster_items);
            if changes.partition_combo || restored_part {
                let want = match snapshot.partition_scheme {
                    PartitionScheme::Gpt => 0,
                    PartitionScheme::Mbr => 1,
                };
                if combo_get(hd_partition) != want {
                    combo_set(hd_partition, want);
                }
            }
            if changes.target_combo || restored_target {
                let want = match snapshot.target_system {
                    TargetSystem::UefiNonCsm => 0,
                    TargetSystem::Bios => 1,
                    TargetSystem::UefiCsm => 2,
                };
                if combo_get(hd_target) != want {
                    combo_set(hd_target, want);
                }
            }
            if changes.fs_combo || restored_fs {
                let want = match snapshot.file_system {
                    FileSystem::Ntfs => 0,
                    FileSystem::Fat32 => 1,
                };
                if combo_get(hd_fs) != want {
                    combo_set(hd_fs, want);
                }
            }
            if changes.cluster_combo || restored_cluster {
                let want = match snapshot.cluster_size {
                    ClusterSize::Default4096 => 0,
                    ClusterSize::Bytes512 => 1,
                    ClusterSize::Bytes1024 => 2,
                    ClusterSize::Bytes2048 => 3,
                    ClusterSize::Bytes8192 => 4,
                    ClusterSize::Bytes16384 => 5,
                    ClusterSize::Bytes32768 => 6,
                };
                if combo_get(hd_cluster) != want {
                    combo_set(hd_cluster, want);
                }
            }
        } else {
            // No device: clear the items (once — the count check is the
            // guard, so this is not a rebuild every tick).
            for hd_combo in [hd_partition, hd_target, hd_fs, hd_cluster] {
                if combo_count(hd_combo) > 0 {
                    unsafe {
                        SendMessageW(hd_combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
                    }
                }
            }
        }

        // Volume label: written only when the state changed (V-01) —
        // and even then only when the edit text actually differs, so a
        // keystroke the user just typed (EN_CHANGE already updated the
        // state) never throws the caret back to the start.
        if changes.volume_label {
            set_text_if_changed(hd_volume, &snapshot.volume_label);
        }

        // Checkboxes: written only when the state changed, and only
        // when the checked state actually differs.
        if changes.checkboxes {
            if checkbox_checked(hd_quick) != snapshot.quick_format {
                set_checkbox(hd_quick, snapshot.quick_format);
            }
            if checkbox_checked(hd_extended) != snapshot.create_extended_label {
                set_checkbox(hd_extended, snapshot.create_extended_label);
            }
            if checkbox_checked(hd_bad) != snapshot.check_bad_blocks {
                set_checkbox(hd_bad, snapshot.check_bad_blocks);
            }
        }
    }

    // Enable rules (V-05 / D-04) — evaluated every call through
    // `set_enabled`, because the busy / download / device-count
    // transitions are not in the snapshot diff: a flag-gated write
    // here would leave controls enabled while a verify runs.
    // Rufus greys the whole dialog while an operation runs; the log
    // stays readable (read-only) and CANCEL stays clickable.
    let busy = writing || snapshot.status.is_busy() || downloading;
    set_enabled(hd_start, snapshot.start_enabled && !busy);
    set_enabled(hd_device, !busy);
    set_enabled(hd_boot, !busy);
    if let Ok(select) = unsafe { GetDlgItem(hwnd, ID_SELECT as i32) } {
        set_enabled(select, !busy);
    }
    set_enabled(hd_hash, snapshot.iso_path.is_some() && !busy);
    set_enabled(hd_image, has_device && !busy);
    set_enabled(hd_partition, has_device && !busy);
    set_enabled(hd_target, has_device && !busy);
    set_enabled(hd_target_help, !busy);
    set_enabled(hd_fs, has_device && !busy);
    set_enabled(hd_cluster, has_device && !busy);
    set_enabled(hd_volume, has_device && !busy);
    // D-21: Quick / Extended format are device-gated, like Bad
    // blocks already was — with no device they stay disabled
    // instead of looking clickable.
    set_enabled(hd_quick, has_device && !busy);
    set_enabled(hd_extended, has_device && !busy);
    set_enabled(hd_bad, has_device && !busy);
    set_enabled(
        hd_bad_passes,
        snapshot.check_bad_blocks && has_device && !busy,
    );
    set_enabled(hd_adv_drive, !busy);
    set_enabled(hd_adv_format, !busy);
    for id in [
        ID_THEME_BTN,
        ID_INFO_BTN,
        ID_SETTINGS_BTN,
        ID_REFRESH_BTN,
        ID_SAVE_LOG_BTN,
        ID_SPEED_TEST,
    ] {
        if let Ok(btn) = unsafe { GetDlgItem(hwnd, id as i32) } {
            set_enabled(btn, !busy);
        }
    }

    // `#` button: `#` until the ISO is verified, then `✓` (D-07).
    set_text_if_changed(hd_hash, if snapshot.iso_verified { "✓" } else { "#" });

    // CLOSE/CANCEL label (V-06): follows `close_cancel_key()` —
    // CANCEL while a write or verify runs, CLOSE otherwise. The
    // button is invalidated only when the label flips; `WM_DRAWITEM`
    // reads the key live on every paint.
    {
        let mut g = app_lock();
        if g.cancel_label_is_cancel != want_cancel {
            g.cancel_label_is_cancel = want_cancel;
            unsafe {
                let _ = InvalidateRect(hd_cancel, None, TRUE);
            }
        }
    }

    // Progress bar. While an ISO hash runs the bar fills with the
    // live verify percent (a static 0.0 would leave it empty for the
    // whole hash — the video bug). The fraction and colours come from
    // C1 `progress_paint`, never from the raw status fraction: idle
    // READY is an empty bar (D-05), a finished hash / write is full
    // green (D-19), a failure is full red.
    if changes.progress {
        let (bar_fraction, bar_text, paint) = if downloading {
            // FIDO download (V-02): the stored download values win —
            // the status is still Ready, so the status-derived bar
            // would say READY and erase the download progress.
            let paint = progress_paint(&theme, ProgressState::Fraction(download_fraction));
            (download_fraction, download_text.clone(), paint)
        } else {
            let (_, bar_text) = progress_bar_view_lang(lang, &snapshot.status, snapshot.percent);
            let paint = progress_paint(
                &theme,
                progress_state_for(&snapshot.status, snapshot.percent),
            );
            (paint.fraction, bar_text, paint)
        };
        // Invalidate only when the painted view actually changed.
        let view_changed = {
            let v = progress_lock();
            (v.fraction - bar_fraction).abs() > f32::EPSILON
                || v.text != bar_text
                || v.fill != paint.fill
                || v.border != paint.border
                || v.track != track
                || v.dark != dark
        };
        if view_changed {
            set_progress_view(
                bar_fraction,
                bar_text.clone(),
                dark,
                track,
                paint.border,
                paint.fill,
            );
            // Keep the progress control's accessible name in sync
            // with what it paints: screen readers announce the
            // window text (MSAA accName).
            set_text_if_changed(hd_progress, &bar_text);
            unsafe {
                let _ = InvalidateRect(hd_progress, None, TRUE);
            }
        }
        // Taskbar progress (Rufus `UpdateProgress`, rufus.c:3067-3216).
        // Not during a download: the download handler owns the
        // taskbar then, and the Ready status would clear it.
        if !downloading {
            let (tb_state, tb_percent) =
                crate::taskbar::progress_for_status(&snapshot.status, snapshot.percent);
            let _ = crate::taskbar::win::set_progress_percent(hwnd, tb_state, tb_percent);
        }
    }

    // Bottom status line — computed every call (not gated on
    // `changes.status_line`): the "Using image:" override depends on
    // the ISO path, which the snapshot diff does not flag for the
    // status line, so gating on it would leave the line stale after
    // an ISO is picked (the idle form reads only device count and
    // elapsed time). The write itself is still change-only
    // (`set_text_if_changed`).
    let status_text = if downloading {
        download_text
    } else if !update_note.is_empty()
        && snapshot.iso_path.is_none()
        && !writing
        && snapshot.elapsed_secs.saturating_sub(update_note_elapsed) <= 120
    {
        // D-18: the "no new version" result, in the status line —
        // not just the log. The timer stays visible after it, and
        // the note clears on the next ISO / disk refresh / write
        // (or after 120 s), so it never hides the device count
        // for long.
        format!("{} • {}", update_note, format_eta(snapshot.elapsed_secs))
    } else if snapshot.iso_path.is_some() && snapshot.current_file.is_empty() {
        let file_name = snapshot
            .iso_path
            .as_ref()
            .map(|p| {
                PathBuf::from(p)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.clone())
            })
            .unwrap_or_default();
        format!(
            "{} • {}",
            t1(lang, "status_using_image", &file_name),
            format_eta(snapshot.elapsed_secs)
        )
    } else {
        status_line_lang(StatusLineInput {
            lang,
            current_file: &snapshot.current_file,
            current_file_size: snapshot.current_file_size,
            percent: snapshot.percent,
            bytes_per_sec: snapshot.bytes_per_sec,
            eta_secs: snapshot.eta_secs,
            device_count: snapshot.device_count,
            elapsed_secs: snapshot.elapsed_secs,
        })
    };
    set_text_if_changed(hd_status, &status_text);

    // D-18: a new ISO replaces the update note.
    if changes.boot_combo {
        app_lock().update_note.clear();
    }

    // Layout follows the danger panel AND the image row: the image
    // row appears/disappears with `iso_is_windows`, which the
    // snapshot flags as `image_combo` (see `UiSnapshot::diff`).
    if changes.danger_panel || changes.image_combo {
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
    // px = DLU_x × 7/4, py = DLU_y × 15/8. Client 406×680 px @100%
    // (406×632 with the danger slot collapsed). Margins 28 px
    // (Figma step 1: controls at 28.4, 366 wide; section headers at
    // 16.4, 389 wide), label→field gap 3 px (the 17 px label rect
    // ends 3 px above its field), field→label gap 5 px, checkbox
    // pitch 19 px, half-column width 177 px, right column x=216
    // (gap 11 px). KalaBoot keeps its own 44 px crow header above
    // the Rufus body, the full-width Device/Image combos and the
    // icon row + status + footer below the buttons; the danger
    // slot (DANGER_H px + 4 px gap) is hidden by default and
    // `layout_dynamic` collapses it. Three section headers
    // ("① Drive Properties" / "② Format Options" / "③ Status",
    // SECTION_H rows) sit inside the body. All Y positions come
    // from the layout constants (SECTION_DRIVE_Y … FOOTER_Y) — the
    // same ones `layout_dynamic` uses, so the two can never drift
    // apart.
    let m = 28;
    let w = 366;
    // Section-header margin / width (Figma section rect 16.4 /
    // 389.1 — headers sit 12 px left of the controls they head).
    let hm = 16;
    let hw = 390;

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

    // Section header "① Drive Properties" (Figma + Rufus `IDD_DIALOG`):
    // bold label on the left, divider line to its right (painted in
    // WM_PAINT). SECTION_H row; everything below shifts with it.
    // The header paints on a transparent background (WM_CTLCOLORSTATIC
    // returns a hollow brush), so the divider shows through instead
    // of being covered by the static's background (layout P1-4).
    let section_drive = ctl(
        "STATIC",
        &section_header_label(lang, "section_drive_properties", '①'),
        ST_LEFT,
        hm,
        SECTION_DRIVE_Y,
        hw,
        SECTION_H,
        hwnd,
        ID_SECTION_DRIVE,
        font_bold,
    );

    let device_label = ctl(
        "STATIC",
        &locale.text("device"),
        ST_LEFT,
        m,
        DEVICE_LABEL_Y,
        168,
        17,
        hwnd,
        0,
        font,
    );
    let device = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        m,
        DEVICE_Y,
        w,
        140,
        hwnd,
        ID_DEVICE,
        font,
    );
    crate::startup::startup_log("create_controls: device combo created");

    let boot_label = ctl(
        "STATIC",
        &locale.text("boot_selection"),
        ST_LEFT,
        m,
        BOOT_LABEL_Y,
        168,
        17,
        hwnd,
        0,
        font,
    );
    let boot = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        m,
        BOOT_Y,
        246,
        140,
        hwnd,
        ID_BOOT,
        font,
    );
    combo_add(boot, t(lang, "boot_placeholder"));
    combo_set(boot, 0);
    // `#` checksum button (video D-07): between the boot combo and
    // SELECT — `#` until the ISO is verified, then `✓`; click starts
    // the checksum, or opens the Checksum dialog when verified.
    let hash_btn = ctl(
        "BUTTON",
        "#",
        BS_PUSHBUTTON | ST_TABSTOP,
        280,
        BOOT_Y,
        24,
        24,
        hwnd,
        ID_HASH_BTN,
        font,
    );
    ctl(
        "BUTTON",
        t(lang, "select"),
        BS_PUSHBUTTON | ST_TABSTOP,
        310,
        BOOT_Y,
        83,
        24,
        hwnd,
        ID_SELECT,
        font_bold,
    );
    crate::startup::startup_log("create_controls: boot row done");

    let image_label = ctl(
        "STATIC",
        t(lang, "image_option"),
        ST_LEFT,
        m,
        IMAGE_LABEL_Y,
        168,
        17,
        hwnd,
        0,
        font,
    );
    let image_option = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP,
        m,
        IMAGE_Y,
        w,
        140,
        hwnd,
        ID_IMAGE_OPTION,
        font,
    );
    combo_add(image_option, t(lang, "std_win_install"));
    combo_add(image_option, t(lang, "dd_image"));
    combo_set(image_option, 0);
    // S1: hidden at creation — the row only appears once a Windows
    // ISO is chosen (`layout_dynamic` shows it from
    // `iso_is_windows`); with no ISO the partition row sits at
    // Figma's 214, not pushed down by an empty row.
    unsafe {
        let _ = ShowWindow(image_label, SW_HIDE);
        let _ = ShowWindow(image_option, SW_HIDE);
    }
    crate::startup::startup_log("create_controls: image option done");

    let partition_label = ctl(
        "STATIC",
        &locale.text("partition_scheme"),
        ST_LEFT,
        m,
        PART_LABEL_Y,
        168,
        17,
        hwnd,
        0,
        font,
    );
    let target_label = ctl(
        "STATIC",
        &locale.text("target_system"),
        ST_LEFT,
        216,
        PART_LABEL_Y,
        168,
        17,
        hwnd,
        0,
        font,
    );
    // Partition / Target — EMPTY and DISABLED at creation (Figma
    // D-04: with no device Rufus shows them empty and disabled —
    // never pre-filled with GPT/MBR or UEFI/BIOS/CSM). `update_ui`
    // restores the items via `ensure_combo_items` and re-syncs the
    // selection as soon as a device appears, and its enable rules
    // re-enable them then; creation must not show a guess.
    let partition = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP | WS_DISABLED.0 as i32,
        m,
        PART_Y,
        177,
        140,
        hwnd,
        ID_PARTITION,
        font,
    );
    let target = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP | WS_DISABLED.0 as i32,
        216,
        PART_Y,
        177,
        140,
        hwnd,
        ID_TARGET,
        font,
    );
    // "?" help button (S10, Figma spec (357, 218, 14, 14)): floats
    // over the right end of the target combo and explains UEFI /
    // BIOS / CSM on click (Rufus MSG_151/152).
    let target_help = ctl(
        "BUTTON",
        "?",
        BS_PUSHBUTTON | ST_TABSTOP,
        357,
        PART_Y + 4,
        14,
        14,
        hwnd,
        ID_TARGET_HELP,
        font,
    );
    crate::startup::startup_log("create_controls: partition/target done");

    let adv_drive = ctl(
        "BUTTON",
        &adv_toggle_label(t(lang, "show_adv_drive"), false),
        BS_FLAT | ST_TABSTOP,
        m,
        ADV_DRIVE_Y,
        w,
        24,
        hwnd,
        ID_ADV_DRIVE,
        font,
    );
    let adv_drive_info = ctl(
        "STATIC",
        "",
        ST_LEFT,
        m,
        ADV_INFO_Y,
        w,
        17,
        hwnd,
        ID_ADV_DRIVE_INFO,
        font,
    );
    unsafe {
        let _ = ShowWindow(adv_drive_info, SW_HIDE);
    }
    crate::startup::startup_log("create_controls: adv drive done");

    // Section header "Format Options": SECTION_H row 2 px below
    // the advanced-drive info line; Volume label and everything
    // below shift down with it.
    let section_format = ctl(
        "STATIC",
        &section_header_label(lang, "section_format_options", '②'),
        ST_LEFT,
        hm,
        SECTION_FORMAT_Y,
        hw,
        SECTION_H,
        hwnd,
        ID_SECTION_FORMAT,
        font_bold,
    );

    let volume_label_label = ctl(
        "STATIC",
        &locale.text("volume_label"),
        ST_LEFT,
        m,
        VOL_LABEL_Y,
        168,
        17,
        hwnd,
        0,
        font,
    );
    // Volume label — EMPTY and DISABLED at creation: the old
    // hard-coded "WINDOWS11_23H2" was a guess shown before any ISO
    // was picked. The real label comes from the ISO (PVD volume id,
    // else file stem — see the ISO-analysed handler) once one is
    // chosen; with no device/ISO the edit stays empty, and
    // `update_ui` re-enables it when a device appears.
    let volume_label = ctl(
        "EDIT",
        "",
        ES_LEFT | ES_AUTOHSCROLL | ST_BORDER | ST_TABSTOP | WS_DISABLED.0 as i32,
        m,
        VOL_Y,
        w,
        24,
        hwnd,
        ID_VOLUME_LABEL,
        font,
    );
    crate::startup::startup_log("create_controls: volume label done");

    let fs_label = ctl(
        "STATIC",
        &locale.text("file_system"),
        ST_LEFT,
        m,
        FS_LABEL_Y,
        168,
        17,
        hwnd,
        0,
        font,
    );
    let cluster_label = ctl(
        "STATIC",
        &locale.text("cluster_size"),
        ST_LEFT,
        216,
        FS_LABEL_Y,
        168,
        17,
        hwnd,
        0,
        font,
    );
    // File system / Cluster — EMPTY and DISABLED at creation, same
    // rule as Partition / Target above (never pre-filled NTFS/FAT32
    // or a cluster size with no device); `update_ui` restores them
    // when a device appears.
    let file_system = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP | WS_DISABLED.0 as i32,
        m,
        FS_Y,
        177,
        140,
        hwnd,
        ID_FILE_SYSTEM,
        font,
    );
    crate::startup::startup_log("create_controls: file system done");
    let cluster = ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | ST_VSCROLL | ST_TABSTOP | WS_DISABLED.0 as i32,
        216,
        FS_Y,
        177,
        140,
        hwnd,
        ID_CLUSTER,
        font,
    );
    crate::startup::startup_log("create_controls: cluster done");

    // S2: default COLLAPSED — the button reads "Show…" and the
    // three rows start hidden (`layout_dynamic` owns their
    // visibility from `adv_format_open` after this).
    let adv_format = ctl(
        "BUTTON",
        &adv_toggle_label(t(lang, "show_adv_format"), false),
        BS_FLAT | ST_TABSTOP,
        m,
        ADV_FORMAT_Y,
        w,
        24,
        hwnd,
        ID_ADV_FORMAT,
        font,
    );
    let quick_format = ctl(
        "BUTTON",
        t(lang, "quick_format"),
        BS_AUTOCHECKBOX | ST_TABSTOP,
        m,
        QUICK_Y,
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
        EXTENDED_Y,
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
        BAD_Y,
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
        216,
        BAD_Y,
        177,
        140,
        hwnd,
        ID_BAD_PASSES,
        font,
    );
    // "Bad blocks: " is already on the checkbox (video D-13), so the
    // combo reads "1 pass" / "2 passes" / "4 passes".
    combo_add(bad_passes, &short_pass_label(t(lang, "bad_passes_1")));
    combo_add(bad_passes, &short_pass_label(t(lang, "bad_passes_2")));
    combo_add(bad_passes, &short_pass_label(t(lang, "bad_passes_4")));
    combo_set(bad_passes, 0);
    unsafe {
        let _ = EnableWindow(bad_passes, FALSE);
        // S2: the advanced rows start hidden (default collapsed).
        for c in [quick_format, extended_label, bad_blocks, bad_passes] {
            let _ = ShowWindow(c, SW_HIDE);
        }
    }
    crate::startup::startup_log("create_controls: format options done");

    // Section header "Status" (video D-06): the verify line and the
    // danger panel live under it, like Rufus's status section.
    let section_status = ctl(
        "STATIC",
        &section_header_label(lang, "section_status", '③'),
        ST_LEFT,
        hm,
        SECTION_STATUS_Y,
        hw,
        SECTION_H,
        hwnd,
        ID_SECTION_STATUS,
        font_bold,
    );

    let verify = ctl(
        "STATIC",
        t(lang, "verify_select"),
        ST_LEFT,
        m,
        VERIFY_Y,
        w,
        18,
        hwnd,
        ID_VERIFY,
        font,
    );
    let danger = ctl(
        "STATIC", "", ST_LEFT, m, DANGER_Y, w, DANGER_H, hwnd, ID_DANGER, font_bold,
    );
    unsafe {
        let _ = ShowWindow(danger, SW_HIDE);
    }
    crate::startup::startup_log("create_controls: verify/danger done");

    crate::startup::startup_log("create_controls: before progress bar");
    // Figma progress bar is 24 px (READY track); the old 17 px was
    // Rufus parity — Figma wins. The paint code reads the client
    // rect, so the height change needs no paint change.
    let progress = create_progress(hwnd, m, PROGRESS_Y, w, 24);
    crate::startup::startup_log("create_controls: progress bar created");
    // START/CLOSE are 96×25 / 79×25 (Figma 95.9×24.9 / 78.2×24.9);
    // the old 79×19 was Rufus parity. Owner-drawn, so the height
    // comes from this rect (`draw_modern_button` paints the rect).
    let start = ctl(
        "BUTTON",
        t(lang, "start"),
        BS_OWNERDRAW | ST_TABSTOP,
        212,
        START_Y,
        96,
        25,
        hwnd,
        ID_START,
        font_bold,
    );
    let cancel = ctl(
        "BUTTON",
        t(lang, "cancel"),
        BS_OWNERDRAW | ST_TABSTOP,
        314,
        START_Y,
        79,
        25,
        hwnd,
        ID_CANCEL,
        font_bold,
    );

    // Icon row: Figma's four icons at 20 px, pitch 22 — info
    // (checksums), settings, refresh, log dialog. The theme toggle
    // and the speed test are still created (their handlers stay
    // live) but hidden by `layout_dynamic` (S5): the theme override
    // is in Settings, and Rufus has no speed-test button.
    // Glyph buttons use the Segoe UI Symbol font — Segoe UI lacks
    // these code points (it would fall back to a colour-emoji face).
    let theme_btn = ctl(
        "BUTTON",
        "◐",
        BS_PUSHBUTTON | ST_TABSTOP,
        m,
        ICON_ROW_Y,
        20,
        20,
        hwnd,
        ID_THEME_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        "ⓘ",
        BS_PUSHBUTTON | ST_TABSTOP,
        32,
        ICON_ROW_Y,
        20,
        20,
        hwnd,
        ID_INFO_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        "⚙",
        BS_PUSHBUTTON | ST_TABSTOP,
        54,
        ICON_ROW_Y,
        20,
        20,
        hwnd,
        ID_SETTINGS_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        "↻",
        BS_PUSHBUTTON | ST_TABSTOP,
        76,
        ICON_ROW_Y,
        20,
        20,
        hwnd,
        ID_REFRESH_BTN,
        font_symbol,
    );
    ctl(
        "BUTTON",
        "💾",
        BS_PUSHBUTTON | ST_TABSTOP,
        98,
        ICON_ROW_Y,
        20,
        20,
        hwnd,
        ID_SAVE_LOG_BTN,
        font_symbol,
    );
    let speed_test_btn = ctl(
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
    unsafe {
        let _ = ShowWindow(theme_btn, SW_HIDE);
        let _ = ShowWindow(speed_test_btn, SW_HIDE);
    }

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
    // S7: the inline log pane starts hidden (see LOG_Y) — the Log
    // dialog is the log view now. `log_line` still writes here, so
    // the text is ready if the pane is ever re-shown.
    unsafe {
        let _ = ShowWindow(log, SW_HIDE);
    }
    let status_line = ctl(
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
        &t1(lang, "footer_text", VERSION),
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
        hash_btn,
        image_option,
        partition,
        target,
        target_help,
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
        status_line,
        footer,
        section_drive,
        section_format,
        section_status,
        device_label,
        boot_label,
        image_label,
        partition_label,
        target_label,
        volume_label_label,
        fs_label,
        cluster_label,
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
            // Track + fill + 1 px border, rounded (C1
            // `draw_modern_progress` — no text, the split-text paint
            // below stays here).
            draw_modern_progress(hdc, rect, view.fraction, view.fill, view.track, view.border);
            // Fill boundary for the split text: `draw_modern_progress`
            // fills from `left + 1` with `round((width − 2) ×
            // fraction)` px, so the white-on-fill region ends there.
            let width = rect.right - rect.left;
            let fill_w = if view.fraction > 0.0 {
                1 + ((width - 2) as f32 * view.fraction).round() as i32
            } else {
                0
            };
            // Centred text, split at the fill boundary so it stays
            // readable on both halves (Figma behaviour): white over
            // the green fill (6.39:1; 5.74:1 on the red error fill),
            // theme text over the unfilled track (white in dark mode
            // — the track is black there).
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
                SetTextColor(hdc, COLORREF(colorref(KB_ON_GREEN)));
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
                    COLORREF(colorref(if view.dark {
                        KB_TEXT_BLACK
                    } else {
                        KB_TEXT_WHITE
                    })),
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
    // `IAccPropServices` name is set (visible text untouched). Four
    // icons (S5) — the hidden theme toggle keeps no tooltip here.
    let icons: [(u32, &str); 4] = [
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
    // Text buttons whose purpose the visible label does not explain:
    // the `#` checksum button, the two advanced toggles, SELECT and
    // the target-system "?" help button. (The speed test is hidden —
    // S5 — so it gets no tooltip here. The old comment said combo
    // tooltips and the CSM help button were out of scope; the help
    // button exists now, so it is covered.)
    let text_buttons: [(u32, &str); 5] = [
        (ID_HASH_BTN, t(lang, "acc_checksum")),
        (ID_ADV_DRIVE, t(lang, "acc_adv_toggle")),
        (ID_ADV_FORMAT, t(lang, "acc_adv_toggle")),
        (ID_SELECT, t(lang, "acc_select")),
        (ID_TARGET_HELP, t(lang, "target_system")),
    ];
    for (id, name) in text_buttons {
        if let Ok(btn) = unsafe { GetDlgItem(hwnd, id as i32) } {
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
                g.danger_brush = CreateSolidBrush(COLORREF(colorref(g.theme.danger)));
                g.state.format.volume_label = String::new();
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
            // Register the exact resolved theme (high-contrast aware)
            // AFTER `apply_dark_mode`, which registers black/white on
            // its own — without this the subclass answers
            // `WM_CTLCOLOR*` with the Rufus palette (video D-14:
            // the START row painted as an empty #202020 bar).
            register_theme();
            crate::startup::startup_log("WM_CREATE: dark mode applied");
            init_accessibility(hwnd);
            // Hover tracking for the owner-drawn START/CANCEL
            // buttons (V-13), then force their first owner-draw
            // paint now that the theme is registered.
            {
                let g = app_lock();
                if let Some(h) = g.handles.as_ref() {
                    install_hover_subclass(h.start, h.cancel);
                    unsafe {
                        let _ = InvalidateRect(h.start, None, TRUE);
                        let _ = InvalidateRect(h.cancel, None, TRUE);
                    }
                }
            }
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
            let (theme, lang, font_bold, sections) = {
                let g = app_lock();
                (
                    g.theme,
                    Lang::from_code(&g.language),
                    g.font_bold,
                    g.handles
                        .as_ref()
                        .map(|h| (h.section_drive, h.section_format, h.section_status)),
                )
            };
            draw_crow(hdc, theme);
            // Separator under the header.
            let pen = CreatePen(PS_SOLID, 1, COLORREF(colorref(theme.divider)));
            let old_pen = SelectObject(hdc, pen);
            let _ = MoveToEx(hdc, sx(14), sx(HEADER_SEP_Y), None);
            let _ = LineTo(hdc, sx(394), sx(HEADER_SEP_Y));
            // Section-header dividers (Figma: label left, rule right):
            // a line from 8 px past the end of the header text to the
            // right margin, vertically centred in the SECTION_H px
            // header row. The centre comes from the header's ACTUAL
            // rect, not its layout constant — the Format/Status
            // headers move down with the image / format slots, and a
            // divider painted at the base Y would cut through the
            // controls above. The measured text includes the ①②③
            // badge (see `section_header_label`), or the rule would
            // start under the badge.
            let old_font = SelectObject(hdc, font_bold);
            if let Some((drive, format, status)) = sections {
                for (label, ctl_hwnd) in [
                    (
                        section_header_label(lang, "section_drive_properties", '①'),
                        drive,
                    ),
                    (
                        section_header_label(lang, "section_format_options", '②'),
                        format,
                    ),
                    (section_header_label(lang, "section_status", '③'), status),
                ] {
                    let mut r = RECT::default();
                    if unsafe { GetWindowRect(ctl_hwnd, &mut r) }.is_err() {
                        continue;
                    }
                    let mut pts = [
                        POINT {
                            x: r.left,
                            y: r.top,
                        },
                        POINT {
                            x: r.right,
                            y: r.bottom,
                        },
                    ];
                    unsafe {
                        MapWindowPoints(HWND::default(), hwnd, &mut pts);
                    }
                    let mid_y = (pts[0].y + pts[1].y) / 2;
                    let w = wide(&label);
                    let mut size = SIZE::default();
                    if unsafe { GetTextExtentPoint32W(hdc, &w[..w.len() - 1], &mut size) }.as_bool()
                    {
                        let _ = MoveToEx(hdc, sx(16) + size.cx + sx(8), mid_y, None);
                        let _ = LineTo(hdc, sx(394), mid_y);
                    }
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
            // Section headers (layout P1-4): transparent background
            // (hollow brush) so the divider WM_PAINT drew behind
            // them shows through — the old `bg_brush` return painted
            // the static's rect opaque and covered the line, which
            // is why the dividers were invisible. Text in the label
            // token, not the body token.
            if ctl_hwnd == hd.section_drive
                || ctl_hwnd == hd.section_format
                || ctl_hwnd == hd.section_status
            {
                SetTextColor(hdc, COLORREF(colorref(g.theme.label)));
                SetBkMode(hdc, TRANSPARENT);
                return LRESULT(GetStockObject(HOLLOW_BRUSH).0 as isize);
            }
            if ctl_hwnd == hd.verify {
                let (ok, failed) = match g.state.status {
                    Status::Verified => (true, false),
                    Status::VerifyFailed(_) => (false, true),
                    _ => (false, false),
                };
                // C1 tokens already carry the right tint per mode
                // (light tint in dark mode, plain token in light
                // mode — both ≥ 4.5:1 on their background).
                let colour = if ok {
                    g.theme.verify_ok
                } else if failed {
                    g.theme.verify_err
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
            let focused = dis.itemState.0 & 16 != 0;
            let hovered = if id == ID_START {
                g.hover_start
            } else {
                g.hover_cancel
            };
            // Label: CANCEL while a write or verify runs, CLOSE
            // otherwise (`AppState::close_cancel_key`, V-06).
            let label = if id == ID_START {
                t(Lang::from_code(&g.language), "start")
            } else {
                t(Lang::from_code(&g.language), g.state.close_cancel_key())
            };
            // Colours come from the theme (C1 `draw_modern_button`
            // paints the fill, border, text and focus ring itself).
            let (fill, text) = if id == ID_START {
                if !enabled {
                    // Disabled START keeps its proven look — white
                    // text on the grey fill (5.10:1). Passing
                    // `disabled()` to `draw_modern_button` would
                    // force `theme.disabled_text` (#808080 / #767676)
                    // onto the same grey fill (~1.3:1, unreadable),
                    // so the disabled button is painted as an
                    // enabled one with no hover / focus instead.
                    (KB_DISABLED, KB_ON_GREEN)
                } else if pressed {
                    (KB_GREEN_PRESSED, KB_ON_GREEN)
                } else {
                    (KB_GREEN, KB_ON_GREEN)
                }
            } else if pressed {
                (g.theme.cancel_pressed_bg, g.theme.cancel_pressed_text)
            } else {
                (g.theme.cancel_bg, g.theme.text)
            };
            let state = if id == ID_START && !enabled {
                ControlVisualState::enabled()
            } else if enabled {
                ControlVisualState::enabled()
                    .with_hover(hovered)
                    .with_pressed(pressed)
                    .with_focused(focused)
            } else {
                ControlVisualState::disabled()
            };
            draw_modern_button(
                dis.hDC,
                dis.rcItem,
                fill,
                text,
                g.theme.border,
                state,
                &g.theme,
                label,
                g.font_bold,
            );
            LRESULT(1)
        }
        WM_SYSKEYDOWN => {
            // <Alt>-<H> (Rufus MSG_312 "Extra hashes (SHA512)"):
            // toggles the SHA-512 row of the Checksum dialog. Off by
            // default — the dialog's SHA-512 box shows the
            // "Use <Alt>-<H> (in the main application window) to
            // enable." hint until this is on. `lparam` bit 29 is the
            // Alt context code for WM_SYSKEYDOWN, so a plain `H`
            // (e.g. typed into the volume label) never fires this.
            // This arm lives on the main window only, exactly where
            // the hint says the shortcut works.
            if wparam.0 == VK_H.0 as usize && lparam.0 & 0x2000_0000 != 0 {
                let enabled = {
                    let mut g = app_lock();
                    g.extra_hashes = !g.extra_hashes;
                    g.extra_hashes
                };
                log_line(if enabled {
                    "Extra hashes (SHA-512) enabled (Alt+H)."
                } else {
                    "Extra hashes (SHA-512) disabled (Alt+H)."
                });
                LRESULT(0)
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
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
                (ID_HASH_BTN, BN_CLICKED) => {
                    // `#` checksum button (video D-07): verified →
                    // open the Checksum dialog; ISO present and not
                    // already hashing → start the checksum; no ISO →
                    // the button is disabled, so this cannot fire.
                    // This does NOT remove the auto-verify on ISO
                    // select — it is the manual trigger, like Rufus.
                    let (iso_path, iso_verified, verifying) = {
                        let g = app_lock();
                        (
                            g.state.iso_path.clone(),
                            g.state.iso_verified,
                            g.state.status == Status::VerifyingIso,
                        )
                    };
                    if iso_verified {
                        show_checksums_for_current_iso(hwnd);
                    } else if let Some(path) = iso_path {
                        if !verifying {
                            start_verify(hwnd, PathBuf::from(path));
                        }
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
                    show_checksums_for_current_iso(hwnd);
                    LRESULT(0)
                }
                (ID_SAVE_LOG_BTN, BN_CLICKED) => {
                    // Log dialog (interaction V-14, merge fix): the
                    // 💾 icon opens the Rufus `IDD_LOG` view instead
                    // of saving straight to a file — the dialog's own
                    // Save button does that file save, and its Clear
                    // button empties the stored log lines too.
                    // Lines are joined with CRLF (§7.3): a Win32
                    // multiline EDIT needs "\r\n" — a lone "\n" is
                    // swallowed, so the lines ran together as
                    // "(en-US)KalaBoot 1.0.0 – Ready.2 device(s)".
                    let theme = app_lock().theme;
                    let lang = ui_lang();
                    let lines = app_lock().log_lines.clone();
                    let result = show_log(hwnd, theme, lang, &lines.join("\r\n"));
                    if result.cleared {
                        app_lock().log_lines.clear();
                        log_line("Log cleared.");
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
                            &adv_toggle_label(
                                t(
                                    ui_lang(),
                                    if open {
                                        "hide_adv_drive"
                                    } else {
                                        "show_adv_drive"
                                    },
                                ),
                                open,
                            ),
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
                    drop(g);
                    if let Some(b) = btn {
                        set_text(
                            b,
                            &adv_toggle_label(
                                t(
                                    ui_lang(),
                                    if open {
                                        "hide_adv_format"
                                    } else {
                                        "show_adv_format"
                                    },
                                ),
                                open,
                            ),
                        );
                    }
                    // The rows' visibility, the Status section shift
                    // and the window height all live in
                    // `layout_dynamic` — the toggle only flips the
                    // flag (a manual ShowWindow here would leave the
                    // rows visible in the closed slot).
                    layout_dynamic();
                    LRESULT(0)
                }
                (ID_TARGET_HELP, BN_CLICKED) => {
                    // S10: Target-system help — Rufus MSG_151/152
                    // (UEFI-CSM / non-CSM, localised with en-US
                    // fallback). MSG_150 itself is truncated in the
                    // locale table, so it is not used.
                    let (lang, help) = {
                        let g = app_lock();
                        let session = LocaleSession::from_code(&g.language);
                        (
                            Lang::from_code(&g.language),
                            format!(
                                "{}\n\n{}",
                                session.rufus_text("MSG_151"),
                                session.rufus_text("MSG_152"),
                            ),
                        )
                    };
                    warn_box(hwnd, t(lang, "target_system"), &help);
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
        WM_DPICHANGED => {
            // The subclass (`handle_dpi_changed`, C1) already fixed
            // the DPI scale and the window rect — this arm rebuilds
            // the fonts at the new DPI and re-runs the full layout,
            // then repaints. Without it a window dragged from a 234%
            // monitor to a 100% one kept its old fonts and layout
            // (audit P1-6).
            let _ = handle_dpi_changed(hwnd, wparam, lparam);
            rebuild_fonts(hwnd);
            layout_dynamic();
            unsafe {
                let _ = InvalidateRect(hwnd, None, TRUE);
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
                        // Full PVD label (video D-01): Rufus shows
                        // the whole volume id ("CCCOMA_X64FRE_EN-US_DV9",
                        // 22 chars), so the old 11-char truncate is
                        // gone. Any FAT 11-char limit at write time
                        // belongs to the write path (core), not the UI.
                        let mut lbl: String = raw_label
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                            .collect();
                        lbl = lbl.to_uppercase();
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
            // Startup checkpoint (startup-hang fix): if a later
            // build freezes again, a log that stops after "disk
            // refresh finished" but before this line pins the hang
            // inside `apply_disks` / `update_ui` / `layout_dynamic`.
            crate::startup::startup_log("disks applied");
            LRESULT(0)
        }
        WM_APP_STARTUP_CHECKS => {
            crate::startup::startup_log("startup checks running");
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
            crate::startup::startup_log("startup checks done");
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
                    // D-18: "no new version" must reach the user, not
                    // just the log — the status line shows it (with
                    // the timer) until the next ISO / disk refresh /
                    // write, or 120 s pass (see `update_ui`). No
                    // popup: this check also runs automatically at
                    // startup, and Rufus stays silent then too — the
                    // popup belongs to a manual check, which this
                    // window has no trigger for yet.
                    let mut g = app_lock();
                    g.update_note = t(Lang::from_code(&g.language), "log_no_update").to_string();
                    g.update_note_elapsed = g.started.elapsed().as_secs();
                }
                crate::dialogs_ext::UpdateCheckOutcome::NewerAvailable(ref v) => {
                    log_line(&format!(
                        "Update available: KalaBoot {v} — see kalaboot.org."
                    ));
                    // New Version dialog (interaction V-07, merge fix):
                    // the old one-line MessageBox is replaced by the
                    // Rufus `IDD_NEW_VERSION` dialog. `true` means the
                    // user pressed Download — the live download wiring
                    // and the release-notes fetch are separate work
                    // (the update check only brings a version number,
                    // so the notes are empty for now); the call site
                    // itself is wired here.
                    let theme = app_lock().theme;
                    let lang = ui_lang();
                    if show_new_version(hwnd, theme, lang, v, "") {
                        log_line(&format!(
                            "Update download requested: KalaBoot {v} (see kalaboot.org)."
                        ));
                    }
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
                // FIDO download state (V-02): `update_ui()` must
                // keep painting these stored values instead of the
                // Ready status, or the 1 s timer tick erases the
                // download progress back to READY.
                g.downloading = true;
                g.download_fraction = p.percent() / 100.0;
                g.download_text = text.clone();
            }
            // Show the download in the main progress bar + status line
            // without changing Status (there is no Downloading variant
            // in `state.rs`): mirrors the WM_APP_VERIFY_PROGRESS
            // handler, which also paints directly instead of calling
            // update_ui.
            let (dark, track, border, fill, hd_progress, hd_status) = {
                let g = app_lock();
                let paint = progress_paint(&g.theme, ProgressState::Fraction(p.percent() / 100.0));
                (
                    g.theme.dark,
                    g.theme.track,
                    g.theme.border,
                    paint.fill,
                    g.handles.as_ref().map(|h| h.progress),
                    g.handles.as_ref().map(|h| h.status_line),
                )
            };
            if let (Some(hd_progress), Some(hd_status)) = (hd_progress, hd_status) {
                set_progress_view(p.percent() / 100.0, text.clone(), dark, track, border, fill);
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
            // The download is over — `update_ui()` paints from the
            // status again (V-02).
            {
                let mut g = app_lock();
                g.downloading = false;
                g.download_fraction = 0.0;
                g.download_text.clear();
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
    // High contrast wins over the mode + OS setting, like `App::new`.
    let theme = if darkmode_ext::is_high_contrast() {
        darkmode_ext::high_contrast_theme()
    } else {
        Theme::resolve(mode, os_dark)
    };
    let mut g = app_lock();
    unsafe {
        let _ = DeleteObject(g.bg_brush);
        let _ = DeleteObject(g.field_brush);
        let _ = DeleteObject(g.danger_brush);
        g.bg_brush = CreateSolidBrush(COLORREF(colorref(theme.bg)));
        g.field_brush = CreateSolidBrush(COLORREF(colorref(theme.field)));
        g.danger_brush = CreateSolidBrush(COLORREF(colorref(theme.danger)));
    }
    g.theme = theme;
    let hwnd = g.hwnd;
    // Same live-percent view as update_ui: toggling the theme mid-hash
    // must not reset the bar to the static 0.0 for VerifyingIso.
    let lang = Lang::from_code(&g.language);
    let (_, bar_text) = progress_bar_view_lang(lang, &g.state.status, g.state.percent);
    let paint = progress_paint(&theme, progress_state_for(&g.state.status, g.state.percent));
    set_progress_view(
        paint.fraction,
        bar_text,
        theme.dark,
        theme.track,
        paint.border,
        paint.fill,
    );
    drop(g);
    // Dark title bar + per-control dark theme (Rufus `InitDarkMode` /
    // `SetDarkTitleBar`, via `crate::dwm`).
    crate::dwm::win::apply_dark_mode(hwnd, theme.dark);
    // Re-register the exact resolved theme (see `register_theme`).
    register_theme();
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
    let (outer_h, _) = {
        let g = app_lock();
        let shift = if g.danger_visible { 0 } else { -DANGER_SLOT };
        fitted_layout(WIN_H + shift)
    };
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
        // this chain, so these also pin the window height). The log
        // pane is hidden (S7) but its slot stays in the chain; the
        // status→footer gap is 10 px, not 2 — the visible band
        // between the buttons row and the status line is 26 px,
        // Figma's 27 px, instead of the old 36 px.
        assert!(STATUS_Y == LOG_Y + LOG_H + 2);
        assert!(FOOTER_Y == STATUS_Y + 14 + 10);
        // Collapsed (danger hidden) height, and both states fit a
        // 768 px screen's work area (~728 px).
        assert!(DANGER_SLOT == DANGER_H + 4);
        assert!(WIN_H - DANGER_SLOT == 671);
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
        // Field chains: every label is 17 px with a 3 px gap to its
        // field (Figma label-above-field spacing).
        assert!(DEVICE_Y == DEVICE_LABEL_Y + 17 + 3);
        assert!(BOOT_Y == BOOT_LABEL_Y + 17 + 3);
        assert!(IMAGE_Y == IMAGE_LABEL_Y + 17 + 3);
        assert!(PART_Y == PART_LABEL_Y + 17 + 3);
        assert!(VOL_Y == VOL_LABEL_Y + 17 + 3);
        assert!(FS_Y == FS_LABEL_Y + 17 + 3);
        // Drive → Format section: the advanced-drive info line
        // (17 px, shown only when open — its slot is reserved)
        // ends 5 px above the Format header.
        assert!(SECTION_FORMAT_Y == ADV_INFO_Y + 17 + 5);
        // Status-section chain: the Status header sits 6 px below
        // the bad-blocks row when the advanced format rows are open
        // (FMT_SLOT), the verify line 2 px below it, the danger
        // panel 2 px below the verify line, and the progress bar
        // 3 px below the danger panel — then START and the icon row
        // share one row (Figma), and the hidden log follows 9 px
        // below START's 25 px height.
        assert!(VERIFY_Y == SECTION_STATUS_Y + SECTION_H + 2);
        assert!(DANGER_Y == VERIFY_Y + 18 + 2);
        assert!(PROGRESS_Y == DANGER_Y + DANGER_H + 3);
        assert!(START_Y == PROGRESS_Y + 24 + 4);
        assert!(ICON_ROW_Y == START_Y);
        assert!(LOG_Y == START_Y + 25 + 9);
        // Dynamic slots: the image row pushes the partition row from
        // PART_LABEL_Y to IMAGE_Y + 24 + 5; the open format rows
        // push the Status header from SECTION_STATUS_Y to
        // BAD_Y + 19 + 6.
        assert!(IMAGE_SLOT == IMAGE_Y + 24 + 5 - PART_LABEL_Y);
        assert!(FMT_SLOT == BAD_Y + 19 + 6 - SECTION_STATUS_Y);
        // Exact window height (719 px outer, 671 px collapsed).
        assert!(WIN_H == 719);
    };

    /// The work-area shrink only ever takes from the log, never more
    /// than the log can give, and never on a tall enough screen.
    #[test]
    fn shrink_for_only_takes_from_the_log() {
        assert_eq!(shrink_for(719, 728), 0);
        assert_eq!(shrink_for(719, 715), 4);
        assert_eq!(shrink_for(719, 711), LOG_H - LOG_MIN_H);
        assert_eq!(shrink_for(719, 700), LOG_H - LOG_MIN_H);
        assert_eq!(shrink_for(671, 728), 0);
    }

    /// Chevron normalisation (video D-12): closed is always `⌄`,
    /// open is always `⌃`, whatever the i18n string carried.
    #[test]
    fn adv_toggle_label_forces_chevron_by_state() {
        assert_eq!(
            adv_toggle_label("⌃  Show advanced drive properties", false),
            "⌄  Show advanced drive properties"
        );
        assert_eq!(
            adv_toggle_label("⌄  Hide advanced drive properties", true),
            "⌃  Hide advanced drive properties"
        );
        // Already-correct strings are unchanged.
        assert_eq!(
            adv_toggle_label("⌄  Show advanced format options", false),
            "⌄  Show advanced format options"
        );
        assert_eq!(
            adv_toggle_label("⌃  Hide advanced format options", true),
            "⌃  Hide advanced format options"
        );
        // Idempotent: normalising twice is the same as once.
        let once = adv_toggle_label("⌃  Show advanced drive properties", false);
        assert_eq!(adv_toggle_label(&once, false), once);
        // No chevron at all: left alone.
        assert_eq!(adv_toggle_label("Advanced", false), "Advanced");
    }

    /// Bad-passes items drop the repeated prefix (video D-13).
    #[test]
    fn short_pass_label_strips_prefix() {
        assert_eq!(short_pass_label("Bad blocks: 1 pass"), "1 pass");
        assert_eq!(short_pass_label("Bad blocks: 2 passes"), "2 passes");
        assert_eq!(short_pass_label("খারাপ ব্লক: 4 পাস"), "4 পাস");
        assert_eq!(short_pass_label("1 pass"), "1 pass");
    }

    /// Progress-state mapping (video D-05 / D-19): idle is empty,
    /// finished is full green, failed is full red.
    #[test]
    fn progress_state_for_maps_status() {
        assert_eq!(progress_state_for(&Status::Ready, 0.0), ProgressState::Idle);
        assert_eq!(
            progress_state_for(&Status::VerifyingIso, 42.5),
            ProgressState::Fraction(0.425)
        );
        assert_eq!(
            progress_state_for(&Status::Writing { percent: 86.0 }, 86.0),
            ProgressState::Fraction(0.86)
        );
        assert_eq!(
            progress_state_for(&Status::Verified, 100.0),
            ProgressState::Complete
        );
        assert_eq!(
            progress_state_for(&Status::Done, 100.0),
            ProgressState::Complete
        );
        assert_eq!(
            progress_state_for(&Status::VerifyFailed("x".into()), 0.0),
            ProgressState::Error
        );
        assert_eq!(
            progress_state_for(&Status::Error("x".into()), 0.0),
            ProgressState::Error
        );
        assert_eq!(
            progress_state_for(&Status::Cancelled, 0.0),
            ProgressState::Error
        );
    }
}
