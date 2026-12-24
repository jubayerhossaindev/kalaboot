//! Stable-Rust corpus runner for the KalaBoot fuzz harnesses.
//!
//! libFuzzer needs nightly; this binary needs only stable. It feeds
//! every file under the given directories through both harnesses, so
//! the harness logic is exercised (and the seed corpus is checked)
//! without `cargo fuzz`.
//!
//! Usage (from `fuzz/`):
//! ```text
//! cargo run --bin fuzz-runner -- corpus/
//! cargo run --bin fuzz-runner -- corpus/iso_parser corpus/gpt_fat32
//! ```
//! Exit code 0 = every file fed, no panic. A panic (with the file
//! name printed just before it) means the harness found a real bug —
//! save that file as a regression case.

use kalaboot_fuzz::{fuzz_gpt_fat32, fuzz_iso};
use std::fs;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        eprintln!("warning: cannot read directory {}", dir.display());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: fuzz-runner <corpus-dir> [<corpus-dir> ...]");
        std::process::exit(2);
    }
    let mut files = Vec::new();
    for arg in &args {
        collect(Path::new(arg), &mut files);
    }
    files.sort();
    if files.is_empty() {
        eprintln!("no files found under {:?}", args);
        std::process::exit(2);
    }
    for path in &files {
        let data = fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        println!("feeding {} ({} bytes)", path.display(), data.len());
        fuzz_iso(&data);
        fuzz_gpt_fat32(&data);
    }
    println!("OK: fed {} file(s), no panic.", files.len());
}
