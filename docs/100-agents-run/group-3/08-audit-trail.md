# Agent 8 — Audit Trail: Logger + Wiring Design + Rotation (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 5-এর `60-agents-run/group-5/08-audit-trail.md`

## কোডে যা করা হয়েছে (শুধু `audit.rs`)

- **নতুন:** `audit_log_path(settings_path) -> PathBuf` — audit log settings
  ফাইলের পাশে, নাম `kalaboot-audit.log` (portable: exe-র পাশে)। GUI/CLI
  settings path-ই দেয়, তাই দুই ফাইল কখনো আলাদা জায়গায় যাবে না।
- **নতুন:** `AuditLogger` struct — পুরো session-এর জন্য একটি handle;
  `log(kind, detail)` I/O error গিলে ফেলে (audit কখনো আসল কাজ থামাবে না);
  `path()` দিয়ে ফাইলের অবস্থান জানা যায়।
- **নতুন টেস্ট ২টি** (audit filter-এ মোট ৬টি পাস, ০ ফেল):
  - `audit_log_sits_next_to_settings_file` — settings-এর পাশের path ঠিক।
  - `logger_appends_and_never_panics_on_bad_path` — ২টি event লেখা হয়;
    লেখার জায়গা directory হলেও `log()` panic করে না।
- **Doc:** `AuditKind::as_str` / `AuditEvent::new`-এ `///` doc যোগ (Agent 13)।

## Wiring design — প্রতিটি event কোথায় ডাকতে হবে (GUI/CLI কোড বাকি)

| kind | ডাকার জায়গা | detail-এ কী |
|---|---|---|
| `app_start` | GUI/CLI main-এর শুরুতে (`AuditLogger::new` + log) | version |
| `app_exit` | app বন্ধের সময় | — |
| `iso_selected` | Boot selection-এ ISO বাছা হলে | ISO ফাইলের **নাম মাত্র** (`basename_only`) |
| `iso_verified` / `iso_verify_failed` | SHA-256 যাচাইয়ের ফলে | ISO নাম (hash-এর মান নয়) |
| `write_started` / `write_completed` / `write_cancelled` / `write_failed` | write পথের শুরু/শেষ/বাতিল/ব্যর্থতা | ISO নাম + target (removable, size) / কত % হয়েছিল / ব্যর্থতার কোড |
| `safety_blocked` | `is_safe_target` false হলে | কারণ |
| `settings_changed` | Settings dialog-এ Save | কোন setting |
| `flag_changed` | Flag override বদলালে | flag id + on/off |
| `kill_switch_activated` | `kill_switch_active` true হলে (Agent 7) | কারণ |

একটি session-এ একটি `AuditLogger` বানিয়ে সব জায়গায় সেটাই ব্যবহার করতে হবে;
প্রতিবার `append_event` নতুন করে path বের করা যাবে না।

## Log rotation — design (বাস্তবায়ন বাকি)

- সীমা: ফাইল **5 MB** ছাড়ালে startup-এ `kalaboot-audit.log` →
  `kalaboot-audit.1.log` নাম বদলে নতুন ফাইল শুরু; `.1` থাকলে সেটা মুছে ফেলা।
- Rotation শুধু startup-এ, কখনো write-এর মাঝখানে নয়।
- পুরোনো log কখনো স্বয়ংক্রিয়ভাবে মুছে ফেলা হবে না — ব্যবহারকারী নিজে মুছবে।

## Redaction (অপরিবর্তিত)

- পুরো file path, disk serial, volume GUID, user name — কখনো নয়।
- ISO-র SHA-256 hash-এর মান নয় (শুধু pass/fail)।
- Progress শতাংশ নয় (সেটা session log-এ আছে)।

## বাকি

- [ ] GUI/CLI-তে উপরের টেবিল অনুযায়ী `AuditLogger::log` ডাকা।
- [ ] Rotation বাস্তবায়ন (design আছে, কোড বাকি)।
