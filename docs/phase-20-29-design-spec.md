# KalaBoot — Phases 20–29 Design Spec Consolidation (ডিজাইন স্পেসিফিকেশন একত্রীকরণ)

**তারিখ:** 2026-12-24
**ফেজ:** Phase 20–29 (Design)
**অবস্থা:** অনুমোদিত ডিজাইনের একত্রিত বিল্ড স্পেসিফিকেশন — নতুন ডিজাইন নয়
**Gate:** G29 — ডিজাইন অনুমোদন রেকর্ড (§১৩ দেখুন)

> **এই নথির নিয়ম — Figma UI 100% same-to-same।** এই নথিতে কোনো নতুন ডিজাইন বানানো হয়নি। যা ইতিমধ্যে অনুমোদিত হয়েছে — অনুমোদিত ছবি তিনটি, Figma স্পেস "KalaBoot Figma UI"-এর ৮টি স্ক্রিন, `docs/ui/design-tokens.md`-এর টোকেন, Phase 10 PRD-র §৯ UI Reference, এবং 2026-12-24-এর UI/UX অডিট রিপোর্ট — সেগুলোকে এক জায়গায় একত্র করে বিল্ড করার মতো স্পেসিফিকেশন লেখা হয়েছে। কোনো রঙ, লেআউট, লেবেল বা ফ্লো বদলানো হয়নি। যেখানে উৎসগুলোর মধ্যে অমিল আছে, সেখানে অমিলটি সৎভাবে নথিভুক্ত করা হয়েছে (§১২) এবং **টোকেন ও Figma সোর্সই চূড়ান্ত** — পিক্সেল-স্যাম্পল করা ছবির রঙ নয়।

## উৎস (Sources)

| উৎস | যা নেওয়া হয়েছে |
|---|---|
| `docs/ui/kalaboot-final-ui-approved.webp` | অনুমোদিত মূল স্ক্রিন (final) — কালো থিম, কাক লোগো, লম্বা উইন্ডো, 86% প্রগ্রেস |
| `docs/ui/kalaboot-dark-mode.webp` | Black মোড মূল স্ক্রিন — READY অবস্থা |
| `docs/ui/kalaboot-white-mode.webp` | White মোড মূল স্ক্রিন — READY অবস্থা |
| Figma স্পেস "KalaBoot Figma UI" (`~/workspace/ts-spaces/kalaboot-figma-ui/index.html`) | ৮টি স্ক্রিন (Step 1–8), লেআউট টোকেন, কনট্রাস্ট টেবিল, ক্লিকযোগ্য প্রোটোটাইপ ফ্লো |
| `docs/ui/design-tokens.md` (KB-UI-05 / KB-UI-08 / KB-UI-20) | রঙের টোকেন, WCAG 2.2 গেট, OKLCH টোনাল স্কেল, নিষিদ্ধ সবুজ, স্ট্যাটাস স্টেট মেশিন |
| `docs/phase-10-prd-draft.md` §৯ (UI Reference), FR-35–FR-40 | Rufus লেআউট same-to-same, tall window, Black + White থিম, কাক লোগো, Settings, বাংলা + ইংরেজি |
| `docs/ui-ux-audit-report-2026-12-24.md` (KB-UI-01–23) | অডিট ফলাফল — কোন issue খোলা, কোনটি Figma-তে ঠিক হয়েছে (§১২) |

---

## ১. ডিজাইনের মূল সিদ্ধান্ত (Design Principles)

1. **Rufus লেআউট same-to-same (FR-35)।** একটাই মূল উইন্ডো, একই ক্রমে একই কন্ট্রোল: Drive Properties → Device → Boot selection → Image option → Partition scheme + Target system → Volume label → File system + Cluster size → Format Options → Status/প্রগ্রেস → START/CANCEL → লগ/স্ট্যাটাস বার। ক্রম, গ্রুপিং বা কন্ট্রোলের সংখ্যা বদলানো যাবে না।
2. **একটিমাত্র লেআউট, দুটি থিম।** Black মোড ও White মোড একই লেআউটের শুধু রঙের রূপ। থিম বদলে ফিল্ড, বোতাম, ক্রম বা লেবেল বদলাবে না।
3. **৩-ক্লিক, Auto Mode প্রথমে।** ডিফল্ট Auto Mode — ISO বাছলেই Partition scheme, Target system, File system নিজে থেকে ঠিক হয়। Advanced অপশন ঐচ্ছিক, লুকানো অবস্থায় থাকে।
4. **কালো থিম প্রধান, White Mode পাশে।** থিমের ডিফল্ট system-based — OS dark হলে Black, OS light হলে White; ব্যবহারকারী Black বা White-এ override করতে পারে (FR-37)।
5. **একটাই সবুজ।** START ও প্রগ্রেসে শুধু `#0B6E2F`। অন্য কোনো সবুজ UI-তে ব্যবহার করা যাবে না (§৩.৪)।
6. **এক সময়ে একটাই স্ট্যাটাস।** "Ready" ও "Writing" কখনো একসাথে নয় (§৯)।
7. **ভার্সন একটিমাত্র উৎস থেকে।** `v1.0.0` — সব ছবি, Figma ও অ্যাপে একই (KB-UI-14)।

---

## ২. লেআউট ও স্পেসিং (Layout & Spacing)

Figma সোর্স থেকে নেওয়া পরিমাপ — এগুলোই বিল্ডের সংখ্যা।

| টোকেন / পরিমাপ | মান | প্রয়োগ |
|---|---|---|
| `--kb-frame-width` | **700 px** | মূল উইন্ডোর ফ্রেম প্রস্থ |
| Window padding | **38 px** | উইন্ডোর চারপাশের ভেতরের ফাঁক |
| Section gap | **34 px** | সেকশনের মধ্যে ফাঁক (Device → Boot selection → Image option …) |
| `--kb-field-height` | **54 px** | সব ফিল্ড/ড্রপডাউন/টেক্সট বক্সের উচ্চতা |
| `--kb-start-height` | **60 px** | START ও CANCEL বোতামের উচ্চতা |
| `--kb-progress-height` | **46 px** | প্রগ্রেস বারের উচ্চতা |
| `--kb-progress-radius` | **3 px** | প্রগ্রেস বার — **আয়তাকার, কখনো full-round নয়** |
| Base font / Heading | **17 px / 30 px** | মূল লেখা 17 px, শিরোনাম 30 px |
| উইন্ডো আকৃতি | Tall (লম্বা) | Rufus-এর চেয়ে বড় height, spacious লেআউট, বড় START/প্রগ্রেস, পড়তে সহজ ফন্ট (FR-36) |

### মূল উইন্ডোর কাঠামো (উপর থেকে নিচে — এই ক্রমই চূড়ান্ত)

1. **হেডার:** বামে সাদা কাক লোগো + `KalaBoot` (বড়, মোটা) + নিচে `Bootable USB Creator`; ডানে minimize / maximize / close বোতাম; তার নিচে `v1.0.0`।
2. **বিভাজক রেখা** (হেডারের নিচে)।
3. **Drive Properties সেকশন:**
   - `Device` লেবেল + ড্রপডাউন — উদাহরণ: `CCCOMA_X64FRE_EN-GB_DV9 (F:) [8 GB]`
   - `Boot selection` লেবেল + ফিল্ড — সবুজ ✓ ব্যাজসহ ISO নাম, যেমন `Win11_22H2_EnglishInternational_x64.iso`; ডানে split-button-এর ▼ অংশ (SELECT chevron — Download / checksum মেনু খোলে, KB-UI-09)
   - `Image option` লেবেল + ড্রপডাউন — `Standard Windows installation`
   - `Partition scheme` + `Target system` — **পাশাপাশি দুই কলাম**: `GPT` | `UEFI (non-CSM)` (Target-এ `?` আইকন)
   - `Show advanced drive properties` টগল — **একবারই, এক জায়গায়** (KB-UI-01: ছবিতে দুইবার থাকা ভুল, Figma-তে ঠিক আছে)
4. **Format Options সেকশন:**
   - `Volume label` লেবেল + টেক্সট ফিল্ড — `WINDOWS11_23H2` (টেক্সট ফিল্ডে `▼` তির থাকবে না — KB-UI-17)
   - `File system` + `Cluster size` — **পাশাপাশি দুই কলাম**: `NTFS` | `4096 bytes (Default)`
   - `Hide advanced format options` টগল — সঠিক জায়গায়, Format Options-এর ভেতরে (KB-UI-02)
   - চেকবক্স সারি ১: ☑ `Quick format` (ডিফল্ট on) …… ☑ `Create extended label and icon files` (ডিফল্ট on)
   - চেকবক্স সারি ২: ☐ `Check device for bad blocks` (ডিফল্ট off — Rufus-এর মতো) + তার পাশেই `Bad blocks: 1 pass` ড্রপডাউন (KB-UI-02: "1 pass" লেবেল ছাড়া একা থাকবে না)
5. **প্রগ্রেস বার (আয়তাকার, 46 px, radius 3 px):** ভরা অংশ `#0B6E2F`, খালি অংশ ফিল্ড-রঙ; ভেতরে সাদা লেখা — লেখার সময় `Copying ISO files: 86.0%`, নিষ্ক্রিয় অবস্থায় `READY`। বারের রেখা বারের সীমানার বাইরে বেরোবে না (KB-UI-16)।
6. **বোতাম সারি — ক্রম চূড়ান্ত:** বামে **START** (সবুজ `#0B6E2F`, সাদা লেখা), ডানে **CANCEL** (নিরপেক্ষ/ধূসর)। দুই থিমে একই ক্রম (KB-UI-19: White ছবিতে উল্টো ক্রম ভুল)।
7. **ছোট আইকন সারি (৪টি):** গ্লোব (ভাষা/ওয়েব) · `i` (তথ্য/About) · গিয়ার (Settings) · ☰ (মেনু/লগ)। গিয়ার আইকন Settings খোলে (§১০.৯)।
8. **স্ট্যাটাস বার (নিচে, দুই লাইন):**
   - লাইন ১: বর্তমান ফাইল ও অগ্রগতি — যেমন `F:\sources\install.wim (4.4 GB) • 86.0% • 42 MB/s • 00:00:46 remaining`; নিষ্ক্রিয় অবস্থায় `1 device found • 00:00:00`
   - লাইন ২ (ফুটার): `KalaBoot v1.0.0 • WCAG 2.2 AA • Gate: WCAG 2.2, APCA supplementary`

### লেবেলের সঠিক বানান (সব থিমে একই — KB-UI-15)

`UEFI (non-CSM)` (হাইফেনসহ), `4096 bytes (Default)` (বড় হাতের D), লেবেলে **কোলন নেই** (`Device`, `Boot selection` — `Device:` নয়), শিরোনামে আন্ডারলাইন নেই। সব লেবেল স্ট্রিং একটিমাত্র উৎস (string table) থেকে আসবে।

### রেসপন্সিভ / ছোট প্রস্থ

- Figma সোর্স: `@media (max-width:900px)`-এ লেয়ার ৩-কলাম গ্রিডে wrap হয়, stepper `flex-wrap:wrap`, zoombar লুকানো থাকে।
- 390 px harness অডিট (2026-12-23): `overflow_px: 0`, `mobile_layout: pass`, কোনো horizontal scroller নেই।
- লম্বা ISO নাম: `.iso-field .name`-এ `overflow:hidden; text-overflow:ellipsis; white-space:nowrap` — নাম কাটা যাবে ellipsis দিয়ে, ফিল্ড ভাঙা যাবে না (KB-UI-07 আংশিক খোলা — 390 px-এ দৃশ্যমান যাচাই বাকি)।

---

## ৩. Design Tokens (রঙের টোকেন)

একটিমাত্র উৎস: `docs/ui/design-tokens.md`। সব ছবি, Figma ও নেটিভ GUI এই টোকেন থেকেই রঙ নেবে।

### ৩.১ Core টোকেন

| Token | Value | সাদা লেখার কনট্রাস্ট | ব্যবহার |
|---|---|---|---|
| `--kb-green` | `#0B6E2F` | **6.39:1 (AA পাস)** | START বোতাম, প্রগ্রেস ভরা অংশ — **দুই থিমেই একই** |
| `--kb-on-green` | `#FFFFFF` | — | সবুজের ওপর লেখা |
| `--kb-bg-black` | `#0A0A0A` | সাদা লেখা 19.80:1 | Black মোড ব্যাকগ্রাউন্ড |
| `--kb-bg-white` | `#FFFFFF` | কালো লেখা 21.00:1 (খাঁটি কালো `#000000`-এর ক্ষেত্রে; `#111111` লেখায় 18.9:1 — §৪ দেখুন) | White মোড ব্যাকগ্রাউন্ড |
| `--kb-field-black` | `#1C1C1E` | — | Black মোড ফিল্ড |
| `--kb-text-black` | `#FFFFFF` | — | Black মোড লেখা |
| `--kb-text-white` | `#111111` | — | White মোড লেখা |
| `--kb-focus` | `#005FCC` / `#4DA3FF` | — | Focus indicator (White মোডে `#005FCC`, Black মোডে `#4DA3FF`) |
| `--kb-green-on-black` | `#0B6E2F` on `#0A0A0A` | 3.29:1 | **শুধু non-text** (bar/border) — লেখায় নয় |

### ৩.২ থিম টোকেন (Figma সোর্স)

| Token | Black মোড | White মোড | ব্যবহার |
|---|---|---|---|
| Background | `#0A0A0A` | `#FFFFFF` | উইন্ডো ব্যাকগ্রাউন্ড |
| Field | `#1C1C1E` | `#FFFFFF` (সাদা ফিল্ড, ধূসর বর্ডার) | ইনপুট/ড্রপডাউন |
| Border | `#6E6E73` | `#767676` | ফিল্ডের বর্ডার |
| Text | `#FFFFFF` | `#111111` | মূল লেখা |
| Muted text | `#8E8E93` (Black মোডে) | `#767676` (White মোডে) | Disabled/গৌণ লেখা |
| Crow logo | সাদা কাক | কালো কাক | হেডার লোগো (থিম অনুযায়ী উল্টো রঙ) |
| START / Progress | `#0B6E2F` | `#0B6E2F` | দুই থিমেই একই সবুজ, flat (gradient/shading নয়) |

### ৩.৩ Semantic টোকেন (KB-UI-05)

| Token | Value | লেখার কনট্রাস্ট | ব্যবহার |
|---|---|---|---|
| `--kb-warning` | `#FFC400` | কালো লেখা 13.15:1 (AAA) | WARNING ডায়ালগ, সতর্কতা ত্রিভুজ |
| `--kb-on-warning` | `#111111` | — | Warning-এর ওপর লেখা |
| `--kb-error` | `#C81E1E` | সাদা লেখা 5.74:1 (AA) | Error / ভুল-ডিস্ক সতর্কতা |
| `--kb-danger` | `#C81E1E` | সাদা লেখা 5.74:1 (AA) | ধ্বংসাত্মক কাজ (write/erase) — ভুল-ডিস্ক প্যানেল |
| `--kb-success` | `#0B6E2F` | সাদা লেখা 6.39:1 (AA) | Success / READY / SHA-256 verified |
| `--kb-info` | `#005FCC` | সাদা লেখা 5.98:1 (AA) | Info |
| `--kb-disabled` | `#6E6E6E` | — | Disabled উপাদান (লেখায় নয়; লেখায় muted রঙ §৩.২ দেখুন) |

### ৩.৪ Tonal Scale — OKLCH (KB-UI-08)

`#0B6E2F` থেকে 11-ধাপ tonal scale (OKLCH, hue ধরে রেখে lightness বদলানো)। **শুধু `--kb-green-600` (`#0B6E2F`)-ই START/progress-এ ব্যবহার হবে;** বাকি ধাপ hover/সীমানা/সূক্ষ্ম ভিন্নতায় মাত্র।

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

Neutral tonal steps (`--kb-neutral-50` … `--kb-neutral-900`): OKLCH achromatic, 50 `#FAFAFA` → 900 `#111111`।

### ৩.৫ নিষিদ্ধ সবুজ (আর ব্যবহার করা যাবে না)

`#00BD23` (2.53:1), `#01BC21` (2.56:1), `#239654` / `#229651` (3.78:1), `#009238` / `#009439` (3.97:1), `#2FFF7C`, `#31FF7C`, `#1A9E46` (3.49:1), `#22C55E` (2.28:1) — সবগুলোই সাদা লেখায় WCAG AA ফেল। অডিটে পিক্সেল-স্যাম্পলে অনুমোদিত ছবিগুলোতে এই রঙগুলো পাওয়া গেছে (final প্রগ্রেস `#00BD23`/`#01BC21`, final START `#239654`, dark `#2FFF7C`/`#31FF7C`, white `#009238`/`#009439`) — **বিল্ডে এগুলো ব্যবহার করা যাবে না; টোকেন `#0B6E2F`-ই ব্যবহার হবে** (§১২ দেখুন)।

---

## ৪. WCAG 2.2 Contrast টেবিল (কনট্রাস্ট গেট)

**Gate: WCAG 2.2।** Normal text ≥ 4.5:1, large text ≥ 3:1, UI components ও focus indicator ≥ 3:1। **APCA সম্পূরক মাত্র — গেট নয়।** APCA Lc স্কোর থাকলে সম্পূরক হিসেবে নথিভুক্ত করা যাবে, কিন্তু WCAG 2.2 পাস না করলে কোনো রঙ ব্যবহার করা যাবে না (KB-UI-20 — সিদ্ধান্ত নথিভুক্ত)।

| জোড়া | কনট্রাস্ট | WCAG 2.2 |
|---|---|---|
| সাদা `#FFFFFF` / কালো `#0A0A0A` (Black bg) | 19.80:1 | AAA পাস |
| সাদা `#FFFFFF` / কালো `#000000` | 21.00:1 | AAA পাস |
| কালো `#111111` লেখা / সাদা `#FFFFFF` (White bg) | 18.9:1 | AAA পাস |
| Muted লেখা / কালো `#0A0A0A` | 11.8:1 | AAA পাস |
| Muted লেখা / সাদা `#FFFFFF` | 10.4:1 | AAA পাস |
| সাদা `#FFFFFF` / গাঢ় সবুজ `#0B6E2F` (START, প্রগ্রেস) | **6.39:1** | AA পাস (AAA নয়) |
| গাঢ় সবুজ `#0B6E2F` / সাদা `#FFFFFF` | 6.4:1 | AA পাস |
| গাঢ় সবুজ `#0B6E2F` / কালো `#0A0A0A` | 3.29:1 | শুধু non-text (bar/border) — লেখায় ফেল, তাই লেখায় ব্যবহার নয় |
| সাদা `#FFFFFF` / লাল `#C81E1E` (error/danger) | 5.74:1 | AA পাস |
| সাদা `#FFFFFF` / নীল `#005FCC` (info) | 5.98:1 | AA পাস |
| কালো `#111111` / হলুদ `#FFC400` (warning) | 13.15:1 (Figma: 11.8:1) | AAA পাস |
| বর্ডার `#6E6E73` / কালো `#0A0A0A` | 3.9:1 | AA পাস (UI component ≥ 3:1) |
| বর্ডার `#767676` / সাদা `#FFFFFF` | 4.5:1 | AA পাস (UI component ≥ 3:1) |
| Focus ring | ≥ 5.9:1 | AA পাস (≥ 3:1) |

**"WCAG 2.2 AA" দাবির নিয়ম:** ফুটারে `WCAG 2.2 AA` লেখা যাবে শুধু তখনই, যখন উপরের সব জোড়া পাস করে। কোনো একটি জোড়া ফেল করলে দাবিটি সরাতে হবে (KB-UI-13 — White ছবির ফুটারে ভুল দাবি ছিল, START 3.97:1 ফেল থাকা সত্ত্বেও)।

---

## ৫. Typography (টাইপোগ্রাফি)

| বিষয় | স্পেসিফিকেশন |
|---|---|
| ফন্ট পরিবার | Segoe UI-ধাঁচের sans-serif (Figma-তে); নেটিভ Windows অ্যাপে সিস্টেম sans-serif। **নেটিভ ফন্ট এখনো চূড়ান্তভাবে নির্ধারিত নয়** — অডিটে UNVERIFIED; টাইপোগ্রাফির কোনো বিশেষজ্ঞ স্কিল নেই (৫২ স্কিলে ০টি)। বিল্ডে ফন্ট বদলানো যাবে না — Figma-র ধাঁচই অনুসরণ করতে হবে। |
| Base / Heading | **17 px / 30 px** (Figma সোর্স) |
| হায়ারার্কি | শিরোনাম (`KalaBoot`) বড়-মোটা, সেকশন লেবেল (`Device`, `Boot selection`) মাঝারি, ফিল্ডের ভেতরের লেখা base — হায়ারার্কি স্পষ্ট, অডিটে PASS (দৃশ্যমান) |
| লাইন হাইট / লেটার স্পেসিং | সংখ্যায় নথিভুক্ত নেই — NOT TESTED; বিল্ডে Figma-র ডিফল্ট অনুসরণ করতে হবে, নিজে থেকে নতুন মান বানানো যাবে না |
| ভাষা | ইংরেজি প্রথমে; বাংলা UI Phase 69 i18n-এ (FR-40: বাংলা + ইংরেজি প্রথমে)। বাংলা ফন্টে একই 17 px base ও একই কনট্রাস্ট গেট প্রযোজ্য |
| সংখ্যা/শতাংশ | প্রগ্রেসের `%`, MB/s, বাকি সময় — একই base ফন্টে, প্রগ্রেস বারের ভেতরে সাদা মোটা লেখা |

---

## ৬. Wireframe — মূল উইন্ডো (টেক্সট)

```
┌──────────────────────────────────────────────────────────────┐
│ [কাক লোগো] KalaBoot                              [—] [▢] [✕] │
│            Bootable USB Creator                  v1.0.0      │
├──────────────────────────────────────────────────────────────┤
│ Device                                                         │
│ [CCCOMA_X64FRE_EN-GB_DV9 (F:) [8 GB]               ▼]        │
│ Boot selection                                                 │
│ [✓ Win11_22H2_EnglishInternational_x64.iso         ▼]        │
│ Image option                                                   │
│ [Standard Windows installation                     ▼]        │
│ Partition scheme              Target system                    │
│ [GPT                        ▼] [UEFI (non-CSM)  ?  ▼]        │
│ ^ Show advanced drive properties                               │
│ Volume label                                                   │
│ [WINDOWS11_23H2                                     ]        │
│ File system                   Cluster size                     │
│ [NTFS                       ▼] [4096 bytes (Default) ▼]        │
│ ^ Hide advanced format options                                 │
│ ☑ Quick format      ☑ Create extended label and icon files     │
│ ☐ Check device for bad blocks  [Bad blocks: 1 pass ▼]         │
│ ┌──────────────────────────────────────────────────────────┐   │
│ │██████████████ Copying ISO files: 86.0%                    │   │
│ └──────────────────────────────────────────────────────────┘   │
│ [      START      ]                    [     CANCEL     ]      │
│ [◉] [i] [⚙] [☰]                                                │
│ F:\sources\install.wim (4.4 GB) • 86.0% • 42 MB/s • 00:00:46  │
│ KalaBoot v1.0.0 • WCAG 2.2 AA • Gate: WCAG 2.2, APCA suppl.   │
└──────────────────────────────────────────────────────────────┘
```

---

## ৭. কম্পোনেন্ট স্পেসিফিকেশন

| কম্পোনেন্ট | স্পেসিফিকেশন |
|---|---|
| ড্রপডাউন/ফিল্ড | উচ্চতা 54 px, Black মোডে `#1C1C1E` ফিল্ড + `#6E6E73` বর্ডার, White মোডে সাদা ফিল্ড + `#767676` বর্ডার; ডানে `▼` চিহ্ন; লম্বা নাম ellipsis দিয়ে কাটা যাবে |
| SELECT split-button | Boot selection ফিল্ডের ডান অংশ split — মূল অংশ ISO বাছে, ▼ অংশ মেনু খোলে: `Download ISO → Step 3`, `Verify checksum → Step 5`; `aria-label="More image options"`, `title="Download / checksum"` (KB-UI-09, Figma-তে FIXED) |
| চেকবক্স | চেক করা অবস্থায় সবুজ `#0B6E2F` বাক্স + সাদা ✓; ডিফল্ট: Quick format ☑, extended label ☑, bad blocks ☐ (Rufus-এর সঙ্গে মিল — KB-UI-04: final ছবিতে bad blocks ☑ থাকা ভুল) |
| টগল (expander) | `Show advanced drive properties` / `Hide advanced format options` — `^`/`⌄` চিহ্নসহ এক লাইনের টেক্সট বোতাম; প্রতিটি একবারই থাকবে |
| START বোতাম | 60 px উচ্চতা, `#0B6E2F` flat, সাদা মোটা লেখা `START`, কনট্রাস্ট 6.39:1; লেখা যাচাই চলাকালীন (Verifying…) বা ভুল-ডিস্কে disabled |
| CANCEL বোতাম | 60 px উচ্চতা, নিরপেক্ষ/ধূসর, START-এর ডানে; লেখার সময় CANCEL = লেখা থামানো |
| প্রগ্রেস বার | 46 px উচ্চতা, radius 3 px, আয়তাকার; ভরা অংশ `#0B6E2F` flat (gradient নয়), খালি অংশ ফিল্ড-রঙ; ভেতরে সাদা লেখা |
| ছোট আইকন (৪টি) | বর্ডারসহ বর্গাকার বোতাম: গ্লোব · `i` · গিয়ার (Settings) · ☰ (লগ/মেনু); সব থিমে একই সেট, একই ক্রম |
| ফোকাস indicator | `#005FCC` (White) / `#4DA3FF` (Black), কনট্রাস্ট ≥ 5.9:1; Tab-এ প্রতিটা কন্ট্রোলে দৃশ্যমান ফোকাস থাকবে (কিবোর্ড/স্ক্রিন-রিডার পরীক্ষা এখনো NOT TESTED — Phase 68-এ যাচাই) |
| ডায়ালগ (সাধারণ) | কালো-থিম মোডাল, পেছনের মূল উইন্ডো dim করা; OK/Cancel + ✕ + Esc-এ বন্ধ; OK = প্রয়োগ, Cancel = আগের অবস্থায় ফেরত, কিছু লেখা হয় না |

---

## ৮. মূল ফ্লো (User Flow — সব স্ক্রিনে একই)

```
ISO বাছা → SHA-256 স্বয়ংক্রিয় যাচাই (START disabled)
        → PASS হলে START enabled
        → START চাপা → WARNING ডায়ালগ (Step 8)
        → OK → Windows ISO হলে WUE ডায়ালগ (Step 4)
        → লেখা: Format → ISO extract/copy → Bootloader
        → Verify-after-write → Done → CLOSE → READY
Cancel: WARNING-এ Cancel/✕/Esc → মূল উইন্ডো, কিছু লেখা হয়নি
        লেখার সময় CANCEL → লেখা থামে, ডিস্ক "incomplete" হিসেবে চিহ্নিত
```

---

## ৯. Status State Machine (KB-UI-12)

এক সময়ে **একটাই** status। পরস্পরবিরোধী লেখা (`Ready — 86% complete, writing…`) কখনো নয়।

| State | প্রগ্রেস বারে লেখা | স্ট্যাটাস বারে লেখা | START |
|---|---|---|---|
| `READY` | `READY` | `1 device found • 00:00:00` | enabled (ISO verify PASS-এর পর) |
| `Verifying SHA-256` | `Verifying… %` | `Verifying SHA-256…` | **disabled** |
| `Writing …%` | `Copying ISO files: 86.0%` | `F:\sources\install.wim (4.4 GB) • 86.0% • 42 MB/s • 00:00:46 remaining` | CANCEL দেখায় |
| `Verifying` (লেখার পর) | `Verifying… %` | `Verifying written data…` | disabled |
| `Done / READY` | `READY` | `Done • …` → READY | enabled |

প্রগ্রেস লাইনে সবসময়: **%, MB/s, বাকি সময়, বর্তমান ফাইলের নাম** — চারটিই (FR-17)।

---

## ১০. High-Fidelity Spec — ৮টি Figma স্ক্রিন + Settings

Figma স্পেসে ৮টি Step আছে (Step 1–8)। নিচে প্রতিটির অনুমোদিত বিবরণ — Figma-র Step বিবরণ, PRD-র FR ও অডিট থেকে একত্র করা।

### ১০.১ Step 1 — Windows 11 মূল স্ক্রিন (Main)

- **অবস্থা:** READY — Device, Boot selection ISO, Image option, Partition scheme GPT, Target system UEFI (non-CSM), Format Options — সব §২-এর ক্রমে।
- **মান (উদাহরণ, ছবি অনুযায়ী):** Device `CCCOMA_X64FRE_EN-GB_DV9 (F:) [8 GB]`; Boot selection `Win11_22H2_EnglishInternational_x64.iso` (সবুজ ✓ ব্যাজ); Image option `Standard Windows installation`; Partition scheme `GPT`; Target system `UEFI (non-CSM)`; Volume label `WINDOWS11_23H2`; File system `NTFS`; Cluster size `4096 bytes (Default)`; Quick format ☑, extended label ☑, bad blocks ☐ + `Bad blocks: 1 pass`।
- **প্রগ্রেস:** লেখার সময় `Copying ISO files: 86.0%` + স্ট্যাটাস বারে `F:\sources\install.wim (4.4 GB) • 86.0% • 42 MB/s • 00:00:46 remaining` (final ছবি); নিষ্ক্রিয় অবস্থায় প্রগ্রেস বারে `READY` + স্ট্যাটাস বারে `1 device found • 00:00:00` (dark/white ছবি)।
- **ফ্লো:** ISO SHA-256 স্বয়ংক্রিয় যাচাই → START → WARNING (Step 8) → লেখা → verify → READY। WARNING-এ Cancel করলে এখানে ফেরত, কিছু লেখা হয়নি।
- **থিম:** একই লেআউট — Black মোডে `#0A0A0A` ব্যাকগ্রাউন্ড + সাদা কাক, White মোডে `#FFFFFF` ব্যাকগ্রাউন্ড + কালো কাক; START/progress দুই থিমেই `#0B6E2F`।

### ১০.২ Step 2 — Ubuntu 22.04 স্ক্রিন

- **মূল স্ক্রিনের সঙ্গে একই লেআউট**, শুধু Linux ISO-র জন্য অতিরিক্ত কন্ট্রোল যোগ হয়:
  - **Persistent partition size slider** — 4 GB (slider, সংখ্যা ও GB/MB ইউনিট একসাথে sync থাকে)।
  - Partition scheme **MBR + BIOS অথবা UEFI**, File system **FAT32**।
  - অতিরিক্ত অপশন: `List USB Hard Drives`, `Add fixes for old BIOSes`, `Use Rufus MBR with BIOS ID 0x80 (Default)`।
- **অবস্থা:** READY-তে অপেক্ষা করে। START-এর ফ্লো Step 1-এর মতোই: SHA-256 যাচাই → START → WARNING → লেখা → verify → Done।
- **নোট:** Persistent partition v1.0-র non-goal (NG-05) — এই স্ক্রিন Figma-তে আছে, কিন্তু v1.0 বিল্ডে persistence থাকবে না; স্ক্রিনটি ডিজাইন রেফারেন্স হিসেবে সংরক্ষিত।

### ১০.৩ Step 3 — Download ISO ডায়ালগ

- **উদ্দেশ্য:** ডিস্কে ISO না থাকলে এখান থেকে বাছা যায়।
- **কন্ট্রোল (৫টি ড্রপডাউন):** Version, Release, Edition, Language, Architecture — তারপর **Download** বোতাম।
- **প্রগ্রেস:** ডাউনলোড চলাকালীন MB/s ও বাকি সময় দেখায়; শেষে `Download complete: 100%` → **`Use this ISO`** চাপলে ISO মূল উইন্ডোতে (Step 1) বসে।
- **অন্যান্য:** `Download using a browser` লিঙ্ক; **Back** বা ✕ চাপলে মূল উইন্ডোতে ফেরত; ডাউনলোড চলাকালীন Back চাপলে ডাউনলোড cancel হয়; Download cancel করলে কোনো ISO save হয় না (`Download cancelled — no ISO was saved`)।
- **নোট:** ISO download v1.0-র non-goal (NG-01) — ডায়ালগটি Figma-তে অনুমোদিত রেফারেন্স; v1.0-তে ডাউনলোড পথ পরে যোগ হবে।

### ১০.৪ Step 4 — Windows User Experience (WUE) ডায়ালগ

- **কখন খোলে:** Windows 11 ISO-তে START চাপার পর, লেখা শুরুর আগে (WARNING-এর পর)।
- **৬টি চেকবক্স (FR-22–FR-30) — সব opt-in, warned:**
  1. Remove requirement for 4GB+ RAM, Secure Boot and TPM 2.0 (LabConfig: `BypassTPMCheck`, `BypassSecureBootCheck`, `BypassRAMCheck` = 1)
  2. Remove requirement for an online Microsoft account
  3. Create a local account with username
  4. Set regional options to the same values as this user's
  5. Disable data collection (privacy questions skip)
  6. Disable BitLocker automatic device encryption
- **সতর্কতা (ডায়ালগেই লেখা থাকবে):** Bypass মানে Microsoft-এর "unsupported" install — update-এর নিশ্চয়তা নেই; CPU-র POPCNT/SSE4.2 শর্ত (Windows 11 24H2+) bypass করা যায় না — Rufus-ও পারে না (FR-29)।
- **বোতাম:** **OK** = অপশন প্রয়োগ করে ডায়ালগ বন্ধ; **Cancel** = আগের অপশন ফিরিয়ে ডায়ালগ বন্ধ। দুই ক্ষেত্রেই মূল উইন্ডোর ফ্লোতে ফেরত।

### ১০.৫ Step 5 — Checksum ডায়ালগ (Debian)

- **উদ্দেশ্য:** ISO-তে বিশ্বাস করার আগে হাতে hash মেলানো।
- **ক্ষেত্র (৩টি, প্রতিটির পাশে Copy বোতাম):** MD5, SHA1, SHA256। (FR-08 অনুযায়ী পূর্ণ checksum ডায়ালগে MD5, SHA-1, SHA-256, SHA-512 — চারটিই থাকবে; Figma Step 5-এ তিনটি দেখানো আছে, চতুর্থটি একই সারির ধাঁচে যোগ হবে — নতুন ডিজাইন নয়, FR-08-এর বাস্তবায়ন।)
- **বার্তা:** `Checksum copied — compare it with the publisher's value before you trust the image.`
- **বোতাম:** **OK** (বা ✕) চাপলে ডায়ালগ বন্ধ হয়ে পেছনে Status READY দেখা যায়; তারপর START → WARNING → লেখা → verify → Done।
- **নোট:** Step 7-এর স্বয়ংক্রিয় SHA-256 যাচাইয়ের সঙ্গে এটি আলাদা — এটি হাতে মেলানোর ডায়ালগ (KB-UI-06 আংশিক প্রশমন)।

### ১০.৬ Step 6 — Wrong-Disk Warning (ভুল-ডিস্ক সতর্কতা)

- **কখন দেখায়:** বাছা ডিভাইস system disk বা internal disk বলে মনে হলে — START **ব্লক** থাকে।
- **চেহারা:** লাল danger প্যানেল (`--kb-danger #C81E1E`, সাদা লেখা 5.74:1) — ডিভাইসের **নাম ও size**-সহ, যেমন `BLOCKED — SYSTEM DISK`।
- **বোতাম:**
  - **`Do not write`** — কিছু না লিখে সব আগের মতো থাকে।
  - **`Choose another device`** — removable USB ড্রাইভে বদলে START unblock হয়।
- **আচরণ:** Device তালিকায় system disk আবার বাছলে সতর্কতা ফিরে আসে। System disk কখনো তালিকায় আসবে না (FR-03 blocklist) — এই প্যানেল দ্বিতীয় স্তরের সুরক্ষা।
- **নোট:** এটি Figma Step 6 হিসেবে আছে; PRD §৪-এর wrong-disk flow-এর সঙ্গে মিলে যায়।

### ১০.৭ Step 7 — ISO Verify · SHA-256 (স্বয়ংক্রিয় যাচাই)

- **কখন খোলে/চলে:** START enabled হওয়ার আগে, ISO বাছলেই স্বয়ংক্রিয়ভাবে।
- **দেখায়:** ফাইলের নাম, expected SHA-256, computed SHA-256, প্রগ্রেস বার।
- **অবস্থা:**
  - শুরুতে `Verifying…` — **START disabled** (`SHA-256… 0%` থেকে শুরু)।
  - শেষে PASS: **`SHA-256 verified ✓`** — START enabled হয়।
  - FAIL হলে: লাল বার্তা + START disabled থাকে, আবার যাচাই করার option।
- **`Verify again` বোতাম:** চাপলে যাচাই আবার চলে — শেষ না হওয়া পর্যন্ত START disabled থাকে।
- **ফ্লো:** PASS → START → WARNING (Step 8) → লেখা → verify-after-write → Done।

### ১০.৮ Step 8 — Warning ডায়ালগ (START নিশ্চিতকরণ)

- **কখন খোলে:** START চাপলে — মূল উইন্ডো dim হয়ে এই মোডাল আসে।
- **চেহারা:** হলুদ warning ত্রিভুজ (`#FFC400`) + বড় সতর্কতা লেখা:
  > `WARNING: ALL DATA ON DEVICE 'technical junaid USB (E:) [64 GB]' WILL BE DESTROYED.`
  ডিভাইসের নাম, size (ও serial — FR-04 অনুযায়ী WARNING-এ নাম + size + serial তিনটাই) দেখানো হবে।
- **বোতাম:** **OK** = লেখা শুরু (MB/s, বাকি সময়, ফাইল কপির বিবরণসহ) → verify-after-write → Done; **Cancel** (বা ✕ / Esc) = মূল উইন্ডোতে ফেরত, **কিছু লেখা হয়নি**।
- **টাইটেল বার:** `KalaBoot` (Rufus নয়)।
- **নোট:** Step 1, 2, 5 ও 7 থেকে এই ডায়ালগ খোলা যায় — সব জায়গায় একই ডায়ালগ।

### ১০.৯ Settings (গিয়ার আইকন থেকে)

- **খোলার পথ:** মূল উইন্ডোর ৪ আইকনের গিয়ার (⚙) — Figma-তে আলাদা Step ফ্রেম নেই; স্পেসিফিকেশন PRD FR-39 ও Figma-র settings নোট থেকে নেওয়া।
- **অপশন:**
  - **Theme:** ডিফল্ট **System** (system dark → Black, system light → White); override: **Black** / **White** — বদলালে ৮টি স্ক্রিন একসাথে বদলায়; পছন্দ restart-এর পর মনে থাকে।
  - **ভাষা:** বাংলা / ইংরেজি (FR-40)।
  - **Check for updates:** on (ডিফল্ট on — Figma নোট অনুযায়ী)।
  - **Telemetry:** opt-in মাত্র, **ডিফল্ট OFF**, কোনো ব্যক্তিগত তথ্য নয় (NFR-11)।
- **চেহারা:** মূল উইন্ডোর একই থিম/টোকেন/ফন্ট; Settings-এর নিজের কোনো আলাদা ডিজাইন ভাষা নেই।

---

## ১১. Clickable Prototype নোট (Figma প্রোটোটাইপ)

Figma স্পেস "KalaBoot Figma UI" — ৮টি স্ক্রিন, প্রতিটির নিচে Previous / Next।

| বিষয় | আচরণ |
|---|---|
| স্ক্রিন ক্রম | 1 Windows 11 → 2 Ubuntu → 3 Download ISO → 4 Windows options → 5 Checksum → 6 Wrong-disk warning → 7 ISO verify → 8 Warning dialog → তারপর লেখা → verify-after-write → Done |
| থিম টগল | উপরে System / Black / White — **৮টি স্ক্রিন একসাথে বদলায়**; ডিফল্ট System |
| ফ্লো (Flow প্যানেল) | 1 · Verify ISO (SHA-256 automatically) → 2 · Idle (Status READY) → 3 · START (WARNING dialog) → 4 · OK (Writing · MB/s · ETA) → 5 · 100% (Verify-after-write) → 6 · Done (Done · CLOSE → READY); Cancel: Warning → READY |
| Step 1-এ ক্লিক | Device/Boot selection বদলানো যায়; SELECT-এর ▼ মেনু: Download ISO (→ Step 3), Verify checksum (→ Step 5); START → Step 8 (WARNING) |
| Step 3-এ ক্লিক | ৫টি ড্রপডাউন → Download → প্রগ্রেস → `Use this ISO` → Step 1-এ ফেরত; Back/✕ → Step 1 |
| Step 4-এ ক্লিক | ৬টি চেকবক্স বদলানো যায়; OK = প্রয়োগ, Cancel = আগের অপশন ফেরত |
| Step 5-এ ক্লিক | প্রতিটি hash-এর Copy → `Checksum copied` বার্তা; OK/✕ → Step 1 (READY) |
| Step 6-এ ক্লিক | `Do not write` = কিছু হয় না; `Choose another device` = USB-তে বদল, START unblock; system disk আবার বাছলে সতর্কতা ফেরে |
| Step 7-এ ক্লিক | `Verify again` = যাচাই আবার চলে, START disabled থাকে যতক্ষণ না PASS |
| Step 8-এ ক্লিক | OK = লেখা শুরু; Cancel/✕/Esc = Step 1, কিছু লেখা হয়নি |
| Inspect | যেকোনো অংশে ক্লিক করে inspect করা যায় (Element/Size প্যানেল); টোকেন Export (.css) ও Copy spec summary আছে |
| **সীমা (অডিট অনুযায়ী)** | প্রোটোটাইপের ইন্টার‌্যাকশন দাবি নিজে লাইভ প্রোব করে যাচাই করা যায়নি (লাইভ ব্রাউজার টুল নেই) — UNVERIFIED; নেটিভ অ্যাপে পুনঃযাচাই বাকি। প্রোটোটাইপ আসল অ্যাপ নয়। |

---

## ১২. জানা অমিল ও খোলা Issue (সৎ রেকর্ড — বিল্ডের নির্দেশ)

অডিট (2026-12-24, KB-UI-01–23) অনুযায়ী নিচের অমিলগুলো আছে। **এগুলো রিডিজাইন নয় — বিল্ডে টোকেন ও Figma সোর্স অনুসরণ করলেই এগুলো ঠিক হবে।**

| ID | বিষয় | অবস্থা | বিল্ডের নির্দেশ |
|---|---|---|---|
| KB-UI-01 | "Show advanced drive properties" ছবিতে দুইবার | Figma-তে ঠিক, ছবিতে আছে | একবারই রাখতে হবে |
| KB-UI-02 | "Hide advanced format options" ভুল জায়গায়; "1 pass" লেবেল ছাড়া | Figma-তে ঠিক, ছবিতে আছে | §২-এর ক্রম অনুসরণ করতে হবে |
| KB-UI-03 | প্রগ্রেস বারে সাদা লেখার কনট্রাস্ট ফেল (`#00BD23`, 2.53:1) | খোলা | প্রগ্রেসে `#0B6E2F` (6.39:1) ব্যবহার করতে হবে |
| KB-UI-04 | Bad blocks চেকবক্সের অবস্থা Rufus-এর সঙ্গে অমিল (final ছবিতে ☑, Rufus-এ ☐) | খোলা | ডিফল্ট ☐ (off) রাখতে হবে |
| KB-UI-05 | Semantic রঙের সংজ্ঞা নেই (Error/Warning/Info) | **এই স্পেসে ঠিক হয়েছে** — §৩.৩-এ সব টোকেন নথিভুক্ত | §৩.৩ অনুসরণ করতে হবে |
| KB-UI-06 | ভুল-ডিস্ক সতর্কতা ও ISO যাচাইয়ের স্ক্রিন নেই | **Figma-তে ঠিক হয়েছে** — Step 6 ও Step 7 যোগ হয়েছে | §১০.৬, §১০.৭ অনুসরণ করতে হবে |
| KB-UI-07 | ফোন-প্রস্থে ISO নাম কাটা; stepper scroll | আংশিক ঠিক (stepper wrap ঠিক, ellipsis CSS আছে) | Ellipsis রাখতে হবে; 390 px-এ দৃশ্যমান যাচাই বাকি |
| KB-UI-08 | Tonal scale / OKLCH প্যালেট নেই | **এই স্পেসে ঠিক হয়েছে** — §৩.৪-এ 11-ধাপ স্কেল নথিভুক্ত | শুধু `--kb-green-600` START/progress-এ |
| KB-UI-09 | SELECT তিরের কাজ ব্যাখ্যা নেই | **Figma-তে FIXED** — split-button + মেনু + aria-label/title | §৭ অনুসরণ করতে হবে |
| KB-UI-10 | Final ছবির START-এ সাদা লেখার কনট্রাস্ট ফেল (`#239654`, 3.78:1) | খোলা (ছবিতে) | START-এ `#0B6E2F` (6.39:1) ব্যবহার করতে হবে |
| KB-UI-11 | তিনটি ছবি তিনটি আলাদা ডিজাইন (dark/white ছবি final-এর থিম নয়) | খোলা (পুরনো ছবিতে) | **একটিমাত্র লেআউট থেকে দুই থিম** বানাতে হবে; ছবিগুলো থিম রেফারেন্স হিসেবে নয়, লেআউট রেফারেন্স হিসেবে দেখতে হবে |
| KB-UI-12 | পরস্পরবিরোধী স্ট্যাটাস লেখা (Ready + writing একসাথে) | খোলা (পুরনো ছবিতে) | §৯-এর state machine অনুসরণ করতে হবে |
| KB-UI-13 | White মোডের START ফেল (3.97:1) + ফুটারের ভুল AA দাবি | খোলা (পুরনো ছবিতে) | START `#0B6E2F`; AA দাবি শুধু সব জোড়া পাস করলে |
| KB-UI-14 | ভার্সন অসামঞ্জস্য (v2.1.0 / 4.1 / নেই) | **এই স্পেসে ঠিক হয়েছে** — সবখানে `v1.0.0` | একটিমাত্র উৎস থেকে ভার্সন |
| KB-UI-15 | লেবেলের অসামঞ্জস্য (হাইফেন, কোলন, বড়/ছোট হাতের) | খোলা (পুরনো ছবিতে) | §২-এর সঠিক বানান অনুসরণ করতে হবে |
| KB-UI-16 | Final ছবিতে প্রগ্রেস বারের প্রান্ত থেকে রেখা বেরিয়ে গেছে | খোলা (ছবিতে) | বার নিজের সীমানার ভেতরে রাখতে হবে |
| KB-UI-17 | Volume label ফিল্ডে বিভ্রান্তিকর `▼` তির | খোলা (ছবিতে) | টেক্সট ফিল্ডে তির থাকবে না |
| KB-UI-18 | Dark ছবিতে মূল ফিল্ড/বোতাম অনুপস্থিত | খোলা (পুরনো ছবিতে) | সব থিমে একই ফিল্ড/বোতাম |
| KB-UI-19 | White মোডে বোতামের ক্রম উল্টো | খোলা (পুরনো ছবিতে) | সব থিমে START বামে, CANCEL ডানে |
| KB-UI-20 | কনট্রাস্ট গেট অমীমাংসিত (WCAG বনাম APCA) | **এই স্পেসে ঠিক হয়েছে** — Gate WCAG 2.2, APCA সম্পূরক (§৪) | §৪ অনুসরণ করতে হবে |
| KB-UI-21 | Figma `space.json`-এ "five screens" লেখা (stale) | খোলা (metadata) | ৮টি স্ক্রিন লিখে হালনাগাদ করতে হবে |
| KB-UI-22 | `kalaboot-final-ui-approved.webp` এক্সটেনশন `.webp` হলেও ভেতরে PNG | খোলা (ফাইল) | আসল WebP-তে রূপান্তর বা `.png` নামে রাখতে হবে |
| KB-UI-23 | Dark ছবির সবুজ টোকেনের সঙ্গে মেলে না (`#2FFF7C`/`#31FF7C`) | খোলা (ছবিতে) | সব থিমে `#0B6E2F`, flat |

**মূল কথা:** অনুমোদিত ছবিগুলোতে পিক্সেল-স্তরে যে রঙ পাওয়া গেছে, তা টোকেন নয়। **বিল্ডের চূড়ান্ত উৎস: এই নথির টোকেন (§৩) + Figma সোর্স।** ছবি তিনটি লেআউট ও অনুমোদনের প্রমাণ; রঙের প্রমাণ নয়।

---

## ১৩. G29 Design Approval Record (ডিজাইন অনুমোদনের রেকর্ড)

| বিষয় | বিবরণ |
|---|---|
| Gate | **G29 — Design Approval (Phases 20–29)** |
| অনুমোদনের তারিখ | **2026-12-24** |
| অনুমোদনকারী | **ব্যবহারকারী (Jubayer)** |
| যা অনুমোদিত হয়েছে | কালো থিম, সাদা কাক লোগো, লম্বা উইন্ডো, `KalaBoot — Bootable USB Creator` হেডার, GPT / UEFI (non-CSM), NTFS, `WINDOWS11_23H2` লেবেল, সবুজ START বোতাম, 86% প্রগ্রেস + MB/s + ফাইল কপির বিবরণ; Rufus লেআউট same-to-same; Black মোড + White Mode; থিম ডিফল্ট system-based; সবুজ `#0B6E2F` (সাদা লেখায় 6.39:1, WCAG AA পাস); Figma-র ৮টি স্ক্রিন (Step 1–8) |
| অনুমোদনের প্রমাণ | `docs/ui/kalaboot-final-ui-approved.webp` (ব্যবহারকারী বলেছেন "eta save kor" — সংরক্ষিত final UI রেফারেন্স), `kalaboot-dark-mode.webp`, `kalaboot-white-mode.webp`, Figma স্পেস "KalaBoot Figma UI" (৮ স্ক্রিন), PRD §৯ UI Reference |
| নিয়ম | **Figma UI 100% same-to-same — কোনো বিচ্যুতি নয়, কোনো রিডিজাইন নয়।** GUI কোড এই স্পেসিফিকেশন অনুযায়ী বানানো যাবে। |
| জানা শর্ত | §১২-এর খোলা issue-গুলো (বিশেষ করে KB-UI-03/10/11/13/23 — ছবির সবুজ বনাম টোকেন) বিল্ডে টোকেন অনুসরণ করে ঠিক করতে হবে; ছবি পুনঃতৈরি করে টোকেনের সঙ্গে মেলাতে হবে, তারপর আবার অডিট করতে হবে। |
| পরের ধাপ | GUI বিল্ড (Phase 32 spike-এর GUI framework সিদ্ধান্তের পর) — এই স্পেসিফিকেশনই বিল্ডের ভিত্তি। নেটিভ অ্যাপে রানটাইম যাচাই বাকি (অডিটে BLOCKED ছিল — `crates/` খালি, কোনো `Cargo.toml` নেই)। |

---

## ১৪. বিল্ড চেকলিস্ট (G29 গ্রহণের শর্ত — সংক্ষেপ)

- [ ] মূল উইন্ডো §২-এর ক্রমে, 700 px ফ্রেম, 38 px padding, 34 px section gap, 54 px ফিল্ড, 60 px START, 46 px আয়তাকার প্রগ্রেস (radius 3 px)
- [ ] সব রঙ §৩-এর টোকেন থেকে — START/progress-এ শুধু `#0B6E2F`; নিষিদ্ধ সবুজ (§৩.৫) কোথাও নেই
- [ ] §৪-এর সব কনট্রাস্ট জোড়া WCAG 2.2 পাস (normal ≥ 4.5:1, large ≥ 3:1, component/focus ≥ 3:1)
- [ ] ৮টি স্ক্রিন (§১০.১–১০.৮) + Settings (§১০.৯) — Figma same-to-same
- [ ] Status state machine (§৯) — এক সময়ে একটাই status
- [ ] থিম: System ডিফল্ট, Black/White override, ৮ স্ক্রিন একসাথে বদলায়; লেআউট থিমে বদলায় না
- [ ] ভার্সন সবখানে `v1.0.0`; লেবেলের বানান §২ অনুযায়ী
- [ ] ভুল-ডিস্কে START ব্লক + লাল প্যানেল; SHA-256 PASS ছাড়া START disabled
- [ ] GPL attribution: About ডায়ালগ ও repo-তে Rufus-এর মূল লেখক (Pete Batard / Akeo Consulting) ও GPLv3-এর কৃতিত্ব (PRD §০.২, NFR-14)

---

## তথ্যসূত্র

- `docs/ui/design-tokens.md` — KB-UI-05 / KB-UI-08 / KB-UI-20
- `docs/phase-10-prd-draft.md` §৯, FR-35–FR-40, §০.২ (GPLv3 1:1 port)
- `docs/ui-ux-audit-report-2026-12-24.md` — KB-UI-01–23
- `docs/ui/kalaboot-final-ui-approved.webp`, `docs/ui/kalaboot-dark-mode.webp`, `docs/ui/kalaboot-white-mode.webp`
- Figma স্পেস "KalaBoot Figma UI" — `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` (৮ স্ক্রিন, Step 1–8)
