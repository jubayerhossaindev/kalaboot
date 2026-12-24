# Group 5 — Security / Threat Modeling / Hardening / Secrets (Agent 8–10)

তারিখ: 2026-12-24। কোনো real-disk write, signing, push করা হয়নি।

## ৮. Security / Threat Modeling

থ্রেট নোট (কোড পড়ে + টেস্টে পিন করা):

1. **Safety gate একটাই** — `is_safe_target()` (removable + non-system)।
   `write_dd`/`write_iso_mode` এটা ছাড়া লেখে না; CLI-তে `--yes`-ও লাগে।
   টেস্ট: ৪-কম্বিনেশন matrix + unsafe target-এ write প্রত্যাখ্যান + tamper-এ
   verify ব্যর্থ হয়।
2. **Audit trail** — `AuditEvent` JSON এক লাইনে, quote/newline escape হয়;
   `basename_only()` দিয়ে পূর্ণ পাথ লগ করা হয় না।
3. **Privacy by default** — `update_check` ডিফল্ট OFF (কোনো network নয়),
   `verify_iso` ডিফল্ট ON, settings ফাইলে কোনো credential ফিল্ড নেই।
4. **WUE autounattend** — `wue.rs`-এ local account-এর `<Password><Value>`
   খালি template আছে (Rufus-এর মতোই); এটা ব্যবহারকারীর দেওয়া পাসওয়ার্ড
   ছাড়া কিছু নয়, কিন্তু template-টি ডকুমেন্ট করা থাকা উচিত।

## ৯. Hardening

- Settings পার্সার: অচেনা/ভাঙা লাইন skip করে, কখনো panic করে না;
  non-UTF-8 ফাইল → ডিফল্টে ফেরে (টেস্টে পিন করা)।
- Cancel: `write_dd` প্রতি chunk-এ cancel চেক করে; pre-cancelled write ব্যর্থ হয়।
- Elevation: `require_elevation_for_disk()` — real-disk write-এর আগে
  elevation pre-check (কোডে আছে; Windows-এ চালিয়ে যাচাই হয়নি)।
- ISO parser bounded — ভাঙা ইনপুটে panic নয়, `Err` (fuzz টেস্ট দেখুন)।

## ১০. Secrets — স্ক্যান ফলাফল

- কোডবেসে (`crates/`, `.github/workflows/`, `docs/`) আসল secret পাওয়া যায়নি:
  কোনো private key, `ghp_`/`AKIA`/`sk-` টোকেন, বা প্লেইন পাসওয়ার্ড নেই।
- False positive: `locales.rs`-এ `sk-SK` (Slovak ভাষা কোড), `process.rs`-এ
  Windows `TOKEN_*` API নাম — এগুলো secret নয়।
- CI workflow-এ কোনো `secrets.*` ব্যবহার নেই (টেস্টে assert করা)।
- বাকি: `cargo audit` / `cargo-deny` এখনো CI-তে চলে দেখা হয়নি (push হয়নি)।

## ⚠️ নতুন পাওয়া গ্যাপ (G5 finding)

**`basename_only()` Linux-এ Windows পাথ ফাঁস করে।** `Path::file_name` Linux-এ
backslash-কে separator ধরে না, তাই `C:\Users\jubayer\x.iso` পুরোটাই audit
log-এ চলে যায় — ব্যবহারকারীর নামসহ। Windows-এ ঠিক কাজ করে। টেস্ট
`g5_audit_windows_path_limitation_documented` এই আচরণ পিন করে রেখেছে;
ফিক্স (backslash-ও separator ধরা) এখনো করা হয়নি — source এডিট এই task-এ
নতুন test ফাইল ছাড়া নিষেধ ছিল বলে শুধু নথিভুক্ত করা হলো।
