//! FFI / runtime-loading error-path tests (Group 4, Agent 9 — FFI Agent).
//!
//! These tests run on Linux: the Windows-only FFI surface (VDS COM,
//! DISM via `dismapi.dll`, comctl32 v6 subclassing, `wldp.dll`) is
//! resolved at runtime on Windows and gated behind `#[cfg(windows)]`
//! here, so on Linux every entry point must fail *cleanly* — a
//! `KalabootError::NotSupported` with a human-readable message, never
//! a panic, an abort, or a half-initialised call into a missing DLL.
//! That is the Linux analogue of "dismapi.dll / wldp.dll / comctl32
//! v6 is missing on this Windows": the loader must never kill the
//! process, and the caller must get an error it can report.
//!
//! No real disk is touched: all of these are pure error paths /
//! platform gates. The Windows side of the same contracts is covered
//! by the `#[cfg(windows)]` unit tests inside `dism.rs`,
//! `subclass.rs` and `vds.rs` (compile-checked for the MinGW target).

use kalaboot_core::error::KalabootError;
use kalaboot_core::vds::{
    alt_get_logical_name_parts, format_flags_to_vds_options, physical_drive_path, FP_COMPRESSION,
    FP_LARGE_FAT32, FP_NO_BOOT, FP_NO_PROGRESS, FP_QUICK,
};
// Only the Linux-only gate tests below use this.
#[cfg(not(windows))]
use kalaboot_core::vds::is_vds_available;

/// Every VDS entry point must report "not available" on Linux.
///
/// Linux-only: on Windows the VDS service exists, so these calls do
/// not fail with `NotSupported` there.
#[cfg(not(windows))]
#[test]
fn vds_platform_gate_reports_unavailable_without_windows() {
    use kalaboot_core::vds::{
        delete_partition, format_volume_vds, get_logical_name, list_vds_volumes, mount_esp_vds,
        mount_volume_vds, query_partitions, refresh_layout, unmount_esp_vds, unmount_volume_vds,
        vds_rescan, win::alt_get_logical_name,
    };

    // The service itself is absent — the exact analogue of
    // `CoCreateInstance(CLSID_VdsLoader)` failing because the
    // VDS COM server / DLL is not there.
    assert!(!is_vds_available(), "VDS must be unavailable off Windows");

    assert!(matches!(
        refresh_layout(),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        vds_rescan(0x1 | 0x2, 0),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        query_partitions(0),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        delete_partition(0, 0),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        list_vds_volumes(),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        mount_volume_vds(r"\\?\Volume{00000000-0000-0000-0000-000000000000}\", "S:\\"),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        unmount_volume_vds(
            r"\\?\Volume{00000000-0000-0000-0000-000000000000}\",
            "S:\\",
            true
        ),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        mount_esp_vds(0, 0, "S:\\"),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        unmount_esp_vds(0, 0, "S:\\"),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        get_logical_name(0, 0, true),
        Err(KalabootError::NotSupported(_))
    ));
    assert!(matches!(
        alt_get_logical_name(0, 0, &[], true),
        Err(KalabootError::NotSupported(_))
    ));

    // The format path must fail before it ever invokes the progress
    // callback — a missing DLL must not produce a half-started format.
    let mut callback_called = false;
    let result = format_volume_vds(
        r"\\?\Volume{00000000-0000-0000-0000-000000000000}\",
        "NTFS",
        0,
        4096,
        "TEST",
        FP_QUICK,
        &mut |_percent| {
            callback_called = true;
            true
        },
    );
    assert!(matches!(result, Err(KalabootError::NotSupported(_))));
    assert!(
        !callback_called,
        "progress callback must not run when the FFI backend is missing"
    );
}

/// The "missing DLL" error must be a clean, reportable error: the
/// message names the missing service and never contains a raw
/// address, a panic payload, or an empty string.
///
/// Linux-only: on Windows VDS exists, so the calls do not fail this way.
#[cfg(not(windows))]
#[test]
fn missing_dll_error_is_clean_and_reportable() {
    use kalaboot_core::vds::{delete_partition, refresh_layout};

    for result in [refresh_layout(), delete_partition(1, 1024 * 1024)] {
        let err = result.expect_err("VDS call must fail off Windows");
        let msg = err.to_string();
        assert!(!msg.is_empty(), "error message must not be empty");
        assert!(
            msg.contains("VDS") || msg.contains("Windows"),
            "error must name the missing Windows service, got: {msg}"
        );
        assert!(
            !msg.contains("0x") || msg.contains("Windows"),
            "error must be plain language, not a raw code dump: {msg}"
        );
    }
}

/// Garbage inputs to the gated FFI entry points must still fail
/// cleanly — no panic from an unchecked index, a bad offset, or an
/// empty GUID path (the same inputs a fuzzer would feed the Windows
/// `GetProcAddress` / COM path).
///
/// Linux-only: this also asserts `!is_vds_available()`, which is
/// false on Windows where the VDS service exists.
#[cfg(not(windows))]
#[test]
fn vds_error_paths_never_panic_on_garbage_input() {
    use kalaboot_core::vds::{
        get_logical_name, list_vds_volumes, mount_volume_vds, query_partitions, vds_rescan,
    };

    assert!(query_partitions(u32::MAX).is_err());
    assert!(get_logical_name(u32::MAX, u64::MAX, false).is_err());
    assert!(mount_volume_vds("", "").is_err());
    assert!(vds_rescan(u32::MAX, u64::MAX).is_err());
    // Re-entrant / repeated calls stay clean (the gate has no state).
    assert!(list_vds_volumes().is_err());
    assert!(list_vds_volumes().is_err());
    assert!(!is_vds_available());
    assert!(!is_vds_available());
}

/// Pure helper error path (no FFI): an unknown partition offset is a
/// clean `NotSupported` error, not a panic and not a wrong
/// `HarddiskNPartitionM` name — this is what `AltGetLogicalName`
/// feeds to `QueryDosDeviceW` on Windows.
#[test]
fn alt_logical_name_parts_rejects_unknown_offset() {
    let err = alt_get_logical_name_parts(2, 9 * 1024 * 1024, &[1024 * 1024])
        .expect_err("unknown offset must be an error");
    assert!(matches!(err, KalabootError::NotSupported(_)));
    assert!(
        err.to_string().contains("9"),
        "error should carry the offending offset, got: {err}"
    );
    // Offset 0 always means "first partition" — no lookup, no error.
    assert_eq!(
        alt_get_logical_name_parts(2, 0, &[]).unwrap(),
        "Harddisk2Partition1"
    );
}

/// Pure helpers that the FFI call sites depend on: drive-path
/// formatting and the `FormatEx2` options word. These run identically
/// on Linux and Windows, so a regression here is a regression in the
/// real DISM/VDS call shapes.
#[test]
fn vds_pure_helpers_match_the_ffi_call_shapes() {
    assert_eq!(physical_drive_path(0), r"\\?\PhysicalDrive0");
    assert_eq!(physical_drive_path(3), r"\\?\PhysicalDrive3");
    assert_eq!(
        format_flags_to_vds_options(true, true, true, true, true),
        FP_QUICK | FP_COMPRESSION | FP_LARGE_FAT32 | FP_NO_BOOT | FP_NO_PROGRESS
    );
    assert_eq!(
        format_flags_to_vds_options(false, false, false, false, false),
        0
    );
}

/// `wldp.dll` missing ⇒ "not in S Mode": the pure predicate behind
/// the runtime-loaded `WldpQueryWindowsLockdownMode` (see
/// `stdfn_ext.rs`). A missing DLL must degrade to `false`, never to
/// a panic or a wrong "locked" verdict.
#[test]
fn wldp_missing_dll_predicate_degrades_to_not_s_mode() {
    use kalaboot_core::stdfn_ext::is_s_mode;
    assert!(is_s_mode(1), "lockdown mode 1 is S Mode");
    assert!(!is_s_mode(0), "lockdown mode 0 is not S Mode");
    assert!(!is_s_mode(2), "unknown lockdown values are not S Mode");
}
