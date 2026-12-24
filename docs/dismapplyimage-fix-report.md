# DismApplyImage Fix রিপোর্ট — "Entry Point Not Found"

- তারিখ: 2026-12-24
- Exe: `kalaboot-portable.exe` — **1,025,065 byte**, PE32+ GUI x86-64, একটাই ফাইল
- আগের error: `kalaboot-portable.exe - Entry Point Not Found — The procedure entry point DismApplyImage could not be located in the dynamic link library C:\Users\Jubayer\Downloads\kalaboot-portable (1).exe`

## ১. কারণ কী ছিল

`DismApplyImage` হলো DISM API-র function (`dismapi.dll`) — Windows To Go-তে
WIM image apply করতে (`setup_win_to_go`) আর `boot.wim`-এ unattend inject
করতে (`inject_unattend_into_boot_wim`) ব্যবহার হয়।

দুটো সমস্যা একসাথে ছিল:

1. **Static import:** `wue_ext.rs`-এ সাতটি DISM function
   `#[link(name = "dismapi")] extern "system"` দিয়ে declare করা ছিল —
   import library-টাও হাতে dlltool দিয়ে বানানো (` .mingw-libs/libdismapi.a`,
   MinGW-তে `libdismapi.a` নেই)। Windows loader static import `main()`
   চলার আগেই resolve করে — তাই যেই মেশিনের `dismapi.dll`-এ
   `DismApplyImage` export নেই, সেই মেশিনে exe চালুই হয় না।
2. **dismapi.dll সব Windows-এ একরকম নয়:** DISM API শুধু Windows 8+ -এ
   আছে, আর কিছু সিস্টেমের `dismapi.dll`-এর export table-এ
   `DismApplyImage` নেই (পুরনো DISM build)। ব্যবহারকারীর মেশিনে ঠিক
   সেটাই হয়েছে — DLL পাওয়া গেছে, export পাওয়া যায়নি।

এটা আগের `GetWindowSubclass` error-এর একই শ্রেণির ভুল (সেটা ঠিক হয়েছিল
`src/subclass.rs` + embedded manifest দিয়ে)।

**অডিটে পাওয়া একটি অসঙ্গতি:** পুরনো exe-র import table-এ DISM-এর
৭টি function-এর মধ্যে মাত্র ৫টি ছিল (`DismApplyImage`,
`DismCloseSession`, `DismInitialize`, `DismOpenSession`,
`DismShutdown`) — `DismMountImage` / `DismUnmountImage` ছিল না।
কারণ: `inject_unattend_into_boot_wim` শুধু `boot_wim_path` দিলে চলে,
আর একমাত্র call site (`app.rs`) সবসময় `None` পাঠায় — তাই LLVM ওই
function-টা (আর তার দুটো import) dead code হিসেবে বাদ দিয়েছে। নতুন
`dism.rs` সাতটি function-ই runtime-এ resolve করে, তাই ভবিষ্যতে
`boot.wim` পথ live হলেও একই ভুল আর হবে না।

## ২. কী fix হলো

### নতুন মডিউল: `crates/kalaboot-windows/src/dism.rs`

`subclass.rs`-এর মতোই দুই স্তরের fix:

- **Runtime loading:** সাতটি DISM function আর static import করা হয় না।
  `LoadLibraryW("dismapi.dll")` + `GetProcAddress` দিয়ে নাম ধরে resolve
  করা হয়, all-or-nothing — একটাও export না থাকলে পুরো API-টাই
  "নেই" ধরা হয়, আধা-কাজ করা API কখনো হয় না।
- **Graceful fallback:** DISM না থাকলে প্রতিটা wrapper
  `ERROR_MOD_NOT_FOUND` HRESULT (`0x8007007E`) ফেরত দেয় — loader-এ
  আটকায় না, process মরে না। `setup_win_to_go` আর
  `inject_unattend_into_boot_wim` শুরুতে `dism_available()` যাচাই করে
  `WueError::Unsupported` দেয়, পরিষ্কার মেসেজসহ:
  > "DISM (dismapi.dll) is not available on this Windows — Windows To Go /
  > boot.wim customization needs Windows 8 or later with DISM. Normal
  > bootable-USB creation still works."
- Call site-এর logic একটুও বদলায়নি — শুধু নামে `dism_` prefix যোগ হয়েছে
  (`DismInitialize` → `dism_initialize` ইত্যাদি)। DISM শুধু
  Windows-To-Go / boot.wim পথে লাগে; মূল bootable-USB পথ (DD write)
  DISM ছোঁয়ই না — তাই DISM ছাড়া মেশিনেও সাধারণ bootable USB বানানো যাবে।

### আগাম fix: `wldp.dll` (core)

`kalaboot-core/src/stdfn_ext.rs`-এ `WldpQueryWindowsLockdownMode`
(wldp.dll — শুধু Windows 10+ -এ আছে) static import ছিল। GUI binary-তে
এখনো dead code বলে import table-এ আসেনি, কিন্তু একই landmine —
তাই এটাও runtime loading-এ বদলানো হয়েছে (`query_lockdown_mode()`)।
DLL/export না থাকলে উত্তর "S Mode নয়" — আগের মতোই।

### build.rs

`.mingw-libs/libdismapi.a` / `libwldp.a` আর কিছুই statically link করে
না — comment হালনাগাদ করা হয়েছে (ফাইলগুলো legacy হিসেবে রয়ে গেছে,
search path শুধু safety net হিসেবে আছে)।

## ৩. Import audit — নতুন exe (পুরো তালিকা)

`x86_64-w64-mingw32-objdump -p kalaboot-portable.exe` দিয়ে যাচাই:

| DLL | Static import | মূল্যায়ন |
|---|---|---|
| KERNEL32.dll | হ্যাঁ | নিরাপদ — সব Windows-এ আছে, প্রাচীন API |
| USER32.dll / GDI32.dll | হ্যাঁ | নিরাপদ — Win32 core, প্রাচীন API |
| ADVAPI32.dll | হ্যাঁ | নিরাপদ — `OpenProcessToken` ইত্যাদি Win2000-যুগের API |
| SHELL32.dll / OLE32.dll / OLEAUT32.dll | হ্যাঁ | নিরাপদ — প্রাচীন API |
| COMDLG32.dll | হ্যাঁ | নিরাপদ — file dialog, প্রাচীন API |
| UXTHEME.dll | হ্যাঁ | নিরাপদ — Windows XP+ |
| DWMAPI.dll (`DwmGetColorizationColor`, `DwmSetWindowAttribute`) | হ্যাঁ | নিরাপদ — Vista+, KalaBoot লক্ষ্য Win8+ |
| UIAUTOMATIONCORE.dll (`UiaHostProviderFromHwnd`, `UiaReturnRawElementProvider`) | হ্যাঁ | নিরাপদ — Vista+ |
| URLMON.dll (`URLDownloadToFileW`) | হ্যাঁ | নিরাপদ — IE3 (1996) থেকে সব Windows-এ আছে |
| NTDLL.dll (`RtlCaptureContext` ইত্যাদি) | হ্যাঁ | নিরাপদ — Rust runtime-এর, প্রতিটা process-এ load হয় |
| MSVCRT.dll | হ্যাঁ | নিরাপদ — Rust runtime |
| bcryptprimitives.dll (`ProcessPrng`) | হ্যাঁ | নিরাপদ — Win8+, Rust std ব্যবহার করে |
| api-ms-win-core-synch-l1-2-0.dll (`WaitOnAddress`…) | হ্যাঁ | নিরাপদ — Win8+ API set, Rust std ব্যবহার করে |
| **dismapi.dll** | **নেই — সরানো হয়েছে** | ✅ runtime load (`dism.rs`) |
| **comctl32.dll** | **নেই** | ✅ আগের fix-ই বহাল (`subclass.rs` + manifest) |
| **wldp.dll** | **নেই** | ✅ runtime load (`query_lockdown_mode`) |

**মোট DLL: ১৭ → ১৬।** `dismapi` / `comctl32` / `wldp` /
`Dism*` / `GetWindowSubclass` / `WinVerifyTrust` / `WldpQuery` —
কোনোটাই import table-এ নেই। Manifest এখনো embedded আছে (`.rsrc`
section + `Microsoft.Windows.Common-Controls` v6 string যাচাই করা)।

## ৪. যাচাই (2026-12-24)

| যাচাই | ফলাফল |
|---|---|
| `cargo fmt --all -- --check` | পাস |
| `cargo test --workspace` (Linux host) | **৪৯২ পাস, ০ ফেল** (১৭টি suite) |
| `cargo check --workspace --target x86_64-pc-windows-gnu` | **০ error** |
| `cargo test --workspace --target x86_64-pc-windows-gnu --no-run` | পাস (Windows test-গুলো compile হয়) |
| `cargo clippy --workspace --target x86_64-pc-windows-gnu --all-targets` | **০ error** (১টি pre-existing warning: `tests/filesystem.rs`-এ unused import `format_native` — এই fix-এর নয়, ছোঁয়া হয়নি) |
| `cargo build --release -p kalaboot-windows --target x86_64-pc-windows-gnu` | পাস |
| Import table audit | dismapi/comctl32/wldp নেই ✅ |
| Manifest embedded | আছে ✅ (Common-Controls v6) |
| Real-disk write / network / process kill / signing / publish / push | **০টি** |
| খরচ | **০ টাকা** |

## ৫. সৎ সীমা

- **নতুন exe আসল Windows-এ চালিয়ে দেখা হয়নি** — এই VM-এ Windows নেই।
  ব্যবহারকারীকে Windows-এ চালিয়ে নিশ্চিত করতে হবে যে
  "Entry Point Not Found" আর আসে না। Import table-এ risky DLL আর নেই,
  তাই loader-এ আটকানোর কারণ থাকার কথা নয় — কিন্তু আসল Windows-এ চালানোই
  চূড়ান্ত প্রমাণ।
- ব্যবহারকারীর মেশিনে DISM না থাকলে Windows-To-Go / boot.wim পথে এখন
  পরিষ্কার error মেসেজ আসবে (exe crash করবে না); সাধারণ bootable USB
  বানানো তাতে আটকাবে না।
