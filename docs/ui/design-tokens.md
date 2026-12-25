# KalaBoot — Design Tokens (KB-UI-05 / KB-UI-08 / KB-UI-20)

একটিমাত্র উৎস। সব ছবি, Figma space ও ভবিষ্যতের native GUI এই টোকেন থেকেই রঙ নেবে।

## Contrast gate (KB-UI-20)

- **Gate: WCAG 2.2.** Normal text ≥ 4.5:1, large text ≥ 3:1, UI components ও focus indicator ≥ 3:1।
- **APCA সম্পূরক মাত্র** — গেট নয়। APCA Lc স্কোর থাকলে সম্পূরক হিসেবে নথিভুক্ত করা যাবে, কিন্তু WCAG 2.2 পাস না করলে কোনো রঙ ব্যবহার করা যাবে না।

## Core tokens

| Token | Value | White text contrast | ব্যবহার |
|---|---|---|---|
| `--kb-green` | `#0B6E2F` | 6.39:1 (AA পাস) | START বোতাম, progress ভরা অংশ — দুই থিমেই একই |
| `--kb-on-green` | `#FFFFFF` | — | সবুজের ওপর লেখা |
| `--kb-bg-black` | `#0A0A0A` | সাদা লেখা 19.80:1 | Black মোড ব্যাকগ্রাউন্ড |
| `--kb-bg-white` | `#FFFFFF` | কালো লেখা 21.00:1 | White মোড ব্যাকগ্রাউন্ড |
| `--kb-field-black` | `#1C1C1E` | — | Black মোড ফিল্ড |
| `--kb-field2-black` | `#242426` | — | Black মোড CANCEL বোতাম, দ্বিতীয় ফিল্ড |
| `--kb-field2-white` | `#F4F4F5` | — | White মোড CANCEL বোতাম, দ্বিতীয় ফিল্ড |
| `--kb-label-black` | `#E3E3E8` | কালো bg-তে 15.48:1 | Black মোড ফিল্ড লেবেল |
| `--kb-label-white` | `#27272A` | সাদা bg-তে 14.89:1 | White মোড ফিল্ড লেবেল |
| `--kb-muted-black` | `#C7C7CC` | কালো bg-তে 11.76:1 | Black মোড দ্বিতীয় লেখা (subtitle, status, footer, log) |
| `--kb-muted-white` | `#3F3F46` | সাদা bg-তে 10.44:1 | White মোড দ্বিতীয় লেখা |
| `--kb-border-black` | `#6E6E73` | ফিল্ডে 3.36:1, bg-তে 3.90:1 | Black মোড ফিল্ড বর্ডার, separator, progress বর্ডার |
| `--kb-border-white` | `#767676` | সাদা bg-তে 4.54:1 | White মোড ফিল্ড বর্ডার |
| `--kb-divider-black` | `#6E6E73` | bg-তে 3.90:1 | Black মোড divider — Figma-র `#333336` (1.57:1) §1.4.11 ফেল বলে retired, border রঙই divider |
| `--kb-divider-white` | `#767676` | সাদা bg-তে 4.54:1 | White মোড divider — Figma-র `#D9D9DE` (1.41:1) ফেল বলে retired |
| `--kb-footer-black` | `#0A0A0A` | — | Black মোড ফুটার — bg-ই; Figma-র `#141414` bg-র সঙ্গে 1.07:1, আলাদা করা যায় না বলে retired |
| `--kb-footer-white` | `#FFFFFF` | — | White মোড ফুটার — bg-ই; Figma-র `#F4F4F5` (1.10:1) retired |
| `--kb-dlg-black` | `#0A0A0A` | — | Black মোড ডায়ালগ ব্যাকগ্রাউন্ড — bg-ই; Figma-র `#161617` কোডে কখনো render হয়নি বলে retired |
| `--kb-dlg-white` | `#FFFFFF` | — | White মোড ডায়ালগ ব্যাকগ্রাউন্ড — bg-ই |
| `--kb-cancel-pressed-black` | `#6E6E73` | সাদা লেখা 5.07:1 | Black মোড চাপা CANCEL bg |
| `--kb-cancel-pressed-white` | `#5A5A5A` | সাদা লেখা 6.90:1 | White মোড চাপা CANCEL bg — পুরনো `#767676` + `#111111` লেখা 4.16:1 (AA ফেল, V-02) বলে বদলানো |
| `--kb-on-cancel-pressed` | `#FFFFFF` | — | চাপা CANCEL-এর লেখা, দুই মোডেই সাদা |
| `--kb-disabled-text-black` | `#808080` | bg-তে 5.01:1, field-এ 4.31:1 | Black মোড disabled লেখা (3:1 floor-এর ওপরে) |
| `--kb-disabled-text-white` | `#767676` | সাদা bg-তে 4.54:1 | White মোড disabled লেখা |
| `--kb-logo-black` | `#FFFFFF` | — | Black মোড কাকের রঙ |
| `--kb-logo-white` | `#111111` | — | White মোড কাকের রঙ |
| `--kb-track-black` | `#000000` | সবুজ ভরা অংশের সঙ্গে 3.29:1 | Black মোড progress track (ফিল্ড `#1C1C1E` নয় — fill/track 3:1 গেটের জন্য) |
| `--kb-track-white` | `#FFFFFF` | সবুজ ভরা অংশের সঙ্গে 6.39:1 | White মোড progress track (1 px বর্ডারে দৃশ্যমান) |
| `--kb-on-disabled` | `#FFFFFF` | disabled bg-তে 5.10:1 | Disabled বোতামের লেখা — ডকে আগে ভুল 5.74:1 লেখা ছিল (5.74:1 আসলে সাদা on `#C81E1E`-এর সংখ্যা; audit V-10) |
| `--kb-text-black` | `#FFFFFF` | — | Black মোড লেখা |
| `--kb-text-white` | `#111111` | — | White মোড লেখা |
| `--kb-focus` | `#005FCC` / `#4DA3FF` | — | Focus indicator — এখন আসল paint code-এ wire করা (`theme::focus_ring_color` + `winutil::draw_focus_ring`): টোকেন bg/field-এ ≥3:1, কিন্তু সবুজ START-এর ওপর 2.43:1/1.07:1 ফেল বলে সেখানে সাদা ring (6.39:1) fallback |
| `--kb-green-on-black` | `#0B6E2F` on `#0A0A0A` | 3.10:1 | শুধু non-text (bar/border) — লেখায় নয় |
| `--kb-progress-idle` | fill 0% | — | READY/idle বার খালি (Figma `--pct:0%`, Rufus idle) — পুরো সবুজ ভরা নয়; `theme::progress_paint(Idle)` |
| `--kb-progress-error` | `#C81E1E` fill, 100% | track-এ 3.66:1 (black) / 5.74:1 (white) | Error/blocked বার লাল ভরা + লাল border (Figma `.progress.blocked`); `theme::progress_paint(Error)` |
| `--kb-green-on-black` | `#0B6E2F` on `#0A0A0A` | 3.10:1 | শুধু non-text (bar/border) — লেখায় নয় |
| `--kb-verify-ok-dark` | `#7ED491` | কালো bg-তে 11.04:1 | Black মোড verify "OK" লেখা (`#0B6E2F` লেখায় 3.10:1 — ফেল) |
| `--kb-verify-err-dark` | `#FF8A80` | কালো bg-তে 8.67:1 | Black মোড verify "failed" লেখা (`#C81E1E` লেখায় 3.45:1 — ফেল) |
| `--kb-danger-bg-black` | `rgba(200,30,30,.16)` | — | Black মোড danger প্যানেলের হালকা ব্যাকগ্রাউন্ড |
| `--kb-danger-bg-white` | `#FDECEC` | — | White মোড danger প্যানেলের হালকা ব্যাকগ্রাউন্ড |

## Semantic tokens (KB-UI-05)

| Token | Value | White/black text contrast | ব্যবহার |
|---|---|---|---|
| `--kb-warning` | `#FFC400` | `#111111` লেখা 11.82:1 (AAA) | WARNING ডায়ালগ |
| `--kb-on-warning` | `#111111` | — | Warning-এর ওপর লেখা |
| `--kb-error` | `#C81E1E` | সাদা লেখা 5.74:1 (AA) | Error / ভুল-ডিস্ক সতর্কতা |
| `--kb-danger` | `#C81E1E` | সাদা লেখা 5.74:1 (AA) | ধ্বংসাত্মক কাজ (write/erase) |
| `--kb-success` | `#0B6E2F` | সাদা লেখা 6.39:1 (AA) | Success / READY / SHA-256 verified |
| `--kb-info` | `#005FCC` | সাদা লেখা 5.98:1 (AA) | Info |
| `--kb-disabled` | `#6E6E6E` | — | Disabled উপাদান (লেখায় নয়) |

## High-contrast টোকেন (KB-UI-20, audit V-11)

Windows High Contrast চালু থাকলে dark mode বন্ধ হয় (`dark_mode_from_setting`),
কিন্তু app তখনো নিজের custom রঙ আঁকে — system প্যালেটকে অগ্রাহ্য করে। এই
টেবিলের প্রতিটা টোকেনের high-contrast মান system রঙ (`GetSysColor`) থেকে
আসে — `darkmode_ext::high_contrast_theme()` সেই `Theme` বানায়। C2
`apply_theme()`-এ `is_high_contrast()` সত্যি হলে এই theme-ই ব্যবহার করবে
(`Theme::black()`/`white()`-এর বদলে)।

| Token | High contrast (system) |
|---|---|
| `--kb-bg-*` / `--kb-field-*` / `--kb-dlg-*` / `--kb-footer-*` | `COLOR_WINDOW` |
| `--kb-text-*` / `--kb-label-*` / `--kb-muted-*` / `--kb-logo-*` | `COLOR_WINDOWTEXT` |
| `--kb-border-*` / `--kb-divider-*` | `COLOR_WINDOWTEXT` |
| `--kb-focus` | `COLOR_HIGHLIGHT` |
| `--kb-track-*` / `--kb-field2-*` (CANCEL bg) | `COLOR_BTNFACE` |
| চাপা CANCEL bg / danger / warning | `COLOR_HIGHLIGHT` (লেখা `COLOR_HIGHLIGHTTEXT`) |
| Disabled লেখা | `COLOR_GRAYTEXT` |
| Verify OK / failed লেখা | `COLOR_WINDOWTEXT` (অর্থ লেখায়, রঙে নয়) |

নোট: high-contrast-এ semantic রঙ (লাল/সবুজ) system highlight-এ মেশে —
অর্থ তখন শুধু লেখা/গ্লিফে থাকে (যা KalaBoot-এ সব জায়গায় আছেই)। আসল
Windows High Contrast-এ rendered যাচাই এখনো বাকি।

## Tonal scale — OKLCH (KB-UI-08)

Green `#0B6E2F` থেকে 11-ধাপ tonal scale (OKLCH, hue ধরে রেখে lightness বদলানো):

| Step | OKLCH (approx) | Hex (approx) |
|---|---|---|
| `--kb-green-50` | oklch(0.97 0.03 145) | `#EAF7EE` |
| `--kb-green-100` | oklch(0.93 0.05 145) | `#D2EDDA` |
| `--kb-green-200` | oklch(0.86 0.08 145) | `#A9DCB8` |
| `--kb-green-300` | oklch(0.77 0.11 145) | `#74C68D` |
| `--kb-green-400` | oklch(0.66 0.13 145) | `#3FA968` |
| `--kb-green-500` | oklch(0.55 0.13 145) | `#1E8A46` |
| `--kb-green-600` | oklch(0.45 0.12 145) | `#0B6E2F` |
| `--kb-green-700` | oklch(0.38 0.10 145) | `#095A27` |
| `--kb-green-800` | oklch(0.31 0.08 145) | `#074420` |
| `--kb-green-900` | oklch(0.24 0.06 145) | `#052F17` |
| `--kb-green-950` | oklch(0.18 0.05 145) | `#03200F` |

Neutral tonal steps (`--kb-neutral-50` … `--kb-neutral-900`): OKLCH achromatic,
50 `#FAFAFA` → 900 `#111111`। শুধু `--kb-green-600` (`#0B6E2F`)-ই START/progress-এ
ব্যবহার হবে; বাকি ধাপ hover/সীমানা/সূক্ষ্ম ভিন্নতায়।

> নোট (নামকরণের অমিল, rename নয়): `theme.rs`-এ `KB_GREEN_PRESSED`
> (`#095A27`)-এর মন্তব্যে `--kb-green-700` লেখা আছে, কিন্তু এই টেবিলে
> `#095A27` হলো green-700-এর কাছাকাছি ধাপ আর `#0B6E2F` হলো green-600 —
> ধাপের নামকরণ টোকেনের সঙ্গে পুরোপুরি মেলে না; মানগুলো ঠিক আছে।
>
> নোট (OKLCH মান যাচাই হয়নি, audit V-10): এই টেবিলের OKLCH triple-গুলো
> approximate — Figma-র মানের সঙ্গে মেলে না (green-700 Figma-তে
> `oklch(47.16% 0.1285 149.03)`, এখানে `oklch(0.38 0.10 145)`; green-600
> Figma-তে `oklch(52% 0.135 149)`, এখানে `oklch(0.45 0.12 145)`)।
> Hex মানগুলোই সত্যের উৎস; OKLCH কলাম শুধু দিকনির্দেশনা।

## Progress লেখা (দুই ভাগে আঁকা)

Progress বারের মাঝখানের লেখা fill-এর সীমানায় দুই রঙে আঁকা হয় (Figma-র
মতো): সবুজ ভরা অংশের ওপর সাদা, খালি track-এর ওপর থিমের লেখার রঙ
(black মোডে সাদা, white মোডে `#111111`)। একটাই রঙে আঁকলে light মোডে
50%-এর নিচে সাদা লেখা track-এ পড়া যেত না (1.26:1)।

## নিষিদ্ধ সবুজ (আর ব্যবহার করা যাবে না)

`#00BD23` (2.53:1), `#01BC21` (2.56:1), `#239654` / `#229651` (3.78:1),
`#009238` / `#009439` (3.97:1), `#2FFF7C`, `#31FF7C`, `#1A9E46` (3.49:1),
`#22C55E` (2.28:1) — সবগুলোই সাদা লেখায় WCAG AA ফেল।

## Status state machine (KB-UI-12)

এক সময়ে একটাই status: `READY` → `Verifying SHA-256` → `Writing …%` (MB/s, বাকি সময়,
ফাইলের নামসহ) → `Verifying` → `Done / READY`। "Ready" ও "writing" একসাথে কখনো নয়।

## Version (KB-UI-14)

একটিমাত্র উৎস: `v1.0.0` — তিন ছবি ও Figma-তে একই।
