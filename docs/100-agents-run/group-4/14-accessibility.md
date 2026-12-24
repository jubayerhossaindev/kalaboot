# Agent 14 — Accessibility — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** WCAG 2.2 contrast, keyboard, screen reader — NFR-08, NFR-09, M6।

## যাচাই

- **Gate: WCAG 2.2** — normal text ≥4.5:1, large text ≥3:1, UI component ও focus indicator ≥3:1। APCA সম্পূরক মাত্র, গেট নয় (KB-UI-20 সিদ্ধান্ত)।
- **Contrast টেবিল (Phase 20–29 spec §৪) — সব জোড়া পাস:**
  - সাদা/কালো `#0A0A0A` — 19.80:1 (AAA)
  - `#111111`/সাদা — 18.9:1 (AAA)
  - সাদা/`#0B6E2F` (START/progress) — **6.39:1 (AA)**
  - সাদা/`#C81E1E` (error) — 5.74:1 (AA)
  - সাদা/`#005FCC` (info) — 5.98:1 (AA)
  - কালো `#111111`/`#FFC400` (warning) — 13.15:1 (AAA)
  - বর্ডার `#6E6E73`/কালো — 3.9:1 (AA, ≥3:1); বর্ডার `#767676`/সাদা — 4.5:1 (AA)
  - Focus ring — ≥5.9:1 (AA)
- **কোডে:** `windows::uia` (১,৪৯৫ লাইন) — পূর্ণ UIA provider (হাতে বানানো COM vtable, `IRawElementProviderSimple`, `WM_GETOBJECT`, accessible name, language menu, window placement)। `theme.rs`-এ field border 3:1-এর test পাস।
- **"WCAG 2.2 AA" দাবির নিয়ম:** ফুটারে লেখা যাবে শুধু তখনই যখন সব জোড়া পাস করে (KB-UI-13) — White ছবিতে ভুল দাবি ছিল, বিল্ডে সেটা করা যাবে না।

## ফাঁক / বাকি

- **Keyboard-only test ও NVDA screen reader test হয়নি** — Phase 68-এ (S6 metric: ১০০% flow Tab/Enter/Space-এ)।
- **Focus indicator-এর বাস্তব যাচাই হয়নি** — Windows-এ GUI চালিয়ে দেখতে হবে।
- **বাংলা UI-র contrast:** একই 17 px base ও একই contrast গেট প্রযোজ্য — বাংলা ফন্টে বাস্তব যাচাই Phase 69-এ।
- **M6-এর শর্ত:** একটাও ফেল থাকলে G68 পাস নয় — token-স্তরে কোনো ফেল নেই, কিন্তু GUI-স্তরে যাচাই বাকি।
