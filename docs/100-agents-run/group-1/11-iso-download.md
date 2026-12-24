# Agent 11 — ISO Download (ISO ডাউনলোড)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · কোড: `crates/kalaboot-core/src/net.rs` (শুধু পড়া হয়েছে, এডিট নয়)

## ১. বর্তমান অবস্থা যাচাই — কী আছে, কী নেই

| বৈশিষ্ট্য | অবস্থা |
|---|---|
| FIDO স্ক্রিপ্ট ডাউনলোড (`download_fido_script`) | ✅ স্ক্রিপ্ট + `.sig` ডাউনলোড, sig ঠিক ২৫৬ বাইট কিনা যাচাই, LZMA header থেকে uncompressed size পড়া |
| FIDO PowerShell কমান্ড + locale স্ট্রিং + pipe আউটপুট পার্স | ✅ (`fido_powershell_command`, `fido_locale_string`, `parse_fido_pipe_output` — শুধু `https://…iso` লাইন গ্রহণ করে) |
| HTTP transport (`StdHttpTransport`, `CurlTransport`, `WinHttpTransport`) + redirect (https→http প্রত্যাখ্যান) + Content-Length যাচাই | ✅ |
| SHA-256 যাচাই (`download_and_verify_sha256`) | ✅ mock transport-এ টেস্ট আছে — মিললে Ok, না মিললে Err |
| **Resume (Range / 206)** | ❌ **নেই — এই run-এ কোডে `Range` হেডার খুঁজে পাওয়া যায়নি।** `download_to_file_or_buffer` পুরো ফাইল এক GET-এ নামায়; মাঝপথে ছিঁড়ে গেলে আবার শুরু থেকে নামাতে হয় |
| Cancel | ⚠️ আংশিক — transport-স্তরে cancel নেই; GUI-কে থ্রেড/প্রসেস থামাতে হবে (design-এ ছিল, কোডে নেই) |
| Linux ISO (Ubuntu/Debian/Fedora/Arch mirror) | ⚠️ URL/চেকসাম যাচাইয়ের কোড নেই — FIDO পথ শুধু Windows ISO-র |

## ২. Implementation পরিকল্পনা (পরের ধাপ, কোড লেখা হয়নি)

1. **Resume:** `build_download_request(url, range, …)`-এ `Range: bytes=<already>-` যোগ করা (ইতিমধ্যে `Option` প্যারামিটার আছে — signature দেখুন); সার্ভার ২০৬ ফেরালে আংশিক বডি append করা, ২০০ ফেরালে শুরু থেকে লেখা; `Content-Range` যাচাই; আংশিক ফাইল `.part` হিসেবে রাখা, শেষে SHA-256 মিললে rename।
2. **SHA-256:** `download_and_verify_sha256` ইতিমধ্যে আছে — ISO ডাউনলোডে এটাই ব্যবহার করতে হবে, কখনো hash ছাড়া ISO গ্রহণ করা যাবে না। Microsoft ISO-র hash FIDO pipe আউটপুট/ESD তথ্য থেকে আসবে।
3. **Cancel:** ডাউনলোড থ্রেডে `AtomicBool` cancel ফ্ল্যাগ (bad-block check-এর মতো প্যাটার্ন) + আংশিক `.part` ফাইল রেখে দেওয়া (পরে resume)।
4. **Progress:** `download_to_file_or_buffer`-এর progress callback ইতিমধ্যে আছে — GUI-তে বাইট/মোট/গতি দেখাতে হবে।
5. **টেস্ট (mock transport-এ, real network নয়):** resume — ২০৬-এ আংশিক বডি append; ২০০-এ restart; ভুল `Content-Range`-এ Err; SHA-256 mismatch-এ Err (আগেই আছে); cancel-এ আংশিক ফাইল থাকে।

## ৩. বাকি

- [ ] উপরের ১–৫ নম্বর implementation (`net.rs` এডিট লাগে — এই run-এর বাইরে)।
- [ ] FIDO স্ক্রিপ্টের signature যাচাই (sig-এর বিষয়বস্তু, শুধু আকার নয়) — এখন শুধু ২৫৬ বাইট কিনা দেখা হয়।
- [ ] Windows-এ আসল Microsoft ISO ডাউনলোড পরীক্ষা।
