# Agent 8 — Audit Trail (Group 5)

## Design

- ফাইল: settings ফাইলের পাশে `kalaboot-audit.log` (portable হলে exe-র পাশে)।
- ফরম্যাট: এক লাইনে এক JSON object: `{"t":<unix time>,"kind":"...","detail":"..."}`।
  Append-only — কখনো overwrite নয়, কখনো মুছে লেখা নয়।
- Audit লেখা ব্যর্থ হলে আসল কাজ থামবে না (error উপেক্ষা করা হবে)।

## যা record হবে

| kind | কখন | detail-এ কী থাকে |
|---|---|---|
| `app_start` | app চালু | version |
| `app_exit` | app বন্ধ | — |
| `iso_selected` | ISO বাছা হলো | ISO ফাইলের **নাম মাত্র** (পুরো path নয়) |
| `iso_verified` | SHA-256 PASS | ISO নাম |
| `iso_verify_failed` | SHA-256 FAIL | ISO নাম |
| `write_started` | লেখা শুরু | ISO নাম + target (removable, size) |
| `write_completed` | লেখা + verify শেষ | ISO নাম |
| `write_cancelled` | CANCEL | ISO নাম + কত % হয়েছিল |
| `write_failed` | লেখা ব্যর্থ | কারণ (কোড) |
| `safety_blocked` | system disk-এ লেখা আটকানো হলো | কারণ |
| `settings_changed` | settings বদল | কোন setting |
| `flag_changed` | feature flag বদল | flag id + on/off |
| `kill_switch_activated` | kill switch চালু | কারণ |

## যা record হবে না (redaction)

- পুরো file path, disk serial, volume GUID, user name — কখনো নয়।
- ISO-র SHA-256 hash-এর মান নয় (শুধু pass/fail)।
- Progress শতাংশ (সেটা session log-এ আছে, `crates/kalaboot-core/src/log.rs`)।

## বাস্তবায়ন (কোডে করা হয়েছে)

- `crates/kalaboot-core/src/audit.rs`: `AuditKind`, `AuditEvent::new`,
  `to_json_line` (dependency ছাড়া হাতে JSON), `basename_only`,
  `append_event`। Unit test 4টি পাস।

## বাকি

- GUI/CLI থেকে আসল ঘটনার জায়গায় `append_event` ডাকা (wiring বাকি)।
- Log rotation (ফাইল বড় হলে পুরোনো লাইন archive করা) — এখনো design-ও বাকি।
