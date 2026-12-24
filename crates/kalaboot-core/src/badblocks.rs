//! Bad-block check (FR-21): write a test pattern over the target and
//! read it back, reporting every range that does not match.
//!
//! Runs **before** any write when the user enables "Check device for
//! bad blocks" (1 pass by default; the GUI offers 1 / 2 / 4 passes).
//! A disk with bad blocks is refused for writing — the caller gets
//! [`BadBlockReport`] and must abort, never write onto a failing stick.
//!
//! The pattern is a repeating 0xAA/0x55-friendly pseudo-random stream
//! (xorshift, deterministic so the read-back phase can regenerate it
//! without storing anything). The check is destructive: it overwrites
//! the whole target, which is fine — the target is about to be erased
//! anyway. Tests use temp files only, via the disk-name test hook.

use crate::disk::{device_path, Disk};
use crate::error::KalabootError;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Chunk size for the pattern write/read (1 MiB, like the write path).
pub const BAD_BLOCK_CHUNK: usize = 1024 * 1024;

/// Result of one bad-block check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadBlockReport {
    /// Bytes checked (the target's size, or the file size for the
    /// temp-file test hook).
    pub bytes_checked: u64,
    /// Number of passes run.
    pub passes: u32,
    /// `(byte offset, length)` of every mismatching range found.
    /// Empty means the disk is clean.
    pub bad_ranges: Vec<(u64, u64)>,
}

impl BadBlockReport {
    /// `true` when no bad block was found.
    pub fn is_clean(&self) -> bool {
        self.bad_ranges.is_empty()
    }

    /// Total bad bytes across all ranges.
    pub fn bad_bytes(&self) -> u64 {
        self.bad_ranges.iter().map(|(_, len)| *len).sum()
    }
}

/// Check `target` for bad blocks: `passes` write+read passes.
/// `progress` is called with `(bytes_done, total_bytes)` after every
/// chunk of every phase. `cancel` aborts with [`KalabootError::Cancelled`].
pub fn check_bad_blocks(
    target: &Disk,
    passes: u32,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<BadBlockReport, KalabootError> {
    let path = device_path(target);
    check_bad_blocks_on_path(&path, passes, progress, cancel)
}

/// Same as [`check_bad_blocks`] but with an explicit target path.
/// Kept public for the CLI/tests; production callers go through the
/// [`Disk`] version so the safety gate stays in one place.
pub fn check_bad_blocks_on_path(
    path: &Path,
    passes: u32,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<BadBlockReport, KalabootError> {
    let passes = passes.max(1);
    let total = std::fs::metadata(path)
        .map_err(|e| crate::error::io_with_path(e, path))?
        .len();
    let mut bad_ranges = Vec::new();
    for pass in 0..passes {
        if cancel.load(Ordering::Relaxed) {
            return Err(KalabootError::Cancelled);
        }
        write_pattern(path, pass, total, progress, cancel)?;
        if cancel.load(Ordering::Relaxed) {
            return Err(KalabootError::Cancelled);
        }
        verify_pattern(path, pass, total, progress, cancel, &mut bad_ranges)?;
    }
    Ok(BadBlockReport {
        bytes_checked: total,
        passes,
        bad_ranges,
    })
}

/// Deterministic pattern byte at `offset` for `pass`: xorshift32
/// seeded by (pass, offset). Both phases regenerate it independently.
fn pattern_byte(pass: u32, offset: u64) -> u8 {
    let mut x = (offset as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(pass.wrapping_mul(0x85EB_CA6B))
        .wrapping_add(0x27D4_EB2F);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    (x >> 24) as u8
}

fn pattern_chunk(pass: u32, start_offset: u64, buf: &mut [u8]) {
    for (i, b) in buf.iter_mut().enumerate() {
        *b = pattern_byte(pass, start_offset + i as u64);
    }
}

/// Write the pass pattern over the whole target.
fn write_pattern(
    path: &Path,
    pass: u32,
    total: u64,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<(), KalabootError> {
    let mut file = File::create(path).map_err(|e| crate::error::io_with_path(e, path))?;
    let mut buf = vec![0u8; BAD_BLOCK_CHUNK];
    let mut done: u64 = 0;
    progress(0, total);
    while done < total {
        if cancel.load(Ordering::Relaxed) {
            return Err(KalabootError::Cancelled);
        }
        let want = BAD_BLOCK_CHUNK.min((total - done) as usize);
        pattern_chunk(pass, done, &mut buf[..want]);
        file.write_all(&buf[..want])
            .map_err(|e| crate::error::io_with_path(e, path))?;
        done += want as u64;
        progress(done, total);
    }
    file.sync_all()
        .map_err(|e| crate::error::io_with_path(e, path))?;
    Ok(())
}

/// Read the target back and compare against the pass pattern,
/// appending every mismatching range to `bad_ranges`.
fn verify_pattern(
    path: &Path,
    pass: u32,
    total: u64,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
    bad_ranges: &mut Vec<(u64, u64)>,
) -> Result<(), KalabootError> {
    let mut file = File::open(path).map_err(|e| crate::error::io_with_path(e, path))?;
    let mut buf = vec![0u8; BAD_BLOCK_CHUNK];
    let mut expected = vec![0u8; BAD_BLOCK_CHUNK];
    let mut done: u64 = 0;
    let mut bad_start: Option<u64> = None;
    progress(0, total);
    while done < total {
        if cancel.load(Ordering::Relaxed) {
            return Err(KalabootError::Cancelled);
        }
        let want = BAD_BLOCK_CHUNK.min((total - done) as usize);
        file.read_exact(&mut buf[..want])
            .map_err(|e| crate::error::io_with_path(e, path))?;
        pattern_chunk(pass, done, &mut expected[..want]);
        for i in 0..want {
            let bad = buf[i] != expected[i];
            match (bad, bad_start) {
                (true, None) => bad_start = Some(done + i as u64),
                (false, Some(start)) => {
                    bad_ranges.push((start, done + i as u64 - start));
                    bad_start = None;
                }
                _ => {}
            }
        }
        done += want as u64;
        progress(done, total);
    }
    if let Some(start) = bad_start {
        bad_ranges.push((start, total - start));
    }
    // Keep ranges sorted and non-overlapping (passes append in order).
    bad_ranges.sort_unstable();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Seek as _, SeekFrom};

    fn sized_file(dir: &Path, name: &str, bytes: u64) -> std::path::PathBuf {
        let path = dir.join(name);
        let f = File::create(&path).unwrap();
        f.set_len(bytes).unwrap();
        path
    }

    #[test]
    fn clean_target_reports_no_bad_blocks() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_file(dir.path(), "clean.img", 2 * BAD_BLOCK_CHUNK as u64 + 1234);
        let cancel = AtomicBool::new(false);
        let report = check_bad_blocks_on_path(&path, 1, &mut |_, _| {}, &cancel).unwrap();
        assert_eq!(report.passes, 1);
        assert_eq!(report.bytes_checked, 2 * BAD_BLOCK_CHUNK as u64 + 1234);
        assert!(report.is_clean());
        assert_eq!(report.bad_bytes(), 0);
    }

    #[test]
    fn flipped_byte_is_reported_as_one_bad_range() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_file(dir.path(), "flaky.img", 2 * BAD_BLOCK_CHUNK as u64);
        let cancel = AtomicBool::new(false);
        write_pattern(
            &path,
            0,
            2 * BAD_BLOCK_CHUNK as u64,
            &mut |_, _| {},
            &cancel,
        )
        .unwrap();
        // Corrupt one byte (flip its bits, so it cannot match by chance),
        // then run only the read-back phase.
        let mut f = File::options().read(true).write(true).open(&path).unwrap();
        f.seek(SeekFrom::Start(100)).unwrap();
        let mut one = [0u8; 1];
        f.read_exact(&mut one).unwrap();
        f.seek(SeekFrom::Start(100)).unwrap();
        f.write_all(&[one[0] ^ 0xFF]).unwrap();
        drop(f);
        let mut ranges = Vec::new();
        verify_pattern(
            &path,
            0,
            2 * BAD_BLOCK_CHUNK as u64,
            &mut |_, _| {},
            &cancel,
            &mut ranges,
        )
        .unwrap();
        assert_eq!(ranges, vec![(100, 1)]);
    }

    #[test]
    fn check_honours_cancel() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_file(dir.path(), "big.img", 4 * BAD_BLOCK_CHUNK as u64);
        let cancel = AtomicBool::new(false);
        let mut calls = 0;
        let err = check_bad_blocks_on_path(
            &path,
            1,
            &mut |_, _| {
                calls += 1;
                if calls == 2 {
                    cancel.store(true, Ordering::Relaxed);
                }
            },
            &cancel,
        )
        .unwrap_err();
        assert!(matches!(err, KalabootError::Cancelled));
    }

    #[test]
    fn two_passes_reports_passes() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_file(dir.path(), "two.img", BAD_BLOCK_CHUNK as u64);
        let cancel = AtomicBool::new(false);
        let report = check_bad_blocks_on_path(&path, 2, &mut |_, _| {}, &cancel).unwrap();
        assert_eq!(report.passes, 2);
        assert!(report.is_clean());
    }
}
