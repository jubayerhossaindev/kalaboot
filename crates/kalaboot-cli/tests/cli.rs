//! CLI integration tests: help snapshot, list, and failure modes.
//! No real disks are touched; `write` is only exercised for its
//! refusal paths (no --yes, unknown disk).

use assert_cmd::Command;
use std::fs;

#[test]
fn help_output_matches_snapshot() {
    let mut cmd = Command::cargo_bin("kalaboot-cli").unwrap();
    let output = cmd.arg("--help").output().unwrap();
    assert!(output.status.success());
    let actual = String::from_utf8(output.stdout).unwrap();
    let snapshot_path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/help.txt");
    let expected = fs::read_to_string(snapshot_path).unwrap();
    // Normalise platform differences before comparing: Windows prints
    // CRLF line endings and clap reports the binary as `kalaboot-cli`
    // (no `.exe`), while the snapshot was recorded on Linux.
    fn normalise(s: &str) -> String {
        s.replace("\r\n", "\n")
            .replace("kalaboot-cli.exe", "kalaboot-cli")
    }
    assert_eq!(
        normalise(&actual),
        normalise(&expected),
        "CLI --help output changed; update the snapshot if intended"
    );
}

#[test]
fn list_exits_zero() {
    let mut cmd = Command::cargo_bin("kalaboot-cli").unwrap();
    cmd.arg("list").assert().success();
}

#[test]
fn verify_non_iso_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("junk.bin");
    fs::write(&path, vec![0u8; 128 * 1024]).unwrap();
    let mut cmd = Command::cargo_bin("kalaboot-cli").unwrap();
    cmd.arg("verify").arg(&path).assert().failure();
}

#[test]
fn write_without_yes_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.iso");
    fs::write(&path, vec![0u8; 128 * 1024]).unwrap();
    let mut cmd = Command::cargo_bin("kalaboot-cli").unwrap();
    cmd.args(["write", "--iso"])
        .arg(&path)
        .args(["--disk", "0"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("--yes"));
}

#[test]
fn write_unknown_disk_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.iso");
    fs::write(&path, vec![0u8; 128 * 1024]).unwrap();
    let mut cmd = Command::cargo_bin("kalaboot-cli").unwrap();
    cmd.args(["write", "--iso"])
        .arg(&path)
        .args(["--disk", "999", "--yes"])
        .assert()
        .failure();
}
