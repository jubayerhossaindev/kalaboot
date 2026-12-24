# Agent 04 — Error Message

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## যাচাই

- `crates/kalaboot-core/src/error.rs`: `KalabootError` enum — কেন্দ্রীয় error
  টাইপ আছে। Group 3-এর ৭টি error + CLI বার্তার বাংলা/ইংরেজি draft এখনো
  draft-ই আছে; কোডে বসানো হয়নি।
- এই রানে যোগ হওয়া নতুন error:
  - `ZipError::TooLarge { size, limit }` — "entry too large: … (zip bomb?)"
    — ব্যবহারকারী বুঝতে পারে কেন বাতিল হলো।
  - `WimError::BadResource` বার্তাগুলো এখন chunk/table সীমা লঙ্ঘনের কারণ
    স্পষ্ট করে বলে (যেমন "too many chunks 32768 for resource of 100 bytes")।

## নীতি (Group 3-এর draft-এর সঙ্গে সামঞ্জস্য রেখে)

- Error বার্তা: কী হলো + কেন + ব্যবহারকারী কী করবে — এই তিনটি থাকবে।
- Technical detail (offset, chunk নম্বর) log-এ যাবে, dialog-এ নয়।
- বাংলা UI-তে error-এর বাংলা অনুবাদ `locales.rs` থেকে আসবে; নতুন
  `TooLarge` বার্তার বাংলা অনুবাদ এখনো যোগ হয়নি — **বাকি**।

## বাকি

1. `TooLarge` ও নতুন WIM বার্তার বাংলা/ইংরেজি অনুবাদ `locales.rs`-এ যোগ করা।
2. Group 3-এর ৭টি error draft কোডে বসানো।
3. CLI exit code-এর সঙ্গে error mapping নথিভুক্ত করা।
