# Agent 1 — Domain যাচাই (KalaBoot)

তারিখ: 2026-12-24 | Group 6 | বাজেট: ০ (কোনো ডোমেইন কেনা হয়নি, কেনা হবেও না অনুমোদন ছাড়া)

## ১. এই VM থেকে যা যাচাই করা হয়েছে (সৎ ফলাফল)

| ডোমেইন | ফলাফল |
|---|---|
| kalaboot.com / .org / .dev | DNS উত্তরে `198.18.17.222/223/224` এসেছে — এগুলো CGNAT/benchmark রেঞ্জ (`198.18.0.0/15`), আসল রেজিস্ট্র্যান্ট IP নয়। এই VM-এর DNS sinkhole/ফিল্টার করা, তাই **DNS দিয়ে registered/available বলা যায় না**। |
| RDAP (`rdap.org/domain/kalaboot.com` ইত্যাদি) | খালি উত্তর (empty body) — এই VM থেকে RDAP endpoint-এ পৌঁছানো যায়নি / ব্লক। **কোনো সিদ্ধান্ত নেওয়া যায়নি।** |
| Web search (`kalaboot.com domain registered`) | সরাসরি kalaboot.com-এর রেকর্ড পাওয়া যায়নি; শুধু ICANN Lookup ব্যবহারের সাধারণ নির্দেশনা পাওয়া গেছে। |

**সিদ্ধান্ত: এই রান থেকে kalaboot.com/.org/.net/.dev-এর কোনোটারই registered/available অবস্থা নিশ্চিত করা যায়নি।** এটা অনুমান করে লেখা হয়নি — লাইভ যাচাই বাকি।

## ২. লাইভ যাচাইয়ের চেকলিস্ট (পরের ধাপ — ব্রাউজার/মানুষের কাজ, ফ্রি)

1. https://lookup.icann.org-এ গিয়ে একে একে লিখুন: `kalaboot.com`, `kalaboot.org`, `kalaboot.net`, `kalaboot.dev`, `kalaboot.app`, `getkalaboot.com`।
2. প্রতিটার জন্য নোট করুন: registrar, creation date, expiry date, status codes, registrant organization (redacted হলে "privacy-protected")।
3. "No match / not found" মানে available-এর ইঙ্গিত; তবে কেনার আগে রেজিস্ট্রারের store-এ দাম যাচাই করতে হবে।
4. একই নামে GitHub org/repo আছে কি না দেখুন: `github.com/kalaboot` — নামের সংঘাত এড়াতে।
5. ট্রেডমার্ক সংঘাত: "KalaBoot" নামে অন্য সফটওয়্যার/কোম্পানি আছে কি না web search করুন।

## ৩. সুপারিশ — ফ্রি বিকল্প (বাজেট ০, তাই এটাই আসল পরিকল্পনা)

- **প্রাথমিক সাইট: GitHub Pages — সম্পূর্ণ ফ্রি, এখনই করা যায়, ডোমেইন কেনার দরকার নেই।**
  - রেপো: `kalaboot/kalaboot.github.io` (বা মূল রেপোর `docs/` থেকে Pages)।
  - URL হবে `https://kalaboot.github.io/` — কোনো খরচ নেই, HTTPS ফ্রি, কাস্টম ডোমেইন পরে যোগ করা যায়।
  - ডাউনলোড হোস্টিং: GitHub Releases (ফ্রি) — `kalaboot.exe` / `kalaboot-cli.exe`।
- **ডোমেইন কেনা (শুধু ভবিষ্যতে, অনুমোদন সাপেক্ষে):** পছন্দের ক্রম — `kalaboot.com` → `kalaboot.org` → `getkalaboot.com` → `kalaboot.dev`। `.com` না পেলে `.org` (ওপেন সোর্স প্রকল্পের জন্য মানানসই)। দাম যাচাই ছাড়া কিনবেন না; প্রথম বছরের ছাড়ের দামে পরের বছরের renewal দাম লুকিয়ে থাকে — renewal দাম দেখে সিদ্ধান্ত নিন।
- **ইমেইল:** ডোমেইন না কেনা পর্যন্ত GitHub-ভিত্তিক যোগাযোগ (Issues/Discussions) — Agent 2-এর ডক দেখুন।

## ৪. বাকি

- [ ] লাইভ ICANN Lookup দিয়ে ৬টি ডোমেইনের অবস্থা নিশ্চিত করা (ব্রাউজার লাগবে)।
- [ ] GitHub Pages সাইট বানানো (v1.0-এর আগে নয়; ডোমেইন সিদ্ধান্তের পর)।
- [ ] ডোমেইন কেনার সিদ্ধান্ত — শুধুমাত্র ব্যবহারকারীর অনুমোদনে, বাজেট ০ নীতি ভেঙে নয়।
