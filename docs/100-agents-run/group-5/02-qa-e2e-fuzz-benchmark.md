# Group 5 — QA/Test, E2E, Fuzzing, Benchmark (Agent 3–6)

তারিখ: 2026-12-24। সব টেস্ট temp ফাইলেই চলে — কোনো real-disk write নেই।

## ৩. QA/Test — নতুন integration test

নতুন ফাইল (`crates/kalaboot-core/tests/g5_*.rs`, ৭টি):

| ফাইল | টেস্ট | বিষয় |
|---|---|---|
| `g5_qa_safety.rs` | ৫ | safety-gate matrix, `write_dd` প্রত্যাখ্যান, write→verify roundtrip, cancel, SHA-256 known-vector |
| `g5_security.rs` | ৭ | audit redaction, JSON escape, audit append, log tag, privacy default |
| `g5_i18n_settings.rs` | ৫ | theme roundtrip, settings roundtrip, পুরনো ফাইল, save/load, bn কোড |
| `g5_sbom_ci.rs` | ৬ | SBOM↔Cargo.lock, CI workflow, Windows GUI workflow, i18n key-set, GUI parity |
| `g5_fuzz_inputs.rs` | ৫ | ভাঙা ISO fixture, valid fixture, ৬৪ mutation, random/empty, fuzz corpus |
| `g5_benchmark.rs` | ৫ | speed math, verdict threshold, read speed, speed test, SHA-256 সময় |
| `g5_release.rs` | ৫ | MBR→GPT, GPT partition, FAT32 signature, release string, feature flag |

**মোট: ৩৮টি টেস্ট, ৩৮টিই পাস** (`cargo test -p kalaboot-core --test g5_*`,
প্রতিটি ফাইল আলাদাভাবে চালিয়ে যাচাই করা)। `rustfmt --check` পাস।

## ৪. E2E Test — GitHub Actions Windows runner procedure

` .github/workflows/windows-gui-test.yml` পড়ে যাচাই (টেস্টে পিন করা):

- আছে: fmt + clippy + `cargo test --workspace` + release build +
  binary size check (< 10 MB) + CLI smoke (`--help`, `list`, read-only) +
  GUI launch smoke (15 সেকেন্ড বেঁচে থাকা, তারপর stop) + artifact upload।
- নেই (ইচ্ছাকৃত সীমা): আসল USB-তে লেখা নয়, E2E boot test নয়
  (runner-এ QEMU/OVMF নেই), GUI-র ভেতরের ক্লিক নয় — শুধু launch প্রমাণ।
- নিরাপত্তা: workflow-এ কোনো disk-write কমান্ড নেই (টেস্টে assert করা)।
- **এখনো চলেনি** — repo GitHub-এ push হয়নি, তাই প্রথম run push-এর পরেই হবে।

## ৫. Fuzzing

- অবস্থা: `~/workspace/kalaboot/fuzz/` আছে — নিজস্ব workspace, ২টি libFuzzer
  টার্গেট + stable corpus runner + seed corpus (ISO parser: ৪টি, GPT/FAT32: ৩টি)।
- নতুন টেস্ট `g5_fuzz_inputs.rs`: ভাঙা fixture (bad-magic, truncated, blank,
  non-bootable) clean `Err` দেয়; valid Windows fixture parse হয়
  (Windows + UEFI + BIOS); ৬৪টি deterministic mutation-এ কোনো panic নেই;
  খালি/random ইনপুট clean `Err`।
- বাকি: `cargo-fuzz`-এর দীর্ঘ run হয়নি (nightly + সময় লাগে); corpus-এ
  নতুন crash পাওয়া যায়নি — কারণ fuzz run-ই করা হয়নি এই task-এ।

## ৬. Benchmark / Profiling

- পিন করা গণিত: `SpeedSample` (MiB/s, MB/s, ETA), `SpeedVerdict` threshold
  (Fast ≥100, Normal ≥35, USB2 ≥5, Slow ≥1, Failing <1 MiB/s)।
- মাপা (এই VM-এ, temp ফাইল): 4 MiB read speed > 1 MiB/s; tempdir-এ
  speed test চলে ও scratch ফাইল মুছে যায়; 16 MiB SHA-256: **২.১৩ সেকেন্ড
  (৭.৫ MiB/s)** — তবে এই সংখ্যা **প্রতিনিধিত্বমূলক নয়**: একই সময়ে
  ১০০-agent run চলছিল, shared CPU 1.5 core-এ থ্রটল ছিল। আসল benchmark
  (একই ISO + একই USB + একই মেশিনে Rufus-এর সঙ্গে তুলনা) এখনো হয়নি।
- Binary আকার (Linux build, আগের): GUI stub 364,568 byte, CLI 1,041,728 byte —
  দুটোই < 10 MB লক্ষ্যের নিচে, কিন্তু Linux-এর GUI stub আসল Windows binary নয়;
  Windows-এ আসল আকার মাপতে হবে।
- RSS / startup সময় Windows-এ মাপা হয়নি।
