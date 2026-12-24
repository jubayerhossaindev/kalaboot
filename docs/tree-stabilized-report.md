# গাছ স্থিতিশীল রিপোর্ট — KalaBoot Portable EXE

- তারিখ: 2026-12-24
- কাজ: compile error ঠিক করে portable exe বানানো
- ফলাফল: **গাছ স্থিতিশীল — `cargo check` দুই target-এই ০ error, test ৪২৮ পাস, portable exe তৈরি**

## Portable EXE

- ফাইল: [kalaboot-portable.exe](sandbox://workspace/kalaboot/kalaboot-portable.exe)
- আসল পথ: `target/x86_64-pc-windows-gnu/release/kalaboot.exe`
- আকার: **1,001,690 byte (~980 KB)** — ১০ MB লক্ষ্যের অনেক নিচে
- ধরন: PE32+ executable (GUI) x86-64, MS Windows
- একটাই ফাইল — install লাগবে না, portable
- SHA-256 (প্রথম ১৬ অক্ষর): `24b2ef720005d796…`

## কী error ছিল, কী ঠিক হলো

মোট ঠিক করা error: **১২টি (kalaboot-core, Windows target) + ১টি (kalaboot-windows test) + link error ২টি**।

### ১. kalaboot-core — Windows target-এ ১২টি error

| Error | কারণ | ঠিক |
|---|---|---|
| `WinVerifyTrustEx` / `WINTRUST_DATA` / `WINTRUST_DATA_0` import হয় না (E0432) | windows 0.58-এ এগুলো `Win32_Security_Cryptography` feature-এর পেছনে | `crates/kalaboot-core/Cargo.toml`-এ feature যোগ: `Win32_Security_Cryptography` |
| `HKEY` import হয় না, ৩ জায়গায় (E0432) | windows 0.58-এ `HKEY` `Win32::Foundation`-এ নেই, `Win32::System::Registry`-তে আছে | ভুল `use` ৩টি লাইন মোছা — পাশের `Registry::*` glob import-এই `HKEY` আছে |
| `IsUserAnAdmin` পাওয়া যায় না (E0433) | `Win32::UI::Shell` feature চালু ছিল না | Feature যোগ: `Win32_UI`, `Win32_UI_Shell` |
| `GENERIC_READ` / `GENERIC_WRITE` পাওয়া যায় না (E0425) | এগুলো `Win32::Foundation`-এ, `Storage::FileSystem`-এ নয় | `smart.rs`-এ সঠিক import যোগ |
| `proc as usize` (E0605) | `FARPROC` হলো `Option<fn>` — `as usize` করা যায় না | `proc.is_none()` দিয়ে যাচাই (সমান্তরাল agent-এর সঙ্গে মিলে ঠিক হয়েছে) |
| `OpenProcessToken` পাওয়া যায় না (E0425) | এটা `Win32::System::Threading`-এ, `Win32::Security`-তে নয় | `process.rs`-এ সঠিক import যোগ |
| `encode_wide` method নেই (E0599) | `OsStrExt` trait scope-এ ছিল না | `pki.rs`-এ `use std::os::windows::ffi::OsStrExt;` যোগ |
| `HWND(-1)` (E0600 + E0308) | `HWND` ভেতরে `*mut c_void`, `-1` (usize) নেওয়া যায় না | `HWND(-1isize as *mut core::ffi::c_void)` — C কোডের `INVALID_HANDLE_VALUE`-এর সমতুল্য |
| `pwszURLReference: PCWSTR::null()` (E0308) | `WINTRUST_DATA.pwszURLReference` `PWSTR` চায় | `PWSTR::null()` ব্যবহার |

### ২. kalaboot-windows — test build-এ ১টি error

- `locales.rs:16649`-এ `kalaboot_core::locfile::...` ব্যবহার হয়, কিন্তু `kalaboot-core` dependency শুধু `cfg(windows)`-এ gate করা ছিল — Linux host-এ test build ভাঙত।
- ঠিক: `crates/kalaboot-windows/Cargo.toml`-এ `kalaboot-core` dependency unconditional করা হয়েছে (core Linux-এও compile হয়, Windows-only অংশ ভেতরে cfg-gated)।

### ৩. Link error — MinGW-তে ২টি import lib ছিল না

- `cannot find -lwldp` — MinGW-তে `wldp.dll`-এর import lib নেই। `dlltool` দিয়ে `libwldp.a` বানানো হয়েছে (wldp.dll-এর আসল export list দিয়ে)।
- `undefined reference to DismApplyImage` — MinGW-তে `dismapi.dll`-এর import lib নেই। একইভাবে `libdismapi.a` বানানো হয়েছে।
- দুটো lib আছে: `~/workspace/kalaboot/.mingw-libs/` (`libwldp.a`, `libdismapi.a` + `.def` ফাইল)।
- **আবার build করতে হলে:** `RUSTFLAGS="-L $PWD/.mingw-libs" cargo build --release -p kalaboot-windows --target x86_64-pc-windows-gnu` — এই flag ছাড়া link ভাঙবে।

### ৪. GUI subsystem

- প্রথম build-এ exe **console**-subsystem হয়েছিল — ডাবল-ক্লিকে console window আসত।
- ঠিক: `crates/kalaboot-windows/src/main.rs`-এ `#![cfg_attr(not(test), windows_subsystem = "windows")]` যোগ — এখন **GUI**-subsystem exe, console আসে না। Test-এ console থাকে, তাই test output দেখা যায়।

## যাচাই (2026-12-24)

| যাচাই | ফলাফল |
|---|---|
| `cargo check --workspace` (Linux host) | **০ error** |
| `cargo check --workspace --target x86_64-pc-windows-gnu` | **০ error** |
| `cargo test --workspace` (TMPDIR workspace-এ — দেখুন নিচে) | **৪২৮ পাস, ০ ফেল** |
| `cargo build --release -p kalaboot-windows --target x86_64-pc-windows-gnu` | **সফল**, exe তৈরি |
| `file kalaboot.exe` | PE32+ executable (GUI) x86-64, for MS Windows |

## নোট

- **Test-এর ১টি fail পরিবেশের কারণে ছিল, কোডের নয়:** `/tmp` tmpfs মাত্র ৫১২ MB (১২৪ MB খালি), আর `core_api` test ৩×৬৪ MB ফাইল বানায় — "No space left on device" হতো। `TMPDIR` workspace-এ (`$PWD/.tmp-test`) দিয়ে চালালে সব পাস হয়। আসল Windows-এ বা বড় `/tmp`-এ এই সমস্যা নেই।
- **Warning:** `cargo check`-এ ১১১টি warning (বেশিরভাগ unused/dead code) আর ১টি manifest warning (`kalaboot-core` dependency Linux host build-এ unused দেখায় — কারণ Windows-only মডিউল host-এ compile হয় না; Windows target ও test-এ ব্যবহৃত হয়)। Warning-গুলো build আটকায় না।
- **সমান্তরাল কাজের কথা:** এই কাজের সময় ১০০% port-এর agent-ও একই crate এডিট করছিল — `dev_ext.rs` (১৬টি error) ও `wim.rs` (৪টি error) সে নিজেই ঠিক করেছে; ফাইল স্থির হওয়ার পর যাচাই করা হয়েছে। তার কাজ শেষ হওয়ার পর আবার `cargo check` + test চালিয়ে নিলে ভালো হয়।
- **চালিয়ে দেখা হয়নি:** exe আসল Windows-এ চালিয়ে দেখা হয়নি (এই VM-এ Windows নেই)। GitHub Actions-এর Windows runner-এ চালিয়ে দেখা পরের ধাপ।
- **সীমা মানা হয়েছে:** real-disk write ০টি, signing ০টি, publish ০টি, push ০টি, খরচ ০ টাকা।
