# Agent 11 — Domain যাচাই, দ্বিতীয় দফা (Group 3, 100-agent run)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/01-domain.md`
| বাজেট: ০ (কোনো ডোমেইন কেনা হয়নি)

## এই রানে যা যাচাই করা হয়েছে (এই VM থেকে)

| পরীক্ষা | ফলাফল |
|---|---|
| DNS: `kalaboot.com` / `.org` / `.dev` (`getent hosts`) | আগের মতোই `198.18.17.222` / `.223` / `.224` — CGNAT/benchmark রেঞ্জ (`198.18.0.0/15`), আসল IP নয়। এই VM-এর DNS sinkhole/ফিল্টার করা। **DNS দিয়ে কিছু বলা যায় না।** |
| RDAP: `https://rdap.org/domain/kalaboot.com` (redirect অনুসরণ করে) | **HTTP 404, খালি body** (Group 6-এ ছিল খালি 302)। 404 সাধারণত "not found"-এর ইঙ্গিত দেয়, কিন্তু body খালি এবং এই VM-এর network ফিল্টার করা বলে **এটাকে available-এর প্রমাণ ধরা যাবে না**। |
| Robtex `*.kalaboot.org` পেজ | পেজ আছে, কিন্তু খালি/generated — কোনো DNS রেকর্ড দেখায় না। নিবন্ধনের প্রমাণ নয়। |
| Web search | `kalaboot.com`-এর রেজিস্ট্র্যান্ট রেকর্ড সরাসরি পাওয়া যায়নি। |

**সিদ্ধান্ত (আগের মতোই): এই রান থেকেও `kalaboot.com/.org/.net/.dev`-এর
কোনোটারই registered/available অবস্থা নিশ্চিত করা যায়নি।** RDAP 404 একটা
নতুন ইঙ্গিত মাত্র, প্রমাণ নয় — লাইভ ICANN Lookup-ই একমাত্র ভরসা।

## লাইভ যাচাইয়ের চেকলিস্ট (অপরিবর্তিত — ব্রাউজার/মানুষের কাজ, ফ্রি)

1. https://lookup.icann.org-এ একে একে: `kalaboot.com`, `kalaboot.org`,
   `kalaboot.net`, `kalaboot.dev`, `kalaboot.app`, `getkalaboot.com`।
2. প্রতিটার জন্য: registrar, creation date, expiry date, status codes,
   registrant organization (redacted হলে "privacy-protected")।
3. "No match / not found" মানে available-এর ইঙ্গিত; কেনার আগে রেজিস্ট্রারের
   store-এ দাম যাচাই করতে হবে।
4. `github.com/kalaboot` — GitHub org/repo নামের সংঘাত আছে কি না দেখুন।

## সুপারিশ (অপরিবর্তিত — বাজেট ০)

- **প্রাথমিক সাইট: GitHub Pages (ফ্রি)** — `https://kalaboot.github.io/`,
  ডাউনলোড GitHub Releases-এ। ডোমেইন কেনার দরকার নেই।
- ডোমেইন কেনা (শুধু ভবিষ্যতে, অনুমোদন সাপেক্ষে): পছন্দের ক্রম —
  `kalaboot.com` → `kalaboot.org` → `getkalaboot.com` → `kalaboot.dev`।
  প্রথম বছরের ছাড়ের দামের আড়ালে renewal দাম লুকিয়ে থাকে — renewal দেখে
  সিদ্ধান্ত নিতে হবে।

## বাকি

- [ ] লাইভ ICANN Lookup দিয়ে ৬টি ডোমেইনের অবস্থা নিশ্চিত করা।
- [ ] GitHub Pages সাইট বানানো (v1.0-এর আগে নয়; ডোমেইন সিদ্ধান্তের পর)।
- [ ] ডোমেইন কেনার সিদ্ধান্ত — শুধুমাত্র ব্যবহারকারীর অনুমোদনে।
