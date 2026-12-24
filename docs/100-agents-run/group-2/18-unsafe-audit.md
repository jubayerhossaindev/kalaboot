# Agent 18 — Unsafe Code Audit

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## P0 ফিক্স — `dialogs.rs` null dereference (৯ + ১ জায়গা)

Group 4 বলেছিল ৬ জায়গা; গুনে দেখা গেল **৯টি unchecked
`&mut *ptr`** + `run_modal`-এ ১টি `Box::from_raw(ptr)`:

### করা হয়েছে (`crates/kalaboot-windows/src/dialogs.rs`)

1. **`dialog_data_mut(dlg) -> Option<&'static mut DialogData>` helper**
   (নতুন): null চেক এক জায়গায়; ৯টি `show_*` ফাংশন এখন এটি ব্যবহার করে,
   `None` পেলে dialog দেখানো বাতিল হয় (সঠিক failure value ফিরিয়ে:
   `false` / `return` / `SelectionResult::cancelled()` / `-1`)।
   - show_warning, show_wue, show_checksum, show_settings, show_about,
     show_license, show_selection, show_list, show_update_policy।
2. **`run_modal` → `Option<Box<DialogData>>`:** USERDATA পয়েন্টার এখন
   message loop-এর **আগে** (উইন্ডো জীবিত থাকতে) ধরা হয় — `DestroyWindow`-এর
   পর dead HWND-এ `GetWindowLongPtrW` 0 দিতে পারতো, আর `Box::from_raw(0)`
   UB হতো। null হলে `None` ফেরে (box leak মেনে নেওয়া — UB-এর চেয়ে নিরাপদ);
   ৬টি `let out = run_modal(...)` call site `let-else` দিয়ে সামলায়, ৩টি
   `let _ =` site অপরিবর্তিত।
3. `dialog_wndproc`-এর null চেক আগেই ছিল (অপরিবর্তিত)।
4. `open_dialog`-এর `Box::from_raw(ptr)` — শুধু window তৈরি ব্যর্থ হলে,
   আর ptr তখনই বানানো `Box::into_raw` — null হতে পারে না (নিরাপদ)।

### যাচাই

- `cargo check -p kalaboot-windows` পাস (এই Linux VM-এও)।
- `cargo test -p kalaboot-windows` — **৭৭ পাস, ০ ফেল**।
- Windows-এ live GUI যাচাই এখনো বাকি (VM নেই)।

## এই গ্রুপের অন্য ফাইলের unsafe যাচাই

| ফাইল | unsafe | রায় |
|---|---|---|
| `secureboot.rs` | **নেই** (pure Rust: SHA-1/SHA-256/DBX) | ✅ |
| `zip.rs` | **নেই** | ✅ |
| `vhd.rs` | **নেই** | ✅ |
| `wim.rs` | **নেই** (pure Rust decompressor) | ✅ |
| `process.rs` | `libc::kill` (Unix), Win32 `TerminateProcess` | FFI কল; handle/pointer যাচাই আছে |
| `smart.rs` | `SCSI_PASS_THROUGH_DIRECT` raw-pointer write, `ioctl` | `validate_scsi_passthrough` আগে চলে: CDB দৈর্ঘ্য ≤ 16, buffer ≤ 64 KiB + 16-aligned, opcode allowlist — ✅ |
| `pki.rs` | RSA/DER pure-Rust পোর্ট; `unwrap()` ১৭টি, সব test-helper-এ বা fixed-size slice-এ | ✅ (production panic পথ নেই) |

- কোথাও `unsafe fn`, `transmute`, `from_raw_parts`, `set_len`,
  `Box::leak`, `mem::forget` নেই — Group 4-এর মতোই।

## বাকি

1. `app.rs` HWND-`usize` পথে `IsWindow` গার্ড (P1)।
2. `cargo clippy` + `cargo miri` (FFI-ছাড়া অংশ) দিয়ে পুনঃযাচাই।
3. Windows VM-এ dialog-গুলো আসলে চালিয়ে দেখা।
