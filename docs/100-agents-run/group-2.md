# Group 2 — ২০টি Agent Run Report (100-agent run)

**তারিখ:** 2026-12-24 · **Group 2 — Security/VM/Test + Secure Boot/Quality** ·
**বাজেট: ০** · **সীমা মানা হয়েছে:** real-disk write নয়, signing/publish/push নয়,
paid কিছু নয়, code duplicate নয়

> নোট: এই সাবএজেন্ট depth 2-তে চলে, তাই আলাদা child agent spawn করা যায়নি —
> ২০টি agent-এর কাজ একই সেশনে ধারাবাহিকভাবে করা হয়েছে, প্রতিটার ফলাফল নিচে
> আলাদা ফাইলে (`docs/100-agents-run/group-2/`)।

## সারসংক্ষেপ

| মাপ | ফলাফল |
|---|---|
| Agent run হয়েছে | **২০টির মধ্যে ২০টি** |
| P0 ঠিক হয়েছে | **৩টি** (dialogs null-deref, DBX malformed-list, ZIP-bomb decode) + ১টি P0-স্তরের ঝুঁকি (WIM chunk-count) |
| নতুন টেস্ট | **৫টি** (সব পাস) |
| `cargo check -p kalaboot-core` | **পাস** |
| `cargo check -p kalaboot-windows` | **পাস** (১টি pre-existing warning: `kalaboot-core` unused dependency) |
| `cargo test -p kalaboot-core --lib` | **৩৪১ পাস, ০ ফেল** |
| `cargo test -p kalaboot-windows` | **৭৭ পাস, ০ ফেল** |

## প্রতিটা agent কী করলো

| # | Agent | ফলাফল | ফাইল |
|---|---|---|---|
| 1 | Penetration Test | ৮টি আক্রমণ পথ পুনঃযাচাই; ৫টি পথ বন্ধ, ৫টি খোলা (P1) নথিভুক্ত | `01-penetration-test.md` |
| 2 | Supply Chain | `Cargo.lock` ১১৫ প্যাকেজ যাচাই — ১০৩ স্থানীয় + ৯ ওয়েব + ৩ নিজের; **GPL dependency ০** | `02-supply-chain.md` |
| 3 | UEFI | GPT/El Torito/Secure Boot যাচাই; DBX ঠিক হয়েছে, El Torito section-header বাকি | `03-uefi.md` |
| 4 | Error Message | নতুন `TooLarge`/WIM বার্তা যাচাই; বাংলা অনুবাদ বাকি | `04-error-message.md` |
| 5 | Log | `LogLevel`/`format_log_line` যাচাই; header-সংস্করণ, PII, rotation বাকি | `05-log.md` |
| 6 | VM Lab | QEMU এই VM-এ নেই — live boot হয়নি; যাচাই-তালিকা তৈরি | `06-vm-lab.md` |
| 7 | Test Data | ৫টি নতুন টেস্ট; bomb টেস্ট ১১০ s → ০.৬৬ s-এ নামানো | `07-test-data.md` |
| 8 | Press & Launch | Draft-ই আছে; প্রকাশ হয়নি | `08-press-launch.md` |
| 9 | Donation & Sponsorship | Draft-ই আছে; অ্যাকাউন্ট খোলা হয়নি | `09-donation-sponsorship.md` |
| 10 | OS Update Watch | Watch তালিকা; প্রথম চেক এখনো হয়নি | `10-os-update-watch.md` |
| 11 | Secure Boot | **P0 ফিক্স:** malformed DBX list আগের hash মুছতে পারে না; ৩টি টেস্ট | `11-secure-boot.md` |
| 12 | TPM / WUE | `wue.rs` যাচাই (কোড ছোঁয়া যায়নি): amd64 হার্ডকোড, locale no-op, খালি-পাসওয়ার্ড — ৩টি ফাঁকই আছে | `12-tpm-wue.md` |
| 13 | WIM / ESD | **ফিক্স:** chunk-count/table bound, প্রথম allocation cap, incremental SHA-1; extract/split/apply আসলে আগেই ছিল — Group 4-এর "বাকি" সংশোধন | `13-wim-esd.md` |
| 14 | Mirror & CDN | GitHub Releases-ই একমাত্র মাধ্যম, checksum বাধ্যতামূলক — পুনঃনিশ্চিত | `14-mirror-cdn.md` |
| 15 | Deprecation & Sunsetting | SemVer/2-MINOR নীতি পুনঃনিশ্চিত; `DEPRECATION.md` বাকি | `15-deprecation-sunsetting.md` |
| 16 | Memory Leak | ৫টি unbounded-allocation পথ বন্ধ; `stdfn_ext.rs` cap বাকি (স্কোপের বাইরে) | `16-memory-leak.md` |
| 17 | Threading & Concurrency | JoinHandle inventory + দ্বৈত-write বিশ্লেষণ; **কোড ফিক্স হয়নি** (স্কোপের বাইরে) — design দেওয়া হয়েছে | `17-threading-concurrency.md` |
| 18 | Unsafe Code Audit | **P0 ফিক্স:** `dialogs.rs` ৯ + ১ জায়গার null-check; অন্য ফাইলের unsafe যাচাই | `18-unsafe-audit.md` |
| 19 | FFI | `smart.rs`/`process.rs`/`pki.rs` সীমানা যাচাই — সব ✅ | `19-ffi.md` |
| 20 | Build Reproducibility | `rust-toolchain.toml` + CI YAML **খসড়া** (ফাইল বসানো হয়নি — স্কোপের বাইরে) | `20-build-reproducibility.md` |

## কোড পরিবর্তন (শুধু অনুমোদিত ফাইল)

- `crates/kalaboot-windows/src/dialogs.rs` — `dialog_data_mut` helper;
  ৯টি `show_*` সাইটে null-check; `run_modal` এখন `Option<Box<DialogData>>`
  (পয়েন্টার উইন্ডো জীবিত থাকতেই ধরা হয়); ৬টি call site `let-else`।
- `crates/kalaboot-core/src/secureboot.rs` — `parse_dbx`: malformed list-এ
  `return None` → `break` (fail-closed); `DbxInfo` stale doc ঠিক; নতুন
  incremental `Sha1` struct (`sha1()` এখন তার wrapper); ৩টি নতুন টেস্ট।
- `crates/kalaboot-core/src/zip.rs` — `ZipError::TooLarge` + 64 MiB/entry
  ও 512 MiB মোট cap + `take()`-bounded decode; `zip_bomb_regression`
  টেস্ট; আমার `mut` warning ১টি ঠিক করা হয়েছে।
- `crates/kalaboot-core/src/wim.rs` — `chunk_layout` chunk-count ও table
  bound; `read_resource_data` 64 MiB প্রথম-allocation cap;
  `write_stream_to` incremental SHA-1; ১টি নতুন টেস্ট।
- `crates/kalaboot-core/src/vhd.rs` — stale doc ঠিক ("does not decode
  payloads" → native decode আছে)।

## কী বাকি (অগ্রাধিকার ক্রমে)

1. **P1 — Threading:** `JoinHandle` রাখা + `OperationGuard` + ৮৪টি
   `lock().unwrap()` (এখন ৫৭ থেকে বেড়ে ৮৪) — `app.rs`/`state.rs`-এ,
   এই গ্রুপের স্কোপের বাইরে ছিল।
2. **P1 — WUE:** amd64 হার্ডকোড, locale সরবরাহ, খালি-পাসওয়ার্ড সতর্কবার্তা
   (`wue.rs` স্কোপের বাইরে ছিল)।
3. **P1 — `stdfn_ext.rs` child-output cap** (স্কোপের বাইরে)।
4. **P1 — exFAT ফরম্যাট পথ, `uefi-ntfs.img` blob, El Torito section-header,
   GPT GUID deterministic** — অন্য গ্রুপের ফাইল।
5. **VM boot test (G46)** — QEMU/OVMF এই VM-এ নেই; Windows VM লাগবে।
6. **`rust-toolchain.toml` + reproducible-build CI বসানো** — খসড়া তৈরি,
   প্রয়োগ parent-এর অনুমোদন সাপেক্ষে।
7. **`TooLarge`/WIM বার্তার বাংলা অনুবাদ** (`locales.rs`)।
8. **Spanned WIM** এখনো `Unsupported` — DISM/wimlib fallback-এর design বাকি।

## সৎ সতর্কতা

- Threading (Agent 17) ও Build Reproducibility (Agent 20)-র কোড-অংশ এই
  রানে করা যায়নি — অনুমোদিত ফাইলের তালিকায় `app.rs`/`state.rs`/
  `rust-toolchain.toml`/`.github/` ছিল না। দুটিরই সুনির্দিষ্ট design/খসড়া
  ডকে দেওয়া আছে, কোড নয়।
- WIM apply-র "বাকি" Group 4-এর রিপোর্টে ভুলভাবে লেখা ছিল — extract/split/
  apply আসলে `wim.rs`/`vhd.rs`-এ আগেই ছিল; এই রানে তা যাচাই করে ফাঁকগুলো
  (chunk bound, memory) ঠিক করা হয়েছে।
- `cargo test --workspace` (integration tests-সহ) এই রানে চালানো হয়নি —
  Group 4-এর রিপোর্ট অনুযায়ী `tests/`-এর অন্য গ্রুপের টেস্ট ভাঙা ছিল;
  এই গ্রুপের দায়িত্ব ছিল `cargo check` দুটি crate-এ + নিজের lib টেস্ট।
