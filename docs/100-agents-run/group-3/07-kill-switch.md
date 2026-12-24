# Agent 7 — Kill Switch: চেকের বাস্তবায়ন (pure core) + Design (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 5-এর `60-agents-run/group-5/07-kill-switch.md`

## কোডে যা করা হয়েছে (শুধু `feature_flags.rs` — kill switch flag-ঘেঁষা বলে)

পরীক্ষাযোগ্য pure core (কোনো network / disk I/O নেই):

| ফাংশন | কাজ |
|---|---|
| `parse_revoked_versions(text) -> Vec<String>` | `KALABOOT-KILL-SWITCH.txt` (`{"revoked": ["1.0.0"], "reason": "..."}`) থেকে revoked version-এর তালিকা বের করে। হাতে লেখা পার্সার (serde নেই)। নষ্ট ইনপুটে খালি তালিকা দেয় — নষ্ট ফাইল একা app বন্ধ করবে না। |
| `version_is_revoked(current, revoked) -> bool` | চলমান version তালিকায় আছে কি না। |
| `kill_switch_env_active() -> bool` | স্থানীয় জরুরি ব্রেক: `KALABOOT_KILL_SWITCH=1` / `true` / `on`। network ছাড়াই কাজ করে। |
| `kill_switch_active(current, revoked) -> bool` | env ব্রেক **অথবা** version revoke — যেকোনো একটা হলেই build বন্ধ। |

**টেস্ট ৩টি পাস** (feature_flags filter-এ মোট ৮টি): revoked list পার্স
(খালি তালিকা + নষ্ট JSON + অসম্পূর্ণ array-সহ), শুধু তালিকাভুক্ত version-ই
revoke হয়, env ব্রেক চালু/বন্ধ।

## স্তর (Group 5-এর design, অপরিবর্তিত + চেকের জায়গা নির্দিষ্ট)

### ১. In-app kill switch (চলমান write থামানো)
- CANCEL বোতাম যেকোনো সময় write থামায়; থামার পর ডিস্ক "ভালো" দেখানো হয় না
  (`Cancelled` state)। কোড আগেই আছে।

### ২. Release kill switch (খারাপ release প্রত্যাহার) — এই রানে core তৈরি
- প্রতিটি release-এর সঙ্গে `KALABOOT-KILL-SWITCH.txt` প্রকাশ করতে হবে
  (GitHub release assets-এ): `{"revoked": ["1.0.0"], "reason": "..."}`।
- **চেকের জায়গা (GUI wiring, কোড বাকি):** startup-এ, `update_check` ON
  থাকলে ফাইলটি fetch করে `parse_revoked_versions` → `kill_switch_active`
  (চলমান version = `env!("CARGO_PKG_VERSION")`)। `true` হলে সতর্কবার্তা
  দেখিয়ে START নিষ্ক্রিয় + audit-এ `kill_switch_activated` (Agent 8)।
- `update_check` ডিফল্ট OFF (network নেই) — তাই **env ব্রেকই ডিফল্ট ভরসা**:
  ব্যবহারকারী/সাপোর্ট `KALABOOT_KILL_SWITCH=1` বসিয়ে যেকোনো build থামাতে পারে।

### ৩. Rollback
- আগের stable version release page-এ থাকবে; portable বলে আগের exe
  ডাউনলোড করে বদলে নিলেই rollback। Settings ফরম্যাট versioned (`v1` হেডার)।

### ৪. জরুরি যোগাযোগ
- SECURITY.md-এর পথে রিপোর্ট এলে maintainer ২৪ ঘণ্টার মধ্যে kill-switch
  ফাইল আপডেট করবে ও release page-এ সতর্কতা দেবে।

## বাকি

- [ ] Kill-switch ফাইল fetch করার কোড (update_check-এর সঙ্গে) — লেখা হয়নি।
- [ ] GUI-তে START নিষ্ক্রিয় করা + সতর্কবার্তা — লেখা হয়নি।
- [ ] Release প্রক্রিয়ায় kill-switch ফাইল প্রকাশের ধাপ যোগ করা।
