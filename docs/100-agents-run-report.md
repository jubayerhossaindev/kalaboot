# ১০০টি Agent Run রিপোর্ট — KalaBoot

- তারিখ: ২০২৬-১২-২৪
- কাজ: ১০০টি agent RUN করা — ৬০টি নতুন agent + আগের ৮৭টির মধ্যে ৪০টি
- মোট agent: ১৪৭টি কার্ডের মধ্যে ১০০টি
- পদ্ধতি: ৫টি গ্রুপে ভাগ করে সমান্তরালে চালানো (প্রতি গ্রুপে ২০টি agent), প্রতিটা গ্রুপের ফাইল-মালিকানা আলাদা — আগেরবারের শিক্ষা (৬০-agent run-এ সমান্তরাল edit-এ গাছ অস্থিতিশীল হয়েছিল) মেনে
- চূড়ান্ত যাচাই (coordinator নিজে চালিয়েছে): `cargo test --workspace` **৪৯২ পাস, ০ ফেল** — গাছ স্থিতিশীল ✅

## সারসংক্ষেপ

| গ্রুপ | Agent | Run হয়েছে |
|---|---|---|
| Group 1 — Crash/Disk/USB + ISO/Installer/FAQ | ২০টি | ২০টি |
| Group 2 — Security/VM/Test + Secure Boot/Quality | ২০টি | ২০টি |
| Group 3 — UI/Settings/Flags + Domain/Docs/ARM | ২০টি | ২০টি |
| Group 4 — Product/PRD/Design/Spike/Build/Core | ২০টি | ২০টি |
| Group 5 — Windows GUI/QA/Security/Release/Platform | ২০টি | ২০টি |
| **মোট** | **১০০টি** | **১০০টি** |

**১০০টির মধ্যে ১০০টিই run হয়েছে।**

## চূড়ান্ত test ফলাফল (coordinator-এর নিজের run)

| অংশ | পাস | ফেল |
|---|---|---|
| kalaboot-core lib | ৩৪১ | ০ |
| kalaboot-windows lib | ৭৭ | ০ |
| kalaboot-cli integration | ৫ | ০ |
| core integration (core_api ৩, crash_safety ৭, filesystem ৭, fixtures ৬, partition ৮, g5_* ৩৮, অন্যান্য) | ৬৯ | ০ |
| **মোট** | **৪৯২** | **০** |

## Group 1 — Crash/Disk/USB + ISO/Installer/FAQ (২০/২০)

- `cargo check -p kalaboot-core` ✅ পাস। শুধু অনুমোদিত ফাইল ছোঁয়া হয়েছে (`speed.rs`, `crash_safety.rs`, `partition.rs`, `filesystem.rs`)।
- **নতুন P0 বাগ ধরা পড়েছে:** `compile("a{999999999999}")` ~১৬০ GiB অ্যালোকেট করে প্রসেস abort (SIGABRT) করে — repeat cap নেই। ফিক্স `cregex.rs` এডিট লাগে বলে এই run-এ হয়নি, নথিভুক্ত আছে।
- **exFAT P1 বন্ধ:** সিদ্ধান্ত — exFAT native writer নয়, NTFS-এর মতো OS পথ (fmifs `FormatEx`); টেস্টে pin করা হয়েছে। FAT32 ৪ GiB নিয়মও pin করা।
- USB Speed Test: GUI wiring core-এ pin করা (`SpeedTestPhase`, `SpeedTestUiState`, progress callback); speed টেস্ট ৫ → ৯টি।
- Disk Health: S.M.A.R.T. live read আসলে আছে (`read_smart_data` Windows + SG_IO Linux) — আগের ভুল সংশোধন।
- Partition: GPT GUID deterministic pin করা; **নতুন ফাঁক:** `write_gpt_partitions` overlapping পার্টিশন যাচাই করে না।
- Firmware: `use_local_dbx` stub নয়, `parse_dbx` সব signature list পড়ে — Group 4-এর দাবির সঙ্গে অমিল, মীমাংসা বাকি।
- Installer/Website: NSIS স্ক্রিপ্ট draft (`kalaboot.nsi`) ও GitHub Pages HTML draft (`index.html`) লেখা — build/প্রকাশ হয়নি।
- FAQ: আগের ২৪টি গুনে যাচাই (১২+১২), নতুন ৬+৬ যোগ করে মোট ৩৬টি।
- ISO Download: FIDO + SHA-256 আছে; **resume (Range/206) নেই** — ৫ ধাপের implementation পরিকল্পনা লেখা।
- বিস্তারিত: `100-agents-run/group-1.md` + `100-agents-run/group-1/`

## Group 2 — Security/VM/Test + Secure Boot/Quality (২০/২০)

- `cargo check -p kalaboot-core` ✅, `cargo check -p kalaboot-windows` ✅ পাস।
- **P0 ঠিক হয়েছে ৩টি (+ ১টি P0-স্তরের ঝুঁকি):**
  1. **dialogs.rs null dereference** — ৯টি unchecked site + `run_modal`-এ `Box::from_raw(null)`; `dialog_data_mut` helper + early-return; `run_modal` এখন `Option<Box<DialogData>>`।
  2. **DBX malformed-list** — ভাঙা trailing list আগের revoked hash মুছে দিতো; এখন fail-closed (`break` করে আগের hash থাকে)।
  3. **ZIP-bomb decode** — decode-টাই অসীম ছিল; এখন `take()`-bounded decode + 64 MiB/entry + 512 MiB মোট cap + `TooLarge` error; regression টেস্ট ১১০ সেকেন্ড থেকে ০.৬৬ সেকেন্ডে।
  4. **WIM chunk-count bound** — crafted header দিয়ে multi-GiB allocation; এখন `size_in_wim`-এ বাঁধা + incremental SHA-1।
- Supply Chain: `Cargo.lock`-এর **১১৫টি** প্যাকেজের সব যাচাই — **GPL dependency ০**।
- বাকি (স্কোপের বাইরে ছিল বলে হয়নি): Threading JoinHandle/দ্বৈত-write কোড ফিক্স (`app.rs`/`state.rs` অনুমোদিত ফাইলে ছিল না); `lock().unwrap()` ৫৭ থেকে বেড়ে **৮৪** হয়েছে; WUE ফাঁক, `rust-toolchain.toml` + CI; VM boot test হয়নি (QEMU নেই); Spanned WIM এখনো `Unsupported`।
- সংশোধন: Group 4-এর "WIM extract/split/apply নেই" দাবিটি ভুল ছিল — তিনটিই আগেই ছিল।
- বিস্তারিত: `100-agents-run/group-2.md` + `100-agents-run/group-2/`

## Group 3 — UI/Settings/Flags + Domain/Docs/ARM (২০/২০)

- `cargo check -p kalaboot-core` ✅ পাস। শুধু অনুমোদিত ৩ ফাইলে code (`settings.rs`, `feature_flags.rs`, `audit.rs`), নতুন টেস্ট ৯টি।
- **Legacy BIOS ফাঁক — উত্তর মিলেছে, কোড দিয়ে মেটেনি:** প্রথম ৪৪৬ বাইট কেউ লেখে না। Rufus-এ লেখে `WriteMBR()` → ms-sys `write_*_mbr()` → ১১টি `mbr_*.h` টেমপ্লেট। KalaBoot-এ পরিকল্পিত `mbr.rs` ফাইলটিই নেই, `write_mbr()` বাইট 0..446 শূন্য রাখে। পরিণতি P0: ISO mode + MBR + BIOS USB boot করবে না (DD mode ও GPT/UEFI ঠিক আছে)। পূর্ণ port spec `19-legacy-bios.md`-এ আছে।
- **ARM — বড় অগ্রগতি:** `aarch64-pc-windows-msvc` target ইনস্টল করা হয়েছে; **তিন crate-ই (core, CLI, GUI) ARM64 `cargo check` পাস** করেছে। CI draft তৈরি। বাকি: ARM64 ডিভাইসে smoke test।
- Performance: CLI binary নতুন করে মেপে **0.994 MiB** (আগে 0.861 — বেড়েছে, তবু বাজেটের ১০ ভাগের ১ ভাগ), RSS 11.35 MiB — সব বাজেট ✅।
- Domain: এখনো নিশ্চিত করা যায়নি (DNS sinkhole; RDAP 404 খালি body); Trademark: সংঘাতের প্রমাণ মেলেনি, কিন্তু আনুষ্ঠানিক খোঁজ (USPTO/EUIPO/DPDT/WIPO) বাকি।
- GUI wiring এখনো বাকি — সঠিক জায়গা চিহ্নিত হয়েছে (`app.rs:213`-এ theme হার্ডকোড `System`)।
- বিস্তারিত: `100-agents-run/group-3.md` + `100-agents-run/group-3/`

## Group 4 — Product/PRD/Design/Spike/Build/Core (২০/২০)

- কোনো `.rs` ফাইল এডিট করা হয়নি — শুধু যাচাই + docs।
- **প্রতিযোগীদের version web search দিয়ে যাচাই (২০২৬-১২-২৪):** Rufus **4.16** (১৭ নভেম্বর ২০২৬, ১.৯ MB), Ventoy **1.1.19** (৪ ডিসেম্বর ২০২৬, bug-fix only), balenaEtcher **2.1.12** (৭ ডিসেম্বর ২০২৬) — Phase 5-এর তথ্যের সঙ্গে সব মিলেছে।
- **বাজেট ০ টাকা বহাল**, **GO সিদ্ধান্ত বহাল (শর্তসহ)**।
- **Core-এ GUI dependency নেই — নিশ্চিত**; **CLI core-কেই ডাকে — নিশ্চিত** (`--yes` দিলেও system disk-এ লেখা হয় না)।
- পাওয়া ফাঁক: (১) **FR-13 (NTFS + UEFI:NTFS) আংশিক — সবচেয়ে বড় ফাঁক:** split GPT+ESP লেখে, কিন্তু `data_ntfs_formatted: false` ও `bootloader_present: false` (`uefi-ntfs.img` bundle করা হয়নি); (২) PRD এখনো "Draft" — finalization pass বাকি; (৩) অনুমোদিত UI ছবিতে নিষিদ্ধ সবুজ আছে — টোকেন `#0B6E2F`-ই চূড়ান্ত; (৪) `production-ready-report.md`-এ test সংখ্যা ৮৩ লেখা — পুরনো; (৫) Windows-এ আসল যাচাই হয়নি, GitHub repo-ও এখনো নেই, CI চলেনি।
- বিস্তারিত: `100-agents-run/group-4.md` + `100-agents-run/group-4/`

## Group 5 — Windows GUI/QA/Security/Release/Platform (২০/২০)

- **নতুন test: ৭টি ফাইল, ৩৮টি টেস্ট — ৩৮টিই পাস** (`crates/kalaboot-core/tests/g5_*.rs`)।
- Safety gate শক্ত: `is_safe_target` matrix, unsafe target-এ `write_dd` প্রত্যাখ্যান, write→verify roundtrip, tamper-এ verify ব্যর্থ, cancel — সব পাস।
- i18n সম্পূর্ণ: ১৪০টি UI key-তে en ও bn-এর key-set হুবহু এক; ≥৭৫% bn স্ট্রিং বাংলা স্ক্রিপ্টে।
- Fuzz-প্রস্তুতি আছে: `fuzz/` ক্রেট (২ টার্গেট + corpus); ৬৪টি mutation-এ কোনো panic নেই, ভাঙা ISO clean `Err` দেয়।
- Secrets পরিষ্কার: কোডবেসে কোনো আসল secret নেই; CI-তে কোনো `secrets.*` নেই।
- CI/E2E workflow ঠিক আছে: fmt/clippy/test/build/audit/SBOM + Windows GUI launch smoke; workflow-এ কোনো disk-write কমান্ড নেই।
- **২টি আসল ঘাটতি (টেস্টে পিন করা, ফিক্স করা হয়নি — source এডিট নিষেধ ছিল):** (১) **SBOM অসম্পূর্ণ:** SBOM-এ ৮২টি component, Cargo.lock-এ ১১১টি প্যাকেজ — `flate2`, `rsa`, `rand`, `sha1` সহ **৩১টি প্যাকেজ SBOM-এ নেই**; (২) **`basename_only()` Linux-এ Windows পাথ ফাঁস করে:** `C:\Users\jubayer\x.iso` পুরোটাই audit log-এ যায় (ব্যবহারকারীর নামসহ)।
- বিস্তারিত: `100-agents-run/group-5.md` + `100-agents-run/group-5/` + `crates/kalaboot-core/tests/g5_*.rs`

## গাছের অবস্থা — আগেরবারের সঙ্গে তুলনা

- আগের ৬০-agent run-এর পর গাছ অস্থিতিশীল ছিল (`cargo test --workspace` কম্পাইল হতো না)।
- এবার ফাইল-মালিকানা আলাদা করে দেওয়ায় গাছ স্থিতিশীল আছে: **`cargo test --workspace` ৪৯২ পাস, ০ ফেল** (coordinator নিজে চালিয়েছে)।

## কী বাকি (অগ্রাধিকার ক্রমে)

1. **P0:** Legacy BIOS boot code (প্রথম ৪৪৬ বাইট) — `mbr.rs` নতুন ফাইল + ১১টি MBR টেমপ্লেট port; cregex repeat cap (১৬০ GiB allocation abort); FR-13 NTFS chain (`uefi-ntfs.img` bundle + data partition format)।
2. **P0:** Threading JoinHandle/দ্বৈত-write ফিক্স (`app.rs`/`state.rs`); `lock().unwrap()` ৮৪টি কমানো।
3. **P1:** SBOM আবার বানানো (৩১টি প্যাকেজ নেই); `basename_only()` পাথ ফাঁস ঠিক; GPT overlap যাচাই; ISO download resume (Range/206); GUI wiring (settings load, Settings dialog, tutorial overlay, audit event, kill-switch চেক)।
4. **যাচাই বাকি:** GUI আসল Windows-এ চালানো, CI প্রথম run (repo push হয়নি), G46 VM boot test, G72 signing, trademark আনুষ্ঠানিক খোঁজ, domain লাইভ যাচাই, ARM64 ডিভাইসে smoke test।
5. **নথি বাকি:** PRD finalization pass, `production-ready-report.md`-এ test সংখ্যা হালনাগাদ (৮৩ → ৪৯২)।

## সীমা মানা হয়েছে

- Real-disk write: ০টি
- Signing: ০টি
- Publish / push: ০টি
- খরচ: ০ টাকা
