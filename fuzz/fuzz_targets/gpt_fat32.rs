#![no_main]

//! libFuzzer target: GPT / MBR / FAT32 writers.
//! Feeds arbitrary bytes to the partition/filesystem writers — the
//! first 8 bytes pick an image size (clamped to 64 MiB) and the bytes
//! become the image's initial content. Writers must either fail
//! cleanly or produce a self-consistent image (signatures and GPT
//! CRCs checked by the harness) — never panic.
//!
//! Run (nightly + cargo-fuzz, from the repo root):
//! ```text
//! cargo fuzz run --features libfuzzer gpt_fat32 -- fuzz/corpus/gpt_fat32
//! ```

use kalaboot_fuzz::fuzz_gpt_fat32;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    fuzz_gpt_fat32(data);
});
