# Agent 6 — Feature Flags (Group 5)

## Design

- কোনো remote flag service নেই — KalaBoot ডিফল্টভাবে network করে না,
  budget ০। Flag চালু হয় শুধু স্থানীয়ভাবে: environment variable
  `KALABOOT_FEATURE_<ID>=1` অথবা Settings dialog-এর override।
- প্রতিটি flag-এর স্থায়ী string id আছে; অজানা id সবসময় OFF।
- Flag কখনো safety gate বন্ধ করতে পারবে না: `is_safe_target`,
  ISO SHA-256 verification, elevation pre-check — এগুলো flag-এর বাইরে।

## বাস্তবায়ন (কোডে করা হয়েছে)

- `crates/kalaboot-core/src/feature_flags.rs`: `FeatureFlag`,
  `ALL_FLAGS`, `find_flag`, `FlagSet::{from_env, set, is_enabled}`।
- Unit test 4টি পাস (standalone harness): unknown OFF, defaults,
  override, env override।

## Flag-এর তালিকা

| id | নাম | Default | কখন চালু হবে |
|---|---|---|---|
| `wue` | Windows To Go (WUE) | OFF | WUE বাস্তবায়ন শেষ হলে |
| `persistence` | Linux persistence slider | OFF | persistence বাস্তবায়ন শেষ হলে |
| `badblocks` | Bad-block check UI | OFF | bad-block UI তৈরি হলে |
| `update_check` | Update check | OFF | signing + official release channel থাকলে |
| `tutorial_v2` | Interactive tutorial v2 | OFF | Agent 5-এর tutorial GUI হলে |
| `secureboot_helper` | Secure Boot helper | OFF | MOK নির্দেশিকা তৈরি হলে |
| `advanced_drive_props` | Advanced drive properties | ON | ইতিমধ্যে shipped আচরণ |
| `white_mode` | White (light) mode | ON | user অনুমোদিত 2026-12-24 |

## বাকি

- GUI Settings dialog-এ flag override দেখানো (শুধু advanced/power-user অংশে)।
- Flag বদল audit trail-এ লেখা (audit module তৈরি, GUI wiring বাকি)।
