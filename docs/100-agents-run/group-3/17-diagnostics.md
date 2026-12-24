# Agent 17 — Diagnostics: `collect_diagnostics()`-এর সম্পূর্ণ Design (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/07-diagnostics.md`
(design পর্যন্ত ছিল; এই রানে design সম্পূর্ণ করা হয়েছে — কোড লেখা হয়নি,
কারণ নতুন ফাইল `diagnostics.rs` এই agent-এর সীমার বাইরে)

## বর্তমানে যা আছে (আবার যাচাই করা)

| উপাদান | কোথায় | অবস্থা |
|---|---|---|
| Session log সংরক্ষণ | `log.rs` — `log_header()` + `save_log(path, lines)` | ✅ |
| Disk তথ্য | `disk.rs` — index, name, size, serial, removable, system, bus type | ✅ |
| ISO তথ্য | `iso.rs` — `IsoInfo` | ✅ |
| Audit log | `audit.rs` — `AuditLogger` (এই রানে নতুন) + `audit_log_path()` | ✅ |
| Version তথ্য | `net.rs` — `RufusVersion`, `parse_update` | ✅ |

## ফাঁক (আবার যাচাই করা — এখনো আছে)

1. **System info সংগ্রহের একক ফাংশন নেই** — Windows সংস্করণ, RAM, CPU arch,
   Secure Boot অবস্থা, KalaBoot সংস্করণ — আলাদা জায়গায় বা নেই।
2. **Log header-এ সংস্করণ হার্ডকোড করা — নিশ্চিত:** `log.rs:16`-এ
   `"KalaBoot 0.1.0 (GPLv3, 1:1 port of Rufus)"` লেখা, `Cargo.toml`-এর
   version (`0.1.0`) থেকে আসে না। সংস্করণ বাড়লে ভুল তথ্য যাবে।
3. **PII ঝুঁকি:** serial নম্বর লগে যায়; বাগ রিপোর্টে পাঠানোর আগে
   ব্যবহারকারীকে সতর্ক করা হয় না।

## Design: `collect_diagnostics()` (সম্পূর্ণ spec — বাস্তবায়নের জন্য)

```rust
// ভবিষ্যৎ ফাইল: crates/kalaboot-core/src/diagnostics.rs
pub struct DiagnosticsOptions {
    /// true হলে disk serial অন্তর্ভুক্ত হবে; ডিফল্ট false।
    pub include_serials: bool,
}
pub struct DiagnosticsBundle { pub text: String }
pub fn collect_diagnostics(
    version: &str,            // env!("CARGO_PKG_VERSION") — কলার দেয়
    os_info: &OsInfo,         // stdfn_ext.rs-এর WINDOWS_* কোড থেকে
    disks: &[Disk],           // list_disks() থেকে
    iso: Option<&IsoInfo>,    // analyse_iso() থেকে, থাকলে
    session_log: &[String],   // GUI-র জমা করা লগ লাইন
    audit_tail: &[String],    // audit log-এর শেষ N লাইন (ইতিমধ্যে redacted)
    opts: &DiagnosticsOptions,
) -> DiagnosticsBundle;
```

**অংশ (ক্রম অনুযায়ী):** 1. header — `log_header()` (সংস্করণ Cargo থেকে —
ফাঁক ২-এর সংশোধন: `env!("CARGO_PKG_VERSION")`); 2. app — version, CLI/GUI,
build target; 3. os — Windows সংস্করণ, elevation (Admin কি না); 4. firmware —
UEFI/BIOS, Secure Boot on/off (শুধু অবস্থা, revocation check-এর ফল নয়);
5. disks — bus/size/removable/system (serial শুধু `include_serials` true
হলে); 6. iso — নাম, size, SHA-256 যাচাইয়ের ফল (hash-এর মান নয়), boot ধরন;
7. session log; 8. audit tail (redacted বলে নিরাপদ)।

**নিয়ম:**
- **PII:** serial, volume label-এর নাম, username/path — ডিফল্টভাবে **বাদ**;
  "Include disk serials" চেকবক্সে টিক দিলে তবেই। ফাইলের শীর্ষে লেখা থাকবে কী কী আছে।
- **কোনো network নয়:** diagnostics শুধু স্থানীয় ফাইলে; ব্যবহারকারী নিজে
  GitHub Issue-তে সংযুক্ত করবে। Telemetry নেই।
- **Crash:** panic hook-এ শেষ লগ লাইন temp ফাইলে; পরের চালুতে "আগেরবার ক্র্যাশ
  হয়েছিল, লগ পাঠাবেন?" — v1.0-এর পরের কাজ।
- **কখনো থাকবে না:** password, BitLocker key, ISO-র ভেতরের ব্যক্তিগত ফাইল।

## বাস্তবায়নের ধাপ

1. `log.rs:16`-এর হার্ডকোড করা সংস্করণ `env!("CARGO_PKG_VERSION")` দিয়ে বদলানো।
2. `diagnostics.rs` লেখা (উপরের signature অনুযায়ী) + টেস্ট: header/অংশ আছে
   কি না; serial বাদ যাওয়ার টেস্ট।
3. GUI-তে "Save Diagnostics" বোতাম (Save Log-এর পাশে) + serial টগল।

## বাকি

- [ ] ধাপ ১–৩-এর কোড (এই রানে design পর্যন্ত)।
