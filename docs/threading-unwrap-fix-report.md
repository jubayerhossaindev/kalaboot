# Threading + `lock().unwrap()` ফিক্স রিপোর্ট

**তারিখ:** ২০২৬-১২-২৪
**ফাইল:** `crates/kalaboot-windows/src/app.rs`, `crates/kalaboot-windows/src/state.rs` (শুধু এই দুটোই এডিট করা হয়েছে)
**সূত্র:** 100-agent run রিপোর্টের P0 (threading/দ্বৈত-write) ও P1 (`lock().unwrap()`)

## ১. সমস্যা কী ছিল

1. **Threading:** `app.rs`-এর ৪টি `std::thread::spawn` কলসাইটের `JoinHandle` কোথাও ধরা হতো না — thread detach হয়ে যেত। ফলে দ্বিতীয়বার START চাপলে আগের write চলা অবস্থায় আরেকটা write thread একই ডিস্কে লিখতে পারত (দ্বৈত-write → ডিস্ক corrupt), আর app বন্ধ হলেও thread-দের কেউ থামাত না।
2. **`lock().unwrap()`:** `app.rs`-এ ৭২টি সাইটে `app().lock().unwrap()` (টাস্কে ৮৪ বলা হয়েছিল, আসল গণনা ৭২ — `state.rs`-এ ০টি)। কোনো thread panic করে Mutex poison করলে প্রতিটি পরের `unwrap()` panic করত — পুরো UI মরে যেত।

## ২. কী ঠিক হলো

### Threading (P0) — `WorkerRegistry` (`state.rs`, নতুন)

- `WorkerKind` enum: `DiskRefresh` / `IsoAnalyse` / `Verify` / `Write`।
- `WorkerRegistry`: `register()` / `prune()` / `is_alive(kind)` / `any_alive()` / `alive_count()` / `take_all()`।
- `join_workers_timeout(handles, timeout)`: `is_finished()` পোল করে শেষ হওয়া handle join করে; timeout পেরিয়ে গেলে বাকিগুলো detach করে, কয়টা আটকে আছে তা সংখ্যায় ফেরত দেয়।
- `JoinHandle<()>` প্ল্যাটফর্ম-নিরপেক্ষ বলে এই লজিক `state.rs`-এ রাখা হয়েছে — Linux-এ unit-test চলে।

### `App` struct (`app.rs`)

- নতুন ফিল্ড: `workers: WorkerRegistry` ও `iso_analysis_seq: u64`।
- ৪টি spawn সাইটের সবাই এখন handle ধরে `workers.register(...)` করে:
  - `refresh_disks` — চলমান enumeration থাকলে দ্বিতীয়টা spawn-ই হয় না।
  - `on_iso_chosen` — ISO analyse; প্রতিবার `iso_analysis_seq` বাড়ে।
  - `start_verify` — SHA-256 verify; seq সাথে পাঠায়।
  - write thread (`proceed_after_boot_check`) — `WorkerKind::Write` হিসেবে রেজিস্টার।
- **দ্বৈত-write অসম্ভব:** `proceed_after_boot_check`-এর শুরুতে গার্ড — `state.writing == true` অথবা live Write worker থাকলে দ্বিতীয় START লগ লিখে ফিরে যায়।
- **দ্বৈত-BootCheck অসম্ভব:** `start_boot_check_for`-এর শুরুতে `boot_check_pending` গার্ড (BootCheck thread `dialogs_ext`-এর ভেতরে spawn হয়, ওই ফাইল এডিটের বাইরে বলে flag-ই গার্ড)।
- **Stale-result গার্ড:** `IsoAnalysedMsg` / `VerifyDoneMsg` / `VerifyProgressMsg`-এ `seq` যোগ হয়েছে; পুরোনো ISO-র analyse/verify ফল নতুন ISO-তে আর প্রয়োগ হয় না।
- **Clean shutdown:** `WM_CLOSE` এখন আর write চললে বন্ধ হতে অস্বীকার করে না — cancel flag সেট করে, write হলে ৫ সেকেন্ড (অন্যথায় ২ সেকেন্ড) পর্যন্ত join-এর জন্য অপেক্ষা করে, তারপর window বন্ধ করে। timeout পেরোলে আটকে থাকা thread detach হয় (শুধু `PostMessageW` করে, window না থাকলে সেটা নিরাপদে fail করে) আর `kalaboot.log`-এ লেখা হয়। `WM_DESTROY`-তে শেষ হওয়া worker-দের final drain হয়। `WM_APP_WRITE_DONE`-এ শেষ হওয়া handle prune হয়।

### `lock().unwrap()` (P1)

- নতুন helper `app_lock()` — `app().lock().unwrap_or_else(|e| e.into_inner())`, আর `progress_lock()` — `PROGRESS_VIEW`-এর জন্য।
- `app.rs`-এর **৭২টি** `app().lock().unwrap()` সাইটের সবকটিই `app_lock()` হয়েছে (৪টি `PROGRESS_VIEW.lock().unwrap()` → `progress_lock()` সহ)। `state.rs`-এ কোনো lock সাইট ছিল না। কোডে আর একটাও `lock().unwrap()` নেই (একমাত্র উল্লেখ `app_lock()`-এর doc comment-এ, উদাহরণ হিসেবে)।
- Poison হলেও UI চলবে: guard recover করে আগের state নিয়েই কাজ চালিয়ে যায়।

## ৩. টেস্ট ফলাফল

| চেক | ফলাফল |
|---|---|
| `cargo test -p kalaboot-windows` (Linux host) | **৮১ পাস, ০ ফেল** (৪টি নতুন টেস্ট সহ: `worker_registry_tracks_liveness`, `worker_registry_second_write_refused_while_busy`, `join_workers_timeout_joins_finished_and_reports_stuck`, `join_workers_timeout_empty_is_zero`) |
| `cargo check -p kalaboot-windows --target x86_64-pc-windows-gnu` | **০ error** |
| `cargo fmt --check` (app.rs/state.rs) | clean (dialogs.rs-এর diff আগে থেকেই ছিল, ছোঁয়া হয়নি) |

নোট: `app.rs` শুধু `#[cfg(windows)]`, তাই Linux-এ `cargo test` এটা কম্পাইল করে না — app.rs-এর যাচাই Windows টার্গেট `cargo check` দিয়েই হয়েছে। আসল Windows-এ চালিয়ে দেখা এখনো বাকি।

## ৪. কী বাকি / সীমাবদ্ধতা (সৎভাবে)

- **BootCheck / FIDO / update thread-দের JoinHandle ধরা যায়নি** — ওগুলো `dialogs_ext.rs`-এ spawn হয়, আর ওই ফাইল এই টাস্কের এডিট-সীমার বাইরে ছিল। BootCheck-এর জন্য `boot_check_pending` flag গার্ড আছে; FIDO/update thread-দের কোনো গার্ড/JoinHandle নেই — এটা আলাদা টাস্কে `dialogs_ext.rs` এডিট করে করতে হবে।
- **আসল Windows-এ পরীক্ষা হয়নি** — দ্বৈত-write গার্ড, shutdown timeout, poison recovery — সবই কোড-লেভেল যাচাই + Linux unit-test; Windows VM-এ চালিয়ে দেখা বাকি।
- **আগে থেকে থাকা warning:** `state.rs`-এ `status_line` never-used warning আগেও ছিল (app.rs এটা ডাকে না), এই ফিক্সের নয় — ছোঁয়া হয়নি।
- Timeout-এ আটকে থাকা write thread detach হয় — disk write তখনো background-এ চলতে পারে, তবে cancel flag সেট থাকায় `write_dd`/`write_iso_mode` থামার চেষ্টা করে। ৫ সেকেন্ডের বেশি আটকে থাকলে process বন্ধ হয়, thread-টি OS-এর হাতে ছেড়ে দেওয়া হয়।
