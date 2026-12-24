# Agent 5 — USB Speed Test (ইউএসবি গতি পরীক্ষা)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · কোড: `crates/kalaboot-core/src/speed.rs` (৩১১ → ~৫৬০ লাইন) · টেস্ট: lib-এ speed ৫ → ৯টি

## ১. এই run-এ যা যোগ হলো — GUI wiring (আগের run-এর প্রধান বাকি কাজ)

`kalaboot-windows` এই run-এ এডিট করা নিষেধ ছিল, তাই wiring-টি core-এ type + API হিসেবে pin করা হয়েছে — GUI লেখক এটাই অনুসরণ করবেন:

- **`SpeedTestPhase`** — `Idle / Writing / Reading / Done / Failed`, প্রতিটার GUI লেবেল (`"Writing test file…"`, ইত্যাদি)।
- **`SpeedTestUiState`** — GUI-র state machine: `start()` → `on_progress()` → `finish()` / `fail()`; `display_text()` স্ট্যাটাস লাইন দেয়; `recommended_follow_up()` — `Failing` হলে bad-block check-এর পরামর্শ, `Slow` হলে সতর্কতা, দ্রুত হলে কিছু না।
- **`GuiSpeedTestSpec`** — একক সত্যের উৎস: বোতামের লেবেল `"Test speed"`, ডিফল্ট আকার ৬৪ MiB, সতর্কতার সীমা ৫ MiB/s, temp ফাইলের নাম `kalaboot-speed-test.tmp`, **worker thread-এ চালাতেই হবে** (UI thread-এ নয় — ৬৪ MiB লেখা+পড়া কয়েক সেকেন্ড ব্লক করে)।
- **`run_speed_test_with_progress(dir, config, on_progress)`** — প্রতি chunk-এ progress callback (লেখা ০–০.৫, পড়া ০.৫–১.০); temp ফাইল `Drop` গার্ড দিয়ে সব exit path-এ মোছা হয় (আগের `run_speed_test`-এ error path-এ ফাইল থেকে যাওয়ার ঝুঁকি ছিল)।
- **`estimate_test_duration_secs(size, mib_per_sec)`** — লেখা+পড়া মিলিয়ে আনুমানিক সময়; গতি অজানা হলে `None` (GUI তখন spinner দেখাবে, ভুল সময় নয়)।

## ২. টেস্ট ফলাফল

```text
cargo test -p kalaboot-core --lib speed  →  9 passed (speed মডিউল), 0 failed
নতুন ৪টি:
- progress_callback_is_monotonic_and_temp_file_cleaned — progress কখনো পেছায় না, শেষে 1.0/Done, temp ফাইল মোছা
- progress_test_on_missing_dir_is_error_and_reports_failed_phase — অনুপস্থিত ডিরেক্টরি → Err(Io) + Failed phase
- ui_state_machine_and_follow_ups — Idle→Writing→Done, Failing-এ bad-block পরামর্শ, Fast-এ কিছু না
- estimate_duration_and_gui_spec — 64 MiB @ 64 MiB/s = 2 সেকেন্ড; spec কনস্ট্যান্ট pin
```

আগের ৫টি অপরিবর্তিতভাবে পাস। `cargo check -p kalaboot-core` পাস।

## ৩. শ্রেণিবিভাগ (অপরিবর্তিত, টেস্টে pin করা)

| MiB/s (লেখা) | Verdict | অর্থ |
|---|---|---|
| ≥ 100 | Fast | USB 3.x-শ্রেণি |
| 35–100 | Normal | সাধারণ USB 3.0 |
| 5–35 | Usb2 | USB 2.0-শ্রেণি |
| 1–5 | Slow | সন্দেহজনক ধীর — bad-block check-এর পরামর্শ |
| < 1 | Failing | নষ্ট হওয়ার পথে — স্টিক বদলান |

## ৪. বাকি

- [ ] `kalaboot-windows` app.rs-এ আসল বোতাম + worker thread + ফলাফল দেখানো (core API প্রস্তুত)।
- [ ] আসল USB স্টিকে পরিমাপ (Windows VM) — এখনো শুধু temp ফাইলে যাচাই।
- [ ] লেখার সময়ের live speed (`write.rs Progress`) আর এই টেস্টের একক (MiB/s) UI-তে একরকম রাখা।
