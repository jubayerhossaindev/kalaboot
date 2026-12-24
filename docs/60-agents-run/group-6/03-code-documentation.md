# Agent 3 — Code Documentation: ফাঁক ও যোগ করা rustdoc

তারিখ: 2026-12-24 | Group 6

## ১. পরিমাপ (একই স্ক্রিপ্টে আগে/পরে)

- গণনার নিয়ম: `crates/`-এর সব `.rs` (tests ও `locales.rs` বাদ) — `pub fn/struct/enum/trait/const/static/mod/type` আইটেমের ঠিক উপরে `///` আছে কি না।
- **আগে: ২০৭টি pub আইটেমে doc comment ছিল না। পরে: ১১৮টি।**
- **যোগ করা হয়েছে: ১০১টি `///` doc comment** (৮টি ফাইলে, শুধু comment — কোডের logic-এ কোনো পরিবর্তন নেই)।

## ২. কী যোগ করা হয়েছে (ফাইল অনুযায়ী)

| ফাইল | যোগ | বিষয় |
|---|---|---|
| `kalaboot-core/src/smart.rs` | ৪০ | ATA command কোড (0x06 TRIM, 0x2f READ LOG EXT, 0xec IDENTIFY…), SMART সাবকমান্ড (0xd0–0xda), SPTI স্ট্যাটাস কোড, USB bridge pass-through opcode |
| `kalaboot-core/src/dos.rs` | ১৯ | FAT12 layout constants (rootdir offset, cluster size, dirent attr bits), DiskCopy image offset/size/hash, `fd_get_kbdrv` |
| `kalaboot-core/src/stdfn_ext.rs` | ৯ | Windows version কোড (XP 0x51 → Windows 11 0xB0) |
| `kalaboot-core/src/process.rs` | ৮ | NTSTATUS কোড (0xC000_0004 ইত্যাদি), READ/WRITE/DELETE access bit |
| `kalaboot-core/src/zip.rs` | ৭ | ZIP signature (`PK\x01\x02`…), ZIP64, METHOD_DEFLATE, `is_stored`, `write_file` |
| `kalaboot-core/src/winutil.rs` | ১১ | Win32 GUI helper (`hinstance`, `pcw`, `set_text`/`get_text`, combo, checkbox, font) |
| `kalaboot-core/src/hash.rs` | ২ | `sha1_file`, `sha512_file` |
| `kalaboot-core/src/syslinux.rs` | ৫ | `SyslinuxVersion::new/major/minor`, `ADV_MAGIC`, `MBOOT_C32` |

প্রতিটি doc-এর অর্থ সংশ্লিষ্ট spec/constant-এর মান থেকে যাচাই করা (ATA spec, FAT layout, ZIP spec, Win32 API) — অনুমান করে লেখা হয়নি।

## ৩. যাচাই

- `rustfmt --check`: এডিট করা ৮টি ফাইলের মধ্যে ৭টি clean; `zip.rs`-এ শুধু পুরনো test কোডের (line 613) formatting diff — আমার যোগ করা লাইনে নয়।
- `cargo test -p kalaboot-core --lib`: **এই মুহূর্তে কম্পাইল হয় না — কারণ `src/net.rs` (line 648-এর কাছে, `WinHttpTransport::get`) অন্য কোনো এজেন্ট/প্রসেস একই সময়ে এডিট করছে** (mtime 2026-12-24 00:49:56, আমার কাজের মাঝখানে পরিবর্তিত)। আমার পরিবর্তন শুধু `///` comment, তাই এই ব্যর্থতার কারণ নয়। net.rs স্থির হলে আবার টেস্ট চালাতে হবে।
- `cargo` এই shell-এ PATH-এ ছিল না — `~/.cargo/bin/cargo` দিয়ে চালানো হয়েছে।

## ৪. বাকি ১১৮টির বিশ্লেষণ (কেন সব করা হয়নি)

- `lib.rs`-এর ~৩০টি: `pub use` re-export লাইন — এগুলোতে doc দিতে হলে প্রতিটি re-export গ্রুপে `///` বসাতে হয়; ভুল তথ্য দেওয়ার ঝুঁকি এড়াতে এই রানে করা হয়নি।
- `disk.rs` / `elevation.rs`-এর কিছু: private `mod imp`-এর ভেতরের `pub fn` — বাইরে থেকে দেখা যায় না, rustdoc-এর জন্য বাধ্যতামূলক নয়।
- বাকি: `wue_ext.rs`-এর UNATTEND_* bitflag constants (~২০), `state.rs`-এর enum `label()` মেথড, `darkmode_ext.rs`/`uia.rs`/`theme.rs`-এর কিছু helper — পরের রানে, প্রতিটার অর্থ যাচাই করে যোগ করতে হবে।
- **নিয়ম প্রস্তাব:** নতুন pub আইটেমে `///` ছাড়া মার্জ নয়; CI-তে `cargo doc --no-deps` + missing-docs গণনা যোগ করা যেতে পারে (তবে `#![warn(missing_docs)]` চালু করার আগে বাকি ১১৮টি শেষ করতে হবে, নইলে CI লাল হবে)।
