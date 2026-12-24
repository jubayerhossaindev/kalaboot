# Agent 14 — Website (ওয়েবসাইট)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · ফাইল: `index.html` (এই ডিরেক্টরিতে, draft) · হোস্টিং: GitHub Pages (free, বাজেট ০)

## ১. এই run-এ যা হলো — আসল HTML draft লেখা হয়েছে

আগের run-এ শুধু site map + content draft ছিল। এই run-এ **`index.html` draft** লেখা হলো (এই ডিরেক্টরিতে): একটাই static ফাইল, কোনো server/database/tracking নেই, কালো থিম (অনুমোদিত UI-র মতো), বাংলা + English hero, ৩ ধাপ, ডাউনলোড বিভাগ, FAQ লিংক, privacy নোট। **এটা draft — GitHub Pages-এ প্রকাশ করা হয়নি।**

## ২. পাতার গঠন

- Header: কাক লোগো (টেক্সট), KalaBoot, ভাষা switcher (BN/EN — draft-এ দুই ভাষার hero আছে)।
- Hero: "৩ ক্লিকে bootable USB" / "Create a bootable USB in 3 clicks" + Download বোতাম + "Free & open source (GPLv3)"।
- ৩ ধাপ: USB লাগান → ISO বাছুন → START চাপুন।
- কেন KalaBoot: ছোট, দ্রুত, native; UEFI/BIOS auto; speed test + bad-block check; কোনো বিজ্ঞাপন নেই।
- Download: portable exe (প্রধান), installer (ঐচ্ছিক), SHA-256 মেলানোর নির্দেশ।
- Footer: GPLv3, GitHub, FAQ, Privacy (কোনো tracking নেই)।

## ৩. বাকি

- [ ] আসল স্ক্রিনশট যোগ করা (Agent 3) — এখন placeholder আছে।
- [ ] `/download/`, `/faq/`, `/docs/`, `/changelog/`, `/privacy/` পাতা (site map অনুযায়ী)।
- [ ] GitHub Pages-এ প্রকাশ + কাস্টম ডোমেইন পরে (Group 6-এর domain যাচাই বাকি)।
- [ ] ডাউনলোড লিংকগুলো আসল release URL দিয়ে বদলানো (এখন `#` placeholder)।
