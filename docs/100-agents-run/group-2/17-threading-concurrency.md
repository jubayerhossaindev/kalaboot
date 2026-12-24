# Agent 17 — Threading & Concurrency

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

> নোট: threading কোড (`app.rs`, `state.rs`, `dialogs_ext.rs`, `net.rs`)
> এই গ্রুপের অনুমোদিত ফাইলের বাইরে — তাই এখানে সুনির্দিষ্ট যাচাই +
> ফিক্সের design, কোড এডিট নয়।

## বর্তমান অবস্থা (কোড পড়ে যাচাই)

### Worker thread-গুলো — JoinHandle কোথাও রাখা হয় না

| স্থান | কাজ | Handle |
|---|---|---|
| `app.rs:512` | ISO analyse | dropped (detached) |
| `app.rs:521` | checksum verify | dropped (detached) |
| `app.rs:879` | **write/format — আসল disk লেখা** | dropped (detached) |
| `dialogs_ext.rs:1222, 1328, 1723` | download / update চেক | dropped (detached) |
| `net.rs:1378` | HTTP transport | `JoinHandle` ফেরে ✅ (একমাত্র সঠিকটি) |

### দ্বৈত write-এর ঝুঁকি — আংশিক সুরক্ষা আছে

- `on_start_clicked` (`app.rs:539`) lock ধরে `start_enabled()` চেক করে —
  UI-তে START disable থাকলে দ্বিতীয়বার শুরু হয় না।
- **কিন্তু:** চেক আর "running" state-এর flip-এর মাঝে lock ছাড়া হয়, আর
  BootCheck thread → `proceed_after_boot_check` পথে write শুরু হয়। দ্রুত
  দুবার START চাপলে (বা BootCheck চলতে আরেকবার চাপলে) দুটি write thread
  একই disk-এ লিখতে পারে। কোনো `OperationGuard` নেই।
- HWND `usize`-এ করে thread-এ পাঠানো হয় (`hwnd_addr`/`hwnd_from_addr`) —
  window বন্ধ হলে worker মৃত HWND-এ `post()` করে; `PostMessage` ব্যর্থ হয়
  (UB নয়), তবে `IsWindow` চেক নেই।

### `lock().unwrap()` — বেড়েছে

- এখন **৮৪ জায়গায়** (Group 4-এ ছিল ৫৭): `app.rs`-এ ৭১, `darkmode_ext.rs`
  ও `subclass.rs`-এ ১৩। Mutex poison হলে (কোনো thread panic করলে) UI
  thread panic করে — crash। এই গ্রুপের ফাইলে (`secureboot.rs`, `zip.rs`,
  `pki.rs`, `process.rs`, `smart.rs`, `vhd.rs`, `wim.rs`, `dialogs.rs`)
  **একটিও `lock()` নেই** — সমস্যাটা পুরোপুরি অনুমোদিত স্কোপের বাইরে।

## ফিক্সের design (পরের গ্রুপের জন্য, ফাইল:লাইন-সহ)

1. `state.rs`-এ `OperationGuard` যোগ করা:
   `Option<JoinHandle<()>>` + `Arc<AtomicBool>` cancel token + `operation:
   Option<OperationKind>`। `on_start_clicked` guard নেয় (ইতিমধ্যে চললে
   return), write thread শেষ হলে guard ছাড়ে।
2. `app()` lock-এর বদলে helper: `fn app_lock() -> MutexGuard` যা poison
   হলে `into_inner()` দিয়ে এগিয়ে যায় (log-এ সতর্কবার্তা-সহ) — ৮৪টি
   `unwrap()`-এর বদলে এক জায়গায়।
3. Disk TOCTOU: লেখার ঠিক আগে `is_safe_target` আবার চালানো + disk
   serial/size মিলিয়ে নেওয়া।
4. Cancel: token চেক করা write loop-এ (`write.rs` — chunk সীমায়)।

## বাকি

উপরের ৪টি — সবই `app.rs`/`state.rs`/`write.rs`-এ, এই রানে করা যায়নি।
