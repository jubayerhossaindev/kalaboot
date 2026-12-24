# Agent 2 — TPM 2.0 bypass (WUE) যাচাই

**তারিখ:** 2026-12-24 · **Group 4** · **স্কোপ:** `crates/kalaboot-core/src/wue.rs` (262 লাইন) + `iso_mode.rs`, `app.rs` (WUE dialog)

## যাচাই করা হয়েছে

`WueOptions` (6টি opt-in অপশন) → `build_autounattend_xml` → `wue_inject_files` → ISO-mode target-এ `autounattend.xml` ইনজেকশন। DD mode-এ bypass **প্রয়োগ হয় না** (raw copy patch করা যায় না) — GUI লগে তা বলে।

| অপশন | মেকানিজম | অবস্থা |
|---|---|---|
| TPM / Secure Boot / RAM bypass | `HKLM\SYSTEM\Setup\LabConfig`: `BypassTPMCheck`, `BypassSecureBootCheck`, `BypassRAMCheck` = 1 | ✅ |
| Online Microsoft account সরানো | `BypassNRO` = 1 | ✅ |
| Local account | `oobeSystem` → `LocalAccount`, Group `Administrators`, খালি পাসওয়ার্ড | ✅, XML-escaped |
| Same regional options | `Microsoft-Windows-International-Core`, locale থাকলে | ⚠️ locale ছাড়া section বাদ (নিচে) |
| Data collection বন্ধ | `ProtectYourPC = 3` | ✅ |
| BitLocker auto-encryption বন্ধ | `PreventDeviceEncryption` = 1 | ✅ |
| CPU সীমা (POPCNT/SSE4.2, 24H2+) | **বাইপাস করা যায় না** — XML-এ comment হিসেবে লেখা | ✅ সৎ সীমা |

## সঠিক পাওয়া জিনিস

- সব অপশন **opt-in, ডিফল্ট off**; কিছু না বাছলে কোনো ফাইল তৈরি হয় না (`None` / খালি vec)।
- Username XML-escaped (`&`, `<`, `>` …) — injection প্রতিরোধ; টেস্টে `"Jubayer & Sons <admin>"` যাচাই আছে।
- খালি/শুধু-স্পেস username-এ কোনো account section তৈরি হয় না।
- `processorArchitecture="amd64"` হার্ডকোড — ARM64 ISO-তে এই XML ভুল architecture দেবে (নিচে ফাঁক ২)।
- 7টি unit test আছে, সব যৌক্তিক পথ কভার করে।

## ফাঁক ১: `same_regional_options` + locale নেই = নীরব no-op

GUI এখনো locale সরবরাহ করে না (`locale: None`), তাই চেকবক্স টিক দিলেও regional section বেরোয় না — শুধু XML comment থাকে। ব্যবহারকারীর দৃষ্টিতে "অপশন কাজ করলো না"। **সুপারিশ:** GUI থেকে সিস্টেম locale (`GetUserDefaultLocaleName`) পাঠানো হোক, অথবা চেকবক্সটি locale না থাকলে disabled দেখানো হোক।

## ফাঁক ২: `amd64` হার্ডকোড

ARM64 Windows ISO-তে `processorArchitecture="amd64"` থাকলে Windows Setup component মেলাতে পারবে না। **সুপারিশ:** ISO-র architecture (`iso.rs`-এর তথ্য) থেকে `amd64`/`arm64` বেছে নেওয়া।

## ফাঁক ৩: খালি পাসওয়ার্ডের local account

`<Password><Value></Value><PlainText>true</PlainText>` — খালি পাসওয়ার্ডের Administrator account তৈরি হয়। Rufus-এর আচরণের সাথে মেলে, কিন্তু নিরাপত্তা-সংবেদনশীল: UI-তে সতর্কবার্তা থাকা উচিত ("প্রথম লগইনে পাসওয়ার্ড দিন")। এটা code-এর ভুল নয়, UX-এর ঘাটতি।

## বাকি

1. GUI → locale সরবরাহ (ফাঁক ১)।
2. Architecture-aware XML (ফাঁক ২)।
3. খালি-পাসওয়ার্ড সতর্কবার্তা (ফাঁক ৩)।
4. বাস্তব Windows 11 ISO + VM-এ OOBE দিয়ে end-to-end যাচাই — এখনো হয়নি (VM test প্রয়োজন)।
