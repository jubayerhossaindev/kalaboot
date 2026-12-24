# ৬০টি Agent Run রিপোর্ট — KalaBoot

- তারিখ: ২০২৬-১২-২৪
- কাজ: ৬০টি নতুন agent (আগে add করা) RUN করা — add নয়, run
- মোট agent: ১৪৭টি কার্ডের মধ্যে নতুন ৬০টি
- পদ্ধতি: ৬টি গ্রুপে ভাগ করে সমান্তরালে চালানো (প্রতি গ্রুপে ১০টি agent)

## সারসংক্ষেপ

| গ্রুপ | Agent | Run হয়েছে |
|---|---|---|
| Group 1 — Crash/Disk/USB | ১০টি | ১০টি |
| Group 2 — ISO/Installer/FAQ | ১০টি | ১০টি |
| Group 3 — Security/VM/Test | ১০টি | ১০টি |
| Group 4 — Secure Boot/Quality | ১০টি | ১০টি |
| Group 5 — UI/Settings/Flags | ১০টি | ১০টি |
| Group 6 — Domain/Docs/ARM | ১০টি | ১০টি |
| **মোট** | **৬০টি** | **৬০টি** |

**৬০টির মধ্যে ৬০টিই run হয়েছে।** প্রতিটা agent আসল ফলাফল (doc/code/test) তৈরি করেছে, শুধু তালিকা নয়।

## Group 1 — Crash Analytics, Video Tutorial, Screenshot, Disk Health, USB Speed Test, Firmware, Bootloader, Partition, File System, Uninstaller

- Crash Analytics: production কোডে কোনো `panic!` নেই; ৩৫টি `unwrap()` সাইট, ৪টি P1-ঝুঁকি; নতুন `tests/crash_safety.rs` — ৪টি টেস্ট পাস।
- Video Tutorial: Windows 11 bootable USB বানানোর ~৭ মিনিটের স্ক্রিপ্ট, বাংলা + English, ৮ অধ্যায়। রেকর্ডিং/ভয়েসওভার বাকি।
- Screenshot: Figma UI-র ৮টি screen-এর যাচাই তালিকা। আসল স্ক্রিনশট বাকি — Windows VM লাগবে।
- Disk Health: S.M.A.R.T. পোর্ট যাচাই + bad-block রিপোর্ট বিশ্লেষণ; ৫টি ফাঁক নথিভুক্ত।
- USB Speed Test: নতুন `src/speed.rs` মডিউল (৩১১ লাইন) — read/write পরিমাপ, verdict শ্রেণি, ৫টি টেস্ট পাস। GUI wiring বাকি।
- Firmware: Secure Boot revocation (DBX/SBAT/SVN/cert) যাচাই; ফাঁক: `use_local_dbx` stub, live firmware variable পড়া নেই।
- Bootloader: Syslinux/GRUB/UEFI বিশ্লেষণ; ফাঁক: `uefi-ntfs.img` blob নেই, ldlinux payload নেই — ওই দুই পথ এখনো বুট করবে না।
- Partition: নতুন `tests/partition.rs` — ৫টি টেস্ট পাস। ফাঁক: GPT GUID deterministic।
- File System: নতুন `tests/filesystem.rs` — ৫টি টেস্ট পাস। প্রধান ফাঁক: exFAT writer/OS ফরম্যাট পথ যাচাই হয়নি (P1)।
- Uninstaller: Portable exe-র cleanup design — কী মুছতে হবে, কী মুছবে না।
- বিস্তারিত: `60-agents-run/group-1.md` + `60-agents-run/group-1/`

## Group 2 — ISO Download, Installer, Store Listing, Website, FAQ, Issue Triage, Regression, Compatibility, Hardware, User Feedback

- ISO Download: `net.rs` যাচাই (network I/O করে না, শুধু request spec বানায়); FIDO-সমতুল্য Microsoft ISO ডাউনলোডের design, resume/SHA-256/cancel নকশা।
- Installer: Portable EXE প্রধান + NSIS (free) installer design; signing এখন নয় (বাজেট ০)।
- Store Listing: Description (EN+BN), ৮টি screenshot তালিকা, metadata draft; Store প্রকাশ v1.0-তে নয়।
- Website: GitHub Pages (free) সিদ্ধান্ত, site map, home/download পেজের content draft।
- FAQ: **২৪টি প্রশ্ন** — ১২টি বাংলা + ১২টি ইংরেজি।
- Issue Triage: ৩টি issue template, ১১টি label, P0–P3 priority, ৭টি triage নিয়ম।
- Regression: `cargo test --workspace` আসলেই চালানো হয়েছে: **২৯৭ passed, ০ failed** (core 230, windows 59, cli 5, integration 3; cargo/rustc 1.100.1) + regression plan।
- Compatibility: Windows 8/10/11 host matrix, UEFI/BIOS target matrix, ISO সামঞ্জস্য।
- Hardware: ন্যূনতম প্রয়োজন, সুপারিশকৃত USB ধরণ, bad-blocks যাচাই পদ্ধতি।
- User Feedback: No-telemetry নীতি, ৩টি free পথ (Issues/Discussions/in-app), feedback form draft।
- বাকি: কোড লেখা হয়নি (design/draft পর্যায়ে); Windows-এ test হয়নি; real hardware/VM boot test হয়নি; `libc` unused dependency warning।
- বিস্তারিত: `60-agents-run/group-2.md` + `60-agents-run/group-2/`

## Group 3 — Penetration Test, Supply Chain, UEFI, Error Message, Log, VM Lab, Test Data, Press & Launch, Donation & Sponsorship, OS Update Watch

- Penetration Test: ৮টি আক্রমণের পথ বিশ্লেষণ (ভুল disk-এ লেখা CRITICAL, ক্ষতিকর ISO, hash bypass, revoked bootloader ইত্যাদি) + প্রতিরোধের তালিকা।
- Supply Chain: `Cargo.lock`-এর ৮৮টি প্যাকেজের লাইসেন্স যাচাই — ৭৭টি স্থানীয়ভাবে যাচাই হয়েছে, সব permissive; **কোনো GPL dependency নেই**। ৮টি Windows-শুধু crate স্থানীয়ভাবে যাচাই হয়নি।
- UEFI: GPT/UEFI/Secure Boot কোড যাচাই — ২টি ফাঁক (fixed disk GUID, El Torito section-header পার্স হয় না)।
- Error Message: ৭টি error + CLI বার্তার বাংলা/ইংরেজি ব্যবহারকারী-বান্ধব draft।
- Log: আসল কোড পরিবর্তন — `LogLevel` + `format_log_line()` যোগ, ৪টি test পাস।
- VM Lab: QEMU+OVMF + GitHub Actions procedure — VM চালানো হয়নি (G46 বাকি)।
- Test Data: Fixture জেনারেটর + ৬টি synthetic fixture + ৬টি Rust test — **সব পাস**।
- Press & Launch: বাংলা + ইংরেজি announcement draft — প্রকাশ হয়নি।
- Donation: GitHub Sponsors draft (free) — অ্যাকাউন্ট খোলা হয়নি।
- OS Update Watch: নজরদারির পদ্ধতি + চেকলিস্ট — কোনো চেক এখনো হয়নি।
- বিস্তারিত: `60-agents-run/group-3.md` + `60-agents-run/group-3/`; fixture জেনারেটর: `scripts/gen-test-fixtures.py`, টেস্ট: `crates/kalaboot-core/tests/fixtures.rs`

## Group 4 — Secure Boot, TPM, WIM/ESD, Mirror & CDN, Deprecation & Sunsetting, Memory Leak, Threading & Concurrency, Unsafe Code Audit, FFI, Build Reproducibility

- আসল কোড ফিক্স ৩টি: (১) `zip.rs`-এ ZIP zip-bomb — header-দাবিকৃত আকারে pre-allocation, এখন 16 MiB cap; (২) `disk.rs`-এ driver-দেওয়া `count` থেকে unbounded allocation, এখন returned বাইট দিয়ে clamp; (৩) `vhd.rs`-এ নতুন `wim_split_plan` (FAT32), `WimCompression` ও ESD শনাক্তকরণ — টেস্ট-সহ।
- আসল ফাঁক পাওয়া গেছে: Secure Boot DBX শুধু প্রথম signature list পড়ে (দ্বিতীয় list-এর revoked hash ধরা পড়ে না — regression টেস্ট দিয়ে lock-in করা হয়েছে); `dialogs.rs`-এ null পয়েন্টার dereference-এর P0 ঝুঁকি (৬ জায়গা); threading-এ `JoinHandle` না রাখায় দ্বৈত write-এর ঝুঁকি ও ৫৭ জায়গায় `lock().unwrap()`; WIM payload extract/split/apply এখনো নেই।
- ডক ১০টি + গ্রুপ রিপোর্ট: Secure Boot, TPM/WUE, WIM-ESD, Mirror/CDN, Deprecation, Memory Leak, Threading, Unsafe Audit, FFI, Build Reproducibility।
- টেস্ট: নতুন ৩টি টেস্ট পাস, zip/write সাবসেট ১৩টি পাস; শেষ lib রান ২৬২ পাস / ২ ফেল (ফেল দুটি অন্য agent-এর in-flight মডিউলে)।
- বাকি P0/P1: multi-list DBX walk, dialogs null-check, JoinHandle/poisoning/TOCTOU, `set_drive_layout` builder, child-output cap, ZIP-bomb regression টেস্ট, `rust-toolchain.toml` + reproducible-build CI।
- বিস্তারিত: `60-agents-run/group-4.md` + `60-agents-run/group-4/`

## Group 5 — Visual Regression, Performance Budget, Portable Mode, Settings, Interactive Tutorial, Feature Flag, Kill Switch, Audit Trail, Threat Intelligence, Trademark Watch

- নতুন কোড (dependency শূন্য), `crates/kalaboot-core/src/`: `settings.rs` (Settings struct, ThemeMode System/Black/White, plain `key=value` ফাইল, portable শনাক্তকরণ — exe-র পাশে `kalaboot.ini` থাকলে portable, নইলে `%APPDATA%`), `feature_flags.rs` (৮টি flag, env override `KALABOOT_FEATURE_*`), `audit.rs` (append-only JSON-lines audit log, ১৩টি event kind, redaction)।
- পরীক্ষা: standalone harness-এ **১৩টি unit test পাস**; `cargo check -p kalaboot-core` পাস।
- মাপা ফল: release GUI binary **0.348 MiB**, CLI **0.861 MiB** (বাজেট <10 MB ✅); `--help` peak RSS **~11.3 MiB** (বাজেট <100 MB ✅); startup **~1.4 ms**।
- ডক ১০টি: visual regression (অনুমোদিত ছবি দেখে ৮ screen-এর চেকলিস্ট), performance budget, portable mode, settings, interactive tutorial (৫ ধাপ, বাংলা + English), feature flags, kill switch, audit trail, threat intelligence, trademark watch।
- Web যাচাই: "KalaBoot" নামে কোনো আসল পণ্য/download বা ভুয়া download পাওয়া যায়নি; তবে "Kala" নামে আলাদা অ্যাপ আছে (বিভ্রান্তির ঝুঁকি নথিভুক্ত)। Trademark search-এ software class-এ সংঘাতের প্রমাণ মেলেনি — তবে এটি clearance নয়।
- বাকি: GUI wiring হয়নি (settings load, Settings dialog, tutorial overlay, audit event ডাকা, kill-switch চেক); Windows live যাচাই হয়নি; Trademark আনুষ্ঠানিক খোঁজ বাকি (USPTO/EUIPO/DPDT/WIPO)।
- বিস্তারিত: `60-agents-run/group-5.md` + `60-agents-run/group-5/`

## Group 6 — Domain, Email & Newsletter, Code Documentation, Migration Guide, USB Driver, Encryption, Diagnostics, Disk Clone, Legacy BIOS, ARM Support

- Domain: RDAP + DNS + web search দিয়ে kalaboot ডোমেইন যাচাই — **এই VM থেকে registered/available নিশ্চিত করা যায়নি** (DNS-এ sinkhole IP `198.18.x.x`, RDAP খালি উত্তর)। ফ্রি বিকল্প GitHub Pages সুপারিশ + লাইভ ICANN Lookup চেকলিস্ট।
- Email & Newsletter: ফ্রি draft — v1.0-এর জন্য GitHub Releases + Discussions-ই "নিউজলেটার"; রিলিজ ঘোষণা ও সাপোর্ট ইমেইল টেমপ্লেট।
- Code Documentation: কোডে **১০১টি `///` rustdoc comment আসলেই যোগ করা হয়েছে** (৮টি ফাইল)। Missing-doc ২০৭ → ১১৮। শুধু comment, logic বদলায়নি। `rustfmt --check` clean।
- Migration Guide: Rufus → KalaBoot গাইড **বাংলায় + ইংরেজিতে**।
- USB Driver: নিজস্ব driver নেই (Rufus-এরও নেই); `disk.rs` IOCTL পথ ✅, কিন্তু `dev_ext.rs`-এ `cycle_device`/`cycle_port`/`get_usb_properties` **stub (`NotSupported`)** — `windows` 0.58-এ setupapi feature নেই বলে।
- Encryption: ISO/USB encryption নেই, Rufus-এও নেই, bootable USB-র সঙ্গে সাংঘর্ষিক। সঠিক প্রতিকার SHA-256 যাচাই (আছে)। v1.0-এ encryption না যোগ করার সুপারিশ + ভবিষ্যৎ design।
- Diagnostics: design — Save Log ✅ আছে, কিন্তু system-info সংগ্রহের একক ফাংশন নেই, log header-এ সংস্করণ হার্ডকোড করা, serial-এর PII সতর্কতা নেই।
- Disk Clone: design — ভিত্তির ৮০% আছে (`write_dd` + `is_safe_target` + verify)।
- Legacy BIOS: `write_mbr` ✅, GPT ✅, PBR ✅ — কিন্তু **`AnalyzeMBR`-এর port নেই** এবং **boot code (প্রথম 446 বাইট) কে লেখে, তা খুঁজে পাওয়া যায়নি — v1.0-এর আগে যাচাই জরুরি ফাঁক**।
- ARM Support: ফাঁক — কোনো `aarch64` target ইনস্টল নেই, CI-তে ARM নেই। PE/Secure Boot/net স্তরে ARM64 চেনা যায় (0xAA64, `download_url_arm64`)। ৫ ধাপের ফ্রি পরিকল্পনা।
- বিস্তারিত: `60-agents-run/group-6.md` + `60-agents-run/group-6/`

## সৎ সতর্কতা — রিপোর্ট লেখার মুহূর্তে গাছের অবস্থা

৬টি গ্রুপ সমান্তরালে একই crate এডিট করেছে, তাই রিপোর্ট লেখার মুহূর্তে গাছ অস্থিতিশীল:

- `cargo test --workspace` **কম্পাইল হয় না** — `kalaboot-windows` test-এ ৪টি এরর।
- `cargo test -p kalaboot-core --lib` **কম্পাইল হয় না** — `pki.rs`-এ ৫টি এরর (`rsa::RsaPublicKey`-এ `size`/`e`/`n` মেথড নেই, `validate_signature_os_trust` পাওয়া যায়নি)।
- আগে পাস করা সংখ্যা (২৯৭ পাস) ছিল run-এর মাঝখানের snapshot — এখন আবার পূর্ণ test চালাতে হবে, গাছ স্থিতিশীল হলে।
- Group 5-এর রিপোর্টে আরও লেখা আছে: `net.rs` (unclosed delimiter) ও `locfile.rs`-এ test-profile compile error আগে থেকেই ছিল।

## কী বাকি (অগ্রাধিকার ক্রমে)

1. গাছ স্থিতিশীল করে পূর্ণ `cargo test --workspace` পাস করানো (`pki.rs` RSA API, `net.rs`, `locfile.rs`)।
2. P0 ফাঁক: `dialogs.rs` null-check (৬ জায়গা), DBX multi-list walk, threading JoinHandle, Legacy BIOS boot code (প্রথম 446 বাইট) কে লেখে তা খোঁজা।
3. P1 ফাঁক: exFAT ফরম্যাট পথ, `uefi-ntfs.img` blob + ldlinux payload, S.M.A.R.T. live read, GUI wiring (settings, speed test, tutorial, audit)।
4. Windows-এ যাচাই: GUI চালানো, আসল screenshot, VM boot test (G46), CI প্রথম run।
5. Trademark আনুষ্ঠানিক খোঁজ (USPTO/EUIPO/DPDT/WIPO), domain লাইভ ICANN যাচাই।
6. Design-পর্যায়ের কাজের implementation: ISO download, NSIS installer, website HTML, issue template ফাইল, diagnostics/clone/ARM64 কোড।

## সীমা মানা হয়েছে

- Real-disk write: ০টি
- Signing: ০টি
- Publish / push: ০টি
- খরচ: ০ টাকা
