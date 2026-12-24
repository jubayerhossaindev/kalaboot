# Agent 7 — Diagnostics সংগ্রহের পদ্ধতি (Log + System Info) — Design

তারিখ: 2026-12-24 | Group 6

## ১. বর্তমানে যা আছে (যাচাই করা কোড)

| উপাদান | কোথায় | অবস্থা |
|---|---|---|
| Session log সংরক্ষণ | `kalaboot-core/src/log.rs` — `log_header()` + `save_log(path, lines)` (FR-20) | ✅ বাস্তবায়িত, টেস্টসহ |
| Log header | `"KalaBoot log"`, `"KalaBoot 0.1.0 (GPLv3, 1:1 port of Rufus)"`, `Saved: <timestamp>` | ✅ |
| Disk তথ্য | `disk.rs` — index, name, size, serial, removable, system, drive letter, bus type | ✅ |
| ISO তথ্য | `iso.rs` — `IsoInfo` (El Torito BIOS/UEFI, Windows শনাক্তকরণ) | ✅ |
| Version/update তথ্য | `net.rs` — `RufusVersion`, `parse_update` | ✅ |
| Audit log | `kalaboot-core/src/audit.rs` — `AuditEvent`/`append_event` (kill-switch সহ) | ✅ (এই রানে দেখা গেছে; বিস্তারিত যাচাই বাকি) |

## ২. যা নেই (ফাঁক)

1. **System info সংগ্রহের কোনো একক ফাংশন নেই** — Windows সংস্করণ, RAM, CPU arch, Secure Boot অবস্থা, KalaBoot সংস্করণ, ডিস্কের SMART অবস্থা — এগুলো আলাদা আলাদা জায়গায় আছে বা নেই।
2. **Log header-এ সংস্করণ হার্ডকোড করা** (`"KalaBoot 0.1.0"`) — `Cargo.toml`-এর version (`0.1.0`, workspace) থেকে আসে না; সংস্করণ বাড়লে ভুল তথ্য যাবে।
3. **PII ঝুঁকি:** serial নম্বর + ডিস্ক তথ্য লগে যায় — বাগ রিপোর্টে পাঠানোর আগে ব্যবহারকারীকে সতর্ক করা হয় না।
4. **Crash diagnostics নেই** — panic হলে কী হয়, কোথায় লেখা হয়, তার নকশা নেই।

## ৩. Design: `collect_diagnostics()` (প্রস্তাবিত, কোড নয় — design)

```
DiagnosticsBundle (একটি ফাইল বা zip নয় — একটি text ফাইল, Save Log-এর সঙ্গে):
  1. header        — log_header() (সংস্করণ Cargo থেকে নেওয়া — ফাঁক ২-এর সংশোধন)
  2. app           — KalaBoot সংস্করণ, CLI/GUI, build target (x86_64-pc-windows-msvc)
  3. os            — Windows সংস্করণ (stdfn_ext.rs-এর WINDOWS_* কোড), elevation (Admin কি না)
  4. firmware      — UEFI/BIOS, Secure Boot on/off (secureboot.rs-এর revocation check-এর ফল নয় — শুধু অবস্থা)
  5. disks         — list_disks() থেকে: প্রতিটি ডিস্কের bus/size/removable/system (serial শুধু ব্যবহারকারীর সম্মতিতে — নিচে দেখুন)
  6. iso           — analyse_iso() থেকে: ISO নাম, size, SHA-256, boot ধরন
  7. session log   — GUI-র জমা করা লগ লাইনগুলো
```

**নিয়ম:**

- **PII:** serial নম্বর, volume label-এ থাকা নাম, ব্যবহারকারীর username/path — ডিফল্টভাবে **বাদ**; "Include disk serials" চেকবক্সে টিক দিলে তবেই যুক্ত হবে। Diagnostics ফাইলের শীর্ষে লেখা থাকবে কী কী আছে।
- **কোনো নেটওয়ার্ক পাঠানো নয়:** diagnostics শুধু স্থানীয় ফাইলে লেখা হবে; ব্যবহারকারী নিজে GitHub Issue-তে সংযুক্ত করবে। Telemetry নেই — Rufus-এর মতোই।
- **Crash:** panic hook-এ শেষ লগ লাইনগুলো temp ফাইলে লিখে রাখা; পরের চালুতে "আগেরবার ক্র্যাশ হয়েছিল, লগ পাঠাবেন?" জিজ্ঞাসা করা (v1.0-এর পরের কাজ)।
- **নিরাপত্তা:** diagnostics-এ কখনো password, BitLocker key, ISO-র ভেতরের ব্যক্তিগত ফাইল থাকবে না।

## ৪. বাস্তবায়নের ধাপ (পরের কাজ)

1. `log_header()`-এর হার্ডকোড করা সংস্করণ `env!("CARGO_PKG_VERSION")` দিয়ে বদলানো।
2. `kalaboot-core`-এ `diagnostics.rs` মডিউল: `collect_diagnostics()` — উপরের ৭টি অংশ জোড়া দেওয়া (শুধু তথ্য সংগ্রহ, কোনো disk write নয়)।
3. GUI-তে "Save Diagnostics" বোতাম (Save Log-এর পাশে) + serial-সহ/ছাড়া টগল।
4. টেস্ট: temp ফাইলে লিখে header/অংশগুলো আছে কি না যাচাই; serial বাদ যাওয়ার টেস্ট।

## ৫. বাকি

- [ ] এই design অনুযায়ী `diagnostics.rs` লেখা (এই রানে design পর্যন্ত; কোড বাকি)।
- [ ] `audit.rs`-এর সঙ্গে সম্পর্ক স্পষ্ট করা (audit log কি diagnostics-এ যাবে?)।
