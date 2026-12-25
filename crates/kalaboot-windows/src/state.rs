//! Platform-independent UI state and rules for the KalaBoot main window.
//!
//! Everything in this module is pure logic (no Win32): it is what the
//! Win32 window in `app.rs` drives, and it is unit-tested on Linux.
//! The safety rules here are the product rules, not UI decoration:
//!
//! * a system disk is never a valid write target — START stays disabled
//!   and the red danger panel says `BLOCKED — SYSTEM DISK`;
//! * START stays disabled while the ISO SHA-256 is still verifying and
//!   while it has failed — only `PASS` unlocks it;
//! * exactly one status at a time (KB-UI-12):
//!   `READY → Verifying SHA-256 → Writing …% → Verifying → Done / READY`.
//!
//! On non-Windows this module is compiled only for its unit tests
//! (`main.rs` gates it with `cfg(any(windows, test))`); the Win32
//! consumers in `app.rs` are gated out there, so items the GUI alone
//! uses would read as dead code. That is silenced here, Windows-only:
//! on Windows the same items are live code and stay linted normally.
#![cfg_attr(not(windows), allow(dead_code))]

/// One status at a time (design-tokens.md, KB-UI-12).
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    /// Idle, nothing selected yet or finished.
    Ready,
    /// SHA-256 of the selected ISO is being computed.
    VerifyingIso,
    /// ISO hash failed — START stays disabled.
    VerifyFailed(String),
    /// ISO hash passed.
    Verified,
    /// Writing to the USB (`percent` 0.0–100.0).
    Writing { percent: f32 },
    /// Verifying after the write.
    /// Wired in `app.rs` (FR-19): after a DD write the worker thread
    /// runs `verify_after_write` and the status goes
    /// Writing → VerifyingAfterWrite → Done / Error.
    VerifyingAfterWrite,
    /// Finished successfully.
    Done,
    /// Cancelled mid-write: the disk must NOT be shown as good.
    Cancelled,
    /// An error happened; the message is shown in the log / status line.
    Error(String),
}

impl Status {
    /// `true` while an operation is running that the user can cancel
    /// (interaction V-06): the bottom button reads CANCEL then, CLOSE
    /// otherwise (see [`AppState::close_cancel_key`]).
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Status::VerifyingIso | Status::Writing { .. } | Status::VerifyingAfterWrite
        )
    }

    /// Text shown inside the rectangular progress bar.
    pub fn bar_text(&self) -> String {
        match self {
            Status::Ready => "READY".to_string(),
            // Rufus wording (video D-03): "Computing image checksums:
            // X%" — the percent is appended by `progress_bar_view`.
            Status::VerifyingIso => "Computing image checksums…".to_string(),
            Status::VerifyFailed(_) => "SHA-256 FAILED".to_string(),
            Status::Verified => "SHA-256 PASS".to_string(),
            Status::Writing { percent } => format!("Copying ISO files: {percent:.1}%"),
            Status::VerifyingAfterWrite => "Verifying…".to_string(),
            Status::Done => "READY".to_string(),
            Status::Cancelled => "CANCELLED — INCOMPLETE".to_string(),
            Status::Error(_) => "ERROR".to_string(),
        }
    }

    /// Fill fraction of the rectangular progress bar, 0.0–1.0.
    pub fn bar_fraction(&self) -> f32 {
        match self {
            Status::Ready | Status::Verified | Status::Done => 1.0,
            Status::Writing { percent } => (*percent / 100.0).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
}

/// Progress-bar `(fraction, text)` for a status plus the live verify
/// percent, localized. `Status::VerifyingIso` carries no percent of its
/// own, and `Status::bar_fraction` returns a static 0.0 for it — so while an
/// ISO hash runs the bar would sit empty forever and the verify line
/// would show no `%` at all (video bug: "Verifying SHA-256…" stuck at
/// 0% for 60+ s). The caller passes `state.percent`, which the
/// `WM_APP_VERIFY_PROGRESS` handler updates per chunk.
///
/// Only the verifying branch is localized (Rufus wording, `verify_computing`
/// key); the other bar texts stay English — localizing them is a
/// follow-up, not part of this redesign step.
pub fn progress_bar_view_lang(
    lang: crate::i18n::Lang,
    status: &Status,
    percent: f32,
) -> (f32, String) {
    use crate::i18n::t1;
    // English is the single implementation in `progress_bar_view`
    // (merge fix: the EN wrapper was dead because every caller used
    // this `_lang` form — now the `_lang` form delegates to it).
    if lang == crate::i18n::Lang::En {
        return progress_bar_view(status, percent);
    }
    if *status == Status::VerifyingIso {
        (
            (percent / 100.0).clamp(0.0, 1.0),
            t1(lang, "verify_computing", &format!("{percent:.1}%")),
        )
    } else {
        (status.bar_fraction(), status.bar_text())
    }
}

/// Progress-bar `(fraction, text)` for a status plus the live verify
/// percent. English form of [`progress_bar_view_lang`]; see there for
/// why the live percent is passed in. This is the English
/// implementation — the `_lang` form delegates here for `Lang::En`.
pub fn progress_bar_view(status: &Status, percent: f32) -> (f32, String) {
    use crate::i18n::t1;
    if *status == Status::VerifyingIso {
        (
            (percent / 100.0).clamp(0.0, 1.0),
            t1(
                crate::i18n::Lang::En,
                "verify_computing",
                &format!("{percent:.1}%"),
            ),
        )
    } else {
        (status.bar_fraction(), status.bar_text())
    }
}

/// Verify line under the format options while the ISO hash runs,
/// localized: `Computing image checksums: 42.5% • 128 MB/s • ETA 00:00:23`
/// (Rufus wording for the head, KalaBoot's live speed/ETA kept — video
/// D-30). Before the first progress report (`percent <= 0.0`) the plain
/// `Computing image checksums…` is shown, so the line never shows a bogus
/// `0.0% • 0 B/s`; while the ETA is still unknown (`None`) it is
/// left out instead of showing `00:00:00`.
pub fn verify_line_lang(
    lang: crate::i18n::Lang,
    percent: f32,
    bytes_per_sec: f64,
    eta_secs: Option<u64>,
) -> String {
    // English is the single implementation in `verify_line`
    // (merge fix: the EN wrapper was dead because every caller used
    // this `_lang` form — now the `_lang` form delegates to it).
    if lang == crate::i18n::Lang::En {
        return verify_line(percent, bytes_per_sec, eta_secs);
    }
    use crate::i18n::{t, t1};
    if percent <= 0.0 {
        return t(lang, "verify_computing_start").to_string();
    }
    let head = t1(lang, "verify_computing", &format!("{percent:.1}%"));
    match eta_secs {
        Some(eta) => format!(
            "{head} • {} • ETA {}",
            format_speed(bytes_per_sec),
            format_eta(eta)
        ),
        None => format!("{head} • {}", format_speed(bytes_per_sec)),
    }
}

/// Verify line under the format options while the ISO hash runs:
/// `Computing image checksums: 42.5% • 128 MB/s • ETA 00:00:23`.
/// English form of [`verify_line_lang`]. This is the English
/// implementation — the `_lang` form delegates here for `Lang::En`.
pub fn verify_line(percent: f32, bytes_per_sec: f64, eta_secs: Option<u64>) -> String {
    use crate::i18n::{t, t1};
    let lang = crate::i18n::Lang::En;
    if percent <= 0.0 {
        return t(lang, "verify_computing_start").to_string();
    }
    let head = t1(lang, "verify_computing", &format!("{percent:.1}%"));
    match eta_secs {
        Some(eta) => format!(
            "{head} • {} • ETA {}",
            format_speed(bytes_per_sec),
            format_eta(eta)
        ),
        None => format!("{head} • {}", format_speed(bytes_per_sec)),
    }
}

/// The whole verify line for a state, localized — the `match` that
/// `update_ui()` in `app.rs` currently inlines. C2 calls this instead
/// of the inline match, which is what makes the verify line Bengali
/// (the old inline form hard-codes English for PASS / FAILED /
/// "not verified yet").
///
/// Note (interaction V-11): the PASS form carries the full 64-char
/// SHA-256, which clips in the 378 px line — C2 decides whether the
/// line keeps the hash or shows the short form (hash stays in the Log
/// and the Checksum dialog either way).
pub fn verify_line_for_state(lang: crate::i18n::Lang, state: &AppState) -> String {
    use crate::i18n::{t, t1};
    match (&state.status, state.iso_verified) {
        (Status::VerifyingIso, _) => {
            verify_line_lang(lang, state.percent, state.bytes_per_sec, state.eta_secs)
        }
        (Status::VerifyFailed(e), _) => t1(lang, "verify_failed", e),
        (_, true) => t1(
            lang,
            "verify_pass",
            state.iso_sha256.as_deref().unwrap_or(""),
        ),
        _ => {
            if state.iso_path.is_some() {
                t(lang, "verify_not_yet").to_string()
            } else {
                t(lang, "verify_select").to_string()
            }
        }
    }
}

/// The six Windows User Experience (LabConfig / OOBE) bypass options.
/// All are opt-in and warned. Rufus `wue.c` behaviour, KalaBoot's own
/// Rust implementation. CPU POPCNT/SSE4.2 (Windows 11 24H2+) can NOT be
/// bypassed — the dialog says so and no option claims otherwise.
#[derive(Debug, Clone, Default)]
pub struct WueOptions {
    /// Remove requirement for 4GB+ RAM, Secure Boot and TPM 2.0.
    pub bypass_tpm_secure_boot_ram: bool,
    /// Remove requirement for an online Microsoft account.
    pub remove_online_account: bool,
    /// Create a local account with this username (empty = no account).
    pub local_account_username: String,
    /// Set regional options to the same values as this user's.
    pub same_regional_options: bool,
    /// Disable data collection (skip privacy questions).
    pub disable_data_collection: bool,
    /// Disable BitLocker automatic device encryption.
    pub disable_bitlocker_auto_encryption: bool,
}

impl WueOptions {
    /// `true` when the user picked at least one bypass.
    pub fn any_enabled(&self) -> bool {
        self.bypass_tpm_secure_boot_ram
            || self.remove_online_account
            || !self.local_account_username.trim().is_empty()
            || self.same_regional_options
            || self.disable_data_collection
            || self.disable_bitlocker_auto_encryption
    }
}

/// How the image gets onto the disk (FR-10). DD is a raw copy of the
/// whole image; ISO mode partitions, formats and copies the ISO's
/// files (the only mode in which WUE bypasses can be applied).
/// Mirrors `kalaboot_core::WriteMode` (this module cannot depend on
/// core — it is unit-tested on Linux, where the windows crate has no
/// core dependency).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WriteMode {
    /// Raw sector-by-sector copy of the whole image.
    Dd,
    /// Partition + format + copy the ISO's files.
    #[default]
    Iso,
    /// Windows To Go — apply `install.wim` to the target with DISM
    /// (Rufus `SetupWinToGo`); only offered for Windows ISOs.
    WindowsToGo,
}

/// All four checksums of the selected ISO (FR-08), computed in one
/// pass by `kalaboot_core::checksums_file`. Plain strings here because
/// this module cannot depend on core on Linux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checksums {
    pub md5: String,
    pub sha1: String,
    pub sha256: String,
    pub sha512: String,
}

/// Format options, with the approved defaults (Rufus layout, same-to-same).
#[derive(Debug, Clone)]
pub struct FormatOptions {
    pub volume_label: String,
    pub file_system: FileSystem,
    pub cluster_size: ClusterSize,
    pub quick_format: bool,
    pub create_extended_label: bool,
    pub check_bad_blocks: bool,
    pub bad_block_passes: u32,
}

impl Default for FormatOptions {
    fn default() -> Self {
        FormatOptions {
            volume_label: String::new(),
            file_system: FileSystem::Ntfs,
            cluster_size: ClusterSize::Default4096,
            quick_format: true,
            create_extended_label: true,
            check_bad_blocks: false,
            bad_block_passes: 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Filesystem choices offered in the UI.
pub enum FileSystem {
    Ntfs,
    Fat32,
}

impl FileSystem {
    /// UI label for the filesystem (`"NTFS"` or `"FAT32"`).
    pub fn label(self) -> &'static str {
        match self {
            FileSystem::Ntfs => "NTFS",
            FileSystem::Fat32 => "FAT32",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Cluster-size choices offered in the UI.
pub enum ClusterSize {
    Default4096,
    Bytes512,
    Bytes1024,
    Bytes2048,
    Bytes8192,
    Bytes16384,
    Bytes32768,
}

impl ClusterSize {
    /// UI label for the cluster size, e.g. `"4096 bytes (Default)"`.
    pub fn label(self) -> &'static str {
        match self {
            ClusterSize::Default4096 => "4096 bytes (Default)",
            ClusterSize::Bytes512 => "512 bytes",
            ClusterSize::Bytes1024 => "1024 bytes",
            ClusterSize::Bytes2048 => "2048 bytes",
            ClusterSize::Bytes8192 => "8192 bytes",
            ClusterSize::Bytes16384 => "16384 bytes",
            ClusterSize::Bytes32768 => "32768 bytes",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Partition-scheme choices offered in the UI.
pub enum PartitionScheme {
    Gpt,
    Mbr,
}

impl PartitionScheme {
    /// UI label for the partition scheme (`"GPT"` or `"MBR"`).
    pub fn label(self) -> &'static str {
        match self {
            PartitionScheme::Gpt => "GPT",
            PartitionScheme::Mbr => "MBR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Target-system choices offered in the UI.
pub enum TargetSystem {
    UefiNonCsm,
    Bios,
    UefiCsm,
}

impl TargetSystem {
    /// UI label for the target system, e.g. `"UEFI (non-CSM)"`.
    pub fn label(self) -> &'static str {
        match self {
            TargetSystem::UefiNonCsm => "UEFI (non-CSM)",
            TargetSystem::Bios => "BIOS (or UEFI-CSM)",
            TargetSystem::UefiCsm => "UEFI (CSM)",
        }
    }
}

/// Minimal disk facts the GUI needs to decide safety. Mirrors the
/// `kalaboot-core::Disk` contract fields (the real struct lives in core;
/// this copy exists only so the rules below stay unit-testable on Linux).
#[derive(Debug, Clone)]
pub struct DiskView {
    pub index: u32,
    pub name: String,
    pub size_bytes: u64,
    pub serial: String,
    pub removable: bool,
    pub is_system: bool,
    pub drive_letter: Option<char>,
    pub bus_type: String,
}

impl DiskView {
    /// Display text for the Device combo, same shape as the approved UI:
    /// `CCCOMA_X64FRE_EN-GB_DV9 (F:) [8 GB]`.
    pub fn display(&self) -> String {
        let letter = match self.drive_letter {
            Some(c) => format!(" ({c}:)"),
            None => String::new(),
        };
        let size = format_size_gb(self.size_bytes);
        let blocked = if self.is_system {
            " — SYSTEM DISK"
        } else {
            ""
        };
        format!("{}{} [{}]{}", self.name, letter, size, blocked)
    }
}

/// `true` exactly when the disk may be written to: removable, not the
/// system disk. Mirrors `kalaboot-core::is_safe_target`.
pub fn is_safe_target(disk: &DiskView) -> bool {
    disk.removable && !disk.is_system
}

/// Format a byte size for the drive list (`"128 GB"`, `"512 MB"`, `"42 B"`).
pub fn format_size_gb(size_bytes: u64) -> String {
    if size_bytes >= 1_000_000_000 {
        format!("{} GB", size_bytes / 1_000_000_000)
    } else if size_bytes >= 1_000_000 {
        format!("{} MB", size_bytes / 1_000_000)
    } else {
        format!("{size_bytes} B")
    }
}

/// Format `bytes_per_sec` as `42 MB/s`.
pub fn format_speed(bytes_per_sec: f64) -> String {
    if bytes_per_sec >= 1_000_000.0 {
        format!("{:.0} MB/s", bytes_per_sec / 1_000_000.0)
    } else if bytes_per_sec >= 1_000.0 {
        format!("{:.0} KB/s", bytes_per_sec / 1_000.0)
    } else {
        format!("{bytes_per_sec:.0} B/s")
    }
}

/// Format an ETA in seconds as `00:00:46`.
pub fn format_eta(total_secs: u64) -> String {
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

/// Bottom status line, approved-UI shape:
/// `F:\sources\install.wim (4.4 GB) • 86.0% • 42 MB/s • 00:00:46 remaining`
/// or `1 device found • 00:00:00` when idle.
///
/// English form, and the single English implementation:
/// [`status_line_lang`] delegates the English case back here, so the
/// English strings live in exactly one place. Both stay so existing
/// callers (and their tests) keep working.
pub fn status_line(
    current_file: &str,
    current_file_size: u64,
    percent: f32,
    bytes_per_sec: f64,
    eta_secs: Option<u64>,
    device_count: usize,
    elapsed_secs: u64,
) -> String {
    if current_file.is_empty() {
        format!(
            "{device_count} device(s) found • {}",
            format_eta(elapsed_secs)
        )
    } else {
        let eta = match eta_secs {
            Some(s) => format!("{} remaining", format_eta(s)),
            None => "calculating…".to_string(),
        };
        format!(
            "{} ({}) • {:.1}% • {} • {}",
            current_file,
            format_size_gb(current_file_size),
            percent,
            format_speed(bytes_per_sec),
            eta
        )
    }
}

/// Inputs for [`status_line_lang`], grouped into one value so the
/// function stays under clippy's argument limit.
#[derive(Debug, Clone, Copy)]
pub struct StatusLineInput<'a> {
    /// UI language for the status strings.
    pub lang: crate::i18n::Lang,
    /// File currently being copied (empty when idle).
    pub current_file: &'a str,
    /// Size of the current file in bytes.
    pub current_file_size: u64,
    /// Overall progress percent (0–100).
    pub percent: f32,
    /// Copy speed in bytes per second.
    pub bytes_per_sec: f64,
    /// Estimated seconds remaining (`None` = still calculating).
    pub eta_secs: Option<u64>,
    /// Number of devices found (shown when idle).
    pub device_count: usize,
    /// Seconds elapsed since the operation started.
    pub elapsed_secs: u64,
}

/// Localized bottom status line ([`status_line`] shape, `lang`
/// strings): idle is `"%s device(s) found • HH:MM:SS"` via
/// `status_devices_found`; busy is
/// `file (size) • %.1% • speed • ETA remaining` via
/// `status_remaining`, or `status_calculating` when the ETA is unknown.
pub fn status_line_lang(input: StatusLineInput<'_>) -> String {
    use crate::i18n::{t, t1};
    let StatusLineInput {
        lang,
        current_file,
        current_file_size,
        percent,
        bytes_per_sec,
        eta_secs,
        device_count,
        elapsed_secs,
    } = input;
    // English is the canonical form in [`status_line`]: the localized
    // strings below are only for other languages, so the English
    // status line has exactly one implementation. `app.rs` calls this
    // function for every status-line update, which is what keeps
    // [`status_line`] live in the GUI flow.
    if lang == crate::i18n::Lang::En {
        return status_line(
            current_file,
            current_file_size,
            percent,
            bytes_per_sec,
            eta_secs,
            device_count,
            elapsed_secs,
        );
    }
    if current_file.is_empty() {
        let found = t1(lang, "status_devices_found", &device_count.to_string());
        format!("{found} • {}", format_eta(elapsed_secs))
    } else {
        let eta = match eta_secs {
            Some(s) => t1(lang, "status_remaining", &format_eta(s)),
            None => t(lang, "status_calculating").to_string(),
        };
        format!(
            "{} ({}) • {:.1}% • {} • {}",
            current_file,
            format_size_gb(current_file_size),
            percent,
            format_speed(bytes_per_sec),
            eta
        )
    }
}

/// Whole main-window state (the part that is not a Win32 handle).
#[derive(Debug, Clone)]
pub struct AppState {
    pub disks: Vec<DiskView>,
    pub selected_disk: Option<usize>,
    pub iso_path: Option<String>,
    pub iso_is_windows: bool,
    pub iso_is_uefi_bootable: bool,
    pub iso_is_bios_bootable: bool,
    pub iso_sha256: Option<String>,
    /// All four checksums, once computed (FR-08).
    pub iso_checksums: Option<Checksums>,
    /// `true` once SHA-256 has passed for the currently selected ISO.
    pub iso_verified: bool,
    pub partition_scheme: PartitionScheme,
    pub target_system: TargetSystem,
    pub image_option: String,
    /// DD vs ISO (file-copy) mode — the Image option combo (FR-10).
    /// Default is ISO mode, like Rufus for ISO images.
    pub write_mode: WriteMode,
    pub format: FormatOptions,
    pub status: Status,
    pub wue: WueOptions,
    pub writing: bool,
    pub elapsed_secs: u64,
    /// Last progress values, for the bottom status line.
    pub current_file: String,
    pub current_file_size: u64,
    pub bytes_per_sec: f64,
    pub eta_secs: Option<u64>,
    pub percent: f32,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            disks: Vec::new(),
            selected_disk: None,
            iso_path: None,
            iso_is_windows: false,
            iso_is_uefi_bootable: false,
            iso_is_bios_bootable: false,
            iso_sha256: None,
            iso_checksums: None,
            iso_verified: false,
            partition_scheme: PartitionScheme::Gpt,
            target_system: TargetSystem::UefiNonCsm,
            image_option: "Standard Windows installation".to_string(),
            write_mode: WriteMode::Iso,
            format: FormatOptions::default(),
            status: Status::Ready,
            wue: WueOptions::default(),
            writing: false,
            elapsed_secs: 0,
            current_file: String::new(),
            current_file_size: 0,
            bytes_per_sec: 0.0,
            eta_secs: None,
            percent: 0.0,
        }
    }
}

impl AppState {
    /// The currently selected disk, if the selection index is valid.
    pub fn selected_disk(&self) -> Option<&DiskView> {
        self.selected_disk.and_then(|i| self.disks.get(i))
    }

    /// The wrong-disk rule: a system disk (or any unsafe target) blocks
    /// the write. The danger panel is shown and START is disabled.
    pub fn selected_disk_blocked(&self) -> bool {
        match self.selected_disk() {
            Some(d) => !is_safe_target(d),
            None => false,
        }
    }

    /// START is enabled only when: a safe disk is selected, an ISO is
    /// selected, its SHA-256 has PASSED, and no write is in progress.
    pub fn start_enabled(&self) -> bool {
        if self.writing {
            return false;
        }
        if self.selected_disk_blocked() {
            return false;
        }
        if self.selected_disk().is_none() {
            return false;
        }
        if self.iso_path.is_none() || !self.iso_verified {
            return false;
        }
        true
    }

    /// i18n key for the bottom-right button (interaction V-06, video
    /// D-09): `"cancel"` while an operation is running — checksum
    /// verify, write, verify-after-write, or the `writing` flag — and
    /// `"close_button"` (CLOSE) when idle. `app.rs` draws the button
    /// with `t(lang, self.close_cancel_key())`; the click behaviour
    /// (cancel the run vs close the window) already branches on the
    /// same condition in `on_cancel_clicked` and is unchanged.
    pub fn close_cancel_key(&self) -> &'static str {
        if self.writing || self.status.is_busy() {
            "cancel"
        } else {
            "close_button"
        }
    }

    /// Auto Mode (FR-01): pick partition scheme / target system / file
    /// system from the ISO's own properties. Called after `analyse_iso`.
    pub fn apply_iso_auto(&mut self, is_windows: bool, is_uefi: bool, is_bios: bool) {
        self.iso_is_windows = is_windows;
        self.iso_is_uefi_bootable = is_uefi;
        self.iso_is_bios_bootable = is_bios;
        if is_uefi && !is_bios {
            self.partition_scheme = PartitionScheme::Gpt;
            self.target_system = TargetSystem::UefiNonCsm;
        } else if is_bios && !is_uefi {
            self.partition_scheme = PartitionScheme::Mbr;
            self.target_system = TargetSystem::Bios;
        } else if is_uefi && is_bios {
            self.partition_scheme = PartitionScheme::Gpt;
            self.target_system = TargetSystem::UefiNonCsm;
        }
        // Windows installers carry install.wim > 4 GB, which FAT32 cannot
        // hold — NTFS, but only in DD mode (where no formatting happens).
        // In ISO mode this build formats FAT32 only (NTFS needs the
        // Windows OS format path + uefi-ntfs.img — see core `ntfs`), so
        // ISO mode picks FAT32 and a >4 GiB file is refused with that
        // limit instead of writing a stick that cannot boot.
        self.format.file_system = if is_windows && self.write_mode == WriteMode::Dd {
            FileSystem::Ntfs
        } else {
            FileSystem::Fat32
        };
        self.image_option = if is_windows {
            "Standard Windows installation".to_string()
        } else {
            "Standard installation".to_string()
        };
    }

    /// Called when the user picks a different ISO: verification must run
    /// again from scratch — a previous PASS never carries over.
    pub fn on_iso_selected(&mut self, path: String) {
        self.iso_path = Some(path);
        self.iso_sha256 = None;
        self.iso_checksums = None;
        self.iso_verified = false;
        self.status = Status::VerifyingIso;
    }

    /// Switch DD / ISO mode (Image option combo). Switching to ISO mode
    /// also moves the file system to FAT32 — see [`Self::apply_iso_auto`].
    pub fn set_write_mode(&mut self, mode: WriteMode) {
        self.write_mode = mode;
        self.image_option = match mode {
            WriteMode::Iso => {
                if self.iso_is_windows {
                    "Standard Windows installation".to_string()
                } else {
                    "Standard installation".to_string()
                }
            }
            WriteMode::Dd => "DD Image (raw copy)".to_string(),
            WriteMode::WindowsToGo => "Windows To Go".to_string(),
        };
        if mode == WriteMode::Iso {
            self.format.file_system = FileSystem::Fat32;
        }
        if mode == WriteMode::WindowsToGo {
            // Win-To-Go applies a WIM — NTFS only (Rufus `BootCheck`).
            self.format.file_system = FileSystem::Ntfs;
        }
    }
}

// ---------------------------------------------------------------------------
// Dirty-checking for `update_ui()` (interaction V-01)
// ---------------------------------------------------------------------------

/// Which parts of the main window changed since the last `update_ui()`
/// call. `update_ui()` in `app.rs` currently rewrites everything on
/// every call — every timer tick and every progress message: it
/// `CB_RESETCONTENT`s the Boot and Image-option combos (closing an open
/// dropdown) and `SetWindowTextW`s the volume edit (throwing the caret
/// back to the start while the user types). The fix is to write only
/// what changed; this is the type that says what that is.
///
/// `UiSnapshot::capture` takes the snapshot, `UiSnapshot::diff` compares
/// two of them. `App` keeps the last snapshot and, on each `update_ui()`,
/// writes only the parts whose flag is set. See the contract on
/// [`UiSnapshot::diff`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiChanges {
    /// START `EnableWindow` state.
    pub start_enabled: bool,
    /// Danger panel text + layout shift (visibility changed).
    pub danger_panel: bool,
    /// Verify line under Format Options.
    pub verify_line: bool,
    /// Boot combo items (`CB_RESETCONTENT` + re-add).
    pub boot_combo: bool,
    /// Image-option combo items (`CB_RESETCONTENT` + re-add).
    pub image_combo: bool,
    /// Partition-scheme combo selection.
    pub partition_combo: bool,
    /// Target-system combo selection.
    pub target_combo: bool,
    /// File-system combo selection.
    pub fs_combo: bool,
    /// Cluster-size combo selection.
    pub cluster_combo: bool,
    /// Volume-label edit text (`SetWindowTextW` — the caret jump).
    pub volume_label: bool,
    /// Quick / extended-label / bad-blocks checkboxes (+ bad-passes
    /// enable, which follows `check_bad_blocks`).
    pub checkboxes: bool,
    /// Progress bar fraction/text (+ taskbar progress, which follows it).
    pub progress: bool,
    /// Bottom status line.
    pub status_line: bool,
}

impl UiChanges {
    /// No change at all — `update_ui()` writes nothing.
    pub const fn none() -> Self {
        UiChanges {
            start_enabled: false,
            danger_panel: false,
            verify_line: false,
            boot_combo: false,
            image_combo: false,
            partition_combo: false,
            target_combo: false,
            fs_combo: false,
            cluster_combo: false,
            volume_label: false,
            checkboxes: false,
            progress: false,
            status_line: false,
        }
    }

    /// Everything changed — used when the language changes (every
    /// rendered string is different) or when there is no previous
    /// snapshot (first paint).
    pub const fn all() -> Self {
        UiChanges {
            start_enabled: true,
            danger_panel: true,
            verify_line: true,
            boot_combo: true,
            image_combo: true,
            partition_combo: true,
            target_combo: true,
            fs_combo: true,
            cluster_combo: true,
            volume_label: true,
            checkboxes: true,
            progress: true,
            status_line: true,
        }
    }

    /// `true` when at least one part changed.
    pub fn any(&self) -> bool {
        *self != UiChanges::none()
    }
}

/// Snapshot of the `AppState` values `update_ui()` paints, taken so the
/// next call can tell what actually changed. Only inputs are stored —
/// every rendered string `update_ui()` writes is a pure function of
/// these inputs plus the language, so comparing inputs is exactly
/// comparing what would be painted (the tests cross-check `diff`
/// against the rendered strings).
///
/// Two subtleties, both deliberate:
/// * The verify line only reads `percent` / `bytes_per_sec` /
///   `eta_secs` while the status is `VerifyingIso` — during a write
///   the same fields change every chunk but the verify line still
///   reads "SHA-256: PASS", so the progress comparison is gated on
///   the status. The status itself is always compared, so leaving
///   `VerifyingIso` still refreshes the line.
/// * The status line only reads the progress fields while a file is
///   being copied (`current_file` non-empty); idle it reads only
///   `device_count` and `elapsed_secs` — so a verify chunk does not
///   rewrite the idle status line either.
#[derive(Debug, Clone, PartialEq)]
pub struct UiSnapshot {
    /// UI language the rendered strings were captured in.
    pub lang: crate::i18n::Lang,
    pub start_enabled: bool,
    pub danger_visible: bool,
    pub status: Status,
    pub iso_verified: bool,
    pub iso_sha256: Option<String>,
    pub iso_selected: bool,
    pub iso_path: Option<String>,
    pub image_option: String,
    pub write_mode: WriteMode,
    pub iso_is_windows: bool,
    pub partition_scheme: PartitionScheme,
    pub target_system: TargetSystem,
    pub file_system: FileSystem,
    pub cluster_size: ClusterSize,
    pub volume_label: String,
    pub quick_format: bool,
    pub create_extended_label: bool,
    pub check_bad_blocks: bool,
    pub current_file: String,
    pub current_file_size: u64,
    pub percent: f32,
    pub bytes_per_sec: f64,
    pub eta_secs: Option<u64>,
    pub device_count: usize,
    pub elapsed_secs: u64,
}

impl UiSnapshot {
    /// Capture the paint inputs from a state. `lang` is the language
    /// the strings are rendered in — it is stored so a language switch
    /// is detected by [`Self::diff`] as a full refresh.
    pub fn capture(state: &AppState, lang: crate::i18n::Lang) -> Self {
        UiSnapshot {
            lang,
            start_enabled: state.start_enabled(),
            danger_visible: state.selected_disk_blocked(),
            status: state.status.clone(),
            iso_verified: state.iso_verified,
            iso_sha256: state.iso_sha256.clone(),
            iso_selected: state.iso_path.is_some(),
            iso_path: state.iso_path.clone(),
            image_option: state.image_option.clone(),
            write_mode: state.write_mode,
            iso_is_windows: state.iso_is_windows,
            partition_scheme: state.partition_scheme,
            target_system: state.target_system,
            file_system: state.format.file_system,
            cluster_size: state.format.cluster_size,
            volume_label: state.format.volume_label.clone(),
            quick_format: state.format.quick_format,
            create_extended_label: state.format.create_extended_label,
            check_bad_blocks: state.format.check_bad_blocks,
            current_file: state.current_file.clone(),
            current_file_size: state.current_file_size,
            percent: state.percent,
            bytes_per_sec: state.bytes_per_sec,
            eta_secs: state.eta_secs,
            device_count: state.disks.len(),
            elapsed_secs: state.elapsed_secs,
        }
    }

    /// Compare with the previous snapshot: which parts `update_ui()`
    /// must rewrite.
    ///
    /// Contract for C2 (`app.rs`):
    /// * Keep the last snapshot in `App` (initially `None`).
    /// * On each `update_ui()`: capture a new snapshot, `let changes
    ///   = new.diff(old)` (or `UiChanges::all()` when there is no old
    ///   snapshot), write only the flagged parts, then store the new
    ///   snapshot — store it even when nothing was written, so the
    ///   next call still compares against the latest state.
    /// * The timer tick therefore rewrites only the status line
    ///   (elapsed seconds) and the progress bar while a job runs —
    ///   never the combos or the volume edit, so an open dropdown
    ///   stays open and the caret stays where the user put it.
    /// * A language switch is a full refresh (`diff` returns
    ///   [`UiChanges::all`] when `lang` differs).
    /// * Floats compare exactly: the same percent/speed value means
    ///   the same painted text. A NaN would compare unequal to
    ///   itself and rewrite every time (safe direction — a stale
    ///   line is worse than a redundant write); progress values are
    ///   clamped to 0–100 upstream, so NaN is not expected.
    pub fn diff(&self, prev: &Self) -> UiChanges {
        if self.lang != prev.lang {
            return UiChanges::all();
        }
        let progress_changed = self.percent != prev.percent
            || self.bytes_per_sec != prev.bytes_per_sec
            || self.eta_secs != prev.eta_secs;
        UiChanges {
            start_enabled: self.start_enabled != prev.start_enabled,
            danger_panel: self.danger_visible != prev.danger_visible,
            verify_line: self.status != prev.status
                || self.iso_verified != prev.iso_verified
                || self.iso_sha256 != prev.iso_sha256
                || self.iso_selected != prev.iso_selected
                || (self.status == Status::VerifyingIso && progress_changed),
            boot_combo: self.iso_path != prev.iso_path || self.iso_verified != prev.iso_verified,
            image_combo: self.image_option != prev.image_option
                || self.write_mode != prev.write_mode
                || self.iso_is_windows != prev.iso_is_windows,
            partition_combo: self.partition_scheme != prev.partition_scheme,
            target_combo: self.target_system != prev.target_system,
            fs_combo: self.file_system != prev.file_system,
            cluster_combo: self.cluster_size != prev.cluster_size,
            volume_label: self.volume_label != prev.volume_label,
            checkboxes: self.quick_format != prev.quick_format
                || self.create_extended_label != prev.create_extended_label
                || self.check_bad_blocks != prev.check_bad_blocks,
            progress: self.status != prev.status || self.percent != prev.percent,
            status_line: if self.current_file.is_empty() {
                // Idle form reads only device count + elapsed time.
                self.current_file != prev.current_file
                    || self.device_count != prev.device_count
                    || self.elapsed_secs != prev.elapsed_secs
            } else {
                // Busy form reads the progress fields too.
                self.current_file != prev.current_file
                    || self.current_file_size != prev.current_file_size
                    || self.percent != prev.percent
                    || self.bytes_per_sec != prev.bytes_per_sec
                    || self.eta_secs != prev.eta_secs
            },
        }
    }
}

// ---------------------------------------------------------------------------
// Worker-thread bookkeeping (P0: threading / double-write fix)
// ---------------------------------------------------------------------------

/// Which background job a worker thread is doing. At most one thread
/// per job kind: a second write must never start while the first is
/// still running (two threads writing the same disk), and a second
/// disk enumeration must not stack on top of the first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkerKind {
    /// `list_disks()` enumeration (`refresh_disks`).
    DiskRefresh,
    /// ISO analysis (`analyse_iso` in `on_iso_chosen`).
    IsoAnalyse,
    /// SHA-256 verification (`checksums_file` in `start_verify`).
    Verify,
    /// The actual disk write (`write_dd` / `write_iso_mode` /
    /// Windows To Go in `proceed_after_boot_check`).
    Write,
}

/// Owns the `JoinHandle`s of the App's worker threads so they can be
/// checked (`is_alive`), refused while busy, and joined on shutdown
/// instead of being detached and forgotten. `JoinHandle<()>` is
/// platform-independent, so this lives in `state.rs` and is
/// unit-tested on Linux; `app.rs` keeps one inside `App`.
#[derive(Default)]
pub struct WorkerRegistry {
    workers: Vec<(WorkerKind, std::thread::JoinHandle<()>)>,
}

impl WorkerRegistry {
    /// Create an empty worker registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a freshly spawned worker. Finished handles are pruned
    /// first so the list only ever holds live threads.
    pub fn register(&mut self, kind: WorkerKind, handle: std::thread::JoinHandle<()>) {
        self.prune();
        self.workers.push((kind, handle));
    }

    /// Drop the handles of threads that already finished.
    pub fn prune(&mut self) {
        self.workers.retain(|(_, h)| !h.is_finished());
    }

    /// `true` while a worker of this kind is still running.
    pub fn is_alive(&mut self, kind: WorkerKind) -> bool {
        self.prune();
        self.workers.iter().any(|(k, _)| *k == kind)
    }

    /// `true` while any worker is still running.
    pub fn any_alive(&mut self) -> bool {
        self.prune();
        !self.workers.is_empty()
    }

    /// Number of workers still running.
    pub fn alive_count(&mut self) -> usize {
        self.prune();
        self.workers.len()
    }

    /// Take every handle out of the registry (shutdown path — the
    /// caller joins them with [`join_workers_timeout`]).
    pub fn take_all(&mut self) -> Vec<(WorkerKind, std::thread::JoinHandle<()>)> {
        std::mem::take(&mut self.workers)
    }
}

/// Join drained worker handles with a bounded wait: each handle is
/// joined as soon as `is_finished()` reports it done; handles still
/// running past `timeout` are dropped (detached — they exit on their
/// own when they notice the cancel flag, and only `PostMessageW`
/// back, which fails harmlessly once the window is gone). Returns
/// how many workers were still running at the deadline.
pub fn join_workers_timeout(
    handles: Vec<(WorkerKind, std::thread::JoinHandle<()>)>,
    timeout: std::time::Duration,
) -> usize {
    let deadline = std::time::Instant::now() + timeout;
    let mut remaining = handles;
    while !remaining.is_empty() {
        let mut i = 0;
        while i < remaining.len() {
            if remaining[i].1.is_finished() {
                let (_, h) = remaining.remove(i);
                let _ = h.join();
            } else {
                i += 1;
            }
        }
        if remaining.is_empty() {
            break;
        }
        if std::time::Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    remaining.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usb() -> DiskView {
        DiskView {
            index: 1,
            name: "CCCOMA_X64FRE_EN-GB_DV9".into(),
            size_bytes: 8_000_000_000,
            serial: "1234ABCD".into(),
            removable: true,
            is_system: false,
            drive_letter: Some('F'),
            bus_type: "USB".into(),
        }
    }

    fn system_disk() -> DiskView {
        DiskView {
            index: 0,
            name: "NVMe SSD".into(),
            size_bytes: 512_000_000_000,
            serial: "SYS001".into(),
            removable: false,
            is_system: true,
            drive_letter: Some('C'),
            bus_type: "NVMe".into(),
        }
    }

    #[test]
    fn system_disk_blocks_start() {
        let s = AppState {
            disks: vec![system_disk(), usb()],
            selected_disk: Some(0),
            iso_path: Some("win11.iso".into()),
            iso_verified: true,
            ..Default::default()
        };
        assert!(s.selected_disk_blocked());
        assert!(!s.start_enabled());
    }

    #[test]
    fn start_needs_verified_iso() {
        let mut s = AppState {
            disks: vec![usb()],
            selected_disk: Some(0),
            iso_path: Some("win11.iso".into()),
            ..Default::default()
        };
        assert!(!s.start_enabled());
        s.iso_verified = true;
        assert!(s.start_enabled());
    }

    #[test]
    fn verifying_blocks_start_and_resets_on_new_iso() {
        let mut s = AppState {
            disks: vec![usb()],
            selected_disk: Some(0),
            ..Default::default()
        };
        s.on_iso_selected("a.iso".into());
        assert_eq!(s.status, Status::VerifyingIso);
        assert!(!s.start_enabled());
        s.iso_verified = true;
        s.on_iso_selected("b.iso".into());
        assert!(!s.iso_verified);
        assert!(!s.start_enabled());
    }

    #[test]
    fn auto_mode_windows_uefi_is_gpt_ntfs_in_dd_mode() {
        let mut s = AppState::default();
        s.set_write_mode(WriteMode::Dd);
        s.apply_iso_auto(true, true, false);
        assert_eq!(s.partition_scheme, PartitionScheme::Gpt);
        assert_eq!(s.target_system, TargetSystem::UefiNonCsm);
        assert_eq!(s.format.file_system, FileSystem::Ntfs);
    }

    #[test]
    fn auto_mode_windows_uefi_is_gpt_fat32_in_iso_mode() {
        // ISO mode formats FAT32 only in this build (NTFS needs the
        // Windows OS format path + uefi-ntfs.img).
        let mut s = AppState::default();
        assert_eq!(s.write_mode, WriteMode::Iso);
        s.apply_iso_auto(true, true, false);
        assert_eq!(s.partition_scheme, PartitionScheme::Gpt);
        assert_eq!(s.format.file_system, FileSystem::Fat32);
    }

    #[test]
    fn set_write_mode_updates_image_option_and_fs() {
        let mut s = AppState {
            iso_is_windows: true,
            ..Default::default()
        };
        s.set_write_mode(WriteMode::Dd);
        assert_eq!(s.image_option, "DD Image (raw copy)");
        s.set_write_mode(WriteMode::Iso);
        assert_eq!(s.image_option, "Standard Windows installation");
        assert_eq!(s.format.file_system, FileSystem::Fat32);
        s.set_write_mode(WriteMode::WindowsToGo);
        assert_eq!(s.image_option, "Windows To Go");
        assert_eq!(s.format.file_system, FileSystem::Ntfs);
    }

    #[test]
    fn auto_mode_bios_only_is_mbr() {
        let mut s = AppState::default();
        s.apply_iso_auto(false, false, true);
        assert_eq!(s.partition_scheme, PartitionScheme::Mbr);
        assert_eq!(s.target_system, TargetSystem::Bios);
    }

    #[test]
    fn status_bar_text_single_status() {
        assert_eq!(Status::Ready.bar_text(), "READY");
        assert_eq!(
            Status::VerifyingIso.bar_text(),
            "Computing image checksums…"
        );
        assert_eq!(
            Status::Writing { percent: 86.0 }.bar_text(),
            "Copying ISO files: 86.0%"
        );
        assert!((Status::Writing { percent: 86.0 }.bar_fraction() - 0.86).abs() < 0.001);
    }

    #[test]
    fn verify_progress_bar_fills_with_live_percent() {
        // The video bug: VerifyingIso's bar sat at 0.0 forever.
        let (fraction, text) = progress_bar_view(&Status::VerifyingIso, 42.5);
        assert!((fraction - 0.425).abs() < 0.001);
        assert_eq!(text, "Computing image checksums: 42.5%");
        // Other statuses are untouched.
        let (fraction, text) = progress_bar_view(&Status::Ready, 42.5);
        assert!((fraction - 1.0).abs() < 0.001);
        assert_eq!(text, "READY");
        let (fraction, text) = progress_bar_view(&Status::Writing { percent: 86.0 }, 42.5);
        assert!((fraction - 0.86).abs() < 0.001);
        assert_eq!(text, "Copying ISO files: 86.0%");
    }

    #[test]
    fn verify_line_shows_percent_speed_eta() {
        assert_eq!(verify_line(0.0, 0.0, None), "Computing image checksums…");
        assert_eq!(
            verify_line(42.5, 128_000_000.0, Some(23)),
            "Computing image checksums: 42.5% • 128 MB/s • ETA 00:00:23"
        );
        assert_eq!(
            verify_line(42.5, 128_000_000.0, None),
            "Computing image checksums: 42.5% • 128 MB/s"
        );
    }

    #[test]
    fn verify_line_localized() {
        use crate::i18n::Lang;
        assert_eq!(
            verify_line_lang(Lang::Bn, 0.0, 0.0, None),
            "ইমেজ চেকসাম হিসাব করা হচ্ছে…"
        );
        assert_eq!(
            verify_line_lang(Lang::Bn, 42.5, 128_000_000.0, Some(23)),
            "ইমেজ চেকসাম হিসাব করা হচ্ছে: 42.5% • 128 MB/s • ETA 00:00:23"
        );
        let (_, text) = progress_bar_view_lang(Lang::Bn, &Status::VerifyingIso, 42.5);
        assert_eq!(text, "ইমেজ চেকসাম হিসাব করা হচ্ছে: 42.5%");
        // Other statuses keep the English bar text (see
        // `progress_bar_view_lang`): only the verifying branch is
        // localized in this step.
        let (_, text) = progress_bar_view_lang(Lang::Bn, &Status::Ready, 0.0);
        assert_eq!(text, "READY");
    }

    #[test]
    fn verify_line_for_state_forms() {
        use crate::i18n::Lang;
        let idle = AppState::default();
        assert_eq!(
            verify_line_for_state(Lang::En, &idle),
            "SHA-256: select an ISO to verify"
        );
        assert_eq!(
            verify_line_for_state(Lang::Bn, &idle),
            "SHA-256: যাচাই করতে একটি ISO নির্বাচন করুন"
        );
        let mut s = AppState {
            iso_path: Some("win11.iso".into()),
            ..Default::default()
        };
        assert_eq!(
            verify_line_for_state(Lang::En, &s),
            "SHA-256: not verified yet"
        );
        s.status = Status::VerifyingIso;
        s.percent = 42.5;
        s.bytes_per_sec = 128_000_000.0;
        s.eta_secs = Some(23);
        assert_eq!(
            verify_line_for_state(Lang::En, &s),
            "Computing image checksums: 42.5% • 128 MB/s • ETA 00:00:23"
        );
        s.status = Status::VerifyFailed("disk full".into());
        assert_eq!(
            verify_line_for_state(Lang::En, &s),
            "SHA-256: FAILED — disk full"
        );
        s.status = Status::Verified;
        s.iso_verified = true;
        s.iso_sha256 = Some("ab12".into());
        assert_eq!(verify_line_for_state(Lang::En, &s), "SHA-256: PASS ✓  ab12");
        assert_eq!(verify_line_for_state(Lang::Bn, &s), "SHA-256: সফল ✓  ab12");
    }

    #[test]
    fn close_cancel_key_idle_vs_busy() {
        let mut s = AppState::default();
        assert_eq!(s.close_cancel_key(), "close_button");
        assert!(!s.status.is_busy());
        s.status = Status::VerifyingIso;
        assert!(s.status.is_busy());
        assert_eq!(s.close_cancel_key(), "cancel");
        s.status = Status::Writing { percent: 10.0 };
        assert_eq!(s.close_cancel_key(), "cancel");
        s.status = Status::VerifyingAfterWrite;
        assert_eq!(s.close_cancel_key(), "cancel");
        s.status = Status::Verified;
        assert_eq!(s.close_cancel_key(), "close_button");
        s.status = Status::VerifyFailed("x".into());
        assert_eq!(s.close_cancel_key(), "close_button");
        s.status = Status::Done;
        assert_eq!(s.close_cancel_key(), "close_button");
        // The `writing` flag alone also means CANCEL.
        s.writing = true;
        assert_eq!(s.close_cancel_key(), "cancel");
    }

    fn snapshot_base() -> AppState {
        AppState {
            disks: vec![usb()],
            selected_disk: Some(0),
            iso_path: Some("isos/win11.iso".into()),
            ..Default::default()
        }
    }

    #[test]
    fn ui_snapshot_identical_is_no_change() {
        use crate::i18n::Lang;
        let s = snapshot_base();
        let a = UiSnapshot::capture(&s, Lang::En);
        let b = UiSnapshot::capture(&s, Lang::En);
        assert_eq!(a.diff(&b), UiChanges::none());
        assert!(!a.diff(&b).any());
    }

    #[test]
    fn ui_snapshot_volume_change_only_rewrites_volume() {
        use crate::i18n::Lang;
        let s = snapshot_base();
        let prev = UiSnapshot::capture(&s, Lang::En);
        let mut next = s.clone();
        next.format.volume_label = "WIN11".into();
        let changes = UiSnapshot::capture(&next, Lang::En).diff(&prev);
        assert!(changes.volume_label);
        assert_eq!(
            changes,
            UiChanges {
                volume_label: true,
                ..UiChanges::none()
            }
        );
    }

    #[test]
    fn ui_snapshot_timer_tick_rewrites_only_status_line() {
        use crate::i18n::Lang;
        let s = snapshot_base();
        let prev = UiSnapshot::capture(&s, Lang::En);
        let mut next = s.clone();
        next.elapsed_secs = 5;
        let changes = UiSnapshot::capture(&next, Lang::En).diff(&prev);
        assert_eq!(
            changes,
            UiChanges {
                status_line: true,
                ..UiChanges::none()
            }
        );
    }

    #[test]
    fn ui_snapshot_verify_chunk_rewrites_verify_and_progress_only() {
        use crate::i18n::Lang;
        let mut s = snapshot_base();
        s.status = Status::VerifyingIso;
        let prev = UiSnapshot::capture(&s, Lang::En);
        let mut next = s.clone();
        next.percent = 42.5;
        next.bytes_per_sec = 128_000_000.0;
        next.eta_secs = Some(23);
        let changes = UiSnapshot::capture(&next, Lang::En).diff(&prev);
        assert!(changes.verify_line);
        assert!(changes.progress);
        // Idle status line ("N device(s) found • elapsed") does not
        // read the progress fields, so it is not rewritten.
        assert!(!changes.status_line);
        assert!(!changes.volume_label);
        assert!(!changes.boot_combo);
        assert!(!changes.image_combo);
    }

    #[test]
    fn ui_snapshot_iso_selected_rebuilds_boot_combo_and_verify_line() {
        use crate::i18n::Lang;
        let s = snapshot_base();
        let prev = UiSnapshot::capture(&s, Lang::En);
        let mut next = s.clone();
        next.on_iso_selected("isos/win10.iso".into());
        let changes = UiSnapshot::capture(&next, Lang::En).diff(&prev);
        assert!(changes.boot_combo);
        assert!(changes.verify_line);
        assert!(changes.progress);
        assert!(!changes.volume_label);
        assert!(!changes.image_combo);
    }

    #[test]
    fn ui_snapshot_danger_toggle_only_moves_danger_panel() {
        use crate::i18n::Lang;
        let s = snapshot_base();
        let prev = UiSnapshot::capture(&s, Lang::En);
        // Same disk count (so the idle status line is unchanged),
        // only the selected disk becomes the system disk.
        let mut next = s.clone();
        next.disks = vec![system_disk()];
        next.selected_disk = Some(0);
        let changes = UiSnapshot::capture(&next, Lang::En).diff(&prev);
        assert_eq!(
            changes,
            UiChanges {
                danger_panel: true,
                ..UiChanges::none()
            }
        );
    }

    #[test]
    fn ui_snapshot_language_change_is_full_refresh() {
        use crate::i18n::Lang;
        let s = snapshot_base();
        let prev = UiSnapshot::capture(&s, Lang::En);
        let changes = UiSnapshot::capture(&s, Lang::Bn).diff(&prev);
        assert_eq!(changes, UiChanges::all());
        assert!(changes.any());
    }

    #[test]
    fn ui_snapshot_diff_matches_rendered_strings() {
        // The diff must agree with the strings update_ui() would paint:
        // a flag is set exactly when the rendered text differs.
        use crate::i18n::Lang;
        let mut s = snapshot_base();
        s.status = Status::VerifyingIso;
        let prev = UiSnapshot::capture(&s, Lang::En);
        let mut next = s.clone();
        next.percent = 42.5;
        next.bytes_per_sec = 128_000_000.0;
        next.eta_secs = Some(23);
        let snap = UiSnapshot::capture(&next, Lang::En);
        let changes = snap.diff(&prev);
        let line_changed =
            verify_line_for_state(Lang::En, &next) != verify_line_for_state(Lang::En, &s);
        assert_eq!(changes.verify_line, line_changed);
        let bar_changed = progress_bar_view_lang(Lang::En, &next.status, next.percent)
            != progress_bar_view_lang(Lang::En, &s.status, s.percent);
        assert_eq!(changes.progress, bar_changed);
        let status_changed = status_line_lang(StatusLineInput {
            lang: Lang::En,
            current_file: &next.current_file,
            current_file_size: next.current_file_size,
            percent: next.percent,
            bytes_per_sec: next.bytes_per_sec,
            eta_secs: next.eta_secs,
            device_count: next.disks.len(),
            elapsed_secs: next.elapsed_secs,
        }) != status_line_lang(StatusLineInput {
            lang: Lang::En,
            current_file: &s.current_file,
            current_file_size: s.current_file_size,
            percent: s.percent,
            bytes_per_sec: s.bytes_per_sec,
            eta_secs: s.eta_secs,
            device_count: s.disks.len(),
            elapsed_secs: s.elapsed_secs,
        });
        assert_eq!(changes.status_line, status_changed);
        // Same check while writing: the status line DOES follow the
        // progress fields then.
        let mut w = s.clone();
        w.status = Status::Writing { percent: 10.0 };
        w.current_file = r"F:\sources\install.wim".into();
        w.current_file_size = 4_400_000_000;
        w.percent = 10.0;
        let prev_w = UiSnapshot::capture(&w, Lang::En);
        let mut w2 = w.clone();
        w2.percent = 11.0;
        let changes_w = UiSnapshot::capture(&w2, Lang::En).diff(&prev_w);
        assert!(changes_w.status_line);
        assert!(changes_w.progress);
        assert!(!changes_w.verify_line);
    }

    #[test]
    fn disk_display_matches_approved_ui() {
        assert_eq!(usb().display(), "CCCOMA_X64FRE_EN-GB_DV9 (F:) [8 GB]");
    }

    #[test]
    fn status_line_shapes() {
        let idle = status_line("", 0, 0.0, 0.0, None, 1, 0);
        assert_eq!(idle, "1 device(s) found • 00:00:00");
        let busy = status_line(
            r"F:\sources\install.wim",
            4_400_000_000,
            86.0,
            42_000_000.0,
            Some(46),
            1,
            46,
        );
        assert_eq!(
            busy,
            r"F:\sources\install.wim (4 GB) • 86.0% • 42 MB/s • 00:00:46 remaining"
        );
    }

    #[test]
    fn status_line_localized() {
        use crate::i18n::Lang;
        // Bengali idle + busy (ETA known and unknown).
        let idle = status_line_lang(StatusLineInput {
            lang: Lang::Bn,
            current_file: "",
            current_file_size: 0,
            percent: 0.0,
            bytes_per_sec: 0.0,
            eta_secs: None,
            device_count: 3,
            elapsed_secs: 5,
        });
        assert_eq!(idle, "3টি ডিভাইস পাওয়া গেছে • 00:00:05");
        let busy = status_line_lang(StatusLineInput {
            lang: Lang::Bn,
            current_file: r"F:\sources\install.wim",
            current_file_size: 4_400_000_000,
            percent: 86.0,
            bytes_per_sec: 42_000_000.0,
            eta_secs: Some(46),
            device_count: 1,
            elapsed_secs: 46,
        });
        assert_eq!(
            busy,
            r"F:\sources\install.wim (4 GB) • 86.0% • 42 MB/s • 00:00:46 বাকি"
        );
        let unknown = status_line_lang(StatusLineInput {
            lang: Lang::Bn,
            current_file: "f",
            current_file_size: 100,
            percent: 10.0,
            bytes_per_sec: 0.0,
            eta_secs: None,
            device_count: 1,
            elapsed_secs: 1,
        });
        assert!(unknown.ends_with("হিসাব করা হচ্ছে…"), "{unknown}");
        // English wrapper agrees with the localized English form.
        let en = status_line_lang(StatusLineInput {
            lang: Lang::En,
            current_file: "",
            current_file_size: 0,
            percent: 0.0,
            bytes_per_sec: 0.0,
            eta_secs: None,
            device_count: 2,
            elapsed_secs: 0,
        });
        assert_eq!(en, status_line("", 0, 0.0, 0.0, None, 2, 0));
    }

    #[test]
    fn worker_registry_tracks_liveness() {
        let mut reg = WorkerRegistry::new();
        assert!(!reg.is_alive(WorkerKind::Write));
        assert!(!reg.any_alive());
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let h = std::thread::spawn(move || {
            let _ = rx.recv();
        });
        reg.register(WorkerKind::Write, h);
        assert!(reg.is_alive(WorkerKind::Write));
        assert!(reg.any_alive());
        assert_eq!(reg.alive_count(), 1);
        assert!(!reg.is_alive(WorkerKind::Verify));
        let _ = tx.send(());
        // The thread exits after the send; poll until prune clears it.
        for _ in 0..200 {
            if !reg.is_alive(WorkerKind::Write) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!reg.any_alive());
        assert_eq!(reg.alive_count(), 0);
    }

    #[test]
    fn worker_registry_second_write_refused_while_busy() {
        // The double-write guard in app.rs is exactly this check:
        // a live Write worker means START must not spawn another.
        let mut reg = WorkerRegistry::new();
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        reg.register(
            WorkerKind::Write,
            std::thread::spawn(move || {
                let _ = rx.recv();
            }),
        );
        assert!(reg.is_alive(WorkerKind::Write));
        let _ = tx.send(());
    }

    #[test]
    fn join_workers_timeout_joins_finished_and_reports_stuck() {
        let done = std::thread::spawn(|| {});
        let stuck = std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(30));
        });
        let still = join_workers_timeout(
            vec![(WorkerKind::Write, done), (WorkerKind::Verify, stuck)],
            std::time::Duration::from_millis(50),
        );
        assert_eq!(still, 1);
        // The stuck thread is detached by the timeout path; it exits
        // on its own after its sleep and never blocks test exit.
    }

    #[test]
    fn join_workers_timeout_empty_is_zero() {
        assert_eq!(
            join_workers_timeout(vec![], std::time::Duration::from_millis(10)),
            0
        );
    }
}
