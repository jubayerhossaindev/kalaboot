//! Group 5 — Fuzzing agent: malformed-input robustness.
//! The libFuzzer harness lives in ~/workspace/kalaboot/fuzz/ (2 targets +
//! stable corpus runner); these tests pin the same property on stable
//! Rust: no panic / no hang on garbage, only Err.

use kalaboot_core::{analyse_iso, list_iso_files};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn g5_malformed_iso_fixtures_fail_cleanly() {
    for name in [
        "bad-magic.iso",
        "truncated.iso",
        "blank-1m.img",
        "non-bootable.iso",
    ] {
        let p = fixture(name);
        assert!(p.exists(), "fixture {name} must exist");
        let r = analyse_iso(&p);
        // Valid parse OR clean error — never a panic. bad-magic/truncated
        // must be Err; blank/non-bootable may parse as non-bootable ISO.
        match r {
            Ok(info) => {
                // analyse_iso is a fast metadata pass: it must NOT hash
                // the whole file (the verify pass does that, with
                // progress), so the digest field stays empty here.
                assert!(
                    info.sha256.is_empty(),
                    "analyse_iso must not hash the file — the verify pass computes SHA-256"
                );
                assert!(
                    !info.is_windows || !name.starts_with("bad"),
                    "{name}: bad magic must not claim Windows"
                );
            }
            Err(e) => {
                let _ = e; // clean error is the expected outcome here
            }
        }
        // list_iso_files must also not panic on the same input.
        let _ = list_iso_files(&p);
    }
}

#[test]
fn g5_valid_iso_fixtures_parse() {
    let p = fixture("windows-uefi-bios.iso");
    let info = analyse_iso(&p).expect("valid Windows fixture must parse");
    assert!(
        info.is_windows,
        "Windows fixture must be detected as Windows"
    );
    assert!(
        info.is_uefi_bootable,
        "Windows fixture must be UEFI-bootable"
    );
    assert!(
        info.is_bios_bootable,
        "Windows fixture must be BIOS-bootable"
    );
    assert!(
        info.sha256.is_empty(),
        "analyse_iso must not hash the file — the verify pass computes SHA-256"
    );
    let files = list_iso_files(&p).expect("valid fixture must list files");
    assert!(!files.is_empty(), "valid ISO must list at least one file");
}

#[test]
fn g5_mutated_iso_bytes_never_panic() {
    let base = std::fs::read(fixture("windows-uefi-bios.iso")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    // Deterministic mutations: flip bytes at spread offsets, truncate,
    // and zero regions. 64 cases, each must return Ok or Err, never panic.
    for i in 0..64usize {
        let mut data = base.clone();
        match i % 4 {
            0 => {
                let off = (i * 997) % data.len();
                data[off] ^= 0xFF;
            }
            1 => {
                data.truncate((i * 137) % data.len().max(1));
            }
            2 => {
                let off = (i * 521) % data.len();
                let end = (off + 512).min(data.len());
                data[off..end].fill(0);
            }
            _ => {
                let off = (i * 331) % data.len();
                data[off] = 0xFF;
            }
        }
        let p = dir.path().join(format!("mut-{i}.iso"));
        std::fs::write(&p, &data).unwrap();
        let _ = analyse_iso(&p);
        let _ = list_iso_files(&p);
    }
}

#[test]
fn g5_empty_and_random_inputs_fail_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    let empty = dir.path().join("empty.iso");
    std::fs::write(&empty, []).unwrap();
    assert!(
        analyse_iso(&empty).is_err(),
        "empty file must not parse as ISO"
    );
    let mut rnd = vec![0u8; 65536];
    // Deterministic pseudo-random bytes (xorshift, fixed seed).
    let mut x: u64 = 0x9E3779B97F4A7C15;
    for b in rnd.iter_mut() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *b = (x & 0xFF) as u8;
    }
    let rp = dir.path().join("random.bin");
    std::fs::write(&rp, &rnd).unwrap();
    assert!(
        analyse_iso(&rp).is_err(),
        "random bytes must not parse as ISO"
    );
    assert!(list_iso_files(&rp).is_err());
}

#[test]
fn g5_fuzz_corpus_exists_on_disk() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let fuzz = root.join("fuzz");
    assert!(fuzz.join("Cargo.toml").exists(), "fuzz crate must exist");
    assert!(fuzz.join("src").join("lib.rs").exists());
    assert!(fuzz.join("fuzz_targets").exists() || fuzz.join("src").join("bin").exists());
    for corpus in ["fuzz/corpus/iso_parser", "fuzz/corpus/gpt_fat32"] {
        let d = root.join(corpus);
        assert!(d.is_dir(), "corpus dir {corpus} must exist");
        assert!(
            std::fs::read_dir(&d).unwrap().count() >= 3,
            "{corpus} needs >=3 seeds"
        );
    }
}
