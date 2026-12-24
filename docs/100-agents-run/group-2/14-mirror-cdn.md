# Agent 14 — Mirror & CDN

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## সিদ্ধান্ত (Group 4-এর মতোই, পুনঃনিশ্চিত)

- একমাত্র মাধ্যম: **GitHub Releases** + GitHub-এর CDN। দ্বিতীয় mirror নয়
  (বাজেট ০, রক্ষণাবেক্ষণের ভার)।
- প্রতিটা release-এ **SHA-256 checksum বাধ্যতামূলক** — ডাউনলোডের পর
  KalaBoot নিজে যাচাই করবে (hash যাচাই কোড আছে)।
- কোনো third-party mirror-এর লিংক দেওয়া হবে না — ভুয়া download-এর
  ঝুঁকি (Group 5-এর trademark watch-এ "Kala" নামে আলাদা অ্যাপ আছে বলে
  বিভ্রান্তির ঝুঁকি নথিভুক্ত)।

## বাকি

- প্রথম release-এর checksum প্রকাশ প্রক্রিয়া (release checklist-এ যোগ করা)।
- Website-এ (GitHub Pages) একটাই download লিংক — Releases-এর দিকে।
