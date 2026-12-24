# Agent 6 — Feature Flags (Group 3, 100-agent run)

তারিখ: 2026-12-24 | ভিত্তি: Group 5-এর `60-agents-run/group-5/06-feature-flags.md`

## কোডে যা করা হয়েছে (শুধু `feature_flags.rs`)

- **নতুন:** `FlagSet::all_with_state() -> Vec<(&'static FeatureFlag, bool)>` —
  Settings dialog-এর advanced/power-user অংশে সব flag একসঙ্গে দেখানোর জন্য,
  `ALL_FLAGS`-এর ক্রমে। Dialog-এর একটি row বদলালে `FlagSet::set()` ডাকবে,
  তারপর audit-এ `flag_changed` লিখবে (Agent 8)।
- **নতুন টেস্ট ৪টি** (feature_flags filter-এ মোট ৮টি পাস, ০ ফেল):
  - `all_with_state_lists_every_flag_once` — ৮টি flag-ই একবার করে আসে,
    override + default ঠিকভাবে প্রতিফলিত হয়।
  - Kill-switch-এর ৩টি টেস্ট (Agent 7 — একই ফাইলে): revoked list পার্স,
    শুধু তালিকাভুক্ত version-ই revoke, env brake।
- নিয়ম অপরিবর্তিত: কোনো remote flag service নেই; flag কখনো safety gate
  (`is_safe_target`, ISO SHA-256, elevation) বন্ধ করতে পারবে না।

## Flag-এর তালিকা (অপরিবর্তিত — ৮টি)

| id | নাম | Default | অবস্থা |
|---|---|---|---|
| `wue` | Windows To Go (WUE) | OFF | বাস্তবায়ন শেষ হলে চালু হবে |
| `persistence` | Linux persistence slider | OFF | বাস্তবায়ন শেষ হলে চালু হবে |
| `badblocks` | Bad-block check UI | OFF | bad-block UI তৈরি হলে |
| `update_check` | Update check | OFF | signing + official release channel থাকলে |
| `tutorial_v2` | Interactive tutorial v2 | OFF | Agent 5-এর tutorial GUI হলে |
| `secureboot_helper` | Secure Boot helper | OFF | MOK নির্দেশিকা তৈরি হলে |
| `advanced_drive_props` | Advanced drive properties | ON | shipped আচরণ |
| `white_mode` | White (light) mode | ON | user অনুমোদিত 2026-12-24 |

## বাকি

- GUI Settings dialog-এ flag override দেখানো (dialog-ই এখনো বসেনি — Agent 4)।
- Flag বদল audit trail-এ লেখা (audit module তৈরি, GUI wiring বাকি — Agent 8)।
- নতুন flag যোগ করার নিয়ম: শুধু `ALL_FLAGS`-এ একটি row — id একবার ship
  হলে আর বদলানো যাবে না।
