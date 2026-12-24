# Agent 10 — OS Update Watch

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## নজরদারির তালিকা (কোনো চেক এখনো হয়নি — Group 3-এর মতোই)

| উৎস | কী দেখতে হবে | কেন |
|---|---|---|
| Microsoft DBX আপডেট | নতুন `dbx_x64.bin` | Revocation list পুরনো হলে revoked bootloader ধরা পড়ে না |
| Windows 11 নতুন সংস্করণ | নতুন `install.wim`/`install.esd` কাঠামো | WIM parser/apply ভাঙতে পারে |
| Rufus আপডেট | নতুন `uefi-ntfs` / Secure Boot হ্যান্ডলিং | 1:1 port-এর সোর্স বদলায় |
| UEFI spec / SBAT | নতুন SBAT level | `is_revoked_by_sbat` আপডেট লাগতে পারে |
| Rust toolchain | নতুন stable | `rust-toolchain.toml`-এ pin করা সংস্করণ (দেখুন `20-build-reproducibility.md`) |

## এই রানে প্রাসঙ্গিক

- DBX multi-list walk এখন আছে বলে ভবিষ্যতের DBX (একাধিক list) সঠিকভাবে
  পড়া যাবে — আপডেট watch-এর মূল্য বেড়েছে।
- `use_local_dbx` এখন timestamp তুলনা করে — নতুন DBX ফাইল এলে স্থানীয়
  কপি স্বয়ংক্রিয়ভাবে প্রাধান্য পায় (local ফাইল নতুন হলেই)।

## বাকি

প্রথম watch চেক চালানো (মাসিক, cron-এ নয় — হাতে চেকলিস্ট অনুযায়ী)।
