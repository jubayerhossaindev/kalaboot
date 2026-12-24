# Agent 12 — TPM / WUE

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

> নোট: `wue.rs` এই গ্রুপের অনুমোদিত ফাইলের বাইরে — তাই এখানে শুধু যাচাই,
> কোড এডিট নয়।

## যাচাই (`crates/kalaboot-core/src/wue.rs` পড়ে)

- ৬টি WUE অপশন + XML-escape সঠিক (Group 4-এর মতোই)।
- **ফাঁকগুলো এখনো আছে (কোড বদলায়নি):**
  1. `processorArchitecture="amd64"` হার্ডকোড (`wue.rs:122, 134`) —
     ARM64 ISO-তে ভুল unattend XML তৈরি হবে।
  2. `locale: Option<String>` আছে, কিন্তু GUI locale সরবরাহ করে না —
     regional অপশন নীরব no-op (`wue.rs:15-16` ডক-এ স্বীকার করা)।
  3. খালি-পাসওয়ার্ড LocalAccount (`<Value></Value>`) তৈরি হয়, কোনো
     সতর্কবার্তা নেই — ব্যবহারকারী না জেনে পাসওয়ার্ডহীন admin account
     বানাতে পারে।

## TPM

- KalaBoot TPM-এর সঙ্গে সরাসরি কিছু করে না (Rufus-ও করে না) — Windows 11
  bypass (TPM চেক বাদ দেওয়া) WUE অপশনের মাধ্যমে হয়, TPM যাচাইয়ের
  মাধ্যমে নয়। এই সীমা ইচ্ছাকৃত ও নথিভুক্ত।

## বাকি

1. `processorArchitecture` ISO arch থেকে নেওয়া (x64/arm64)।
2. GUI থেকে locale সরবরাহ করা।
3. খালি পাসওয়ার্ডে সতর্কবার্তা (dialog + log)।
