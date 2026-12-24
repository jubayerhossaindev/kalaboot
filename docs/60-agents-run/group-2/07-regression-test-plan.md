# Agent 7 — Regression Test Plan + ফলাফল

> Group 2 · 2026-12-24 · KalaBoot · চালানো হয়েছে: `cargo test --workspace`

## ১. এই run-এর ফলাফল (2026-12-24, এই VM-এ)

| Crate / suite | ফলাফল |
|---|---|
| kalaboot-cli (unit) | 0 passed, 0 failed |
| kalaboot-cli (bin) | 5 passed, 0 failed |
| kalaboot-core (lib) | **230 passed, 0 failed** |
| kalaboot-core (integration) | 3 passed, 0 failed |
| kalaboot-windows | **59 passed, 0 failed** |
| doc-tests | 0 passed, 0 failed |
| **মোট** | **297 passed, 0 failed** |

- Toolchain: `cargo 1.100.1`, `rustc 1.100.1`
- সময়: core lib ~1.86s, windows ~0.01s — পুরো suite ৩০ সেকেন্ডের নিচে।
- সতর্কতা: একটাই — `warning: unused dependency 'libc'` (কোনো crate-এ)।
  এটি test failure নয়, তবে পরিষ্কার করা উচিত।

## ২. Regression test plan

### কখন চালাতে হবে
- প্রতিটি PR/পরিবর্তনের আগে ও পরে: `cargo test --workspace`
- Release-এর আগে: উপরেরটি + `cargo clippy --workspace -- -D warnings`
  + `cargo fmt --check`
- UI পরিবর্তনের পর: `kalaboot-windows` suite (theme contrast, UIA,
  placement round-trip) অবশ্যই পাস করতে হবে।

### কী কী cover করে (বর্তমান)
- core: ISO parse, format, disk, hash, net (request spec/parse),
  WUE bypass, XML/unattend, theme নয় — core logic।
- windows: state machine (auto GPT/MBR, UEFI/BIOS), i18n/locale
  (সব Rufus locale + বাংলা overlay), theme WCAG contrast (4.5:1 /
  3:1), UIA accessible names, window placement, dialogs (FIDO logic,
  boot check, version compare)।

### ফাঁক (regression-এর জন্য যোগ করতে হবে)
- [ ] Real-disk write test — **শুধু VM/test disk-এ**, কখনোই host disk-এ নয়
- [ ] ISO download integration test (mock HTTP server)
- [ ] Installer (NSIS) smoke test VM-এ
- [ ] `libc` unused dependency warning দূর করা
- [ ] Windows-এ `cargo test` চালানো (এই run Linux host-এ; Windows
      target-এর test CI-তে চালাতে হবে)

### Regression নীতি
- কোনো test ভাঙলে সেই পরিবর্তন merge নয় — test ঠিক না করে
  "পরের বার" নয়।
- নতুন feature-এর সাথে test লেখা বাধ্যতামূলক (যেমন Agent 1-এর
  `IsoDownloadRequest`-এর unit test)।
- Flaky test পেলে skip নয় — কারণ খুঁজে ঠিক করা।
