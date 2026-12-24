# Agent 8 — Unsafe Code Audit

**তারিখ:** 2026-12-24 · **Group 4** · **পদ্ধতি:** `grep -rn "unsafe" crates/ --include="*.rs"` — মোট **117টি** `unsafe` ব্যবহার; সব ফাইল ঘেঁটে শ্রেণিবদ্ধ করা হয়েছে

## সংখ্যা

| crate | ফাইল | unsafe-র ধরন |
|---|---|---|
| kalaboot-core | `disk.rs`, `drive_ext.rs`, `elevation.rs` | Windows API FFI কল |
| kalaboot-windows | `winutil.rs`, `dialogs.rs`, `app.rs`, `state.rs`, `locales.rs`, `darkmode_ext.rs`, `dialogs_ext.rs`, `uia.rs` | Win32 GUI FFI + raw pointer |

কোথাও `unsafe fn`, `transmute`, `from_raw_parts`, `set_len`, `Box::leak`, `mem::forget` **নেই** — সব `unsafe { … }` ব্লক FFI কলের জন্য।

## P0 — `dialogs.rs`: null `DialogData` পয়েন্টার dereference (UB ঝুঁকি)

`dialogs.rs`-এর অন্তত 6 জায়গায় (লাইন ~373, ~441, ~554, ~649 সহ `show_warning`/`show_wue`):

```rust
let ptr = unsafe { GetWindowLongPtrW(dlg, GWLP_USERDATA) as *mut DialogData };
let d = unsafe { &mut *ptr };   // ptr == 0 হলে UB
```

`GWLP_USERDATA` 0 হতে পারে যদি `WM_INITDIALOG` এখনো `SetWindowLongPtrW` না করে থাকে, অথবা dialog তৈরি ব্যর্থ হয়। `dlg.is_invalid()` চেক আছে, কিন্তু USERDATA সেট হওয়ার গ্যারান্টি দেয় না।

**সুপারিশ (ঠিক করা হয়নি — কারণ):** `dialog_data_mut(dlg) -> Option<&mut DialogData>` helper বানিয়ে সব call site-এ `None` হলে early-return করা। এই রানে ঠিক করা হয়নি কারণ `kalaboot-windows` এই Linux VM-এ কম্পাইল করা যায় না (Windows-only crate) — blind edit করে ভাঙার ঝুঁকি নেওয়া হয়নি। Windows-এ কম্পাইল করে ঠিক করতে হবে।

## P1 — FFI handle/buffer প্যাটার্ন (যাচাই করা হয়েছে)

- `disk.rs` `list_disks` / `system_disk_number` / `drive_letters_by_disk`: প্রতিটা `CreateFileW` handle-এর পর `CloseHandle` আছে ✅।
- `drive_ext.rs`: `close_handle` helper আছে; বেশিরভাগ পথে ব্যবহার হয় ✅।
- `GetSystemDirectoryW` বাফার `[0u16; 260]` + `len` চেক ✅ (তবে `MAX_PATH` 260 — long path-এ truncate হতে পারে, নোট)।
- `volume_disk_numbers` / `device_descriptor`: কাঁচা বাফার থেকে offset পড়া — bounds চেক আছে (`serial_off < buf.len()`, `off + 4 <= out.len()`) ✅। তবে `count` থেকে `with_capacity` — **এই রানে ঠিক করা হয়েছে** (Agent 9 দেখুন)।

## P1 — `app.rs`: HWND `usize`-এ রূপান্তর

`hwnd_addr`/`hwnd_from_addr` — HWND-কে `usize` করে thread-এ পাঠানো। HWND ধ্বংস হয়ে গেলে (window বন্ধ) worker-এর `post()` মৃত HWND-এ যাবে — `PostMessage` মৃত HWND-এ ব্যর্থ হয়, UB নয়, তবে `IsWindow` চেক যোগ করা ভালো।

## ইতিবাচক

- সব FFI `windows` crate (0.58) দিয়ে typed — কাঁচা `extern "C"` ব্লক কোথাও নেই।
- `PCWSTR(w.as_ptr())` — wide string null-terminated (`wide_null` helper) ✅; তবে `w` ভেক্টরটি কলের সময় alive থাকে — সব call site-এ একই expression-এ ব্যবহার ✅।

## বাকি

1. `dialogs.rs` null-check ফিক্স (Windows-এ কম্পাইল-সহ) — **P0**।
2. `IsWindow` গার্ড (P1)।
3. `cargo clippy` + `cargo miri` (FFI ছাড়া অংশ) দিয়ে পুনঃযাচাই।
