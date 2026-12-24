# Exe খোলে না, কিছু show করে না — Fix রিপোর্ট

- তারিখ: 2026-12-24
- Exe: `kalaboot-portable.exe`, **1,032,573 byte**, PE32+ GUI x86-64
- রিপোর্ট: ব্যবহারকারী Windows-এ exe চালিয়েছেন — কোনো window আসে না, কিছু show করে না। আগের দুটো "Entry Point Not Found" error (GetWindowSubclass, DismApplyImage) ইতিমধ্যে ঠিক ছিল।

## কারণ (code audit-এ যা পাওয়া গেল)

Startup path-এ তিনটি নীরব-মৃত্যুর (silent-death) পথ ছিল — সবগুলোই
`windows_subsystem = "windows"` বলে আরও ভয়াবহ, কারণ console নেই,
তাই process মরলেও ব্যবহারকারী কিছুই দেখতে পান না:

1. **`run()`-এ `RegisterClassExW`-এর ফল ignore করা হতো** — register
   fail করলে `CreateWindowExW`-ও fail করত, আর `run()` শুধু `return 1`
   করত — কোনো MessageBox নেই, কোনো log নেই।
2. **`CreateWindowExW` fail করলে একইভাবে শুধু `return 1`** —
   `.unwrap_or_default()` দিয়ে invalid HWND নিয়ে চুপচাপ বেরিয়ে যাওয়া।
3. **WM_CREATE-এ panic হলে process নীরবে মরে যেত** — `wndproc`
   `extern "system"` function; WM_CREATE-এর ভেতরে প্রায় ২০টি
   `app().lock().unwrap()`, `create_controls`, `refresh_disks()`,
   first-run update-policy dialog, subclassing — যেকোনো একটায় panic
   হলে unwind FFI boundary পেরিয়ে abort হয়, console না থাকায় কিছু
   দেখা যায় না। একই কথা `progress_wndproc`-এর ক্ষেত্রেও।
4. `run()`-এ `CreateWindowExW`-এর পর `app().lock().unwrap()` —
   WM_CREATE panic-এর পর lock poisoned থাকলে এখানেও panic হতো।

অন্য সন্দেহগুলো যাচাই করে বাদ দেওয়া হয়েছে: window placement
restore `clamp_to_screen` দিয়ে screen-এর ভেতরে রাখা হয় (off-screen
হওয়ার কথা নয়), window size 580×1120, `ShowWindow(SW_SHOWDEFAULT)`
ঠিক আছে, manifest embedded আছে, import table-এ risky DLL নেই।

## কী fix হলো

**নতুন মডিউল `crates/kalaboot-windows/src/startup.rs`:**
- **Panic hook** — যেকোনো panic `kalaboot.log`-এ লেখে (exe-র পাশে)
  আর MessageBox-এ দেখায়; hook-এর ভেতরে panic হলে recurse হয় না
  (re-entrancy guard)।
- **`startup_log()`** — exe-র পাশে `kalaboot.log`-এ timestamp-সহ
  লাইন লেখে (best-effort, কখনো panic করে না)।
- **`show_fatal()`** — fatal startup error-এর MessageBox।

**`crates/kalaboot-windows/src/app.rs`:**
- `run()` — শুরুতেই panic hook install + "KalaBoot starting" log;
  `RegisterClassExW` atom 0 হলে Win32 error code-সহ log + MessageBox
  + return 1; `CreateWindowExW` Err / invalid HWND হলে একইভাবে log +
  MessageBox (WM_CREATE panic-এ hook ইতিমধ্যে box দেখিয়ে থাকলে
  দ্বিতীয় box দেখায় না — `STARTUP_PANIC` flag); window create-র পর
  "main window created", ShowWindow-এর পর "main window shown —
  entering message loop" log।
- `wndproc` ও `progress_wndproc` — `catch_unwind` wrapper যোগ:
  panic ধরা পড়লে hook ইতিমধ্যে log + box দেখিয়েছে, তাই WM_CREATE
  -1 ফেরত দেয় (window destroy হয়, `CreateWindowExW` fail করে,
  `run()` সেটা report করে), অন্য message drop করা হয়।

## যাচাই (2026-12-24)

| যাচাই | ফলাফল |
|---|---|
| `cargo test --workspace` | **৪৯৬ পাস, ০ ফেল** (core 349, windows 77, CLI 5, integration 65) |
| `cargo fmt --check` | পাস |
| `cargo check -p kalaboot-windows --target x86_64-pc-windows-gnu` | **০ error** (১১৬টি pre-existing warning) |
| Release build | পাস — `kalaboot.exe` 1,032,573 byte |
| Subsystem | Windows GUI |
| Import table | ১৬টি DLL — comctl32 / dismapi / wldp **নেই** |
| Manifest (.rsrc) | embedded আছে — Common-Controls v6 যাচাই করা |

## নোট

- **MinGW হারিয়ে গিয়েছিল:** এই VM-এ `x86_64-w64-mingw32-gcc`
  আর ছিল না (VM restart/replace-এ `/usr`-এর install মুছে যায়),
  তাই release build প্রথমে fail করেছিল। `/var/cache/apt/archives/`-এ
  আগের ১১টি .deb cache-এ ছিল বলে `dpkg -i` দিয়ে ~৭ সেকেন্ডে
  ফিরিয়ে আনা হয়েছে, download লাগেনি।
- একবার test run-এ ২ পাস / ৩ ফেল দেখা গিয়েছিল — সেটা আসল fail
  নয়, আমার নিজের `.tmp-test` ডিরেক্টরি মুছে দেওয়ার race ছিল;
  তার পরের দুই পূর্ণ run-এ সব পাস (exit 0)।
- নতুন exe আসল Windows-এ চালিয়ে দেখা হয়নি — এই VM-এ Windows
  নেই। এবার কিছু না খুললে আর নীরবে মরবে না: MessageBox-এ error
  দেখাবে আর exe-র পাশে `kalaboot.log` লিখবে।

## ব্যবহারকারীকে কী করতে হবে

1. নতুন `kalaboot-portable.exe` Windows-এ চালান।
2. Window খুললে — সমস্যা মিটেছে।
3. না খুললে — এবার একটা **error MessageBox আসবে**, আর exe-র পাশে
   **`kalaboot.log`** ফাইল তৈরি হবে। ওই log ফাইলটা পাঠিয়ে দিলে
   দেখা যাবে startup ঠিক কোন ধাপে আটকেছে
   ("KalaBoot starting" → "window class registered" →
   "main window created" → "main window shown")।
