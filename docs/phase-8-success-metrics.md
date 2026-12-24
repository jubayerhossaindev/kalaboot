# KalaBoot — Phase 8: Success Metrics (সাফল্যের মাপ)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 8 সম্পূর্ণ — gate approval ছাড়াই চলেছে (G8)
**আগের ধাপ:** Phase 0–4 শেষ, Phase 5 (Competitor Research) শেষ, Phase 6 (Market Research) শেষ, Phase 7 (Pricing Research — KalaBoot free forever) শেষ
**বাজেট সিদ্ধান্ত:** সব free-তে, ০ বাজেট — v1.0 free forever, GPLv3 1:1 port of Rufus source to Rust (ব্যবহারকারীর সিদ্ধান্ত, 2026-12-24; আগের clean-room নিয়ম বদলে গেছে — Phase 11-এ PRD হালনাগাদ করতে হবে)

> **এই প্রতিবেদন কী, কী নয়:** এখানে শুধু **লক্ষ্য (target)** ঠিক করা হয়েছে — কোনো কিছু **মাপা হয়নি**। KalaBoot-এর কোনো code এখনো লেখা হয়নি, তাই নিচের সংখ্যাগুলো মাপা ফল নয়, অর্জন করতে হবে এমন লক্ষ্য। প্রতিটা metric-এর পাশে লক্ষ্য, মাপার পদ্ধতি, দায়িত্বে থাকা agent, আর G8 pass-এর শর্ত লেখা আছে। মাপা হবে Phase 60–69 (Quality) ও Phase 67 (Performance)-এ — তখন এই টেবিলের সঙ্গে মাপা ফল মিলিয়ে দেখা হবে।

---

## ১. সারসংক্ষেপ — প্রথমে উত্তর

| বিষয় | উত্তর |
|---|---|
| Metric কয়টি | **১৮টি** (৭টি মূল + ১১টি সহায়ক) — সবগুলোর লক্ষ্য, মাপার পদ্ধতি, owner agent, G8 pass শর্ত নিচে |
| মূল ৭টি metric | ৩-ক্লিক, <১০ MB install, <১০০ MB memory, verify ১০০%, ভুল-ডিস্ক ০, WCAG 2.2 contrast (৪.৫:১ / ৩:১), VM-এ boot সাফল্য |
| Benchmark | Rufus 4.16 (১.৯ MB, ~৯৯ MB memory) ও balenaEtcher 2.1.12 (৯৮৬ MB install, ৩৮০–৮১৫ MB memory) — Phase 5 থেকে |
| G8 pass-এর শর্ত | **সব ৭টি মূল metric-এর লক্ষ্য লিখিতভাবে ঠিক হয়েছে + মাপার পদ্ধতি ঠিক হয়েছে + owner agent ঠিক হয়েছে** — মাপা ফল এখন নয়, কারণ code এখনো নেই |
| সিদ্ধান্ত | **GO বহাল** — metric-গুলো পরিমাপযোগ্য, অর্জনযোগ্য, আর প্রতিযোগীদের ফাঁকের সঙ্গে মিলে যায় |

---

## ২. মূল ৭টি Success Metric (G8-এর কেন্দ্র)

| # | Metric | লক্ষ্য (Target) | কীভাবে মাপা হবে (Measurement method) | Owner agent | G8 Pass শর্ত |
|---|---|---|---|---|---|
| M1 | **৩-ক্লিক সম্পূর্ণতা** — নতুন ব্যবহারকারী ISO বাছা থেকে READY পর্যন্ত কয় ক্লিকে পৌঁছায় | **৩ ক্লিক** (SELECT → START → CLOSE); Auto Mode-এ কোনো সিদ্ধান্ত নিতে হয় না (GPT/MBR, UEFI/BIOS নিজে ঠিক হয়) | নতুন ব্যবহারকারীর test (Phase 67): ৫ জন নতুন ব্যবহারকারী (কখনো bootable USB বানায়নি), প্রত্যেকে Windows 11 ISO দিয়ে USB বানায়; ক্লিক গোনা হয় screen recording থেকে; সাহায্য ছাড়া শেষ করতে হবে | **Test / QA-Test agent** (Phase 67-এর নতুন ব্যবহারকারীর test) + **UI/UX agent** (Auto Mode design) | লক্ষ্য, মাপার পদ্ধতি ও owner লিখিতভাবে ঠিক হয়েছে; মাপা ফল Phase 67-এ |
| M2 | **Install/ডাউনলোড আকার** | **<১০ MB** (download .exe / installer) | Release build-এর ফাইল আকার মাপা — GitHub Releases-এর .exe-র byte size; Rufus ১.৯ MB benchmark-এর সঙ্গে তুলনা | **Benchmark agent** + **DevOps/Release agent** (Phase 67 performance, Phase 82 release) | লক্ষ্য <১০ MB লিখিতভাবে ঠিক হয়েছে; মাপা হবে Phase 67-এ, release-এ আবার যাচাই |
| M3 | **চলার সময় মেমরি** | **<১০০ MB** (লেখার সময় peak working set) | Windows Task Manager / Performance Monitor-এ peak working set মাপা — 6.48 GB ISO লেখার সময়; Rufus ~৯৯ MB ও Etcher ৩৮০–৮১৫ MB-র সঙ্গে তুলনা (Phase 5-এর Fileion পরীক্ষার মতো একই ISO-তে) | **Benchmark agent** (Phase 67) | লক্ষ্য <১০০ MB লিখিতভাবে ঠিক হয়েছে; মাপা হবে Phase 67-এ |
| M4 | **Verify-after-write** — লেখার পর যাচাই | **১০০%** — প্রতিটা write-এর পর SHA-256 verify হয়, আর PASS না হলে READY দেখানো হয় না | E2E VM test (Phase 65) + integration test (Phase 63): প্রতিটা test write-এর পর verify log-এ PASS/FAIL গোনা; verify ছাড়া READY দেখালে test fail | **Rust Core agent** (verify implementation, Phase 49) + **Test agent** (Phase 63/65) | লক্ষ্য ১০০% লিখিতভাবে ঠিক হয়েছে; মাপা হবে Phase 63/65-এ |
| M5 | **ভুল-ডিস্কে লেখা** | **০ (শূন্য)** — system disk বা non-removable disk-এ লেখার ঘটনা একটাও নয়; prevention-only, detection নয় | VM-এ system-disk test (Phase 43, 65, 70): system disk বাছার চেষ্টা — তালিকায় আসে কি না, START disabled থাকে কি না; code review-তে safety module-এ একটাই পথ (single safety module) যাচাই; প্রতিটা release-এ regression test | **Security agent** (Phase 43, 70) + **Windows agent** (disk detection, Phase 40–43) | লক্ষ্য ০ লিখিতভাবে ঠিক হয়েছে; মাপা হবে Phase 43/65/70-এ; **একটা ঘটনাও G82 (v1.0 Release) আটকে দেবে** |
| M6 | **Accessibility — WCAG 2.2 contrast** | **Normal text ≥৪.৫:১, large text ≥৩:১, UI component ও focus indicator ≥৩:১** — Black theme ও White Mode — দুটোতেই | Contrast মাপা — design token-এর প্রতিটা রঙ-জোড়ার contrast ratio গণনা (Phase 21, 68); automated check (যেমন axe / manual ratio গণনা) + UI audit KB-UI-20; সবুজ START/progress-এ শুধু `#0B6E2F` (সাদা লেখায় ৬.৪:১, WCAG AA পাস) | **Accessibility agent** + **Color Design agent** (Phase 21, 68) | লক্ষ্য লিখিতভাবে ঠিক হয়েছে; মাপা হবে Phase 21 (token) ও Phase 68 (audit)-এ; **একটাও ফেল থাকলে G68 পাস নয়** |
| M7 | **VM-এ boot সাফল্য** | **১০০%** — VM-এ GPT/UEFI ও MBR/BIOS — দুটোতেই বুট হয় (QEMU+OVMF); Windows 11, Ubuntu, Debian ISO-তে | E2E VM test (Phase 65): প্রতিটা ISO × প্রতিটা scheme (GPT/UEFI, MBR/BIOS) — VM বুট করে OS installer-এর প্রথম screen পর্যন্ত পৌঁছায় কি না গোনা; Secure Boot on VM-এও test (FR-33) | **Test agent** (Phase 65 E2E) + **Windows agent** (Phase 59 format) | লক্ষ্য ১০০% লিখিতভাবে ঠিক হয়েছে; মাপা হবে Phase 65-এ |

**G8 pass-এর মানে (স্পষ্ট করে):** G8 পাস মানে এই ৭টি metric-এর **লক্ষ্য, মাপার পদ্ধতি ও owner ঠিক হয়েছে** — মাপা ফল এখনো নেই, কারণ code লেখা হয়নি। কোনো metric-এর লক্ষ্য বদলাতে হলে Phase 11–15 (PRD Review/Scope/Requirements/Acceptance)-এ বদলাতে হবে, মাপার সময় নয়।

---

## ৩. সহায়ক ১১টি Metric (মূল ৭টিকে সমর্থন করে)

| # | Metric | লক্ষ্য (Target) | কীভাবে মাপা হবে | Owner agent | G8 Pass শর্ত |
|---|---|---|---|---|---|
| S1 | **লেখার গতি (write speed)** | **Rufus-এর কাছাকাছি বা দ্রুত** — একই ISO, একই USB, একই মেশিনে Rufus-এর সময়ের ±১০%-এর মধ্যে, বা দ্রুত | Benchmark (Phase 67): একই 6.48 GB ISO, একই USB stick, একই মেশিনে Rufus 4.16 বনাম KalaBoot — write+verify সময় মাপা (Phase 5-এর Fileion পরীক্ষার মতো: Rufus ~১১:২৩, Etcher ~১৩:৪৫) | **Benchmark agent** (Phase 67) | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 67-এ |
| S2 | **Startup সময়** | **<২ সেকেন্ড** (cold start, অ্যাপ খোলা থেকে main screen) — Electron-এর মতো ৩–৪ সেকেন্ড নয় | Stopwatch / automated launch test — Phase 67-এ, Etcher-এর launch (৩–৪ সেকেন্ড)-এর সঙ্গে তুলনা | **Benchmark agent** (Phase 67) | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 67-এ |
| S3 | **ISO SHA-256 verify (লেখার আগে)** | **১০০%** — ISO বাছলেই SHA-256 গণনা হয়; FAIL হলে START disabled থাকে | Integration test (Phase 63): সঠিক ISO-তে PASS, বদলানো ISO-তে FAIL + START disabled — দুটোই যাচাই | **Rust Core agent** (Phase 45) + **Test agent** | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 63-এ |
| S4 | **Bad-block check** | **১ pass option কাজ করে**; খারাপ সেক্টর পেলে সতর্কতা দেখায়; fake-capacity drive ধরা পড়ে | Unit + integration test (Phase 62/63): জানা-খারাপ USB-তে check চালিয়ে সতর্কতা আসে কি না | **Rust Core agent** (Phase 49-এর আগে bad-block) + **Test agent** | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 62/63-এ |
| S5 | **Cancel নিরাপত্তা** | **১০০%** — মাঝপথে Cancel করলে disk "ভালো" বলে দেখানো হয় না; "incomplete" হিসেবে চিহ্নিত হয় | Integration test (Phase 63): লেখার মাঝে Cancel → status "incomplete", READY নয় | **Rust Core agent** (Phase 48) + **Test agent** | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 63-এ |
| S6 | **Keyboard ও screen reader** | **১০০%** — Tab/Enter/Space-এ পুরো flow (SELECT → START → CLOSE) চলে; প্রতিটা control-এর নাম screen reader-এ পড়া যায় | Accessibility audit (Phase 68): keyboard-only test + screen reader (NVDA) test | **Accessibility agent** (Phase 68) | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 68-এ |
| S7 | **NTFS + UEFI:NTFS (বড় ISO)** | **Windows 11 ISO (install.wim >4GB) NTFS-এ লেখা যায় ও VM-এ বুট হয়** | E2E VM test (Phase 65): install.wim ৫ GB+ ISO NTFS-এ লিখে GPT/UEFI VM-এ বুট | **Windows agent** (Phase 59) + **Test agent** — **Phase 31 spike-এর সিদ্ধান্তের ওপর নির্ভরশীল** | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; spike-এ সমাধান না মিললে এই metric বদলাতে হবে (Phase 31-এর Go/No-Go) |
| S8 | **Crash / ISO parser নিরাপত্তা** | **০ crash** — ভাঙা/truncated ISO-তে crash নয়, পরিষ্কার error বার্তা | Fuzzing (Phase 66): ভাঙা ISO input দিয়ে parser আক্রমণ; crash গোনা | **Fuzzing agent** + **Security agent** (Phase 66, 70) | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 66-এ |
| S9 | **কোনো critical bug নেই** | **০ critical, ০ high-severity open bug** v1.0 release-এর সময় | Quality gate (Phase 60–69): সব test পাস + bug triage (Phase 78) | **QA/Test agent** (Phase 60–69) | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 69-এর শেষে |
| S10 | **বাংলা UI সম্পূর্ণতা** | **১০০%** — main screen, dialog, error বার্তা — সব বাংলায় (ইংরেজির পাশাপাশি) | i18n review (Phase 69): প্রতিটা string-এর বাংলা অনুবাদ আছে কি না যাচাই | **Localization agent** (Phase 69) | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 69-এ |
| S11 | **Telemetry default** | **OFF** — default-এ কোনো তথ্য পাঠানো হয় না; opt-in মাত্র, কোনো ব্যক্তিগত তথ্য নয় | Security review (Phase 70, 75): network traffic যাচাই — default install-এ কোনো outbound call নেই | **Security agent** (Phase 70, 75) | লক্ষ্য ও পদ্ধতি ঠিক হয়েছে; মাপা হবে Phase 70/75-এ |

---

## ৪. Metric-গুলোর উৎস — কোথা থেকে এলো

| Metric | উৎস |
|---|---|
| M1 ৩-ক্লিক | Phase 0–3 (সমস্যা ১: ভুল partition scheme), Phase 1 persona রহিম, Phase 6 §৩.১ (সাধারণ ব্যবহারকারীর চাহিদা ১) |
| M2 <১০ MB | Phase 4 (§৪, NFR-01), Phase 5 (Rufus ১.৯ MB benchmark; Etcher ৯৮৬ MB-র বিপরীত) |
| M3 <১০০ MB | Phase 4 (NFR-02), Phase 5 (Rufus ~৯৯ MB; Etcher ৩৮০–৮১৫ MB) |
| M4 verify ১০০% | Phase 10 PRD (FR-19, AC-04) — Rufus-এর থেকে শক্তিশালী: Rufus-এ লেখার পর যাচাই নেই |
| M5 ভুল-ডিস্ক ০ | Phase 4 R7 (CRITICAL risk), Phase 10 PRD (FR-03, AC-02) |
| M6 WCAG 2.2 | ব্যবহারকারীর সিদ্ধান্ত 2026-12-24 (৪.৫:১ / ৩:১), Phase 10 PRD (NFR-08, AC-07), design-tokens KB-UI-20 |
| M7 VM boot ১০০% | Phase 10 PRD (AC-05, AC-06), Phase 65 E2E test |
| S1 গতি | Phase 5 (Rufus benchmark), Phase 67 |
| S2 startup | Phase 5 (Etcher launch ৩–৪ সেকেন্ড), Phase 10 PRD (NFR-04) |
| S3–S5 | Phase 10 PRD (FR-07, FR-18, FR-21) |
| S6 | Phase 10 PRD (NFR-09), Phase 68 |
| S7 | Phase 10 PRD (FR-13/FR-14, AC-06), Phase 31 spike |
| S8 | Phase 10 PRD (NFR-06), Phase 66 |
| S9–S11 | Phase 10 PRD (AC-09, NFR-11), Phase 60–69, 70, 75 |

---

## ৫. যা মাপা হবে না (এই ধাপে নয়)

| বিষয় | কেন মাপা হবে না |
|---|---|
| Download সংখ্যা / GitHub star | এগুলো release-এর **পরের** metric (Phase 82-এর পর); v1.0-র সাফল্যের মাপ নয়, বাজারের সাড়ার মাপ। Phase 6-এর সতর্কতা: বাজারের আকারের সংখ্যা অনুমান — download/star-কে লক্ষ্য হিসেবে ব্যবহার করা হবে, সত্য হিসেবে নয় |
| আয় / revenue | KalaBoot free forever (Phase 7) — আয়ের কোনো লক্ষ্য নেই |
| Multi-boot ব্যবহার | v1.0-তে multi-boot নেই (Phase 10, NG-02) — মাপার কিছু নেই |
| macOS/Linux host metric | v1.0 Windows মাত্র (Phase 85–89 পরে) — এই metric-গুলো তখন ঠিক হবে |
| ব্যবহারকারীর সন্তুষ্টি (NPS/CSAT) | Beta-তে (Phase 76–77) feedback সংগ্রহ হবে, কিন্তু v1.0-র gate-এর metric নয় |

---

## ৬. Metric-এর ঝুঁকি — লক্ষ্য না মিললে কী হবে

| # | ঝুঁকি | কী হবে |
|---|---|---|
| K1 | **M2/M3 (আকার/মেমরি) না মিললে** — Rust binary + native GUI বড় হয়ে গেলে | লক্ষ্য বদলানো যাবে না নিজে থেকে — Phase 67-এ ফল দেখে PRD Review (Phase 11-এর মতো) করে সিদ্ধান্ত নিতে হবে; <১০ MB না হলে অন্তত Etcher-এর ১০ ভাগের ১ ভাগের নিচে থাকতে হবে, নইলে KalaBoot-এর মূল প্রতিশ্রুতিই ভাঙে |
| K2 | **M5 (ভুল-ডিস্ক ০) ভাঙলে** — একটা ঘটনাও | **v1.0 Release (G82) আটকে যাবে** — এটা CRITICAL risk R7; কোনো ছাড় নেই |
| K3 | **M7 (VM boot ১০০%) না মিললে** — NTFS spike-এর ফল খারাপ হলে (S7) | Phase 31 spike-এর Go/No-Go-তে সিদ্ধান্ত: NTFS পথ বদলাতে হবে, আর S7/M7-এর লক্ষ্য আবার লেখা হবে |
| K4 | **M1 (৩-ক্লিক) না মিললে** — নতুন ব্যবহারকারী আটকে গেলে | UI বদলাতে হবে (Phase 51–57), metric নয় — ৩-ক্লিক KalaBoot-এর পরিচয় |
| K5 | **M6 (contrast) ফেল করলে** | Token বদলাতে হবে (Phase 21) — সবুজ `#0B6E2F`-ই থাকবে, কারণ এটাই WCAG AA পাস করে (৬.৪:১); উজ্জ্বল সবুজ (`#00BD23` ইত্যাদি) ব্যবহার করা যাবে না |

---

## ৭. সিদ্ধান্ত

1. **১৮টি metric-এর লক্ষ্য, মাপার পদ্ধতি ও owner ঠিক হলো** — মূল ৭টি (M1–M7) + সহায়ক ১১টি (S1–S11)।
2. **G8 pass = লক্ষ্য ঠিক হওয়া, মাপা ফল নয়।** মাপা হবে Phase 60–69 (Quality) ও Phase 67 (Performance)-এ; তখন এই প্রতিবেদনের সঙ্গে মাপা ফল মিলিয়ে দেখা হবে।
3. **M5 (ভুল-ডিস্ক ০) ও M6 (contrast) — কোনো ছাড় নেই।** M5 ভাঙলে v1.0 আটকে যাবে; M6-এর একটাও ফেল G68 পাস হতে দেবে না।
4. **S7 (NTFS) Phase 31 spike-এর ওপর নির্ভরশীল** — spike-এ সমাধান না মিললে এই metric বদলাতে হবে।
5. **পরের ধাপ:** Phase 9 — Go/No-Go Decision (সব গবেষণা মিলিয়ে লিখিত সিদ্ধান্ত)।

---

## ৮. তথ্যসূত্র

- Phase 4 report: `docs/phase-4-planning-and-budget.md` (§৬ risk register R1–R12, §৫ resource plan — owner agent-দের ভিত্তি)
- Phase 5 report: `docs/phase-5-competitor-research.md` (Rufus ১.৯ MB / ~৯৯ MB, Etcher ৯৮৬ MB / ৩৮০–৮১৫ MB, Fileion তুলনামূলক পরীক্ষা)
- Phase 6 report: `docs/phase-6-market-research.md` (§৩ segment, §৪ চাহিদা, §৭ ঝুঁকি M1–M5)
- Phase 7 report: `docs/phase-7-pricing-research.md` (free forever, GPLv3 port)
- Phase 10 PRD Draft: `docs/phase-10-prd-draft.md` (§৫ FR, §৬ NFR-01–NFR-14, §১০ Acceptance Criteria AC-01–AC-10, §১১ OQ-01–OQ-07) — **দ্রষ্টব্য: PRD-র §০.২ clean-room নিয়ম GPLv3 port সিদ্ধান্তের আগের; Phase 11-এ হালনাগাদ করতে হবে**
