# Agent 12 — Email & Newsletter: পর্যালোচনা + Release-day চেকলিস্ট (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/02-email-newsletter.md`

## সিদ্ধান্ত (পর্যালোচনা করে অপরিবর্তিত)

- **v1.0-এর জন্য কোনো আলাদা নিউজলেটার সার্ভিস নয়, কোনো মেইলবক্স কেনা নয়,
  কোনো paid কিছু নয়।** "নিউজলেটার" মানে GitHub Releases + Discussions:
  ব্যবহারকারী রেপো Watch করলেই release ঘোষণা পাবে।
- ডোমেইন না কেনা পর্যন্ত কোনো `@kalaboot.*` ইমেইল ঠিকানা থাকবে না;
  যোগাযোগ শুধু GitHub Issues / Discussions দিয়ে।
- **এই রানে কোনো ইমেইল পাঠানো হয়নি** (পাঠানোর মতো কিছু নেই — v1.0 প্রকাশ হয়নি)।

## টেমপ্লেট (Group 6-এর draft, অপরিবর্তিত — শুধু প্রেরকের নিয়ম যোগ)

### Release ঘোষণা (GitHub Release notes-এর শীর্ষে)
- শিরোনাম: `KalaBoot v1.0.0 — Bootable USB Creator (GPLv3)`
- লাইন: কী নতুন, কোথা থেকে ডাউনলোড (GitHub Releases), SHA-256 যাচাইয়ের
  নির্দেশ, "KalaBoot is not Kala" (বাংলা কিবোর্ড অ্যাপ থেকে আলাদা — Agent 9),
  পরিচিত সীমা (MBR/BIOS পথের অবস্থা — Agent 19 অনুযায়ী)।

### সাপোর্ট উত্তর (GitHub Issue-তে)
- বাগ রিপোর্টে চাওয়া হবে: KalaBoot version, Windows version, ISO নাম,
  Save Log-এর ফাইল (PII সতর্কতা সহ — Agent 17), audit log নয় (audit-এ
  serial/path থাকে না, তবু সংযুক্ত করার আগে ব্যবহারকারীকে জানাতে হবে)।

### প্রেরকের নিয়ম (নতুন)
- কোনো ঘোষণা ব্যক্তিগত ইমেইল থেকে পাঠানো যাবে না — শুধু GitHub Release /
  Discussion থেকে। ডোমেইন কেনা হলে তবেই `@kalaboot.*` ঠিকানা ভাবা যাবে।

## Release-day চেকলিস্ট (v1.0-এর দিন)

- [ ] GitHub Release প্রকাশ + `KALABOOT-KILL-SWITCH.txt` asset যোগ (Agent 7)।
- [ ] Release notes-এ SHA-256 + সীমা + "KalaBoot is not Kala" লাইন।
- [ ] Discussions-এ ঘোষণা পোস্ট।
- [ ] README-র download লিংক Releases-এর দিকে নির্দেশ করে কি না যাচাই।

## বাকি

- [ ] v1.0 প্রকাশের আগে উপরের চেকলিস্ট অনুযায়ী কাজ (এখন করার কিছু নেই)।
- [ ] ডোমেইন সিদ্ধান্তের পর ইমেইল ঠিকানা ভাবা (Agent 11-এর সঙ্গে বাঁধা)।
