# P0/P1 ফাঁক ঠিক করার রিপোর্ট — KalaBoot

- তারিখ: ২০২৬-১২-২৪
- ভিত্তি: ১০০-agent run রিপোর্ট (`docs/100-agents-run-report.md`) — "কী বাকি" অংশের ১–৩ নম্বর
- নীতি মানা হয়েছে: সব automatically, কোনো প্রশ্ন ছাড়া। Real-disk write ০টি, signing ০টি, publish/push ০টি, খরচ ০ টাকা। সব টেস্ট temp ফাইল/image-এ — আসল USB/disk ছোঁয়া হয়নি। নতুন portable exe বানানো হয়নি।

## যাচাই — চূড়ান্ত ফল

| যাচাই | ফল |
|---|---|
| `cargo test --workspace` | **৫০১ পাস, ০ ফেল** (আগে ৪৯২ → **+৯টি নতুন টেস্ট**) |
| `cargo fmt --check` | পাস |
| `cargo clippy --workspace --all-targets` | **০ error** (warning আছে, সব আগের কোডের; আমার নতুন কোডের ২টি warning ধরা পড়ে ঠিক করা হয়েছে) |
| `cargo check --target x86_64-pc-windows-gnu` | **০ error** |

## ১. cregex repeat cap (P0) ✅ ঠিক হয়েছে

**কী ছিল:** `compile("a{999999999999}")` ~১৬০ GiB অ্যালোকেট করে প্রসেস abort (SIGABRT) করতো।

**কী বদলালো** (`crates/kalaboot-core/src/cregex.rs`):
- `MAX_REPEAT = 1000` — একটা `{n}`/`{n,}`/`{n,m}`-এ ১০০০-এর বেশি repeat হলে পুরো প্যাটার্নটাই reject হয় (`compile` → `None`, clean error, abort নয়)।
- `MAX_PROGRAM_INSTRUCTIONS = 100_000` — nested repeat-এর বিরুদ্ধে দ্বিতীয় স্তরের সুরক্ষা: `(a{1000}){1000}`-এর মতো প্যাটার্ন per-interval cap পেরোয় না, কিন্তু ১০⁶ instruction বানায় — সেটাও `None` হয়।
- `count_instructions()` এখন saturating গুণ/যোগ করে — overflow-তে panic/wrap হয় না।

**Rufus-এর সঙ্গে মিল:** যাচাই করে দেখা গেছে Rufus-এর `cregex_parse.c`-এ **কোনো cap-ই নেই** (`parse_interval` plain `int`-এ জমায়) — অর্থাৎ এটা Rufus-এর বাগ, port-এ inherit হয়েছিল। Cap বসানো ইচ্ছাকৃত safety divergence, কোডে ও ডক-এ লেখা আছে।

**প্রমাণ:** নতুন টেস্ট `cregex::tests::huge_repeat_is_rejected_not_abort` — `a{999999999999}`, `a{1000000}`, `a{0,999999999999}`, `a{1001}`, `(a{1000}){1000}` সব `None`; সীমায় `a{1000}` কম্পাইল হয় ও মেলে।

## ২. Legacy BIOS mbr.rs (P0) ✅ ঠিক হয়েছে

**কী ছিল:** প্রথম ৪৪৬ বাইট কেউ লিখতো না — পরিকল্পিত `mbr.rs` ফাইলটিই ছিল না, `write_mbr()` বাইট 0..446 শূন্য রাখতো। ISO mode + MBR + BIOS USB boot করতো না।

**কী বদলালো:**
- **নতুন ফাইল `crates/kalaboot-core/src/mbr.rs`** — Rufus `src/ms-sys/br.c` + `src/ms-sys/inc/mbr_*.h`-এর 1:1 port।
  - **১৮টি টেমপ্লেট byte-for-byte** — spec-এর ১১টি (Rufus, Syslinux, Win7, Vista, 2000, Kolibri, GRUB2, Rufus-msg, Grub4DOS, ReactOS, Zero) + ms-sys-এর বাকি ৫টি (DOS, DOS-F2, Win95B, Syslinux-GPT, ISOLINUX)। কিছু বাদ দেওয়া হয়নি। স্বতন্ত্র স্ক্রিপ্ট দিয়ে যাচাই করা হয়েছে: ১৮/১৮টি reference header-এর সঙ্গে byte-for-byte মেলে।
  - `MbrKind` enum (১৬টি), `write_mbr_boot_code()` (offset 0-এ টেমপ্লেট + `0x1FE`-তে `0x55AA`; পার্টিশন টেবিল 446..510 ও disk signature 440..443 ছোঁয় না), `write_mbr_boot_code_file()`, `analyze_mbr()` (Rufus `AnalyzeMBR`/`known_mbr[]` ক্রমে detection — GRUB 2.0-র ছড়ানো fragment ও ISOLINUX-এর দুই-অঞ্চল নিয়মসহ)।
  - Win95B দুই খণ্ডে লেখা হয় (0..0xDA ও 0xE0..0x1B8) — মাঝের ৬ বাইট ms-sys-ও লেখে না।
- **Wire করা হয়েছে:**
  - `iso_mode.rs` — MBR শাখায় `write_mbr()`-এর পরেই `write_mbr_boot_code_file(..., MbrKind::Win7)`। এটা Rufus-এর fallback শাখা (`format.c` `windows_mbr:`): KalaBoot-এ এখনো ISO bootloader detection (`img_report` সমতুল্য) নেই, তাই সব BIOS ISO-তে Win7 MBR যায় — সেটা active partition-এর PBR chain-load করে।
  - `format/mod.rs` `write_gpt_partitions()` — protective MBR-এ এখন Rufus-এর বার্তা-MBR (432 বাইট, `format.c:779`) লেখা হয়, শূন্য নয়।
- `NOTICE`-এ ms-sys (Henrik Carlqvist) কৃতিত্ব যোগ করা হয়েছে। spec-এ চিহ্নিত ভুল ডক শোধরানো হয়েছে: `docs/port-fidelity-audit.md`-এর ms-sys লাইন ও `format_ext.rs`-এর module doc ("WriteMBR শুধু পার্টিশন টেবিল" স্পষ্ট করা)।

**সৎ সীমা (spec থেকে যেখানে সরে আসা হয়েছে):**
- Spec বলেছিল disk signature "কখনো ছোঁয় না" — কিন্তু Rufus-এর `write_zero_mbr` ৪৪৬ বাইট পুরোটা লেখে, signature-সহ শূন্য করে। Rufus-কেই অনুসরণ করা হয়েছে (`Zero` ব্যতিক্রম, কোডে লেখা আছে)।
- DOS-F2 ও ISOLINUX-এর ms-sys-এ writer নেই (শুধু detection) — লিখতে গেলে clean `NotSupported` error দেয়।
- `*_0x1b8` অ্যারে (৬ বাইট করে) port করা হয়নি — `br.c` সেগুলো কখনো পড়ে না।

**প্রমাণ:** ৫টি নতুন `mbr` টেস্ট (টেমপ্লেট দৈর্ঘ্য; ১৪টি kind-এর write→detect roundtrip, sentinel দিয়ে পার্টিশন টেবিল/signature অপরিবর্তিত যাচাই; detection-only kind; অজানা/ছোট image; `write_mbr` + boot code-এ entry অক্ষত) + নতুন `iso_mode_bios_writes_mbr_boot_code` টেস্ট (BIOS-only test ISO → sector 0-এ Win7 MBR, active flag, FAT32 ফাইল কপি ঠিক) + `partition.rs`-এ protective MBR বার্তা-কোড assertion। সব temp ফাইলে।

## ৩. basename_only() পাথ ফাঁস (P1, privacy) ✅ ঠিক হয়েছে

**কী ছিল:** `crates/kalaboot-core/src/audit.rs:123` — Linux-এ `C:\Users\jubayer\x.iso` পুরোটা audit log-এ যেত (ব্যবহারকারীর নামসহ), কারণ `Path::file_name` Linux-এ `\`-কে separator ধরে না।

**কী বদলালো:** সব প্ল্যাটফর্মে `/` ও `\` দুটোই separator ধরে শেষ non-empty অংশ নেওয়া হয়। `C:\Users\jubayer\x.iso` → `x.iso`।

**প্রমাণ:** নতুন unit টেস্ট `basename_only_strips_windows_paths_on_any_platform` (Windows পাথ, mixed separator, trailing separator, UNC) + `g5_security.rs`-এর gap-pin করা টেস্টটি fix-assert করা টেস্টে বদলানো হয়েছে (`g5_audit_windows_path_no_longer_leaks`)।

## ৪. SBOM আবার বানানো (P1) ✅ ঠিক হয়েছে

**কী ছিল:** SBOM-এ ৮২ component, Cargo.lock-এ ১১১ প্যাকেজ — `flate2`, `rsa`, `rand`, `sha1` সহ ৩১টি ছিল না।

**কী বদলালো:** `scripts/generate-sbom.py` আবার চালানো হয়েছে — এখন **SBOM ১১৫ / Cargo.lock ১১৫, missing ০**; `flate2`, `rsa`, `rand`, `sha1` সব আছে। `docs/sbom.md` ও `docs/kalaboot-sbom.cyclonedx.json` হালনাগাদ। স্ক্রিপ্ট নিজে ঠিক ছিল — পুরনো SBOM-টা পুরনো lock থেকে বানানো হয়েছিল (stale), তাই শুধু পুনর্নির্মাণেই মিটেছে। স্ক্রিপ্টের পুরনো "(ধাপ ৩)" লেবেলটাও সরানো হয়েছে যাতে পরের বার stale না থাকে। লাইসেন্স বণ্টন: `MIT OR Apache-2.0` ৬৯, `Apache-2.0 OR MIT` ১২, `MIT` ৮, `GPL-3.0-only` ৩ (workspace), `NOT-VERIFIED-LOCALLY` ৯ (Windows-target-only crate, আগের মতোই CI Syft-এর অপেক্ষায়)।

**প্রমাণ:** `g5_sbom_ci.rs`-এর gap-pin করা টেস্টটি completeness-require করা টেস্টে বদলানো হয়েছে (`g5_sbom_covers_all_lock_packages`) — SBOM সংখ্যা lock-এর সঙ্গে না মিললে বা `flate2`/`rsa`/`rand`/`sha1` না থাকলে টেস্ট ফেল করবে।

## ৫. GPT overlap যাচাই (P1) ✅ ঠিক হয়েছে

**কী ছিল:** `write_gpt_partitions` overlapping পার্টিশন যাচাই করতো না।

**কী বদলালো** (`crates/kalaboot-core/src/format/mod.rs`): কিছু লেখার আগেই সব জোড়া রেঞ্জ পরীক্ষা করা হয় (inclusive দুই প্রান্ত); overlap পেলে clean `NotSupported` error — "GPT partitions {j} (...) and {i} (...) overlap — refusing to write"।

**প্রমাণ:** নতুন টেস্ট `gpt_rejects_overlapping_partitions` — আংশিক overlap, পুরো containment, একটিমাত্র LBA ভাগাভাগি — তিনটেই reject; পাশাপাশি (touching, overlap নয়) লেখা যায় ও entry ঠিক থাকে।

## Stretch: lock().unwrap() — ছোঁয়া হয়নি

সংখ্যা এখনো **৮৪টি** (`grep -rn "lock().unwrap()"` — আগের মতোই)। ঝুঁকি থাকতে পারে বলে এই run-এ কমানো হয়নি; আলাদা সাবধানে করার কাজ।

## কী বাকি থাকলো (এই run-এর বাইরে)

- **Threading JoinHandle / দ্বৈত-write** (`app.rs`/`state.rs`) — আলাদা বড় কাজ, ছোঁয়া হয়নি।
- **FR-13 NTFS chain** — `uefi-ntfs.img` bundle করা হয়নি, `data_ntfs_formatted: false`, `bootloader_present: false` আগের মতোই।
- **ISO download resume** (Range/206) — পরিকল্পনা আছে, implementation হয়নি।
- **GUI wiring** — settings load, Settings dialog, tutorial overlay, audit event, kill-switch চেক বাকি।
- **ISO bootloader detection** — MBR kind নির্বাচন এখন সব BIOS ISO-তে Rufus fallback (Win7); Syslinux/GRUB2/ReactOS/KolibriOS ISO শনাক্ত করে তাদের MBR লেখা বাকি।
- **যাচাই বাকি:** আসল Windows-এ GUI চালানো, VM-এ Legacy BIOS (SeaBIOS) boot পরীক্ষা, CI প্রথম run, ARM64 ডিভাইসে smoke test, trademark আনুষ্ঠানিক খোঁজ।

## বদলানো ফাইল

- `crates/kalaboot-core/src/cregex.rs`, `src/audit.rs`, `src/format/mod.rs`, `src/iso_mode.rs`, `src/format_ext.rs` (ডক), `src/lib.rs`
- নতুন: `crates/kalaboot-core/src/mbr.rs`
- টেস্ট: `tests/g5_security.rs`, `tests/g5_sbom_ci.rs`, `tests/partition.rs`
- `docs/kalaboot-sbom.cyclonedx.json`, `docs/sbom.md`, `scripts/generate-sbom.py`, `NOTICE`, `docs/port-fidelity-audit.md`
