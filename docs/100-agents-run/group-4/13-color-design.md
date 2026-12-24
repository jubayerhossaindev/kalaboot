# Agent 13 — Color Design & Color Intelligence — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** রঙের token `#0B6E2F`, OKLCH tonal scale, নিষিদ্ধ সবুজ, দুই থিমে রঙের মিল।

## যাচাই

- **একটিমাত্র সবুজ:** `--kb-green #0B6E2F` — সাদা লেখায় **6.39:1, WCAG AA পাস** (`docs/ui/design-tokens.md`)। START ও প্রগ্রেসে শুধু এটাই — দুই থিমেই একই, flat (gradient/shading নয়)।
- **OKLCH tonal scale:** `#0B6E2F` থেকে ১১ ধাপ (`--kb-green-50` `#EAF7EE` → `--kb-green-950` `#03200F`) — শুধু `--kb-green-600`-ই START/progress-এ; বাকি ধাপ hover/সীমানায় মাত্র।
- **Semantic token:** `--kb-warning #FFC400` (কালো লেখা 13.15:1, AAA), `--kb-error/--kb-danger #C81E1E` (সাদা লেখা 5.74:1, AA), `--kb-success #0B6E2F` (6.39:1, AA), `--kb-info #005FCC` (5.98:1, AA) — সব AA পাস।
- **দুই থিম:** Black (`#0A0A0A` bg, `#1C1C1E` field, `#FFFFFF` text) ও White (`#FFFFFF` bg, `#111111` text) — একই layout, শুধু রঙের রূপ; কাক লোগো থিম অনুযায়ী উল্টো রঙ (সাদা/কালো)।
- **নিষিদ্ধ সবুজের তালিকা নথিভুক্ত:** `#00BD23` (2.53:1), `#239654` (3.78:1), `#009238` (3.97:1), `#2FFF7C`, `#22C55E` (2.28:1) ইত্যাদি — সব সাদা লেখায় AA ফেল।

## ফাঁক — সৎভাবে

- **অনুমোদিত ছবিগুলোতেই নিষিদ্ধ সবুজ আছে:** final প্রগ্রেস `#00BD23`/`#01BC21`, final START `#239654`, dark `#2FFF7C`/`#31FF7C`, white `#009238`/`#009439` (Phase 20–29 spec §৩.৫, পিক্সেল-স্যাম্পলে পাওয়া)। অর্থাৎ অনুমোদিত ছবি আর token-এর মধ্যে অমিল আছে — **টোকেনই চূড়ান্ত**, ছবি নয়। বিল্ডে ছবির রঙ কপি করা যাবে না।
- **`--kb-green-on-black` (`#0B6E2F` on `#0A0A0A`) 3.29:1** — শুধু non-text (bar/border), লেখায় ব্যবহার করা যাবে না।
- **কোডে রঙের যাচাই:** `theme.rs`-এ field border 3:1-এর test পাস; কিন্তু GUI-তে প্রতিটা রঙ-জোড়ার বাস্তব contrast মাপা হয়নি — Phase 68-এ।
