//! Extra dialogs — 1:1 port of the Rufus `stdlg.c` / `rufus.c` dialog
//! pieces that `dialogs.rs` does not already cover (GPLv3).
//!
//! Covered here:
//! * About box data — Rufus `AboutCallback` / `CreateAboutBox`
//!   (`stdlg.c`); the dialog window itself already exists in `dialogs.rs`.
//! * Tooltip helpers — Rufus `CreateTooltipEx` / `PopTooltip` /
//!   `DestroyTooltip` / `TooltipCallback` (`stdlg.c`).
//! * Update / new-version dialog — Rufus `UpdateCallback`,
//!   `SetUpdateCheck`, `CheckForUpdateThread` (`stdlg.c`, `rufus.c`):
//!   version comparison, update policy intervals, FIDO download dialog.
//! * FIDO (download-ISO) dialog logic — Rufus `CheckForFidoThread` /
//!   `SetFidoCheck` (`stdlg.c`).
//! * Taskbar progress — Rufus `CreateTaskbarList` /
//!   `SetTaskbarProgressState` / `SetTaskbarProgressValue` (`stdlg.c`).
//! * Boot-check outcome — Rufus `BootCheckThread` (`rufus.c`): the
//!   `BOOTCHECK_*` return values and the pure pre-flight decisions.
//!
//! Pure Rust except for the `#[cfg(windows)]` items; unit-tested on Linux.
//! Nothing here shows a window or touches the registry — the `cfg(windows)`
//! tooltip/taskbar constructors only run when the app calls them.

use std::cmp::Ordering;

use kalaboot_core::speed::{SpeedResult, SpeedTestPhase, SpeedTestUiState};

/// KalaBoot home page (Rufus equivalent: `RUFUS_URL`, `https://rufus.ie`).
pub const KALABOOT_URL: &str = "https://kalaboot.org";
/// Rufus update/FIDO version file (Rufus `RUFUS_URL "/Fido.ver"`).
#[cfg(windows)]
pub const RUFUS_FIDO_VER_URL: &str = "https://rufus.ie/Fido.ver";
/// FIDO script must come from this prefix (Rufus `CheckForFidoThread`).
pub const FIDO_URL_PREFIX: &str = "https://github.com/pbatard/Fido";
/// Rufus `FIDO_VERSION` (`rufus.h`).
#[cfg(windows)]
pub const FIDO_VERSION: &str = "z1";

/// About-box data. Rufus `AboutCallback` (`stdlg.c`) fills its dialog from
/// the application name, the version string and two text blocks
/// (`about_blurb`, `additional_copyrights`); KalaBoot uses its own texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutInfo {
    /// Application name, e.g. `"KalaBoot"`.
    pub app_name: &'static str,
    /// Full version line, e.g. `"KalaBoot 1.0.0"`.
    pub version_line: String,
    /// Short blurb (Rufus `about_blurb`).
    pub blurb: &'static str,
    /// Extra copyright lines (Rufus `additional_copyrights`).
    pub copyrights: &'static str,
    /// Home page URL.
    pub url: &'static str,
}

/// Build the About data for a version string (Rufus `CreateAboutBox`).
/// `version` is the crate version (see `theme::VERSION` in the app).
pub fn about_info(version: &str) -> AboutInfo {
    AboutInfo {
        app_name: "KalaBoot",
        version_line: format!("KalaBoot {version}"),
        blurb: "Bootable USB Creator — a free, open-source tool to create \
                bootable USB drives. Released under the GNU General Public \
                License v3.",
        copyrights: "Copyright © 2026 KalaBoot contributors.\n\
                      Based on Rufus © 2011-2026 Pete Batard, GPLv3.",
        url: KALABOOT_URL,
    }
}

/// Compare two dotted version strings (`"4.9"`, `"4.10.1"`, `"1.0.0-beta"`).
/// Rufus compares versions when checking for updates (`SetUpdateCheck` /
/// `CheckForUpdateThread`): numeric components compare numerically, a
/// missing component counts as 0, and a `-suffix` (e.g. `-beta`) sorts
/// below the plain release. Non-numeric junk is ignored.
pub fn version_compare(a: &str, b: &str) -> Ordering {
    fn parts(v: &str) -> (Vec<u64>, bool) {
        let (nums, suffix) = match v.split_once('-') {
            Some((n, s)) => (n, Some(s)),
            None => (v, None),
        };
        let mut out = Vec::new();
        for p in nums.split('.') {
            let digits: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
            out.push(digits.parse::<u64>().unwrap_or(0));
        }
        // A pre-release suffix sorts below the release itself.
        (out, suffix.is_some())
    }
    let (pa, pre_a) = parts(a.trim());
    let (pb, pre_b) = parts(b.trim());
    let len = pa.len().max(pb.len());
    for i in 0..len {
        let x = pa.get(i).copied().unwrap_or(0);
        let y = pb.get(i).copied().unwrap_or(0);
        match x.cmp(&y) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    // Same numbers: release > pre-release.
    pre_b.cmp(&pre_a)
}

/// Is `latest` newer than `current`? (Rufus update check.)
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    version_compare(current, latest) == Ordering::Less
}

// ---------------------------------------------------------------------------
// Dialog units — Rufus `.rc` dialog rects (`docs/rufus-original-sizes.md`).
// ---------------------------------------------------------------------------

/// Rufus dialog-unit → 96-DPI pixel, horizontal: every Rufus dialog
/// uses Segoe UI Symbol 9 pt, whose base unit is X=7, Y=15 at
/// 96 DPI, so `px = DLU_x × 7/4`. Rounded to nearest (the doc's px
/// values are rounded, e.g. 10 DLU → 18 px, 366 DLU → 641 px).
/// Used by the new dialogs in `dialogs.rs` (New Version, Log) so
/// their rects stay expressed in Rufus DLU, not hand-converted px.
pub const fn dlu_x_to_px(dlu: i32) -> i32 {
    (dlu * 7 + 2) / 4
}

/// Rufus dialog-unit → 96-DPI pixel, vertical: `py = DLU_y × 15/8`,
/// rounded to nearest (e.g. 19 DLU → 36 px, 245 DLU → 459 px).
pub const fn dlu_y_to_px(dlu: i32) -> i32 {
    (dlu * 15 + 4) / 8
}

// ---------------------------------------------------------------------------
// Update policy — Rufus `UpdateCallback` / `SetUpdateCheck` (stdlg.c).
// ---------------------------------------------------------------------------

/// Rufus update-check frequency (`IDD_UPDATE_POLICY` combo box). The
/// combo item data are seconds between checks (`UpdateCallback`):
/// `-1` = never, `86400` = daily, `604800` = weekly, `2629800` = monthly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdatePolicy {
    Never,
    Daily,
    Weekly,
    Monthly,
}

impl UpdatePolicy {
    /// Seconds between checks, as stored in the combo item data.
    /// `None` means "never check" (item data `-1`).
    pub const fn interval_secs(self) -> Option<u64> {
        match self {
            UpdatePolicy::Never => None,
            UpdatePolicy::Daily => Some(86_400),
            UpdatePolicy::Weekly => Some(604_800),
            UpdatePolicy::Monthly => Some(2_629_800),
        }
    }

    /// From the stored combo item data (`-1`/`86400`/`604800`/`2629800`).
    pub fn from_interval_secs(secs: i64) -> UpdatePolicy {
        match secs {
            86_400 => UpdatePolicy::Daily,
            604_800 => UpdatePolicy::Weekly,
            2_629_800 => UpdatePolicy::Monthly,
            _ => UpdatePolicy::Never,
        }
    }

    /// Is a check due? `last_check_unix` is 0 when never checked.
    /// Rufus `SetUpdateCheck`: a check runs when the interval has elapsed
    /// (and the update interval setting is > 0).
    pub fn check_due(self, last_check_unix: u64, now_unix: u64) -> bool {
        match self.interval_secs() {
            None => false,
            Some(interval) => {
                last_check_unix == 0 || now_unix.saturating_sub(last_check_unix) >= interval
            }
        }
    }
}

// ---------------------------------------------------------------------------
// FIDO (download Windows ISO) — Rufus `CheckForFidoThread` / `SetFidoCheck`.
// ---------------------------------------------------------------------------

/// What the FIDO availability check found (Rufus `SetFidoCheck`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FidoAvailability {
    /// FIDO can be offered: PowerShell is present and updates are allowed.
    Available,
    /// No compatible PowerShell version was detected on this system.
    NoPowerShell,
    /// Update checks are disabled (`SETTING_UPDATE_INTERVAL <= 0`) or the
    /// Store version of the app is running.
    UpdatesDisabled,
}

/// Pure branch of Rufus `SetFidoCheck`: FIDO needs PowerShell and an
/// enabled update check.
pub fn fido_availability(
    powershell_ok: bool,
    update_interval_secs: i64,
    appstore_version: bool,
) -> FidoAvailability {
    if !powershell_ok {
        FidoAvailability::NoPowerShell
    } else if appstore_version || update_interval_secs <= 0 {
        FidoAvailability::UpdatesDisabled
    } else {
        FidoAvailability::Available
    }
}

/// Validate a FIDO script URL the way Rufus does (`CheckForFidoThread`):
/// it must start with `https://github.com/pbatard/Fido`.
pub fn fido_url_is_valid(url: &str) -> bool {
    url.starts_with(FIDO_URL_PREFIX)
}

/// Parse a `Fido.ver` file (Rufus `get_token_data_buffer(FIDO_VERSION, …)`):
/// lines of `<version> <url>`; return the URL for `version` (`"z1"`).
/// Returns `None` when the version has no entry.
pub fn parse_fido_ver(text: &str, version: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        if let (Some(v), Some(url)) = (it.next(), it.next()) {
            if v == version {
                return Some(url.to_string());
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Tooltips — Rufus `CreateTooltipEx` / `TooltipCallback` / `PopTooltip`.
// ---------------------------------------------------------------------------

/// A tooltip request (Rufus `CreateTooltipEx(hDialog, hControl, message,
/// duration)`). `duration_ms < 0` means "use the default auto-pop delay".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TooltipSpec {
    pub message: String,
    /// Auto-pop delay in ms; `-1` = default (Rufus passes `-1` for most).
    pub duration_ms: i32,
}

/// Rufus `TooltipCallback`: the maximum tip width is `150 * fScale`
/// dialog units. `scale` is Rufus `fScale` (DPI scale factor).
pub fn tooltip_max_width(scale: f32) -> i32 {
    (150.0 * scale) as i32
}

/// Rufus `TooltipCallback` also resets the delay to the requested duration
/// via `TTM_SETDELAYTIME / TTDT_AUTOPOP`; `-1` means "leave the default".
pub fn tooltip_autopop_ms(spec: &TooltipSpec) -> Option<i32> {
    if spec.duration_ms < 0 {
        None
    } else {
        Some(spec.duration_ms)
    }
}

// ---------------------------------------------------------------------------
// Taskbar progress — Rufus `CreateTaskbarList` / `SetTaskbarProgressState` /
// `SetTaskbarProgressValue` (stdlg.c).
// ---------------------------------------------------------------------------

/// `ITaskbarList3::SetProgressState` flags (`TASKBAR_PROGRESS_FLAGS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskbarProgressState {
    /// `TBPF_NOPROGRESS` — no progress shown.
    NoProgress,
    /// `TBPF_INDETERMINATE` — marquee.
    Indeterminate,
    /// `TBPF_NORMAL` — green progress.
    Normal,
    /// `TBPF_ERROR` — red progress.
    Error,
    /// `TBPF_PAUSED` — yellow progress.
    Paused,
}

impl TaskbarProgressState {
    /// Raw `TBPF_*` value (Rufus passes these to `ITaskbarList3`).
    pub const fn raw(self) -> u32 {
        match self {
            TaskbarProgressState::NoProgress => 0,
            TaskbarProgressState::Indeterminate => 0x1,
            TaskbarProgressState::Normal => 0x2,
            TaskbarProgressState::Error => 0x4,
            TaskbarProgressState::Paused => 0x8,
        }
    }
}

/// Fraction (0.0–1.0) for `ITaskbarList3::SetProgressValue(completed, total)`.
/// Rufus clamps the same way `UpdateProgress` clamps the percent.
pub fn taskbar_progress_fraction(completed: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (completed as f64 / total as f64).clamp(0.0, 1.0)
    }
}

// ---------------------------------------------------------------------------
// Boot check — Rufus `BootCheckThread` (rufus.c).
// ---------------------------------------------------------------------------

/// Rufus `BootCheckThread` return values (`rufus.c`, `BOOTCHECK_*`).
/// The thread posts one of these as its exit code / `WPARAM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootCheck {
    /// `BOOTCHECK_PROCEED` (0) — start the format/write.
    Proceed,
    /// `BOOTCHECK_CANCEL` (-1) — user cancelled or a check failed.
    Cancel,
    /// `BOOTCHECK_DOWNLOAD_ERROR` (-2) — a needed download failed.
    DownloadError,
    /// `BOOTCHECK_GENERAL_ERROR` (-3) — any other failure.
    GeneralError,
}

impl BootCheck {
    /// Raw `WPARAM` value Rufus returns.
    pub const fn raw(self) -> i32 {
        match self {
            BootCheck::Proceed => 0,
            BootCheck::Cancel => -1,
            BootCheck::DownloadError => -2,
            BootCheck::GeneralError => -3,
        }
    }

    /// Decode a raw `WPARAM` value from Rufus into a `BootCheck` (anything unknown means Cancel).
    pub fn from_raw(v: i32) -> BootCheck {
        match v {
            0 => BootCheck::Proceed,
            -2 => BootCheck::DownloadError,
            -3 => BootCheck::GeneralError,
            _ => BootCheck::Cancel,
        }
    }
}

/// Pure pre-flight decisions at the top of Rufus `BootCheckThread`.
///
/// * No device selected → `Cancel`.
/// * `zero_drive` (zeroing) or non-bootable image → `Proceed` immediately
///   ("Nothing to check").
/// * The image sits on the target drive → `Cancel` (Rufus `MSG_358/359`).
/// * The image is bigger than the target (+4 KiB VHD-footer margin) and
///   size checking is on → `Cancel` (Rufus `MSG_088/089`).
/// * Otherwise the thread continues to the interactive checks (Secure
///   Boot revocation prompt, ISOHybrid mode selection, …) — reported as
///   `None` here, meaning "keep going".
pub fn boot_check_preflight(
    device_selected: bool,
    zero_drive: bool,
    non_bootable: bool,
    image_on_target_drive: bool,
    size_check: bool,
    image_projected_size: u64,
    target_disk_size: u64,
) -> Option<BootCheck> {
    if !device_selected {
        return Some(BootCheck::Cancel);
    }
    if zero_drive || non_bootable {
        return Some(BootCheck::Proceed);
    }
    if image_on_target_drive {
        return Some(BootCheck::Cancel);
    }
    if size_check && image_projected_size > target_disk_size + 4 * 1024 {
        return Some(BootCheck::Cancel);
    }
    None
}

/// Windows To Go only works on NTFS (Rufus `BootCheckThread`:
/// `MSG_092`/`MSG_097`). `fs` is the selected file-system name.
pub fn wintogo_fs_ok(fs: &str) -> bool {
    fs.eq_ignore_ascii_case("NTFS")
}

// ---------------------------------------------------------------------------
// Worker-thread completion messages — `WM_APP + N` (Rufus posts
// `UM_FORMAT_START` / `UM_...` the same way). `WM_APP` is `0x8000`;
// the offsets are KalaBoot's own (Rufus uses its own `UM_*` range).
// ---------------------------------------------------------------------------

/// `WM_APP + 20` — FIDO check finished; `WPARAM` is a
/// `Box<FidoCheckOutcome>` (see `take_fido_outcome`).
#[cfg(windows)]
pub const WM_APP_FIDO_READY: u32 = 0x8000 + 20;
/// `WM_APP + 21` — update check finished; `WPARAM` is a
/// `Box<UpdateCheckOutcome>` (see `take_update_outcome`).
#[cfg(windows)]
pub const WM_APP_UPDATE_CHECKED: u32 = 0x8000 + 21;
/// `WM_APP + 22` — BootCheck finished; `WPARAM` is a
/// `Box<BootCheckOutcome>` (see `take_boot_check_outcome`).
#[cfg(windows)]
pub const WM_APP_BOOTCHECK: u32 = 0x8000 + 22;
/// `WM_APP + 23` — ISO download progress; `WPARAM` is a
/// `Box<DownloadProgress>` (see `take_download_progress`).
pub const WM_APP_DOWNLOAD_PROGRESS: u32 = 0x8000 + 23;
/// `WM_APP + 24` — ISO download finished; `WPARAM` is a
/// `Box<DownloadOutcome>` (see `take_download_outcome`).
pub const WM_APP_DOWNLOAD_DONE: u32 = 0x8000 + 24;
/// `WM_APP + 25` — FIDO phase change; `WPARAM` is a
/// `Box<FidoProgress>` (see `take_fido_progress`).
pub const WM_APP_FIDO_PROGRESS: u32 = 0x8000 + 25;
/// `WM_APP + 26` — speed-test progress; `WPARAM` is a
/// `Box<SpeedTestProgressMsg>` (see `take_speed_test_progress`).
pub const WM_APP_SPEED_TEST_PROGRESS: u32 = 0x8000 + 26;
/// `WM_APP + 27` — speed test finished; `WPARAM` is a
/// `Box<SpeedTestDoneMsg>` (see `take_speed_test_done`).
pub const WM_APP_SPEED_TEST_DONE: u32 = 0x8000 + 27;

// ---------------------------------------------------------------------------
// Selection dialog — Rufus `SelectionDialog` (stdlg.c).
// ---------------------------------------------------------------------------

/// Input to a Rufus selection dialog (`selection_dialog_options_t` +
/// the `SelectionDialog` parameters). Pure data so the dialog itself
/// (`dialogs::show_selection`) stays in `dialogs.rs` while the
/// decision code (BootCheck, Win-To-Go) lives here.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg(windows)]
pub struct SelectionOptions {
    /// Dialog title.
    pub title: String,
    /// Message shown above the choices.
    pub message: String,
    /// The choices (≤ 16, Rufus `MAX_SELECTION`).
    pub choices: Vec<SelectionChoice>,
    /// `true` = check boxes (multi-select bitmask), `false` = radio
    /// buttons (single choice).
    pub multi_select: bool,
    /// Indices pre-selected when the dialog opens.
    pub default_selected: Vec<usize>,
    /// Show the username edit (Rufus `selection_dialog_options_t`
    /// `username` — the WUE account-name prompt).
    pub show_username: bool,
    /// Initial username text.
    pub username: String,
    /// Show the edition combo (Rufus `GetEditions` list).
    pub show_editions: bool,
    /// Edition names for the combo.
    pub editions: Vec<String>,
    /// Pre-selected edition index.
    pub edition_selected: usize,
    /// Warning icon (`true`) or question icon (`false`).
    pub icon_warning: bool,
}

/// What a selection dialog returns. `cancelled` is `true` when the
/// user closed the dialog without choosing (Rufus returns `-1`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(windows)]
pub struct SelectionResult {
    /// Bitmask of selected choices (see [`selection_bitmask`]).
    pub mask: u32,
    /// Username text (only when `show_username` was set).
    pub username: String,
    /// Selected edition index, or `-1` when no edition combo.
    pub edition_index: i32,
    /// `true` on cancel / close.
    pub cancelled: bool,
}

#[cfg(windows)]
impl SelectionResult {
    /// Build a cancelled selection: no mask, no username, edition index -1.
    pub fn cancelled() -> SelectionResult {
        SelectionResult {
            mask: 0,
            username: String::new(),
            edition_index: -1,
            cancelled: true,
        }
    }
}

// ---------------------------------------------------------------------------
// FIDO check outcome — Rufus `CheckForFidoThread` (stdlg.c).
// ---------------------------------------------------------------------------

/// What the FIDO background check found. Posted to the main window
/// as `WM_APP_FIDO_READY`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg(windows)]
pub struct FidoCheckOutcome {
    /// A downloadable FIDO script URL was found (the SELECT button
    /// becomes a split button).
    pub fido_url: Option<String>,
    /// Non-empty lines in `sbat_level.txt` / `sb_active.txt` /
    /// `sb_revoked.txt` (Rufus counts these for the SBAT log lines).
    pub sbat_lines: usize,
    pub sb_active_lines: usize,
    pub sb_revoked_lines: usize,
}

/// Update-check outcome. Posted to the main window as
/// `WM_APP_UPDATE_CHECKED`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(windows)]
pub enum UpdateCheckOutcome {
    /// No newer version on the server.
    UpToDate,
    /// A newer version exists; the string is its version number.
    NewerAvailable(String),
    /// The check itself failed (no network, bad file, …).
    CheckFailed(String),
}

// ---------------------------------------------------------------------------
// BootCheck — Rufus `BootCheckThread` (rufus.c), full decision chain.
// ---------------------------------------------------------------------------

/// Bootloader family the ISO needs (Rufus `img_report` / `boot_type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(windows)]
pub enum BootType {
    /// Plain image write (ISO mode or DD).
    Image,
    /// GRUB2 (`core.img` may need downloading).
    Grub2,
    /// Syslinux v6 (`ldlinux.c32` / `ldlinux.sys` + `.bss`).
    SyslinuxV6,
    /// Syslinux v4/v5 (old `.c32` files).
    SyslinuxOld,
    /// MS-DOS (`diskcopy.dll` may need downloading).
    MsDos,
    /// GRUB4DOS (`grldr` may need downloading).
    Grub4Dos,
    /// UEFI:NTFS (needs NTFS or exFAT).
    UefiNtfs,
    /// Non-bootable image (proceeds immediately).
    NonBootable,
}

/// Everything `BootCheckThread` needs. The UI thread builds this from
/// the current `AppState`; the worker thread runs the decision chain
/// and posts a [`BootCheckOutcome`].
#[derive(Debug, Clone)]
#[cfg(windows)]
pub struct BootCheckInput {
    /// Main-window handle (parent for prompts, target for the result).
    pub parent: usize,
    /// Dark theme active (dialogs use it).
    pub theme_dark: bool,
    /// UI language.
    pub lang: crate::i18n::Lang,
    /// A device is selected.
    pub device_selected: bool,
    /// Zeroing the drive (`zero_drive` — nothing to check).
    pub zero_drive: bool,
    /// Image is non-bootable (`NonBootable` — nothing to check).
    pub non_bootable: bool,
    /// The image file sits on the target drive.
    pub image_on_target_drive: bool,
    /// Size checking is enabled.
    pub size_check: bool,
    /// Projected image size (bytes).
    pub image_projected_size: u64,
    /// Target disk size (bytes).
    pub target_disk_size: u64,
    /// The image contains a Secure-Boot-revoked bootloader.
    pub secure_boot_revoked: bool,
    /// The image is an ISO (not a raw image).
    pub is_iso: bool,
    /// The ISO is ISOHybrid / DD-bootable.
    pub is_dd_bootable: bool,
    /// Persistence size in bytes (0 = no persistence).
    pub persistence_size: u64,
    /// Small image: offer the ISO/ESP/DD choice (GPT + FAT).
    pub small_image: bool,
    /// Partition scheme is GPT.
    pub partition_gpt: bool,
    /// Selected file system is a FAT variant.
    pub fs_fat: bool,
    /// Windows To Go mode requested.
    pub is_windows_to_go: bool,
    /// Selected file-system name (e.g. `"NTFS"`).
    pub fs_name: String,
    /// Target is removable.
    pub removable: bool,
    /// Target Windows build (for the Win-To-Go removable warning).
    pub windows_build: u32,
    /// Target system is UEFI.
    pub target_uefi: bool,
    /// The ISO has an EFI bootloader.
    pub has_efi_boot: bool,
    /// The ISO is a Windows 10/11 installer.
    pub is_windows_1x: bool,
    /// The ISO is Windows 11.
    pub is_windows_11: bool,
    /// A Panther `unattend.xml` is already present.
    pub has_panther_unattend: bool,
    /// KolibriOS on FAT16 (unsupported combination).
    pub kolibri_os: bool,
    /// The ISO contains a file over 4 GiB (FAT cannot hold it).
    pub has_file_over_4gb: bool,
    /// An EFI System Partition may be offered.
    pub esp_eligible: bool,
    /// Bootloader family (drives the download steps).
    pub boot_type: BootType,
    /// Cluster size in bytes (MS-DOS needs ≥ 64 KiB).
    pub cluster_size: u64,
    /// GRUB2 version string from the ISO (e.g. `"2.12"`).
    pub grub2_version: String,
    /// Syslinux version string from the ISO (e.g. `"6.04"`).
    pub syslinux_version: String,
    /// Path to `install.wim` / `install.esd` (Win-To-Go edition list).
    pub wim_path: Option<String>,
    /// Host edition suffix for the default Win-To-Go edition.
    pub host_edition_suffix: String,
}

/// What the BootCheck thread decided. Posted to the main window as
/// `WM_APP_BOOTCHECK`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(windows)]
pub struct BootCheckOutcome {
    pub result: BootCheck,
    /// Write as a raw DD image (ISOHybrid choice).
    pub write_as_image: bool,
    /// Create an EFI System Partition (ISOHybrid / ESP choice).
    pub write_as_esp: bool,
    /// WUE `UNATTEND_*` flags the user picked (0 = none; the WUE
    /// dialog itself runs later in `app.rs` after the warning).
    pub unattend_flags: u32,
    /// Win-To-Go edition index (`-1` = none / error, `-2` = cancel).
    pub wintogo_index: i32,
}

#[cfg(windows)]
impl BootCheckOutcome {
    /// Build a proceed outcome with no extra options selected.
    pub fn proceed() -> BootCheckOutcome {
        BootCheckOutcome {
            result: BootCheck::Proceed,
            write_as_image: false,
            write_as_esp: false,
            unattend_flags: 0,
            wintogo_index: -1,
        }
    }
}

// ---------------------------------------------------------------------------
// Download / FIDO / speed-test progress — GUI wiring (FR-10/FR-13).
//
// The worker threads in `win32_impl` post these messages to the main
// window; the main window (app.rs) renders them. The payload always
// travels in WPARAM as a `Box<T>` (this module's convention — see
// `take_fido_outcome`), recovered with the matching `take_*` below.
// The pure types here are unit-tested on Linux; only the `start_*`
// spawners are `#[cfg(windows)]`.
// ---------------------------------------------------------------------------

/// Format a byte count the way the progress bar shows it:
/// `512 B`, `2.0 KiB`, `42.3 MiB`, `4.0 GiB`.
pub fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    const GIB: u64 = 1024 * MIB;
    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

/// Format an ETA in seconds as `MM:SS` (or `HH:MM:SS` over an hour).
pub fn format_eta(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// One ISO-download progress report, posted as
/// `WM_APP_DOWNLOAD_PROGRESS` from the download worker thread.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DownloadProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub bytes_per_sec: f64,
}

impl DownloadProgress {
    /// Percent done, clamped to 0–100 (0 when the total is unknown).
    pub fn percent(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.downloaded_bytes as f32 / self.total_bytes as f32 * 100.0).clamp(0.0, 100.0)
        }
    }

    /// Bytes still to download (`total - downloaded`, saturating).
    pub fn remaining_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.downloaded_bytes)
    }

    /// Estimated seconds left at the current download rate, if known.
    pub fn eta_secs(&self) -> Option<u64> {
        if self.bytes_per_sec > 0.0 && self.remaining_bytes() > 0 {
            Some((self.remaining_bytes() as f64 / self.bytes_per_sec).ceil() as u64)
        } else {
            None
        }
    }

    /// One line for the status area, e.g.
    /// `1.2 GiB / 4.0 GiB · 30% · 12.3 MiB/s · ETA 03:12`.
    pub fn display_text(&self) -> String {
        let speed = format!("{}/s", format_bytes(self.bytes_per_sec as u64));
        match (self.total_bytes, self.eta_secs()) {
            (0, _) => format!(
                "{} downloaded · {speed}",
                format_bytes(self.downloaded_bytes)
            ),
            (_, Some(eta)) => format!(
                "{} / {} · {:.0}% · {} · ETA {}",
                format_bytes(self.downloaded_bytes),
                format_bytes(self.total_bytes),
                self.percent(),
                speed,
                format_eta(eta)
            ),
            (_, None) => format!(
                "{} / {} · {:.0}% · {}",
                format_bytes(self.downloaded_bytes),
                format_bytes(self.total_bytes),
                self.percent(),
                speed
            ),
        }
    }
}

/// What an ISO download ended with, posted as `WM_APP_DOWNLOAD_DONE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadOutcome {
    /// Finished; `bytes` is the final file size.
    Completed { bytes: u64 },
    /// Failed; the string is the error.
    Failed(String),
    /// Cancelled by the user.
    Cancelled,
}

impl DownloadOutcome {
    /// `true` when the download completed.
    pub fn is_success(&self) -> bool {
        matches!(self, DownloadOutcome::Completed { .. })
    }
}

/// Taskbar state for a finished download (Rufus clears the taskbar
/// progress on success, shows red on failure, yellow on cancel).
pub fn taskbar_state_for_download(outcome: &DownloadOutcome) -> TaskbarProgressState {
    match outcome {
        DownloadOutcome::Completed { .. } => TaskbarProgressState::NoProgress,
        DownloadOutcome::Failed(_) => TaskbarProgressState::Error,
        DownloadOutcome::Cancelled => TaskbarProgressState::Paused,
    }
}

/// Phase of the FIDO (download-Windows-ISO) flow, posted as
/// `WM_APP_FIDO_PROGRESS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FidoPhase {
    /// Validating the FIDO URL.
    Checking,
    /// Downloading the FIDO PowerShell script.
    DownloadingScript,
    /// The script is running (user picks a Windows version there).
    #[cfg(windows)]
    RunningScript,
    /// Script launched; waiting for the ISO choice on its pipe.
    #[cfg(windows)]
    WaitingForIsoChoice,
    /// Script launched successfully.
    #[cfg(windows)]
    Done,
    /// The flow failed; `FidoProgress::detail` is the error.
    Failed,
}

impl FidoPhase {
    /// Short status text for this FIDO phase, shown in the UI.
    pub fn label(self) -> &'static str {
        match self {
            FidoPhase::Checking => "Checking for FIDO…",
            FidoPhase::DownloadingScript => "Downloading FIDO script…",
            #[cfg(windows)]
            FidoPhase::RunningScript => "Running FIDO — choose a Windows version…",
            #[cfg(windows)]
            FidoPhase::WaitingForIsoChoice => "Waiting for ISO selection…",
            #[cfg(windows)]
            FidoPhase::Done => "FIDO finished",
            FidoPhase::Failed => "FIDO failed",
        }
    }
}

/// One FIDO progress report (`WM_APP_FIDO_PROGRESS`). `detail` is
/// the script URL while downloading, the script path while running,
/// or the error message when failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FidoProgress {
    pub phase: FidoPhase,
    pub detail: String,
}

impl FidoProgress {
    /// One-line status text: the phase label plus its detail, when any.
    pub fn display_text(&self) -> String {
        if self.detail.is_empty() {
            self.phase.label().to_string()
        } else {
            format!("{} {}", self.phase.label(), self.detail)
        }
    }
}

/// One speed-test progress report (`WM_APP_SPEED_TEST_PROGRESS`),
/// straight from the core progress callback (0.0–0.5 Writing,
/// 0.5–1.0 Reading).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedTestProgressMsg {
    pub progress: f64,
    pub phase: SpeedTestPhase,
}

/// Speed-test result (`WM_APP_SPEED_TEST_DONE`): exactly one of
/// `result` / `error` is set.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeedTestDoneMsg {
    pub result: Option<SpeedResult>,
    pub error: Option<String>,
}

impl SpeedTestDoneMsg {
    /// `true` when the speed test produced a result (no error).
    pub fn is_success(&self) -> bool {
        self.result.is_some()
    }

    /// One line for the status area: the core summary on success
    /// (`Write … MiB/s · Read … MiB/s · …`), the error on failure.
    pub fn display_text(&self) -> String {
        match (&self.result, &self.error) {
            (Some(r), _) => r.summary(),
            (None, Some(e)) => format!("Speed test failed: {e}"),
            (None, None) => "Speed test finished".to_string(),
        }
    }
}

/// One line for the status area from the core speed-test UI state
/// (`SpeedTestUiState::display_text`): `Writing test file… 25%`,
/// then the `Write … MiB/s · Read … MiB/s · …` summary.
pub fn speed_test_progress_text(state: &SpeedTestUiState) -> String {
    state.display_text()
}

// ---------------------------------------------------------------------------
// Selection dialog — Rufus `SelectionDialog` (stdlg.c).
// ---------------------------------------------------------------------------

/// One choice in a Rufus selection dialog (`selection_dialog_options_t`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(windows)]
pub struct SelectionChoice {
    pub label: String,
    pub enabled: bool,
}

/// Rufus `SelectionDialog` returns a *bitmask* of the selected choices
/// (bit `i` = choice `i`), or `-1` on cancel. Build the bitmask from the
/// selected indices.
pub fn selection_bitmask(selected: &[usize]) -> u32 {
    let mut mask = 0u32;
    for &i in selected {
        if i < 32 {
            mask |= 1 << i;
        }
    }
    mask
}

/// Inverse of the bitmask for the single-choice case Rufus uses in
/// `GetEditions`: `wininst_index = _log2(SelectionDialog(...))` — the
/// index of the single set bit, or `-1` when nothing/cancel.
pub fn selection_single_index(mask: u32) -> i32 {
    if mask == 0 || mask & (mask - 1) != 0 {
        return -1;
    }
    mask.trailing_zeros() as i32
}

/// Local error type for the `#[cfg(windows)]` items (see `darkmode_ext.rs`
/// for why this is a local stand-in for `KalabootError`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(windows)]
pub enum DialogsExtError {
    Unsupported(&'static str),
    Win32(u32),
}

#[cfg(windows)]
impl std::fmt::Display for DialogsExtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DialogsExtError::Unsupported(what) => write!(f, "unsupported: {what}"),
            DialogsExtError::Win32(code) => write!(f, "Win32 error {code}"),
        }
    }
}

#[cfg(windows)]
impl std::error::Error for DialogsExtError {}

#[cfg(windows)]
mod win32_impl {
    use super::*;
    use crate::dialogs::{show_list, show_selection, show_update_policy};
    use crate::i18n::{t, t1, Lang};
    use crate::theme::{Theme, VERSION};
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    use windows::core::{HRESULT, PCSTR, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, GetLastError, BOOL, HANDLE, HWND, LPARAM, WPARAM,
    };
    use windows::Win32::System::Com::{CoCreateGuid, CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::System::Registry::{
        RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_DWORD, REG_QWORD,
        RRF_RT_REG_DWORD, RRF_RT_REG_QWORD,
    };
    use windows::Win32::System::Threading::{PROCESS_INFORMATION, STARTUPINFOW};
    use windows::Win32::UI::Controls::{
        BS_SPLITBUTTON, TTDT_AUTOPOP, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_SETDELAYTIME,
        TTM_SETMAXTIPWIDTH, TTS_ALWAYSTIP, TTTOOLINFOW,
    };
    use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList, TBPFLAG};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, GetWindowLongPtrW, IsWindow, MessageBoxW, PostMessageW, SendMessageW,
        SetWindowLongPtrW, SetWindowPos, GWL_STYLE, IDYES, MB_ICONERROR, MB_ICONQUESTION,
        MB_ICONWARNING, MB_OK, MB_YESNO, SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, WINDOW_STYLE,
        WS_EX_TOPMOST, WS_POPUP,
    };

    // `urlmon.dll` `URLDownloadToFileW` — the `windows` 0.58 feature
    // set in this crate does not include `Win32_System_Com_Urlmon`,
    // so the import is declared directly (Rufus links urlmon the
    // same way for its downloader).
    #[link(name = "urlmon")]
    extern "system" {
        fn URLDownloadToFileW(
            pcaller: *mut c_void,
            szurl: PCWSTR,
            szfilename: PCWSTR,
            dwreserved: u32,
            lpfncb: *mut c_void,
        ) -> HRESULT;
    }

    /// Run a command line synchronously and return its exit code
    /// (Rufus `run_command`-style helper used by the Win-To-Go /
    /// `bcdboot` / `bcdedit` / `format.com` steps). Shared by
    /// `crate::wue_ext` so the `CreateProcessW` import is declared
    /// exactly once. Returns the process exit code, or a Win32 error.
    pub fn run_command(command: &str) -> Result<i32, DialogsExtError> {
        use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
        let mut cmd_w: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let si = STARTUPINFOW {
                cb: std::mem::size_of::<STARTUPINFOW>() as u32,
                ..Default::default()
            };
            let mut pi = PROCESS_INFORMATION::default();
            let ok = CreateProcessW(
                PCWSTR::null(),
                PWSTR(cmd_w.as_mut_ptr()),
                std::ptr::null(),
                std::ptr::null(),
                BOOL(0),
                0,
                std::ptr::null(),
                PCWSTR::null(),
                &si,
                &mut pi,
            );
            if !ok.as_bool() {
                return Err(DialogsExtError::Win32(GetLastError().0));
            }
            let _ = WaitForSingleObject(pi.hProcess, u32::MAX);
            let mut code = 0u32;
            let _ = GetExitCodeProcess(pi.hProcess, &mut code);
            let _ = CloseHandle(pi.hProcess);
            let _ = CloseHandle(pi.hThread);
            Ok(code as i32)
        }
    }

    // `kernel32.dll` `CreateProcessW` — the `windows` 0.58 import is
    // gated behind the `Win32_Security` feature (not enabled here),
    // so the import is declared directly.
    //
    // The named-pipe functions below are in the same boat: the
    // `Win32_System_Pipes` feature is not enabled, so
    // `CreateNamedPipeA` / `PeekNamedPipe` / `ReadFile` are declared
    // directly (Rufus `DownloadISOThread`, `net.c`, uses them for
    // the FIDO pipe).
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateProcessW(
            lpapplicationname: PCWSTR,
            lpcommandline: PWSTR,
            lpprocessattributes: *const c_void,
            lpthreadattributes: *const c_void,
            binherithandles: BOOL,
            dwcreationflags: u32,
            lpenvironment: *const c_void,
            lpcurrentdirectory: PCWSTR,
            lpstartupinfo: *const STARTUPINFOW,
            lpprocessinformation: *mut PROCESS_INFORMATION,
        ) -> BOOL;
        fn CreateNamedPipeA(
            lpname: PCSTR,
            dwopenmode: u32,
            dwpipe_mode: u32,
            nmaxinstances: u32,
            noutbuffersize: u32,
            ninbuffersize: u32,
            ndefaulttimeout: u32,
            lpsecurityattributes: *const c_void,
        ) -> HANDLE;
        fn PeekNamedPipe(
            hnamedpipe: HANDLE,
            lpbuffer: *mut c_void,
            nbuffersize: u32,
            lpbytesread: *mut u32,
            lptotalbytesavail: *mut u32,
            lpbytesleftthismessage: *mut u32,
        ) -> BOOL;
        fn ReadFile(
            hfile: HANDLE,
            lpbuffer: *mut c_void,
            nnumberofbytestoread: u32,
            lpnumberofbytesread: *mut u32,
            lpoverlapped: *mut c_void,
        ) -> BOOL;
    }

    /// `PIPE_ACCESS_INBOUND` — the FIDO pipe is server-read-only.
    const PIPE_ACCESS_INBOUND: u32 = 0x0000_0001;
    /// `PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT`
    /// (Rufus `DownloadISOThread` creates a message-mode pipe).
    const PIPE_TYPE_MESSAGE: u32 = 0x0000_0004;
    const PIPE_READMODE_MESSAGE: u32 = 0x0000_0002;
    const PIPE_WAIT: u32 = 0x0000_0000;
    /// `PIPE_UNLIMITED_INSTANCES`.
    const PIPE_UNLIMITED_INSTANCES: u32 = 255;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Post a boxed payload to the main window (this module's
    /// convention: payload in WPARAM — see `take_fido_outcome`).
    fn post_boxed<T>(hwnd: HWND, msg: u32, payload: T) {
        let boxed = Box::new(payload);
        unsafe {
            let _ = PostMessageW(hwnd, msg, WPARAM(Box::into_raw(boxed) as usize), LPARAM(0));
        }
    }

    /// Rufus `CreateTooltipEx`: create a tooltip window for `control`
    /// (subclassed, always-tip) and add the tool with `TTM_ADDTOOLW`.
    /// Returns the tooltip `HWND`. Rufus keeps one tooltip per control in
    /// its `ttlist` and subclasses it with `TooltipCallback` (max width
    /// `150 * fScale`, auto-pop delay from `spec`).
    pub fn create_tooltip(
        parent: HWND,
        control: HWND,
        spec: &TooltipSpec,
        scale: f32,
    ) -> Result<HWND, DialogsExtError> {
        unsafe {
            // "tooltips_class32" is the TOOLTIPS_CLASS window class.
            // windows 0.58: CreateWindowExW returns Result<HWND>.
            let class = wide("tooltips_class32");
            let tip = CreateWindowExW(
                WS_EX_TOPMOST,
                windows::core::PCWSTR(class.as_ptr()),
                windows::core::PCWSTR::null(),
                WS_POPUP | WINDOW_STYLE(TTS_ALWAYSTIP),
                0,
                0,
                0,
                0,
                parent,
                None,
                None,
                None,
            )
            .map_err(|e| DialogsExtError::Win32(e.code().0 as u32))?;
            let text = wide(&spec.message);
            let info = TTTOOLINFOW {
                cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
                uFlags: TTF_IDISHWND | TTF_SUBCLASS,
                hwnd: parent,
                uId: control.0 as usize,
                lpszText: windows::core::PWSTR(text.as_ptr() as *mut u16),
                ..Default::default()
            };
            let _ = SendMessageW(
                tip,
                TTM_ADDTOOLW,
                windows::Win32::Foundation::WPARAM(0),
                windows::Win32::Foundation::LPARAM(&info as *const _ as isize),
            );
            let _ = SendMessageW(
                tip,
                TTM_SETMAXTIPWIDTH,
                windows::Win32::Foundation::WPARAM(0),
                windows::Win32::Foundation::LPARAM(tooltip_max_width(scale) as isize),
            );
            if let Some(ms) = tooltip_autopop_ms(spec) {
                let _ = SendMessageW(
                    tip,
                    TTM_SETDELAYTIME,
                    windows::Win32::Foundation::WPARAM(TTDT_AUTOPOP as usize),
                    windows::Win32::Foundation::LPARAM(ms as isize),
                );
            }
            Ok(tip)
        }
    }

    /// Rufus `PopTooltip`: `TTM_POP` on the tooltip of `control`.
    /// The tooltip `HWND` must come from [`create_tooltip`].
    pub fn pop_tooltip(tip: HWND) {
        unsafe {
            const TTM_POP: u32 = 0x41C;
            let _ = SendMessageW(
                tip,
                TTM_POP,
                windows::Win32::Foundation::WPARAM(0),
                windows::Win32::Foundation::LPARAM(0),
            );
        }
    }

    // ------------------------------------------------------------------
    // Taskbar progress — Rufus `CreateTaskbarList` /
    // `SetTaskbarProgressState` / `SetTaskbarProgressValue` (stdlg.c).
    // ------------------------------------------------------------------

    /// An `ITaskbarList3` handle (Rufus `ptbl`, created once by
    /// `CreateTaskbarList` with `CoCreateInstance(CLSID_TaskbarList)`
    /// + `HrInit`). The COM pointer is not `Send`/`Sync`, so it lives
    ///   in a thread-local (the UI thread owns all taskbar calls, like
    ///   Rufus).
    pub struct TaskbarListHandle {
        inner: ITaskbarList3,
    }

    impl TaskbarListHandle {
        /// Create + initialise the taskbar list.
        pub fn new() -> Result<TaskbarListHandle, DialogsExtError> {
            unsafe {
                let list: ITaskbarList3 =
                    CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)
                        .map_err(|e| DialogsExtError::Win32(e.code().0 as u32))?;
                list.HrInit()
                    .map_err(|e| DialogsExtError::Win32(e.code().0 as u32))?;
                Ok(TaskbarListHandle { inner: list })
            }
        }

        /// `ITaskbarList3::SetProgressState`.
        pub fn set_state(
            &self,
            hwnd: HWND,
            state: TaskbarProgressState,
        ) -> Result<(), DialogsExtError> {
            unsafe {
                self.inner
                    .SetProgressState(hwnd, TBPFLAG(state.raw() as i32))
                    .map_err(|e| DialogsExtError::Win32(e.code().0 as u32))
            }
        }

        /// `ITaskbarList3::SetProgressValue`.
        pub fn set_value(
            &self,
            hwnd: HWND,
            completed: u64,
            total: u64,
        ) -> Result<(), DialogsExtError> {
            unsafe {
                self.inner
                    .SetProgressValue(hwnd, completed, total)
                    .map_err(|e| DialogsExtError::Win32(e.code().0 as u32))
            }
        }
    }

    thread_local! {
        static TASKBAR: RefCell<Option<TaskbarListHandle>> = const { RefCell::new(None) };
    }

    /// Lazily create the thread-local taskbar list (UI thread only)
    /// and run `f` with it (`None` when creation failed — e.g. no
    /// Explorer shell — so the caller can carry on without a
    /// taskbar, like Rufus with a null `ptbl`).
    fn with_taskbar<R>(f: impl FnOnce(Option<&TaskbarListHandle>) -> R) -> R {
        TASKBAR.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                *slot = TaskbarListHandle::new().ok();
            }
            f(slot.as_ref())
        })
    }

    /// Rufus `SetTaskbarProgressState` + `SetTaskbarProgressValue` in
    /// one call: set the state, then the value. The taskbar list is
    /// created lazily on first use and kept for the process lifetime
    /// (UI thread only). Returns an error only when the taskbar list
    /// cannot be created at all (e.g. no Explorer shell). Called
    /// from `crate::taskbar::win::set_progress` on every progress
    /// update, so the stdlg.c taskbar port drives the real taskbar.
    pub fn set_taskbar_progress(
        hwnd: HWND,
        state: TaskbarProgressState,
        completed: u64,
        total: u64,
    ) -> Result<(), DialogsExtError> {
        set_taskbar_state(hwnd, state)?;
        // Clamp the value the same way `UpdateProgress` clamps the
        // percent (see `taskbar_progress_fraction`).
        let fraction = taskbar_progress_fraction(completed, total);
        let completed = (fraction * total as f64) as u64;
        with_taskbar(|tb| match tb {
            Some(tb) => tb.set_value(hwnd, completed, total),
            None => Err(DialogsExtError::Unsupported(
                "ITaskbarList3 unavailable (CoCreateInstance failed)",
            )),
        })
    }

    /// Convenience: set only the taskbar state (no value change).
    /// Used by the main window when a download finishes (the state
    /// comes from `taskbar_state_for_download`).
    pub fn set_taskbar_state(
        hwnd: HWND,
        state: TaskbarProgressState,
    ) -> Result<(), DialogsExtError> {
        with_taskbar(|tb| match tb {
            Some(tb) => tb.set_state(hwnd, state),
            None => Err(DialogsExtError::Unsupported(
                "ITaskbarList3 unavailable (CoCreateInstance failed)",
            )),
        })
    }

    // ------------------------------------------------------------------
    // Downloader — Rufus `DownloadToFileOrBuffer` (net.c), via urlmon.
    // ------------------------------------------------------------------

    static DOWNLOAD_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_download_path() -> PathBuf {
        let n = DOWNLOAD_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("kalaboot-dl-{}-{n}.tmp", std::process::id()))
    }

    /// Download `url` to `path` (Rufus `DownloadToFileOrBuffer` to a
    /// file). The file is created even on a failed download — callers
    /// that need an all-or-nothing result should check the return
    /// value and delete the file on error.
    pub fn download_to_file(url: &str, path: &Path) -> Result<(), DialogsExtError> {
        unsafe {
            let u = wide(url);
            let f = wide(&path.to_string_lossy());
            let hr = URLDownloadToFileW(
                std::ptr::null_mut(),
                PCWSTR(u.as_ptr()),
                PCWSTR(f.as_ptr()),
                0,
                std::ptr::null_mut(),
            );
            if hr.is_ok() {
                Ok(())
            } else {
                Err(DialogsExtError::Win32(hr.0 as u32))
            }
        }
    }

    /// Download `url` into memory (Rufus `DownloadToFileOrBuffer` to
    /// a buffer, via a temp file that is deleted afterwards).
    pub fn download_to_buffer(url: &str) -> Result<Vec<u8>, DialogsExtError> {
        let tmp = temp_download_path();
        let r = download_to_file(url, &tmp);
        let data = std::fs::read(&tmp);
        let _ = std::fs::remove_file(&tmp);
        r?;
        data.map_err(|e| DialogsExtError::Win32(e.raw_os_error().unwrap_or(0) as u32))
    }

    /// Rufus `IsDownloadable`: a URL is downloadable when the file can
    /// actually be fetched. The FIDO / bootloader files are a few KiB,
    /// so a real download is the honest check (no HEAD-only shortcut).
    pub fn is_downloadable(url: &str) -> bool {
        download_to_buffer(url).is_ok()
    }

    /// Rufus `app_data_dir / FILES_DIR`: `%LOCALAPPDATA%\KalaBoot\files`
    /// (created on demand). Bootloader downloads are cached here so a
    /// file is only fetched once.
    pub fn download_cache_dir() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let dir = base.join("KalaBoot").join("files");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    // ------------------------------------------------------------------
    // Registry settings — Rufus `ReadSetting*` / `WriteSetting*`
    // (`registry.c`), KalaBoot's own key `HKCU\Software\KalaBoot`.
    // ------------------------------------------------------------------

    const SETTINGS_KEY: &str = "Software\\KalaBoot";

    fn reg_get_dword(subkey: &str, name: &str) -> Option<u32> {
        unsafe {
            let key = wide(subkey);
            let vname = wide(name);
            let mut data: u32 = 0;
            let mut size = std::mem::size_of::<u32>() as u32;
            let status = RegGetValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(vname.as_ptr()),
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

    fn reg_set_dword(subkey: &str, name: &str, value: u32) -> bool {
        unsafe {
            let key = wide(subkey);
            let vname = wide(name);
            let status = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(vname.as_ptr()),
                REG_DWORD.0,
                Some(&value as *const _ as *const c_void),
                std::mem::size_of::<u32>() as u32,
            );
            status.0 == 0
        }
    }

    fn reg_get_qword(subkey: &str, name: &str) -> Option<u64> {
        unsafe {
            let key = wide(subkey);
            let vname = wide(name);
            let mut data: u64 = 0;
            let mut size = std::mem::size_of::<u64>() as u32;
            let status = RegGetValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(vname.as_ptr()),
                RRF_RT_REG_QWORD,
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

    fn reg_set_qword(subkey: &str, name: &str, value: u64) -> bool {
        unsafe {
            let key = wide(subkey);
            let vname = wide(name);
            let status = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(vname.as_ptr()),
                REG_QWORD.0,
                Some(&value as *const _ as *const c_void),
                std::mem::size_of::<u64>() as u32,
            );
            status.0 == 0
        }
    }

    /// Current Unix time (seconds). Used for the update-check schedule.
    pub fn now_unix() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    /// Load the update policy + beta flag (`SETTING_UPDATE_INTERVAL` /
    /// `SETTING_INCLUDE_BETAS`). Defaults to Daily / no betas, like Rufus.
    pub fn load_update_settings() -> (UpdatePolicy, bool) {
        let interval = reg_get_dword(SETTINGS_KEY, "UpdateInterval")
            .map(|v| v as i64)
            .unwrap_or(86_400);
        let betas = reg_get_dword(SETTINGS_KEY, "IncludeBetas").unwrap_or(0) != 0;
        (UpdatePolicy::from_interval_secs(interval), betas)
    }

    /// Save the update policy + beta flag. `Never` is stored as
    /// `0xFFFFFFFF` (the same bits as Rufus' `-1` item data).
    pub fn save_update_settings(policy: UpdatePolicy, include_betas: bool) {
        let raw = match policy {
            UpdatePolicy::Never => u32::MAX,
            _ => policy.interval_secs().unwrap_or(86_400) as u32,
        };
        reg_set_dword(SETTINGS_KEY, "UpdateInterval", raw);
        reg_set_dword(SETTINGS_KEY, "IncludeBetas", include_betas as u32);
    }

    /// Load the persisted WARNING-dialog suppression flag
    /// (`SuppressWarning`, next to the update settings above).
    /// Defaults to `false` — the warning shows. Set when the user
    /// checks "Do not show this message again" in the warning
    /// dialog (`dialogs.rs` `show_warning`); Rufus suppresses its
    /// notification the same way.
    pub fn load_warning_suppressed() -> bool {
        reg_get_dword(SETTINGS_KEY, "SuppressWarning").unwrap_or(0) != 0
    }

    /// Persist the WARNING-dialog suppression flag. `true` means
    /// later writes skip the warning dialog entirely.
    pub fn save_warning_suppressed(suppressed: bool) {
        reg_set_dword(SETTINGS_KEY, "SuppressWarning", suppressed as u32);
    }

    /// Unix time of the last update check (0 = never).
    pub fn load_last_update_check() -> u64 {
        reg_get_qword(SETTINGS_KEY, "LastUpdateCheck").unwrap_or(0)
    }

    /// Record the Unix time of an update check.
    pub fn save_last_update_check(now: u64) {
        reg_set_qword(SETTINGS_KEY, "LastUpdateCheck", now);
    }

    // ------------------------------------------------------------------
    // Notifications — Rufus `Notification` (rufus.c), MessageBoxW.
    // ------------------------------------------------------------------

    fn message_box(parent: HWND, lang: Lang, title_key: &str, message: &str, style: u32) -> i32 {
        unsafe {
            let cap = wide(t(lang, title_key));
            let msg = wide(message);
            // MESSAGEBOX_STYLE is a newtype; rebuild it from the raw bits.
            let style = windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE(style);
            MessageBoxW(parent, PCWSTR(msg.as_ptr()), PCWSTR(cap.as_ptr()), style).0
        }
    }

    /// Error/info notification (`MB_OK | MB_ICONERROR`).
    pub fn notify_ok(parent: HWND, lang: Lang, title_key: &str, message: &str) {
        let _ = message_box(parent, lang, title_key, message, MB_OK.0 | MB_ICONERROR.0);
    }

    /// Yes/No question (`MB_YESNO | MB_ICONQUESTION`). `true` on Yes.
    pub fn notify_yes_no(parent: HWND, lang: Lang, title_key: &str, message: &str) -> bool {
        message_box(
            parent,
            lang,
            title_key,
            message,
            MB_YESNO.0 | MB_ICONQUESTION.0,
        ) == IDYES.0
    }

    /// Yes/No warning (`MB_YESNO | MB_ICONWARNING`). `true` on Yes.
    pub fn notify_warning_yes_no(parent: HWND, lang: Lang, title_key: &str, message: &str) -> bool {
        message_box(
            parent,
            lang,
            title_key,
            message,
            MB_YESNO.0 | MB_ICONWARNING.0,
        ) == IDYES.0
    }

    // ------------------------------------------------------------------
    // Update check — Rufus `CheckForUpdateThread` / `SetUpdateCheck`.
    // ------------------------------------------------------------------

    /// KalaBoot's own version file (Rufus equivalent:
    /// `https://rufus.ie/version.txt`). First line is the latest
    /// version number. The file does not exist yet (no release
    /// published) — until it does, the check reports `CheckFailed`
    /// and nothing else changes.
    pub const KALABOOT_VERSION_URL: &str = "https://kalaboot.org/version.txt";

    /// Download the version file and compare (runs on the caller's
    /// thread; use [`start_update_check`] from the UI thread).
    pub fn check_for_updates() -> UpdateCheckOutcome {
        match download_to_buffer(KALABOOT_VERSION_URL) {
            Ok(data) => {
                let text = String::from_utf8_lossy(&data);
                let latest = text.lines().next().unwrap_or("").trim();
                if latest.is_empty() {
                    return UpdateCheckOutcome::CheckFailed("empty version file".to_string());
                }
                if is_newer_version(VERSION, latest) {
                    UpdateCheckOutcome::NewerAvailable(latest.to_string())
                } else {
                    UpdateCheckOutcome::UpToDate
                }
            }
            Err(e) => UpdateCheckOutcome::CheckFailed(e.to_string()),
        }
    }

    /// Run the update check on a worker thread and post the outcome
    /// (`WM_APP_UPDATE_CHECKED`, `WPARAM` = `Box<UpdateCheckOutcome>`)
    /// to `hwnd_main`.
    pub fn start_update_check(hwnd_main: HWND) {
        let main = hwnd_main.0 as usize;
        std::thread::spawn(move || {
            let outcome = check_for_updates();
            save_last_update_check(now_unix());
            let boxed = Box::new(outcome);
            let hwnd_main = HWND(main as *mut c_void);
            unsafe {
                let _ = PostMessageW(
                    hwnd_main,
                    WM_APP_UPDATE_CHECKED,
                    WPARAM(Box::into_raw(boxed) as usize),
                    LPARAM(0),
                );
            }
        });
    }

    /// Recover the outcome posted by [`start_update_check`]. Takes
    /// ownership (the box is freed exactly once, here).
    ///
    /// # Safety
    /// `wparam` must be a `Box<UpdateCheckOutcome>` posted with
    /// `WM_APP_UPDATE_CHECKED` by this module.
    pub unsafe fn take_update_outcome(wparam: WPARAM) -> Box<UpdateCheckOutcome> {
        Box::from_raw(wparam.0 as *mut UpdateCheckOutcome)
    }

    // ------------------------------------------------------------------
    // FIDO — Rufus `CheckForFidoThread` / `SetFidoCheck` (stdlg.c).
    // ------------------------------------------------------------------

    /// Rufus `SetFidoCheck`: PowerShell is present when
    /// `HKLM\SOFTWARE\Microsoft\PowerShell\3\Install` (or `\1`) is 1.
    pub fn powershell_present() -> bool {
        for key in [
            "SOFTWARE\\Microsoft\\PowerShell\\3",
            "SOFTWARE\\Microsoft\\PowerShell\\1",
        ] {
            unsafe {
                let k = wide(key);
                let n = wide("Install");
                let mut data: u32 = 0;
                let mut size = std::mem::size_of::<u32>() as u32;
                let status = RegGetValueW(
                    HKEY_LOCAL_MACHINE,
                    PCWSTR(k.as_ptr()),
                    PCWSTR(n.as_ptr()),
                    RRF_RT_REG_DWORD,
                    None,
                    Some(&mut data as *mut _ as *mut c_void),
                    Some(&mut size),
                );
                if status.0 == 0 && data == 1 {
                    return true;
                }
            }
        }
        false
    }

    fn count_non_empty_lines(data: &[u8]) -> usize {
        String::from_utf8_lossy(data)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count()
    }

    /// Turn the SELECT button into a split button (Rufus
    /// `CheckForFidoThread`: `BS_SPLITBUTTON` on `IDC_SELECT`).
    fn set_split_button(btn: HWND) {
        unsafe {
            let style = GetWindowLongPtrW(btn, GWL_STYLE);
            let _ = SetWindowLongPtrW(btn, GWL_STYLE, style | BS_SPLITBUTTON as isize);
            let _ = SetWindowPos(
                btn,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
            );
        }
    }

    /// Rufus `SetFidoCheck` + `CheckForFidoThread`: when FIDO is
    /// available (PowerShell present, update checks enabled), spawn
    /// the background check. It downloads `sbat_level.txt`,
    /// `sb_active.txt`, `sb_revoked.txt` and `Fido.ver`, validates the
    /// FIDO URL, and posts a [`FidoCheckOutcome`] as
    /// `WM_APP_FIDO_READY` (`WPARAM` = `Box<FidoCheckOutcome>`). When
    /// a downloadable FIDO URL is found the SELECT button becomes a
    /// split button. Returns `false` when the check was not started
    /// (FIDO unavailable — see [`fido_availability`]).
    pub fn start_fido_check(
        hwnd_main: HWND,
        select_btn: HWND,
        update_interval_secs: i64,
        appstore_version: bool,
    ) -> bool {
        if fido_availability(powershell_present(), update_interval_secs, appstore_version)
            != FidoAvailability::Available
        {
            return false;
        }
        let main = hwnd_main.0 as usize;
        let select = select_btn.0 as usize;
        std::thread::spawn(move || {
            let hwnd_main = HWND(main as *mut c_void);
            let select_btn = HWND(select as *mut c_void);
            let mut outcome = FidoCheckOutcome::default();
            let urls = [
                "https://rufus.ie/sbat_level.txt",
                "https://rufus.ie/sb_active.txt",
                "https://rufus.ie/sb_revoked.txt",
            ];
            let mut counts = [0usize; 3];
            for (i, url) in urls.iter().enumerate() {
                if let Ok(data) = download_to_buffer(url) {
                    counts[i] = count_non_empty_lines(&data);
                }
            }
            outcome.sbat_lines = counts[0];
            outcome.sb_active_lines = counts[1];
            outcome.sb_revoked_lines = counts[2];
            if let Ok(ver) = download_to_buffer(RUFUS_FIDO_VER_URL) {
                if let Some(url) = parse_fido_ver(&String::from_utf8_lossy(&ver), FIDO_VERSION) {
                    if fido_url_is_valid(&url) && is_downloadable(&url) {
                        outcome.fido_url = Some(url);
                    }
                }
            }
            let has_url = outcome.fido_url.is_some();
            let boxed = Box::new(outcome);
            unsafe {
                let _ = PostMessageW(
                    hwnd_main,
                    WM_APP_FIDO_READY,
                    WPARAM(Box::into_raw(boxed) as usize),
                    LPARAM(0),
                );
                if has_url {
                    set_split_button(select_btn);
                }
            }
        });
        true
    }

    /// Recover the outcome posted by [`start_fido_check`]. Takes
    /// ownership (the box is freed exactly once, here).
    ///
    /// # Safety
    /// `wparam` must be a `Box<FidoCheckOutcome>` posted with
    /// `WM_APP_FIDO_READY` by this module.
    pub unsafe fn take_fido_outcome(wparam: WPARAM) -> Box<FidoCheckOutcome> {
        Box::from_raw(wparam.0 as *mut FidoCheckOutcome)
    }

    // ------------------------------------------------------------------
    // Download / FIDO / speed-test progress wiring — worker threads
    // that post to the main window (see the pure types above).
    // ------------------------------------------------------------------

    /// Download `url` to `dest` on the calling thread, posting
    /// `WM_APP_DOWNLOAD_PROGRESS` (`Box<DownloadProgress>`) per
    /// progress report and `WM_APP_DOWNLOAD_DONE`
    /// (`Box<DownloadOutcome>`) at the end (Rufus shows bootloader
    /// downloads in the main-window progress bar, `net.c`). The UI
    /// thread only renders; it never blocks on the network. The
    /// outcome is also returned, so synchronous callers
    /// ([`boot_check_download`]) can map it directly instead of
    /// waiting for the message. One log line records the finished
    /// download: the final progress line, the outcome, and the
    /// taskbar state the main window applies for it (see
    /// [`taskbar_state_for_download`]).
    fn download_with_progress(
        hwnd_main: HWND,
        url: &str,
        dest: &Path,
        user_agent: &str,
    ) -> DownloadOutcome {
        let started = std::time::Instant::now();
        let mut last = DownloadProgress {
            downloaded_bytes: 0,
            total_bytes: 0,
            bytes_per_sec: 0.0,
        };
        let transport = kalaboot_core::net::default_transport();
        let res = kalaboot_core::net::download_resumable(
            transport.as_ref(),
            url,
            dest,
            user_agent,
            None,
            None,
            &mut |downloaded, total| {
                let elapsed = started.elapsed().as_secs_f64();
                let p = DownloadProgress {
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                    bytes_per_sec: if elapsed > 0.0 {
                        downloaded as f64 / elapsed
                    } else {
                        0.0
                    },
                };
                last = p;
                post_boxed(hwnd_main, WM_APP_DOWNLOAD_PROGRESS, p);
            },
        );
        let outcome = match res {
            Ok(o) => DownloadOutcome::Completed {
                bytes: o.total_bytes,
            },
            Err(e) => DownloadOutcome::Failed(e),
        };
        // The main window went away mid-download (the user closed the
        // app while the worker was still fetching): the download is
        // abandoned, not finished — report it as cancelled so no
        // caller treats the partial file as a finished download.
        let outcome = if unsafe { IsWindow(hwnd_main).as_bool() } {
            outcome
        } else {
            DownloadOutcome::Cancelled
        };
        crate::startup::startup_log(&format!(
            "download finished: {} — {:?} (taskbar {:?})",
            last.display_text(),
            outcome,
            taskbar_state_for_download(&outcome)
        ));
        post_boxed(hwnd_main, WM_APP_DOWNLOAD_DONE, outcome.clone());
        outcome
    }

    /// Download a file (an ISO) on a worker thread with progress,
    /// resuming a partial file when one exists (core
    /// `download_resumable`). Progress and the outcome are posted by
    /// [`download_with_progress`]; this thread only keeps the UI
    /// thread free. Called from [`start_fido_download`] when the
    /// FIDO pipe delivers an ISO URL; the main window can also call
    /// it directly for any other ISO download.
    pub fn start_iso_download(hwnd_main: HWND, url: String, dest: PathBuf, user_agent: String) {
        let main = hwnd_main.0 as usize;
        std::thread::spawn(move || {
            let hwnd = HWND(main as *mut c_void);
            let _ = download_with_progress(hwnd, &url, &dest, &user_agent);
        });
    }

    /// Run the USB speed test on a worker thread (never the UI
    /// thread — a 64 MiB write+read blocks for seconds on a slow
    /// stick). Posts `WM_APP_SPEED_TEST_PROGRESS`
    /// (`Box<SpeedTestProgressMsg>`) per core progress callback and
    /// `WM_APP_SPEED_TEST_DONE` (`Box<SpeedTestDoneMsg>`) at the
    /// end. `dir` is the formatted volume: the core test creates
    /// its temp file there and deletes it afterwards.
    pub fn start_speed_test(
        hwnd_main: HWND,
        dir: PathBuf,
        config: kalaboot_core::speed::SpeedTestConfig,
    ) {
        let main = hwnd_main.0 as usize;
        std::thread::spawn(move || {
            let hwnd = HWND(main as *mut c_void);
            let result = kalaboot_core::speed::run_speed_test_with_progress(
                &dir,
                config,
                |progress, phase| {
                    post_boxed(
                        hwnd,
                        WM_APP_SPEED_TEST_PROGRESS,
                        SpeedTestProgressMsg { progress, phase },
                    );
                },
            );
            let msg = match result {
                Ok(r) => SpeedTestDoneMsg {
                    result: Some(r),
                    error: None,
                },
                Err(e) => SpeedTestDoneMsg {
                    result: None,
                    error: Some(e.to_string()),
                },
            };
            post_boxed(hwnd, WM_APP_SPEED_TEST_DONE, msg);
        });
    }

    /// Download + launch the FIDO script on a worker thread with
    /// phase progress (`WM_APP_FIDO_PROGRESS`,
    /// `Box<FidoProgress>`): Checking → DownloadingScript →
    /// RunningScript → WaitingForIsoChoice → Done, or Failed with
    /// the error. This is Rufus `DownloadISOThread` (`net.c`): the
    /// script is launched with `-PipeName <guid>` on a GUID-named
    /// pipe this thread creates; when the script exits, the thread
    /// reads the chosen ISO URL off the pipe (core
    /// `parse_fido_pipe_output`) and starts the ISO download with
    /// [`start_iso_download`]. The fire-and-forget
    /// [`run_fido_download`] stays for callers that do not need
    /// progress (it launches without a pipe).
    pub fn start_fido_download(hwnd_main: HWND, fido_url: String) {
        let main = hwnd_main.0 as usize;
        std::thread::spawn(move || {
            let hwnd = HWND(main as *mut c_void);
            let post_phase = |phase: FidoPhase, detail: String| {
                post_boxed(hwnd, WM_APP_FIDO_PROGRESS, FidoProgress { phase, detail });
            };
            post_phase(FidoPhase::Checking, String::new());
            if !fido_url_is_valid(&fido_url) {
                post_phase(
                    FidoPhase::Failed,
                    "FIDO URL must start with https://github.com/pbatard/Fido".to_string(),
                );
                return;
            }
            post_phase(FidoPhase::DownloadingScript, fido_url.clone());
            // The pipe (Rufus `DownloadISOThread`): a GUID name so no
            // other process can guess it and spam the pipe.
            let pipe_name = fido_pipe_name();
            let pipe = match create_fido_pipe(&pipe_name) {
                Ok(pipe) => pipe,
                Err(e) => {
                    post_phase(FidoPhase::Failed, e.to_string());
                    return;
                }
            };
            // The fire-and-forget download+launch (run_fido_download)
            // does the download/write/spawn work with this pipe name;
            // the phases around it are this function's progress
            // reporting. The script path is the same temp file
            // run_fido_download writes (`Fido.ps1`).
            // `run_fido_download` returns the PowerShell process
            // handle: this thread waits for the script to exit (the
            // user picked an ISO, or dismissed FIDO) and then reads
            // the pipe — exactly like Rufus, which runs the script
            // synchronously and reads the pipe afterwards. Waiting
            // here is safe: this is a worker thread, never the UI
            // thread.
            let close_pipe = |pipe: usize| unsafe {
                let _ = CloseHandle(HANDLE(pipe as *mut c_void));
            };
            let handle = match run_fido_download(&fido_url, Some(&pipe_name)) {
                Ok(handle) => handle,
                Err(e) => {
                    close_pipe(pipe);
                    post_phase(FidoPhase::Failed, e.to_string());
                    return;
                }
            };
            post_phase(
                FidoPhase::RunningScript,
                std::env::temp_dir().join("Fido.ps1").display().to_string(),
            );
            post_phase(FidoPhase::WaitingForIsoChoice, String::new());
            unsafe {
                use windows::Win32::System::Threading::WaitForSingleObject;
                let _ = WaitForSingleObject(HANDLE(handle as *mut c_void), u32::MAX);
                let _ = CloseHandle(HANDLE(handle as *mut c_void));
            }
            let iso_url = read_fido_pipe_url(pipe);
            close_pipe(pipe);
            match iso_url {
                Some(iso_url) => {
                    // FIDO finished: the URL is the detail, and the
                    // ISO download starts at once (its own progress
                    // / done messages go to the main window).
                    post_phase(FidoPhase::Done, iso_url.clone());
                    let dest = iso_download_dest(&iso_url);
                    start_iso_download(hwnd, iso_url, dest, format!("KalaBoot/{VERSION}"));
                }
                None => {
                    // The user dismissed FIDO without choosing: the
                    // flow still finished, just with no ISO.
                    crate::startup::startup_log("FIDO finished without choosing an ISO.");
                    post_phase(FidoPhase::Done, String::new());
                }
            }
        });
    }

    /// Recover the progress posted by [`start_iso_download`]. Takes
    /// ownership (the box is freed exactly once, here).
    ///
    /// # Safety
    /// `wparam` must be a `Box<DownloadProgress>` posted with
    /// `WM_APP_DOWNLOAD_PROGRESS` by this module.
    pub unsafe fn take_download_progress(wparam: WPARAM) -> Box<DownloadProgress> {
        Box::from_raw(wparam.0 as *mut DownloadProgress)
    }

    /// Recover the outcome posted by [`start_iso_download`]. Takes
    /// ownership (the box is freed exactly once, here).
    ///
    /// # Safety
    /// `wparam` must be a `Box<DownloadOutcome>` posted with
    /// `WM_APP_DOWNLOAD_DONE` by this module.
    pub unsafe fn take_download_outcome(wparam: WPARAM) -> Box<DownloadOutcome> {
        Box::from_raw(wparam.0 as *mut DownloadOutcome)
    }

    /// Recover the progress posted by [`start_fido_download`]. Takes
    /// ownership (the box is freed exactly once, here).
    ///
    /// # Safety
    /// `wparam` must be a `Box<FidoProgress>` posted with
    /// `WM_APP_FIDO_PROGRESS` by this module.
    pub unsafe fn take_fido_progress(wparam: WPARAM) -> Box<FidoProgress> {
        Box::from_raw(wparam.0 as *mut FidoProgress)
    }

    /// Recover the progress posted by [`start_speed_test`]. Takes
    /// ownership (the box is freed exactly once, here).
    ///
    /// # Safety
    /// `wparam` must be a `Box<SpeedTestProgressMsg>` posted with
    /// `WM_APP_SPEED_TEST_PROGRESS` by this module.
    pub unsafe fn take_speed_test_progress(wparam: WPARAM) -> Box<SpeedTestProgressMsg> {
        Box::from_raw(wparam.0 as *mut SpeedTestProgressMsg)
    }

    /// Recover the outcome posted by [`start_speed_test`]. Takes
    /// ownership (the box is freed exactly once, here).
    ///
    /// # Safety
    /// `wparam` must be a `Box<SpeedTestDoneMsg>` posted with
    /// `WM_APP_SPEED_TEST_DONE` by this module.
    pub unsafe fn take_speed_test_done(wparam: WPARAM) -> Box<SpeedTestDoneMsg> {
        Box::from_raw(wparam.0 as *mut SpeedTestDoneMsg)
    }

    /// Launch a downloaded FIDO script with PowerShell (detached).
    /// `pipe_name` is the FIDO named pipe the script reports the
    /// chosen ISO URL on (`-PipeName <name>`, Rufus
    /// `DownloadISOThread`); `None` launches standalone (the script
    /// downloads the ISO itself). Returns the PowerShell process
    /// handle as a raw `usize` (the `HANDLE` value) so the caller can
    /// wait for the script to exit; the caller owns the handle and
    /// must close it with `CloseHandle` after waiting (or at once,
    /// when it does not wait — see [`run_fido_download`]). Closing
    /// the handle does NOT stop the script. Shared by
    /// [`run_fido_download`] and [`start_fido_download`] so the
    /// `CreateProcessW` call exists exactly once.
    fn spawn_fido_script(path: &Path, pipe_name: Option<&str>) -> Result<usize, DialogsExtError> {
        let mut cmd = format!(
            "powershell.exe -ExecutionPolicy Bypass -NoProfile -File \"{}\"",
            path.display()
        );
        if let Some(pipe_name) = pipe_name {
            cmd.push_str(&format!(" -PipeName {pipe_name}"));
        }
        let mut cmd_w: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let si = STARTUPINFOW {
                cb: std::mem::size_of::<STARTUPINFOW>() as u32,
                ..Default::default()
            };
            let mut pi = PROCESS_INFORMATION::default();
            let ok = CreateProcessW(
                PCWSTR::null(),
                PWSTR(cmd_w.as_mut_ptr()),
                std::ptr::null(),
                std::ptr::null(),
                BOOL(0),
                0,
                std::ptr::null(),
                PCWSTR::null(),
                &si,
                &mut pi,
            );
            if !ok.as_bool() {
                return Err(DialogsExtError::Win32(
                    windows::Win32::Foundation::GetLastError().0,
                ));
            }
            let _ = CloseHandle(pi.hThread);
            // hProcess deliberately NOT closed: the caller owns it.
            Ok(pi.hProcess.0 as usize)
        }
    }

    /// Download the FIDO PowerShell script to a temp file and launch
    /// it with `powershell.exe -ExecutionPolicy Bypass -NoProfile
    /// -File`. The URL is validated first (must start with
    /// `https://github.com/pbatard/Fido`). `pipe_name` is the FIDO
    /// named pipe the script reports the chosen ISO URL on (`None`
    /// = standalone launch, no pipe). Returns the PowerShell
    /// process handle (raw `usize`, see [`spawn_fido_script`]);
    /// callers that do not wait for the script must close it at
    /// once. For progress reports use [`start_fido_download`]
    /// instead.
    pub fn run_fido_download(
        fido_url: &str,
        pipe_name: Option<&str>,
    ) -> Result<usize, DialogsExtError> {
        if !fido_url_is_valid(fido_url) {
            return Err(DialogsExtError::Unsupported(
                "FIDO URL must start with https://github.com/pbatard/Fido",
            ));
        }
        let script = download_to_buffer(fido_url)?;
        let path = std::env::temp_dir().join("Fido.ps1");
        std::fs::write(&path, &script)
            .map_err(|e| DialogsExtError::Win32(e.raw_os_error().unwrap_or(0) as u32))?;
        spawn_fido_script(&path, pipe_name)
    }

    /// A fresh FIDO pipe name (Rufus `DownloadISOThread` uses a GUID
    /// as the random unique string, so no other process can guess
    /// the pipe and spam it). Falls back to a pid/time/counter name
    /// when `CoCreateGuid` fails.
    fn fido_pipe_name() -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let guid = unsafe { CoCreateGuid().ok() };
        match guid {
            Some(g) => format!(
                "{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
                g.data1,
                g.data2,
                g.data3,
                g.data4[0],
                g.data4[1],
                g.data4[2],
                g.data4[3],
                g.data4[4],
                g.data4[5],
                g.data4[6],
                g.data4[7]
            ),
            None => {
                let n = COUNTER.fetch_add(1, Ordering::Relaxed);
                let t = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                format!("kalaboot-fido-{}-{t:x}-{n:x}", std::process::id())
            }
        }
    }

    /// Create the FIDO named pipe `\\.\pipe\<name>` (Rufus
    /// `DownloadISOThread`: message-mode, inbound, one instance).
    /// The handle is returned as a raw `usize` (see
    /// [`spawn_fido_script`]); the caller closes it with
    /// `CloseHandle`.
    fn create_fido_pipe(name: &str) -> Result<usize, DialogsExtError> {
        let full = std::ffi::CString::new(format!("\\\\.\\pipe\\{name}"))
            .map_err(|_| DialogsExtError::Unsupported("FIDO pipe name contains NUL"))?;
        unsafe {
            let pipe = CreateNamedPipeA(
                PCSTR(full.as_ptr() as *const u8),
                PIPE_ACCESS_INBOUND,
                PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT,
                PIPE_UNLIMITED_INSTANCES,
                4096,
                4096,
                0,
                std::ptr::null(),
            );
            if pipe.0 as isize == -1 {
                return Err(DialogsExtError::Win32(GetLastError().0));
            }
            Ok(pipe.0 as usize)
        }
    }

    /// Read the ISO URL the FIDO script wrote to its named pipe
    /// (Rufus `DownloadISOThread`: after the script exits,
    /// `PeekNamedPipe` + `ReadFile`, parsed with core
    /// `parse_fido_pipe_output`). `None` when the script wrote
    /// nothing (the user dismissed FIDO) or the pipe could not be
    /// read. `pipe` is the raw handle from [`create_fido_pipe`].
    fn read_fido_pipe_url(pipe: usize) -> Option<String> {
        let pipe = HANDLE(pipe as *mut c_void);
        unsafe {
            let mut avail: u32 = 0;
            let ok = PeekNamedPipe(
                pipe,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut avail,
                std::ptr::null_mut(),
            );
            if !ok.as_bool() || avail == 0 {
                return None;
            }
            let mut buf = vec![0u8; avail as usize];
            let mut read: u32 = 0;
            let ok = ReadFile(
                pipe,
                buf.as_mut_ptr() as *mut c_void,
                avail,
                &mut read,
                std::ptr::null_mut(),
            );
            if !ok.as_bool() || read == 0 {
                return None;
            }
            buf.truncate(read as usize);
            kalaboot_core::net::parse_fido_pipe_output(&buf)
        }
    }

    /// Where a FIDO-chosen ISO is downloaded to: the user's
    /// Downloads folder, keeping the file name from the URL
    /// (created on demand — best-effort, the download itself
    /// reports the failure when the folder cannot be made).
    fn iso_download_dest(url: &str) -> PathBuf {
        let file_name = url
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("download.iso");
        let mut dest = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        dest.push("Downloads");
        let _ = std::fs::create_dir_all(&dest);
        dest.push(file_name);
        dest
    }

    /// Rufus `SetUpdateCheck`: first run shows the update-policy
    /// dialog (and saves the choice); afterwards a due check is
    /// started on a worker thread, and the FIDO check is started too.
    /// Returns `true` when an update check was started.
    pub fn set_update_check(hwnd_main: HWND, select_btn: HWND, theme: &Theme, lang: Lang) -> bool {
        let (mut policy, mut betas) = load_update_settings();
        let ever_saved = reg_get_dword(SETTINGS_KEY, "UpdateInterval").is_some();
        if !ever_saved {
            let mut check_now = false;
            if !show_update_policy(
                hwnd_main,
                theme,
                lang,
                &mut policy,
                &mut betas,
                &mut check_now,
            ) {
                return false;
            }
            save_update_settings(policy, betas);
            if check_now {
                start_update_check(hwnd_main);
                return true;
            }
        }
        let mut started = false;
        if policy.check_due(load_last_update_check(), now_unix()) {
            start_update_check(hwnd_main);
            started = true;
        }
        let interval = policy.interval_secs().map(|v| v as i64).unwrap_or(0);
        let _ = start_fido_check(hwnd_main, select_btn, interval, false);
        started
    }

    // ------------------------------------------------------------------
    // BootCheck — Rufus `BootCheckThread` (rufus.c), full decision chain.
    // ------------------------------------------------------------------

    /// Download one bootloader file into the cache dir (Rufus
    /// `DownloadSignedFile` + cache check). Prompts first; an existing
    /// cached file is reused without prompting. Signature verification
    /// of the downloaded file is Group E's `pki` work — this function
    /// downloads and logs only.
    fn boot_check_download(
        input: &BootCheckInput,
        file_name: &str,
        url: &str,
    ) -> Result<(), BootCheck> {
        let path = download_cache_dir().join(file_name);
        if path.exists() {
            return Ok(());
        }
        let parent = HWND(input.parent as *mut c_void);
        let prompt = t1(input.lang, "bootcheck_download_prompt", file_name);
        if !notify_warning_yes_no(parent, input.lang, "warning_title", &prompt) {
            return Err(BootCheck::Cancel);
        }
        // Progress-posting download (Rufus shows bootloader downloads
        // in the main-window progress bar via WM_APP_DOWNLOAD_*); the
        // main window renders the progress and the outcome. One
        // initial attempt plus one prompted retry (Rufus
        // `DownloadSignedFile` prompts on error, `bPromptOnError`).
        // A cancelled/abandoned download aborts the boot check at
        // once — no retry prompt on a window that is already gone.
        let user_agent = format!("KalaBoot/{VERSION}");
        for attempt in 0..2 {
            match download_with_progress(parent, url, &path, &user_agent) {
                outcome if outcome.is_success() => return Ok(()),
                DownloadOutcome::Cancelled => return Err(BootCheck::Cancel),
                _ => {}
            }
            if attempt == 0 && !notify_yes_no(parent, input.lang, "warning_title", &prompt) {
                break;
            }
        }
        Err(BootCheck::DownloadError)
    }

    /// Boot types whose BIOS files BootCheck downloads (Rufus
    /// `BootCheckThread`: `core.img` / `ldlinux.*` / `diskcopy.dll` /
    /// `grldr`). The table drives the download guard in
    /// [`boot_check_run`] — a boot type not listed here needs no
    /// download (plain image, UEFI:NTFS, non-bootable).
    const BOOT_TYPES_NEEDING_DOWNLOAD: [BootType; 5] = [
        BootType::Grub2,
        BootType::SyslinuxV6,
        BootType::SyslinuxOld,
        BootType::MsDos,
        BootType::Grub4Dos,
    ];

    /// The BootCheck decision chain, run on a worker thread by
    /// [`start_boot_check`]. Prompts (Secure Boot revocation,
    /// ISOHybrid mode, ESP offer, bootloader downloads) are shown
    /// from this thread, exactly like Rufus' `BootCheckThread`.
    fn boot_check_run(input: BootCheckInput) -> BootCheckOutcome {
        let parent = HWND(input.parent as *mut c_void);
        let lang = input.lang;
        let theme = if input.theme_dark {
            Theme::black()
        } else {
            Theme::white()
        };
        let mut outcome = BootCheckOutcome::proceed();

        // -- Pre-flight (pure, see boot_check_preflight) --
        if let Some(r) = boot_check_preflight(
            input.device_selected,
            input.zero_drive,
            input.non_bootable,
            input.image_on_target_drive,
            input.size_check,
            input.image_projected_size,
            input.target_disk_size,
        ) {
            outcome.result = r;
            return outcome;
        }

        // -- Secure Boot revoked bootloader (MSG_338/339/340/341) --
        if input.secure_boot_revoked
            && !notify_warning_yes_no(
                parent,
                lang,
                "warning_title",
                t(lang, "bootcheck_sb_revoked"),
            )
        {
            outcome.result = BootCheck::Cancel;
            return outcome;
        }

        // -- ISOHybrid / DD-bootable ISO --
        if input.is_iso && input.is_dd_bootable && input.persistence_size == 0 {
            if input.small_image && input.partition_gpt && input.fs_fat {
                // Single choice, first item default (ISO mode) — the
                // list dialog (Rufus `ListDialog`) is the single-choice
                // form of this prompt; the bitmask selection dialog
                // stays for the multi-option ESP offer below.
                let idx = show_list(
                    parent,
                    &theme,
                    lang,
                    t(lang, "selection_title"),
                    t(lang, "bootcheck_iso_choice"),
                    &[
                        t(lang, "bootcheck_iso_mode").to_string(),
                        t(lang, "bootcheck_esp_mode").to_string(),
                        t(lang, "bootcheck_dd_mode").to_string(),
                    ],
                );
                if idx < 0 {
                    outcome.result = BootCheck::Cancel;
                    return outcome;
                }
                outcome.write_as_esp = idx == 1;
                outcome.write_as_image = idx == 2;
            } else {
                // Pure DD image (Rufus `write_as_image`).
                outcome.write_as_image = true;
            }
            if outcome.write_as_image {
                return outcome;
            }
        }

        // -- Windows To Go --
        if input.is_windows_to_go {
            if !wintogo_fs_ok(&input.fs_name) {
                notify_ok(
                    parent,
                    lang,
                    "warning_title",
                    t(lang, "bootcheck_wintogo_ntfs"),
                );
                outcome.result = BootCheck::Cancel;
                return outcome;
            }
            // Rufus `BootCheckThread` (rufus.c:1617): Windows To Go
            // on a removable GPT drive with a UEFI target needs
            // Windows 10 build 15000 or later — older builds cannot
            // mount two partitions on the same removable drive.
            // `windows_build` is 0 when the host build is unknown;
            // then the check is skipped (the main window fills the
            // real build — see the app.rs integration note).
            if input.removable
                && input.target_uefi
                && input.partition_gpt
                && input.windows_build != 0
                && input.windows_build < 15000
            {
                notify_ok(parent, lang, "warning_title", t(lang, "wintogo_old_build"));
                outcome.result = BootCheck::Cancel;
                return outcome;
            }
            let wim = input.wim_path.clone().unwrap_or_default();
            let idx = crate::wue_ext::set_win_to_go_index(
                parent,
                &theme,
                lang,
                &wim,
                &input.host_edition_suffix,
            );
            match idx {
                -2 => {
                    outcome.result = BootCheck::Cancel;
                    outcome.wintogo_index = -2;
                    return outcome;
                }
                -1 => {
                    outcome.result = BootCheck::GeneralError;
                    outcome.wintogo_index = -1;
                    return outcome;
                }
                i => outcome.wintogo_index = i,
            }
        }

        // -- UEFI target needs an EFI bootloader --
        if input.target_uefi && !input.has_efi_boot && !input.is_windows_to_go {
            outcome.result = BootCheck::Cancel;
            return outcome;
        }

        // -- Filesystem / ISO compatibility --
        if input.kolibri_os && input.fs_fat {
            outcome.result = BootCheck::Cancel;
            return outcome;
        }
        if input.fs_fat && input.has_file_over_4gb {
            outcome.result = BootCheck::Cancel;
            return outcome;
        }

        // -- Windows 10/11 (non-WinToGo): the WUE dialog itself runs
        // in app.rs after the warning dialog; a present Panther
        // unattend.xml is only a notice here, so this step never
        // cancels on its own.
        let _ = input.is_windows_1x;
        let _ = input.is_windows_11;
        let _ = input.has_panther_unattend;

        // -- EFI System Partition offer --
        if input.esp_eligible && input.target_uefi && !outcome.write_as_esp {
            let opts = SelectionOptions {
                title: t(lang, "selection_title").to_string(),
                message: t(lang, "bootcheck_esp_offer").to_string(),
                choices: vec![
                    SelectionChoice {
                        label: t(lang, "bootcheck_esp_create").to_string(),
                        enabled: true,
                    },
                    SelectionChoice {
                        label: t(lang, "bootcheck_esp_skip").to_string(),
                        enabled: true,
                    },
                ],
                default_selected: vec![1],
                ..Default::default()
            };
            let res = show_selection(parent, &theme, lang, &opts);
            if res.cancelled {
                outcome.result = BootCheck::Cancel;
                return outcome;
            }
            outcome.write_as_esp = res.mask & 0b001 != 0;
        }

        // -- BIOS-target bootloader downloads --
        // The non-bootable flag is the same choice as the NonBootable
        // boot type (Rufus `BT_NON_BOOTABLE`); keep the two in sync
        // so the checks below see one value.
        let boot_type = if input.non_bootable {
            BootType::NonBootable
        } else {
            input.boot_type
        };
        if !input.target_uefi && BOOT_TYPES_NEEDING_DOWNLOAD.contains(&boot_type) {
            let r = match boot_type {
                BootType::Grub2 => boot_check_download(
                    &input,
                    "core.img",
                    &format!(
                        "https://rufus.ie/files/grub2-{}/core.img",
                        input.grub2_version
                    ),
                ),
                BootType::SyslinuxV6 => {
                    let base =
                        format!("https://rufus.ie/files/syslinux-{}", input.syslinux_version);
                    boot_check_download(&input, "ldlinux.sys", &format!("{base}/ldlinux.sys"))
                        .and_then(|_| {
                            boot_check_download(
                                &input,
                                "ldlinux.bss",
                                &format!("{base}/ldlinux.bss"),
                            )
                        })
                }
                BootType::SyslinuxOld => boot_check_download(
                    &input,
                    "ldlinux.c32",
                    &format!(
                        "https://rufus.ie/files/syslinux-{}/ldlinux.c32",
                        input.syslinux_version
                    ),
                ),
                BootType::MsDos => boot_check_download(
                    &input,
                    "diskcopy.dll",
                    "https://rufus.ie/files/diskcopy.dll",
                ),
                BootType::Grub4Dos => boot_check_download(
                    &input,
                    "grldr",
                    "https://rufus.ie/files/grub4dos-0.4.6a/grldr",
                ),
                _ => Ok(()),
            };
            if let Err(e) = r {
                outcome.result = e;
                return outcome;
            }
        }

        // -- UEFI:NTFS needs NTFS or exFAT --
        if boot_type == BootType::UefiNtfs
            && !wintogo_fs_ok(&input.fs_name)
            && !input.fs_name.eq_ignore_ascii_case("exFAT")
        {
            outcome.result = BootCheck::Cancel;
            return outcome;
        }

        // -- MS-DOS needs a cluster size of at least 64 KiB --
        if boot_type == BootType::MsDos && input.cluster_size < 65_536 {
            outcome.result = BootCheck::Cancel;
            return outcome;
        }

        outcome
    }

    /// Rufus `BootCheckThread`: run the decision chain on a worker
    /// thread and post the outcome (`WM_APP_BOOTCHECK`, `WPARAM` =
    /// `Box<BootCheckOutcome>`) to the main window. `input.parent`
    /// must be the main-window handle (stored as `usize` so the input
    /// is `Send`).
    pub fn start_boot_check(input: BootCheckInput) {
        let parent = input.parent;
        std::thread::spawn(move || {
            let outcome = boot_check_run(input);
            // Rufus posts the BootCheck value itself as the thread's
            // exit code; KalaBoot carries it as LPARAM next to the
            // boxed outcome, so the main window can cross-check the
            // two. The round-trip through the wire encoding is logged
            // here, so a broken encoding shows up in the log instead
            // of silently reaching the main window.
            let raw = outcome.result.raw();
            let decoded = BootCheck::from_raw(raw);
            crate::startup::startup_log(&format!("BootCheck finished: {decoded:?} (code {raw})"));
            let boxed = Box::new(outcome);
            let hwnd = HWND(parent as *mut c_void);
            unsafe {
                let _ = PostMessageW(
                    hwnd,
                    WM_APP_BOOTCHECK,
                    WPARAM(Box::into_raw(boxed) as usize),
                    LPARAM(raw as isize),
                );
            }
        });
    }

    /// Recover the outcome posted by [`start_boot_check`]. Takes
    /// ownership (the box is freed exactly once, here).
    ///
    /// # Safety
    /// `wparam` must be a `Box<BootCheckOutcome>` posted with
    /// `WM_APP_BOOTCHECK` by this module.
    pub unsafe fn take_boot_check_outcome(wparam: WPARAM) -> Box<BootCheckOutcome> {
        Box::from_raw(wparam.0 as *mut BootCheckOutcome)
    }
}

#[cfg(windows)]
pub use win32_impl::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_data() {
        let a = about_info("1.0.0");
        assert_eq!(a.version_line, "KalaBoot 1.0.0");
        assert!(a.blurb.contains("General Public License"));
        assert_eq!(a.url, KALABOOT_URL);
    }

    #[test]
    fn dlu_to_px_matches_rufus_sizes_doc() {
        // `docs/rufus-original-sizes.md` §2.9 / §2.4 — the new
        // dialogs (`dialogs.rs`: New Version, Log) express their
        // rects in Rufus DLU through these helpers; the converted
        // pixels must equal the doc's rounded values exactly.
        assert_eq!(dlu_x_to_px(384), 672);
        assert_eq!(dlu_y_to_px(268), 503);
        assert_eq!(dlu_x_to_px(366), 641);
        assert_eq!(dlu_y_to_px(326), 611);
        // New Version controls.
        assert_eq!(dlu_x_to_px(10), 18);
        assert_eq!(dlu_y_to_px(8), 15);
        assert_eq!(dlu_x_to_px(366), 641);
        assert_eq!(dlu_x_to_px(293), 513);
        assert_eq!(dlu_y_to_px(212), 398);
        assert_eq!(dlu_x_to_px(74), 130);
        assert_eq!(dlu_y_to_px(11), 21);
        assert_eq!(dlu_x_to_px(167), 292);
        assert_eq!(dlu_y_to_px(245), 459);
        assert_eq!(dlu_x_to_px(50), 88);
        assert_eq!(dlu_y_to_px(12), 23);
        assert_eq!(dlu_x_to_px(15), 26);
        assert_eq!(dlu_y_to_px(77), 144);
        assert_eq!(dlu_x_to_px(352), 616);
        assert_eq!(dlu_y_to_px(88), 165);
        // Log dialog controls.
        assert_eq!(dlu_x_to_px(192), 336);
        assert_eq!(dlu_y_to_px(305), 572);
        assert_eq!(dlu_x_to_px(249), 436);
        assert_eq!(dlu_x_to_px(306), 536);
        assert_eq!(dlu_y_to_px(296), 555);
        assert_eq!(dlu_y_to_px(0), 0);
        assert_eq!(dlu_x_to_px(0), 0);
    }

    #[test]
    fn version_compare_numeric() {
        assert_eq!(version_compare("4.9", "4.10"), Ordering::Less);
        assert_eq!(version_compare("4.10.1", "4.10"), Ordering::Greater);
        assert_eq!(version_compare("1.0", "1.0.0"), Ordering::Equal);
        assert_eq!(version_compare("1.0.0", "1.0.0"), Ordering::Equal);
        assert_eq!(version_compare("2.0", "10.0"), Ordering::Less);
        // Pre-release sorts below the release.
        assert_eq!(version_compare("1.0.0-beta", "1.0.0"), Ordering::Less);
        assert_eq!(version_compare("1.0.0", "1.0.0-beta"), Ordering::Greater);
        assert!(is_newer_version("4.9", "4.10"));
        assert!(!is_newer_version("4.10", "4.9"));
        assert!(!is_newer_version("4.10", "4.10"));
    }

    #[test]
    fn update_policy_intervals() {
        assert_eq!(UpdatePolicy::Never.interval_secs(), None);
        assert_eq!(UpdatePolicy::Daily.interval_secs(), Some(86_400));
        assert_eq!(UpdatePolicy::Weekly.interval_secs(), Some(604_800));
        assert_eq!(UpdatePolicy::Monthly.interval_secs(), Some(2_629_800));
        assert_eq!(
            UpdatePolicy::from_interval_secs(604_800),
            UpdatePolicy::Weekly
        );
        assert_eq!(UpdatePolicy::from_interval_secs(-1), UpdatePolicy::Never);
        assert_eq!(UpdatePolicy::from_interval_secs(12345), UpdatePolicy::Never);
        // Due when never checked, or when the interval has elapsed.
        assert!(UpdatePolicy::Weekly.check_due(0, 1_700_000_000));
        assert!(UpdatePolicy::Weekly.check_due(1_700_000_000, 1_700_000_000 + 604_800));
        assert!(!UpdatePolicy::Weekly.check_due(1_700_000_000, 1_700_000_000 + 100));
        assert!(!UpdatePolicy::Never.check_due(0, 1_700_000_000));
    }

    #[test]
    fn fido_logic() {
        assert_eq!(
            fido_availability(true, 86_400, false),
            FidoAvailability::Available
        );
        assert_eq!(
            fido_availability(false, 86_400, false),
            FidoAvailability::NoPowerShell
        );
        assert_eq!(
            fido_availability(true, 0, false),
            FidoAvailability::UpdatesDisabled
        );
        assert_eq!(
            fido_availability(true, 86_400, true),
            FidoAvailability::UpdatesDisabled
        );
        assert!(fido_url_is_valid(
            "https://github.com/pbatard/Fido/releases/download/v1.0/Fido.ps1"
        ));
        assert!(!fido_url_is_valid("https://example.com/Fido.ps1"));
        let ver = "z1 https://github.com/pbatard/Fido/releases/download/v1.0/Fido.ps1\n\
                   z0 https://example.com/old.ps1\n";
        assert_eq!(
            parse_fido_ver(ver, "z1"),
            Some("https://github.com/pbatard/Fido/releases/download/v1.0/Fido.ps1".to_string())
        );
        assert_eq!(parse_fido_ver(ver, "z9"), None);
    }

    #[test]
    fn tooltip_math() {
        assert_eq!(tooltip_max_width(1.0), 150);
        assert_eq!(tooltip_max_width(1.5), 225);
        assert_eq!(tooltip_max_width(2.0), 300);
        let def = TooltipSpec {
            message: "x".into(),
            duration_ms: -1,
        };
        assert_eq!(tooltip_autopop_ms(&def), None);
        let timed = TooltipSpec {
            message: "x".into(),
            duration_ms: 5000,
        };
        assert_eq!(tooltip_autopop_ms(&timed), Some(5000));
    }

    #[test]
    fn taskbar_progress() {
        assert_eq!(TaskbarProgressState::Normal.raw(), 0x2);
        assert_eq!(TaskbarProgressState::Error.raw(), 0x4);
        assert_eq!(TaskbarProgressState::Paused.raw(), 0x8);
        assert!((taskbar_progress_fraction(50, 100) - 0.5).abs() < 1e-9);
        assert_eq!(taskbar_progress_fraction(0, 0), 0.0);
        assert_eq!(taskbar_progress_fraction(200, 100), 1.0);
    }

    #[test]
    fn boot_check_outcomes() {
        assert_eq!(BootCheck::Proceed.raw(), 0);
        assert_eq!(BootCheck::Cancel.raw(), -1);
        assert_eq!(BootCheck::DownloadError.raw(), -2);
        assert_eq!(BootCheck::GeneralError.raw(), -3);
        assert_eq!(BootCheck::from_raw(0), BootCheck::Proceed);
        assert_eq!(BootCheck::from_raw(-99), BootCheck::Cancel);
        // No device -> cancel; zeroing / non-bootable -> proceed at once.
        assert_eq!(
            boot_check_preflight(false, false, false, false, true, 0, 100),
            Some(BootCheck::Cancel)
        );
        assert_eq!(
            boot_check_preflight(true, true, false, false, true, 0, 100),
            Some(BootCheck::Proceed)
        );
        assert_eq!(
            boot_check_preflight(true, false, true, false, true, 0, 100),
            Some(BootCheck::Proceed)
        );
        // Image on the target drive -> cancel.
        assert_eq!(
            boot_check_preflight(true, false, false, true, true, 0, 100),
            Some(BootCheck::Cancel)
        );
        // Too big for the target (with the 4 KiB margin) -> cancel.
        assert_eq!(
            boot_check_preflight(
                true,
                false,
                false,
                false,
                true,
                8 * 1024 * 1024,
                4 * 1024 * 1024
            ),
            Some(BootCheck::Cancel)
        );
        // Exactly fitting (+4 KiB margin) -> keep going.
        assert_eq!(
            boot_check_preflight(
                true,
                false,
                false,
                false,
                true,
                4 * 1024 * 1024 + 4096,
                4 * 1024 * 1024
            ),
            None
        );
        assert!(wintogo_fs_ok("NTFS"));
        assert!(!wintogo_fs_ok("FAT32"));
    }

    #[test]
    fn selection_bitmask_round_trip() {
        assert_eq!(selection_bitmask(&[0, 2]), 0b101);
        assert_eq!(selection_single_index(0b100), 2);
        assert_eq!(selection_single_index(0), -1);
        assert_eq!(selection_single_index(0b101), -1);
        assert_eq!(selection_single_index(0b1), 0);
    }

    #[test]
    fn download_progress_wiring() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KiB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MiB");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.0 GiB");
        assert_eq!(format_eta(0), "00:00");
        assert_eq!(format_eta(65), "01:05");
        assert_eq!(format_eta(3661), "01:01:01");
        let p = DownloadProgress {
            downloaded_bytes: 50,
            total_bytes: 100,
            bytes_per_sec: 10.0,
        };
        assert!((p.percent() - 50.0).abs() < 1e-6);
        assert_eq!(p.remaining_bytes(), 50);
        assert_eq!(p.eta_secs(), Some(5));
        assert!(p.display_text().contains("50%"), "{}", p.display_text());
        assert!(
            p.display_text().contains("ETA 00:05"),
            "{}",
            p.display_text()
        );
        let done = DownloadProgress {
            downloaded_bytes: 100,
            total_bytes: 100,
            bytes_per_sec: 0.0,
        };
        assert_eq!(done.eta_secs(), None);
        let unknown = DownloadProgress {
            downloaded_bytes: 1234,
            total_bytes: 0,
            bytes_per_sec: 0.0,
        };
        assert_eq!(unknown.percent(), 0.0);
        assert!(unknown.display_text().contains("1.2 KiB"));
        // Outcomes + taskbar mapping.
        assert!(DownloadOutcome::Completed { bytes: 11 }.is_success());
        assert!(!DownloadOutcome::Failed("x".into()).is_success());
        assert_eq!(
            taskbar_state_for_download(&DownloadOutcome::Completed { bytes: 1 }),
            TaskbarProgressState::NoProgress
        );
        assert_eq!(
            taskbar_state_for_download(&DownloadOutcome::Failed("x".into())),
            TaskbarProgressState::Error
        );
        assert_eq!(
            taskbar_state_for_download(&DownloadOutcome::Cancelled),
            TaskbarProgressState::Paused
        );
        // Message IDs are distinct and follow the existing +20..22 range.
        assert_eq!(WM_APP_DOWNLOAD_PROGRESS, 0x8000 + 23);
        assert_eq!(WM_APP_DOWNLOAD_DONE, 0x8000 + 24);
        assert_eq!(WM_APP_FIDO_PROGRESS, 0x8000 + 25);
        assert_eq!(WM_APP_SPEED_TEST_PROGRESS, 0x8000 + 26);
        assert_eq!(WM_APP_SPEED_TEST_DONE, 0x8000 + 27);
    }

    #[test]
    fn fido_progress_wiring() {
        let p = FidoProgress {
            phase: FidoPhase::DownloadingScript,
            detail: "https://example.com/Fido.ps1".into(),
        };
        assert!(p.display_text().contains("Downloading FIDO script"));
        assert!(p.display_text().contains("example.com"));
        assert_eq!(FidoPhase::Failed.label(), "FIDO failed");
        assert!(!FidoPhase::Checking.label().is_empty());
        let bare = FidoProgress {
            phase: FidoPhase::Checking,
            detail: String::new(),
        };
        assert_eq!(bare.display_text(), "Checking for FIDO…");
    }

    #[test]
    fn speed_test_progress_wiring() {
        use kalaboot_core::speed::{SpeedSample, SpeedTestUiState, SpeedVerdict};
        let mut state = SpeedTestUiState::default();
        state.start();
        state.on_progress(0.25, SpeedTestPhase::Writing);
        assert_eq!(speed_test_progress_text(&state), "Writing test file… 25%");
        let result = SpeedResult {
            write: SpeedSample::new(64 * 1024 * 1024, std::time::Duration::from_secs(2)),
            read: SpeedSample::new(64 * 1024 * 1024, std::time::Duration::from_secs(1)),
            verdict: SpeedVerdict::Normal,
        };
        state.finish(result);
        let text = speed_test_progress_text(&state);
        assert!(text.contains("32.0 MiB/s"), "{text}");
        assert!(text.contains("normal (USB 3.0)"), "{text}");
        let done = SpeedTestDoneMsg {
            result: Some(state.result.clone().unwrap()),
            error: None,
        };
        assert!(done.is_success());
        assert!(done.display_text().contains("MiB/s"));
        let failed = SpeedTestDoneMsg {
            result: None,
            error: Some("no such directory".into()),
        };
        assert!(!failed.is_success());
        assert!(failed.display_text().contains("no such directory"));
        // The progress message carries the phase through.
        let msg = SpeedTestProgressMsg {
            progress: 0.75,
            phase: SpeedTestPhase::Reading,
        };
        assert_eq!(msg.phase, SpeedTestPhase::Reading);
        assert!((msg.progress - 0.75).abs() < 1e-9);
    }
}
