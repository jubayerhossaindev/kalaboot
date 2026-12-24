# KalaBoot — Phase 4: Planning and Budget (সম্পূর্ণ প্রতিবেদন)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 4 সম্পূর্ণ — gate approval ছাড়াই চলেছে
**আগের ধাপ:** Phase 0, 1, 2, 3 শেষ (report: `docs/phase-0-1-2-3-report.md`)
**বাজেট সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): সব free-তে, ০ বাজেট।** কোনো paid tool, signing certificate, domain বা hosting খরচ নয়।

> **গুরুত্বপূর্ণ নোট — phase নম্বরের দুটি ম্যাপিং:** ব্যবহারকারীর কাজের ধারায় Phase 0 = Idea, Phase 1 = User Research, Phase 2 = Competitor Research, Phase 3 = PRD। KalaBoot AI Agent Ecosystem space-এর phase list-এ একই কাজগুলো একটু ভিন্ন নম্বরে ভাগ করা (যেমন Phase 4 = User Stories, Phase 5 = Competitor Research, Phase 10–15 = PRD)। এই প্রতিবেদনে **Phase 5–99-এর শিরোনাম ও ক্রম space-এর list অনুযায়ী** নেওয়া হয়েছে — সেটাই 100 phase-এর canonical list। ব্যবহারকারীর Phase 4 (Planning and Budget) এই প্রতিবেদনেই সম্পূর্ণ হলো; space-এর Phase 16 (Milestones) ও Phase 17 (Budget)-এর কাজও এখানেই করা হয়েছে, তাই Phase 16–17-এ গেলে শুধু এই প্রতিবেদন যাচাই করে gate দেওয়া হবে, আবার বানানো হবে না।

---

## ১. সারসংক্ষেপ — প্রথমে উত্তর

| বিষয় | উত্তর |
|---|---|
| মোট phase | 100টি (Phase 0–99) — 0–3 শেষ, 4 (এই প্রতিবেদন) শেষ, 5–99 বাকি |
| বাকি phase | 95টি (Phase 5–99) |
| আনুমানিক মোট সময় (Phase 5–99, ক্রমান্বয়ে) | **~২৯০ agent-কর্মদিবস ≈ ৫৮ সপ্তাহ ≈ ১৪ মাস** |
| সমান্তরাল কাজ করলে | **~৮–১০ মাস** (স্বাধীন spike ও platform কাজ একসাথে) |
| মোট নগদ বাজেট | **০ টাকা** — সব free বিকল্পে |
| প্রধান milestone | M1 PRD অনুমোদন (G15) → M2 Design অনুমোদন (G29) → M3 Core সম্পূর্ণ (G49) → M4 Windows GUI সম্পূর্ণ (G59) → M5 v1.0 Release (G82) → M6 macOS/Linux (G89) |
| সবচেয়ে বড় ঝুঁকি | NTFS লেখা (Rust-এ সমাধান হয়নি), signing (paid cert ছাড়া), orchestrator-এর নাম Rufus-এর সঙ্গে মিল |

---

## ২. Phase 5–99 — সম্পূর্ণ plan (gate G5–G99)

প্রতিটা phase-র শেষে gate: gate পাস না হলে পরের phase শুরু নয়। ব্যবহারকারী gate approve করেন সংখ্যা বলে (যেমন ৫ = G5)। তবে Phase 1, 2, 3-এর মতো কিছু phase gate approval ছাড়াই চলার নিয়ম আগেই ঠিক আছে — নিচের টেবিলে কোন gate-এ ব্যবহারকারীর অনুমোদন লাগবে তা আলাদা করে লেখা আছে।

**অনুমোদনের নিয়ম (স্থায়ী):**
- **ব্যবহারকারীর অনুমোদন লাগবে:** UI approval (G29), Release/signing (G72, G82, G86), real-disk write (প্রথমবার, G46/G65)।
- **Gate approval ছাড়াই চলে:** গবেষণা, PRD, planning, spike, code, test — Rufus orchestrator নিজে gate যাচাই করে এগোবে, ব্যবহারকারীকে সংখ্যা বলে approve করতে হবে না।
- **কাজ শেষ হলে notify:** প্রতিটা phase শেষে পূর্ণ বিবরণসহ জানাতে হবে — ব্যবহারকারী ঘুমাক, কাজ করুক, খাক, যাই করুক।

### গ্রুপ A — Phase 5–9: Discovery শেষ করা (৫ phase, ~১০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 5 | Competitor Research | Rufus/Ventoy/balenaEtcher/UNetbootin-এর বিস্তারিত তুলনা, version/আকার/মেমরি মাপা | G5 |
| 6 | Market Research | Bootable USB tool-এর বাজার: কারা ব্যবহার করে, কতজন, কোন platform | G6 |
| 7 | Pricing Research | প্রতিযোগীরা free নাকি paid, KalaBoot free রাখার যুক্তি লেখা | G7 |
| 8 | Success Metrics | সাফল্যের মাপ ঠিক করা: 3-click, <10 MB install, <100 MB memory, verify 100% | G8 |
| 9 | Go/No-Go Decision | সব গবেষণা মিলিয়ে চূড়ান্ত সিদ্ধান্ত: GO (ইতিমধ্যে Phase 0-তে GO হয়েছে, এখানে লিখিতভাবে নিশ্চিত করা) | G9 |

**Milestone:** Discovery সম্পূর্ণ — সব গবেষণা এক জায়গায়।

### গ্রুপ B — Phase 10–19: PRD ও Planning (১০ phase, ~২০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 10 | PRD Draft | Phase 3-এর PRD-কে পূর্ণাঙ্গ নথিতে লেখা | G10 |
| 11 | PRD Review | PRD পর্যালোচনা — ভুল, ফাঁক, বিরোধ খোঁজা | G11 |
| 12 | Scope | v1.0-এর পরিধি চূড়ান্ত: Windows মাত্র, এক ISO, এক USB | G12 |
| 13 | Non-Goals | যা করবো না — ISO download, multi-boot, macOS/Linux (v1.0-তে) | G13 |
| 14 | Requirements | প্রয়োজনীয়তা: functional + non-functional (গতি, আকার, নিরাপত্তা) | G14 |
| 15 | Acceptance Criteria | গ্রহণের শর্ত — কী হলে v1.0 "তৈরি" বলা যাবে | G15 |
| 16 | Milestones | মাইলফলক — এই প্রতিবেদনের §৩ অনুযায়ী (এই Phase 4-এই করা হয়েছে, এখানে শুধু যাচাই) | G16 |
| 17 | Budget | বাজেট — এই প্রতিবেদনের §৪ অনুযায়ী ০ টাকা (এই Phase 4-এই করা হয়েছে, এখানে শুধু যাচাই) | G17 |
| 18 | Team | Agent দল সাজানো — ৮৭টি agent card, Just-in-Time activation matrix | G18 |
| 19 | Risk Register | ঝুঁকির খাতা — এই প্রতিবেদনের §৬ অনুযায়ী (এখানে যাচাই ও হালনাগাদ) | G19 |

**Milestone M1: PRD অনুমোদন (G15)** — এর আগে design বা code শুরু নয়।

### গ্রুপ C — Phase 20–29: Design, Figma-first (১০ phase, ~৩০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 20 | Design Tokens | Token: রঙ, ফন্ট, spacing, আকার — `#0B6E2F`, 54px field, 60px START | G20 |
| 21 | Colour | কালো theme-এর রঙ, white mode, WCAG 2.2 contrast যাচাই | G21 |
| 22 | Typography | হরফ ও আকার — Segoe UI-ধাঁচ, hierarchy | G22 |
| 23 | Spacing ও Layout | ফাঁক ও সাজানো — Rufus layout same-to-same | G23 |
| 24 | Wireframe — মূল Screen | মূল screen-এর wireframe | G24 |
| 25 | Wireframe — Settings ও Dialog | Settings, dialog-গুলোর wireframe | G25 |
| 26 | High-Fidelity — মূল Screen | মূল screen-এর চূড়ান্ত design | G26 |
| 27 | High-Fidelity — Dialog ও Error | Dialog ও error screen-এর চূড়ান্ত design | G27 |
| 28 | Prototype — Clickable নমুনা | ক্লিক করা যায় এমন prototype (Figma space-এ আছে) | G28 |
| 29 | Design Approval | **ব্যবহারকারীর UI approval — ইতিমধ্যে পাওয়া গেছে (2026-12-24), এখানে লিখিতভাবে নিশ্চিত করা** | G29 |

**নোট:** UI design ইতিমধ্যে approve হয়েছে এবং Figma space-এ ৬টি screen আছে। Phase 20–29-এ গেলে নতুন করে design বানানো হবে না — approve করা design-কে token/spec-এ বাঁধা হবে, আর audit-এর KB-UI-01–23 fix করা হবে।

**Milestone M2: Design অনুমোদন (G29)** — এর আগে GUI code শুরু নয়।

### গ্রুপ D — Phase 30–39: Foundation, Spike ও Toolchain (১০ phase, ~৩০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 30 | Spike — Disk Detection | Windows-এ disk শনাক্ত করার spike (IOCTL, removable check) | G30 |
| 31 | Spike — NTFS | **সবচেয়ে বড় ঝুঁকি:** NTFS লেখার spike — OS format path বনাম UEFI:NTFS split (দেখুন §৬) | G31 |
| 32 | Spike — GUI (Win32 বনাম WinUI) | Win32/raw বনাম WinUI 3 — কোনটা, ঝুঁকি কত | G32 |
| 33 | Toolchain Setup | Rust toolchain, rustup, cargo, formatter/linter — সব free | G33 |
| 34 | Rust Workspace | Workspace কাঠামো: `kalaboot-core`, `kalaboot-cli`, `kalaboot-windows` | G34 |
| 35 | Core Crate — খোলস | Core crate-এর খালি কাঠামো | G35 |
| 36 | CLI Crate — খোলস | CLI crate-এর খালি কাঠামো | G36 |
| 37 | Windows Crate — খোলস | Windows backend crate-এর খালি কাঠামো | G37 |
| 38 | CI Setup | GitHub Actions CI — build, test, clippy, fmt — free | G38 |
| 39 | Pre-commit Hooks | Commit-এর আগে যাচাই — fmt, clippy, secret scan | G39 |

**Milestone:** ভিত্তি তৈরি — toolchain + খালি crate + CI চলছে।

### গ্রুপ E — Phase 40–49: Core — Disk, ISO, Write, Verify (১০ phase, ~৩০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 40 | Core — Disk List | USB disk-এর তালিকা | G40 |
| 41 | Core — Disk Serial | Disk serial পড়া | G41 |
| 42 | Core — Disk Size | Disk size পড়া | G42 |
| 43 | Core — Removable Check | Removable কি না যাচাই + system disk blocklist | G43 |
| 44 | Core — ISO Read | ISO 9660/UDF পড়া | G44 |
| 45 | Core — ISO SHA-256 | ISO-র SHA-256 যাচাই | G45 |
| 46 | Core — DD Write | **প্রথম real-disk write — ব্যবহারকারীর অনুমোদন লাগবে; শুধু VM/test disk-এ** | G46 |
| 47 | Core — Progress | Progress: %, MB/s, বাকি সময় | G47 |
| 48 | Core — Cancel | লেখা মাঝপথে থামানো — অর্ধেক লেখা disk "ভালো" বলে দেখানো যাবে না | G48 |
| 49 | Core — Verify-after-write | লেখার পর আবার পড়ে SHA-256 মেলানো | G49 |

**Milestone M3: Core সম্পূর্ণ (G49)** — GUI ছাড়াই CLI দিয়ে পুরো write+verify চলে।

### গ্রুপ F — Phase 50–59: GUI ও Format, Native Windows (১০ phase, ~৪০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 50 | GUI Shell — Native জানালা | Win32/WinUI shell-এর খোলস | G50 |
| 51 | GUI — Main Screen | মূল screen — Rufus layout, কালো থিম | G51 |
| 52 | GUI — Disk List UI | Disk list UI + ভুল-ডিস্ক সতর্কতা | G52 |
| 53 | GUI — ISO Picker UI | ISO বাছাই UI + SELECT split button | G53 |
| 54 | GUI — Warning Dialog | WARNING dialog — "ALL DATA WILL BE DESTROYED" + OK/Cancel | G54 |
| 55 | GUI — Progress UI | Progress UI — %, MB/s, বাকি সময়, file copy detail | G55 |
| 56 | GUI — Done UI | শেষ হলে READY + verify বার্তা | G56 |
| 57 | GUI — Error UI | Error UI — KB-E01–KB-E20 error catalogue অনুযায়ী | G57 |
| 58 | Format — FAT32 | FAT32 format (native Rust) | G58 |
| 59 | Format — GPT/MBR ও NTFS | GPT/MBR partition + NTFS (Phase 31 spike-এর সিদ্ধান্ত অনুযায়ী) | G59 |

**Milestone M4: Windows GUI সম্পূর্ণ (G59)** — Windows-এ পুরো অ্যাপ চলে।

### গ্রুপ G — Phase 60–69: Quality (১০ phase, ~৩০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 60 | Formatter | Code সাজানো — `cargo fmt` | G60 |
| 61 | Linter | ভুল ধরা — clippy, `cargo-deny`, `cargo-audit` | G61 |
| 62 | Unit Tests | ছোট test — প্রতিটা module-এ | G62 |
| 63 | Integration Tests | মিলিত test — core + GUI একসাথে | G63 |
| 64 | Snapshot Tests | CLI output মেলানো | G64 |
| 65 | E2E Tests in VM | পুরো যাত্রা VM-এ — ISO → USB → boot যাচাই; **real disk নয়, VM-এর virtual disk** | G65 |
| 66 | Fuzzing | ভাঙা input দিয়ে আক্রমণ — ISO parser, disk code | G66 |
| 67 | Performance | গতি মাপা — Rufus-এর সঙ্গে তুলনা (লক্ষ্য: Rufus-এর কাছাকাছি বা দ্রুত) | G67 |
| 68 | Accessibility | WCAG 2.2 — কিবোর্ড, স্ক্রিন রিডার, contrast, focus | G68 |
| 69 | i18n | ভাষা — বাংলা + ইংরেজি প্রথমে, বাকি পরে | G69 |

**Milestone:** Quality gate — সব test পাস, কোনো critical bug নেই।

### গ্রুপ H — Phase 70–79: Hardening ও Beta (১০ phase, ~৪০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 70 | Security Review | নিরাপত্তা পর্যালোচনা — ভুল disk-এ লেখা, elevation, ISO যাচাই | G70 |
| 71 | Secrets Scan | গোপন তথ্য খোঁজা — token, key, password কোথাও নেই তো | G71 |
| 72 | Signing | **ব্যবহারকারীর অনুমোদন লাগবে** — free signing পথ (দেখুন §৪): self-sign + GitHub attestations; paid cert নয় | G72 |
| 73 | SBOM | উপাদানের তালিকা — CycloneDX/SPDX, GitHub attestations (free) | G73 |
| 74 | Updates | হালনাগাদ ও rollback — Velopack (free, open source) | G74 |
| 75 | Telemetry Opt-in | সম্মতিতে তথ্য — default OFF, opt-in মাত্র, কোনো ব্যক্তিগত তথ্য নয় | G75 |
| 76 | Beta Users | Beta ব্যবহারকারী — ছোট দল, স্বেচ্ছায় | G76 |
| 77 | Beta Feedback | মতামত সংগ্রহ | G77 |
| 78 | Beta Triage | Bug বাছাই — critical আগে | G78 |
| 79 | Staged Rollout | ধাপে ধাপে ছাড়া — Beta channel প্রথমে, তারপর সবাই | G79 |

**Milestone:** Beta তৈরি — বাইরের ব্যবহারকারী ব্যবহার করতে পারে।

### গ্রুপ I — Phase 80–89: Release ও Platforms (১০ phase, ~৪০ দিন)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 80 | Release Notes | প্রকাশের নোট | G80 |
| 81 | Changelog | বদলের খাতা | G81 |
| 82 | v1.0 Release | **ব্যবহারকারীর অনুমোদন লাগবে — v1.0 সবার জন্য প্রকাশ (GitHub Releases, free)** | G82 |
| 83 | Website | ওয়েবসাইট — GitHub Pages (free) | G83 |
| 84 | Docs | Guide ও FAQ — বাংলা + ইংরেজি | G84 |
| 85 | macOS — AppKit | macOS shell — AppKit (objc2), shared Rust core একই | G85 |
| 86 | macOS Signing | **ব্যবহারকারীর অনুমোদন লাগবে** — notarisation ছাড়া free পথ: unsigned .app (GitHub-এ), ব্যবহারকারী right-click → Open; Apple Developer ($99/বছর) নয় | G86 |
| 87 | Linux — GTK4 | Linux shell — GTK4 (gtk4-rs) | G87 |
| 88 | Linux Packaging | প্যাকেজ — Flatpak/AppImage (free), .deb/.rpm পরে | G88 |
| 89 | Cross-platform QA | তিন platform মিলিয়ে যাচাই | G89 |

**Milestone M5: v1.0 Release (G82) — M6: তিন platform (G89)।**

### গ্রুপ J — Phase 90–99: Maintenance ও Community (১০ phase, ~২০ দিন প্রথম পাস + চলমান)

| Phase | নাম | কী হবে | Gate |
|---|---|---|---|
| 90 | Rust Updates | প্রতি ৬ সপ্তাহে Rust হালনাগাদ | G90 |
| 91 | Dependency Updates | নির্ভরতা হালনাগাদ + নিরাপত্তা যাচাই | G91 |
| 92 | Monitoring | নজরদারি — crash/bug report (opt-in) | G92 |
| 93 | Incident Runbook | বড় সমস্যার পরিকল্পনা — কী করবে, কাকে জানাবে | G93 |
| 94 | User Support | ব্যবহারকারীর সাহায্য — FAQ, issue template | G94 |
| 95 | Community | সম্প্রদায় — GitHub Discussions (free) | G95 |
| 96 | Analytics | Opt-in বিশ্লেষণ — কোন feature বেশি ব্যবহৃত হয় | G96 |
| 97 | Version Support Policy | কোন version কতদিন সমর্থন পাবে | G97 |
| 98 | Deprecation Notice | ১২ মাস আগে জানানো — কোনো feature তুলে নেওয়ার আগে | G98 |
| 99 | Sunsetting | সম্মানজনক সমাপ্তি — কখনো দরকার হলে, হঠাৎ বন্ধ নয় | G99 |

**নোট:** Phase 90–99 একবার করে শেষ হওয়ার কাজ নয় — এগুলো চলমান। প্রথম পাস ~২০ দিনে নীতি ও ব্যবস্থা বানানো হবে, তারপর প্রতি ৬ সপ্তাহে (Rust release cycle) পুনরাবৃত্তি হবে।

---

## ৩. Timeline

**ধারণা:** ১ agent-কর্মদিবস = AI agent-এর একদিনের কাজ (মানুষের ১ দিন নয়, কিন্তু হিসাবের একক)। ক্রমান্বয়ে করলে মোট ~২৯০ দিন। সপ্তাহে ৫ দিন ধরে ~৫৮ সপ্তাহ ≈ **১৪ মাস**। স্বাধীন কাজ (spike, macOS/Linux, docs) একসাথে করলে ~৮–১০ মাস।

| গ্রুপ | Phase | দিন | চলমান মোট (দিন) |
|---|---|---|---|
| A Discovery শেষ | 5–9 | 10 | 10 |
| B PRD ও Planning | 10–19 | 20 | 30 |
| C Design (Figma-first) | 20–29 | 30 | 60 |
| D Foundation/Spike | 30–39 | 30 | 90 |
| E Core | 40–49 | 30 | 120 |
| F GUI ও Format (Windows) | 50–59 | 40 | 160 |
| G Quality | 60–69 | 30 | 190 |
| H Hardening ও Beta | 70–79 | 40 | 230 |
| I Release ও Platforms | 80–89 | 40 | 270 |
| J Maintenance (প্রথম পাস) | 90–99 | 20 | **290** |

**Milestone-এর সময় (শুরু থেকে, ক্রমান্বয়ে):**
- M1 PRD অনুমোদন (G15): ~দিন ২৫
- M2 Design অনুমোদন (G29): ~দিন ৬০ (UI ইতিমধ্যে approve — বাস্তবে আগেই হবে)
- M3 Core সম্পূর্ণ (G49): ~দিন ১২০
- M4 Windows GUI সম্পূর্ণ (G59): ~দিন ১৬০
- M5 v1.0 Release (G82): ~দিন ২৪০
- M6 তিন platform (G89): ~দিন ২৭০

**সতর্কতা:** এগুলো অনুমান, প্রতিশ্রুতি নয়। Spike-এর ফল (বিশেষ করে NTFS, Phase 31) সময় বদলে দিতে পারে — spike-এ NTFS-এর সমাধান না মিললে Phase 59-এর plan বদলাতে হবে, তখন timeline আবার হিসাব করতে হবে।

---

## ৪. Budget — মোট ০ টাকা

**নিয়ম:** কোনো paid খরচ লুকানো হয়নি। যেখানে সাধারণত টাকা লাগে, সেখানে paid দাম (জানা থাকলে, উৎসসহ) লিখে তার পাশে free বিকল্প লেখা হয়েছে। দামগুলো গবেষণা-নথির index-ভিত্তিক তথ্য — কেনার সময় আবার যাচাই করতে হবে।

### ৪.১ এককালীন / বার্ষিক খরচের তালিকা

| # | খরচের জায়গা | সাধারণ paid দাম | KalaBoot-এর free বিকল্প | খরচ |
|---|---|---|---|---|
| 1 | Rust toolchain (rustup, cargo) | ০ — open source | — | ০ |
| 2 | Code editor / IDE | VS Code free; RustRover paid | VS Code + rust-analyzer (free) | ০ |
| 3 | AI agent / model | Claude Code Pro ~$20/মাস (index) | OpenCode (MIT, free) / Cline (free) + Ollama local model; Muse-তে ইতিমধ্যে যা আছে তাই | ০ |
| 4 | GitHub (repo, Actions, Releases) | Free tier-এ public repo: unlimited Actions মিনিট (public), Releases free | Public repo, GitHub Actions, GitHub Releases | ০ |
| 5 | CI (GitHub Actions) | Public repo-তে free | Public repo রাখা হবে | ০ |
| 6 | Windows code signing cert | ~$200–500/বছর (index, যাচাই হয়নি) | **কেনা হবে না।** Beta-তে self-signed cert + GitHub Artifact Attestations (free); ব্যবহারকারীকে SmartScreen সতর্কতা সম্পর্কে জানানো হবে। Paid cert শুধু তখনই, যখন ব্যবহারকারী পরে আলাদা করে অনুমোদন দেন — এখন নয়। | ০ |
| 7 | Azure Artifact Signing / Trusted Signing | মূল্য যাচাই হয়নি | ব্যবহার করা হবে না, যতক্ষণ না free tier নিশ্চিত হয়। বদলে GitHub attestations (free)। | ০ |
| 8 | Apple Developer (macOS notarisation) | $99/বছর (index) | **কেনা হবে না।** macOS-এ unsigned .app GitHub-এ দেওয়া হবে; ব্যবহারকারী right-click → Open করে চালাবেন। Notarisation শুধু তখনই, যখন ব্যবহারকারী পরে অনুমোদন দেন। | ০ |
| 9 | Domain (kalaboot-এর ওয়েবসাইট) | ~$10–15/বছর (index) | **কেনা হবে না।** GitHub Pages-এর free ঠিকানা (`kalaboot.github.io` ধরনের) ব্যবহার করা হবে। নিজের domain পরে, ব্যবহারকারীর অনুমোদনে। | ০ |
| 10 | Hosting (website/docs) | সাধারণত $5+/মাস | GitHub Pages (free) | ০ |
| 11 | Update server | — | Velopack + GitHub Releases (free, open source) | ০ |
| 12 | SBOM / security scan | — | Syft/CycloneDX, CodeQL, Dependabot, secret scanning — GitHub-এ free | ০ |
| 13 | Telemetry / analytics | Sentry paid tier আছে | Opt-in মাত্র, free tier / নিজের GitHub issue-ভিত্তিক feedback; default OFF | ০ |
| 14 | Trademark / domain যাচাই | আইনজীবী paid | নিজে web search + USPTO/WIPO free search; প্রকাশের আগে আবার যাচাই (Phase 83-এর আগে) | ০ |
| 15 | Test VM / Windows license | Windows license paid হতে পারে | GitHub Actions-এর Windows runner (public repo-তে free); local-এ ব্যবহারকারীর নিজের Windows | ০ |
| 16 | macOS/Linux test মেশিন | Mac কেনা paid | GitHub Actions-এর macOS/Linux runner (public repo-তে free); local Linux VM free | ০ |

**মোট নগদ খরচ: ০ টাকা।**

### ৪.২ যা টাকা নয়, কিন্তু খরচ

- **ব্যবহারকারীর সময়:** Phase শেষে notify পড়া, gate approve করা (UI, release, signing), beta feedback দেওয়া।
- **বিদ্যুৎ/ইন্টারনেট:** ব্যবহারকারীর নিজের — বাজেটে ধরা হয়নি, কারণ এটা আলাদা করে KalaBoot-এর জন্য কেনা হচ্ছে না।
- **AI agent-এর কাজ:** Muse-তে ইতিমধ্যে যা আছে তাই — আলাদা করে কিছু কেনা হবে না।

### ৪.৩ টাকা লাগলে কী হবে

কোনো ধাপে যদি free বিকল্প না থাকে (যেমন: Microsoft Store-এ প্রকাশ, Apple notarisation ছাড়া আর উপায় না থাকলে), তাহলে **সেই ধাপ থামিয়ে ব্যবহারকারীকে জানাতে হবে** — নিজে থেকে টাকা খরচ করা যাবে না। ব্যবহারকারী অনুমোদন দিলে তবেই সেই খরচ হবে, আর বাজেট আবার লেখা হবে।

---

## ৫. Resource Plan — কে, কখন, কী দিয়ে (Just-in-Time)

**নিয়ম:** সব agent একসাথে কাজ করবে না। যে সময় যাকে দরকার, তখন তাকে ডাকা হবে।

| সময় | Active agent/skill | Standby |
|---|---|---|
| Phase 5–9 | Competitor, Reviews Intelligence, Marketing, Product, Analytics | বাকি সব |
| Phase 10–19 | PRD, Product, Architect, Planning, Gate, Reviewer | Design, Core |
| Phase 20–29 | UI/UX, Prototype, Color Design & Color Intelligence, Accessibility, Icon & Logo | Core, Windows |
| Phase 30–39 | Spike, Windows API Research, Build, Rust Core, DevOps/Release | GUI, Test |
| Phase 40–49 | Rust Core, Windows, Security, Test, QA/Test | GUI, macOS/Linux |
| Phase 50–59 | Windows, UI/UX, Animation, Error Research | macOS/Linux |
| Phase 60–69 | Test, QA/Test, Fuzzing, Benchmark, Accessibility, Localization | Release |
| Phase 70–79 | Security, Threat Modeling, Signing, SBOM, Update, Beta, Community | macOS/Linux |
| Phase 80–89 | DevOps/Release, Marketing, Docs, macOS, Linux | Core |
| Phase 90–99 | Maintenance, Dependency Update, Monitoring, Support, Community | সবাই, প্রয়োজনে ডাকা হবে |

**Skill (৫২টি install আছে):**
- Color skill (৩৭টি): Phase 20–21, 68-এ।
- Frontend/UI skill (frontend-design, ui-ux-pro-max, hallmark, impeccable, shadcn, webapp-testing): Phase 20–29, 50–57, 68-এ।
- Accessibility skill (১০টি): Phase 21, 68-এ।
- বাকি skill (image-to-ui, design-taste-frontend, core-web-vitals, figma, accessibility, tailwind-design-system + নতুন ২০ candidate): background-এ পরে add হবে, কোনোটা বাদ দেওয়া যাবে না — list: `docs/skills-pending-background.md`।

**Free tool-গুলো:**
- Rust, cargo, rustfmt, clippy — free
- VS Code + rust-analyzer — free
- GitHub, GitHub Actions, GitHub Pages, GitHub Releases — public repo-তে free
- OpenCode/Cline + Ollama — free
- Velopack, Syft, CycloneDX — free/open source
- Windows/macOS/Linux runner — GitHub Actions-এ free (public repo)

---

## ৬. Risk Register

| # | ঝুঁকি | প্রভাব | সম্ভাবনা | Free সমাধান / পরিকল্পনা |
|---|---|---|---|---|
| R1 | **NTFS লেখা** — Rust-এ native NTFS writer নেই (hadris-ntfs read-only preview) | HIGH — Windows-এ NTFS ছাড়া বড় ISO লেখা যাবে না | নিশ্চিত | Phase 31 spike: (a) Windows format API / `format.com` / VDS Rust থেকে ডাকা, অথবা (b) Rufus-ধাঁচে NTFS data partition + ছোট FAT32 UEFI:NTFS boot partition। "Native Rust NTFS writer" বলে দাবি করা যাবে না। |
| R2 | **GUI framework** — WinUI 3 via windows-reactor preview, raw Win32 জটিল | MEDIUM | মাঝারি | Phase 32 spike-এ সিদ্ধান্ত: কম ঝুঁকির পথ (raw Win32) প্রথমে; WinUI পরে, যদি স্থিতিশীল হয়। |
| R3 | **Signing ছাড়া SmartScreen সতর্কতা** — unsigned exe-তে Windows সতর্ক করবে | MEDIUM — ব্যবহারকারী ভয় পেতে পারে | নিশ্চিত | Self-sign + GitHub attestations; ডাউনলোড পাতায় পরিষ্কার লেখা থাকবে কেন সতর্কতা আসে, কী করতে হবে। Paid cert শুধু ব্যবহারকারীর অনুমোদনে। |
| R4 | **Orchestrator-এর নাম "Rufus"** — আসল Rufus USB tool-এর সঙ্গে মিল, trademark/বিভ্রান্তির ঝুঁকি | MEDIUM | মাঝারি | Public artefact-এ orchestrator-কে অন্য নামে ডাকা (যেমন `kala-orchestrator`); "Rufus" শুধু private codename। |
| R5 | **KalaBoot নাম/domain/trademark** — `*.kalaboot.org` DNS ফল আছে, "Kala" বাংলা টাইপিং অ্যাপ আছে, Kali Linux-এর সঙ্গে উচ্চারণে মিল | MEDIUM | মাঝারি | প্রকাশের আগে (Phase 83-এর আগে) free search দিয়ে আবার যাচাই; domain না কিনে GitHub Pages ঠিকানা ব্যবহার। |
| R6 | **Secure Boot** — 2011 Microsoft cert 2026-এ expire; পুরনো ISO বুট নাও হতে পারে | MEDIUM | মাঝারি | ISO-র নিজের signed bootloader ব্যবহার (DD/copy mode-এ এমনিতেই হয়); পুরনো ISO-তে সতর্কতা দেখানো; নিজের self-signed bootloader ship করা যাবে না। |
| R7 | **ভুল disk-এ লেখা** — agent বা ব্যবহারকারীর ভুলে system disk মুছে যাওয়া | CRITICAL | কম (কিন্তু প্রভাব ভয়াবহ) | একটাই safety module, removable+USB check, system disk blocklist, double-confirm, VM-এ test, agent পরিবেশে real disk কখনো নয়। |
| R8 | **Windows 11 TPM/Secure Boot bypass** — আইনি/support ঝামেলা, Microsoft "unsupported" বলে | MEDIUM | মাঝারি | শুধু explicit, warned, opt-in হিসেবে; অথবা v1.0-তে না রাখা। সিদ্ধান্ত Phase 14-এ। |
| R9 | **তিন platform = তিনগুণ UI রক্ষণাবেক্ষণ** | MEDIUM — সময় বাড়বে | নিশ্চিত | Shared Rust core একটাই; Windows প্রথমে, macOS/Linux পরে (Phase 85–89); Windows-only বেশি দিন থাকার সিদ্ধান্তও খোলা। |
| R10 | **Skill-এর নিরাপত্তা** — skills.sh-এ ~৯,১০০ malicious skill, fake installs | MEDIUM | মাঝারি | শুধু official repo (anthropics, vercel-labs, nutlope, uizze) থেকে, SKILL.md পড়ে install; audit SKIPPED skill-গুলো UNVERIFIED হিসেবে চিহ্নিত। |
| R11 | **Agent-এর ভুল** — agent নিজে থেকে paid কিছু কেনা, ভুল file বদলানো | HIGH | কম | Paid কাজে approval card ছাড়া কিছু হবে না; audit-এ কোনো modification নয়; release/signing/real-disk-এ gate। |
| R12 | **Timeline পেছানো** — spike-এর ফল খারাপ হলে | MEDIUM | মাঝারি | প্রতিটা spike-এর শেষে Go/No-Go; plan বদলালে timeline আবার হিসাব করে জানানো হবে। |

---

## ৭. Gate List (G5–G99)

সব gate এক জায়গায় — প্রতিটা phase-র শেষে এই gate পাস করতে হবে।

| Gate | Phase | ব্যবহারকারীর অনুমোদন লাগবে? |
|---|---|---|
| G5–G9 | Discovery (5–9) | না |
| G10–G15 | PRD (10–15) | না (G15 PRD অনুমোদন — orchestrator যাচাই করবে) |
| G16–G19 | Planning (16–19) | না (এই প্রতিবেদনেই করা হয়েছে) |
| G20–G28 | Design (20–28) | না |
| G29 | Design Approval | **হ্যাঁ — ইতিমধ্যে পাওয়া গেছে (2026-12-24)** |
| G30–G39 | Foundation/Spike | না |
| G40–G45 | Core (40–45) | না |
| G46 | DD Write (প্রথম real-disk write) | **হ্যাঁ — শুধু VM/test disk** |
| G47–G49 | Core শেষ | না |
| G50–G59 | GUI/Format | না |
| G60–G69 | Quality | না |
| G70–G71 | Security/Scan | না |
| G72 | Signing | **হ্যাঁ** |
| G73–G81 | SBOM/Update/Beta/Notes | না |
| G82 | v1.0 Release | **হ্যাঁ** |
| G83–G85 | Website/Docs/macOS | না |
| G86 | macOS Signing | **হ্যাঁ** |
| G87–G89 | Linux/Cross-platform QA | না |
| G90–G99 | Maintenance | না (চলমান) |

---

## ৮. Phase 4-এর সিদ্ধান্ত (এই প্রতিবেদনে যা ঠিক হলো)

1. **বাজেট ০ টাকা** — সব free বিকল্পে; paid লাগলে ধাপ থামিয়ে জানাতে হবে।
2. **Timeline: ~২৯০ agent-কর্মদিবস (~১৪ মাস ক্রমান্বয়ে, ~৮–১০ মাস সমান্তরালে)** — অনুমান, প্রতিশ্রুতি নয়।
3. **Milestone ৬টি:** M1 PRD (G15), M2 Design (G29), M3 Core (G49), M4 Windows GUI (G59), M5 v1.0 (G82), M6 তিন platform (G89)।
4. **Phase 16–17-এর কাজ এই প্রতিবেদনেই সম্পূর্ণ** — আবার বানাতে হবে না।
5. **NTFS ও GUI framework spike-এর ওপর নির্ভরশীল** — Phase 31–32-এর ফলে timeline বদলাতে পারে।
6. **Orchestrator-এর নাম public-এ "Rufus" নয়** — `kala-orchestrator` ধরনের নাম ব্যবহার করতে হবে।
7. **পরের ধাপ:** Phase 5 — Competitor Research। তার আগে চলমান UI audit fix (KB-UI-01–23) শেষ করতে হবে।

---

## ৯. তথ্যসূত্র

- Phase 0–3 report: `docs/phase-0-1-2-3-report.md`
- Phase list: KalaBoot AI Agent Ecosystem space (`ts-spaces/kalaboot-ai-agent-ecosystem/index.html`)
- গভীর গবেষণা: `research_notes/kalaboot-deep-research-20261223-1654/report.md` (NTFS, signing, GUI, agent tooling)
- Error catalogue: `research_notes/kalaboot-error-research-20261223-1709/report.md` (KB-E01–KB-E20)
- UI audit: `docs/ui-ux-audit-report-2026-12-24.md` (KB-UI-01–23)
- Skills pending: `docs/skills-pending-background.md` (৫২টি install, বাকি background-এ)
