# Agent 4 — Error Message তালিকা + ব্যবহারকারী-বান্ধব বার্তা

> তারিখ: 2026-12-24 | Group 3, Agent 4 | উৎস: `crates/kalaboot-core/src/error.rs`
> (`KalabootError`, 7টি variant), `crates/kalaboot-cli/src/main.rs`
> (CLI বার্তা), `crates/kalaboot-windows/src/dialogs.rs` (GUI MessageBox)।
> নীতি: প্রতিটি বার্তায় থাকবে — (১) কী হয়েছে (সহজ ভাষায়), (২) কেন,
> (৩) ব্যবহারকারী কী করবে। Technical detail (পাথ, hash) log-এ যাবে,
> মূল বার্তায় নয়।

## ১. Core error তালিকা (`KalabootError`)

| কোড | Variant | বর্তমান বার্তা (ইংরেজি, কোডে) | কখন হয় |
|---|---|---|---|
| KB-E01 | `Io` | `I/O error: {0}` | ফাইল/disk খোলা বা লেখা ব্যর্থ; access denied-ও এখানে |
| KB-E02 | `IsoParse(String)` | `ISO parse error: {0}` | ISO নয় / truncated / corrupt; El Torito catalog খারাপ |
| KB-E03 | `HashMismatch` | `hash mismatch: expected {expected}, got {actual}` | ISO verify বা verify-after-write ব্যর্থ |
| KB-E04 | `UnsafeTarget(String)` | `unsafe target: {0}` | system disk বা non-removable disk-এ লেখার চেষ্টা |
| KB-E05 | `Cancelled` | `operation cancelled by user` | ব্যবহারকারী Cancel চাপলো |
| KB-E06 | `ElevationRequired(String)` | `elevation required: {0}` | Admin ছাড়া raw-disk write-এর চেষ্টা |
| KB-E07 | `NotSupported(String)` | `not supported: {0}` | এই platform/image/disk সংমিশ্রণে অপারেশন চলে না |

> দ্রষ্টব্য: `error.rs`-এর মন্তব্যে পুরনো গবেষণা-নোটের কোড (KB-E01–KB-E20)
> উল্লেখ আছে; উপরের কোডগুলো এই রিপোর্টের নিজস্ব সাজানো তালিকা — কোডে
> এখনো numeric error code নেই। সুপারিশ: প্রতিটি error-এ স্থায়ী কোড
> (যেমন `KB-E03`) যোগ করা, যাতে support-এ কোড দিয়েই সমস্যা চেনা যায়।

## ২. ব্যবহারকারী-বান্ধব বার্তার draft (বাংলা + ইংরেজি)

### KB-E01 — I/O error / Access denied
- **বাংলা:** "ডিস্ক বা ফাইল খোলা যায়নি। KalaBoot Administrator হিসেবে চালান, USB-টি ঠিকমতো লাগানো আছে কিনা দেখুন, আর অন্য কোনো প্রোগ্রাম USB-টি ব্যবহার করছে কিনা দেখুন।"
- **English:** "Couldn't open the disk or file. Run KalaBoot as Administrator, check the USB drive is properly connected, and make sure no other program is using it."
- **পরের ধাপ:** USB খুলে আবার লাগান → KalaBoot আবার চালান।

### KB-E02 — ISO parse error
- **বাংলা:** "এই ফাইলটি সঠিক ISO ফাইল বলে মনে হচ্ছে না, অথবা ফাইলটি অসম্পূর্ণ/নষ্ট। ISO-টি আবার ডাউনলোড করুন এবং SHA-256 মিলিয়ে দেখুন।"
- **English:** "This doesn't look like a valid ISO file, or the file is incomplete or damaged. Download the ISO again and check its SHA-256."
- **পরের ধাপ:** অফিসিয়াল সাইট থেকে আবার ডাউনলোড → `verify` দিয়ে hash মেলান।

### KB-E03 — Hash mismatch
- **বাংলা:** "ISO-র SHA-256 মেলেনি — ফাইলটি বদলে গেছে বা ডাউনলোড অসম্পূর্ণ। এই ISO দিয়ে USB বানাবেন না। অফিসিয়াল সাইট থেকে আবার ডাউনলোড করুন।"
- **English:** "The ISO's SHA-256 doesn't match — the file was changed or the download is incomplete. Don't use this ISO. Download it again from the official site."
- **পরের ধাপ:** আবার ডাউনলোড; একই সমস্যা হলে অফিসিয়াল hash-এর সঙ্গে মেলান।

### KB-E04 — Unsafe target
- **বাংলা:** "এই ডিস্কে লেখা যাবে না — এটি সিস্টেম ডিস্ক অথবা অপসারণযোগ্য (removable) ডিস্ক নয়। ভুল ডিস্কে লিখলে আপনার সব ডেটা মুছে যাবে, তাই KalaBoot এটি আটকে দিয়েছে। সঠিক USB ড্রাইভটি বেছে নিন।"
- **English:** "This disk can't be written to — it's a system disk or not a removable drive. Writing here would erase all your data, so KalaBoot blocked it. Please select the correct USB drive."
- **পরের ধাপ:** ড্রাইভ তালিকা থেকে USB-টি বেছে নিন; USB না দেখালে আবার লাগান।

### KB-E05 — Cancelled
- **বাংলা:** "আপনি কাজটি বাতিল করেছেন। USB-টিতে আংশিক ডেটা থাকতে পারে — আবার ব্যবহারের আগে নতুন করে বানান।"
- **English:** "You cancelled the operation. The USB drive may hold partial data — create it again before use."

### KB-E06 — Elevation required
- **বাংলা:** "USB-তে লিখতে Administrator অধিকার লাগবে। KalaBoot-এ ডান-ক্লিক করে 'Run as administrator' বেছে নিন।"
- **English:** "Writing to a USB drive needs Administrator rights. Right-click KalaBoot and choose 'Run as administrator'."

### KB-E07 — Not supported
- **বাংলা:** "এই কাজটি এই কম্পিউটারে বা এই ISO/disk-এর সঙ্গে করা যাবে না। (কারণ: {কারণ}) অন্য ISO বা USB দিয়ে চেষ্টা করুন।"
- **English:** "This operation isn't supported on this computer, or with this ISO/disk combination. (Reason: {reason}) Try a different ISO or USB drive."

## ৩. CLI-র অতিরিক্ত বার্তা (main.rs-এ পাওয়া)

| বার্তা | উন্নত draft (বাংলা) |
|---|---|
| `No physical disks found.` | "কোনো physical disk পাওয়া যায়নি। USB লাগিয়ে আবার চেষ্টা করুন।" |
| `Only disks marked SAFE can be written to.` | "শুধু SAFE চিহ্নিত ডিস্কেই লেখা যাবে। সিস্টেম ডিস্ক কখনো SAFE হয় না।" |
| `WARNING: no El Torito boot entry found — this ISO may not be bootable.` | "সতর্কতা: এই ISO-তে boot তথ্য পাওয়া যায়নি — এটি দিয়ে বানানো USB boot নাও হতে পারে।" |
| `READY — verify passed, SHA-256 matches.` | "প্রস্তুত — যাচাই সফল হয়েছে, SHA-256 মিলেছে।" |
| `kalaboot: error: {err}` | উপরের KB-E** বার্তা + কোড দেখাতে হবে |

## ৪. নিয়ম (GUI/CLI-তে প্রয়োগের জন্য)
1. প্রতিটি error-এ কোড দেখাবে (যেমন `KB-E03`) — support-এ সুবিধা।
2. Technical detail (পূর্ণ পাথ, hash, OS error) শুধু log-এ (Save Log),
   dialog-এ নয়।
3. প্রতিটি বার্তায় **পরের ধাপ** থাকবে — শুধু "ব্যর্থ হয়েছে" নয়।
4. বাংলায় বার্তা: GUI-র locale অনুযায়ী বাংলা/ইংরেজি বাছবে
   (`kalaboot-windows/src/i18n.rs`, `locales.rs` আছে — সেখানে এই
   বার্তাগুলো যোগ করা বাকি)।
5. Destructive কাজের (লেখা/ফরম্যাট) আগে সতর্কতা dialog — error নয়,
   confirmation — আলাদা রাখতে হবে।

## ৫. বাকি কাজ
- `KalabootError`-এ স্থায়ী numeric কোড যোগ করা।
- এই draft-গুলো `locales.rs` / i18n-এ যোগ করা (বাংলা + ইংরেজি)।
- GUI dialog-এ "পরের ধাপ" + "Save Log" বোতাম যোগ করা।
