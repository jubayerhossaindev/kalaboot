//! Error type for KalaBoot core operations.

use std::path::Path;
use thiserror::Error;

/// All errors KalaBoot core can return.
///
/// Error catalogue mapping (see `research_notes/kalaboot-error-research-*`,
/// KB-E01–KB-E20): `Io` covers KB-E07 (access denied / elevation) and
/// KB-E01 (device busy); `UnsafeTarget` covers KB-E06 (wrong disk);
/// `HashMismatch` covers KB-E03 (ISO verify failure); `Cancelled` covers
/// KB-E11 (user cancel).
#[derive(Debug, Error)]
pub enum KalabootError {
    /// Filesystem / device I/O failure (includes permission denied).
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// The ISO image could not be parsed (not an ISO, truncated, corrupt).
    #[error("ISO parse error: {0}")]
    IsoParse(String),

    /// A hash comparison failed (ISO verify or verify-after-write).
    #[error("hash mismatch: expected {expected}, got {actual}")]
    HashMismatch {
        /// The hash that was expected.
        expected: String,
        /// The hash that was actually computed.
        actual: String,
    },

    /// Refusal to write to a disk that is not a safe target
    /// (system disk, or not removable). See [`crate::is_safe_target`].
    #[error("unsafe target: {0}")]
    UnsafeTarget(String),

    /// The operation was cancelled by the user (AtomicBool flag).
    #[error("operation cancelled by user")]
    Cancelled,

    /// The process is not elevated (not running as Administrator on
    /// Windows / not root on Unix). Raw-disk writes need elevation;
    /// this is checked *before* any write is attempted (FR-05), so
    /// the user gets a clear message instead of a cryptic
    /// "access denied" halfway through.
    #[error("elevation required: {0}")]
    ElevationRequired(String),

    /// The requested operation is not supported on this platform
    /// or for this image/disk combination.
    #[error("not supported: {0}")]
    NotSupported(String),
}

/// Convenience alias used across the core crate.
pub type Result<T> = std::result::Result<T, KalabootError>;

/// Attach a path to an I/O error for clearer diagnostics.
pub(crate) fn io_with_path(err: std::io::Error, path: &Path) -> KalabootError {
    KalabootError::Io(std::io::Error::new(
        err.kind(),
        format!("{}: {}", path.display(), err),
    ))
}
