# KalaBoot — Phase 60–69: Quality (গুণমান)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 60–69 প্রতিবেদন — কোডের আচরণ বদলানো হয়নি; শুধু পরিমাপ, টেস্ট যোগ, আর fuzz ক্রেট যোগ করা হয়েছে
**আগের ধাপ:** Phase 10 PRD Draft (`docs/phase-10-prd-draft.md`), Phase 8 Success Metrics (`docs/phase-8-success-metrics.md`), Phase 4 Planning and Budget (`docs/phase-4-planning-and-budget.md`)
**টুলচেইন:** cargo 1.100.1 / rustc 1.100.1 (stable, Linux x86_64) — `~/.cargo/bin`
**বাজেট:** ০ টাকা — fuzzing-সহ সবকিছু free tool-এ (cargo-fuzz / libFuzzer open source; nightly toolchain free)

> **সততার নোট — কী পাস, কী plan-only:** এই প্রতিবেদনে যা **মেপে/চালিয়ে** যাচাই করা হয়েছে (fmt, clippy, `cargo test`, fuzz corpus runner, release binary-র আকার, contrast ratio গণনা, কোড পড়ে keyboard/i18n যাচাই) আর যা **শুধু পরিকল্পনা** (Windows-এ GUI চালিয়ে দেখা, আসল USB-তে লেখার গতি, QEMU VM-এ boot, screen reader দিয়ে পরীক্ষা, cargo-fuzz-এর দীর্ঘ run) — দুটো আলাদা করে লেখা আছে। কোনো সংখ্যা বানানো হয়নি: performance-এর Rufus-তুলনা শুধু লক্ষ্য হিসেবে আছে, মাপা ফল হিসেবে নয়।

---

## ১. সারসংক্ষেপ — প্রথমে উত্তর

| বিষয় | ফল (2026-12-24, Linux, stable 1.100.1) |
|---|---|
| `cargo fmt --check` | **পাস** — ০টি পার্থক্য (মূল workspace + fuzz ক্রেট, দুটোতেই) |
| `cargo clippy --workspace --all-targets` | **পাস, ০ error, ০ warning** — তবে ইতিহাস আছে (§২ দেখুন: কাজের শুরুতে ৬২টি warning ছিল, চলমান কাজে অন্য agent ঠিক করেছে) |
| `cargo test --workspace` | **৪৭টি পাস, ০ ফেল** (বিস্তারিত §৩) |
| নতুন edge-case টেস্ট | **৯টি যোগ** — খালি/truncated ISO, ভুল El Torito catalog, EOF-এর বাইরে root dir, GPT CRC ভাঙা (৩ ধরন), ছোট GPT image (§৩.২) |
| Fuzz ক্রেট | **তৈরি** — `fuzz/` (নিজস্ব workspace, মূল workspace-এর বাইরে); ২টি libFuzzer টার্গেট + stable corpus runner; seed corpus-এর ৭টি ফাইল খাইয়ে **কোনো panic নেই** (§৪) |
| আসল libFuzzer run | **হয়নি — plan-only** (nightly toolchain এই মেশিনে নেই; §৪.৪) |
| Performance মাপা | **হয়নি — plan-only**; শুধু Linux-এ CLI release binary-র আকার মাপা হয়েছে: **902,752 byte (~0.86 MiB)** (§৫) |
| Accessibility | Token-এর contrast গণনা করা হয়েছে — বেশিরভাগ পাস, **ফিল্ড border ৩:১-এর নিচে** (§৬.২); keyboard Tab ও screen reader-এ **ফাঁক আছে** (§৬.৩–৬.৪) |
| i18n | **ফাঁক:** সব UI string hard-coded ইংরেজি; ভাষা সেটিং সংরক্ষিত হয় কিন্তু UI-তে কোনো প্রভাব নেই (§৭) |
| E2E VM test | **চালানো হয়নি — plan-only**; এই মেশিনে QEMU/OVMF-ই নেই (§৮) |

**Phase 60–69-এর gate-গুলোর অবস্থা:**

| Phase | নাম | অবস্থা |
|---|---|---|
| 60 | Formatter | ✅ পাস — `cargo fmt --check` পরিষ্কার |
| 61 | Linter | ⚠️ আংশিক পাস — clippy পরিষ্কার (০ error, ০ warning); কিন্তু `cargo-deny` ও `cargo-audit` **ইনস্টলই নেই** (§২.৩) |
| 62 | Unit Tests | ✅ পাস — ৩৯টি unit test (core ৩১ + windows ৮ + CLI ০), ০ ফেল |
| 63 | Integration Tests | ✅ পাস — ৮টি (core_api ৩ + CLI ৫), ০ ফেল |
| 64 | Snapshot Tests | ✅ পাস — ১টি (`--help` snapshot), মিলেছে |
| 65 | E2E Tests in VM | ❌ plan-only — চালানো হয়নি (§৮) |
| 66 | Fuzzing | ⚠️ আংশিক — harness + seed corpus + stable runner তৈরি ও পাস; আসল libFuzzer run বাকি (§৪) |
| 67 | Performance | ❌ plan-only — মাপা হয়নি; শুধু লক্ষ্য ও পদ্ধতি (§৫) |
| 68 | Accessibility | ⚠️ আংশিক — contrast গণনা হয়েছে, ফাঁক চিহ্নিত; হাতে-কলমে keyboard/screen-reader পরীক্ষা বাকি (§৬) |
| 69 | i18n | ❌ plan-only — কোডে এখনো একটিও বাংলা UI string নেই (§৭) |

---

## ২. Formatter ও Linter (Phase 60–61)

### ২.১ `cargo fmt --check` — পাস

```text
$ cargo fmt --check        # ~/workspace/kalaboot থেকে
# কোনো আউটপুট নেই, exit 0 — ০টি পার্থক্য
$ cd fuzz && cargo fmt --check   # fuzz ক্রেটেও পরিষ্কার
```

- মূল workspace-এর তিনটি crate (`kalaboot-core`, `kalaboot-cli`, `kalaboot-windows`) — সব পরিষ্কার।
- এই task-এ যোগ করা নতুন কোড (৯টি টেস্ট + `fuzz/`) — প্রথমে এক জায়গায় fmt পার্থক্য ছিল (`validate_gpt`-এর লাইন ভাঙা), `cargo fmt` চালিয়ে ঠিক করা হয়েছে; তারপর `--check` পাস।

### ২.২ `cargo clippy --workspace --all-targets` — পাস, কিন্তু ইতিহাস আছে

**চূড়ান্ত ফল (যাচাই করা):** exit 0, **০ error, ০ warning** — `kalaboot-core` ০, `kalaboot-cli` ০, `kalaboot-windows` ০।

**ইতিহাস (সততার সঙ্গে লেখা হলো):** এই task-এর শুরুতে একই কমান্ডে **৬২টি warning-লাইন (০ error)** এসেছিল — সবই `kalaboot-windows`-এ:

| ধরন | সংখ্যা (শুরুতে) | বিবরণ |
|---|---|---|
| `dead_code` (never used / never read / never constructed) | ~৫৯টি লাইন | `state.rs`/`theme.rs`-এর `AppState`, `Theme`, `Status`, `WueOptions`, রঙের constant (`KB_GREEN`, `KB_FOCUS` …) — Linux-এ `app.rs`/`dialogs.rs`/`winutil.rs` `cfg(windows)`-এ বাদ পড়ে বলে consumer ছাড়া পড়ে ছিল |
| `clippy::field_reassign_with_default` | ৩টি | `state.rs`-এর test helper-এ `AppState::default()` নিয়ে পরে field বসানো |

এই warning-গুলো **আমি ঠিক করিনি** — কাজ চলাকালীন সমান্তরালে চলা অন্য agent `state.rs`/`theme.rs`-এ `#![cfg_attr(not(windows), allow(dead_code))]` যোগ করেছে আর test helper-গুলোকে struct-literal আকারে (`AppState { disks: …, ..Default::default() }`) লিখেছে। তারপর থেকে clippy পরিষ্কার। আমার নিজের যোগ করা টেস্ট কোডে একবার `clippy::op_ref` warning এসেছিল (`&pmbr[510..512] != &[0x55, 0xAA]`); `cargo fmt` চালানোর পর ফাইলটি `pmbr[510..512] != [0x55, 0xAA]` আকারে এসেছে এবং core-র clippy আবার পরিষ্কার (০ warning) — যাচাই করা হয়েছে।

**যা এখনো যাচাই হয়নি:** এই clippy ফল **Linux-এর**। `kalaboot-windows`-এর আসল Win32 কোড (`app.rs`, `dialogs.rs`, `winutil.rs`) Linux-এ কম্পাইলই হয় না — Windows-এ clippy চালিয়ে আবার যাচাই করতে হবে (Phase 61-এর বাকি কাজ; CI-তে Windows runner-এ `cargo clippy --workspace --all-targets` বাধ্যতামূলক করা উচিত)।

### ২.৩ যা নেই: `cargo-deny` ও `cargo-audit` (Phase 61-এর ফাঁক)

```text
$ cargo deny --version   # error: no such command: `deny`
$ cargo audit --version  # error: no such command: `audit`
```

- Supply-chain যাচাই (Phase 4-এর NFR-07, Phase 61-এর অংশ) **এই মেশিনে করা যায়নি** — tool দুটো ইনস্টল নেই।
- পরিকল্পনা (free): `cargo install cargo-deny cargo-audit` (crates.io, free) → CI-তে `cargo deny check` + `cargo audit` যোগ করা; `Cargo.lock` pin করা আছে কি না যাচাই করা। এটা Phase 61/70-এর বাকি কাজ — এই প্রতিবেদনে শুধু ফাঁক হিসেবে লেখা হলো, ইনস্টল করা হয়নি (অন্য agent-এর toolchain-এ হাত দেওয়া এই task-এর scope নয়)।

### ২.৪ পাশে পাওয়া সমস্যা (ঠিক করা হয়নি — scope-এর বাইরে, শুধু লেখা হলো)

- **Binary নামের সংঘর্ষ:** `kalaboot-cli` ও `kalaboot-windows` — দুটোরই `[[bin]]` নাম `kalaboot`। `cargo build --release -p kalaboot-cli` তারপর `-p kalaboot-windows` চালালে `target/release/kalaboot` ফাইলটি দ্বিতীয়বার overwrite হয় (যাচাই করা: CLI build-এর পর 902,752 byte, Windows build-এর পর 364,568 byte — একই পথে)। Release-এর সময় ভুল binary প্যাকেজ হওয়ার ঝুঁকি আছে। ঠিক করার প্রস্তাব (Phase 69/82-এ): একটির নাম বদলানো (যেমন GUI-র নাম `kalaboot-gui`) — এই task-এ বদলানো হয়নি, কারণ task-এ core/GUI logic বদলানো নিষেধ ছিল।

---

## ৩. টেস্ট — Unit / Integration / Snapshot (Phase 62–64)

### ৩.১ চূড়ান্ত সংখ্যা (মাপা, বানানো নয়)

কমান্ড: `cargo test --workspace` (2026-12-24, Linux, stable 1.100.1)।

| Suite | ধরন | সংখ্যা | ফল |
|---|---|---|---|
| `kalaboot-core` lib unit test | Unit | **৩১** | ✅ সব পাস |
| `kalaboot-core` `tests/core_api.rs` | Integration | **৩** | ✅ সব পাস |
| `kalaboot-cli` lib unit test | Unit | **০** | — (কোনো unit test নেই) |
| `kalaboot-cli` `tests/cli.rs` | Integration | **৫** | ✅ সব পাস |
| `kalaboot-windows` bin unit test | Unit | **৮** | ✅ সব পাস |
| `kalaboot-core` doc-test | Doc | **০** | — (কোনো doc-test নেই) |
| **মোট** | | **৪৭টি পাস, ০ ফেল, ০ ignore** | ✅ |

- শুরুর সংখ্যা ছিল **৩৮টি** (core unit ২২ + core_api ৩ + CLI ৫ + windows ৮)। এই task-এ **৯টি নতুন টেস্ট** যোগ হওয়ায় ৪৭ হয়েছে।
- কোনো টেস্টে আসল ডিস্ক ছোঁয়া হয় না — সব temp ফাইল (`tempfile::tempdir`)।

### ৩.২ নতুন edge-case টেস্ট (৯টি — এই task-এ যোগ)

কোডের আচরণ বদলানো হয়নি; শুধু `#[cfg(test)]` কোড যোগ হয়েছে।

**ISO (`crates/kalaboot-core/src/iso.rs`, ৪টি):**

| টেস্ট | কী যাচাই করে | আগে ছিল? |
|---|---|---|
| `empty_file_is_rejected` | ০ byte ফাইল → `IsoParse` error, crash নয় | ❌ ছিল না |
| `iso_truncated_after_pvd_is_rejected` | PVD (sector 16) ঠিক আছে কিন্তু ফাইল সেখানেই শেষ (১৭ sector) → sector 17 পড়তে গিয়ে error | আংশিক — ৫ byte ফাইলের test ছিল, PVD-পরবর্তী truncation ছিল না |
| `iso_with_bad_el_torito_catalog_is_rejected` | El Torito catalog-এর validation entry `0x01` নয় → error | ❌ ছিল না |
| `iso_with_root_dir_beyond_eof_is_rejected` | Root directory-র extent EOF-এর বাইরে (sector 1000) → directory read-এ error | ❌ ছিল না |

**GPT / FAT32 (`crates/kalaboot-core/src/format/mod.rs`, ৫টি):**

- shipped কোডে GPT **reader নেই** (শুধু writer) — তাই "bad GPT CRC" সরাসরি পরীক্ষা করার কোনো public API নেই। সমাধান: test-only validator `validate_gpt()` (শুধু `#[cfg(test)]` মডিউলে) — protective MBR, primary header CRC, partition-entries CRC, backup header CRC যাচাই করে। এটাই "bad GPT CRC" edge-case-গুলোর oracle।

| টেস্ট | কী যাচাই করে |
|---|---|
| `gpt_validator_accepts_written_image` | `write_gpt`-এর লেখা image validator পাস করে (sanity) |
| `gpt_validator_rejects_bad_header_crc` | Primary header-র এক byte বদলালে "primary header CRC mismatch" ধরা পড়ে |
| `gpt_validator_rejects_bad_entries_crc` | প্রথম partition entry-র এক byte বদলালে "partition entries CRC mismatch" ধরা পড়ে |
| `gpt_validator_rejects_bad_backup_header_crc` | Backup header-র এক byte বদলালে ধরা পড়ে |
| `gpt_rejects_tiny_image` | ৩৩ sector image → `NotSupported` error (৬৭ sector-এর নিচে GPT হয় না) |

**যা আগে থেকেই ছিল (আবার যোগ করা হয়নি):** `non_iso_file_is_rejected`, `truncated_file_is_rejected` (৫ byte), `analyse_synthetic_windows_iso`, `crc32_matches_known_vector`, `gpt_headers_and_entries_are_self_consistent`, `fat32_boot_sector_and_root_dir_are_valid`, `mbr/fat32_rejects_tiny_image`, DD write/verify roundtrip, cancel, system-disk refusal।

### ৩.৩ Snapshot test (Phase 64)

- **১টি snapshot test:** `help_output_matches_snapshot` (`crates/kalaboot-cli/tests/cli.rs`) — `kalaboot --help`-এর পুরো আউটপুট `tests/snapshots/help.txt`-এর সঙ্গে byte-for-byte মেলানো হয়। পাস করেছে।
- ফাঁক: শুধু `--help`-এর snapshot আছে; `list` আউটপুটের snapshot নেই (disk list মেশিনভেদে বদলায় বলে snapshot করা কঠিন — Phase 64-এ deterministic অংশটুকুর snapshot ভাবা যেতে পারে)।

---

## ৪. Fuzzing (Phase 66)

### ৪.১ যা বানানো হয়েছে

**অবস্থান:** `~/workspace/kalaboot/fuzz/` — নিজস্ব `Cargo.toml`, নিজস্ব `[workspace]`। **মূল workspace-এর member নয়** (root `Cargo.toml`-এ কিছু বদলাতে হয়নি; `cargo test --workspace` / `cargo build --workspace` একে ছোঁয় না — যাচাই করা হয়েছে)। বিস্তারিত: `fuzz/README.md`।

| ফাইল | কাজ |
|---|---|
| `fuzz/Cargo.toml` | `kalaboot-fuzz` crate; `kalaboot-core` (path) + `tempfile`; `libfuzzer-sys 0.4` **optional** (`libfuzzer` feature) |
| `fuzz/src/lib.rs` | Shared harness: `fuzz_iso(data)`, `fuzz_gpt_fat32(data)` |
| `fuzz/src/bin/fuzz_runner.rs` | Stable-Rust corpus runner — ডিরেক্টরির সব ফাইল harness-এ খাওয়ায় |
| `fuzz/fuzz_targets/iso_parser.rs` | libFuzzer টার্গেট — ISO 9660 / El Torito / directory parsing |
| `fuzz/fuzz_targets/gpt_fat32.rs` | libFuzzer টার্গেট — GPT / MBR / FAT32 writer |
| `fuzz/corpus/iso_parser/` | Seed: `empty`, `cd001-only`, `zeros-64k`, `valid-windows-like.iso` (৫১,২০০ byte) |
| `fuzz/corpus/gpt_fat32/` | Seed: `empty`, `zeros-64k`, `ff-64k` |
| `fuzz/seeds/build_seed_iso.py` | Valid ISO seed আবার বানানোর script (Rust test-এর `build_test_iso`-এর mirror) |

**Harness-এর property (ইচ্ছাকৃতভাবে সহজ):** যেকোনো input-এ parser/writer **panic করবে না, hang করবে না** — শুধু `Err` দেবে, অথবা self-consistent আউটপুট দেবে। Oracle হিসেবে: ISO-তে সফল parse-এ SHA-256 ৬৪ hex char হতে হবে; GPT লেখার পর header CRC + entries CRC + backup header CRC মিলতে হবে (`crc32` দিয়ে যাচাই); FAT32-তে jump/signature/`0x55AA` মিলতে হবে। মিল না মিললে harness-এ `assert!` panic করে — সেটাই fuzzer-এর "crash" হিসেবে ধরা পড়বে।

**নিরাপত্তা:** Harness শুধু temp ফাইলে লেখে — আসল ডিস্ক কখনো ছোঁয় না (`\\.\PhysicalDriveN` / `/dev/*` পথ harness-এ নেই)।

### ৪.২ যা চালিয়ে যাচাই করা হয়েছে (মাপা)

```text
$ cd fuzz && cargo run --bin fuzz-runner -- corpus/
feeding corpus/gpt_fat32/empty (0 bytes)
feeding corpus/gpt_fat32/ff-64k (65536 bytes)
feeding corpus/gpt_fat32/zeros-64k (65536 bytes)
feeding corpus/iso_parser/cd001-only (5 bytes)
feeding corpus/iso_parser/empty (0 bytes)
feeding corpus/iso_parser/valid-windows-like.iso (51200 bytes)
feeding corpus/iso_parser/zeros-64k (65536 bytes)
OK: fed 7 file(s), no panic.
```

- Seed ISO-টি আসল CLI দিয়ে যাচাই করা হয়েছে: `kalaboot verify fuzz/corpus/iso_parser/valid-windows-like.iso` → `Windows: yes, UEFI boot: yes, BIOS boot: yes` — অর্থাৎ seed parser-এর গভীর পথ (El Torito + directory walk) পর্যন্ত পৌঁছায়।
- `cargo check` ও `cargo clippy` — fuzz ক্রেটে stable-এ পাস। `cargo check --features libfuzzer` stable-এ পাস (শুধু একটি প্রত্যাশিত `unused_dependencies` warning: `fuzz_targets/` ফাইলগুলো plain cargo কখনো build করে না, তাই সেখানে ব্যবহৃত `libfuzzer-sys` অব্যবহৃত দেখায় — নিরীহ)।
- `fuzz_targets/*.rs` — `rustfmt --check`-এ parse হয় (syntax ঠিক)।

### ৪.৩ কীভাবে চালাতে হয়

**Stable (nightly ছাড়া) — seed corpus খাওয়ানো:**
```text
cd fuzz
cargo run --bin fuzz-runner -- corpus/
```

**আসল fuzzing (nightly + cargo-fuzz প্রয়োজন):**
```text
rustup toolchain install nightly
cargo install cargo-fuzz        # একবার; free, crates.io
cargo fuzz run --features libfuzzer iso_parser -- fuzz/corpus/iso_parser
cargo fuzz run --features libfuzzer gpt_fat32 -- fuzz/corpus/gpt_fat32
```

`--features libfuzzer` বাধ্যতামূলক — `libfuzzer-sys` optional রাখা হয়েছে যাতে stable build কখনো না ভাঙে।

### ৪.৪ যা হয়নি — plan-only (সততার সঙ্গে)

- **আসল libFuzzer run হয়নি।** এই মেশিনে শুধু stable toolchain (1.100.1) আছে, nightly নেই; `cargo-fuzz` ইনস্টল নেই। তাই coverage-guided দীর্ঘ run, crash খোঁজা, `fuzz/artifacts/`-এ regression case জমানো — সবই বাকি।
- **পরিকল্পনা (Phase 66-এর বাকি):** nightly সহ মেশিন/CI-তে প্রতিটি টার্গেট অন্তত কয়েক ঘণ্টা চালানো; পাওয়া crash ফাইল সংরক্ষণ করে regression test হিসেবে যোগ করা; পরে UDF/Joliet parsing যোগ হলে সেই parser-এর টার্গেট যোগ করা; `write_dd`/`verify_after_write`-এর জন্য আলাদা টার্গেট ভাবা (temp ফাইলেই)।
- **লক্ষ্য (Phase 8, S8):** ভাঙা/truncated ISO-তে **০ crash** — এই লক্ষ্য এখনো প্রমাণিত নয়, শুধু seed corpus-এ ০ panic দেখা গেছে।

---

## ৫. Performance পরিমাপের পরিকল্পনা (Phase 67)

### ৫.১ লক্ষ্য (Phase 8 থেকে — মাপা ফল নয়, লক্ষ্য)

| Metric | লক্ষ্য | উৎস |
|---|---|---|
| Install/ডাউনলোড আকার (M2) | **<১০ MB** | Phase 8, PRD NFR-01; Rufus ১.৯ MB benchmark |
| চলার সময় মেমরি (M3) | **<১০০ MB** (লেখার সময় peak working set) | Phase 8, PRD NFR-02; Rufus ~৯৯ MB |
| লেখার গতি (S1) | **Rufus-এর ±১০%-এর মধ্যে বা দ্রুত** — একই ISO, একই USB, একই মেশিন | Phase 8; Fileion পরীক্ষা: Rufus ~১১:২৩ |
| Startup সময় (S2) | **<২ সেকেন্ড** (cold start) | Phase 8; Etcher ৩–৪ সেকেন্ডের বিপরীত |
| ৩-ক্লিক (M1) | **৩ ক্লিক** (SELECT → START → CLOSE) | Phase 8; নতুন ব্যবহারকারীর test, ৫ জন |

### ৫.২ এই task-এ যা আসলেই মাপা হয়েছে (একটাই সংখ্যা — Linux)

| Binary | আকার (fresh release build, এই মেশিনে) | মন্তব্য |
|---|---|---|
| `kalaboot-cli` (`target/release/kalaboot`, CLI build-এর পর) | **902,752 byte (~0.86 MiB)** | `<১০ MB` লক্ষ্যের নিচে — কিন্তু এটা **Linux** build; Windows release-র আকার আলাদা হতে পারে |
| `kalaboot-windows` (`target/release/kalaboot`, Windows build-এর পর) | **364,568 byte (~0.36 MiB)** | **অর্থহীন সংখ্যা** — Linux-এ এটা শুধু stub `main` ("KalaBoot GUI needs Windows"), আসল Win32 GUI কোড `cfg(windows)`-এ বাদ পড়ে। Windows-এ আসল আকার মাপতে হবে |

- **মেমরি, লেখার গতি, startup সময় — কিছুই মাপা হয়নি।** এগুলো Windows + আসল USB ছাড়া অর্থপূর্ণভাবে মাপা যায় না, আর এই task-এ আসল ডিস্ক/USB ছোঁয়া নিষেধ ছিল।
- **Rufus-এর সঙ্গে কোনো তুলনা করা হয়নি** — তুলনার সংখ্যা বানানো হয়নি।

### ৫.৩ মাপার পদ্ধতি (Phase 67-এ যা করতে হবে)

1. **আকার:** Windows release build (`cargo build --release`, LTO on — `Cargo.toml`-এ `lto = true` আছে) — `.exe`-র byte size; GitHub Releases-এর ফাইলের সঙ্গে মিলিয়ে দেখা। (সতর্কতা: §২.৪-এর binary নামের সংঘর্ষ আগে ঠিক করতে হবে, নইলে ভুল binary মাপা হবে।)
2. **মেমরি:** Windows Task Manager / Performance Monitor-এ peak working set — 6.48 GB ISO লেখার সময়; Rufus ~৯৯ MB ও Etcher ৩৮০–৮১৫ MB-র সঙ্গে একই ISO-তে তুলনা।
3. **লেখার গতি:** একই 6.48 GB ISO, একই USB stick, একই মেশিনে Rufus 4.16 বনাম KalaBoot — write+verify সময় (stopwatch/log থেকে); USB 3.x পোর্ট, একই পোর্টে দুটো run।
4. **Startup:** Cold start — অ্যাপ খোলা থেকে main screen; ৫ বার মেপে গড়।
5. **৩-ক্লিক:** ৫ জন নতুন ব্যবহারকারী (কখনো bootable USB বানায়নি), screen recording থেকে ক্লিক গোনা; সাহায্য ছাড়া শেষ করতে হবে।
6. **লক্ষ্য না মিললে:** লক্ষ্য নিজে থেকে বদলানো যাবে না — Phase 67-এর ফল দেখে PRD Review করে সিদ্ধান্ত নিতে হবে (Phase 8-এর ঝুঁকি K1)।

---

## ৬. Accessibility চেকলিস্ট (Phase 68, WCAG 2.2)

### ৬.১ Contrast — গণনা করা হয়েছে (WCAG সূত্রে, এই task-এ)

Token-গুলো `docs/ui/design-tokens.md` ও `crates/kalaboot-windows/src/theme.rs` থেকে নেওয়া। ডিজাইন-ডকের দাবি করা ratio-গুলোর বেশিরভাগ মিলেছে; দুটো জায়গায় ফাঁক/অমিল আছে (নিচে ★)।

| জোড়া | Ratio (গণনা) | WCAG 2.2 দাবি | ফল |
|---|---|---|---|
| সাদা লেখা `#FFFFFF` on সবুজ `#0B6E2F` (START) | **6.39:1** | normal ≥4.5:1 | ✅ AA পাস (ডকের দাবির সঙ্গে মিলেছে) |
| সাদা লেখা on কালো bg `#0A0A0A` | 19.80:1 | ≥4.5:1 | ✅ (ডকের দাবি) |
| কালো লেখা `#111111` on সাদা bg `#FFFFFF` | 21.00:1 | ≥4.5:1 | ✅ (ডকের দাবি) |
| সাদা লেখা on field-black `#1C1C1E` | **17.01:1** | ≥4.5:1 | ✅ পাস |
| লেখা `#111111` on field-white `#FFFFFF` | **18.88:1** | ≥4.5:1 | ✅ পাস |
| Muted `#A8A8A8` on `#0A0A0A` (black) | **8.33:1** | ≥4.5:1 | ✅ পাস (ডকে এই ratio লেখা ছিল না — নতুন গণনা) |
| Muted `#5A5A5A` on `#FFFFFF` (white) | **6.90:1** | ≥4.5:1 | ✅ পাস (ডকে লেখা ছিল না — নতুন গণনা) |
| সাদা লেখা on danger `#C81E1E` | 5.74:1 | ≥4.5:1 | ✅ AA পাস (ডকের দাবি) |
| কালো লেখা on warning `#FFC400` | 13.15:1 | ≥4.5:1 | ✅ AAA (ডকের দাবি) |
| সাদা লেখা on info `#005FCC` | 5.98:1 | ≥4.5:1 | ✅ AA পাস (ডকের দাবি) |
| Focus `#005FCC` on সাদা bg | **5.98:1** | focus indicator ≥3:1 | ✅ পাস |
| Focus `#4DA3FF` on কালো bg | **7.54:1** | focus indicator ≥3:1 | ✅ পাস |
| সবুজ `#0B6E2F` on কালো bg (non-text: progress bar) | **3.10:1** ★ | non-text ≥3:1 | ⚠️ পাস, কিন্তু ডকে লেখা **3.29:1** — **অমিল**; Phase 68-এ স্বাধীন tool দিয়ে আবার যাচাই দরকার (দুটো মানই ৩:১-এর ওপরে, তাই গেট ভাঙে না, কিন্তু ডকের সংখ্যা ভুল) |
| Field border `#9A9A9A` on সাদা bg (white theme) | **2.81:1** ★ | UI component ≥3:1 | ⚠️ **৩:১-এর নিচে** — ফিল্ডের সীমানা শনাক্ত করতে ৩:১ দরকার (WCAG 2.2, 1.4.11) হলে ফেল; Phase 68-এ সিদ্ধান্ত নিতে হবে border গাঢ় করা হবে কি না |
| Field border `#3A3A3C` on কালো bg (black theme) | **1.74:1** ★ | UI component ≥3:1 | ⚠️ **অনেক নিচে** — black theme-এ ফিল্ড border প্রায় অদৃশ্য; Phase 68-এ বদলাতে হবে |
| Disabled `#6E6E6E` on সাদা | 5.10:1 | — | — (disabled উপাদানে লেখা নয়, তাই গেট প্রযোজ্য নয়) |

**নোট:** নিষিদ্ধ সবুজগুলো (`#00BD23` 2.53:1, `#22C55E` 2.28:1 ইত্যাদি) কোডে নেই — `theme.rs`-এ শুধু `#0B6E2F` ব্যবহৃত হয় (যাচাই করা)।

### ৬.২ Keyboard — ফাঁক আছে (কোড পড়ে যাচাই)

| বিষয় | বর্তমান অবস্থা |
|---|---|
| `WS_TABSTOP` control-গুলোতে | ✅ আছে — ১৪টি জায়গায় (বোতাম, checkbox, combo, edit, owner-drawn START/CANCEL) |
| Focus indicator আঁকা | ✅ `DrawFocusRect` আছে (`app.rs:1626`, owner-drawn বোতামে) |
| **Tab/Shift+Tab দিয়ে focus ঘোরানো** | ❌ **নেই** — main window-এর message loop (`app.rs`, `GetMessageW` → `TranslateMessage` → `DispatchMessageW`) ও dialog-গুলোর loop (`dialogs.rs:267`)-এ **`IsDialogMessage` ডাকা হয় না**; dialog-গুলো `DialogBox` নয়, `CreateWindowExW` + নিজের loop। অর্থাৎ Tab চাপলে focus পরের control-এ যাবে না (standard Win32 dialog manager ছাড়া) — **Phase 68-এর সবচেয়ে বড় keyboard ফাঁক** |
| Enter/Space দিয়ে বোতাম চালানো | ⚠️ আংশিক — default button/checkbox-এ OS-এর স্বাভাবিক আচরণ কাজ করবে, কিন্তু Tab ছাড়া focus-ই পৌঁছাবে না বলে পুরো flow কিবোর্ডে চলবে না |
| Keyboard shortcut / accelerator | ❌ নেই — `TranslateAccelerator`, `VK_TAB`, `VK_RETURN` handling কোথাও নেই |
| Esc দিয়ে dialog বন্ধ | ⚠️ যাচাই হয়নি — dialog WndProc-এ Esc handling কোড পড়ে নিশ্চিত করা হয়নি |

**লক্ষ্য (Phase 8, S6):** Tab/Enter/Space-এ পুরো flow (SELECT → START → CLOSE) **১০০%** চলতে হবে। বর্তমান কোডে সেটা **হবে না** — Phase 68-এ `IsDialogMessage` যোগ করা (বা dialog-গুলোকে আসল dialog করা) বাধ্যতামূলক। এই task-এ ঠিক করা হয়নি (GUI logic বদলানো নিষেধ ছিল)।

### ৬.৩ Screen reader — ফাঁক আছে (কোড পড়ে যাচাই)

| বিষয় | বর্তমান অবস্থা |
|---|---|
| UIA / MSAA (`IAccessible`, UIA provider, `accName`) | ❌ **কোডে কিছুই নেই** — `app.rs`/`dialogs.rs`/`winutil.rs`-এ UIA/MSAA সংক্রান্ত কোনো symbol নেই |
| Control-এর নাম/লেবেল | ⚠️ আংশিক — native Win32 control (button/combo/edit)-এর window text OS screen reader-কে (NVDA) কিছুটা পড়াবে; কিন্তু owner-drawn START/CANCEL ও progress bar-এর জন্য কোনো accessible name/role/value দেওয়া হয়নি |
| Status/progress-এর ঘোষণা | ❌ নেই — `%`, MB/s, READY — screen reader-কে জানানোর ব্যবস্থা নেই |
| **পরীক্ষা** | ❌ হয়নি — NVDA দিয়ে হাতে-কলমে পরীক্ষা Phase 68-এ বাকি |

### ৬.৪ চেকলিস্ট (Phase 68-এ যা করতে হবে)

- [ ] Contrast: field border দুই থিমে ৩:১-এ তোলা; green-on-black 3.29 বনাম 3.10 অমিলের ব্যাখ্যা/সংশোধন
- [ ] `IsDialogMessage` যোগ করে Tab/Shift+Tab যাচাই (main window + সব dialog)
- [ ] Enter/Space/Esc — পুরো flow কিবোর্ড-শুধু চালিয়ে দেখা
- [ ] Focus indicator সব থিমে দৃশ্যমান (৩:১) — owner-drawn control-সহ
- [ ] NVDA দিয়ে screen-reader পরীক্ষা — প্রতিটা control-এর নাম পড়া যায় কি না; progress/status ঘোষণা হয় কি না
- [ ] শুধু কিবোর্ডে ভুল-ডিস্ক warning ও WUE dialog চালানো যায় কি না
- [ ] Windows High Contrast / text scaling-এ UI ভাঙে কি না (plan-এ যোগ করা উচিত)

---

## ৭. i18n পরিকল্পনা (Phase 69)

### ৭.১ লক্ষ্য

- **প্রথমে বাংলা + ইংরেজি** (PRD FR-40, Phase 8 S10: বাংলা UI সম্পূর্ণতা **১০০%** — main screen, dialog, error বার্তা সব বাংলায়, ইংরেজির পাশাপাশি)।
- বাকি ভাষা (Rufus-এর ৩৮ ভাষা) v1.0-তে নয় — পরে।

### ৭.২ বর্তমান অবস্থা — ফাঁক (কোড পড়ে যাচাই)

| বিষয় | অবস্থা |
|---|---|
| UI string কোথায় | **সব hard-coded ইংরেজি** — `app.rs`/`dialogs.rs`-এ সরাসরি লেখা: `"START"`, `"CANCEL"`, `"ALL DATA ON THE SELECTED DISK WILL BE DESTROYED."`, `"Remove requirement for 4GB+ RAM, Secure Boot and TPM 2.0"`, `"Volume label"`, `"Quick format"` ইত্যাদি (কয়েক ডজন) |
| বাংলা UI string | **একটিও নেই** — windows crate-এ বাংলা অক্ষর খুঁজে পাওয়া যায়নি (বাংলা শুধু core/CLI-র comment-এ আছে) |
| ভাষা সেটিং | ⚠️ **সংরক্ষিত হয়, কাজ করে না** — Settings dialog-এ ভাষা combo আছে (`"bn"`/`"en"`, `dialogs.rs:201`, `state.rs`-এ `language: String`); কিন্তু কোনো string এই সেটিং পড়ে বদলায় না — সব সময় ইংরেজি দেখায় |
| Error বার্তা | ইংরেজি, hard-coded (`error.rs`-এর বার্তা; KB-E01–KB-E20 catalogue-র বাংলা অনুবাদ এখনো কোডে নেই) |
| ফন্ট | `Segoe UI` (`winutil.rs:117`) — বাংলা glyph Windows-এ fallback ফন্টে পড়বে; বাংলা UI-তে ফন্ট যাচাই বাকি |

### ৭.৩ পরিকল্পনা (Phase 69-এ যা করতে হবে)

1. **String externalise করা:** সব UI string এক জায়গায় তোলা — যেমন `strings.rs`-এ `en`/`bn` টেবিল (key → {en, bn}) অথবা `.ftl` (Fluent) ফাইল; কোডে আর সরাসরি ইংরেজি string লেখা যাবে না (clippy/CI-তে hard-coded string lint ভাবা যেতে পারে)।
2. **অনুবাদ:** main screen, WARNING dialog, WUE dialog (৬টি option + POPCNT সতর্কতা), checksum dialog, Settings, error বার্তা (KB-E01–KB-E20), status/log বার্তা — সব বাংলায়। সংখ্যা/একক (MB/s, %, GB) ও product নাম (KalaBoot, NTFS, GPT) ইংরেজিতেই থাকবে।
3. **ভাষা বাছাই কার্যকর করা:** Settings-এর `"bn"` সত্যিই সব string বদলাবে; restart ছাড়া বদলালে ভালো, না হলে restart লাগবে — সেটা UI-তে লেখা থাকবে।
4. **যাচাই:** i18n review — প্রতিটা string-এর বাংলা অনুবাদ আছে কি না (Phase 8 S10-এর ১০০% লক্ষ্য); বাংলা UI-তে লেখা কাটা যায় না, dialog-এর আকার যথেষ্ট কি না (বাংলা লেখা সাধারণত লম্বা হয়)।
5. **পরে:** অন্য ভাষা যোগ করার পথ খোলা রাখা (নতুন ভাষা = নতুন টেবিল, কোড বদল নয়)।

---

## ৮. E2E VM পরিকল্পনা (Phase 65)

> **এই task-এ VM চালানো হয়নি — শুধু পরিকল্পনা।** এই মেশিনে QEMU (`qemu-system-x86_64`) ও OVMF নেই (যাচাই করা: `/usr/share/OVMF/` ও `/usr/share/qemu/` নেই, `which qemu-system-x86_64` কিছু দেয়নি)।

### ৮.১ নীতি (অপরিবর্তনীয়)

- **শুধু VM-এর virtual disk** — আসল ডিস্ক (real disk / physical USB) কখনো নয়। প্রথম real-disk write-এর জন্য ব্যবহারকারীর অনুমোদন লাগবে (G46/G65) — এই task-এ সেই অনুমোদন চাওয়া হয়নি, দেওয়াও হয়নি।
- প্রতিটা run-এ VM snapshot থেকে শুরু; পরীক্ষার ISO ও virtual disk — সবই VM-এর ভেতরে।

### ৮.২ পরিবেশ

- **Hypervisor:** QEMU (`qemu-system-x86_64`) + OVMF (UEFI firmware; Secure Boot on/off দুই রকমের firmware)।
- **Host:** Windows (KalaBoot Windows build-এর জন্য) অথবা Linux + Windows guest — যেখানে KalaBoot চালানো হবে সেটা Phase 65-এ ঠিক করতে হবে; এই মেশিনে (Linux) Windows guest ছাড়া GUI E2E সম্ভব নয়।
- **অতিথি ডিস্ক:** qcow2 virtual disk (USB stick-এর বদলে — `qemu-img create`); KalaBoot-এর লেখা image-কে VM-এর boot disk হিসেবে লাগানো।

### ৮.৩ Test matrix (ISO × scheme × boot mode)

| ISO | GPT / UEFI | MBR / BIOS | Secure Boot on |
|---|---|---|---|
| Windows 11 (install.wim >4GB) | ✅ NTFS + UEFI:NTFS split | ✅ | ✅ (ISO-র signed bootloader) |
| Windows 10 | ✅ | ✅ | ✅ |
| Ubuntu (Live) | ✅ | ✅ | ✅ |
| Debian (Live) | ✅ | ✅ | — |

প্রতিটা ঘরে: ISO → KalaBoot দিয়ে virtual USB-তে লেখা → লেখার পর SHA-256 verify PASS → VM বুট → OS installer-এর প্রথম screen পর্যন্ত পৌঁছানো। **লক্ষ্য (Phase 8, M7): ১০০% boot সাফল্য।**

### ৮.৪ যাচাইয়ের ধাপ (প্রতিটা run-এ)

1. লেখার আগে ISO SHA-256 PASS (FAIL হলে START disabled থাকতে হবে)।
2. লেখার পর verify-after-write PASS (M4: ১০০%)।
3. VM বুট হয় (UEFI/BIOS অনুযায়ী)।
4. ভুল-ডিস্ক পরীক্ষা: VM-এর system disk বাছার চেষ্টা — তালিকায় আসবে না, START disabled থাকবে (M5: ০ ঘটনা)।
5. Cancel পরীক্ষা: মাঝপথে Cancel করলে disk "incomplete" হিসেবে চিহ্নিত হবে, READY দেখাবে না (S5)।
6. Log সংরক্ষণ: প্রতিটা run-এর log + VM screenshot।

### ৮.৫ বাকি কাজ

- QEMU + OVMF ইনস্টল (free; Linux-এ apt, Windows-এ QEMU installer)।
- VM image তৈরির script (ISO attach, virtual disk তৈরি, boot order) — `docs/`-এ রাখা।
- Windows 11 ISO সংগ্রহ (Microsoft থেকে, FIDO/download — Phase 65-এর আগে ISO-র উৎস ঠিক করা; KalaBoot নিজে ISO download করে না — NG-01)।
- **NTFS spike (Phase 31) নির্ভরতা:** S7/M7-এর NTFS ঘরগুলো Phase 31-এর সিদ্ধান্তের ওপর নির্ভরশীল (Phase 8-এর ঝুঁকি K3)।

---

## ৯. যা পাস বনাম যা plan-only — চূড়ান্ত হিসাব

### ✅ মেপে/চালিয়ে পাস (প্রমাণ আছে)

- `cargo fmt --check` — মূল workspace + fuzz ক্রেট, ০ পার্থক্য।
- `cargo clippy --workspace --all-targets` — ০ error, ০ warning (শুরুর ৬২ warning অন্য agent-এর concurrent fix-এ গেছে — §২.২)।
- `cargo test --workspace` — **৪৭ পাস, ০ ফেল** (core unit ৩১, core integration ৩, CLI integration ৫, windows unit ৮)।
- ৯টি নতুন edge-case টেস্ট — সব পাস (খালি/truncated ISO, ভুল El Torito, EOF-এর বাইরে root dir, GPT CRC ভাঙা ×৩, ছোট GPT)।
- Fuzz harness + seed corpus — stable runner-এ ৭ ফাইল, কোনো panic নেই; seed ISO আসল CLI-তে Windows/UEFI/BIOS হিসেবে শনাক্ত।
- Contrast গণনা — বেশিরভাগ token পাস (সবুজ 6.39:1, muted 8.33:1/6.90:1, focus 5.98:1/7.54:1)।
- CLI release binary 902,752 byte (~0.86 MiB) — `<১০ MB` লক্ষ্যের নিচে (Linux build)।

### ⚠️ আংশিক — ফাঁক চিহ্নিত, ঠিক করা হয়নি

- Clippy: Linux-এ পরিষ্কার, **Windows-এ চালানো হয়নি** (Win32 কোড Linux-এ কম্পাইল হয় না)।
- `cargo-deny`/`cargo-audit` ইনস্টল নেই — supply-chain যাচাই হয়নি।
- Fuzzing: harness তৈরি, **আসল libFuzzer run হয়নি** (nightly নেই)।
- Accessibility: contrast গণনা হয়েছে, কিন্তু **field border ৩:১-এর নিচে** (white 2.81:1, black 1.74:1) ও green-on-black ratio-তে ডকের সঙ্গে অমিল (3.29 বনাম 3.10)।
- Binary নামের সংঘর্ষ (`kalaboot` × ২) — ঠিক করা হয়নি।

### ❌ Plan-only — কিছুই মাপা/চালানো হয়নি

- E2E VM test (QEMU+OVMF) — এই মেশিনে QEMU-ই নেই।
- Performance: মেমরি, লেখার গতি (Rufus-তুলনা), startup সময়, ৩-ক্লিক ব্যবহারকারী test।
- Keyboard: Tab navigation (IsDialogMessage নেই — কোড পড়ে ফাঁক নিশ্চিত, হাতে-কলমে পরীক্ষা হয়নি)।
- Screen reader (NVDA) পরীক্ষা — কোডে UIA/MSAA কিছুই নেই।
- i18n: একটিও বাংলা UI string নেই; ভাষা সেটিং কাজ করে না।

### পরের ধাপ (Phase 60–69-এর বাকি)

1. Windows মেশিন/CI-তে clippy + test চালানো; `cargo-deny`/`cargo-audit` ইনস্টল করে CI-তে যোগ করা।
2. Nightly মেশিনে `cargo fuzz run` (দুই টার্গেট) — crash পেলে regression case হিসেবে সংরক্ষণ।
3. Phase 68: `IsDialogMessage` যোগ, field border ৩:১-এ তোলা, NVDA পরীক্ষা।
4. Phase 69: string externalise + বাংলা অনুবাদ।
5. Phase 65/67: QEMU+OVMF VM E2E ও performance মাপা (Windows + আসল USB, অনুমোদন নিয়ে)।

---

## ১০. ফাইল তালিকা (এই task-এ যা যোগ/বদল হয়েছে)

| ফাইল | পরিবর্তন |
|---|---|
| `crates/kalaboot-core/src/iso.rs` | ৪টি নতুন edge-case টেস্ট (শুধু `#[cfg(test)]`) |
| `crates/kalaboot-core/src/format/mod.rs` | Test-only `validate_gpt()` + ৫টি নতুন টেস্ট (শুধু `#[cfg(test)]`) |
| `fuzz/Cargo.toml` | নতুন — `kalaboot-fuzz`, নিজস্ব `[workspace]`, মূল workspace-এর বাইরে |
| `fuzz/src/lib.rs` | নতুন — `fuzz_iso`, `fuzz_gpt_fat32` harness |
| `fuzz/src/bin/fuzz_runner.rs` | নতুন — stable corpus runner |
| `fuzz/fuzz_targets/iso_parser.rs` | নতুন — libFuzzer টার্গেট (ISO) |
| `fuzz/fuzz_targets/gpt_fat32.rs` | নতুন — libFuzzer টার্গেট (GPT/MBR/FAT32) |
| `fuzz/corpus/iso_parser/*`, `fuzz/corpus/gpt_fat32/*` | নতুন — ৭টি seed ফাইল |
| `fuzz/seeds/build_seed_iso.py` | নতুন — valid ISO seed বানানোর script |
| `fuzz/README.md` | নতুন — চালানোর নিয়ম |
| `docs/phase-60-69-quality.md` | নতুন — এই প্রতিবেদন |

**বদলানো হয়নি:** core/GUI-র কোনো behaviour, root `Cargo.toml`, অন্য কোনো agent-এর কোড (clippy warning-গুলো অন্য agent ঠিক করেছে — §২.২ দেখুন)।

---

## ১১. তথ্যসূত্র

- Phase 10 PRD Draft: `docs/phase-10-prd-draft.md` (§৫ FR, §৬ NFR-01–NFR-14, §১০ AC-01–AC-10)
- Phase 8 Success Metrics: `docs/phase-8-success-metrics.md` (M1–M7, S1–S11 — লক্ষ্য ও মাপার পদ্ধতি)
- Phase 4 Planning and Budget: `docs/phase-4-planning-and-budget.md` (§২ Phase 60–69 plan, §৪ বাজেট ০, §৬ risk R1–R12)
- Design tokens: `docs/ui/design-tokens.md` (KB-UI-20 contrast gate; green `#0B6E2F` 6.39:1)
- Fuzzing: `fuzz/README.md`, `fuzz/src/lib.rs`
- টেস্ট: `crates/kalaboot-core/src/iso.rs`, `crates/kalaboot-core/src/format/mod.rs`, `crates/kalaboot-core/tests/core_api.rs`, `crates/kalaboot-cli/tests/cli.rs`
