# KalaBoot — ১০০-Agent Run, Group 4 — গ্রুপ রিপোর্ট

**তারিখ:** 2026-12-24
**গ্রুপ:** Group 4 — ২০টি agent (১০০-agent run-এর আগের ৮৭টির মধ্যে প্রথম ২০টি: Product/PRD/Design/Spike/Build/Core)
**নিয়ম মেনে চলা:** কোনো `.rs` ফাইল এডিট করা হয়নি; লেখা হয়েছে শুধু `docs/100-agents-run/group-4/`-এ; real-disk write নয়, signing/publish/push নয়, কোনো paid কিছু নয়।
**যাচাইয়ের পদ্ধতি:** Phase ডক পড়া + কোড পড়া (grep) + `cargo test --workspace` নিজে চালানো + web search (প্রতিযোগীদের latest version)।

---

## সারসংক্ষেপ — এক নজরে

| বিষয় | ফল |
|---|---|
| Agent run হয়েছে | **২০টির মধ্যে ২০টি** |
| `cargo test --workspace` (নিজে চালিয়ে) | **৪২৮ পাস, ০ ফেল** (core lib ৩২৩, core integration ২৩, CLI ৫, windows ৭৭) |
| প্রতিযোগীদের version (web যাচাই, 2026-12-24) | Rufus **4.16**, Ventoy **1.1.19**, balenaEtcher **2.1.12** — Phase 5-এর তথ্যের সঙ্গে মিলেছে, কোনো বদল লাগবে না |
| বাজেট | **০ টাকা বহাল** — কোনো paid খরচ হয়নি |
| GO সিদ্ধান্ত | **বহাল — শর্তসহ** (Phase 9-এর ৩ শর্ত, ৫ থামার শর্তের কোনোটাই ঘটেনি) |
| সবচেয়ে বড় ফাঁক | **FR-13 (NTFS + UEFI:NTFS) আংশিক** — split লেখে কিন্তু data partition format করে না, `uefi-ntfs.img` bundle করা হয়নি |

---

## প্রতিটা agent কী যাচাই করলো, কী ফলাফল, কী বাকি

### 01 — Rufus Orchestrator (সমন্বয়)
- **যাচাই:** Phase 0–29-এর ডক সম্পূর্ণ; gate G5–G29 ডক-ভিত্তিতে শেষ; ব্যবহারকারীর অনুমোদন লাগে শুধু G29 (পাওয়া গেছে), G46, G72, G82, G86।
- **ফল:** সমন্বয় ঠিক আছে; ২০টি agent-এর কাজে overlap নেই।
- **বাকি:** Group 1–3 ও 5+-এর সঙ্গে overlap মেলানো; `production-ready-report.md`-এর test সংখ্যা হালনাগাদ।

### 02 — Product
- **যাচাই:** পণ্যের সংজ্ঞা (GPLv3 1:1 port, Rust-only, native GUI, free forever), ৩ persona + ১ segment, ১০ user story, positioning — সব PRD/Phase 6-এর সঙ্গে মিলেছে।
- **বাকি:** PRD Draft → চূড়ান্ত; F-11 (update/telemetry FR), F-12 (settings-এর জায়গা) খোলা।

### 03 — UX Research
- **যাচাই:** ৩-ক্লিক flow, ভুল-ডিস্ক flow (একটাই safety gate `is_safe_target`), ISO verify flow — কোডে আছে; Figma ৮ screen আছে; KB-UI-01–23 audit আছে।
- **বাকি:** নতুন ব্যবহারকারীর test (Phase 67), KB-UI-07 আংশিক খোলা, বাংলা UI-র ব্যবহারকারী test (Phase 69)।

### 04 — PRD (Traceability)
- **যাচাই:** FR-01–FR-40 ও NFR-01–NFR-14 — প্রতিটার কোডে অবস্থা মেলানো হয়েছে (পূর্ণ টেবিল: `group-4/04-prd-traceability.md`)। বেশিরভাগ FR-এ কোড আছে; FR-13/FR-32 আংশিক, FR-40 আংশিক।
- **ফাঁক:** (১) FR-13 UEFI:NTFS আংশিক; (২) PRD এখনো Draft — Phase 7/8/9 শেষ হওয়ার পরও "PENDING" নোট আছে; (৩) F-10/F-11/F-12 খোলা।

### 05 — Planning
- **যাচাই:** Phase 4 timeline (~২৯০ দিন, ১৪ মাস) — ডক-ভিত্তিতে Phase 0–29 শেষ, M1/M2 পাস। কোড plan-এর চেয়ে এগিয়ে (workspace, ৩ crate, ৪২৮ test) — কিন্তু Phase 30–49-এর আলাদা প্রতিবেদন লেখা হয়নি।
- **বাকি:** Phase 30–32 spike-এর সিদ্ধান্ত ডক হিসেবে লেখা; timeline আবার হিসাব করা (critical path: G46 real-disk write, Phase 65 VM boot test)।

### 06 — Budget
- **যাচাই:** মোট নগদ খরচ **০ টাকা** — কিছু কেনা হয়নি। Signing/domain/hosting/Apple Developer — সব free বিকল্পেই আছে।
- **বাকি:** SignPath free-র দাবি যাচাই হয়নি (Phase 72); GitHub repo এখনো নেই, তাই free CI/Pages/Releases এখনো ব্যবহার হচ্ছে না।

### 07 — Competitor Research
- **যাচাই (web search, 2026-12-24):** Rufus **4.16** (17 Nov 2026, ১.৯ MB), Ventoy **1.1.19** (4 Dec 2026, bug-fix only), balenaEtcher **2.1.12** (7 Dec 2026, rebrand reskin, Win installer ২৬১ MB) — Phase 5-এর তথ্যের সঙ্গে **সব মিলেছে**।
- **নতুন তথ্য:** Rufus 4.16-এ AMI NTFS driver workaround + GRUB 2.16; Ventoy 1.1.19-এ নতুন feature নেই; UNetbootin/Win32 DI এখনো থেমে আছে।
- **সিদ্ধান্ত:** Phase 5 হালনাগাদ — কোনো বদল লাগবে না; GO বহাল।

### 08 — Pricing Research
- **যাচাই:** মূল ৫ টুল free বহাল; paid শুধু পাশের বিভাগে (PowerISO $39.95, WinToUSB Pro $29.95, AOMEI Pro $49.95/বছর); KalaBoot free forever বহাল।
- **বাকি:** AOMEI lifetime দামে উৎসভেদ ($59.95 বনাম $69.95); WinToUSB-র দাম আবার যাচাই হয়নি; SignPath যাচাই বাকি।

### 09 — Success Metrics
- **যাচাই:** ১৮টি metric-র লক্ষ্য ঠিক আছে; মাপা ফল এখনো নেই — এটাই সঠিক অবস্থা (G8-এর শর্ত)। আংশিক মাপা: M2 (Linux binary GUI ৩৬০ KB, CLI ৮৮৪ KB — লক্ষ্যের নিচে), M4/M5/M6 কোড-স্তরে আছে।
- **বাকি:** M1/M7/S1/S2/S7 — Phase 65/67-এ মাপা হবে; Windows .exe মাপা হয়নি।

### 10 — Go/No-Go
- **যাচাই:** GO-এর ৫ কারণ এখনো সত্য; ৩ শর্তের মধ্যে C1 আংশিক, C2/C3 বহাল; ৫ থামার শর্তের কোনোটাই ঘটেনি।
- **সিদ্ধান্ত:** **GO বহাল — শর্তসহ।**

### 11 — Design System
- **যাচাই:** Token একটাই উৎস (`design-tokens.md`); layout সংখ্যা (700 px frame, 54 px field, 60 px START, 46 px progress, radius 3 px) spec-এ আছে; `theme.rs`-এ border 3:1 test পাস।
- **বাকি:** workspace version (0.1.0) বনাম UI version (v1.0.0)-এর অমিল যাচাই; নেটিভ ফন্ট চূড়ান্ত নয়; KB-UI-07 আংশিক খোলা।

### 12 — Prototype / UI-UX
- **যাচাই:** Figma ৮ screen আছে; অনুমোদিত ছবি ৩টি আছে; UI approval পাওয়া গেছে; KB-UI-01–23 audit আছে; ঠিক হওয়া issue-গুলো (KB-UI-01/02/09/16/17/19) নথিভুক্ত।
- **বাকি:** Figma prototype flow বনাম আসল GUI flow মেলানো (Phase 50–57); KB-UI-13 (ফুটারে ভুল WCAG দাবি) বিল্ডে না করা।

### 13 — Color Design & Color Intelligence
- **যাচাই:** `#0B6E2F` সাদা লেখায় 6.39:1 (AA পাস); OKLCH ১১-ধাপ scale; semantic token সব AA পাস; নিষিদ্ধ সবুজের তালিকা নথিভুক্ত।
- **ফাঁক (সৎভাবে):** **অনুমোদিত ছবিগুলোতেই নিষিদ্ধ সবুজ আছে** (final প্রগ্রেস `#00BD23`, START `#239654` ইত্যাদি) — টোকেনই চূড়ান্ত, ছবি নয়; বিল্ডে ছবির রঙ কপি করা যাবে না।

### 14 — Accessibility
- **যাচাই:** WCAG 2.2 gate — সব রঙ-জোড়া পাস (19.80:1 থেকে 3.9:1); `windows::uia` পূর্ণ UIA provider (১,৪৯৫ লাইন); APCA গেট নয়, সম্পূরক মাত্র।
- **বাকি:** Keyboard-only + NVDA test (Phase 68); focus indicator-এর বাস্তব যাচাই; বাংলা UI-র contrast যাচাই (Phase 69)।

### 15 — Spike NTFS
- **যাচাই:** সিদ্ধান্ত নথিভুক্ত — native Rust NTFS writer নেই; OS format path (`format.com`) আছে; UEFI:NTFS split (64 MiB FAT32 ESP) আছে; VDS পথ আছে।
- **ফাঁক (সবচেয়ে বড়):** (১) split-এ `data_ntfs_formatted: false` — data partition format হয় না; (২) `bootloader_present: false` — `uefi-ntfs.img` bundle করা হয়নি; (৩) split → OS format → ISO copy chain কোথাও বাঁধা নেই; (৪) Phase 31 spike-এর আলাদা ডক নেই; (৫) Windows-এ পরীক্ষা হয়নি।

### 16 — Spike Windows API
- **যাচাই:** Rufus 30/30 `.c` ফাইল port করা (audit-এর দাবি); আসল API call আছে (SetupDi, VDS COM, FormatEx, WinVerifyTrust, WinHTTP); non-test কোডে কোনো `todo!`/`unimplemented!` নেই।
- **ফাঁক:** non-Windows stub শুধু platform gate (নকশা অনুযায়ী); Windows-এ আসল চালানো হয়নি; clippy-তে 152 warning (dead_code বেশি); Phase 32 spike-এর ডক নেই।

### 17 — Build
- **যাচাই:** workspace (৩ crate, resolver 2, GPL-3.0-only, LTO); `cargo test --workspace` ৪২৮ পাস, ০ ফেল; মোট ~৭০,১৭৪ লাইন; Linux binary GUI ৩৬০ KB / CLI ৮৮৪ KB।
- **ফাঁক:** CI GitHub-এ চলেনি (repo-ই নেই); Windows build মাপা হয়নি; `cargo audit` চালানো যায়নি; clippy warning-এর সংখ্যায় রিপোর্টভেদে অমিল (152 বনাম 0)।

### 18 — Architect
- **যাচাই:** তিন স্তর, dependency দিক সঠিক (CLI → core, windows → core, core → কেউ নয়); safety-র একটাই gate (`is_safe_target`); shared core একটাই, macOS/Linux পরে।
- **বাকি:** NTFS chain-এর owner ঠিক করা (Phase 59); F-11/F-12 সিদ্ধান্ত (Phase 14); Phase 32 spike-এর ডক।

### 19 — Rust Core
- **যাচাই:** **core-এ কোনো GUI dependency নেই — নিশ্চিত** (deps: thiserror/sha2/flate2/rsa + windows crate API-মাত্র; `CreateWindow`/`MessageBox`-এর ব্যবহার নেই; কোনো egui/iced/tauri নেই)। Core API সম্পূর্ণ (৩৮ মডিউল, FR-02–FR-34-এর মূল API); core test ৩৪৬ পাস; fixture ISO-তে crash-safety test আছে।
- **বাকি:** dead_code API-র call graph যাচাই; fuzzing (Phase 66)।

### 20 — CLI
- **যাচাই:** **CLI core-কেই ডাকে — নিশ্চিত** (list/verify/write — সব core API; CLI-তে নিজের কোনো disk/ISO লজিক নেই)। `--yes` + `is_safe_target` — দুটোই লাগে; system disk `--yes` দিলেও লেখা হয় না। CLI test ৫ পাস।
- **বাকি:** CLI-তে progress দেখানোর wiring যাচাই; Windows-এ CLI চালানো হয়নি; বাংলা help/error বার্তা (Phase 69)।

---

## এই run-এ পাওয়া অমিল (সৎভাবে)

| # | অমিল | বিবরণ |
|---|---|---|
| 1 | `production-ready-report.md`-এ test সংখ্যা **৮৩**, বর্তমান **৪২৮** | ওই রিপোর্ট পুরনো ধাপের সংখ্যা ধরে রেখেছে; হালনাগাদ করতে হবে |
| 2 | PRD এখনো "Draft", Phase 7/8/9 "PENDING" লেখা | Phase 7/8/9 শেষ (2026-12-24) — PRD finalization pass বাকি; Phase 11–19 ডকের §৯-এর O-01–O-03 এখন বন্ধ করা যায় |
| 3 | অনুমোদিত UI ছবিতে নিষিদ্ধ সবুজ | ছবির পিক্সেল-রঙ আর token-এর অমিল — টোকেনই চূড়ান্ত |
| 4 | Clippy warning-এর সংখ্যায় রিপোর্টভেদে অমিল | audit-এ 152 warning, production-ready-report-এ `-- -D warnings` পাস — কোন flag-এ কী চালানো হয়েছে, মেলাতে হবে |
| 5 | Cargo version (0.1.0) বনাম UI version (v1.0.0) | দুটোর মিল যাচাই হয়নি |
| 6 | Code plan-এর চেয়ে এগিয়ে, কিন্তু Phase 30–32 spike-এর ডক নেই | NTFS ও GUI framework সিদ্ধান্ত শুধু কোডের comment-এ; লিখিত spike ডক বাকি |

## সবচেয়ে বড় বাকি কাজ (পরের run-এর জন্য)

1. **FR-13 (UEFI:NTFS) সম্পূর্ণ করা** — split → OS format → ISO copy chain বাঁধা + `uefi-ntfs.img`-এর সিদ্ধান্ত (Phase 31 Go/No-Go লিখিতভাবে)।
2. **PRD finalization pass** — Phase 7/8/9 + GPLv3 সিদ্ধান্ত PRD-তে বাঁধা, Draft → চূড়ান্ত।
3. **Windows-এ আসল যাচাই** — GUI চালানো, disk enumeration, format, DD write (G46 অনুমোদন সাপেক্ষে, শুধু VM/test disk), VM boot test (Phase 65)।
4. **GitHub repo + CI চালানো** — public repo না থাকলে free CI/Pages/Releases ব্যবহার হচ্ছে না।
5. **`production-ready-report.md` হালনাগাদ** — test সংখ্যা ৮৩ → ৪২৮।

## ফাইল

প্রতিটা agent-এর নোট: `docs/100-agents-run/group-4/01-rufus-orchestrator.md` থেকে `20-cli.md` পর্যন্ত (২০টি ফাইল)।
