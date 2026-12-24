# Agent 19 — FFI

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## যাচাই (এই গ্রুপের ফাইলগুলোর FFI সীমানা)

### `smart.rs` — SCSI pass-through ✅

- `scsi_passthrough_direct`: `validate_scsi_passthrough` আগে চলে —
  CDB দৈর্ঘ্য ১..=১৬, buffer ≤ 0xFFFF + 16-byte aligned, direction ≤ ২,
  opcode allowlist (0x7e/0x7f বাতিল, 0xc0+ শুধু JMicron/SunPlus)।
- `spt.Cdb[..cdb.len()]` copy — দৈর্ঘ্য আগেই যাচাই করা, overflow নেই।
- `io` buffer `vec![0u8; struct_size + SENSE]` — fixed size, driver-দেওয়া
  count থেকে allocation নেই (Group 4-এ `disk.rs`-এর ফিক্সের মতো প্যাটার্ন)।

### `process.rs` — process terminate / privileges ✅

- `terminate_process_windows`: Win32 API, handle যাচাই আছে।
- `terminate_process_unix`: `libc::kill(pid, SIGTERM)` → wait → `SIGKILL` —
  শুধু অনুমোদিত PID-তে (blocking-process তালিকা থেকে আসে)।
- `enable_privileges_windows`: privilege enable-এর ফলাফল ফেরে (কোনো
  privilege নীরবে ধরে নেওয়া হয় না)।

### `pki.rs` — কোনো FFI নেই

- RSA/DER/X.509 pure-Rust পোর্ট; `windows` crate-ও ব্যবহার করে না।
- `unwrap()` ১৭টির সব test-helper (`oid_tlv` ইত্যাদি) বা fixed-size
  `try_into()`-তে — production-এ panic পথ নেই।

### `secureboot.rs` / `zip.rs` / `vhd.rs` / `wim.rs` — কোনো FFI নেই

- সব pure Rust।

## বাকি

1. `disk.rs` `volume_disk_numbers` clamp (Group 4-এ ঠিক হয়েছে) — এই রানে
   আবার যাচাই করা হয়েছে, ঠিক আছে।
2. `set_drive_layout` validated builder (Group 4-এর P1) — `disk.rs`-এ,
   এই গ্রুপের স্কোপের বাইরে।
3. Long-path (`MAX_PATH` 260) truncate নোট — `drive_ext.rs`-এ, স্কোপের বাইরে।
