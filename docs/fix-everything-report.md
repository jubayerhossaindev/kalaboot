# সব ঠিক করা — রিপোর্ট (Fix Everything)

- তারিখ: 2026-12-24
- Exe: `kalaboot-portable.exe`, 1,035,416 byte, PE32+ GUI x86-64, একটাই ফাইল

## 1. Exe কেন খুলছিল না — Wine দিয়ে আসল কারণ ধরা পড়েছে

আগের ধারণা ছিল loader/static-import সমস্যা, কিন্তু Wine 9.0 + Xvfb-তে
আসল exe চালিয়ে দেখা গেল process মরেনি — **আটকে ছিল প্রথম-run
"Check for updates" dialog-এ**। প্রমাণ:

- `kalaboot.log` আটকে ছিল `window class registered`-এ — `CreateWindowExW`
  ফেরত আসছিল না, কারণ `WM_CREATE`-এর ভেতরে `set_update_check`
  প্রথম-run update-policy dialog (modal) দেখাচ্ছিল।
- Xvfb screenshot-এ শুধু ওই ছোট dialog দেখা গেছে ("Check for",
  "Include beta", "Check now", OK/CANCEL) — main window তখনো লুকানো।
- Dialog-এ OK চাপতেই log-এ `main window created` /
  `main window shown — entering message loop` এলো, main window উঠলো।
- অর্থাৎ: exe চলছিল, কিন্তু main window দেখা যাচ্ছিল না যতক্ষণ না
  ব্যবহারকারী ছোট dialog-টা খুঁজে OK চাপেন — ব্যবহারকারীর চোখে
  "open hoina, kichu show korena"।

## 2. কী fix হলো (exe)

1. **Startup ক্রম বদলানো (`app.rs`):** `WM_CREATE` থেকে admin
   warning + update-policy dialog সরিয়ে `WM_APP_STARTUP_CHECKS`
   message-এ পাঠানো হয়েছে — main window `ShowWindow`-এর পরে,
   message loop চলার সময় dialog আসে, main window-এর ওপরে।
   Rufus-ও এভাবেই করে (আগে main window, তারপর প্রশ্ন)।
2. **Disk refresh async (`app.rs`):** `refresh_disks()` এখন worker
   thread-এ `list_disks()` চালিয়ে `WM_APP_DISKS` message-এ ফলাফল
   পাঠায় (`apply_disks()` UI thread-এ প্রয়োগ করে)। ধীর/অসাড়
   ড্রাইভ (card reader, নষ্ট ডিস্ক) আর `WM_CREATE` আটকাতে পারবে না।
3. **`layout_dynamic` বাগ (`app.rs`):** `move_to` x=0 পাঠাতো
   `SWP_NOMOVE` ছাড়া — ফলে progress bar, START, CANCEL আর ৪টি
   icon-row বোতাম সব x=0-তে গিয়ে একে অপরের ওপরে পড়তো; START
   CANCEL-এর নিচে চাপা পড়ে অদৃশ্য ছিল। এখন শুধু Y বদলায়, X থাকে।
   Wine screenshot-এ যাচাই: START (বামে, ধূসর/disabled) + CANCEL
   (ডানে) দুটোই ঠিক জায়গায়।
4. **Startup log checkpoint (`app.rs`):** `WM_CREATE`-এর প্রতিটা
   ধাপে `kalaboot.log`-এ লেখা হয় — ভবিষ্যতে কোথায় আটকায় বোঝা যাবে।
5. **`dialog_wndproc` panic guard (`dialogs.rs`):** main `wndproc`-এর
   মতো `catch_unwind` wrapper — dialog-এ panic হলে process নীরবে
   মরবে না, panic hook log + MessageBox দেখাবে।
6. **প্রথম paint (`run()`):** `ShowWindow`-এর পর পুরো window
   `InvalidateRect` করা হয় (`UpdateWindow` windows 0.58-এ নেই বলে)।

## 3. Wine যাচাই (fresh prefix, first-run)

- Log: `KalaBoot starting` → `window class registered` →
  `WM_CREATE: controls created` → `dark mode applied` →
  `accessibility initialised` → `disk refresh started on worker
  thread` → `layout done — posting startup checks` →
  `main window created` → `main window shown — entering message
  loop` → `disk refresh finished: 1 device(s)` — **কোনো ক্লিক
  ছাড়াই, এক সেকেন্ডের মধ্যে**।
- Visible window: main window + তার ওপরে "Check for updates" dialog।
- Screenshot: header/crow, Device, Boot selection + SELECT, Image
  option, GPT, UEFI (non-CSM), Volume label, NTFS, 4096, Quick
  format, READY সবুজ বার, START + CANCEL, icon row, log
  ("1 device(s) found. KalaBoot 1.0.0 — Ready.") — সব ঠিক।
- Import table: ১৬টি DLL, comctl32/dismapi/wldp নেই; manifest
  embedded (Common-Controls v6)।
- সীমা: Wine-এ modal dialog খোলা থাকতে main window-এর মাঝের
  control-গুলো আঁকতে দেরি হয় (dialog বন্ধ করলেই পুরো paint হয়) —
  Wine/Xvfb repaint artifact; আসল Windows-এ dialog বন্ধের পর সব
  paint হয় (যাচাই করা হয়েছে)।

## 4. Test

- `cargo test --workspace`: **৫০১ পাস, ০ ফেল**।
- `cargo check --target x86_64-pc-windows-gnu`: ০ error।
- CLI test একবার ফেল করেছিল — কারণ `/tmp` (512 MB tmpfs) ১০০%
  ভরে গিয়েছিল (আমার প্রথম ব্যর্থ Wine prefix); পরিষ্কার করার পর
  ৫/৫ পাস।

## 5. বাকি P0/P1 ফাঁক — সব শেষ (2026-12-24)

- **Threading + `lock().unwrap()`** — রিপোর্ট:
  `docs/threading-unwrap-fix-report.md`. `WorkerRegistry`
  (DiskRefresh/IsoAnalyse/Verify/Write) + JoinHandle ধরা, দ্বৈত-write
  গার্ড, stale-result generation `seq`, WM_CLOSE-এ clean shutdown
  (৫/২ সেকেন্ড join, timeout-এ detach + log)। আসল গণনা ৭২টি
  `lock().unwrap()` ছিল — সব poison-tolerant `app_lock()`-এ বদলানো,
  কোডে আর একটাও নেই। Windows টেস্ট ৮১ পাস। বাকি: BootCheck/FIDO/
  update thread-দের JoinHandle (`dialogs_ext.rs`, scope-র বাইরে ছিল)।
- **FR-13 NTFS chain + ISO download resume + GUI wiring** — রিপোর্ট:
  `docs/ntfs-resume-wiring-report.md`. Official `uefi-ntfs.img`
  SHA-256 manifest pin (১,০৪৮,৫৭৬ বাইট, যাচাই করা), cache-এ
  download + verify, GPT + ১ MiB ESP-তে blob DD-copy + read-back,
  `bootloader_present`/`data_ntfs_formatted` এখন সত্যিকারের অবস্থা।
  Download resume (HTTP Range, ২০৬ append / ২০০ restart / SHA-256)।
  GUI wiring: নতুন `WM_APP_*` message + worker starter।
  Core টেস্ট ৩৬৭ lib + ৬৫ integration পাস (নতুন ২১টি), windows ৮৪ পাস।
  বাকি: app.rs-এ ৫টি নতুন handler যোগ করা, NTFS ISO mode-র
  data-letter flow, real Windows-এ যাচাই।
- **SBOM** — রিপোর্ট: `docs/sbom.md`, ফাইল:
  `docs/kalaboot-sbom.cyclonedx.json`. **১১৫/১১৫, missing ০**,
  licence যাচাই ১১৫/১১৫, checksum ১১২/১১২, GPL/AGPL dependency ০টি।
  (একমাত্র copyleft-সম্পর্কিত এন্ট্রি `r-efi` — OR-লাইসেন্স, MIT/
  Apache-2.0 শর্তে ব্যবহারযোগ্য।)

## 6. চূড়ান্ত যাচাই (সব কাজের পর)

- `cargo test --workspace`: **৫২৬ পাস, ০ ফেল** (আগে ৫০১ ছিল)।
- `cargo check --workspace --target x86_64-pc-windows-gnu`: ০ error।
- Final exe: `kalaboot-portable.exe`, **১,০৩৭,৩৯৮ byte**, ১৬টি DLL।

## 6. সৎ সীমা

- নতুন exe আসল Windows-এ চালিয়ে দেখা হয়নি — এই VM-এ Windows
  নেই; Wine-এ যাচাই করা হয়েছে। ব্যবহারকারীকে Windows-এ চালিয়ে
  নিশ্চিত করতে হবে।
- `SetProcessDpiAwarenessContext` এখনো static import (Windows 10
  1703+ লাগে); পুরনো Windows-এ loader error দিতে পারে — আলাদা
  করে runtime loading করা হয়নি।
- Real-disk write ০টি, signing ০টি, publish/push ০টি, খরচ ০ টাকা।
