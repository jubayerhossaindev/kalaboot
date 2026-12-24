# Agent 9 — FFI (Windows API) যাচাই

**তারিখ:** 2026-12-24 · **Group 4** · **স্কোপ:** `crates/kalaboot-core/src/disk.rs`, `drive_ext.rs`, `elevation.rs`, `smart.rs` (Windows cfg); `kalaboot-windows` FFI-ও Agent 8-এ আছে

## যাচাই করা হয়েছে

সব FFI `windows` crate 0.58-এর typed binding দিয়ে — কাঁচা `extern "C"` নেই। ব্যবহৃত API: `CreateFileW`, `DeviceIoControl` (disk geometry, storage property, volume extents, layout, dismount), `CloseHandle`, `FlushFileBuffers`, `GetLogicalDriveStringsW`, `GetVolumeInformationByHandleW`, `DefineDosDeviceW`/`DeleteVolumeMountPointW`/`SetVolumeMountPointW`, `GetSystemDirectoryW`, `IsUserAnAdmin`।

## ফিক্স ১ (করা হয়েছে): driver-দেওয়া `count` থেকে unbounded allocation

`disk.rs` `volume_disk_numbers` (`IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`):

```rust
// আগে:
let count = u32::from_le_bytes(out[0..4]...) as usize;
let mut disks = Vec::with_capacity(count);   // count driver-এর দেওয়া!
// পরে: count = raw_count.min((returned - 4) / 24)
```

`count` ড্রাইভার/ডিভাইস থেকে আসে; বড় (বা ভুল) মান দিলে `with_capacity` মাল্টি-GiB allocation চেষ্টা করত। এখন বাফারে আসলে যতগুলো entry ধরেছে তার বেশি নেওয়া হয় না। একই প্যাটার্ন `drive_ext.rs` `get_drive_layout_raw`-এ নেই (`truncate(returned)` সঠিক) ✅।

## ফিক্স ২ (এই রানের বাইরে নয়, Agent 6-এ): ZIP নয়, FFI নয় — দেখুন 06

## পাওয়া ভুল / ঝুঁকি

| # | জায়গা | সমস্যা | মাত্রা |
|---|---|---|---|
| 1 | `disk.rs` `device_descriptor` | `STORAGE_DEVICE_DESCRIPTOR` কাঁচা offset থেকে পড়া (`buf[6]`, `buf[8]`, `buf[12..16]`) — struct-এর বদলে ম্যাজিক offset; Windows-এ field layout বদলালে নীরবে ভুল serial/bus দেবে। কোডে নিজেই স্বীকার করা ("avoids depending on the struct's exact shape") | P2 — typed struct ব্যবহার করা উচিত |
| 2 | `drive_ext.rs` `set_drive_layout` | caller-এর দেওয়া কাঁচা `layout_bytes` কোনো যাচাই ছাড়া `IOCTL_DISK_SET_DRIVE_LAYOUT_EX`-এ পাঠায় — ভুল বাইট = পার্টিশন টেবিল নষ্ট। caller-কে validated builder দিয়ে বাইট বানাতে হবে | P1 — builder + length/MBR-GPT যাচাই যোগ করা |
| 3 | `disk.rs` `open_device` | `CreateFileW` GENERIC_READ\|GENERIC_WRITE দিয়ে খোলে — শুধু তথ্য পড়ার (`list_disks`) সময়ও write access চাওয়া হয়; এতে অন্য প্রোগ্রাম খোলা ডিস্কে ব্যর্থ হতে পারে | P2 — read-only পথে `GENERIC_READ` |
| 4 | `elevation.rs` `IsUserAnAdmin` | সঠিক ✅ | — |
| 5 | `GetSystemDirectoryW` বাফার 260 | long path-এ truncate; `len == 0` চেক আছে কিন্তু truncate শনাক্ত করা হয় না | P2 |

## যাচাই করা হয়নি (সীমা)

Windows-এ কম্পাইল/চালানো এই Linux VM-এ সম্ভব নয় — `#[cfg(windows)]` কোড শুধু পড়ে যাচাই করা হয়েছে, কম্পাইলার দিয়ে নয়। `kalaboot-windows` GUI FFI-ও একই সীমা।

## বাকি

1. `device_descriptor`-এ typed `STORAGE_DEVICE_DESCRIPTOR`।
2. `set_drive_layout`-এ validated layout builder।
3. `list_disks`-এ read-only open।
4. Windows VM/CI-তে `cargo check --target x86_64-pc-windows-msvc` দিয়ে FFI পুনঃযাচাই।
