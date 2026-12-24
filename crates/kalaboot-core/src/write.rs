//! Raw DD write (FR-09) and verify-after-write (FR-19).
//!
//! Safety (risk R7): [`write_dd`] refuses any disk for which
//! [`crate::is_safe_target`] is `false` — system disks and non-removable
//! disks can never be written by this path, no matter what the caller
//! passes. Tests use temp files only, via the disk-name test hook
//! (see [`crate::disk`]): a [`Disk`] whose name is an absolute path is
//! written as a file, never as a device.

use crate::disk::{device_path, is_safe_target, Disk};
use crate::error::KalabootError;
use crate::hash::{hex_encode, sha256_file, CHUNK_SIZE};
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Live progress of a DD write, reported to the caller's callback.
#[derive(Debug, Clone)]
pub struct Progress {
    /// Bytes written so far.
    pub bytes_done: u64,
    /// Total bytes to write (source image size).
    pub total_bytes: u64,
    /// Rolling write speed in bytes per second.
    pub bytes_per_sec: f64,
    /// Estimated seconds remaining, `None` when speed is not yet known.
    pub eta_secs: Option<u64>,
    /// File currently being written (DD mode: the source image name).
    pub current_file: String,
    /// 0.0–100.0.
    pub percent: f32,
}

/// Write `source` raw, sector by sector, onto `target` (DD mode).
///
/// - Refuses with [`KalabootError::UnsafeTarget`] unless
///   [`is_safe_target`] holds for the disk.
/// - Streams in 1 MiB chunks; calls `progress` after every chunk.
/// - Checks `cancel` after every chunk; on cancel returns
///   [`KalabootError::Cancelled`] and leaves the disk partially written
///   (callers must treat a cancelled disk as incomplete, never as good).
/// - Flushes and syncs the target before returning `Ok`.
///
/// On Linux the target device is `/dev/<name>` (or the verbatim path
/// when the name is absolute — the test hook). On Windows it is
/// `\\.\PhysicalDrive<index>`; the caller is responsible for elevation
/// and for the device not being in use.
pub fn write_dd(
    source: &Path,
    target: &Disk,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError> {
    if !is_safe_target(target) {
        return Err(KalabootError::UnsafeTarget(format!(
            "refusing to write to disk {} ({}, {} bytes): not a removable non-system disk",
            target.index, target.name, target.size_bytes
        )));
    }
    let target_path = device_path(target);
    write_dd_to_path(source, &target_path, progress, cancel)
}

/// Same as [`write_dd`] but with an explicit target path. Kept `pub(crate)`
/// for tests; production callers go through [`write_dd`] and its safety gate.
pub(crate) fn write_dd_to_path(
    source: &Path,
    target_path: &Path,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError> {
    let src = File::open(source).map_err(|e| crate::error::io_with_path(e, source))?;
    let total = src
        .metadata()
        .map_err(|e| crate::error::io_with_path(e, source))?
        .len();
    let mut reader = BufReader::with_capacity(CHUNK_SIZE, src);
    let dst = OpenOptions::new()
        .write(true)
        .open(target_path)
        .map_err(|e| crate::error::io_with_path(e, target_path))?;
    let mut writer = BufWriter::with_capacity(CHUNK_SIZE, dst);

    let current_file = source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let started = Instant::now();
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut done: u64 = 0;
    progress(Progress {
        bytes_done: 0,
        total_bytes: total,
        bytes_per_sec: 0.0,
        eta_secs: None,
        current_file: current_file.clone(),
        percent: 0.0,
    });
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(KalabootError::Cancelled);
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| crate::error::io_with_path(e, source))?;
        if n == 0 {
            break;
        }
        writer
            .write_all(&buf[..n])
            .map_err(|e| crate::error::io_with_path(e, target_path))?;
        done += n as u64;
        let elapsed = started.elapsed().as_secs_f64();
        let bytes_per_sec = if elapsed > 0.0 {
            done as f64 / elapsed
        } else {
            0.0
        };
        let eta_secs = if bytes_per_sec > 0.0 && total > done {
            Some(((total - done) as f64 / bytes_per_sec).ceil() as u64)
        } else {
            None
        };
        progress(Progress {
            bytes_done: done,
            total_bytes: total,
            bytes_per_sec,
            eta_secs,
            current_file: current_file.clone(),
            percent: if total > 0 {
                done as f32 / total as f32 * 100.0
            } else {
                100.0
            },
        });
    }
    writer
        .flush()
        .map_err(|e| crate::error::io_with_path(e, target_path))?;
    writer
        .get_ref()
        .sync_all()
        .map_err(|e| crate::error::io_with_path(e, target_path))?;
    Ok(())
}

/// Re-read the target and compare its SHA-256 against the source image.
///
/// Only the first `source.len()` bytes of the target are hashed, so a
/// larger disk still verifies. Returns `Ok(true)` on match, `Ok(false)`
/// on mismatch (a mismatch is data, not an error — the caller decides
/// how to report it; the CLI treats it as failure).
pub fn verify_after_write(source: &Path, target: &Disk) -> Result<bool, KalabootError> {
    let expected = sha256_file(source, &mut |_, _| {})?;
    let target_path = device_path(target);
    let actual = sha256_prefix(&target_path, source_len(source)?)?;
    Ok(expected == actual)
}

fn source_len(source: &Path) -> Result<u64, KalabootError> {
    Ok(std::fs::metadata(source)
        .map_err(|e| crate::error::io_with_path(e, source))?
        .len())
}

/// SHA-256 of the first `limit` bytes of `path`.
fn sha256_prefix(path: &Path, limit: u64) -> Result<String, KalabootError> {
    let file = File::open(path).map_err(|e| crate::error::io_with_path(e, path))?;
    let mut reader = BufReader::with_capacity(CHUNK_SIZE, file);
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut remaining = limit;
    while remaining > 0 {
        let want = CHUNK_SIZE.min(remaining as usize);
        let n = reader
            .read(&mut buf[..want])
            .map_err(|e| crate::error::io_with_path(e, path))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        remaining -= n as u64;
    }
    Ok(hex_encode(&hasher.finalize()))
}

/// Open a target path for raw writing (used by the format module).
/// Seeks to `offset` first when given.
pub(crate) fn open_target_rw(path: &Path) -> Result<File, KalabootError> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| crate::error::io_with_path(e, path))
}

/// Seek helper used by the format module.
pub(crate) fn seek_to(file: &mut File, offset: u64) -> Result<(), KalabootError> {
    file.seek(SeekFrom::Start(offset))
        .map_err(KalabootError::Io)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn test_disk(path: &Path) -> Disk {
        Disk {
            index: 99,
            name: path.to_string_lossy().into_owned(), // absolute → test hook
            size_bytes: 0,
            serial: "TEST".to_string(),
            removable: true,
            is_system: false,
            drive_letter: None,
            bus_type: "USB".to_string(),
        }
    }

    fn write_source(dir: &Path, name: &str, size: usize) -> std::path::PathBuf {
        let path = dir.join(name);
        let mut f = File::create(&path).unwrap();
        let chunk = vec![0x5Au8; 64 * 1024];
        let mut left = size;
        while left > 0 {
            let n = left.min(chunk.len());
            f.write_all(&chunk[..n]).unwrap();
            left -= n;
        }
        path
    }

    #[test]
    fn dd_write_and_verify_roundtrip_on_temp_files() {
        let dir = tempfile::tempdir().unwrap();
        let src = write_source(dir.path(), "src.img", 3 * CHUNK_SIZE + 12345);
        let target_path = dir.path().join("target.img");
        File::create(&target_path)
            .unwrap()
            .set_len(4 * CHUNK_SIZE as u64)
            .unwrap();
        let disk = test_disk(&target_path);
        let cancel = AtomicBool::new(false);
        let mut progresses = Vec::new();
        write_dd(&src, &disk, &mut |p| progresses.push(p), &cancel).unwrap();
        assert!(!progresses.is_empty());
        let last = progresses.last().unwrap();
        assert_eq!(last.bytes_done, last.total_bytes);
        assert!((last.percent - 100.0).abs() < f32::EPSILON);
        assert!(last.bytes_per_sec > 0.0);
        assert!(verify_after_write(&src, &disk).unwrap());
    }

    #[test]
    fn dd_write_refuses_system_disk() {
        let dir = tempfile::tempdir().unwrap();
        let src = write_source(dir.path(), "src.img", 1024);
        let target_path = dir.path().join("target.img");
        File::create(&target_path).unwrap();
        let mut disk = test_disk(&target_path);
        disk.is_system = true;
        let cancel = AtomicBool::new(false);
        let err = write_dd(&src, &disk, &mut |_| {}, &cancel).unwrap_err();
        assert!(matches!(err, KalabootError::UnsafeTarget(_)));
        // Target untouched (still empty).
        assert_eq!(std::fs::metadata(&target_path).unwrap().len(), 0);
    }

    #[test]
    fn dd_write_refuses_non_removable_disk() {
        let dir = tempfile::tempdir().unwrap();
        let src = write_source(dir.path(), "src.img", 1024);
        let target_path = dir.path().join("target.img");
        File::create(&target_path).unwrap();
        let mut disk = test_disk(&target_path);
        disk.removable = false;
        let cancel = AtomicBool::new(false);
        let err = write_dd(&src, &disk, &mut |_| {}, &cancel).unwrap_err();
        assert!(matches!(err, KalabootError::UnsafeTarget(_)));
    }

    #[test]
    fn dd_write_honours_cancel() {
        let dir = tempfile::tempdir().unwrap();
        let src = write_source(dir.path(), "src.img", 4 * CHUNK_SIZE);
        let target_path = dir.path().join("target.img");
        File::create(&target_path)
            .unwrap()
            .set_len(4 * CHUNK_SIZE as u64)
            .unwrap();
        let disk = test_disk(&target_path);
        let cancel = AtomicBool::new(false);
        let mut calls = 0;
        let err = write_dd(
            &src,
            &disk,
            &mut |_| {
                calls += 1;
                if calls == 2 {
                    cancel.store(true, Ordering::Relaxed);
                }
            },
            &cancel,
        )
        .unwrap_err();
        assert!(matches!(err, KalabootError::Cancelled));
        // Partially written: verify must fail (incomplete ≠ good).
        assert!(!verify_after_write(&src, &disk).unwrap());
    }

    #[test]
    fn verify_detects_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let src = write_source(dir.path(), "src.img", 2 * CHUNK_SIZE);
        let target_path = dir.path().join("target.img");
        File::create(&target_path)
            .unwrap()
            .set_len(2 * CHUNK_SIZE as u64)
            .unwrap();
        let disk = test_disk(&target_path);
        let cancel = AtomicBool::new(false);
        write_dd(&src, &disk, &mut |_| {}, &cancel).unwrap();
        assert!(verify_after_write(&src, &disk).unwrap());
        // Flip one byte in the target.
        let mut f = OpenOptions::new().write(true).open(&target_path).unwrap();
        f.seek(SeekFrom::Start(100)).unwrap();
        f.write_all(&[0xFF]).unwrap();
        drop(f);
        assert!(!verify_after_write(&src, &disk).unwrap());
    }
}
