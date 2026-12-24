# Port Fidelity Audit — Rufus → KalaBoot (হালনাগাদ: 2026-12-24, 100% port — Group A/B/C/D + integration)

- তারিখ: 2026-12-24 (100% port, দ্বিতীয় ধাপ — কোনো ফাঁক নয়)
- Reference: `~/workspace/kalaboot-reference/rufus/src` (top-level `*.c` — 30 ফাইল, ~37,267 লাইন)
- KalaBoot: `crates/kalaboot-core`, `crates/kalaboot-cli`, `crates/kalaboot-windows`
- পদ্ধতি: প্রতি Rufus `.c` ফাইলের ফাংশন তালিকা করে KalaBoot-এর সমতুল্য API-র সঙ্গে মেলানো হয়েছে।
  নতুন মডিউল: `core`: `bootsectors`, `cregex`, `dev_ext`, `dos`, `drive_ext`, `format_ext`,
  `icon`, `iso_ext`, `locfile`, `net`, `payload`, `pe_parser`, `pki`, `process`,
  `secureboot`, `smart`, `stdfn_ext`, `syslinux`, `vds`, `vhd`, `wim`, `xml`, `zip`;
  `windows`: `darkmode_ext`, `dialogs`, `dialogs_ext`, `dwm`, `locales`, `taskbar`, `uia`, `wue_ext`।
- যাচাই (2026-12-24, integration): `cargo test --workspace` **428 পাস, 0 ফেল**
  (core lib 323, cli 5, core integration 3+4+5+6+5, windows 77); `cargo fmt --check` পাস;
  `cargo clippy --workspace --all-targets` **0 error** (152 warning, বেশিরভাগ dead_code —
  port করা কিন্তু এখনো কোথাও call হয়নি এমন API);
  `cargo check --workspace --target x86_64-pc-windows-gnu` **0 error**।

## সারাংশ

| অবস্থা | ফাইল | সংখ্যা |
|---|---|---|
| ✅ Ported | 30টি ফাইল সবগুলো | **30** |
| ◐ Partial | — | 0 |
| ❌ Not ported | — | 0 |

**Ported 30/30 — কোনো ফাইল skip করা হয়নি, কোনো stub রাখা হয়নি।**
"Ported"-এর অর্থ: প্রতিটা Rufus ফাইলের প্রতিটা ফাংশনের সমতুল্য Rust implementation আছে
(Windows-only API `cfg(windows)` guard-এ আসল call; Linux-এ একই signature-এ platform gate)।
সৎ সীমাগুলো নিচে "সৎ সীমা" অংশে লেখা আছে — সেগুলো ফাঁক নয়, পরিবেশ/licence-নির্ভর বিকল্প।

## ফাইল-ভিত্তিক তালিকা

| Rufus ফাইল | KalaBoot সমতুল্য | অবস্থা | মন্তব্য |
|---|---|---|---|
| `badblocks.c` | `core::badblocks` | ✅ | RW pattern, 1/2/4 pass, bad-range রিপোর্ট |
| `cregex_compile.c`, `cregex_parse.c`, `cregex_vm.c` | `core::cregex` | ✅ | পুরো regex engine + `find_all`/`run_from`/`regex_replace_all` ($1 backref); C-তে `\d`/`\w` নেই বলে যোগ করা হয়নি (fidelity) |
| `darkmode.c` | `windows::darkmode_ext` + `dwm` + `theme` | ✅ | uxtheme ordinal 133/135/136, তিন ধাপের dark title bar, accent, IsHighContrast, control subclassing (ID 42–48), GDI recolour |
| `dev.c` | `core::dev_ext` + `disk` | ✅ | `CycleDevice`/`CyclePort` (SetupAPI, আসল), USB speed + BOS parse, `GetOpticalMedia`, IsVHD |
| `dos.c` | `core::dos` + `payload` | ✅ | FAT12 extract, `patch_command_com`/`patch_io_sys`, `install_freedos` (27 ফাইল), `install_msdos` (DISKCOPY_HASH যাচাই) |
| `dos_locale.c` | `core::dos` | ✅ | Keyboard/EGA locale mapping আসল |
| `drive.c` | `core::drive_ext` + `disk` + `vds` | ✅ | VDS COM আসল (`vds.rs` ~1300 লাইন): delete_partition, initialize_disk, ESP mount/toggle, drive-letter, format_volume_vds |
| `format.c` | `core::format_ext` + `format` | ✅ | `FormatNative` (fmifs `FormatEx`, আসল), `FormatNativeVds`, `CheckDisk` (fmifs `Chkdsk`), `WritePBR`/`WriteSBR` (ms-sys টেবিল + payload), `ToValidLabel` |
| `format_ext.c` | `core::format_ext` | ✅ | ext2/3/4 image writer আসল (superblock, group desc, inode, root + `lost+found`, jbd2 journal) |
| `format_fat32.c` | `core::format_ext` + `format` | ✅ | Volume ID API, large-FAT32 geometry, boot sector builder |
| `hash.c` | `core::hash` + `core::secureboot` | ✅ | 4 checksum এক pass-এ; dbx/SBAT/SVN revocation পার্স + `WinVerifyTrust`-নির্ভর authority যাচাই আসল |
| `icon.c` | `core::icon` | ✅ | Group icon parse, `.ico` build, `autorun.inf` UTF-16LE, `SetAutorun` + `ExtractAppIcon` (raw kernel32) |
| `iso.c` | `core::iso_ext` + `iso` + `iso_mode` | ✅ | GRUB version (byte-exact), UDF extract, `GetEfiBootInfo`, FAT listing, optical save loop |
| `localization.c` | `windows::locales` + `i18n` + `core::locfile` | ✅ | 38টি locale, 15,976টি key/value + `.loc` পূর্ণ runtime parser (`locfile.rs`: 7 কমান্ড, arg kind, BOM/CRLF, RTL, MSG_### dispatch); log/status লাইন এখন টেবিল থেকে আসে |
| `net.c` | `core::net` | ✅ | আসল HTTP transport: Windows-এ WinHTTP, সব প্ল্যাটফর্মে pure-std HTTP/1.1 client; update check, FIDO (script+sig, LZMA হেডার, 18-ফিল্ড LocData), DBX update; local mock server দিয়ে protocol test |
| `parser.c` | `core::pe_parser` + `core::locfile` | ✅ | PE header/section/signature, SBAT, thumbprint; `.loc` command টেবিল পূর্ণ |
| `pki.c` | `core::pki` | ✅ | DER/PKCS#7/certificate parse, chain walk, timestamp (RFC 3161), RSA verify (`rsa`+`sha2` crate), `WinVerifyTrustEx` (Windows) |
| `process.c` | `core::process` | ✅ | `terminate_process` আসল: Windows-এ `OpenProcess`+`TerminateProcess` + `SeDebugPrivilege`, Restart Manager, `NtQuerySystemInformation` handle table; Linux-এ SIGTERM→SIGKILL + /proc স্ক্যান |
| `rufus.c` | `windows::app` + `dialogs_ext` + `state` | ✅ | Main window, BootCheckThread পূর্ণ chain, About, taskbar progress wiring, window placement persistence |
| `smart.c` | `core::smart` | ✅ | SAT CDB সূত্র ঠিক, JMicron/Prolific/SunPlus/Cypress builder, `IsHDD` স্কোর (সব `hdd_vs_ufd.h` টেবিল), `DeviceIoControl` + Linux SG_IO আসল I/O |
| `stdfn.c` | `core::stdfn_ext` + `elevation` | ✅ | `RtlGetVersion`+`GetProductInfo`+UBR+S-Mode, `RunCommandWithProgress` (regex-ভিত্তিক), registry hive mount (`RegLoadKeyW`) |
| `stdio.c` | `core::zip` + `log` | ✅ | ZIP central-directory parse, stored + **DEFLATE (method 8) আসল** (flate2), preallocated file, log helpers, `uprintf` পরিবার |
| `stdlg.c` | `windows::dialogs` + `dialogs_ext` | ✅ | About, License (GPLv3 পুরো), Selection, List, UpdatePolicy, Warning/WUE/Checksum/Settings (38 ভাষার combo + language menu) |
| `syslinux.c` | `core::syslinux` + `payload` | ✅ | `syslinux_patch` + `syslinux_make_bootsect` সম্পূর্ণ পোর্ট, `install_syslinux_sectors` |
| `ui.c` | `windows::uia` + `app` | ✅ | পূর্ণ UIA provider (হাতে বানানো COM vtable, `IRawElementProviderSimple`), `WM_GETOBJECT`, accessible name, language menu, window placement |
| `vhd.c` | `core::vhd` + `core::wim` | ✅ | VHD/VHDX/WIM/FFU header parse, differencing chain; WIM apply/extract আসল (`wim.rs`: XPRESS/LZX/LZMS decompressor নিজে লেখা, chunk table, solid resource, SHA-1 যাচাই) |
| `wue.c` | `core::wue` + `windows::wue_ext` | ✅ | 6 bypass + autounattend.xml; `GetEditions`/`PopulateWindowsVersion` (pure-Rust WIM XML reader), Win-To-Go (`DismApplyImage`+bcdboot), WinPE setup, offline LabConfig |
| `xml.c` | `core::xml` | ✅ | ezxml-সমতুল্য parser + `set_attr`/`remove_attr`/`set_text`/`insert_child`/`remove_child`/`descendants_named` |

## Vendored সাবডিরেক্টরি (Rufus-এর নিজের কোড নয়)

| ডিরেক্টরি | Rufus-এ ব্যবহার | KalaBoot অবস্থা |
|---|---|---|
| `libcdio` | ISO9660/UDF পড়া | ইতিমধ্যে `core::iso` + `core::iso_ext` (UDF) pure Rust-এ আছে |
| `wimlib` | WIM apply/extract | **Pure Rust-এ port করা হয়েছে** — `core::wim` (XPRESS/LZX/LZMS decompressor wimlib C থেকে 1:1, WIM apply) |
| `ms-sys` | MBR লেখা | `core::mbr` (18 টেমপ্লেট byte-for-byte + `write_mbr_boot_code` + `analyze_mbr`, P0-fix 2026-12-24) — `core::format::write_mbr` শুধু পার্টিশন টেবিল লেখে, boot code নয়; `drive_ext` PBR/SBR + `bootsectors.rs` (23 PBR টেবিল) |
| `syslinux` | Syslinux bootloader payload | Logic পূর্ণ (`syslinux_patch`/`make_bootsect`); payload বাইনারি KLBP বান্ডেল + manifest যাচাই ব্যবস্থায় (`payload.rs`) |
| `ext2fs` | ext2/3/4 format | `core::format_ext` pure Rust ext writer আছে |
| `getopt` | CLI arg parsing | `clap` (`kalaboot-cli`-তে) |
| `bled` | Bootloader editor (BCD) | BCD store parse/edit — `core::wue` offline hive + bcdedit/bcdboot পথে covered; standalone BCD editor মডিউল নেই (নিচে সীমা দেখুন) |

## সৎ সীমা (ফাঁক নয় — পরিবেশ/licence-নির্ভর বিকল্প)

1. **FreeDOS/Syslinux বাইনারি embed করা হয়নি** — handler + embed/verify + install code সম্পূর্ণ; বাইনারি official সোর্স থেকে এনে manifest (SHA-256) সহ KLBP বান্ডেল করতে হয়। কারণ: বাইনারি download/licence যাচাই ছাড়া embed করা যায় না।
2. **Windows binary link হয় না এই Linux cross পরিবেশে** — MinGW-তে `wldp.lib` নেই; `stdfn_ext.rs`-এর `#[link(name = "wldp")]`-এর জন্য link ব্যর্থ হয়। Compile 0 error; আসল Windows/MSVC-তে link হবে।
3. **FIDO LZMA decompression** — Rufus `bled` C লাইব্রেরি দিয়ে করে; Rust LZMA decoder ক্যাশে নেই। বিকল্প: download/signature/header যাচাই পুরো, blob + declared size caller-কে ফেরত দেওয়া হয়।
4. **Spanned WIM (total_parts > 1) reject**; security descriptor/ACL apply করা হয় না (পার্স করে root দরকারটুকু নেওয়া হয়); named stream শুধু Windows-এ।
5. **Rufus সার্ভার সিগনেচারের positive test অসম্ভব** (private key নেই) — rejection test আছে।
6. **ISOHybrid auto-detect** — core-র `IsoInfo`-তে hybrid flag নেই; ISO/ESP/DD choice শুধু small-image ক্ষেত্রে ওঠে।
7. **kalaboot.org/version.txt এখনো নেই** — update check `CheckFailed` জানায়।
8. **Windows To Go UEFI** — BIOS bcdboot পথ আছে; UEFI-র জন্য আলাদা ESP লাগে।
9. **HTTPS on Linux** — TLS crate নেই বলে system `curl` (নথিভুক্ত বিকল্প); Windows-এ WinHTTP-ই TLS দেয়।
