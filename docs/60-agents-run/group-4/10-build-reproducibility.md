# Agent 10 — Build Reproducibility: যাচাই পদ্ধতি + চেকলিস্ট

**তারিখ:** 2026-12-24 · **Group 4** · **বাজেট: ০** (GitHub Actions free tier)

## আজকের অবস্থা

| উপাদান | অবস্থা |
|---|---|
| `Cargo.lock` | ✅ আছে (version 4) — dependency পিন করা |
| `Cargo.toml` workspace | ✅ `resolver = "2"`, `edition = "2021"`, `license = "GPL-3.0-only"` |
| `[profile.release]` | `lto = true`, `codegen-units = 1` ✅ (deterministic-বান্ধব) |
| Toolchain pin | ❌ **`rust-toolchain.toml` নেই** — rustc বদলালে binary বদলাতে পারে |
| `SOURCE_DATE_EPOCH` | ❌ কোথাও সেট করা নেই |
| `--locked` build | ❌ CI-তে `--locked` ব্যবহারের প্রমাণ নেই |
| SBOM | ✅ `docs/kalaboot-sbom.cyclonedx.json` আছে |
| Reproducibility প্রমাণ | ❌ দুটি আলাদা মেশিনে build করে hash মেলানোর রেকর্ড নেই |

## যাচাই পদ্ধতি (দুটি build, একটি hash)

```bash
# 1. Toolchain pin করুন (rust-toolchain.toml):
#    [toolchain]
#    channel = "1.xx.y"   # যে version-এ release হবে, সেটাই লিখুন
#    components = ["rustfmt", "clippy"]
#    targets = ["x86_64-pc-windows-msvc"]

# 2. পরিষ্কার build (দুটি আলাদা ডিরেক্টরি / দুটি মেশিন):
export SOURCE_DATE_EPOCH=$(git log -1 --format=%ct)   # বা tag-এর তারিখ
cargo build --release --locked
sha256sum target/release/kalaboot*.exe > build1.sha256

# 3. দ্বিতীয় build (আলাদা পথে checkout করে, একই SOURCE_DATE_EPOCH):
sha256sum target/release/kalaboot*.exe > build2.sha256
diff build1.sha256 build2.sha256   # মিলতে হবে

# 4. ভিন্ন হলে: `diffoscope` / `cargo build -v` দিয়ে কোন input বদলেছে খুঁজুন
#    (সাধারণ কারণ: build পথ embedded হওয়া, timestamp, rustc version)
```

## চেকলিস্ট (release-এর আগে)

- [ ] `rust-toolchain.toml` যোগ করা (channel + targets)।
- [ ] CI (GitHub Actions) `cargo build --release --locked` চালায়।
- [ ] `SOURCE_DATE_EPOCH` CI-তে tag/commit তারিখ থেকে সেট হয়।
- [ ] দুটি আলাদা runner-এ build করে SHA-256 মেলানো হয় (প্রমাণ release notes-এ)।
- [ ] `cargo build` পথ-স্বাধীন: `CARGO_BUILD_*` / remap (`--remap-path-prefix`) প্রয়োজন হলে যোগ করা।
- [ ] SBOM প্রতিটা release-এ নতুন করে তৈরি হয় ও checksum-এর পাশে থাকে।
- [ ] `strip` / debug-info নীতি ঠিক করা (release-এ `debug = false` নিশ্চিত)।
- [ ] Windows cross-compile (Linux runner → `x86_64-pc-windows-msvc`) না native Windows runner — যেটাই হোক, দুটি build একই runner ধরনে হতে হবে।

## জানা ঝুঁকি

- `windows` crate 0.58 + `lto = true` — LTO build সময়সাপেক্ষ, কিন্তু reproducible-এর পক্ষে ভালো।
- Embedded resource (icon, `dbx_*.bin`, `uefi-ntfs.img`) — resource ফাইলের mtime বদলালে binary বদলাতে পারে; `SOURCE_DATE_EPOCH` + fixed mtime (checkout) দিয়ে সামলাতে হবে।
- `kalaboot-windows` GUI-তে বর্তমানে Windows-এ কম্পাইল যাচাইয়ের কোনো CI নেই — reproducibility যাচাইও তাই আটকে আছে।

## বাকি

1. `rust-toolchain.toml` যোগ করা (ছোট কাজ, এই রানে করা হয়নি — toolchain version বাছাই user/parent-এর সিদ্ধান্ত)।
2. GitHub Actions workflow লেখা (`.github/workflows/release.yml`)।
3. প্রথম দুটি-build তুলনা চালিয়ে প্রমাণ সংরক্ষণ করা।
