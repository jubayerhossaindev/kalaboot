# Agent 1 — Visual Regression (Group 5)

তারিখ: 2026-12-24। ভিত্তি: অনুমোদিত চূড়ান্ত UI ছবি
`docs/ui/kalaboot-final-ui-approved.webp` (কালো থিম, v1.0.0, 86% progress অবস্থা),
`docs/ui/design-tokens.md` এবং `docs/ui/kalaboot-white-mode.webp`।
নিয়ম: Figma UI 100% same-to-same, WCAG 2.2 (normal text ≥ 4.5:1, large ≥ 3:1,
UI component/focus ≥ 3:1)।

## অনুমোদিত ছবি থেকে যা যাচাই করা হয়েছে (সরাসরি দেখে)

- হেডার: সাদা কাক লোগো + "KalaBoot" বড় লেখা + "Bootable USB Creator" সাবটাইটেল,
  ডানে minimize/maximize/close বোতাম ও "v1.0.0"।
- ফিল্ড ক্রম: Device → Boot selection → Image option → Partition scheme +
  Target system (পাশাপাশি) → Show advanced drive properties → Volume label →
  File system + Cluster size (পাশাপাশি) → Hide advanced format options →
  Quick format / Create extended label and icon files (চেক করা) /
  Check device for bad blocks (আনচেক) + Bad blocks: 1 pass → progress bar →
  START (সবুজ) / CANCEL → নিচে ৪টি ছোট আইকন বোতাম → স্ট্যাটাস লাইন।
- Progress bar আয়তাকার (গোল নয়), ভেতরে সাদা লেখা "Copying ISO files: 86.0%"।
- START বোতাম: গাঢ় সবুজ `#0B6E2F`, সাদা লেখা (6.4:1, WCAG AA পাস)।
- স্ট্যাটাস লাইন: `F:\sources\install.wim (4.4 GB) • 86.0% • 42 MB/s • 00:00:46 remaining`।

## ৮টি screen-এর visual যাচাই চেকলিস্ট

প্রতিটি screen-এ যাচাই: (ক) উপাদানের ক্রম ও অবস্থান অনুমোদিত ছবির মতো,
(খ) রঙ design-tokens.md অনুযায়ী, (গ) লেখা/বোতামের contrast WCAG 2.2,
(ঘ) progress bar আয়তাকার, (ঙ) একসঙ্গে ঠিক একটি status (KB-UI-12)।

| # | Screen | মূল যাচাই পয়েন্ট | অবস্থা |
|---|---|---|---|
| 1 | Main — READY (কিছু লেখা হয়নি) | সব ফিল্ড খালি/ডিফল্ট, progress bar-এ "READY", START disabled যতক্ষণ ISO verify PASS নয় | চেকলিস্ট তৈরি; Windows-এ live screenshot দিয়ে যাচাই বাকি |
| 2 | Verifying SHA-256 | Status "Verifying SHA-256", START disabled, progress indeterminate/শতাংশ | চেকলিস্ট তৈরি; live যাচাই বাকি |
| 3 | Writing — progress | আয়তাকার bar, ভেতরে "Copying ISO files: NN.N%", MB/s + remaining, CANCEL সক্রিয় | অনুমোদিত ছবির 86% অবস্থার সঙ্গে মিলে (দেখে যাচাই করা) |
| 4 | Done — READY | Status "Done"/READY, সবুজ success, log-এ সম্পূর্ণ বিবরণ | চেকলিস্ট তৈরি; live যাচাই বাকি |
| 5 | Error — verify failed / লেখা ব্যর্থ | লাল `#C81E1E` (সাদা লেখা 5.74:1), START disabled, ডিস্ক "ভালো" দেখাবে না | চেকলিস্ট তৈরি; live যাচাই বাকি |
| 6 | Warning — system disk / ভুল ডিস্ক | হলুদ `#FFC400` + কালো লেখা (13.15:1), "BLOCKED — SYSTEM DISK", START disabled | চেকলিস্ট তৈরি; live যাচাই বাকি |
| 7 | Settings dialog | Theme (System/Black/White), ভাষা, tutorial, verify ISO, update check OFF — Agent 4-এর spec অনুযায়ী | Spec আছে; dialog এখনো GUI-তে বসেনি — বাকি |
| 8 | White mode | সাদা ব্যাকগ্রাউন্ড `#FFFFFF`, কালো লেখা `#111111` (21:1), একই layout, সবুজ START অপরিবর্তিত | `kalaboot-white-mode.webp` রেফারেন্স আছে; live যাচাই বাকি |

## সীমা (সৎভাবে)

- এই agent শুধু অনুমোদিত ছবি দেখে যাচাই করেছে; Windows GUI-র live screenshot
  তুলে pixel-তুলনা করা হয়নি — কারণ এই পরিবেশে Windows GUI চালানো যায় না।
  Live visual regression (VM-এ screenshot + তুলনা) বাকি।
- Screen 1, 2, 4, 5, 6, 8-এর চেকলিস্ট লেখা হয়েছে, কিন্তু "পাস/ফেল" রায়
  live screenshot ছাড়া দেওয়া যায় না — তাই সেগুলো "বাকি" হিসেবে চিহ্নিত।
