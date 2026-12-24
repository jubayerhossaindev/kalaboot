# Group 6 — ১০টি Agent Run রিপোর্ট

তারিখ: 2026-12-24 | বাজেট: ০ | সীমা মানা হয়েছে: real-disk write নয়, signing/publish/push নয়, paid কিছু নয়।

## সারাংশ

**১০টির মধ্যে ১০টিই run হয়েছে।** প্রতিটি agent আসল কাজ করেছে — কোড পড়ে যাচাই, web search / RDAP / DNS যাচাই, rustdoc যোগ, বা design ডক লেখা। কোনো agent শুধু তালিকা দিয়ে থামেনি।

## প্রতিটি Agent কী করলো

| # | Agent | ফলাফল | ফাইল |
|---|---|---|---|
| 1 | Domain | RDAP + DNS + web search দিয়ে kalaboot ডোমেইন যাচাই; **সৎ ফলাফল: এই VM থেকে অবস্থা নিশ্চিত করা যায়নি** (DNS sinkhole, RDAP খালি উত্তর) — অনুমান করে "available" বলা হয়নি। ফ্রি বিকল্প হিসেবে GitHub Pages সুপারিশ + লাইভ ICANN Lookup চেকলিস্ট। | `group-6/01-domain.md` |
| 2 | Email & Newsletter | ফ্রি পদ্ধতির draft: GitHub Releases + Discussions-ই v1.0-এর "নিউজলেটার"; রিলিজ ঘোষণা ও সাপোর্ট ইমেইল টেমপ্লেট (বাংলা+English)। | `group-6/02-email-newsletter.md` |
| 3 | Code Documentation | কোডের doc ফাঁক মেপে **১০১টি `///` rustdoc comment যোগ করা হয়েছে** (৮টি ফাইল: smart/dos/stdfn_ext/process/zip/winutil/hash/syslinux)। Missing-doc ২০৭ → ১১৮। শুধু comment — logic বদলায়নি। | `group-6/03-code-documentation.md` + কোড এডিট |
| 4 | Migration Guide | Rufus → KalaBoot migration guide, **বাংলায় + ইংরেজিতে** — একই থাকবে যা, আলাদা যা, ৫ ধাপের মাইগ্রেশন, সতর্কতা। | `group-6/04-migration-guide.md` |
| 5 | USB Driver | Windows USB stack বিশ্লেষণ: KalaBoot-এর নিজস্ব driver নেই (Rufus-এরও নেই); `disk.rs` IOCTL পথ ✅, `dev_ext.rs`-এ `cycle_device`/`cycle_port`/`get_usb_properties` **stub (`NotSupported`)** — কারণ `windows` 0.58-এ setupapi/cfgmgr feature নেই। | `group-6/05-usb-driver.md` |
| 6 | Encryption | বিশ্লেষণ: ISO/USB encryption KalaBoot-এ নেই, Rufus-এও নেই — এবং bootable USB-র সঙ্গে তা সাংঘর্ষিক। সঠিক প্রতিকার হলো SHA-256 যাচাই (আছে) + OS-এর BitLocker/LUKS। v1.0-এ encryption না যোগ করার সুপারিশ + v2.0+ design। | `group-6/06-encryption.md` |
| 7 | Diagnostics | Design: `log.rs` (Save Log ✅) আছে, কিন্তু system-info সংগ্রহের একক ফাংশন নেই, log header-এ সংস্করণ হার্ডকোড করা, PII (serial) সতর্কতা নেই। `collect_diagnostics()` design + PII নিয়ম + বাস্তবায়নের ধাপ। | `group-6/07-diagnostics.md` |
| 8 | Disk Clone | Design: Clone-এর ৮০% ভিত্তি আছে (`write_dd` + `is_safe_target` + verify)। `write_dd`-কে `write_stream(reader: impl Read, …)`-এ সাধারণীকরণ করে `clone_disk` বানানোর প্রস্তাব — code duplicate নয়। | `group-6/08-disk-clone.md` |
| 9 | Legacy BIOS | MBR পথ বিশ্লেষণ: `write_mbr` ✅ (LBA 2048, 0x55AA, 0x80 flag), GPT protective MBR ✅, PBR যাচাই ✅ — কিন্তু **`AnalyzeMBR`-এর port নেই** এবং **boot code (প্রথম 446 বাইট) কে লেখে, তা খুঁজে পাওয়া যায়নি — v1.0-এর আগে যাচাই জরুরি ফাঁক**। | `group-6/09-legacy-bios.md` |
| 10 | ARM Support | ফাঁক: কোনো `aarch64` target ইনস্টল নেই, CI-তে ARM নেই। ভালো খবর: PE/Secure Boot/net স্তরে ARM64 চেনা যায় (0xAA64, `download_url_arm64`)। ৫ ধাপের ফ্রি পরিকল্পনা (target add → CI → ARM64 VM test → BIOS অপশন নিষ্ক্রিয় → রিলিজ)। | `group-6/10-arm-support.md` |

## কোডে পরিবর্তন (শুধু Agent 3)

- ৮টি ফাইলে ১০১টি `///` doc comment যোগ করা হয়েছে। কোনো function signature, logic বা behaviour বদলায়নি।
- যাচাই: `rustfmt --check` — এডিট করা ফাইলগুলো clean (শুধু `zip.rs`-এর পুরনো test কোডে আগের formatting diff)।
- `cargo test -p kalaboot-core --lib` **এই মুহূর্তে কম্পাইল হয় না** — তবে কারণ আমার এডিট নয়: `src/net.rs` (line 648-এর কাছে) আমার কাজের মাঝখানে অন্য কোনো এজেন্ট/প্রসেস এডিট করছিল (mtime 2026-12-24 00:49:56; mismatched delimiter এরর)। net.rs স্থির হলে আবার টেস্ট চালাতে হবে।

## কী বাকি (সবচেয়ে জরুরি ক্রমে)

1. **Legacy BIOS boot code পথ যাচাই** (Agent 9-এর ফাঁক #2) — MBR+BIOS USB boot করবে কি না, তা এর উপর নির্ভর করে।
2. **net.rs স্থির হওয়ার পর `cargo test` আবার চালানো** (Agent 3)।
3. **বাকি ১১৮টি missing-doc** শেষ করা (বেশিরভাগ `lib.rs` re-export, `wue_ext.rs` bitflag, `state.rs` label)।
4. **Domain-এর লাইভ যাচাই** — lookup.icann.org-এ ব্রাউজার দিয়ে (Agent 1)।
5. **USB stub বাস্তবায়নের সিদ্ধান্ত** — `windows` feature চালু করে `cycle_device`/`get_usb_properties` করা হবে কি না (Agent 5)।
6. **Diagnostics `diagnostics.rs` লেখা, Disk Clone `clone_disk` লেখা, ARM64 build চেষ্টা** — design দেওয়া আছে, কোড বাকি।

## ফাইল তালিকা

- এই রিপোর্ট: `docs/60-agents-run/group-6.md`
- বিস্তারিত ডক: `docs/60-agents-run/group-6/01-domain.md` … `10-arm-support.md`
