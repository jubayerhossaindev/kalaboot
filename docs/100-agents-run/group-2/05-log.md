# Agent 05 — Log

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## যাচাই

- `crates/kalaboot-core/src/log.rs`: `LogLevel` + `format_log_line(level,
  message)` আছে (Group 3-এ যোগ হয়েছে)। `zip.rs`-এর `format_log_line`
  (Rufus `uprintf` পোর্ট) আলাদা helper হিসেবে আছে — দুটি log লাইন ফরম্যাটার
  পাশাপাশি আছে, একত্রীকরণ হয়নি।
- `crates/kalaboot-windows/src/app.rs:336` `log_line(text)` — UI log-এ লেখে।
- এই রানের নতুন log-উপযোগী বার্তা: ZIP `TooLarge`, WIM chunk/table সীমা,
  DBX malformed-list — সবই `WimError`/`ZipError` হিসেবে ফেরে, তাই log-এ
  ওঠে।

## ফাঁক (আগের মতোই আছে)

1. **Log header-এ সংস্করণ হার্ডকোড** (Group 6-এর Diagnostics ফাঁক)।
2. **System-info সংগ্রহের একক ফাংশন নেই** — "Save Log"-এ কী কী যাবে, তার
   তালিকা নেই।
3. **Serial নম্বরের PII সতর্কতা নেই** — log-এ disk serial উঠলে তা support
   log হিসেবে শেয়ার করার সময় PII হতে পারে।

## বাকি

- উপরের ৩টি; log ফরম্যাটার দুটির একত্রীকরণ; log rotation/size cap
  (অসীম log ফাইল নিজেই disk ভরাতে পারে — P2)।
