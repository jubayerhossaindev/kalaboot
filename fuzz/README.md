# KalaBoot fuzzing

Fuzz harnesses for `kalaboot-core`: ISO 9660 parsing and GPT / MBR /
FAT32 writing. Arbitrary input must never panic or hang — only return
`Err` or a self-consistent image. Temp files only; **no real disk is
ever touched**.

This crate is deliberately **not** a member of the main workspace
(it has its own `[workspace]` table), so the main build stays clean
and its nightly-only `libfuzzer-sys` dependency can never break the
stable build.

## Layout

| Path | What it is |
|---|---|
| `src/lib.rs` | Shared harnesses: `fuzz_iso`, `fuzz_gpt_fat32` |
| `src/bin/fuzz_runner.rs` | Stable-Rust corpus runner |
| `fuzz_targets/iso_parser.rs` | libFuzzer target: ISO 9660 / El Torito / directories |
| `fuzz_targets/gpt_fat32.rs` | libFuzzer target: GPT / MBR / FAT32 writers |
| `corpus/iso_parser/` | Seeds: empty, `CD001`-only, zeros, valid Windows-like ISO |
| `corpus/gpt_fat32/` | Seeds: empty, zeros, `0xFF` |
| `seeds/build_seed_iso.py` | Regenerates the valid-ISO seed |

## Stable (no nightly): feed the seed corpus

```text
cd fuzz
cargo run --bin fuzz-runner -- corpus/
# OK: fed 7 file(s), no panic.
```

## Nightly + cargo-fuzz: real fuzzing

```text
rustup toolchain install nightly
cargo +nightly fuzz --version   # cargo-fuzz, once: cargo install cargo-fuzz
cargo fuzz run --features libfuzzer iso_parser -- fuzz/corpus/iso_parser
cargo fuzz run --features libfuzzer gpt_fat32 -- fuzz/corpus/gpt_fat32
```

`--features libfuzzer` is required: `libfuzzer-sys` is optional, so
plain `cargo check` / `cargo clippy` in this crate work on stable.
A found crash is saved by cargo-fuzz under `fuzz/artifacts/<target>/`
— keep that file as a regression case (feed it to `fuzz-runner`).

## Notes

- `cargo check --features libfuzzer` works on stable too (it only
  checks the library), but running a libFuzzer target needs nightly.
- The `unused_dependencies` warning for `libfuzzer-sys` under plain
  `cargo check --features libfuzzer` is expected: only the
  `fuzz_targets/` files use it, and plain cargo never builds those.
- Full plan, targets and open questions:
  `../docs/phase-60-69-quality.md` (§৬ ফাজিং)।
