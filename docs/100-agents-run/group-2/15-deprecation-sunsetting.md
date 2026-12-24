# Agent 15 — Deprecation & Sunsetting

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## নীতি (Group 4-এর মতোই, পুনঃনিশ্চিত)

- **SemVer:** MAJOR.MINOR.PATCH; breaking change শুধু MAJOR-এ।
- **Support window:** ২টি MINOR সংস্করণ (বর্তমান + আগেরটি)।
- **ঘোষণা:** বাদ দেওয়ার অন্তত ১ MINOR আগে ঘোষণা + বিকল্প পথ দেখানো।
- **কখনো বাদ নয়:** `is_safe_target` (ভুল disk-এ লেখা রোধ) — এটি safety
  invariant, feature নয়।

## এই রানে প্রাসঙ্গিক সিদ্ধান্ত

- `parse_dbx`-এর পুরনো আচরণ (প্রথম list-ই শুধু) বাদ দেওয়া হয়েছে — এটি
  bugfix, deprecation নয় (revocation fail-closed দিকে গেছে)।
- `run_modal`-এর signature বদলেছে (`Box` → `Option<Box>`) — internal API,
  public API নয়; কোনো deprecation ঘোষণা লাগে না।
- `ZipError`-এ নতুন variant `TooLarge` যোগ হয়েছে — exhaustive `match`
  করা downstream কোড (এই repo-র বাইরে কেউ নেই) ভাঙবে না, কারণ KalaBoot
  এখনো v1.0-এর আগে।

## বাকি

- `DEPRECATION.md` ফাইল repo root-এ যোগ করা (এই গ্রুপের স্কোপের বাইরে —
  শুধু অনুমোদিত ফাইল ছোঁয়া গেছে)।
