//! USB speed test (Group 1, Agent 5).
//!
//! Measures sequential read/write throughput of a USB target the way
//! Rufus's UI reports MB/s during a write — but as a standalone,
//! non-destructive test that never touches a real disk:
//!
//! - [`measure_read_speed`] reads an existing file (e.g. the ISO, or a
//!   file just written to the stick) in 1 MiB chunks and reports
//!   bytes/sec from wall-clock time.
//! - [`measure_write_speed`] writes a temporary file of
//!   [`SpeedTestConfig::size_bytes`] into a directory the caller owns
//!   (a temp dir in tests; on Windows the freshly formatted USB volume)
//!   and then deletes it. It never writes to a raw device.
//! - [`SpeedSample::throughput`] / [`SpeedResult::verdict`] are pure
//!   functions, unit-tested without any I/O, so the classification
//!   thresholds (USB 2.0 / 3.x / slow-stick warnings) are pinned.
//!
//! Classification thresholds (sequential, real-world, not bus maxima):
//! USB 2.0 tops out ≈ 35 MiB/s; a stick slower than 5 MiB/s write is
//! flagged `Slow` (Rufus-era USB 2.0 sticks and failing flash); below
//! 1 MiB/s is `Failing` — likely bad flash, run the bad-block check.

use crate::error::KalabootError;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Chunk size for speed measurement (1 MiB, same as the write path).
pub const SPEED_CHUNK: usize = 1024 * 1024;

/// One throughput sample: bytes moved in `elapsed` wall-clock time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedSample {
    pub bytes: u64,
    pub elapsed: Duration,
}

impl SpeedSample {
    /// Create a throughput sample from the bytes moved and the wall-clock time taken.
    pub fn new(bytes: u64, elapsed: Duration) -> Self {
        SpeedSample { bytes, elapsed }
    }

    /// Bytes per second; 0.0 when nothing was moved or no time elapsed.
    pub fn bytes_per_sec(&self) -> f64 {
        let secs = self.elapsed.as_secs_f64();
        if secs > 0.0 && self.bytes > 0 {
            self.bytes as f64 / secs
        } else {
            0.0
        }
    }

    /// MiB/s (1 MiB = 1024*1024 bytes) — the unit the UI shows.
    pub fn mib_per_sec(&self) -> f64 {
        self.bytes_per_sec() / (1024.0 * 1024.0)
    }

    /// MB/s (decimal, 1 MB = 1_000_000 bytes) — the unit Rufus shows.
    pub fn mb_per_sec(&self) -> f64 {
        self.bytes_per_sec() / 1_000_000.0
    }

    /// Seconds remaining to move `remaining_bytes` at this speed.
    pub fn eta_secs(&self, remaining_bytes: u64) -> Option<u64> {
        let bps = self.bytes_per_sec();
        if bps > 0.0 && remaining_bytes > 0 {
            Some((remaining_bytes as f64 / bps).ceil() as u64)
        } else {
            None
        }
    }
}

/// Verdict for a measured speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedVerdict {
    /// ≥ 100 MiB/s — USB 3.x-class stick, healthy.
    Fast,
    /// 35–100 MiB/s — normal USB 3.0 stick.
    Normal,
    /// 5–35 MiB/s — USB 2.0-class; usable but slow for large ISOs.
    Usb2,
    /// 1–5 MiB/s — suspiciously slow; warn the user, suggest bad-block check.
    Slow,
    /// < 1 MiB/s — likely failing flash; refuse / recommend replacement.
    Failing,
}

impl SpeedVerdict {
    /// Classify a throughput in MiB/s.
    pub fn classify(mib_per_sec: f64) -> Self {
        if mib_per_sec >= 100.0 {
            SpeedVerdict::Fast
        } else if mib_per_sec >= 35.0 {
            SpeedVerdict::Normal
        } else if mib_per_sec >= 5.0 {
            SpeedVerdict::Usb2
        } else if mib_per_sec >= 1.0 {
            SpeedVerdict::Slow
        } else {
            SpeedVerdict::Failing
        }
    }

    /// Human-readable verdict for the UI, e.g. `"fast (USB 3.x)"`.
    pub fn label(self) -> &'static str {
        match self {
            SpeedVerdict::Fast => "fast (USB 3.x)",
            SpeedVerdict::Normal => "normal (USB 3.0)",
            SpeedVerdict::Usb2 => "USB 2.0 speed",
            SpeedVerdict::Slow => "slow — check device for bad blocks",
            SpeedVerdict::Failing => "failing — replace the USB stick",
        }
    }
}

/// Configuration for a speed test run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeedTestConfig {
    /// Bytes to write/read per test (default 64 MiB — big enough to
    /// defeat OS caches on small sticks, small enough to be quick).
    pub size_bytes: u64,
    /// Chunk size (default [`SPEED_CHUNK`]).
    pub chunk_bytes: usize,
}

impl Default for SpeedTestConfig {
    fn default() -> Self {
        SpeedTestConfig {
            size_bytes: 64 * 1024 * 1024,
            chunk_bytes: SPEED_CHUNK,
        }
    }
}

/// Result of one read+write speed test.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeedResult {
    pub write: SpeedSample,
    pub read: SpeedSample,
    /// Verdict from the *write* speed (writes are the bottleneck).
    pub verdict: SpeedVerdict,
}

impl SpeedResult {
    /// Write throughput in MiB/s.
    pub fn write_mib_per_sec(&self) -> f64 {
        self.write.mib_per_sec()
    }
    /// Read throughput in MiB/s.
    pub fn read_mib_per_sec(&self) -> f64 {
        self.read.mib_per_sec()
    }
    /// One-line UI string, e.g. `Write 42.3 MiB/s · Read 88.1 MiB/s · normal (USB 3.0)`.
    pub fn summary(&self) -> String {
        format!(
            "Write {:.1} MiB/s · Read {:.1} MiB/s · {}",
            self.write_mib_per_sec(),
            self.read_mib_per_sec(),
            self.verdict.label()
        )
    }
}

/// Measure sequential read speed of an existing file. Pure I/O timing;
/// returns `Err` (never panics) when the file cannot be read.
pub fn measure_read_speed(path: &Path) -> Result<SpeedSample, KalabootError> {
    let mut f = std::fs::File::open(path).map_err(|e| crate::error::io_with_path(e, path))?;
    let mut buf = vec![0u8; SPEED_CHUNK];
    let mut bytes: u64 = 0;
    let started = Instant::now();
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| crate::error::io_with_path(e, path))?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
    }
    Ok(SpeedSample::new(bytes, started.elapsed()))
}

/// Measure sequential write speed by writing a temp file of
/// `config.size_bytes` into `dir` and deleting it afterwards.
/// `dir` must be a directory the caller owns — never a raw device.
pub fn measure_write_speed(
    dir: &Path,
    config: SpeedTestConfig,
) -> Result<SpeedSample, KalabootError> {
    let path: PathBuf = dir.join("kalaboot-speed-test.tmp");
    // Guard: delete the temp file on every exit path, including `?`
    // on a mid-write error (disk full / device unplugged).
    struct DeleteOnDrop<'a>(&'a Path);
    impl Drop for DeleteOnDrop<'_> {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(self.0);
        }
    }
    let _guard = DeleteOnDrop(&path);
    let chunk = vec![0xA5u8; config.chunk_bytes.max(1)];
    let mut bytes: u64 = 0;
    let started = Instant::now();
    {
        let mut f =
            std::fs::File::create(&path).map_err(|e| crate::error::io_with_path(e, &path))?;
        let mut left = config.size_bytes;
        while left > 0 {
            let n = (left as usize).min(chunk.len());
            f.write_all(&chunk[..n])
                .map_err(|e| crate::error::io_with_path(e, &path))?;
            bytes += n as u64;
            left -= n as u64;
        }
        f.sync_all()
            .map_err(|e| crate::error::io_with_path(e, &path))?;
    }
    let elapsed = started.elapsed();
    let _ = std::fs::remove_file(&path);
    Ok(SpeedSample::new(bytes, elapsed))
}

/// Full read+write test in `dir`: write a temp file, read it back,
/// delete it. Returns [`SpeedResult`] with the write-based verdict.
pub fn run_speed_test(dir: &Path, config: SpeedTestConfig) -> Result<SpeedResult, KalabootError> {
    let write = measure_write_speed(dir, config)?;
    // Re-create the file for the read phase (write phase deleted it).
    let path: PathBuf = dir.join("kalaboot-speed-test.tmp");
    // Guard: if the read phase fails, the re-created file is still deleted.
    struct DeleteOnDrop<'a>(&'a Path);
    impl Drop for DeleteOnDrop<'_> {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(self.0);
        }
    }
    let _guard = DeleteOnDrop(&path);
    {
        let chunk = vec![0xA5u8; config.chunk_bytes.max(1)];
        let mut f =
            std::fs::File::create(&path).map_err(|e| crate::error::io_with_path(e, &path))?;
        let mut left = config.size_bytes;
        while left > 0 {
            let n = (left as usize).min(chunk.len());
            f.write_all(&chunk[..n])
                .map_err(|e| crate::error::io_with_path(e, &path))?;
            left -= n as u64;
        }
        f.sync_all()
            .map_err(|e| crate::error::io_with_path(e, &path))?;
    }
    let read = measure_read_speed(&path)?;
    let _ = std::fs::remove_file(&path);
    let verdict = SpeedVerdict::classify(write.mib_per_sec());
    Ok(SpeedResult {
        write,
        read,
        verdict,
    })
}

// ---------------------------------------------------------------------------
// GUI wiring (Group 1, 100-agent run, Agent 5 follow-up).
//
// The native GUI (`kalaboot-windows`) was not edited in this run — it
// lives outside this agent's allowed files — so the wiring is pinned
// here in core as types + a progress-reporting entry point the GUI
// calls. The contract the GUI must follow:
//
// 1. Run the test on a worker thread, never the UI thread: a 64 MiB
//    write+read blocks for seconds on a slow stick.
// 2. Show phase + progress: `Writing…` (0–50%), `Reading…` (50–100%),
//    then the one-line [`SpeedResult::summary`].
// 3. A `Failing` verdict must offer the bad-block check next; a
//    `Slow` verdict must warn but still allow the user to continue.
// 4. The temp file is always deleted, even on error (see the `Drop`
//    guard in [`run_speed_test_with_progress`]).
// 5. Units in the UI are MiB/s (this module) — the same unit the
//    write progress in `write.rs` reports, so the two never disagree.
// ---------------------------------------------------------------------------

/// Phase of a speed test, for the GUI progress display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedTestPhase {
    /// Not started yet.
    Idle,
    /// Writing the temp file (progress 0.0–0.5).
    Writing,
    /// Reading the temp file back (progress 0.5–1.0).
    Reading,
    /// Finished; [`SpeedResult`] is available.
    Done,
    /// Failed; see the error string on the UI state.
    Failed,
}

impl SpeedTestPhase {
    /// Short label shown next to the progress bar.
    pub fn label(self) -> &'static str {
        match self {
            SpeedTestPhase::Idle => "Ready",
            SpeedTestPhase::Writing => "Writing test file…",
            SpeedTestPhase::Reading => "Reading test file…",
            SpeedTestPhase::Done => "Speed test complete",
            SpeedTestPhase::Failed => "Speed test failed",
        }
    }
}

/// GUI-side state machine for one speed test run. The GUI owns one of
/// these, drives it from the worker thread's progress callback, and
/// renders `display_text()` — no core/GUI shared mutable state.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeedTestUiState {
    pub phase: SpeedTestPhase,
    /// 0.0–1.0; meaningful while Writing/Reading.
    pub progress: f64,
    pub result: Option<SpeedResult>,
    pub error: Option<String>,
}

impl Default for SpeedTestUiState {
    fn default() -> Self {
        SpeedTestUiState {
            phase: SpeedTestPhase::Idle,
            progress: 0.0,
            result: None,
            error: None,
        }
    }
}

impl SpeedTestUiState {
    /// Reset the UI state and begin the write phase of a speed test.
    pub fn start(&mut self) {
        *self = SpeedTestUiState {
            phase: SpeedTestPhase::Writing,
            progress: 0.0,
            result: None,
            error: None,
        };
    }

    /// Called from the progress callback: `progress` is 0.0–1.0.
    pub fn on_progress(&mut self, progress: f64, phase: SpeedTestPhase) {
        self.phase = phase;
        self.progress = progress.clamp(0.0, 1.0);
    }

    /// Record a completed speed test and move the UI to the Done phase.
    pub fn finish(&mut self, result: SpeedResult) {
        self.phase = SpeedTestPhase::Done;
        self.progress = 1.0;
        self.result = Some(result);
        self.error = None;
    }

    /// Record a speed-test failure with its error message.
    pub fn fail(&mut self, message: impl Into<String>) {
        self.phase = SpeedTestPhase::Failed;
        self.error = Some(message.into());
    }

    /// One line for the GUI status area.
    pub fn display_text(&self) -> String {
        match self.phase {
            SpeedTestPhase::Done => self
                .result
                .as_ref()
                .map(|r| r.summary())
                .unwrap_or_else(|| "Speed test complete".to_string()),
            SpeedTestPhase::Failed => self
                .error
                .as_deref()
                .unwrap_or("Speed test failed")
                .to_string(),
            phase => format!("{} {:.0}%", phase.label(), self.progress * 100.0),
        }
    }

    /// Follow-up action the GUI should offer after a finished test.
    /// `Failing` → bad-block check; `Slow` → warn, allow continue;
    /// anything faster → no follow-up.
    pub fn recommended_follow_up(&self) -> Option<&'static str> {
        match self.result.as_ref().map(|r| r.verdict) {
            Some(SpeedVerdict::Failing) => {
                Some("Run the bad-block check — this stick looks like failing flash")
            }
            Some(SpeedVerdict::Slow) => {
                Some("Slow stick — consider the bad-block check before writing a large ISO")
            }
            _ => None,
        }
    }
}

/// GUI wiring spec: constants the native GUI must use so the button,
/// defaults and warnings match this module (single source of truth).
pub struct GuiSpeedTestSpec;

impl GuiSpeedTestSpec {
    /// Button label in the main window (next to the drive picker).
    pub const BUTTON_LABEL: &'static str = "Test speed";
    /// Default test size (64 MiB): big enough to defeat OS caches on
    /// small sticks, small enough to finish in seconds.
    pub const DEFAULT_SIZE_BYTES: u64 = 64 * 1024 * 1024;
    /// Write speed below this is shown as a warning, not just a number.
    pub const WARN_BELOW_MIB_PER_SEC: f64 = 5.0;
    /// The test must run on a worker thread; the UI thread only renders
    /// [`SpeedTestUiState`]. `true` documents the requirement for the
    /// GUI author — there is no API to run it on the UI thread.
    pub const RUN_ON_WORKER_THREAD: bool = true;
    /// Temp filename (inside the formatted volume, deleted afterwards).
    pub const TEMP_FILENAME: &'static str = "kalaboot-speed-test.tmp";
}

/// Estimated seconds for a test of `size_bytes` at `mib_per_sec`
/// (write + read, so roughly 2× the one-way time). `None` when the
/// speed is unknown or zero — the GUI then shows a spinner, not a time.
pub fn estimate_test_duration_secs(size_bytes: u64, mib_per_sec: f64) -> Option<u64> {
    if mib_per_sec > 0.0 && size_bytes > 0 {
        let one_way = size_bytes as f64 / (mib_per_sec * 1024.0 * 1024.0);
        Some((one_way * 2.0).ceil() as u64)
    } else {
        None
    }
}

/// [`run_speed_test`] with a progress callback: `on_progress(progress,
/// phase)` is called per written chunk (0.0–0.5, Writing), once when
/// the read phase starts (0.5, Reading) and once at the end
/// (1.0, Done). The temp file is deleted even on error.
pub fn run_speed_test_with_progress(
    dir: &Path,
    config: SpeedTestConfig,
    mut on_progress: impl FnMut(f64, SpeedTestPhase),
) -> Result<SpeedResult, KalabootError> {
    let path: PathBuf = dir.join(GuiSpeedTestSpec::TEMP_FILENAME);
    // Guard: delete the temp file on every exit path, including `?`.
    struct DeleteOnDrop<'a>(&'a Path);
    impl Drop for DeleteOnDrop<'_> {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(self.0);
        }
    }
    let _guard = DeleteOnDrop(&path);

    on_progress(0.0, SpeedTestPhase::Writing);
    let chunk = vec![0xA5u8; config.chunk_bytes.max(1)];
    let mut bytes: u64 = 0;
    let started = Instant::now();
    {
        let mut f =
            std::fs::File::create(&path).map_err(|e| crate::error::io_with_path(e, &path))?;
        let mut left = config.size_bytes;
        while left > 0 {
            let n = (left as usize).min(chunk.len());
            f.write_all(&chunk[..n])
                .map_err(|e| crate::error::io_with_path(e, &path))?;
            bytes += n as u64;
            left -= n as u64;
            if config.size_bytes > 0 {
                on_progress(
                    0.5 * bytes as f64 / config.size_bytes as f64,
                    SpeedTestPhase::Writing,
                );
            }
        }
        f.sync_all()
            .map_err(|e| crate::error::io_with_path(e, &path))?;
    }
    let write = SpeedSample::new(bytes, started.elapsed());
    on_progress(0.5, SpeedTestPhase::Reading);
    let read = measure_read_speed(&path)?;
    on_progress(1.0, SpeedTestPhase::Done);
    let verdict = SpeedVerdict::classify(write.mib_per_sec());
    Ok(SpeedResult {
        write,
        read,
        verdict,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_throughput_math() {
        let s = SpeedSample::new(10 * 1024 * 1024, Duration::from_secs(2));
        assert!((s.mib_per_sec() - 5.0).abs() < 1e-9);
        assert!((s.mb_per_sec() - 5.24288).abs() < 1e-4);
        assert_eq!(s.eta_secs(10 * 1024 * 1024), Some(2));
        assert_eq!(
            SpeedSample::new(0, Duration::from_secs(1)).bytes_per_sec(),
            0.0
        );
        assert_eq!(
            SpeedSample::new(1024, Duration::from_secs(0)).bytes_per_sec(),
            0.0
        );
        assert_eq!(
            SpeedSample::new(1024, Duration::from_secs(1)).eta_secs(0),
            None
        );
    }

    #[test]
    fn verdict_thresholds_are_pinned() {
        assert_eq!(SpeedVerdict::classify(150.0), SpeedVerdict::Fast);
        assert_eq!(SpeedVerdict::classify(100.0), SpeedVerdict::Fast);
        assert_eq!(SpeedVerdict::classify(99.9), SpeedVerdict::Normal);
        assert_eq!(SpeedVerdict::classify(35.0), SpeedVerdict::Normal);
        assert_eq!(SpeedVerdict::classify(34.9), SpeedVerdict::Usb2);
        assert_eq!(SpeedVerdict::classify(5.0), SpeedVerdict::Usb2);
        assert_eq!(SpeedVerdict::classify(4.9), SpeedVerdict::Slow);
        assert_eq!(SpeedVerdict::classify(1.0), SpeedVerdict::Slow);
        assert_eq!(SpeedVerdict::classify(0.9), SpeedVerdict::Failing);
        assert_eq!(SpeedVerdict::classify(0.0), SpeedVerdict::Failing);
    }

    #[test]
    fn read_speed_on_temp_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data.bin");
        std::fs::write(&path, vec![0xA5u8; 4 * 1024 * 1024]).unwrap();
        let s = measure_read_speed(&path).unwrap();
        assert_eq!(s.bytes, 4 * 1024 * 1024);
        assert!(s.bytes_per_sec() > 0.0);
    }

    #[test]
    fn read_speed_missing_file_is_error_not_panic() {
        let err = measure_read_speed(Path::new("/nonexistent/kalaboot-nope.bin")).unwrap_err();
        assert!(matches!(err, KalabootError::Io(_)));
    }

    #[test]
    fn write_and_full_test_use_temp_dir_only() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = SpeedTestConfig {
            size_bytes: 2 * 1024 * 1024,
            chunk_bytes: 256 * 1024,
        };
        let w = measure_write_speed(dir.path(), cfg).unwrap();
        assert_eq!(w.bytes, cfg.size_bytes);
        assert!(!dir.path().join("kalaboot-speed-test.tmp").exists());
        let r = run_speed_test(dir.path(), cfg).unwrap();
        assert_eq!(r.write.bytes, cfg.size_bytes);
        assert_eq!(r.read.bytes, cfg.size_bytes);
        assert!(r.summary().contains("MiB/s"));
        assert!(!dir.path().join("kalaboot-speed-test.tmp").exists());
    }

    #[test]
    fn progress_callback_is_monotonic_and_temp_file_cleaned() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = SpeedTestConfig {
            size_bytes: 2 * 1024 * 1024,
            chunk_bytes: 256 * 1024,
        };
        let mut seen: Vec<(f64, SpeedTestPhase)> = Vec::new();
        let r = run_speed_test_with_progress(dir.path(), cfg, |p, ph| seen.push((p, ph))).unwrap();
        assert_eq!(r.write.bytes, cfg.size_bytes);
        assert_eq!(r.read.bytes, cfg.size_bytes);
        assert!(!seen.is_empty());
        // Progress never goes backwards and ends at 1.0 / Done.
        for w in seen.windows(2) {
            assert!(w[1].0 + f64::EPSILON >= w[0].0, "progress went backwards");
        }
        assert_eq!(seen.last().unwrap().0, 1.0);
        assert_eq!(seen.last().unwrap().1, SpeedTestPhase::Done);
        assert!(seen.iter().any(|(_, ph)| *ph == SpeedTestPhase::Writing));
        assert!(seen.iter().any(|(_, ph)| *ph == SpeedTestPhase::Reading));
        assert!(!dir.path().join("kalaboot-speed-test.tmp").exists());
    }

    #[test]
    fn progress_test_on_missing_dir_is_error_and_reports_failed_phase() {
        let cfg = SpeedTestConfig {
            size_bytes: 1024,
            chunk_bytes: 1024,
        };
        let mut state = SpeedTestUiState::default();
        state.start();
        // A directory that is guaranteed missing on every platform
        // (a nonexistent child of the system temp dir).
        let missing = std::env::temp_dir().join("kalaboot-nope-dir-does-not-exist");
        let err = run_speed_test_with_progress(&missing, cfg, |p, ph| state.on_progress(p, ph))
            .unwrap_err();
        assert!(matches!(err, KalabootError::Io(_)));
        state.fail(err.to_string());
        assert_eq!(state.phase, SpeedTestPhase::Failed);
        // The display must surface the OS error: "No such file or
        // directory" on Unix, "The system cannot find the path
        // specified" on Windows.
        let text = state.display_text();
        assert!(
            text.contains("No such file") || text.contains("cannot find the path"),
            "{text}"
        );
    }

    #[test]
    fn ui_state_machine_and_follow_ups() {
        let mut s = SpeedTestUiState::default();
        assert_eq!(s.phase, SpeedTestPhase::Idle);
        assert_eq!(s.display_text(), "Ready 0%");
        s.start();
        s.on_progress(0.25, SpeedTestPhase::Writing);
        assert_eq!(s.display_text(), "Writing test file… 25%");
        // Failing verdict -> bad-block follow-up; Fast -> none.
        let failing = SpeedResult {
            write: SpeedSample::new(512 * 1024, Duration::from_secs(1)),
            read: SpeedSample::new(512 * 1024, Duration::from_secs(1)),
            verdict: SpeedVerdict::Failing,
        };
        s.finish(failing);
        assert!(s.display_text().contains("MiB/s"));
        assert!(s.recommended_follow_up().unwrap().contains("bad-block"));
        let fast = SpeedResult {
            write: SpeedSample::new(150 * 1024 * 1024, Duration::from_secs(1)),
            read: SpeedSample::new(150 * 1024 * 1024, Duration::from_secs(1)),
            verdict: SpeedVerdict::Fast,
        };
        s.finish(fast);
        assert_eq!(s.recommended_follow_up(), None);
        assert_eq!(SpeedTestPhase::Failed.label(), "Speed test failed");
    }

    #[test]
    fn estimate_duration_and_gui_spec() {
        // 64 MiB write + 64 MiB read at 64 MiB/s = 2 s.
        assert_eq!(estimate_test_duration_secs(64 * 1024 * 1024, 64.0), Some(2));
        assert_eq!(estimate_test_duration_secs(64 * 1024 * 1024, 0.0), None);
        assert_eq!(estimate_test_duration_secs(0, 64.0), None);
        assert_eq!(GuiSpeedTestSpec::BUTTON_LABEL, "Test speed");
        assert_eq!(
            GuiSpeedTestSpec::DEFAULT_SIZE_BYTES,
            SpeedTestConfig::default().size_bytes
        );
        assert_eq!(GuiSpeedTestSpec::TEMP_FILENAME, "kalaboot-speed-test.tmp");
        const { assert!(GuiSpeedTestSpec::RUN_ON_WORKER_THREAD) };
        assert_eq!(GuiSpeedTestSpec::WARN_BELOW_MIB_PER_SEC, 5.0);
    }

    #[test]
    fn zero_size_test_completes_without_panic_and_reports_failing() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = SpeedTestConfig {
            size_bytes: 0,
            chunk_bytes: SPEED_CHUNK,
        };
        // Write phase: no bytes, no file left behind, no division by zero.
        let w = measure_write_speed(dir.path(), cfg).unwrap();
        assert_eq!(w.bytes, 0);
        assert_eq!(w.bytes_per_sec(), 0.0);
        assert!(!dir.path().join("kalaboot-speed-test.tmp").exists());
        // Full test: 0 bytes read back, verdict Failing (0 MiB/s < 1).
        let r = run_speed_test(dir.path(), cfg).unwrap();
        assert_eq!(r.write.bytes, 0);
        assert_eq!(r.read.bytes, 0);
        assert_eq!(r.verdict, SpeedVerdict::Failing);
        assert!(!dir.path().join("kalaboot-speed-test.tmp").exists());
        // Progress variant: no per-chunk callbacks, but still 0.0 -> 0.5 -> 1.0.
        let mut seen: Vec<(f64, SpeedTestPhase)> = Vec::new();
        let r = run_speed_test_with_progress(dir.path(), cfg, |p, ph| seen.push((p, ph))).unwrap();
        assert_eq!(r.verdict, SpeedVerdict::Failing);
        assert_eq!(seen.first().unwrap().0, 0.0);
        assert_eq!(seen.last().unwrap().0, 1.0);
        assert_eq!(seen.last().unwrap().1, SpeedTestPhase::Done);
        assert!(seen.iter().all(|(p, _)| (0.0..=1.0).contains(p)));
    }

    #[test]
    fn tiny_and_partial_chunk_sizes_move_exact_bytes() {
        let dir = tempfile::tempdir().unwrap();
        // 1-byte file: smaller than any chunk.
        let cfg = SpeedTestConfig {
            size_bytes: 1,
            chunk_bytes: SPEED_CHUNK,
        };
        let w = measure_write_speed(dir.path(), cfg).unwrap();
        assert_eq!(w.bytes, 1);
        // 2.5 MiB with 1 MiB chunks: two full chunks + a 512 KiB partial one.
        let cfg = SpeedTestConfig {
            size_bytes: 2 * 1024 * 1024 + 512 * 1024,
            chunk_bytes: SPEED_CHUNK,
        };
        let r = run_speed_test(dir.path(), cfg).unwrap();
        assert_eq!(r.write.bytes, cfg.size_bytes);
        assert_eq!(r.read.bytes, cfg.size_bytes);
        assert!(!dir.path().join("kalaboot-speed-test.tmp").exists());
    }

    #[test]
    fn chunk_bytes_zero_is_treated_as_one_byte_chunk() {
        // chunk_bytes = 0 must not panic or loop forever: `.max(1)` applies.
        let dir = tempfile::tempdir().unwrap();
        let cfg = SpeedTestConfig {
            size_bytes: 3,
            chunk_bytes: 0,
        };
        let w = measure_write_speed(dir.path(), cfg).unwrap();
        assert_eq!(w.bytes, 3);
        let r = run_speed_test_with_progress(dir.path(), cfg, |_, _| {}).unwrap();
        assert_eq!(r.write.bytes, 3);
        assert_eq!(r.read.bytes, 3);
    }

    #[test]
    fn classify_nan_negative_and_empty_file_read() {
        // NaN fails every `>=` comparison, so it falls through to Failing;
        // negative speeds are equally impossible and also Failing.
        assert_eq!(SpeedVerdict::classify(f64::NAN), SpeedVerdict::Failing);
        assert_eq!(SpeedVerdict::classify(-1.0), SpeedVerdict::Failing);
        assert_eq!(SpeedVerdict::classify(f64::INFINITY), SpeedVerdict::Fast);
        // Reading an empty file: 0 bytes, 0.0 bytes/sec, no panic.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("empty.bin");
        std::fs::write(&path, []).unwrap();
        let s = measure_read_speed(&path).unwrap();
        assert_eq!(s.bytes, 0);
        assert_eq!(s.bytes_per_sec(), 0.0);
        assert_eq!(s.mib_per_sec(), 0.0);
        assert_eq!(s.eta_secs(1024), None);
    }

    #[test]
    fn ui_progress_is_clamped_and_slow_verdict_warns() {
        let mut s = SpeedTestUiState::default();
        s.start();
        // Out-of-range progress from a buggy callback must not leak into the UI.
        s.on_progress(1.5, SpeedTestPhase::Writing);
        assert_eq!(s.progress, 1.0);
        assert_eq!(s.display_text(), "Writing test file… 100%");
        s.on_progress(-0.5, SpeedTestPhase::Reading);
        assert_eq!(s.progress, 0.0);
        assert_eq!(s.display_text(), "Reading test file… 0%");
        // Slow verdict (2 MiB/s write) -> warn + bad-block suggestion, but
        // the user may still continue (follow-up is advisory, not a block).
        let slow = SpeedResult {
            write: SpeedSample::new(2 * 1024 * 1024, Duration::from_secs(1)),
            read: SpeedSample::new(2 * 1024 * 1024, Duration::from_secs(1)),
            verdict: SpeedVerdict::Slow,
        };
        s.finish(slow);
        assert_eq!(s.progress, 1.0);
        assert!(s.display_text().contains("Write 2.0 MiB/s"));
        assert!(s
            .recommended_follow_up()
            .unwrap()
            .contains("bad-block check"));
        // Every verdict has a non-empty label.
        for v in [
            SpeedVerdict::Fast,
            SpeedVerdict::Normal,
            SpeedVerdict::Usb2,
            SpeedVerdict::Slow,
            SpeedVerdict::Failing,
        ] {
            assert!(!v.label().is_empty());
        }
    }

    #[test]
    fn failed_write_leaves_no_temp_file_behind() {
        // Interruption simulation: the temp path already exists as a
        // directory, so File::create fails. The error must surface and
        // the pre-existing directory must NOT be deleted by the cleanup
        // guard (remove_file on a directory fails silently, by design).
        let dir = tempfile::tempdir().unwrap();
        let blocking = dir.path().join("kalaboot-speed-test.tmp");
        std::fs::create_dir(&blocking).unwrap();
        let cfg = SpeedTestConfig {
            size_bytes: 1024,
            chunk_bytes: 1024,
        };
        let err = measure_write_speed(dir.path(), cfg).unwrap_err();
        assert!(matches!(err, KalabootError::Io(_)));
        assert!(blocking.is_dir());
        let err = run_speed_test_with_progress(dir.path(), cfg, |_, _| {}).unwrap_err();
        assert!(matches!(err, KalabootError::Io(_)));
        assert!(blocking.is_dir());
        // A path that is a file, not a directory, also fails cleanly.
        let file_as_dir = tempfile::NamedTempFile::new().unwrap();
        let err = measure_write_speed(file_as_dir.path(), cfg).unwrap_err();
        assert!(matches!(err, KalabootError::Io(_)));
    }
}
