# Agent 7 — Threading & Concurrency যাচাই

**তারিখ:** 2026-12-24 · **Group 4** · **স্কোপ:** `crates/kalaboot-windows/src/app.rs` (worker threads), `crates/kalaboot-core/src/write.rs`, `badblocks.rs`

## কাঠামো

UI thread কখনো ব্লক হয় না: ভারী কাজ (`analyse_iso`, checksum verify, DD write, bad-block check) `std::thread::spawn` করা worker thread-এ চলে; ফলাফল `PostMessage` (`WM_APP_*`) দিয়ে UI thread-এ ফেরে। HWND `Send` নয় বলে thread-এ `usize` ঠিকানা পাঠিয়ে ভেতরে আবার HWND বানানো হয় (`hwnd_addr`/`hwnd_from_addr`) — এটা নথিভুক্ত ও সঠিক প্যাটার্ন।

## যাচাই করা হয়েছে

| বিষয় | ফল |
|---|---|
| Cancel | `Arc<AtomicBool>` cancel flag; `write_dd` প্রতি 1 MiB chunk-এ চেক করে; টেস্ট `dd_write_honours_cancel` পাস (বেসলাইনে) ✅ |
| Progress callback | `FnMut(Progress)` — worker thread থেকে `post()` করে UI-তে পাঠায়; callback নিজে UI touch করে না ✅ |
| `APP` global | `OnceLock<Mutex<App>>` — একটাই global mutex ✅ |
| `PROGRESS_VIEW` | `LazyLock<Mutex<…>>` ✅ |
| `Mutex` poisoning | ⚠️ `app().lock().unwrap()` **57 জায়গায়** — কোনো thread panic করলে mutex poisoned হয়, পরের সব `unwrap()` panic করে অ্যাপ ক্র্যাশ করবে (নিচে) |
| Thread handle | ⚠️ `std::thread::spawn` -এর `JoinHandle` **কোথাও রাখা হয় না** — thread detach হয়ে যায়; অ্যাপ বন্ধ হলে worker চলতে থাকে, আর দ্বিতীয়বার Start চাপলে দুটি write thread একসাথে চলতে পারে (নিচে) |
| Cancel ordering | ⚠️ অসামঞ্জস্য: `cancel.store(false, SeqCst)` (start-এ) কিন্তু `write_dd`/`badblocks` পড়ে `Ordering::Relaxed` — কাজ করে, কিন্তু একই flag-এ দুই ordering বিভ্রান্তিকর; `SeqCst` একরকম করা উচিত |
| Disk TOCTOU | ⚠️ write thread **আবার `list_disks()` করে** index দিয়ে ডিস্ক খোঁজে — Start চাপা ও write শুরুর মাঝে USB খুলে অন্য ডিস্ক লাগালে ভুল ডিস্কে লেখা হতে পারে (তবে `is_safe_target` গেট তখনো রক্ষা করে: system/non-removable ডিস্কে লেখা হবে না) |
| `writing` state | `g.state.writing = true` সেট হয়, কিন্তু thread শেষ হলে কোথায় `false` হয় তা WM_APP_DONE হ্যান্ডলারের উপর নির্ভরশীল — মাঝপথে panic হলে UI চিরকাল "Writing" দেখাবে |
| Data race (Rust অর্থে) | ✅ `unsafe` ছাড়া shared mutable state নেই; `Send`/`Sync` কম্পাইলার ধরে |

## ঝুঁকি (অগ্রাধিকার ক্রমে)

1. **P0 — দ্বিতীয় Start / detach করা thread।** `JoinHandle` না রাখায় একসাথে দুটি write চলতে পারে; `writing` flag শুধু UI-স্তরে, thread-স্তরে কোনো guard নেই। **সুপারিশ:** `App`-এ `Option<JoinHandle>` + `writing` গার্ড রাখা; Start-এ ইতিমধ্যে চললে বোতাম disabled (এখন `start_enabled()` আছে, কিন্তু thread panic হলে সেটা আটকে থাকে)।
2. **P1 — mutex poisoning।** `lock().unwrap()`-এর বদলে `lock().unwrap_or_else(|e| e.into_inner())` বা একটি `app_lock()` helper — poisoned হলেও state উদ্ধার করা।
3. **P1 — TOCTOU।** Write thread-এ `list_disks()` না করে Start-এর সময় পাওয়া `Disk` (serial + size + index) clone করে পাঠানো; লেখার আগে serial/size আবার মিলিয়ে নেওয়া।
4. **P2 — ordering একরকম করা** (`SeqCst` সর্বত্র)।

## বাকি

1. উপরের 4টি ফিক্স (Windows-এ কম্পাইল/টেস্ট-সহ — এই Linux VM-এ `kalaboot-windows` যাচাই করা যায়নি)।
2. Cancel-এর পর disk-কে "incomplete" হিসেবে চিহ্নিত করার UI প্রবাহ যাচাই (core টেস্টে আছে, GUI-তে দেখা বাকি)।
