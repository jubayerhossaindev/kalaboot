# Agent 7 — Kill Switch (Group 5)

## উদ্দেশ্য

কোনো release-এ মারাত্মক ভুল ধরা পড়লে (যেমন ভুল ডিস্কে লেখা, ভুয়া
binary ছড়িয়ে পড়া) ক্ষতি থামানো — ব্যবহারকারীর ক্ষতি হওয়ার আগেই।

## স্তর

### ১. In-app kill switch (চলমান write থামানো)
- CANCEL বোতাম যেকোনো সময় write থামায়; থামার পর ডিস্ককে "ভালো"
  দেখানো হয় না (state.rs-এ `Cancelled` — ডিস্ক পুনরায় verify না
  করে ব্যবহার করা যাবে না)।
- Write চলাকালীন app বন্ধ করলে worker thread থামে ও ডিস্ক "অসম্পূর্ণ"
  হিসেবে চিহ্নিত থাকে।

### ২. Release kill switch (খারাপ release প্রত্যাহার)
- প্রতিটি release-এর সঙ্গে একটি `KALABOOT-KILL-SWITCH.txt` প্রকাশ করা
  হবে (GitHub release assets-এ): `{"revoked": ["1.0.0"], "reason": "..."}`।
- `update_check` ON থাকলে (ডিফল্ট OFF) startup-এ এই ফাইল দেখা হবে;
  revoked version চললে app সতর্কবার্তা দেখিয়ে START নিষ্ক্রিয় করবে।
- Network OFF থাকলে (ডিফল্ট) এই স্তর কাজ করে না — তাই স্তর ৩-ই মূল ভরসা।

### ৩. Rollback পদ্ধতি
- প্রতিটি release-এর আগের stable version release page-এ থাকবে;
  ব্যবহারকারী আগের exe ডাউনলোড করে বদলে নিলেই rollback (portable
  বলে install/uninstall-এর ঝামেলা নেই)।
- Settings ফরম্যাট versioned (`v1` হেডার): নতুন version পুরোনো
  settings পড়তে পারবে; পুরোনো version নতুন settings-এ অজানা key
  উপেক্ষা করবে।

### ৪. জরুরি যোগাযোগ
- SECURITY.md-এ থাকা যোগাযোগ-পথে রিপোর্ট এলে maintainer ২৪ ঘণ্টার
  মধ্যে kill-switch ফাইল আপডেট করবে ও release page-এ সতর্কতা দেবে।
- ভুয়া download-এর ক্ষেত্রে Agent 9-এর নজরদারি পদ্ধতি অনুযায়ী
  hosting/registry-তে রিপোর্ট করা হবে।

## যা করা হয়েছে

- Design ও স্তরগুলো লেখা হয়েছে; in-app CANCEL আচরণ আগেই core/state-এ
  আছে (`Cancelled` status)।
- Audit-এ `kill_switch_activated` event kind যোগ করা হয়েছে
  (`crates/kalaboot-core/src/audit.rs`)।

## বাকি

- Revoked-version চেকের code (update_check-এর সঙ্গে) — এখনো লেখা হয়নি।
- Release প্রক্রিয়ায় kill-switch ফাইল প্রকাশের ধাপ যোগ করা।
