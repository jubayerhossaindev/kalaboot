# Agent 13 — Code Documentation: Missing-doc কমানো (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/03-code-documentation.md`
(১০১টি `///` যোগ, missing-doc ২০৭ → ১১৮ — Group 6-এর পদ্ধতিতে)

## এই রানে যা করা হয়েছে (শুধু আমার ৩ ফাইলে — নিয়ম অনুযায়ী)

| ফাইল | আগে doc ছাড়া public item | পরে | কী যোগ হয়েছে |
|---|---|---|---|
| `settings.rs` | ২ (`ThemeMode::as_str`, `from_str`) | **০** | `///` doc — settings ফাইলে ব্যবহৃত স্থায়ী string, অজানা মানের আচরণ |
| `feature_flags.rs` | ০ | **০** | নতুন API সব doc-সহ: `all_with_state`, `parse_revoked_versions`, `version_is_revoked`, `kill_switch_env_active`, `kill_switch_active` |
| `audit.rs` | ২ (`AuditKind::as_str`, `AuditEvent::new`) | **০** | `///` doc — স্থায়ী log string (rename নিষেধ), detail redaction নিয়ম |
| **মোট** | **৪** | **০** | নতুন `AuditLogger` + `audit_log_path` + `Settings::load_for_exe`-ও doc-সহ লেখা হয়েছে |

যাচাই: `cargo check -p kalaboot-core` পাস; `rustfmt --check` আমার ৩ ফাইলে clean।

## পুরো crate-র অবস্থা (এই রানে নতুন করে মাপা — পদ্ধতি নোট সহ)

- সরল line-scan পদ্ধতিতে (`pub` item-এর ঠিক আগে `///` আছে কি না):
  **২১৫টি** public item-এ doc নেই, ২৩ ফাইলে। সবচেয়ে বেশি:
  `wim.rs` ৯৫, `lib.rs` ৩৯ (বেশিরভাগ re-export), `payload.rs` ২০।
- **সতর্কতা:** Group 6-এর "১১৮" সংখ্যার সঙ্গে এই "২১৫" তুলনা করা যাবে না —
  পদ্ধতি আলাদা (rustdoc-এর missing_docs lint বনাম আমার line-scan; re-export
  আর macro-তৈরি item গোনায় পার্থক্য হয়)। এটাকে regression বলা যাবে না।
  একই পদ্ধতিতে পরের রানে মাপলে তবেই তুলনা হবে।

## বাকি (আমার ফাইল-সীমার বাইরে — অন্য agent/রানের কাজ)

- `wim.rs` (৯৫) — সবচেয়ে বড় ফাঁক; WIM/ESD API-গুলোতে doc লাগবে।
- `lib.rs` re-export-গুলো — re-export-এ doc লেখা যায় কি না, নাকি মূল
  item-এর doc-ই যথেষ্ট, তা ঠিক করে একবারে করতে হবে।
- `payload.rs` (২০), `speed.rs` (৭), `hash.rs` (৬), `net.rs` (৬),
  `stdfn_ext.rs` (৬) — ছোট ছোট pass-এ করা যায়।
- নিয়ম: শুধু comment যোগ করা হবে, logic বদলানো হবে না (Group 6-এর মতো)।
