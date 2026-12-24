#![no_main]

//! libFuzzer target: ISO 9660 header / El Torito / directory parsing.
//! Feeds arbitrary bytes to `kalaboot_core::analyse_iso` — the parser
//! must never panic or hang, only return `Ok` or `Err`.
//!
//! Run (nightly + cargo-fuzz, from the repo root):
//! ```text
//! cargo fuzz run --features libfuzzer iso_parser -- fuzz/corpus/iso_parser
//! ```

use kalaboot_fuzz::fuzz_iso;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    fuzz_iso(data);
});
