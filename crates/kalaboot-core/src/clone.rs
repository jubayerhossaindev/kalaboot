//! Disk Clone planning and validation (POST-v1.0 feature).
//!
//! This module is the **planning / validation layer only**. It builds a
//! [`ClonePlan`] on top of the existing pieces — [`crate::write_dd`],
//! [`crate::is_safe_target`] and [`crate::verify_after_write`] — but it
//! never touches a real disk itself: there is deliberately **no**
//! `execute()` method here. The actual byte copy (when this feature is
//! implemented after v1.0) will go through `write_dd` + `verify_after_write`,
//! which already enforce the [`crate::is_safe_target`] gate.
//!
//! A clone plan is valid only when all of these hold:
//! - source and target are not the same disk (same device name/path);
//! - the target passes [`crate::is_safe_target`] — removable and not the
//!   system disk (a system-disk or non-removable target is rejected);
//! - the source fits on the target (`source.size_bytes <=
//!   target.size_bytes`); a too-small target is a size mismatch, not a
//!   partial clone.
//!
//! Safety (risk R7): the same gate as every other write path applies.
//! Cloning *from* the system disk is allowed (read-only source); cloning
//! *onto* the system disk is never allowed.

use crate::disk::{is_safe_target, Disk};
use crate::error::KalabootError;

/// How a clone would copy bytes, once the feature is implemented.
/// Currently only the raw sector-by-sector copy exists as an engine
/// ([`crate::write_dd`]); other methods are reserved for post-v1.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneMethod {
    /// Raw sector-by-sector copy via [`crate::write_dd`].
    RawDd,
}

/// A validated disk-clone plan: source disk → target disk.
///
/// Construct with [`ClonePlan::new`], which runs every safety check and
/// returns an error instead of an invalid plan. A `ClonePlan` value
/// therefore always represents a clone that is safe to attempt (when
/// the execution engine lands after v1.0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClonePlan {
    /// Disk the bytes are read from (may be the system disk).
    pub source: Disk,
    /// Disk the bytes are written to (must pass [`is_safe_target`]).
    pub target: Disk,
    /// Bytes that will be copied (= source size).
    pub bytes_to_copy: u64,
    /// Copy method (currently always [`CloneMethod::RawDd`]).
    pub method: CloneMethod,
    /// Whether to run [`crate::verify_after_write`] after the copy.
    pub verify_after: bool,
}

impl ClonePlan {
    /// Build and validate a clone plan.
    ///
    /// Fails with:
    /// - [`KalabootError::UnsafeTarget`] when source and target are the
    ///   same disk, or the target fails [`is_safe_target`] (system disk
    ///   or non-removable);
    /// - [`KalabootError::NotSupported`] when the source does not fit on
    ///   the target (size mismatch).
    pub fn new(source: Disk, target: Disk) -> Result<Self, KalabootError> {
        // Same-disk rejection: identical device name/path means the same
        // disk, whatever the index says (test-hook disks share index 99).
        if source.name == target.name {
            return Err(KalabootError::UnsafeTarget(format!(
                "refusing to clone disk {} onto itself",
                source.name
            )));
        }
        // Target safety gate — the single gate for every write path.
        if !is_safe_target(&target) {
            if target.is_system {
                return Err(KalabootError::UnsafeTarget(format!(
                    "refusing to clone onto system disk {} ({}, {} bytes): system disks are never write targets",
                    target.index, target.name, target.size_bytes
                )));
            }
            return Err(KalabootError::UnsafeTarget(format!(
                "refusing to clone onto disk {} ({}, {} bytes): not a removable non-system disk",
                target.index, target.name, target.size_bytes
            )));
        }
        // Fit check: the whole source must fit on the target.
        if !check_fit(source.size_bytes, target.size_bytes) {
            return Err(KalabootError::NotSupported(format!(
                "size mismatch: source disk {} is {} bytes but target disk {} is only {} bytes",
                source.name, source.size_bytes, target.name, target.size_bytes
            )));
        }
        Ok(Self {
            bytes_to_copy: source.size_bytes,
            source,
            target,
            method: CloneMethod::RawDd,
            verify_after: true,
        })
    }

    /// Re-run every validation on an already-built plan (e.g. after the
    /// disks were re-enumerated and may have changed).
    pub fn validate(&self) -> Result<(), KalabootError> {
        // Rebuild from clones: same checks, same errors.
        Self::new(self.source.clone(), self.target.clone()).map(|_| ())
    }

    /// `true` when the source fits on the target.
    /// Always `true` for a plan built by [`ClonePlan::new`].
    pub fn fits(&self) -> bool {
        check_fit(self.source.size_bytes, self.target.size_bytes)
    }

    /// Bytes that would be copied (the source size).
    pub fn bytes_to_copy(&self) -> u64 {
        self.bytes_to_copy
    }

    /// Free space that would remain on the target after the clone.
    pub fn target_slack_bytes(&self) -> u64 {
        self.target.size_bytes - self.bytes_to_copy
    }

    /// One-line human-readable summary for the log / confirmation UI.
    pub fn summary(&self) -> String {
        format!(
            "Clone {} ({} bytes) -> {} ({} bytes), method {:?}, verify_after={}",
            self.source.name,
            self.source.size_bytes,
            self.target.name,
            self.target.size_bytes,
            self.method,
            self.verify_after
        )
    }
}

/// Pure fit check: the source fits when it is no larger than the target.
/// A zero-size source fits anywhere; a zero-size (unknown-size) target
/// only fits a zero-size source.
pub fn check_fit(source_size_bytes: u64, target_size_bytes: u64) -> bool {
    source_size_bytes <= target_size_bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk(name: &str, size: u64, removable: bool, is_system: bool) -> Disk {
        Disk {
            index: 1,
            name: name.to_string(),
            size_bytes: size,
            serial: "TEST".to_string(),
            removable,
            is_system,
            drive_letter: None,
            bus_type: "USB".to_string(),
        }
    }

    #[test]
    fn valid_plan_reports_fit_and_slack() {
        let plan = ClonePlan::new(
            disk("sda", 4_000, true, false),
            disk("sdb", 8_000, true, false),
        )
        .unwrap();
        assert!(plan.fits());
        assert_eq!(plan.bytes_to_copy(), 4_000);
        assert_eq!(plan.target_slack_bytes(), 4_000);
        assert!(plan.verify_after);
        assert_eq!(plan.method, CloneMethod::RawDd);
        assert!(plan.validate().is_ok());
    }

    #[test]
    fn same_disk_rejected() {
        let err = ClonePlan::new(
            disk("sdb", 8_000, true, false),
            disk("sdb", 8_000, true, false),
        )
        .unwrap_err();
        assert!(matches!(err, KalabootError::UnsafeTarget(_)));
    }

    #[test]
    fn system_disk_target_rejected() {
        let err = ClonePlan::new(
            disk("sda", 4_000, true, false),
            disk("sdb", 8_000, true, true),
        )
        .unwrap_err();
        assert!(matches!(err, KalabootError::UnsafeTarget(_)));
    }

    #[test]
    fn size_mismatch_rejected() {
        let err = ClonePlan::new(
            disk("sda", 16_000, true, false),
            disk("sdb", 8_000, true, false),
        )
        .unwrap_err();
        assert!(matches!(err, KalabootError::NotSupported(_)));
    }

    #[test]
    fn check_fit_boundaries() {
        assert!(check_fit(0, 0));
        assert!(check_fit(100, 100));
        assert!(check_fit(99, 100));
        assert!(!check_fit(101, 100));
        assert!(!check_fit(1, 0));
    }
}
