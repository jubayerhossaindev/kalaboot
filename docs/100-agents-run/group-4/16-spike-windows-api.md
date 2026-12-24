# Agent 16 — Spike Windows API — ফাঁক নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** Windows API port-এর ফাঁক — Rufus-এর C API call-গুলো Rust-এ কতটা port হয়েছে।

## যাচাই

- **Port fidelity audit (2026-12-24):** Rufus-এর 30টি `.c` ফাইল সবগুলো port করা — **30/30, কোনো ফাইল skip নয়, কোনো stub রাখা হয়নি** (audit-এর দাবি)। KalaBoot সমতুল্য: `core` ৩৮টি মডিউল + `windows` ১৪টি ফাইল।
- **Test:** `cargo test --workspace` **৪২৮ পাস, ০ ফেল** (নিজে চালিয়ে যাচাই) — core lib ৩২৩, core integration ২৩, CLI ৫, windows ৭৭।
- **Windows API-র আসল call আছে:** SetupDi enumeration (`dev_ext.rs`), VDS COM (`vds.rs` ~১,৩০০ লাইন), fmifs `FormatEx`/`Chkdsk` (`format_ext.rs`), `WinVerifyTrust` (`secureboot.rs`/`pki.rs`), Restart Manager + `NtQuerySystemInformation` (`process.rs`), `DeviceIoControl` + SAT CDB (`smart.rs`), WinHTTP (`net.rs`)।
- **কোডে কোনো `todo!`/`unimplemented!` নেই** (non-test কোডে) — grep করে যাচাই করা।
- **Cross-check:** `cargo check --workspace --target x86_64-pc-windows-gnu` 0 error (audit-এর দাবি) — এই run-এ আবার চালানো হয়নি, কারণ এই VM-এ Windows target toolchain যাচাই করা হয়নি।

## ফাঁক — সৎভাবে

1. **Non-Windows stub:** `drive_ext.rs`-এ Windows-only drive operation-গুলোর non-Windows সংস্করণ `NotSupported` ফেরত দেয় — এটা নকশা অনুযায়ী platform gate, ফাঁক নয়। কিন্তু এর মানে: **Linux-এ disk/ISO-write পথের আসল behaviour যাচাই করা যায় না** — শুধু signature ও error পথ যাচাই হয়েছে।
2. **Windows-এ আসল চালানো হয়নি:** GUI, disk enumeration, format, DD write — কোনোটাই Windows-এ চালানো হয়নি (এই VM Linux)। `cargo test` Linux-এ পাস করেছে, Windows-এ test চালানো বাকি (GitHub Actions Windows runner — Phase 38 CI, এখনো GitHub-এ চলেনি)।
3. **Clippy warning:** audit-এ 152 warning (বেশিরভাগ dead_code — port করা কিন্তু এখনো call হয়নি এমন API) — port করা API-র একটা অংশ এখনো কোনো flow থেকে ডাকা হয় না।
4. **GUI framework সিদ্ধান্ত (Phase 32):** কোডে raw Win32 পথ নেওয়া হয়েছে (`kalaboot-windows` — Win32 dialog, subclassing, UIA) — কিন্তু Phase 32 spike-এর আলাদা ডক (Win32 বনাম WinUI 3) লেখা হয়নি।
