# Agent 1 — Visual Regression (Group 3, 100-agent run)

তারিখ: 2026-12-24 | ভিত্তি: Group 5-এর `60-agents-run/group-5/01-visual-regression.md` + অনুমোদিত UI ছবি

## এই রানে যা করা হয়েছে

- রেফারেন্স ফাইলগুলো আবার যাচাই করা হয়েছে — সব আছে:
  - `docs/ui/kalaboot-final-ui-approved.webp` (কালো থিম, 86% progress)
  - `docs/ui/kalaboot-white-mode.webp`
  - `docs/ui/design-tokens.md`
  - `docs/ui/kalaboot-dark-mode.webp`
- Group 5-এর ৮ screen-এর চেকলিস্ট হালনাগাদ করা হয়েছে (নিচে)। নতুন কোডে UI-তে
  দৃশ্যমান কোনো বদল আসেনি — তাই চেকলিস্টের যাচাই পয়েন্ট একই আছে, শুধু
  প্রতিটি screen-এ "Group 3-এ নতুন" অবস্থা যোগ করা হয়েছে।

## ৮টি screen-এর হালনাগাদ চেকলিস্ট

| # | Screen | মূল যাচাই পয়েন্ট | Group 3-এর অবস্থা |
|---|---|---|---|
| 1 | Main — READY | সব ফিল্ড ডিফল্ট, progress bar-এ "READY", ISO verify PASS না হওয়া পর্যন্ত START disabled | অপরিবর্তিত; live screenshot বাকি |
| 2 | Verifying SHA-256 | Status "Verifying SHA-256", START disabled | অপরিবর্তিত; live যাচাই বাকি |
| 3 | Writing — progress | আয়তাকার bar, "Copying ISO files: NN.N%", MB/s + remaining, CANCEL সক্রিয় | অনুমোদিত ছবির 86% অবস্থার সঙ্গে মিলে (দেখে যাচাই করা) |
| 4 | Done — READY | Status "Done"/READY, সবুজ success, log-এ সম্পূর্ণ বিবরণ | অপরিবর্তিত; live যাচাই বাকি |
| 5 | Error — verify failed / লেখা ব্যর্থ | লাল `#C81E1E` (সাদা লেখা 5.74:1), START disabled, ডিস্ক "ভালো" দেখাবে না | অপরিবর্তিত; live যাচাই বাকি |
| 6 | Warning — system disk / ভুল ডিস্ক | হলুদ `#FFC400` + কালো লেখা (13.15:1), "BLOCKED — SYSTEM DISK", START disabled | অপরিবর্তিত; live যাচাই বাকি |
| 7 | Settings dialog | Theme System/Black/White, ভাষা, tutorial, verify ISO, update check OFF — Agent 4-এর spec | **নতুন:** core-এ `Settings::load_for_exe` wiring helper যোগ হয়েছে (Agent 4); dialog এখনো GUI-তে বসেনি — বাকি |
| 8 | White mode | সাদা `#FFFFFF`, কালো লেখা `#111111` (21:1), একই layout, সবুজ START অপরিবর্তিত | অপরিবর্তিত; live যাচাই বাকি |

## নতুন সতর্কতা (Agent 19-এর ফাঁকের সঙ্গে সম্পর্ক)

- Tutorial-এর ধাপ ৩ (Agent 5) MBR/BIOS বেছে নেওয়ার কথা বলে — কিন্তু
  ISO mode-এ MBR+BIOS USB এখন boot code ছাড়া লেখা হয় (প্রথম 446 বাইট শূন্য)।
  `mbr.rs` না আসা পর্যন্ত Settings dialog / tutorial-এ MBR+BIOS নির্বাচনে
  সতর্কবার্তা দেখানো উচিত, নইলে UI এমন কিছু প্রতিশ্রুতি দেবে যা boot করবে না।

## বাকি (সৎভাবে)

- Windows GUI-র live screenshot তুলে pixel-তুলনা করা হয়নি — এই Linux VM-এ
  Windows GUI চালানো যায় না। VM-এ screenshot + তুলনা বাকি (Group 5 থেকেই বাকি)।
- Screen 1, 2, 4, 5, 6, 8-এ "পাস/ফেল" রায় live screenshot ছাড়া দেওয়া যায় না।
