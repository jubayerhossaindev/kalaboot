//! Group 5 — Signing/SBOM + DevOps/Release + E2E agents.
//! File-level checks: SBOM vs Cargo.lock, CI workflow contents,
//! and the en/bn string-table coverage in the Windows GUI source.
//! No network, no signing, no push — read-only checks on the repo.

use std::path::PathBuf;

fn repo_root() -> PathBuf {
    // crates/kalaboot-core -> workspace root (two levels up).
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn read(rel: &str) -> String {
    let p = repo_root().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {p:?}: {e}"))
}

/// Extract `"name": "..."` values from the CycloneDX SBOM (string scan,
/// no serde dependency in dev-deps). Only names inside the top-level
/// `"components"` array count — metadata names (project, authors,
/// generator) are not packages and are excluded.
fn sbom_component_names(text: &str) -> Vec<String> {
    let start = match text.find("\"components\"") {
        Some(i) => i,
        None => return Vec::new(),
    };
    let body = &text[start..];
    let mut names = Vec::new();
    let mut depth: i32 = 0;
    let mut started = false;
    for line in body.lines() {
        let t = line.trim();
        for c in t.chars() {
            match c {
                '[' => {
                    depth += 1;
                    started = true;
                }
                ']' => {
                    depth -= 1;
                    if started && depth == 0 {
                        return names;
                    }
                }
                _ => {}
            }
        }
        if started && depth >= 1 {
            if let Some(rest) = t.strip_prefix("\"name\": \"") {
                if let Some(name) = rest.strip_suffix("\",") {
                    names.push(name.to_string());
                } else if let Some(name) = rest.strip_suffix('"') {
                    names.push(name.to_string());
                }
            }
        }
    }
    names
}

#[test]
fn g5_sbom_every_component_is_in_cargo_lock() {
    let sbom = read("docs/kalaboot-sbom.cyclonedx.json");
    let lock = read("Cargo.lock");
    let names = sbom_component_names(&sbom);
    assert!(
        names.len() >= 50,
        "SBOM looks truncated: {} components",
        names.len()
    );
    let mut missing = Vec::new();
    for n in &names {
        if !lock.contains(&format!("name = \"{n}\"")) {
            missing.push(n.clone());
        }
    }
    assert!(
        missing.is_empty(),
        "SBOM components missing from Cargo.lock: {missing:?}"
    );
    for core in ["kalaboot-core", "kalaboot-cli", "sha2", "clap"] {
        assert!(names.iter().any(|n| n == core), "SBOM must list {core}");
    }
}

#[test]
fn g5_sbom_covers_all_lock_packages() {
    // Fixed (P0-fixes run, 2026-12-24): the SBOM was regenerated from
    // Cargo.lock and now covers every package. This test used to pin
    // the gap (82 SBOM components vs 111 lock packages, flate2/rsa/
    // rand/sha1 missing); it now requires completeness, so any future
    // Cargo.lock change without an SBOM regeneration fails loudly.
    let sbom = read("docs/kalaboot-sbom.cyclonedx.json");
    let lock = read("Cargo.lock");
    let names = sbom_component_names(&sbom);
    let lock_count = lock.matches("name = \"").count();
    assert_eq!(
        names.len(),
        lock_count,
        "SBOM ({}) must cover every Cargo.lock package ({lock_count}) — regenerate with scripts/generate-sbom.py",
        names.len()
    );
    for required in ["flate2", "rsa", "rand", "sha1"] {
        assert!(
            names.iter().any(|n| n == required),
            "SBOM must list {required}"
        );
    }
}

#[test]
fn g5_ci_workflow_has_required_gates() {
    let ci = read(".github/workflows/ci.yml");
    for step in [
        "cargo fmt --check",
        "cargo clippy",
        "cargo test",
        "cargo build --release",
        "cargo audit",
        "sbom",
    ] {
        assert!(ci.contains(step), "ci.yml must contain {step}");
    }
    assert!(ci.contains("ubuntu-latest") && ci.contains("windows-latest"));
    // No secret is referenced by CI.
    assert!(
        !ci.to_lowercase().contains("secrets."),
        "CI must not use secrets"
    );
}

#[test]
fn g5_windows_gui_workflow_is_safe_and_complete() {
    let yml = read(".github/workflows/windows-gui-test.yml");
    for step in [
        "cargo fmt --check",
        "cargo clippy",
        "cargo test",
        "cargo build --release",
        "Binary size check",
        "CLI smoke test",
        "GUI launch smoke test",
    ] {
        assert!(
            yml.contains(step),
            "windows-gui-test.yml must contain {step}"
        );
    }
    assert!(yml.contains("windows-latest"));
    assert!(
        yml.contains("10MB") || yml.contains("10 MB"),
        "binary size target must be stated"
    );
    // Must never write to a disk on the runner: no `write` CLI invocation.
    for line in yml.lines() {
        let l = line.trim_start();
        if l.starts_with("run:") || l.contains("kalaboot-cli.exe") {
            assert!(
                !line.contains(" write "),
                "workflow must not run a disk-write command: {line}"
            );
        }
    }
    assert!(
        !yml.contains("push") || yml.contains("branches"),
        "workflow triggers must be scoped"
    );
}

#[test]
fn g5_i18n_en_bn_key_sets_match() {
    let src = read("crates/kalaboot-windows/src/i18n.rs");
    let mut en: Vec<String> = Vec::new();
    let mut bn: Vec<String> = Vec::new();
    for line in src.lines() {
        if let Some(rest) = line.split("(Lang::En, \"").nth(1) {
            en.push(rest.split('"').next().unwrap().to_string());
        }
        if let Some(rest) = line.split("(Lang::Bn, \"").nth(1) {
            bn.push(rest.split('"').next().unwrap().to_string());
        }
    }
    assert!(
        !en.is_empty() && !bn.is_empty(),
        "both tables must be non-empty"
    );
    let en_set: std::collections::BTreeSet<_> = en.iter().collect();
    let bn_set: std::collections::BTreeSet<_> = bn.iter().collect();
    assert_eq!(en_set, bn_set, "en and bn key sets must match exactly");
    assert!(
        en_set.len() >= 100,
        "expected >=100 UI strings, got {}",
        en_set.len()
    );
    // Every bn string must actually be Bengali (or shared Latin), not a
    // copy of the English text.
    let bn_lines: Vec<&str> = src.lines().filter(|l| l.contains("(Lang::Bn,")).collect();
    let bengali = bn_lines
        .iter()
        .filter(|l| l.chars().any(|c| ('\u{0980}'..='\u{09FF}').contains(&c)))
        .count();
    assert!(
        bengali >= bn_lines.len() * 3 / 4,
        ">=75% of bn strings should contain Bengali script, got {bengali}/{}",
        bn_lines.len()
    );
}

#[test]
fn g5_gui_source_has_rufus_parity_controls() {
    let app = read("crates/kalaboot-windows/src/app.rs");
    let state = read("crates/kalaboot-windows/src/state.rs");
    for token in [
        "ID_START",
        "PartitionScheme",
        "TargetSystem",
        "FileSystem",
        "volume_label",
    ] {
        assert!(
            app.contains(token) || state.contains(token),
            "GUI source must contain Rufus-parity control {token}"
        );
    }
    assert!(state.contains("Gpt") && state.contains("Ntfs") && state.contains("Fat32"));
    assert!(
        app.contains("0B6E2F") || app.contains("START"),
        "START button must exist"
    );
}
