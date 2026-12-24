# Agent 20 — Build Reproducibility

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

> নোট: `rust-toolchain.toml` ও `.github/workflows/` এই গ্রুপের অনুমোদিত
> ফাইলের বাইরে — তাই ফাইলগুলো সরাসরি বসানো হয়নি। নিচে প্রয়োগ-প্রস্তুত
> (copy-paste) খসড়া দেওয়া হলো; parent agent অনুমোদন দিলে পরের রানে
> বসাতে হবে।

## বর্তমান অবস্থা

- `rust-toolchain.toml`: **নেই** (Group 4-এর ফাঁক এখনো আছে)।
- `SOURCE_DATE_EPOCH`: **নেই**।
- দুটি build-এর তুলনার প্রমাণ: **নেই**।
- ব্যবহৃত toolchain (এই রানে): cargo/rustc **1.100.1** (Group 2-এর রিপোর্ট
  অনুযায়ী)।

## খসড়া ১ — `rust-toolchain.toml` (repo root-এ বসবে)

```toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

## খসড়া ২ — `.github/workflows/reproducible-build.yml` (CI draft)

```yaml
name: Reproducible build
on:
  push:
    branches: [main]
  pull_request:
jobs:
  repro:
    runs-on: ubuntu-latest
    env:
      SOURCE_DATE_EPOCH: "1795476000" # 2026-12-24T00:00:00Z; release-এ tag-এর তারিখ বসবে
      CARGO_TERM_COLOR: never
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          toolchain: "1.100.1"
      - name: Build (run 1)
        run: cargo build --release --locked
      - name: Hash run 1
        run: sha256sum target/release/kalaboot* > run1.sha256
      - name: Clean + build (run 2)
        run: cargo clean && cargo build --release --locked
      - name: Hash run 2 and compare
        run: |
          sha256sum target/release/kalaboot* > run2.sha256
          diff run1.sha256 run2.sha256
      - name: Dependency licenses
        run: cargo deny check licenses bans || echo "cargo-deny not configured yet"
```

## কেন এগুলো যথেষ্ট নয় (সৎ নোট)

- `cargo build --release` এখনো build path / timestamp embed করতে পারে —
  সত্যিকারের bit-for-bit reproducibility-র জন্য `remap-cwd-prefix` /
  `trim-paths` (Rust 1.100-এ unstable `-Ztrim-paths`, nightly লাগে) বা
  `RUSTFLAGS="--remap-path-prefix"` বিবেচনা করতে হবে।
- Windows GUI binary-র reproducibility Linux CI-তে যাচাই হয় না — Windows
  runner-এ আলাদা job লাগবে।
- `Cargo.lock` `--locked` দিয়ে যাচাই হয় — lockfile ছাড়া build নয়।

## বাকি

1. উপরের ২টি ফাইল বসানো (parent-এর অনুমোদন সাপেক্ষে)।
2. CI-তে প্রথম run + দুটি build-এর hash মিলের প্রমাণ।
3. `cargo deny` config (`deny.toml`) — allowlist: MIT/Apache-2.0/BSD/ISC/
   Zlib/Unicode-3.0/Unlicense/0BSD; r-efi-র LGPL বিকল্প MIT/Apache-2.0-তে
   ব্যবহারের নোট-সহ।
