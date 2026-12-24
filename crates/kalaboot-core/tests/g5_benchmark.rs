//! Group 5 — Benchmark/Profiling agent: throughput math + measured I/O.
//! No real disk: temp files only. Numbers are sanity bounds, not
//! Rufus comparisons (same ISO + same stick + same machine is still
//! unmeasured — see group-5 report).

use kalaboot_core::{
    measure_read_speed, run_speed_test, sha256_file, SpeedSample, SpeedTestConfig, SpeedVerdict,
};
use std::time::{Duration, Instant};

#[test]
fn g5_speed_sample_math() {
    let s = SpeedSample::new(1024 * 1024, Duration::from_secs(1));
    assert!((s.bytes_per_sec() - 1_048_576.0).abs() < 1.0);
    assert!((s.mib_per_sec() - 1.0).abs() < 1e-9);
    assert!((s.mb_per_sec() - 1.048576).abs() < 1e-6);
    assert_eq!(
        SpeedSample::new(0, Duration::from_secs(1)).bytes_per_sec(),
        0.0
    );
    assert_eq!(SpeedSample::new(1024, Duration::ZERO).bytes_per_sec(), 0.0);
    assert!(
        SpeedSample::new(10 * 1024 * 1024, Duration::from_secs(1)).eta_secs(20 * 1024 * 1024)
            == Some(2)
    );
}

#[test]
fn g5_speed_verdict_thresholds() {
    assert!(matches!(SpeedVerdict::classify(150.0), SpeedVerdict::Fast));
    assert!(matches!(SpeedVerdict::classify(100.0), SpeedVerdict::Fast));
    assert!(matches!(SpeedVerdict::classify(50.0), SpeedVerdict::Normal));
    assert!(matches!(SpeedVerdict::classify(35.0), SpeedVerdict::Normal));
    assert!(matches!(SpeedVerdict::classify(10.0), SpeedVerdict::Usb2));
    assert!(matches!(SpeedVerdict::classify(5.0), SpeedVerdict::Usb2));
    assert!(matches!(SpeedVerdict::classify(2.0), SpeedVerdict::Slow));
    assert!(matches!(SpeedVerdict::classify(0.5), SpeedVerdict::Failing));
    assert!(!SpeedVerdict::classify(0.5).label().is_empty());
}

#[test]
fn g5_measure_read_speed_on_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("data.bin");
    std::fs::write(&path, vec![0xA5u8; 4 * 1024 * 1024]).unwrap();
    let sample = measure_read_speed(&path).unwrap();
    assert_eq!(sample.bytes, 4 * 1024 * 1024);
    assert!(sample.bytes_per_sec() > 0.0, "read speed must be positive");
    assert!(
        sample.mib_per_sec() > 1.0,
        "4 MiB temp-file read should exceed 1 MiB/s"
    );
}

#[test]
fn g5_run_speed_test_on_tempdir() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = SpeedTestConfig {
        size_bytes: 4 * 1024 * 1024,
        chunk_bytes: 1024 * 1024,
    };
    let result = run_speed_test(dir.path(), cfg).unwrap();
    assert!(result.write.bytes_per_sec() > 0.0);
    assert!(result.read.bytes_per_sec() > 0.0);
    assert!(!result.summary().is_empty());
    // The scratch file must be cleaned up by the speed test.
    assert!(
        std::fs::read_dir(dir.path()).unwrap().count() == 0,
        "speed test must not leave files"
    );
}

#[test]
fn g5_sha256_throughput_sanity() {
    // Hashing must stream (1 MiB chunks) and stay fast on this machine:
    // 16 MiB in well under 10 s is a generous bound, not a benchmark claim.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.bin");
    std::fs::write(&path, vec![0x5Au8; 16 * 1024 * 1024]).unwrap();
    let start = Instant::now();
    let h = sha256_file(&path, &mut |_, _| {}).unwrap();
    let elapsed = start.elapsed();
    assert_eq!(h.len(), 64);
    assert!(
        elapsed < Duration::from_secs(10),
        "16 MiB hash took {elapsed:?}"
    );
    let mib = 16.0 / elapsed.as_secs_f64();
    println!("G5 benchmark: sha256 of 16 MiB took {elapsed:?} ({mib:.1} MiB/s)");
}
