# Group 3 — ১০টি Agent Run-এর রিপোর্ট

> তারিখ: 2026-12-24 | Group 3 (Agent 1–10) | KalaBoot
> নিয়ম মানা হয়েছে: budget ০, real-disk write হয়নি, signing/publish/
> push করা হয়নি, কোনো paid কিছু নয়, আসল ISO ডাউনলোড করা হয়নি।

## সারসংক্ষেপ

| # | Agent | ফলাফল | অবস্থা |
|---|---|---|---|
| 1 | Penetration Test | Threat model — 8টি আক্রমণের পথ (T1–T8), প্রতিরোধের তালিকা | ✅ সম্পন্ন |
| 2 | Supply Chain | 88 প্যাকেজের লাইসেন্স যাচাই (77টি স্থানীয়ভাবে, 0 GPL dep) | ✅ সম্পন্ন (RUSTSEC চেক বাকি) |
| 3 | UEFI | GPT/UEFI/Secure Boot কোড যাচাই, 2টি ফাঁক পাওয়া | ✅ সম্পন্ন |
| 4 | Error Message | 7টি error + CLI বার্তার বাংলা/ইংরেজি draft | ✅ সম্পন্ন |
| 5 | Log | `LogLevel` + `format_log_line` কোডে যোগ, test পাস | ✅ সম্পন্ন |
| 6 | VM Lab | QEMU+OVMF + GitHub Actions procedure | ✅ সম্পন্ন (VM চালানো হয়নি — G46 বাকি) |
| 7 | Test Data | Fixture জেনারেটর + 6 fixture + 6 Rust test — **সব পাস** | ✅ সম্পন্ন |
| 8 | Press & Launch | বাংলা + ইংরেজি announcement draft | ✅ সম্পন্ন (প্রকাশ হয়নি) |
| 9 | Donation & Sponsorship | GitHub Sponsors draft (free) | ✅ সম্পন্ন (অ্যাকাউন্ট খোলা হয়নি) |
| 10 | OS Update Watch | নজরদারির পদ্ধতি + চেকলিস্ট + watch log | ✅ সম্পন্ন |

**১০টির মধ্যে ১০টিই run হয়েছে।** সবগুলোর ফলাফল (doc/code/test) তৈরি হয়েছে।

## প্রতিটা agent কী করলো

### Agent 1 — Penetration Test
`docs/60-agents-run/group-3/01-pentest-threat-model.md` — `disk.rs`,
`write.rs`, `iso.rs`, `hash.rs`, `secureboot.rs`, `net.rs` পড়ে 8টি
আক্রমণের পথ বিশ্লেষণ: ভুল disk-এ লেখা (CRITICAL), ক্ষতিকর ISO (HIGH),
hash bypass (HIGH), revoked bootloader (HIGH), ভুয়া আপডেট (MEDIUM),
elevation (MEDIUM), BadUSB (LOW, scope-এর বাইরে), log-এ তথ্য ফাঁস (LOW)।
প্রতিটির বর্তমান প্রতিরোধ যাচাই করা হয়েছে + বাকি ফাঁক লেখা হয়েছে।

### Agent 2 — Supply Chain
`docs/60-agents-run/group-3/02-supply-chain-report.md` — `Cargo.lock`-এর
**88টি** প্যাকেজের লাইসেন্স স্থানীয় registry cache থেকে যাচাই: 77টি
যাচাই হয়েছে, সব permissive (MIT/Apache-2.0 পরিবার); **কোনো GPL/LGPL
dependency নেই**। 11টি যাচাই হয়নি (3টি workspace crate = GPL-3.0-only,
জানা; 8টি Windows-শুধু crate, Linux cache-এ নেই)। পূর্ণ 88-সারির টেবিল
রিপোর্টে আছে। সীমা: `cargo-audit` নেই বলে RUSTSEC advisory চেক হয়নি;
পুরনো SBOM (82 প্যাকেজ) বনাম বর্তমান lock (88) — SBOM আপডেট বাকি।

### Agent 3 — UEFI
`docs/60-agents-run/group-3/03-uefi-boot-path.md` — GPT লেখা
(`write_gpt`: GUID, CRC-32, 1 MiB alignment), El Torito শনাক্তকরণ,
Secure Boot revocation, UEFI:NTFS split যাচাই। 2টি ফাঁক পাওয়া: (ক) disk
GUID fixed — প্রতি USB-তে একই GUID; (খ) El Torito section-header entry
পার্স হয় না। Boot চেকলিস্ট (8টি) লেখা হয়েছে।

### Agent 4 — Error Message
`docs/60-agents-run/group-3/04-error-messages.md` — `KalabootError`-এর
7টি variant + CLI বার্তার তালিকা, প্রতিটির বাংলা ও ইংরেজি
ব্যবহারকারী-বান্ধব draft ("কী হয়েছে + কেন + কী করবেন")। সুপারিশ:
স্থায়ী error কোড (KB-E**) যোগ করা, draft-গুলো `locales.rs`-এ তোলা।

### Agent 5 — Log
`docs/60-agents-run/group-3/05-logging.md` + **আসল কোড পরিবর্তন**:
`crates/kalaboot-core/src/log.rs`-এ `LogLevel` (Debug/Info/Warning/Error,
severity order) ও `format_log_line()` যোগ করা হয়েছে, `lib.rs`-এ export
সহ, নতুন unit test 2টি। `cargo test -p kalaboot-core --lib log::` —
**4 passed, 0 failed**।

### Agent 6 — VM Lab
`docs/60-agents-run/group-3/06-vm-lab-procedure.md` — QEMU+OVMF পদ্ধতি
(test image বানানো, UEFI VM, boot যাচাই, SeaBIOS legacy পথ),
`.github/workflows/windows-gui-test.yml`-এর সীমা ও সুপারিশ, Linux CLI
পরীক্ষা। **VM চালানো হয়নি** — G46 অনুমোদন ও QEMU/OVMF-সহ মেশিন বাকি।

### Agent 7 — Test Data
- `scripts/gen-test-fixtures.py` (Python stdlib মাত্র) + 6টি fixture
  (`crates/kalaboot-core/tests/fixtures/`, MANIFEST.json-এ SHA-256 সহ)
  + `crates/kalaboot-core/tests/fixtures.rs` (6টি test)।
- `cargo test -p kalaboot-core --test fixtures` — **6 passed, 0 failed**
  (2026-12-24 00:50-এর run-এ)। আসল ISO ডাউনলোড করা হয়নি।

### Agent 8 — Press & Launch
`docs/60-agents-run/group-3/08-press-launch.md` — বাংলা + ইংরেজি
announcement draft (শিরোনাম, ফিচার, Rufus-এর প্রতি কৃতজ্ঞতা নোট) +
প্রকাশের চেকলিস্ট। **প্রকাশ করা হয়নি** — v1.0 release + repo push বাকি।

### Agent 9 — Donation & Sponsorship
`docs/60-agents-run/group-3/09-donation-sponsorship.md` — GitHub
Sponsors (free) প্রধান পথ, `FUNDING.yml` draft, tier উদাহরণ, টাকার
স্বচ্ছ ব্যবহারের প্রতিশ্রুতি। **কোনো অ্যাকাউন্ট খোলা হয়নি।**

### Agent 10 — OS Update Watch
`docs/60-agents-run/group-3/10-os-update-watch.md` — নজর রাখার 6টি উৎস,
নতুন Windows ISO এলে 7-ধাপের চেকলিস্ট, Rufus upstream বদলের চেকলিস্ট,
watch log (এখনো কোনো চেক হয়নি)। কোনো cron/webhook বসানো হয়নি।

## কোড পরিবর্তন (সংক্ষেপ)
- `crates/kalaboot-core/src/log.rs` — `LogLevel`, `format_log_line`, 2টি test।
- `crates/kalaboot-core/src/lib.rs` — নতুন items export।
- `crates/kalaboot-core/tests/fixtures.rs` — নতুন, 6টি test।
- `scripts/gen-test-fixtures.py` — নতুন।
- `crates/kalaboot-core/tests/fixtures/` — 6টি fixture + MANIFEST.json।
- `crates/kalaboot-core/src/locfile.rs:418` — এক লাইনের কম্পাইল ফিক্স
  (`let Some((key, value))` → `let (Some(key), Some(value))`) — অন্য
  agent-এর যোগ করা ফাইলে ছিল; না সারালে crate কম্পাইলই হতো না।

## গুরুত্বপূর্ণ সতর্কতা — সমান্তরাল এডিটের সংঘর্ষ
এই run-এর সময় অন্য group-এর agent-রাও একই `kalaboot-core` ট্রি এডিট
করছিল। এর ফলে:
- মাঝে `locfile.rs` (কম্পাইল এরর), `net.rs`, `crash_safety.rs`,
  `filesystem.rs` সাময়িকভাবে ভেঙেছিল; একটি run-এ lib test-এ 255 passed
  / 1 failed (`locfile` test) হয়েছিল।
- আমার fixture test (6 passed) ও log test (4 passed) — ট্রি সাময়িকভাবে
  ঠিক থাকার সময় পাস করেছে (00:50)।
- **রিপোর্ট লেখার মুহূর্তে ট্রি আবার কম্পাইল হয় না** — অন্য agent-এর
  চলমান `rsa` কাজে `pe_sha1` পাওয়া যাচ্ছে না, `RsaPublicKey`-র method
  মিলছে না (4টি error)। এগুলো আমার কোড নয়; আমি সারাইনি, কারণ সেই
  agent-এর কাজ চলমান।
- সুপারিশ: group-গুলোর একই crate-তে একসঙ্গে এডিট না করা, বা পরের group
  run-এর আগে `cargo test -p kalaboot-core` সবুজ আছে কিনা যাচাই করা।

## কী বাকি (সব agent মিলিয়ে)
1. G46 অনুমোদন → VM-এ real-disk write + OVMF boot পরীক্ষা (Agent 1, 3, 6)।
2. RUSTSEC advisory চেক (`cargo audit` CI-তে) + SBOM আপডেট 82 → 88 (Agent 2)।
3. Disk GUID random করা; El Torito section-header পার্স (Agent 3)।
4. Error কোড (KB-E**) কোডে যোগ + draft বার্তা `locales.rs`-এ তোলা (Agent 4)।
5. GUI log-এ `format_log_line` ব্যবহার; header timestamp RFC 3339-এ (Agent 5)।
6. QEMU/OVMF-সহ মেশিন + Windows ISO + repo push হলে CI প্রথম run (Agent 6)।
7. ভবিষ্যতের fixture (NTFS-split, multi-boot-entry, Joliet, corrupt GPT) (Agent 7)।
8. v1.0 release + repo push হলে press draft প্রকাশ (Agent 8)।
9. GitHub Sponsors চালু (ব্যবহারকারী নিজে) + `FUNDING.yml` (Agent 9)।
10. প্রথম OS update watch চেক (Agent 10)।

## ফাইল তালিকা
- `docs/60-agents-run/group-3/01-pentest-threat-model.md`
- `docs/60-agents-run/group-3/02-supply-chain-report.md`
- `docs/60-agents-run/group-3/03-uefi-boot-path.md`
- `docs/60-agents-run/group-3/04-error-messages.md`
- `docs/60-agents-run/group-3/05-logging.md`
- `docs/60-agents-run/group-3/06-vm-lab-procedure.md`
- `docs/60-agents-run/group-3/07-test-data-plan.md`
- `docs/60-agents-run/group-3/08-press-launch.md`
- `docs/60-agents-run/group-3/09-donation-sponsorship.md`
- `docs/60-agents-run/group-3/10-os-update-watch.md`
- `scripts/gen-test-fixtures.py`
- `crates/kalaboot-core/tests/fixtures.rs`
- `crates/kalaboot-core/tests/fixtures/` (6 fixture + MANIFEST.json)
