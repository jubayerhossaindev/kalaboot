# Agent 2 — Performance Budget (Group 3, 100-agent run)

তারিখ: 2026-12-24 | মাপা হয়েছে এই Linux VM-এ, release profile
(`lto = true`, `codegen-units = 1`) দিয়ে।

## বাজেট বনাম নতুন মাপ

| মেট্রিক | বাজেট | Group 5 (2026-12-23) | Group 3 — নতুন মাপ (2026-12-24) | ফল |
|---|---|---|---|---|
| GUI binary size (`kalaboot`) | < 10 MB | 364,568 B = 0.348 MiB | 364,568 B = **0.348 MiB** (অপরিবর্তিত — Linux-এ rebuild হয়নি, 23 Dec-এর artifact) | ✅ পাস |
| CLI binary size (`kalaboot-cli`) | < 10 MB | 903,016 B = 0.861 MiB | **1,041,728 B = 0.994 MiB** (এই রানে নতুন করে release build) | ✅ পাস |
| `--help` peak RSS (CLI) | < 100 MB | ~11.3 MiB | **11,624 KB ≈ 11.35 MiB** | ✅ পাস |
| `--help` wall time (CLI) | — | ~1.4 ms startup | **2.1 ms** | ✅ |
| রেপো রুটের `kalaboot-portable.exe` | < 10 MB | — | **1,001,690 B = 0.955 MiB**, PE32+ GUI x86-64, 24 Dec 01:34 | ✅ পাস |

## CLI binary বড় হলো কেন (+138,712 B, +15%)

- 23 Dec-এর মাপের পর গাছে অনেক কোড যুক্ত হয়েছে (Group 4–6-এর মডিউল:
  `speed.rs`, `settings.rs`, `feature_flags.rs`, `audit.rs`, WIM/zip ফিক্স ইত্যাদি)।
- বাজেটের তুলনায় এখনো ১০ গুণ ছোট — কোনো ব্যবস্থা দরকার নেই। তবে প্রবণতাটা
  নজরে রাখতে হবে: প্রতি গ্রুপ-রানে binary ~১০–১৫% বাড়লে v1.0-এর আগেই
  আবার মাপতে হবে। বাজেট ভাঙার কাছাকাছি গেলে `strip` / `opt-level` পর্যালোচনা।

## যেভাবে মাপা হয়েছে (পুনরাবৃত্তিযোগ্য)

```sh
cargo build --release -p kalaboot-cli   # 1m 08s এই VM-এ
ls -la target/release/kalaboot-cli      # 1041728 bytes
python3 -c "subprocess + resource.getrusage" ./target/release/kalaboot-cli --help
# wall 2.1 ms, max RSS 11624 KB, exit 0
```

## বাকি

- GUI binary-র নতুন release build + আকার মাপা — Windows-এ করতে হবে
  (এই Linux VM-এ `kalaboot-windows`-এর link করা যায় না)।
- আসল write চলাকালীন peak RSS মাপা হয়নি (real-disk write নয় বলে) —
  VM-এ test disk-এ লিখে মাপতে হবে।
- Startup সময় (GUI window দেখা পর্যন্ত) Windows-এ মাপা বাকি।
