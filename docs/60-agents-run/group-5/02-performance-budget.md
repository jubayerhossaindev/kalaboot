# Agent 2 — Performance Budget (Group 5)

তারিখ: 2026-12-24। মাপা হয়েছে এই Linux VM-এ, release profile
(`lto = true`, `codegen-units = 1`) দিয়ে তৈরি binary-তে।

## বাজেট

| মেট্রিক | বাজেট | মাপা মান (2026-12-24) | ফল |
|---|---|---|---|
| GUI binary size (`kalaboot`) | < 10 MB | 364,568 bytes = **0.348 MiB** | ✅ পাস |
| CLI binary size (`kalaboot-cli`) | < 10 MB | 903,016 bytes = **0.861 MiB** | ✅ পাস |
| Memory (`--help` চালিয়ে, peak RSS) | < 100 MB | **~11.3 MiB** (maxrss 11,572 KiB, দুই run-এর সর্বোচ্চ) | ✅ পাস |
| Startup (`--help`, 5 run) | < 500 ms | **1.1–1.4 ms** (median 1.4 ms) | ✅ পাস |
| Write speed | USB 3.0-তে ISO লেখার গতি | মাপা হয়নি — real-disk write নিষেধ | ⏳ বাকি |
| ISO SHA-256 verify গতি | — | মাপা হয়নি (বড় ISO ফাইল নেই) | ⏳ বাকি |
| GUI idle memory (Windows) | < 100 MB | মাপা হয়নি — Windows GUI চালানো যায়নি | ⏳ বাকি |

## প্রতিযোগীদের সঙ্গে তুলনা (MEMORY অনুযায়ী)

- balenaEtcher: 986 MB install, 380–815 MB memory — KalaBoot তার তুলনায়
  ~1000 গুণ ছোট binary, ~35–70 গুণ কম memory (`--help` মাপে)।
- Rufus: ~1.5 MB portable — KalaBoot (0.35 MiB GUI) তার চেয়েও ছোট।

## সতর্কতা

- উপরের memory/startup মাপ `--help` (কোনো ডিস্ক/ISO ছাড়া) চালিয়ে নেওয়া —
  আসল লেখার সময় memory (buffer, hash) আলাদা হবে। Write-path-এর memory
  বাজেট যাচাই VM-এ test-disk দিয়ে করতে হবে (real-disk write নয়)।
- Windows-এ তৈরি GUI exe-র size/memory এখনো মাপা হয়নি; Linux cross-build
  নয়, Windows-এ `cargo build --release` করে আবার মাপতে হবে।
- Debug binary অনেক বড় (`kalaboot-cli` debug 20 MB) — release-ই বিতরণ
  করা হবে; debug size বাজেটের বাইরে।

## পুনরায় মাপার পদ্ধতি

```sh
ls -l target/release/kalaboot target/release/kalaboot-cli
python3 -c "import subprocess,time,resource,os; ..."
```
