# Agent 7 — Test Data Plan + Fixture

> তারিখ: 2026-12-24 | Group 3, Agent 7 | অবস্থা: **বানানো হয়েছে ও
> টেস্ট পাস করেছে** — কোনো আসল ISO ডাউনলোড করা হয়নি।

## ১. নীতি
- আসল ISO (Windows/Ubuntu) ডাউনলোড করা হয়নি — বড় ফাইল, licence/সময়
  সাশ্রয়, আর CI-তে ভারী নয়।
- Fixture হবে **synthetic, ছোট, deterministic** — একই স্ক্রিপ্ট চালালে
  একই byte (SHA-256 মিলবে)।
- Fixture শুধু parser/format পথ পরীক্ষা করে — আসল OS boot পরীক্ষা করে না
  (সেটা VM Lab, Agent 6)।

## ২. যা বানানো হয়েছে

### জেনারেটর
`scripts/gen-test-fixtures.py` — Python 3, stdlib মাত্র। `iso.rs`-এর
`test_iso::build_test_iso`-এর একই layout (PVD sector 16, El Torito 17,
terminator 18, catalog 19, root dir 20) মেনে চলে, যাতে on-disk fixture
আর in-memory unit-test ISO একই parser পথ দিয়ে যায়।

```bash
python3 scripts/gen-test-fixtures.py [--out DIR]
# default: crates/kalaboot-core/tests/fixtures/
```

### Fixture (6টি) + SHA-256

| ফাইল | আকার | উদ্দেশ্য | SHA-256 (প্রথম 16 hex) |
|---|---|---|---|
| `windows-uefi-bios.iso` | 53,248 B | Windows markers + El Torito x86 + `efi/boot/bootx64.efi` | `e16ecf09e05bbe09…` |
| `linux-uefi-only.iso` | 53,248 B | El Torito EFI (0xEF), Windows marker নেই | `34c3051f8c1a61e2…` |
| `non-bootable.iso` | 53,248 B | বৈধ PVD, El Torito নেই, boot ফাইল নেই | `2281723858921652…` |
| `bad-magic.iso` | 65,536 B | শূন্য-ভরা ফাইল (ISO নয়) | `de2f256064a0af79…` |
| `truncated.iso` | 5 B | `"CD001"` মাত্র | `6d4e9dd31bfba847…` |
| `blank-1m.img` | 1,048,576 B | শূন্য-ভরা disk image (GPT লেখার target) | `30e14955ebf13522…` |

পূর্ণ hash: `crates/kalaboot-core/tests/fixtures/MANIFEST.json`-এ।

### Rust test
`crates/kalaboot-core/tests/fixtures.rs` — 6টি test:
1. Windows fixture: `is_windows` + BIOS + UEFI সত্য; ফাইল তালিকা
   `["SETUP.EXE", "SOURCES/INSTALL.WIM", "EFI/BOOT/BOOTX64.EFI"]`।
2. Linux fixture: UEFI সত্য, BIOS মিথ্যা, Windows মিথ্যা।
3. Non-bootable: তিনটি flag-ই মিথ্যা।
4. Bad-magic + truncated: `IsoParse` error।
5. GPT: blank image-এর কপিতে `write_gpt(EfiSystem)` → protective MBR
   signature `55 AA` + primary/backup header `"EFI PART"`।
6. MANIFEST-এ 6টি ফাইলের নাম আছে।

## ৩. পরীক্ষার ফলাফল
```
cargo test -p kalaboot-core --test fixtures
running 6 tests — 6 passed, 0 failed
```
(2026-12-24, এই run-এ। পূর্ণ `cargo test -p kalaboot-core` একবার
সমান্তরাল এডিটের কারণে ভেঙেছিল — group report দেখুন; `--lib log::`
আলাদাভাবে 4 passed।)

## ৪. Test data plan — ভবিষ্যতের fixture (বাকি)

| Fixture (পরিকল্পিত) | উদ্দেশ্য | অবস্থা |
|---|---|---|
| `windows-uefi-ntfs-split.iso` | `install.wim` > 4 GiB চিহ্নিত (আকার field বড়) | বাকি |
| `multi-boot-entry.iso` | El Torito section header, দুটি boot entry | বাকি |
| `joliet.iso` | Joliet supplementary descriptor | বাকি (পার্সার সাপোর্ট এলে) |
| `gpt-corrupt.img` | ভাঙা backup header / ভুল CRC | বাকি |
| `mbr-bootable.img` | MBR + active partition | বাকি |
| আসল ছোট Linux ISO (যেমন Tiny Core, ~20 MB) | আসল ISO দিয়ে end-to-end | বাকি — ডাউনলোড + hash যাচাইসহ, CI-তে নয় |

নিয়ম: নতুন fixture যোগ করলে (ক) জেনারেটর স্ক্রিপ্টে যোগ করা,
(খ) MANIFEST পুনরায় তৈরি করা, (গ) `fixtures.rs`-এ test লেখা,
(ঘ) আসল ISO কখনো repo-তে কমিট নয় (বড় ফাইল; CI-তে ডাউনলোড নয় —
পরীক্ষকের মেশিনে রাখা)।
