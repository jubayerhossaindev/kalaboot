# GetWindowSubclass "Entry Point Not Found" Fix — রিপোর্ট

- তারিখ: 2026-12-24
- সমস্যা: ব্যবহারকারী Windows-এ `kalaboot-portable.exe` চালাতে গিয়ে পেয়েছেন:
  > `kalaboot-portable.exe - Entry Point Not Found`
  > `The procedure entry point GetWindowSubclass could not be located in the dynamic link library C:\Users\Jubayer\Downloads\kalaboot-portable.exe.`

## কারণ (আসল)

`GetWindowSubclass` / `SetWindowSubclass` / `RemoveWindowSubclass` /
`DefSubclassProc` — এই ৪টি function শুধু **comctl32.dll v6**-এ আছে
(Windows XP থেকে, visual-styles side-by-side assembly)। comctl32
**v5.82**-তে এগুলো নেই।

দুটো জিনিস একসাথে ভুল ছিল:

1. `windows` crate এই ৪টি function-কে **static import** হিসেবে
   `comctl32.dll` থেকে link করত — `darkmode_ext.rs` (dark-mode
   painting, ৭টি subclass) ও `uia.rs` (accessibility subclass) ব্যবহার
   করে। পুরনো exe-র import table-এ যাচাই করা হয়েছে:
   `comctl32.dll: DefSubclassProc, GetWindowSubclass,
   RemoveWindowSubclass, SetWindowSubclass`।
2. exe-তে **কোনো application manifest ছিল না** (`.rsrc` section-ই
   ছিল না)। Manifest ছাড়া Windows comctl32 v5.82 load করে, loader
   `GetWindowSubclass` resolve করতে পারে না, আর `main()` চলার আগেই
   process মরে যায় — তাই error-টা exe-র নামেই দেখায়, DLL-র নামে নয়।

## Fix — দুই স্তর (দুটোই করা হয়েছে)

### ১. Manifest embed (প্রধান fix, Rufus-ও এটাই করে)

- নতুন ফাইল `crates/kalaboot-windows/kalaboot.manifest`:
  `Microsoft.Windows.Common-Controls` v6 dependency,
  `supportedOS` (Windows 7/8/8.1/10/11), `dpiAware=true`।
- নতুন ফাইল `crates/kalaboot-windows/kalaboot.rc`:
  `1 24 "kalaboot.manifest"` (id 1 = CREATEPROCESS_MANIFEST_RESOURCE_ID,
  type 24 = RT_MANIFEST)।
- নতুন ফাইল `crates/kalaboot-windows/build.rs`: MinGW cross-build-এ
  `x86_64-w64-mingw32-windres` দিয়ে `.rc` compile করে object-টা
  link করে; MSVC target-এ `rc.exe` চেষ্টা করে; non-Windows target-এ
  কিছু করে না। windres/rc না পেলে warning দিয়ে এগোয় (silent fail নয়)।
- স্থায়ী link fix (build.rs-এই): MinGW-তে `wldp.dll` / `dismapi.dll`-এর
  import lib নেই বলে আগে `RUSTFLAGS="-L $PWD/.mingw-libs"` লাগত, কিন্তু
  flag-টা কোথাও save করা ছিল না — এবার build.rs নিজেই
  `cargo:rustc-link-search=native=<workspace>/.mingw-libs` দেয়, তাই
  ভবিষ্যতে আর flag মনে রাখতে হবে না।

### ২. Runtime loading + classic fallback (`src/subclass.rs`, নতুন)

৪টি function আর static import করা হয় না — `GetProcAddress` দিয়ে
runtime-এ resolve করা হয়। না পেলে (manifest ছেঁড়া থাকলে, পুরনো
Windows-এ) classic `SetWindowLongPtr(GWLP_WNDPROC)` fallback চলে:

- প্রতি window-এ chain: install order-এ রাখা, dispatch reverse order-এ
  (last-installed first) — v6-এর মতোই।
- `DefSubclassProc`-এর walk thread-local dispatch frame দিয়ে emulate
  করা হয়েছে (nested/re-entrant message-ও ঠিক থাকে)।
- v6-এর নিয়ম মেনে চলা: একই (proc, id) দুবার install করলে `FALSE`,
  `WM_NCDESTROY`-এ self-removal, chain খালি হলে original WNDPROC
  restore।
- Call-site একটাও বদলায়নি: `darkmode_ext.rs` ও `uia.rs`-এ শুধু import
  বদলে alias করা হয়েছে
  (`crate::subclass::{def_subclass_proc as DefSubclassProc, …}`)।

## যাচাই (2026-12-24)

| যাচাই | ফলাফল |
|---|---|
| `cargo test --workspace` (TMPDIR workspace-এ) | **৪৮১ পাস, ০ ফেল** |
| `cargo check -p kalaboot-windows --target x86_64-pc-windows-gnu` | **০ error** |
| `cargo fmt --check -p kalaboot-windows` | পাস |
| `cargo build --release -p kalaboot-windows --target x86_64-pc-windows-gnu` | সফল |
| Import table-এ `comctl32.dll` | **নেই** (আগে ৪টি function ছিল) |
| Import table-এ `Subclass` নামে কিছু | **নেই** |
| `.rsrc` section-এ manifest | **আছে** (১,৬৫৬ byte; Common-Controls v6, supportedOS, dpiAware যাচাই করা) |
| Subsystem | Windows GUI (console আসে না) |
| নতুন exe | `kalaboot-portable.exe`, **১,০২৪,৫২০ byte** (আগে ১,০০১,৬৯০) |

## পথে ঠিক করা pre-existing test ভাঙন (এই task-এর বাইরের, test-মাত্র)

`cargo test --workspace` চালাতে গিয়ে ৬০-agent run-এর লেখা test
ফাইলে ৩টি ভুল পাওয়া যায় — production কোডে নয়, শুধু test-এ:

- `tests/g5_security.rs`: `AuditKind::WriteFinished` বলে কোনো variant
  নেই — আসল নাম `WriteCompleted` (`"write_completed"`)।
- `tests/g5_i18n_settings.rs`: `"\x00\xff\xfe …"` string literal-এ
  `\xff`/`\xfe` out-of-range — byte string `b"…"` করা হয়েছে; আর
  corrupt file-এ fallback theme `System` (default), `Black` নয় —
  assertion `settings.rs`-এর documented behaviour অনুযায়ী ঠিক করা
  হয়েছে।
- SBOM test (`g5_sbom_every_component_is_in_cargo_lock`) একবার full
  run-এ fail করে, একা চালালে পাস করে — flaky; সমান্তরালে চলা আরেক
  agent তখন গাছ এডিট করছিল। শেষ full run-এ সব পাস।

## সীমা / বাকি

- নতুন exe আসল Windows-এ চালিয়ে দেখা হয়নি — এই VM-এ Windows নেই।
  ব্যবহারকারীকে Windows-এ চালিয়ে নিশ্চিত করতে হবে।
- Real-disk write ০টি, signing ০টি, publish/push ০টি, খরচ ০ টাকা।
