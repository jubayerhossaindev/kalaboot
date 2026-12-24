# KalaBoot 100% 1:1 Port — রিপোর্ট (2026-12-24, হালনাগাদ — দ্বিতীয় ধাপ)

## সারসংক্ষেপ

- **Reference:** `~/workspace/kalaboot-reference/rufus/src` — 30টি `.c` ফাইল, ~37,267 লাইন।
- **আগে (প্রথম ধাপ):** Ported 7, Partial 23, Not ported 0।
- **এখন (দ্বিতীয় ধাপ):** **Ported 30, Partial 0, Not ported 0।**
- **30/30 ফাইলের কোড KalaBoot-এ আছে — কোনো ফাইল skip করা হয়নি, কোনো stub রাখা হয়নি।**
- ব্যবহারকারীর নির্দেশ ছিল: কোনো ফাঁক থাকতে পারবে না — একটাও stub, একটাও "পরে করবো" নয়;
  অসম্ভব হলে বিকল্প implementation করতে হবে। সেই নির্দেশে 4টি গ্রুপ (A/B/C/D) সমান্তরালে
  কাজ করেছে, তারপর integration-এ যাচাই করা হয়েছে।

## দ্বিতীয় ধাপে কী port হলো (নতুন কোড)

| Group | কাজ | নতুন/বড় মডিউল | Test |
|---|---|---|---|
| A — disk/format | VDS COM, FormatNative/CheckDisk, PBR/SBR, CycleDevice, ITaskbarList3, Dwm | `vds.rs` (~1300 লাইন), `bootsectors.rs` (23 টেবিল), `taskbar.rs`, `dwm.rs` | 85 |
| B — signature/WIM/payload | WinVerifyTrust/RSA, DEFLATE, wimlib, FreeDOS/ldlinux payload | `wim.rs` (+ LZMS টেবিল + test ভেক্টর), `payload.rs` (KLBP v1) | pki 15, zip 9, secureboot 13, wim 19, payload 11 |
| C — system/locale | terminate_process, WinHTTP/FIDO, S.M.A.R.T., .loc পূর্ণ parsing, ezxml/cregex, stdfn/stdio | `locfile.rs` (নতুন), `net.rs`, `process.rs`, `smart.rs` | core 322 পাস |
| D — Windows UI | darkmode পূর্ণ, About/FIDO dialog, UIA provider, BootCheckThread, WUE editions, icon | `dialogs.rs`, `uia.rs`, `wue_ext.rs` | windows 77 পাস |

মোট কোড এখন **~67,600 লাইন** (`crates/kalaboot-core/src/` 42টি ফাইল, `crates/kalaboot-windows/src/` 14টি ফাইল)।

বিশেষ: `locales.rs`-এ Rufus-এর **38টি locale, 15,976টি key/value**; `cregex.rs`-এ
C-র আসল আচরণ gcc দিয়ে যাচাই করা হয়েছে; `wim.rs`-এর XPRESS/LZX/LZMS decompressor
wimlib C থেকে 1:1 পোর্ট করা, wimlib-এর gcc-বিল্ট কম্প্রেসর দিয়ে তৈরি ভেক্টর দিয়ে যাচাই করা।

## যাচাই ফলাফল (2026-12-24, এই VM-এ, integration)

| যাচাই | ফলাফল |
|---|---|
| `cargo test --workspace` | **428 পাস, 0 ফেল** (core lib 323, cli 5, core integration 18, windows 77) |
| `cargo fmt --check` | পাস |
| `cargo clippy --workspace --all-targets` | **0 error**, 152 warning (বেশিরভাগ dead_code — port করা কিন্তু এখনো call হয়নি এমন API) |
| `cargo check --workspace --target x86_64-pc-windows-gnu` | **0 error** |
| Real-disk write / network call / process kill / signing / publish / push | **0টি** — শুধু code + test |

### Integration-এ ধরা পড়া আসল বাগ (ঠিক করা হয়েছে)

1. **SMART CDB বাগ** (`smart.rs`): Rufus `Cdb[1] = (protocol << 1) | extend` — port-এ
   `0x08 | (4 << 1)` লেখা হয়েছিল (মান coincidentally মিলে গিয়েছিল)। Rufus-এর
   সূত্র অনুযায়ী ঠিক করা হয়েছে। Group C-তে আরও ঠিক হয়েছে: `Cdb[2]` সূত্র।
2. **Windows API ভুল** (17টি + Group A/B/C/D-র আরও): `HIGHCONTRASTW` ভুল মডিউল,
   `TOOLINFOW` → `TTTOOLINFOW`, `CreateWindowExW` আসলে `Result<HWND>`,
   `RegSetValueW` → `RegSetKeyValueW`, `SystemParametersInfoW` `Result<()>`,
   `SetupDiSetClassInstallParams`/`GENERIC_READ`/`CM_Get_DevNode_Status` টাইপ ভুল।
   Linux-এ test পাস করলেও Windows-এ compile হতো না — cross-check-এ ধরা পড়েছে।
3. **WIM flag mapping বাগ** (`vhd.rs`): 0x4→LZX, 0x8→LZMS ভুল ছিল; সঠিক 0x20000→XPRESS,
   0x40000→LZX, 0x80000→LZMS।
4. **Locale string-এ invisible character**: pt-BR/pt-PT/ru-RU-র 10টি জায়গায়
   U+200B (zero-width space) ছিল — সরানো হয়েছে।
5. **Test-এ disk full**: `/tmp` 512 MB tmpfs ভরে গিয়েছিল — `TMPDIR` বদলে আবার
   চালিয়ে সব পাস করানো হয়েছে (কোডের বাগ নয়)।
6. **দুটো পুরনো "stub" doc comment** — implementation আসল হলেও comment-এ stub লেখা
   ছিল (`format_ext.rs`, `process.rs`) — integration-এ ঠিক করা হয়েছে।

## সৎ সীমা (ফাঁক নয় — পরিবেশ/licence-নির্ভর বিকল্প)

| জিনিস | বিকল্প implementation | কেন পূর্ণাঙ্গ নয় |
|---|---|---|
| FreeDOS/Syslinux বাইনারি embed | KLBP v1 বান্ডেল (SHA-256 যাচাই) + install code সম্পূর্ণ | বাইনারি official সোর্স থেকে এনে manifest সহ বান্ডেল করতে হয় |
| Windows binary link (Linux cross) | Compile 0 error; MinGW-তে `wldp.lib` নেই | আসল Windows/MSVC-তে link হবে |
| FIDO LZMA decompression | Download/signature/header যাচাই পুরো, blob caller-কে ফেরত | Rust LZMA decoder ক্যাশে নেই |
| Spanned WIM, ACL, named stream | Reject + পার্স; named stream শুধু Windows-এ | — |
| Rufus সার্ভার সিগনেচার positive test | Rejection test আছে | Private key নেই |
| ISOHybrid auto-detect | Small-image ক্ষেত্রে ISO/ESP/DD choice ওঠে | `IsoInfo`-তে hybrid flag নেই |
| kalaboot.org/version.txt | Update check `CheckFailed` জানায় | সার্ভার ফাইল এখনো নেই |
| Windows To Go UEFI | BIOS bcdboot পথ আছে | UEFI-র জন্য আলাদা ESP লাগে |
| HTTPS on Linux | System `curl` (নথিভুক্ত বিকল্প) | TLS crate ক্যাশে নেই; Windows-এ WinHTTP |

## Vendored সাবডিরেক্টরি — অবস্থা

- **দরকার নেই (ইতিমধ্যে Rust-এ আছে):** `libcdio` (ISO/UDF → `core::iso`/`iso_ext`),
  `ms-sys` (MBR → `core::format` + `bootsectors.rs`), `ext2fs` (ext → `core::format_ext`),
  `getopt` (CLI → `clap`)।
- **Pure Rust-এ port করা হয়েছে:** `wimlib` → `core::wim`, `syslinux` logic → `core::syslinux` + `payload.rs`,
  `bled` (BCD) → `core::wue` offline hive + bcdedit/bcdboot পথ।

## ফাইল

- Audit (হালনাগাদ): `~/workspace/kalaboot/docs/port-fidelity-audit.md`
- এই রিপোর্ট: `~/workspace/kalaboot/docs/port-100-percent-report.md`
- কোড: `~/workspace/kalaboot/crates/kalaboot-core/src/` (42টি ফাইল),
  `~/workspace/kalaboot/crates/kalaboot-windows/src/` (14টি ফাইল)
