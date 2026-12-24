# KalaBoot — Phase 9: Go/No-Go Decision (চূড়ান্ত সিদ্ধান্ত)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 9 সম্পূর্ণ — gate approval ছাড়াই চলেছে (G9)
**আগের ধাপ:** Phase 0–8 শেষ — Phase 0 (Idea), Phase 1 (User Research), Phase 2 (Competitor Research), Phase 3 (PRD), Phase 4 (Planning and Budget, বাজেট ০), Phase 5 (Competitor Research, ১১টি প্রতিযোগী), Phase 6 (Market Research), Phase 7 (Pricing Research, free forever), Phase 8 (Success Metrics, ১৮টি metric)
**বাজেট সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): সব free-তে, ০ বাজেট।**
**লাইসেন্স সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): Rufus source code-এর 1:1 port Rust-এ, GPLv3-এর অধীনে open source হিসেবে প্রকাশ।** এই সিদ্ধান্ত আগের clean-room নিয়মকে বদলে দিয়েছে — Phase 10 PRD Draft-এর §০.২ clean-room নিয়ম আর প্রযোজ্য নয়; Phase 11 (PRD Review)-এ PRD হালনাগাদ করতে হবে।

> **এই সিদ্ধান্ত কী:** Phase 0-তে GO সিদ্ধান্ত ইতিমধ্যে হয়েছিল, Phase 5 ও Phase 6-এ GO বহাল ছিল। এই প্রতিবেদন সেই সিদ্ধান্তকে **লিখিতভাবে নিশ্চিত** করে — সব গবেষণা (Phase 0–8) এক জায়গায় মিলিয়ে, শর্ত ও খোলা ঝুঁকিসহ। এটা চূড়ান্ত সিদ্ধান্ত নয় যে আর কোনোদিন বদলাবে না — প্রতিটা spike-এর শেষে (বিশেষ করে Phase 31 NTFS spike) আবার Go/No-Go যাচাই হবে (Phase 4, R12)।

---

## ১. সিদ্ধান্ত — প্রথমে উত্তর

# ✅ GO — শর্তসহ (GO with conditions)

KalaBoot বানানো হবে। Windows-এ প্রথমে (v1.0), macOS/Linux পরে। Rust-only, native GUI, GPLv3 1:1 port of Rufus, free forever, বাজেট ০ টাকা।

**শর্ত ৩টি (নিচে §৪-এ বিস্তারিত):**
1. **NTFS spike (Phase 31) পাস করতে হবে** — সমাধান না মিললে scope বদলাতে হবে, প্রজেক্ট থামবে না।
2. **Signing ছাড়াই release-এর পরিকল্পনা মেনে নিতে হবে** — SmartScreen সতর্কতা থাকবে; paid cert কেনা হবে না ব্যবহারকারীর অনুমোদন ছাড়া।
3. **নাম/trademark যাচাই প্রকাশের আগে (Phase 83-এর আগে) করতে হবে** — KalaBoot নাম, "Rufus" orchestrator codename-এর public ব্যবহার নয়।

**যা এই সিদ্ধান্ত নয়:** এটা v1.0 release-এর অনুমোদন নয় (সেটা G82, ব্যবহারকারীর অনুমোদন লাগবে)। এটা শুধু "বানানো শুরু করা যায়" — design, spike, code-এর পথ খোলা।

---

## ২. সব গবেষণা এক জায়গায় — প্রমাণের সারাংশ

### ২.১ Phase 0–3: সমস্যা, ব্যবহারকারী, PRD

| Phase | যা পাওয়া গেছে | সিদ্ধান্তে এর ভূমিকা |
|---|---|---|
| Phase 0 — Idea | সমস্যা ৩টি: ভুল partition scheme, যাচাই না করা ISO, ভুল ডিস্কে লেখা; **GO সিদ্ধান্ত** | ভিত্তি — সমস্যাগুলো বাস্তব, সমাধানযোগ্য |
| Phase 1 — User Research | ৩ persona (রহিম, সুমন, তানভীর) + শিক্ষা/NGO segment | ব্যবহারকারী আছে, চাহিদা স্পষ্ট — ৩-ক্লিক, নিরাপত্তা, বাংলা UI |
| Phase 2 — Competitor Research (প্রথম) | Rufus/Ventoy/Etcher-এর ফাঁক | কেউই পুরো প্রতিশ্রুতি দেয় না — জায়গা আছে |
| Phase 3 — PRD | PRD-র প্রথম সংস্করণ | পণ্যের সংজ্ঞা ঠিক হয়েছে |

### ২.২ Phase 4: Planning ও Budget

- **Timeline:** ~২৯০ agent-কর্মদিবস (~১৪ মাস ক্রমান্বয়ে, ~৮–১০ মাস সমান্তরালে) — অনুমান, প্রতিশ্রুতি নয়।
- **বাজেট: ০ টাকা** — সব free বিকল্পে; paid লাগলে ধাপ থামিয়ে জানাতে হবে।
- **Milestone ৬টি:** M1 PRD (G15), M2 Design (G29), M3 Core (G49), M4 Windows GUI (G59), M5 v1.0 (G82), M6 তিন platform (G89)।
- **Risk register R1–R12** — সবচেয়ে বড়: NTFS (R1), signing (R3), orchestrator-এর নাম (R4), ভুল-ডিস্ক (R7, CRITICAL)।

### ২.৩ Phase 5: Competitor Research (১১টি প্রতিযোগী)

- **সবচেয়ে শক্ত প্রতিযোগী Rufus 4.16** — ১.৯ MB, দ্রুত, free, GPLv3, Windows-only, জটিল UI।
- **কেউই একসাথে দেয় না:** ছোট + হালকা + সহজ (৩-ক্লিক) + auto GPT/MBR + ISO verify + ভুল-ডিস্ক ব্লক + cross-platform + আধুনিক UI।
- **থেমে যাওয়া টুলের জায়গা খালি:** UNetbootin (2021 থেকে থেমে), Win32 Disk Imager (2017 থেকে থেমে) — এদের ব্যবহারকারী maintained বিকল্প খুঁজছে।
- **সিদ্ধান্ত: GO বহাল।**

### ২.৪ Phase 6: Market Research

- **বাজার বাড়ছে:** Bootable media creation software USD 1.42 বিলিয়ন (2024) → USD 2.89 বিলিয়ন (2033-এর অনুমান), CAGR ৮.৩% — **তবে সতর্কতা:** এই সংখ্যা paid রিপোর্টের সারাংশ থেকে, পদ্ধতি যাচাই করা যায়নি; আর বাজারটা প্রায় পুরোটাই free টুলের — টাকার অঙ্ককে "KalaBoot-এর বাজার" বলে ধরা ভুল হবে।
- **আসল চালক:** Windows 11-এর ১০০ কোটি ব্যবহারকারী + Windows 10 support শেষ (14 Oct 2025) + Linux desktop বাড়ছে (৬.১২%, Nov 2026)।
- **চাহিদার প্রমাণ:** Rufus ১০০ মিলিয়ন+ download, Ventoy ৮২,২৫৬ GitHub star, Etcher ৩৪,৯৭০ star।
- **বাংলাদেশ বিশেষ সুযোগ:** বাংলা UI, হালকা আকার, পুরনো PC — কিন্তু কম্পিউটার ব্যবহারকারী মাত্র ১১.৮% — প্রধান বাজার নয়, বিশেষ সুযোগ।
- **সিদ্ধান্ত: GO বহাল।**

### ২.৫ Phase 7: Pricing Research

- **প্রতিযোগীরা প্রায় সবাই free** — মূল ৫টি টুল সম্পূর্ণ free; paid শুধু পাশের বিভাগে (PowerISO $39.95 এককালীন, WinToUSB Pro $29.95, AOMEI Pro $49.95/বছর)।
- **KalaBoot free forever** — কোনো paid edition, trial সীমা, paywall, subscription, বিজ্ঞাপন নেই। GPLv3 port হিসেবে এটাই একমাত্র সঙ্গতিপূর্ণ মডেল।
- **খরচ ০ টাকা** — signing (GitHub attestations + self-sign), domain/hosting (GitHub Pages), CI/release (GitHub Actions/Releases) — সব free বিকল্পে।
- **সিদ্ধান্ত: GO বহাল।**

### ২.৬ Phase 8: Success Metrics

- **১৮টি metric** — মূল ৭টি: ৩-ক্লিক, <১০ MB install, <১০০ MB memory, verify ১০০%, ভুল-ডিস্ক ০, WCAG 2.2 (৪.৫:১/৩:১), VM-এ boot ১০০%।
- **G8 pass = লক্ষ্য ঠিক হওয়া** — মাপা ফল Phase 60–69 ও Phase 67-এ।
- **কোনো ছাড় নেই:** ভুল-ডিস্ক ০ (ভাঙলে v1.0 আটকে যাবে), WCAG contrast (একটাও ফেল G68 পাস হতে দেবে না)।

### ২.৭ Phase 10 PRD Draft (আগে করা, এখানে যাচাই করা)

- Phase 10-এর PRD Draft ইতিমধ্যে লেখা হয়েছে — FR-01–FR-40, NFR-01–NFR-14, ১০টি non-goal, acceptance রূপরেখা AC-01–AC-10।
- **কিন্তু দ্রষ্টব্য:** PRD Draft-এ Phase 7/8/9 **pending** বলে লেখা আছে — এখন Phase 7/8/9 শেষ হয়েছে, তাই PRD-র §১৩ (Pricing), §১০-এর লক্ষ্য, আর §১৪-এর Go/No-Go **Phase 11 (PRD Review)-এ হালনাগাদ করতে হবে**।
- **আরও দ্রষ্টব্য:** PRD-র §০.২ clean-room নিয়ম GPLv3 1:1 port সিদ্ধান্তের (2026-12-24) আগের — Phase 11-এ §০.২, §১২, §১৪ (NFR-14) ও §১১-এর OQ-03 হালনাগাদ করতে হবে।

---

## ৩. GO-এর পক্ষে প্রমাণ (৫টি কারণ)

| # | কারণ | প্রমাণ |
|---|---|---|
| 1 | **ফাঁক আছে — কেউই পুরো প্রতিশ্রুতি দেয় না** | Phase 5, §৫.১: Rufus জটিল + Windows-only; Etcher ভারী (৯৮৬ MB); Ventoy-তে MOK ঝামেলা; UNetbootin/Win32 DI থেমে আছে |
| 2 | **চাহিদা প্রমাণিত — কোটি কোটি download** | Phase 6, §২.৩: Rufus ১০০ মিলিয়ন+, Ventoy ১৭ মিলিয়ন+, Win32 DI সপ্তাহে ~৫৩,০০০ download (থেমে থাকা সত্ত্বেও) |
| 3 | **বাজার বাড়ছে, ঢেউ আসছে** | Phase 6, §২.২: Windows 11 ১০০ কোটি ব্যবহারকারী; Windows 10 support শেষ 14 Oct 2025; Linux desktop রেকর্ড ৬.১২% |
| 4 | **খরচ ০ টাকা — হারানোর কিছু নেই** | Phase 4, §৪ + Phase 7, §৪: সব free বিকল্পে চলে; paid কিছু কেনা হয় না; ব্যর্থ হলেও নগদ ক্ষতি ০ |
| 5 | **সাফল্য মাপা যায়** | Phase 8: ১৮টি metric, লক্ষ্য ও মাপার পদ্ধতিসহ; সাফল্য বা ব্যর্থতা — দুটোই যাচাইযোগ্য |

---

## ৪. GO-এর শর্ত (৩টি) — শর্ত না মানলে GO নয়

| # | শর্ত | বিস্তারিত | যাচাই হবে |
|---|---|---|---|
| C1 | **NTFS spike (Phase 31) পাস করতে হবে** | NTFS লেখার পথ ঠিক করতে হবে — (a) Windows format API / `format.com` / VDS Rust থেকে ডাকা, অথবা (b) Rufus-ধাঁচে NTFS data partition + ছোট FAT32 UEFI:NTFS boot partition। "Native Rust NTFS writer" বলে দাবি করা যাবে না (Rust-এ native NTFS writer নেই)। Spike-এ সমাধান না মিললে **scope বদলাতে হবে** (যেমন: v1.0-তে FAT32 মাত্র + NTFS পরে, অথবা UEFI:NTFS ছাড়া NTFS) — প্রজেক্ট থামবে না, কিন্তু Phase 59 (Format — GPT/MBR ও NTFS) ও Phase 8-এর S7 metric আবার লিখতে হবে | Phase 31-এর শেষে Go/No-Go; Phase 59-এর আগে |
| C2 | **Signing ছাড়াই release-এর পরিকল্পনা মেনে নিতে হবে** | Paid code signing cert কেনা হবে না (সবচেয়ে সস্তা OV $129/বছর থেকে DigiCert EV $1,272/বছর পর্যন্ত — সবই বাজেট ০-র বাইরে)। Self-sign + GitHub Artifact Attestations (free) ব্যবহার হবে; SmartScreen সতর্কতা থাকবে; ডাউনলোড পাতায় পরিষ্কার নির্দেশনা থাকবে। Paid cert শুধু তখনই, যখন ব্যবহারকারী পরে আলাদা করে অনুমোদন দেন (Phase 72-এ gate) | Phase 72 (Signing gate — ব্যবহারকারীর অনুমোদন লাগবে) |
| C3 | **নাম/trademark যাচাই প্রকাশের আগে করতে হবে** | (a) KalaBoot নাম/domain/trademark — `*.kalaboot.org` DNS ফল আছে, "Kala" বাংলা টাইপিং অ্যাপ আছে, Kali Linux-এর সঙ্গে উচ্চারণে মিল — প্রকাশের আগে (Phase 83-এর আগে) free search (USPTO/WIPO) দিয়ে আবার যাচাই। (b) Orchestrator-এর নাম public-এ "Rufus" নয় — public artefact-এ `kala-orchestrator` ধরনের নাম; "Rufus" শুধু private codename। (c) KalaBoot-এর public artefact-এ Rufus-এর নাম/ট্রেডমার্ক ব্যবহার করা যাবে না — শুধু internal নথিতে reference হিসেবে | Phase 83-এর আগে (Website); Phase 11-এ PRD-র নাম-নিয়ম যাচাই |

---

## ৫. খোলা ঝুঁকি (Open Risks) — GO-র পরেও যা খোলা থাকে

Phase 4-এর risk register (R1–R12) থেকে GO-কে সবচেয়ে বেশি প্রভাবিত করে এমন ঝুঁকিগুলো:

| # | ঝুঁকি | প্রভাব | সম্ভাবনা | মোকাবিলা ও অবস্থা |
|---|---|---|---|---|
| R1 | **NTFS লেখা** — Rust-এ native NTFS writer নেই | HIGH — Windows-এ NTFS ছাড়া বড় ISO লেখা যাবে না | নিশ্চিত | শর্ত C1 — Phase 31 spike; OS format path বনাম UEFI:NTFS split; **এখনো খোলা** |
| R3 | **Signing ছাড়া SmartScreen সতর্কতা** | MEDIUM — ব্যবহারকারী ভয় পেতে পারে | নিশ্চিত | শর্ত C2 — self-sign + GitHub attestations; ডাউনলোড পাতায় নির্দেশনা; **এখনো খোলা** |
| R4 | **Orchestrator-এর নাম "Rufus"** — আসল Rufus USB tool-এর সঙ্গে মিল, trademark/বিভ্রান্তির ঝুঁকি | MEDIUM | মাঝারি | শর্ত C3 — public-এ `kala-orchestrator`; **এখনো খোলা** |
| R5 | **KalaBoot নাম/domain/trademark** | MEDIUM | মাঝারি | শর্ত C3 — Phase 83-এর আগে free search দিয়ে আবার যাচাই; **এখনো খোলা** |
| R6 | **Secure Boot** — 2011 Microsoft cert 2026-এ expire; পুরনো ISO বুট নাও হতে পারে | MEDIUM | মাঝারি | ISO-র নিজের signed bootloader ব্যবহার; পুরনো ISO-তে সতর্কতা; নিজের self-signed bootloader ship করা যাবে না; **এখনো খোলা** |
| R7 | **ভুল disk-এ লেখা** — system disk মুছে যাওয়া | CRITICAL | কম (কিন্তু প্রভাব ভয়াবহ) | একটাই safety module, removable+USB check, system disk blocklist, double-confirm, VM-এ test; **মাপা হবে Phase 43/65/70-এ; লক্ষ্য ০, কোনো ছাড় নেই** |
| R2 | **GUI framework** — WinUI 3 preview, raw Win32 জটিল | MEDIUM | মাঝারি | Phase 32 spike-এ সিদ্ধান্ত; কম ঝুঁকির পথ (raw Win32) প্রথমে; **এখনো খোলা** |
| R8 | **Windows 11 TPM/Secure Boot bypass** — Microsoft "unsupported" বলে | MEDIUM | মাঝারি | শুধু explicit, warned, opt-in হিসেবে; অথবা v1.0-তে না রাখা; সিদ্ধান্ত Phase 14-এ; **এখনো খোলা** |
| R9 | **তিন platform = তিনগুণ UI রক্ষণাবেক্ষণ** | MEDIUM — সময় বাড়বে | নিশ্চিত | Shared Rust core একটাই; Windows প্রথমে, macOS/Linux পরে (Phase 85–89); **পরিকল্পনা ঠিক আছে** |
| R12 | **Timeline পেছানো** — spike-এর ফল খারাপ হলে | MEDIUM | মাঝারি | প্রতিটা spike-এর শেষে Go/No-Go; plan বদলালে timeline আবার হিসাব করে জানানো হবে; **চলমান** |

**NO-GO-এর কারণ যা পাওয়া যায়নি:** কোনো phase-ই এমন কিছু দেখায়নি যা প্রজেক্টকে অসম্ভব করে — কোনো আইনি বাধা নেই (GPLv3 port বৈধ পথ), কোনো বাজারের বাধা নেই (চাহিদা প্রমাণিত), কোনো খরচের বাধা নেই (০ টাকা), কোনো প্রযুক্তিগত অসম্ভব নেই (NTFS-এর পথ spike-এ ঠিক হবে, অসম্ভব বলে প্রমাণিত হয়নি)।

---

## ৬. NO-GO কখন হবে — থামার শর্ত (আগে থেকে ঠিক করা)

GO মানে অন্ধভাবে এগোনো নয়। নিচের কোনোটা ঘটলে থামতে হবে, আর ব্যবহারকারীকে জানাতে হবে:

| # | থামার শর্ত | কখন যাচাই হবে |
|---|---|---|
| N1 | **NTFS spike (Phase 31)-এ কোনো পথই না মিললে আর FAT32 মাত্র দিয়ে Windows 11 ISO লেখা না গেলে** | Phase 31-এর শেষে |
| N2 | **GPLv3 port-এর আইনি পথে বাধা পাওয়া গেলে** (যেমন: Rufus-এর license-এর শর্ত পূরণ করা না গেলে) | Phase 11 (PRD Review)-এ license যাচাই |
| N3 | **KalaBoot নামে trademark-এর গুরুতর সংঘাত পাওয়া গেলে আর নাম বদলানো না গেলে** | Phase 83-এর আগে যাচাই |
| N4 | **ভুল-ডিস্ক safety (M5) কোনোভাবেই অর্জন করা না গেলে** | Phase 43/70-এ |
| N5 | **ব্যবহারকারী নিজে থামতে বললে** | যেকোনো সময় — ব্যবহারকারীর সিদ্ধান্তই চূড়ান্ত |

---

## ৭. পরের ধাপ — GO-র পর কী হবে

| ধাপ | কী হবে | Gate |
|---|---|---|
| Phase 10 (ইতিমধ্যে Draft করা) | PRD Draft — Phase 7/8/9-এর ফল দিয়ে হালনাগাদ করতে হবে (Phase 11-এ) | G10 (Draft সম্পূর্ণ) |
| Phase 11 — PRD Review | এই PRD Draft-এর ভুল, ফাঁক, বিরোধ খোঁজা — বিশেষ করে: (a) §০.২ clean-room → GPLv3 port হালনাগাদ, (b) OQ-03 লাইসেন্স = GPLv3 চূড়ান্ত, (c) §১৩ Pricing = Phase 7, (d) §১০ লক্ষ্য = Phase 8, (e) §১৪ Go/No-Go = এই প্রতিবেদন | G11 |
| Phase 12 — Scope | v1.0-এর পরিধি চূড়ান্ত: Windows মাত্র, এক ISO, এক USB | G12 |
| Phase 13 — Non-Goals | যা করবো না — ISO download, multi-boot, macOS/Linux (v1.0-তে) | G13 |
| Phase 14 — Requirements | Functional + non-functional প্রয়োজনীয়তা; TPM bypass-এর সিদ্ধান্ত (R8) | G14 |
| Phase 15 — Acceptance Criteria | গ্রহণের শর্ত — **M1: PRD অনুমোদন** | G15 |
| Phase 16–17 | Milestones ও Budget — Phase 4-এই করা হয়েছে, শুধু যাচাই | G16–G17 |
| Phase 20–29 | Design (Figma-first) — approve করা design-কে token/spec-এ বাঁধা; UI approval ইতিমধ্যে পাওয়া গেছে (2026-12-24) | G20–G29 |
| Phase 30–32 | Spike — Disk Detection, **NTFS (শর্ত C1)**, GUI framework | G30–G32 |

**Milestone M1 (PRD অনুমোদন, G15) পর্যন্ত design বা code শুরু নয়।**

---

## ৮. সিদ্ধান্তের সারসংক্ষেপ (এক নজরে)

| প্রশ্ন | উত্তর |
|---|---|
| GO নাকি NO-GO? | **GO — শর্তসহ** |
| কী বানানো হবে? | KalaBoot — Rust-only, Rufus-like bootable USB tool; GPLv3 1:1 port of Rufus source to Rust; native GUI; কালো থিম + White Mode; বাংলা + ইংরেজি |
| প্রথমে কোন platform? | Windows (v1.0); macOS/Linux পরে (Phase 85–89) |
| দাম? | Free forever — ০ টাকা (Phase 7) |
| সাফল্য কীভাবে মাপা হবে? | ১৮টি metric (Phase 8) — ৩-ক্লিক, <১০ MB, <১০০ MB, verify ১০০%, ভুল-ডিস্ক ০, WCAG 2.2, VM boot ১০০% |
| সবচেয়ে বড় খোলা ঝুঁকি? | NTFS spike (R1), signing (R3), trademark (R4/R5) — তিনটিই শর্ত হিসেবে বাঁধা |
| কখন থামতে হবে? | §৬-এর ৫টি থামার শর্তের কোনোটা ঘটলে |
| পরের ধাপ? | Phase 11 — PRD Review (PRD-কে Phase 7/8/9 + GPLv3 port সিদ্ধান্ত দিয়ে হালনাগাদ) |

---

## ৯. তথ্যসূত্র

- Phase 0–3 report: `docs/phase-0-1-2-3-report.md`
- Phase 4 report: `docs/phase-4-planning-and-budget.md` (§২ plan, §৩ timeline, §৪ বাজেট ০, §৬ risk register R1–R12, §৭ gate list)
- Phase 5 report: `docs/phase-5-competitor-research.md` (১১টি প্রতিযোগী, Rufus 4.16, Ventoy 1.1.19, balenaEtcher 2.1.12)
- Phase 6 report: `docs/phase-6-market-research.md` (বাজার, Windows 11 ১০০ কোটি, বাংলাদেশ)
- Phase 7 report: `docs/phase-7-pricing-research.md` (free forever, signing/domain/hosting-এর free বিকল্প)
- Phase 8 report: `docs/phase-8-success-metrics.md` (১৮টি metric, M1–M7 + S1–S11)
- Phase 10 PRD Draft: `docs/phase-10-prd-draft.md` (§০ Rufus source অধ্যয়ন, §৫ FR, §৬ NFR, §৮ non-goals, §১০ acceptance রূপরেখা, §১১ OQ-01–OQ-07 — **দ্রষ্টব্য: §০.২ clean-room নিয়ম GPLv3 port সিদ্ধান্তের আগের; Phase 11-এ হালনাগাদ করতে হবে**)
