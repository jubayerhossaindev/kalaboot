# Group 4 — ১০টি Agent Run Report

**তারিখ:** 2026-12-24 · **Group 4** · **বাজেট: ০** · **সীমা মানা হয়েছে:** real-disk write নয়, signing/publish/push নয়, paid কিছু নয়

> নোট: এই সাবএজেন্ট depth 2-তে চলে, তাই আলাদা child agent spawn করা যায়নি — ১০টি agent-এর কাজ একই সেশনে ধারাবাহিকভাবে করা হয়েছে, প্রতিটার ফলাফল নিচে আলাদা ফাইলে।

## প্রতিটা agent কী করলো

| # | Agent | ফলাফল | ফাইল |
|---|---|---|---|
| 1 | Secure Boot | `secureboot.rs` যাচাই; **ফাঁক পাওয়া গেছে:** DBX শুধু প্রথম signature list পড়ে (দ্বিতীয় list-এর revoked hash ধরা পড়ে না) + `use_local_dbx` স্টাব। Regression টেস্ট যোগ করা হয়েছে যা ফাঁকটি lock-in করে | `group-4/01-secure-boot.md` + `secureboot.rs` টেস্ট |
| 2 | TPM (WUE) | `wue.rs` যাচাই; 6 অপশন সঠিক, XML-escape সঠিক; **ফাঁক:** locale ছাড়া regional অপশন নীরব no-op, `amd64` হার্ডকোড, খালি-পাসওয়ার্ড account-এ সতর্কবার্তা নেই | `group-4/02-tpm-wue.md` |
| 3 | WIM/ESD | বিশ্লেষণ + design; **নতুন কোড:** `WimCompression`, `wim_header_is_esd`, `wim_split_plan` (FAT32), `FAT32_MAX_FILE_SIZE` + 2টি টেস্ট; **বড় ফাঁক:** payload extract/split/apply নেই — DISM/wimlib পথ v1.1-এ | `group-4/03-wim-esd.md` + `vhd.rs` |
| 4 | Mirror & CDN | Design লেখা: একমাত্র মাধ্যম GitHub Releases + CDN, checksum বাধ্যতামূলক, দ্বিতীয় mirror নয় | `group-4/04-mirror-cdn.md` |
| 5 | Deprecation & Sunsetting | নীতি লেখা: SemVer, 2-MINOR support window, 1-MINOR আগে ঘোষণা, `is_safe_target` কখনো বাদ নয় | `group-4/05-deprecation-sunsetting.md` |
| 6 | Memory Leak | বিশ্লেষণ; **ফিক্স করা হয়েছে:** ZIP zip-bomb pre-allocation (`zip.rs`, 16 MiB cap); **বাকি ফাঁক:** `stdfn_ext.rs` child-output unbounded `read_to_end` | `group-4/06-memory-leak.md` + `zip.rs` |
| 7 | Threading & Concurrency | যাচাই; **ঝুঁকি:** `JoinHandle` না রাখায় দ্বৈত write সম্ভব, `lock().unwrap()` 57 জায়গায় (poisoning → crash), disk TOCTOU, cancel ordering অসামঞ্জস্য | `group-4/07-threading-concurrency.md` |
| 8 | Unsafe Code Audit | 117টি `unsafe` শ্রেণিবদ্ধ; **P0:** `dialogs.rs`-এ null `DialogData` dereference (6 জায়গা) — Windows-এ কম্পাইল ছাড়া blind edit না করে ফিক্সের পথ লেখা হয়েছে | `group-4/08-unsafe-audit.md` |
| 9 | FFI | যাচাই; **ফিক্স করা হয়েছে:** `disk.rs` `volume_disk_numbers`-এ driver-দেওয়া `count` থেকে unbounded `with_capacity` (এখন returned বাইট দিয়ে clamp) | `group-4/09-ffi.md` + `disk.rs` |
| 10 | Build Reproducibility | যাচাই পদ্ধতি + চেকলিস্ট; **ফাঁক:** `rust-toolchain.toml` নেই, `SOURCE_DATE_EPOCH` নেই, দুটি-build তুলনার প্রমাণ নেই | `group-4/10-build-reproducibility.md` |

## কোড পরিবর্তন (সব `crates/kalaboot-core/src/`)

- `secureboot.rs` — নতুন টেস্ট `dbx_second_signature_list_is_not_seen_known_gap` (ফাঁকটি নথিভুক্ত)।
- `vhd.rs` — `WimCompression`, `wim_header_is_esd`, `wim_split_plan`, `FAT32_MAX_FILE_SIZE` + 2টি টেস্ট।
- `zip.rs` — DEFLATE pre-allocation cap 16 MiB (zip-bomb ফিক্স)।
- `disk.rs` — `volume_disk_numbers`-এ count clamp (FFI ফিক্স)।

## টেস্ট ফলাফল (সৎ হিসাব)

- `cargo check -p kalaboot-core --lib`: **পাস**।
- বেসলাইন (আমার কাজের আগে): lib টেস্ট **255 passed / 1 failed** (`locfile::load_locale_table_dispatch` — অন্য এজেন্টের চলমান মডিউল)।
- শেষ রান: lib টেস্ট **262 passed / 2 failed**; আমার 3টি নতুন টেস্ট **পাস**; `zip`+`write` সাবসেট **13 passed / 0 failed**। 2টি failure-ই আমার নয়: `locfile` (আগে থেকেই ভাঙা) এবং `net::std_http_transport_against_local_server` (query-string `?x=1` mismatch — অন্য এজেন্টের `net.rs` এডিট)।
- `cargo test -p kalaboot-core` (integration tests-সহ) **কম্পাইল হয় না** — `tests/`-এর অন্য গ্রুপের টেস্টগুলো এখনো নেই এমন API (`MbrAnalysis::partitions`, `drive_ext::is_fat32_fs` ইত্যাদি) চায়। এগুলো আমার ফাইল নয়; আমি ছুঁইনি।
- **সতর্কতা:** এই রানের সময় অন্য গ্রুপের এজেন্টরা একই tree-তে লিখছিল (`locfile.rs`, `net.rs`-এর mtime রানের মাঝে বদলেছে; একবার `cargo test` মাঝপথের এডিটে ভেঙেছিল, পরে আবার কম্পাইল হয়েছে)। তাই উপরের সংখ্যা এই মুহূর্তের snapshot — tree স্থিতিশীল নয়।

## কী বাকি (অগ্রাধিকার ক্রমে)

1. **P0:** Multi-list DBX walk (Agent 1)।
2. **P0:** `dialogs.rs` null-pointer ফিক্স — Windows-এ কম্পাইল করে (Agent 8)।
3. **P1:** Threading: `JoinHandle` রাখা + mutex-poisoning helper + disk TOCTOU (Agent 7)।
4. **P1:** `set_drive_layout` validated builder; `stdfn_ext.rs` child-output cap (Agents 9, 6)।
5. **P1:** ZIP-bomb regression টেস্ট লেখা (Agent 6)।
6. WUE locale সরবরাহ + ARM64 XML; WIM payload-এর জন্য DISM/wimlib design বাস্তবায়ন (v1.1)।
7. `rust-toolchain.toml` + GitHub Actions reproducible-build workflow (Agent 10)।
8. Windows VM-এ `kalaboot-windows` কম্পাইল ও GUI যাচাই — এই Linux VM-এ সম্ভব হয়নি।
9. অন্য গ্রুপের ভাঙা `tests/` ও `locfile`/`net` টেস্ট মেরামত — যার যার owner-এর কাজ; এই গ্রুপের স্কোপ নয়।
