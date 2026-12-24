# KalaBoot — সম্পূর্ণ UI/UX অডিট ও রানটাইম যাচাই প্রতিবেদন (২য় অডিট)

**তারিখ:** 2026-12-24
**কাজের জায়গা:** `~/workspace/kalaboot`
**অডিটের ধরন:** শুধু অডিট ও যাচাই। কোনো রিডিজাইন, রং/প্যালেট/ব্র্যান্ড/লেআউট/টাইপোগ্রাফি পরিবর্তন, কোড পরিবর্তন বা ফিক্স করা হয়নি।
**প্রতিবেদনের ভাষা:** বাংলা।
**আগের অডিট:** `docs/ui-ux-audit-report.md` (2026-12-23, KB-UI-01–09) এবং `docs/color-skills-report.md` — এই প্রতিবেদনে আগের issue-গুলো নতুন করে যাচাই করা হয়েছে, copy-paste করা হয়নি।

## সারসংক্ষেপ — প্রথমে উত্তর

- **নেটিভ KalaBoot অ্যাপ এখনো তৈরি হয়নি।** `~/workspace/kalaboot/crates/`-এ ০টি ফাইল (শুধু ৩টি খালি `src/` ডিরেক্টরি), কোনো `Cargo.toml` নেই, `cargo`/`rustc` এই VM-এ নেই (`command not found`)। তাই আসল অ্যাপ চালিয়ে দেখা (Phase 12) **BLOCKED** — কোনো রানটাইম ফলাফল বানানো হয়নি।
- **মোট ইনস্টল করা স্কিল: ৫২টি** — সবগুলোর SKILL.md পড়া হয়েছে। আগের অডিটে ছিল ১৮টি (শুধু রঙ); এখন frontend/UI/ডিজাইন-সিস্টেম/অ্যাক্সেসিবিলিটি/মোশন/টেস্টিং স্কিল যোগ হয়েছে। তবু **টাইপোগ্রাফি ও রেসপন্সিভের কোনো বিশেষজ্ঞ স্কিল নেই**।
- **সবচেয়ে গুরুতর নতুন পাওয়া:** তিনটি অনুমোদিত ছবি (final/dark/white) **একই UI-এর তিনটি থিম নয় — তিনটি আলাদা ডিজাইন** (আলাদা লেআউট, আলাদা ফিল্ড, আলাদা বোতাম, আলাদা ভার্সন নম্বর)। Dark/White "থিম বদল" বলা যায় না।
- **আগের ৪টি HIGH issue-র মধ্যে ৩টি অনুমোদিত ছবিতে এখনো আছে** (KB-UI-01, 02, 03), যদিও Figma space-এর সোর্সে 01/02-এর লেআউট ঠিক করা হয়েছে — **ছবি ও Figma এখন out of sync**।
- **নতুন পাওয়া:** ফাইনাল ছবির START বোতামের সাদা লেখার কনট্রাস্টও ফেল (৩.৭৮:১), White মোডের START বোতামও ফেল (৩.৯৭:১) — অথচ White ছবির ফুটারে "WCAG 2.2 AA" দাবি লেখা।
- **কোনো স্ক্রিন/ওয়ার্কফ্লোকে শুধু স্ট্যাটিক পরীক্ষার ভিত্তিতে PASS দেওয়া হয়নি।**

---

## Phase 1 — স্কিল আবিষ্কার ও ব্যবহারের প্রতিবেদন

**মোট ইনস্টল করা স্কিল: ৫২ | মোট পরীক্ষা করা: ৫২ | সবগুলোর SKILL.md পড়া হয়েছে, frontmatter `name` ফোল্ডারের নামের সঙ্গে মিলেছে (৫২/৫২)। `skills-lock.json` (version 2) ৫২টি স্কিলকেই কভার করে, সবগুলোর `sourceType: github`। কোনো স্কিল চালানো/স্ক্রিপ্ট রান করা হয়নি — এই ধাপে "ব্যবহার" = "SKILL.md পড়া হয়েছে"।**

### ফেজভিত্তিক গণনা (প্রাথমিক ফেজ)

| ফেজ | সংখ্যা | স্কিল |
|---|---|---|
| color | ১৯ | algorithmic-color-palette, better-colors, brand-color-psychology, build-color-palette, color-expert, color-management, color-ops, color-palette, color-palette-builder, color-palette-extractor, color-scale, color-system, color-system-design, color-theory, oklch-color-space, oklch-skill, status-colors-and-errors, taste-color, ux-color |
| accessibility | ১০ | apca-contrast, color-accessibility-expert, color-contrast, contrast-master, leonardo-colors, manage-color-contrast, wcag-audit-perceivable-color-blindness, wcag-audit-perceivable-color-contrast, wcag-color-contrast, wcag-contrast |
| visual | ৬ | critique-color, frontend-design, frontend-ui-engineering, hallmark, impeccable, ui-ux-pro-max |
| theme | ৫ | color-mode-and-theme, design-system, design-token, design-tokens, theme-factory |
| motion | ২ | color-motion, vercel-react-view-transitions |
| interaction | ২ | apple-design, emil-design-eng |
| workflow | ২ | shadcn, vercel-composition-patterns |
| runtime | ২ | vercel-react-best-practices, webapp-testing |
| regression | ২ | design-token-audit, web-design-guidelines |
| **typography** | **০** | **কোনো বিশেষজ্ঞ স্কিল নেই** |
| **responsive** | **০** | **কোনো বিশেষজ্ঞ স্কিল নেই** |

ক্যাটাগরি: color ২০, frontend-UI ১২, accessibility ১০, design-system ৫, motion ২, other ২ (brand-guidelines, canvas-design), testing ১। স্ক্রিপ্টযুক্ত স্কিল ১২টি (মোট ৮৮টি কোড ফাইল), বাকি ৪০টি শুধু নির্দেশনা।

### সম্পূর্ণ স্কিল টেবিল (৫২টি)

| # | স্কিল | সোর্স রেপো (lock) | ক্যাটাগরি | সক্ষমতা (এক লাইনে) | অডিট ফেজ |
|---|---|---|---|---|---|
| 1 | algorithmic-color-palette | dembrandt/dembrandt-skills | color | ১–২টি ব্র্যান্ড রঙ থেকে সম্পূর্ণ UI প্যালেট | color |
| 2 | apca-contrast | thrillmade/thrill-skills | accessibility | APCA Lc দিয়ে টেক্সট-অন-সারফেস কনট্রাস্ট | accessibility |
| 3 | apple-design | emilkowalski/skills | frontend-UI | Apple-ধাঁচের জেসচার UI, স্প্রিং অ্যানিমেশন, reduced-motion | interaction |
| 4 | better-colors | jakubkrehel/skills | color | প্যালেট/টোকেন/কনট্রাস্ট পরিমাপ | color |
| 5 | brand-color-psychology | mike-coulbourn/claude-vibes | color | ব্র্যান্ড রঙের মনস্তত্ত্ব, ৬০-৩০-১০ | color |
| 6 | brand-guidelines | anthropics/skills | other | Anthropic-এর ব্র্যান্ড রঙ/টাইপোগ্রাফি — KalaBoot-এর ব্র্যান্ড নয় | visual |
| 7 | build-color-palette | gnurio/refactoring-ui-plugin | color | ৮–১০ গ্রে, ৫–১০ প্রাইমারি/অ্যাকসেন্ট শেডের প্যালেট | color |
| 8 | canvas-design | anthropics/skills | other | .png/.pdf স্ট্যাটিক আর্ট/পোস্টার — UI নয় | visual |
| 9 | color-accessibility-expert | vosslab/vosslab-skills | accessibility | WCAG কনট্রাস্ট ব্যর্থতা শনাক্ত, hue-preserving ফিক্স; ১২টি .py | accessibility |
| 10 | color-contrast | dylantarre/design-system-skills | accessibility | WCAG 2.1 কনট্রাস্ট যাচাই, AA/AAA জোড়া | accessibility |
| 11 | color-expert | meodai/skill.color-expert | color | রঙের বিশ্বকোষ: থিওরি, স্পেস, রূপান্তর, অ্যাক্সেসিবিলিটি | color |
| 12 | color-management | magnus919/agent-skills | color | ICC প্রোফাইল, গ্যামুট, রূপান্তর; ৭টি .py | color |
| 13 | color-mode-and-theme | dembrandt/dembrandt-skills | color | লাইট/ডার্ক/উভয় মোড ও থিম সিলেক্টর | theme |
| 14 | color-motion | iart-ai/motion-design-skills | motion | মোশন পিসের রঙ, গ্রেডিয়েন্ট, OKLCH ইন্টারপোলেশন | motion |
| 15 | color-ops | 0xDarkMatter/claude-mods | color | ডেভেলপারদের রঙ: স্পেস, কনট্রাস্ট, প্যালেট, টোকেন; ৪টি .js | color |
| 16 | color-palette | jezweb/claude-skills | color | এক ব্র্যান্ড hex থেকে ১১-শেড স্কেল (৫০–৯৫০) | color |
| 17 | color-palette-builder | skillmedev/brand-visual-identity | color | অ্যাঙ্কর রঙ থেকে অ্যাক্সেসিবল প্যালেট, ৯-ধাপ টোনাল স্কেল | color |
| 18 | color-palette-extractor | onewave-ai/claude-skills | color | ছবি/ডিজাইন থেকে প্যালেট বের করা | color |
| 19 | color-scale | dylantarre/design-system-skills | color | OKLCH ১১-ধাপ প্যালেট; algorithm.ts | color |
| 20 | color-system | owl-listener/designer-skills | color | প্রোডাক্ট কালার সিস্টেম: টোনাল স্কেল, সিম্যান্টিক রোল | color |
| 21 | color-system-design | jacob-balslev/skills | color | কালার সিস্টেম ডিজাইন রাউটিং-সারাংশ (~৫৩,২০০ অক্ষর) | color |
| 22 | color-theory | flitzrrr/frontend-design-skills | color | কালার মডেল, হারমনি, মনস্তত্ত্ব, ৬০-৩০-১০, WCAG | color |
| 23 | contrast-master | community-access/accessibility-agents | accessibility | কনট্রাস্ট, থিম, নন-টেক্সট কনট্রাস্ট, color-only অর্থ | accessibility |
| 24 | critique-color | owl-listener/designer-skills | color | রেন্ডার করা স্ক্রিনের রঙের সমালোচনা | visual |
| 25 | design-system | oakoss/agent-skills | design-system | স্কেলেবল ডিজাইন সিস্টেম: টোকেন, থিমিং, কম্পোনেন্ট | theme |
| 26 | design-token | owl-listener/designer-skills | design-system | টোকেন সংজ্ঞা/নামকরণ/ব্যবহার | theme |
| 27 | design-token-audit | owl-listener/designer-skills | design-system | টোকেন কভারেজ/ড্রিফট/হার্ড-কোডেড মান অডিট | regression |
| 28 | design-tokens | julianoczkowski/designer-skills | design-system | টোকেন ফাইল (CSS/Tailwind), লাইট+ডার্ক | theme |
| 29 | emil-design-eng | emilkowalski/skills | frontend-UI | প্রেস/হোভার স্টেট, পপওভার, টুলটিপ টাইমিং, ট্রানজিশন | interaction |
| 30 | frontend-design | anthropics/skills | frontend-UI | স্বতন্ত্র ভিজ্যুয়াল দিকনির্দেশনা, টাইপোগ্রাফি | visual |
| 31 | frontend-ui-engineering | addyosmani/agent-skills | frontend-UI | প্রোডাকশন-মানের অ্যাক্সেসিবল, রেসপন্সিভ UI | visual |
| 32 | hallmark | nutlope/hallmark (lock-এ pbakaus/impeccable লেখা — যাচাইয়ে অসঙ্গতি, নিচে দেখুন) | frontend-UI | নতুন ওয়েবসাইট/পেজ ডিজাইন; ১৫টি .mjs | visual |
| 33 | impeccable | pbakaus/impeccable | frontend-UI | ফ্রন্টএন্ড ডিজাইন/অডিট/পলিশ/অ্যানিমেট; ৫টি .js | visual |
| 34 | leonardo-colors | adobe/leonardo | color | Leonardo দিয়ে অ্যাক্সেসিবল থিম, WCAG যাচাই | accessibility |
| 35 | manage-color-contrast | gnurio/refactoring-ui-plugin | accessibility | WCAG AA অ্যাক্সেসিবিলিটি ও পাঠযোগ্যতা | accessibility |
| 36 | oklch-color-space | thrillmade/thrill-skills | color | OKLCH প্রিমিটিভ, hue নামকরণ, গ্যামুট ম্যাপিং | color |
| 37 | oklch-skill | jakubkrehel/oklch-skill | color | OKLCH রূপান্তর/প্যালেট/কনট্রাস্ট/গ্যামুট | color |
| 38 | shadcn | shadcn-ui/ui | frontend-UI | shadcn কম্পোনেন্ট/প্রজেক্ট (React) | workflow |
| 39 | status-colors-and-errors | dembrandt/dembrandt-skills | color | অল্প সিম্যান্টিক রঙ, সমাধানসহ এরর স্টেট | color |
| 40 | taste-color | madebymustafa/design-taste | color | OKLCH প্যালেট, ৬০-৩০-১০, এক-অ্যাকসেন্ট, WCAG 2.2 | color |
| 41 | theme-factory | anthropics/skills | design-system | আর্টিফ্যাক্টে ১০টি প্রিসেট থিম প্রয়োগ | theme |
| 42 | ui-ux-pro-max | nextlevelbuilder/ui-ux-pro-max-skill | frontend-UI | UI/UX বুদ্ধিমত্তা, ৮০টি স্টাইল; ৩৬টি স্ক্রিপ্ট | visual |
| 43 | ux-color | uxcel-lab/product-skills | color | প্রোডাক্ট প্যালেট/সিস্টেম ডিজাইন/সমালোচনা | color |
| 44 | vercel-composition-patterns | vercel-labs/agent-skills | frontend-UI | React কম্পোজিশন প্যাটার্ন | workflow |
| 45 | vercel-react-best-practices | vercel-labs/agent-skills | frontend-UI | React/Next.js পারফরম্যান্স নির্দেশিকা | runtime |
| 46 | vercel-react-view-transitions | vercel-labs/agent-skills | motion | View Transition API অ্যানিমেশন | motion |
| 47 | wcag-audit-perceivable-color-blindness | Jkense/agent-skills-wcag | accessibility | কালার-ব্লাইন্ডনেস সিমুলেশন; simulate.js | accessibility |
| 48 | wcag-audit-perceivable-color-contrast | Jkense/agent-skills-wcag | accessibility | WCAG কনট্রাস্ট হিসাব; calculate.js | accessibility |
| 49 | wcag-color-contrast | testland/qa | accessibility | WCAG 2.2 রেশিও (৪.৫:১, ৩:১), বাল্ক চেক | accessibility |
| 50 | wcag-contrast | thrillmade/thrill-skills | accessibility | WCAG 2.2 AA — APCA-চালিত জেনারেশনের ঐচ্ছিক ক্রস-চেক | accessibility |
| 51 | web-design-guidelines | vercel-labs/agent-skills | frontend-UI | Web Interface Guidelines অনুযায়ী UI রিভিউ | regression |
| 52 | webapp-testing | anthropics/skills | testing | Playwright দিয়ে লোকাল ওয়েব অ্যাপ টেস্ট; with_server.py | runtime |

### ওভারল্যাপ / বিরোধ / অনুপলব্ধ

- **কনট্রাস্ট মডেলের বিরোধ:** thrillmade ত্রয়ী (apca-contrast, wcag-contrast, oklch-color-space) বলে APCA Lc-ই একমাত্র আবশ্যিক গেট, WCAG 2.2 AA ঐচ্ছিক ক্রস-চেক; প্রায় ১০টি স্কিল WCAG ৪.৫:১/৩:১-কেই গেট ধরে। KalaBoot-এর রেকর্ড করা সিদ্ধান্ত (WCAG 2.2) WCAG শিবিরের সঙ্গে মেলে — এই অডিটে **WCAG 2.2-কেই গেট ধরা হয়েছে**, APCA সম্পূরক হিসেবে উল্লেখ মাত্র।
- **ডুপ্লিকেশন:** প্যালেট জেনারেটর ~১১টি, কনট্রাস্ট চেকার ~১০টি, টোকেন স্কিল ৩টি + design-system। প্রাথমিক হিসেবে ব্যবহৃত: কনট্রাস্টে wcag-color-contrast + color-accessibility-expert-এর পদ্ধতি, প্যালেটে taste-color/color-palette, সমালোচনায় critique-color, থিমে color-mode-and-theme + design-token।
- **hallmark সোর্স অসঙ্গতি:** lock-এ hallmark-এর সোর্স pbakaus/impeccable লেখা, কিন্তু আসল hallmark রেপো nutlope/hallmark; install হয়েছে sparse-clone copy দিয়ে (2026-12-24)। Lock এন্ট্রি যাচাই করা উচিত — UNVERIFIED।
- **color-contrast overwrite:** SKILL.md-গুলোতে overwrite-সংক্রান্ত নিয়ম পাওয়া যায়নি; আগের রিপোর্টের দাবি (mgifford → dylantarre) এই অডিটে SKILL.md থেকে পুনঃযাচাই হয়নি — UNVERIFIED।
- **স্ট্যাকের অমিল:** ২২টি স্কিল Tailwind/CSS/React-ভিত্তিক; vercel-react-* ও shadcn React/Next.js-মাত্র; webapp-testing Playwright দিয়ে শুধু ওয়েব অ্যাপ টেস্ট করে — **নেটিভ Rust GUI টেস্ট করতে পারে না**। কোনো স্কিলে Win32/WinUI/GTK/Rust GUI-এর উল্লেখ নেই। brand-guidelines Anthropic-ব্র্যান্ড-মাত্র; canvas-design পোস্টার/আর্টের জন্য; theme-factory স্লাইড/ডক আর্টিফ্যাক্টের জন্য।
- **hallmark ব্যবহারের সীমা:** "বিদ্যমান ডিজাইনে কখনো ব্যবহার করবে না, যদি না ব্যবহারকারী Hallmark-এর নাম নেয়" — KalaBoot-এর UI অনুমোদিত বিদ্যমান ডিজাইন, তাই hallmark দিয়ে বিদ্যমান UI অডিট করা হয়নি।
- **অনুপস্থিত স্কিলের রেফারেন্স:** color-system → dark-mode-design/data-visualization/theming-system (নেই); critique-color → accessibility-audit (নেই); design-token → theming-system (নেই)।
- **ব্যবহৃত হয়নি (এই অডিটে):** color-palette-extractor (ছবি থেকে প্যালেট বের করার প্রয়োজন পড়েনি — পিক্সেল স্যাম্পল PIL দিয়ে করা হয়েছে), color-management (ICC/ক্যালিব্রেশন — ডেস্কটপ অ্যাপ UI-তে প্রযোজ্য নয়), color-motion/vercel-react-view-transitions (মোশন স্পেসিফিকেশন নেই), shadcn/vercel-composition-patterns (React-মাত্র), brand-guidelines/canvas-design (ভুল ব্র্যান্ড/মাধ্যম)।

---

## Phase 2 — সম্পূর্ণ UI ইনভেন্টরি

### স্ক্রিন/উইন্ডো (৬টি, Figma space `kalaboot-figma-ui`)

| # | স্ক্রিন | উৎস |
|---|---|---|
| 1 | Windows 11 মূল স্ক্রিন | Figma Step 1, screenshot1_en.png, kalaboot-final-ui-approved.webp |
| 2 | Ubuntu 22.04 স্ক্রিন | Figma Step 2, screenshot2_en.png |
| 3 | Download ISO ডায়ালগ | Figma Step 3, screenshot3_en.png |
| 4 | Windows User Experience ডায়ালগ | Figma Step 4, screenshot4_en.png |
| 5 | Debian checksum ডায়ালগ | Figma Step 5, screenshot5_en.png |
| 6 | WARNING ডায়ালগ (START নিশ্চিতকরণ) | Figma Step 6, Rufus 4.6.2208 স্ক্রিনশট-ভিত্তিক |

`space.json`-এর বিবরণে এখনো "five screens" লেখা — **stale** (আসলে ৬টি)।

### কম্পোনেন্ট ইনভেন্টরি

- **মূল উইন্ডো (Step 1):** কাক লোগো, "KalaBoot — Bootable USB Creator", মিনিমাইজ/ম্যাক্সিমাইজ/বন্ধ; Device, Boot selection + সবুজ ✓ ব্যাজ, SELECT (split, ▼ অংশসহ), Image option, Partition scheme + Target system (পাশাপাশি, Target-এ `?` আইকন), "Show advanced drive properties" টগল; Volume label, File system, Cluster size, "Hide advanced format options", Quick format / extended label / bad blocks চেকবক্স, "1 pass" ড্রপডাউন; আয়তাকার প্রগ্রেস বার, START/CANCEL, ৪টি ছোট আইকন (গ্লোব/তথ্য/সেটিংস/লগ), স্ট্যাটাস বার (ফাইলের পথ + টাইমার)।
- **Step 2 অতিরিক্ত:** Persistent partition slider + সংখ্যা + GB ড্রপডাউন, "List USB Hard Drives", "Add fixes for old BIOSes", "Use Rufus MBR with BIOS ID 0x80 (Default)"।
- **Step 3:** ৫টি ড্রপডাউন + "Download using a browser" + Download/Back।
- **Step 4:** ৫টি চেকবক্স + OK/Cancel।
- **Step 5:** MD5/SHA1/SHA256 ক্ষেত্র + "Checksum copied" বার্তা + OK।
- **Step 6:** হলুদ warning triangle, "WARNING: ALL DATA ON DEVICE 'technical junaid USB (E:) [64 GB]' WILL BE DESTROYED…" + OK/Cancel/✕/Esc; পেছনে dim করা মূল উইন্ডো। Title bar-এ "KalaBoot" (Rufus নয়)।
- **Figma টোকেন (সোর্স থেকে):** `--kb-field-height:54px`, `--kb-start-height:60px`, `--kb-progress-height:46px`, `--kb-progress-radius:3px`, `--kb-frame-width:700px`, `--kb-focus:#005FCC` / `#4DA3FF`, `--kb-warning:#FFC400` / `--kb-on-warning:#111111`, `--kb-green:#0B6E2F` (দুই থিমেই)।
- **নেই / পাওয়া যায়নি:** Settings স্ক্রিন, About ডায়ালগ, Help পেজ, Onboarding, টোস্ট/নোটিফিকেশন, ভুল-ডিস্ক সতর্কতা স্ক্রিন, স্বয়ংক্রিয় ISO SHA-256 যাচাইয়ের স্ক্রিন — NOT TESTED।

**মোট গণনা:** ৬ স্ক্রিন, ১ মূল উইন্ডো + ৩ ডায়ালগ + ১ WARNING মোডাল, ~৪৫টি কম্পোনেন্ট (দৃশ্যমান)।

---

## Phase 3 — ভিজ্যুয়াল ডিজাইন ও UI গুণমান অডিট

| বিষয় | ফলাফল | স্ট্যাটাস |
|---|---|---|
| সামগ্রিক ভিজ্যুয়াল গুণমান (final ছবি) | কালো থিম, স্পষ্ট হায়ারার্কি, Rufus-লেআউট; কিন্তু ২টি HIGH লেআউট ত্রুটি (KB-UI-01/02) এখনো আছে | FAIL |
| অ্যালাইনমেন্ট (final) | বেশিরভাগ ফিল্ড গ্রিডে; "Hide advanced format options" ও "1 pass" গ্রিড ভেঙেছে | FAIL |
| স্পেসিং/প্যাডিং | সেকশনের ফাঁক মোটামুটি সমান; Volume label/Cluster size সারি বনাম File system/1 pass সারির ব্যবধান অসামঞ্জস্যপূর্ণ | SUGGESTION |
| কম্পোনেন্টের আকার | ফিল্ড 54px, START 60px, প্রগ্রেস 46px (Figma টোকেন) — দাবি অনুযায়ী | UNVERIFIED (নেটিভে মাপা হয়নি) |
| প্রগ্রেস বার (final) | আয়তাকার, full-round নয় — নির্দেশ মানা হয়েছে; কিন্তু বারের দুই প্রান্ত থেকে পাতলা রেখা বাইরে বেরিয়ে গেছে (KB-UI-16) | FAIL (LOW) |
| প্রগ্রেস বার (dark/white ছবি) | **গোলাকার কোণ** — final/Figma-র আয়তাকার নির্দেশের সঙ্গে মেলে না | FAIL |
| সাদা জায়গা/ঘনত্ব | Tall উইন্ডোতে যথেষ্ট জায়গা (final) | PASS (দৃশ্যমান) |
| ডিজাইন ধারাবাহিকতা | **তিনটি ছবি তিনটি আলাদা ডিজাইন** — dark/white ছবি final-এর থিম নয় (KB-UI-11) | FAIL (HIGH) |
| Dark/White ছবির লেআউট | dark-এ label-left লেআউট, ফিল্ড ছোট, ডানে বিশাল ফাঁকা; white-এ ফিল্ডের প্রস্থ অসমান, ডান প্রান্ত ragged | FAIL |

## Phase 4 — সম্পূর্ণ রঙের অডিট

### কনট্রাস্ট হিসাব (Python, WCAG relative luminance; এই অডিটে নতুন করে হিসাব করা)

| জোড়া | কনট্রাস্ট | WCAG 2.2 |
|---|---|---|
| সাদা / কালো `#000000` | 21.00:1 | AAA পাস |
| সাদা / `#0D0D0D` | 19.44:1 | AAA পাস |
| সাদা / `#0A0A0A` | 19.80:1 | AAA পাস |
| সাদা / গাঢ় সবুজ `#0B6E2F` | **6.39:1** | AA পাস (4.5:1), AAA নয় |
| কালো / `#0B6E2F` | 3.29:1 | সাধারণ লেখায় ফেল |
| সাদা / উজ্জ্বল সবুজ `#00BD23` (final প্রগ্রেস, পিক্সেল স্যাম্পল) | **2.53:1** | **AA ফেল** |
| সাদা / `#01BC21` (final প্রগ্রেস, dominant) | 2.56:1 | **AA ফেল** |
| সাদা / `#1A9E46` | 3.49:1 | AA ফেল |
| সাদা / `#15803D` | 5.02:1 | AA পাস |
| সাদা / `#166534` | 7.13:1 | AAA পাস |
| সাদা / `#22C55E` | 2.28:1 | AA ফেল |
| সাদা / START সবুজ `#239654` (final, পিক্সেল স্যাম্পল) | **3.78:1** | **AA ফেল — নতুন (KB-UI-10)** |
| সাদা / START সবুজ `#009439` (white mode, পিক্সেল স্যাম্পল) | **3.97:1** | **AA ফেল — নতুন (KB-UI-13)** |
| কালো / `#31FF7C` (dark START) | 15.73:1 | AAA পাস |
| সবুজ লেখা `#32FF81` / `#0F0F0F` (dark status) | 14.38:1 | AAA পাস |
| সাদা / `#06B025` (Rufus screenshot1 প্রগ্রেস) | 2.90:1 | AA ফেল — Rufus-এর নিজের বারও ফেল; KalaBoot final সেটি ঠিক করেনি |

### পিক্সেল স্যাম্পল (Python + PIL, এই অডিটে নতুন)

| ছবি | উপাদান | স্যাম্পল HEX |
|---|---|---|
| final (1344×1728) | ব্যাকগ্রাউন্ড | `#0D0D0D` / `#0E0E0E` |
| final | প্রগ্রেস ভরা অংশ | dominant `#01BC21` (5305 px), `#00BD23` (4678 px) |
| final | প্রগ্রেস খালি অংশ | `#111111` |
| final | START বোতাম | dominant `#229651` / `#219852`, রেঞ্জ `#219852`–`#269755` |
| dark (1920×1280) | ব্যাকগ্রাউন্ড | `#0F0F0D` / `#000000` |
| dark | প্রগ্রেস ভরা অংশ | dominant **`#2FFF7C`** (উজ্জ্বল সবুজ), মাঝ-ব্যান্ড `#1E7342`–`#227343` (gradient-সদৃশ shading) |
| dark | START বোতাম | dominant **`#31FF7C`**, লেখা কালো |
| white (1920×1280) | ব্যাকগ্রাউন্ড | `#FFFFFF` |
| white | প্রগ্রেস ভরা অংশ | dominant **`#009238`** |
| white | START বোতাম | `#018F37`–`#00953A`, লেখা সাদা |

**সিদ্ধান্ত:** অনুমোদিত `#0B6E2F` টোকেন ছবিগুলোর কোথাও নেই — final-এ প্রগ্রেস `#00BD23`, START `#239654`; dark-এ `#2FFF7C`/`#31FF7C`; white-এ `#009238`/`#009439`। তিন ছবিতে তিন রকম সবুজ। Figma space-এর সোর্সে টোকেন `#0B6E2F` আছে — **ছবি ও Figma টোকেনের অসঙ্গতি এখনো আছে**।

### অন্যান্য রঙের ফলাফল

- **হারমনি:** কালো + সাদা + এক সবুজ অ্যাকসেন্ট — সামঞ্জস্যপূর্ণ; 60-30-10 অনুযায়ী কালো প্রাধান্য — PASS (দৃশ্যমান)।
- **সিম্যান্টিক রঙ:** Figma সোর্সে একমাত্র সিম্যান্টিক টোকেন `--kb-warning:#FFC400`; `--kb-error`/`--kb-danger`/`--kb-success`/`--kb-info`/`--kb-disabled` — **০টি মিল** — KB-UI-05 এখনো খোলা।
- **টোনাল স্কেল:** Figma সোর্সে `oklch`/`tonal scale` — ০টি মিল; সব টোকেন flat hex — KB-UI-08 এখনো খোলা।
- **রঙ-অন্ধত্ব:** সফলতা শুধু সবুজ দিয়ে নয় — ✓ চিহ্ন ও % লেখা আছে — আংশিক নিরাপদ; সিমুলেশন স্ক্রিপ্ট চালানো হয়নি — UNVERIFIED।
- **গ্রেস্কেল:** সাদা/কালো 19:1+ — PASS।
- **APCA:** কোনো APCA স্কোর নথিভুক্ত নেই; APCA বনাম WCAG গেট বিরোধ অমীমাংসিত — UNVERIFIED (KB-UI-20)।

## Phase 5 — টাইপোগ্রাফি ও টেক্সট অডিট

- ফন্ট পরিবার: Figma-তে Segoe UI-ধাঁচের স্যান্স-সেরিফ; নেটিভ অ্যাপের ফন্ট নির্ধারিত নয় — UNVERIFIED। **টাইপোগ্রাফির কোনো বিশেষজ্ঞ স্কিল নেই** (frontend-design/apple-design-এ গৌণ উল্লেখ মাত্র)।
- হায়ারার্কি: শিরোনাম বড়-মোটা, লেবেল ছোট — স্পষ্ট — PASS (দৃশ্যমান)।
- লেবেলের অসামঞ্জস্য (তিন ছবিতে): `UEFI (non CSM)` (white, হাইফেন নেই) বনাম `UEFI (non-CSM)`; `(default)` (white, ছোট হাতের) বনাম `(Default)`; white-এ লেবেলে কোলন (`Device:`), অন্যগুলোতে নেই; white-এ শিরোনামে আন্ডারলাইন, অন্যগুলোতে নেই — KB-UI-15 (LOW)।
- লম্বা লেখা: ISO নাম final-এ আটে; ফোন-প্রস্থে ellipsis — KB-UI-07 আংশিক খোলা।
- লাইন হাইট/লেটার স্পেসিং: সংখ্যায় নথিভুক্ত নেই — NOT TESTED।

## Phase 6 — কম্পোনেন্ট ও ইন্টার‌্যাকশন অডিট

- **নিজে ইন্টার‌্যাক্ট করে যাচাই করা যায়নি** — এই অডিটে লাইভ ব্রাউজার/প্রোব টুল নেই; Figma ইন্টার‌্যাকশন দাবি (START → WARNING → প্রগ্রেস) বিল্ডার-রিপোর্ট ও সোর্স-কমেন্ট নির্ভর — UNVERIFIED।
- দৃশ্যমান পরীক্ষায়: সব বোতাম/ড্রপডাউন/চেকবক্স লেবেল-সহ আছে; কোনো "মৃত" বোতাম চোখে পড়েনি — PASS (দৃশ্যমান)।
- ফোকাস/কিবোর্ড/হোভার/অ্যাকটিভ অবস্থা: Figma-তে `--kb-focus:#005FCC`/`#4DA3FF` টোকেন আছে, কিন্তু অবস্থাগুলো সংজ্ঞায়িত/পরীক্ষিত নয় — NOT TESTED।
- **SELECT chevron — Figma-তে FIXED:** split-button (`aria-label="More image options"`, `title="Download / checksum"`), মেনুতে "Download ISO → Step 3" ও "Verify checksum → Step 5" — KB-UI-09 Figma-তে ঠিক হয়েছে (নেটিভ অ্যাপে পুনঃযাচাই বাকি)।
- **নতুন:** Volume label টেক্সট ফিল্ডে `▼` তির (final ছবি) — ড্রপডাউন-আভাস দেয়; Rufus-এ সাধারণ টেক্সট ফিল্ড — KB-UI-17 (LOW)।
- ফাইল-ফরম্যাট অসঙ্গতি: `kalaboot-final-ui-approved.webp` এক্সটেনশন `.webp` হলেও ভেতরে আসলে **PNG** (sha256 `39557aa5…` আগের `image-39557aa5.png`-এর সঙ্গে অভিন্ন) — KB-UI-22 (LOW)।

## Phase 7 — সম্পূর্ণ ব্যবহারকারী ওয়ার্কফ্লো যাচাই

- মূল ফ্লো (ISO → USB → GPT/UEFI → START → WARNING → প্রগ্রেস → READY): Figma-তে ধাপে ধাপে আছে বলে দাবি; **আসল লেখা/যাচাই/বুট পরীক্ষা হয়নি** — BLOCKED (নেটিভ অ্যাপ নেই)।
- ভুল ডিস্কের সতর্কতা, স্বয়ংক্রিয় ISO SHA-256 যাচাই: কোনো স্ক্রিন নেই — KB-UI-06 এখনো খোলা (আংশিক প্রশমিত: Step 5 checksum ডায়ালগে হাতে মেলানো যায়; Step 6 WARNING ডিভাইসের নাম দেখায়, কিন্তু dedicated ভুল-ডিস্ক স্ক্রিন নয়)।
- Download ISO, WUE, Checksum ডায়ালগের ফ্লো: শুধু দৃশ্যমান; OK/Cancel/Back-এর আসল কাজ পরীক্ষা হয়নি — UNVERIFIED।

## Phase 8 — রেসপন্সিভ ও অ্যাডাপটিভ UI অডিট

- **রেসপন্সিভের কোনো বিশেষজ্ঞ স্কিল নেই** — frontend-ui-engineering/ui-ux-pro-max-এ গৌণ উল্লেখ মাত্র।
- Figma সোর্স: `@media (max-width:900px)`-এ layers ৩-কলাম গ্রিডে wrap, stepper `flex-wrap:wrap`, zoombar hidden; 390px-এর কোনো আলাদা media query নেই। সর্বশেষ harness অডিট (2026-12-23T19-02-10Z, 390×844): `overflow_px: 0`, `mobile_layout: pass`, কোনো horizontal scroller নেই, `text_issues: []` — **stepper sideways scroll ঠিক হয়েছে বলে মনে হয়** (harness-প্রমাণ নির্ভর, নিজে প্রোব হয়নি)।
- `.iso-field .name` এখনো `overflow:hidden; text-overflow:ellipsis; white-space:nowrap` — ISO নাম কাটার ব্যবস্থা CSS-এ এখনো আছে; মোবাইল স্ক্রিনশটে Boot-selection ফিল্ড দেখা যায়নি বলে 390px-এ দৃশ্যমান যাচাই হয়নি — KB-UI-07 আংশিক খোলা।
- DPI স্কেলিং, উইন্ডো রিসাইজ, সর্বনিম্ন/সর্বোচ্চ আকার: পরীক্ষা হয়নি — NOT TESTED।

## Phase 9 — ডার্ক মোড, লাইট মোড ও থিম যাচাই

- Figma-তে System (default) / Black / White টগল আছে (সোর্সে `data-theme-mode`, black/white টোকেন সেট); green টোকেন দুই থিমেই `#0B6E2F` — **Figma-তে থিম টোকেন ঠিক আছে বলে মনে হয় (সোর্স-প্রমাণ)**।
- **কিন্তু ছবিগুলো থিম নয় (KB-UI-11):** dark ছবিতে Volume label/Image option/bad-blocks নেই, LOG/CLOSE/START বোতাম, উইন্ডো বোতাম নেই; white ছবিতে CANCEL/START (উল্টো ক্রম), আলাদা হেডার/ভার্সন। থিম বদলে শুধু রঙ বদলায় না — পুরো লেআউট বদলে যায়।
- থিম স্থায়িত্ব (রিস্টার্টের পর মনে রাখা): পরীক্ষা হয়নি — NOT TESTED।
- **নতুন:** dark ছবির প্রগ্রেস/START সবুজ `#2FFF7C`/`#31FF7C` — টোকেন `#0B6E2F` নয় — KB-UI-23।

## Phase 10 — অ্যাক্সেসিবিলিটি অডিট

| বিষয় | ফলাফল | স্ট্যাটাস |
|---|---|---|
| কনট্রাস্ট (মূল লেখা) | 19:1+ | PASS |
| কনট্রাস্ট (সবুজে সাদা, `#0B6E2F` টোকেন) | 6.39:1 | PASS (টোকেন অনুযায়ী) |
| কনট্রাস্ট (final প্রগ্রেস, `#00BD23`) | 2.53:1 | **FAIL** |
| কনট্রাস্ট (final START, `#239654`) | 3.78:1 | **FAIL (নতুন)** |
| কনট্রাস্ট (white START, `#009439`) | 3.97:1 | **FAIL (নতুন)** |
| কনট্রাস্ট (dark START, কালো/`#31FF7C`) | 15.73:1 | PASS |
| কিবোর্ড নেভিগেশন / ট্যাব অর্ডার | পরীক্ষা হয়নি | NOT TESTED |
| ফোকাস দৃশ্যমানতা | টোকেন আছে, অবস্থা পরীক্ষা হয়নি | NOT TESTED |
| স্ক্রিন রিডার / সিম্যান্টিক রোল / লেবেল | পরীক্ষা হয়নি | NOT TESTED |
| রঙ ছাড়া তথ্য বোঝানো | ✓ ব্যাজ ও % লেখা আছে | PASS |
| টেক্সট স্কেলিং / Reduced motion | পরীক্ষা হয়নি | NOT TESTED |

## Phase 11 — মোশন ও মাইক্রো-ইন্টার‌্যাকশন অডিট

- কোনো মোশন/ট্রানজিশন স্পেসিফিকেশন নেই; Figma-তে প্রগ্রেস এগোনো ছাড়া অ্যানিমেশন নেই — NOT TESTED।
- color-motion ও vercel-react-view-transitions স্কিল আছে, কিন্তু KalaBoot-এর মোশন স্পেসিফিকেশন নেই বলে প্রয়োগ করা যায়নি।
- Reduced motion আচরণ: অনির্ধারিত — SUGGESTION।

## Phase 12 — রানটাইম যাচাই (বাধ্যতামূলক)

**BLOCKED — প্রমাণসহ (এই অডিটে নতুন করে যাচাই করা):**

- `cargo --version` → `command not found`; `rustc --version` → `command not found`।
- `find ~/workspace/kalaboot/crates -type f` → **0টি ফাইল** — `kalaboot-cli/src/`, `kalaboot-core/src/`, `kalaboot-windows/src/` — তিনটিই খালি।
- `~/workspace/kalaboot/`-এর কোথাও `Cargo.toml` নেই, কোনো `.rs` ফাইল নেই।
- তাই KalaBoot নেটিভ অ্যাপ বিল্ড/চালানো, স্ক্রিনশট নেওয়া, কন্ট্রোল চালানো — কোনোটাই সম্ভব হয়নি। কোনো রানটাইম ফলাফল বানানো হয়নি।
- Figma প্রোটোটাইপ (`kalaboot-figma-ui`) আসল অ্যাপ নয়; এর ইন্টার‌্যাকশন দাবি এই অডিটে নিজে প্রোব করা হয়নি (লাইভ ব্রাউজার টুল নেই)।

## Phase 13 — ভিজ্যুয়াল রিগ্রেশন ও ধারাবাহিকতা

| তুলনা | ফলাফল |
|---|---|
| Figma সোর্স বনাম অনুমোদিত ছবি | লেআউটের KB-UI-01/02 Figma-তে ঠিক, ছবিতে এখনো আছে — **ছবি ও Figma out of sync (FAIL)** |
| Figma বনাম Rufus স্ক্রিনশট | চেকবক্স: Screen 1-এ bad blocks অমিল (KB-UI-04) — **FAIL**; Screen 2–4 Figma-তে Rufus-এর সঙ্গে মেলে বলে সোর্স-পরীক্ষায় পাওয়া গেছে (List USB Hard Drives ✓-এর একটি detail ছাড়া) |
| সবুজ টোকেন | Figma `#0B6E2F` বনাম ছবিগুলোর `#00BD23`/`#239654`/`#2FFF7C`/`#009238` — **অসঙ্গতি (FAIL)** |
| Dark বনাম White ছবি | একই UI-এর থিম নয় — আলাদা লেআউট/ফিল্ড/বোতাম/ভার্সন — **FAIL (KB-UI-11)** |
| ৬ স্ক্রিনের ধারাবাহিকতা (Figma) | একই থিম/ফন্ট ধাঁচ; ডায়ালগগুলোর কালো-থিম রূপ সোর্স-স্তরে আছে — UNVERIFIED (লাইভ প্রোব হয়নি) |

## Phase 14 — UI/UX বাগ আবিষ্কার ও শ্রেণিবিন্যাস

### আগের issue-গুলোর পুনঃযাচাই (KB-UI-01–09)

| ID | বিষয় | আগের অবস্থা | এই অডিটের রায় |
|---|---|---|---|
| KB-UI-01 | "Show advanced drive properties" দুইবার | HIGH FAIL | **STILL PRESENT (অনুমোদিত ছবিতে)** — Figma সোর্সে এক ফ্রেমে একবারই আছে; ছবিতে দুইবার। |
| KB-UI-02 | "Hide advanced format options" ভুল জায়গায়; "1 pass" লেবেল ছাড়া | HIGH FAIL | **STILL PRESENT (ছবিতে)** — Figma সোর্সে "1 pass" এখন bad-blocks-এর পাশে `.bad-row`-এ, সঠিক জায়গায়। |
| KB-UI-03 | প্রগ্রেস বারে সাদা লেখার কনট্রাস্ট ফেল | HIGH FAIL | **STILL PRESENT** — পিক্সেল স্যাম্পল `#00BD23`/`#01BC21`, 2.53:1। |
| KB-UI-04 | চেকবক্সের অবস্থা Rufus-এর সঙ্গে মিলছে না | MEDIUM UNVERIFIED | **STILL PRESENT (Screen 1)** — final ছবিতে bad blocks ☑, Rufus-এ ☐। Figma Screen 2–4-এর অবস্থা সোর্স-পরীক্ষায় Rufus-এর সঙ্গে মেলে (একটি detail ছাড়া)। |
| KB-UI-05 | সিম্যান্টিক রঙের সংজ্ঞা নেই (Error/Warning/Info) | MEDIUM FAIL | **STILL OPEN** — Figma সোর্সে শুধু `--kb-warning` আছে; error/success/info/disabled টোকেন ০টি। |
| KB-UI-06 | ভুল-ডিস্ক সতর্কতা ও ISO যাচাইয়ের স্ক্রিন নেই | HIGH FAIL | **STILL OPEN (আংশিক প্রশমিত)** — Step 5 checksum ডায়ালগ (হাতে মেলানো) ও Step 6 WARNING (ডিভাইসের নামসহ) আছে; dedicated ভুল-ডিস্ক স্ক্রিন ও স্বয়ংক্রিয় SHA-256 যাচাই এখনো নেই। |
| KB-UI-07 | ফোন-প্রস্থে ISO নাম কাটা; stepper scroll | LOW FAIL | **আংশিক ঠিক** — stepper wrap ঠিক (harness 390px: overflow 0, pass); ISO নামের ellipsis CSS এখনো আছে, 390px-এ দৃশ্যমান যাচাই হয়নি। |
| KB-UI-08 | টোনাল স্কেল / OKLCH প্যালেট নেই | LOW SUGGESTION | **STILL OPEN** — Figma সোর্সে oklch/tonal scale ০টি মিল। |
| KB-UI-09 | SELECT তিরের কাজ ব্যাখ্যা নেই | LOW SUGGESTION | **FIXED (Figma space-এ)** — chevron-এ aria-label/title ও মেনু (Download ISO / Verify checksum) আছে; নেটিভ অ্যাপে পুনঃযাচাই বাকি। |

### নতুন issue (KB-UI-10 থেকে)

### KB-UI-10 — ফাইনাল ছবির START বোতামে সাদা লেখার কনট্রাস্ট ফেল (HIGH)

- **স্ক্রিন/কম্পোনেন্ট:** Screen 1, START বোতাম
- **বর্ণনা:** START বোতামের সবুজ পিক্সেল-স্যাম্পল `#229651`–`#249654` (dominant `#229651`) — সাদা "START" লেখার কনট্রাস্ট **3.78:1**, WCAG 2.2 AA (4.5:1) ফেল। অনুমোদিত টোকেন `#0B6E2F` (6.39:1) বোতামে ব্যবহৃত হয়নি।
- **পুনরুৎপাদন:** `kalaboot-final-ui-approved.webp` খুলে START বোতামের সবুজ পিক্সেল স্যাম্পল করুন; WCAG হিসাব করুন।
- **প্রত্যাশিত:** `#0B6E2F` + সাদা = 6.39:1।
- **সম্পর্কিত স্কিল:** wcag-color-contrast, color-accessibility-expert, contrast-master
- **প্রস্তাবিত ফিক্স:** START বোতাম `#0B6E2F` টোকেনে হালনাগাদ করুন; ছবি পুনঃতৈরি করুন।
- **স্ট্যাটাস:** FAIL

### KB-UI-11 — Dark/White ছবি একই UI-এর থিম নয়, তিনটি আলাদা ডিজাইন (HIGH)

- **বর্ণনা:** final (1344×1728, label-above লেআউট, START/CANCEL, ৪ আইকন, ফাইল-পাথ বার), dark (1920×1280, label-left লেআউট, LOG/CLOSE/START, উইন্ডো বোতাম নেই, Volume label/Image option/bad-blocks নেই, alpine ISO), white (1920×1280, `KalaBoot 4.1`, CANCEL/START উল্টো ক্রম, ubuntu ISO) — লেআউট, ফিল্ড সেট, বোতাম, হেডার, ভার্সন — সব আলাদা। থিম বদলে শুধু রঙ বদলানোর কথা, লেআউট নয়।
- **প্রত্যাশিত:** একই লেআউট, শুধু রঙের টোকেন বদলাবে (Figma space-এর মতো)।
- **সম্পর্কিত স্কিল:** color-mode-and-theme, design-system, web-design-guidelines
- **প্রস্তাবিত ফিক্স:** একটি একক লেআউট ঠিক করে তার dark/white রূপ তৈরি করুন; dark/white ছবিগুলোকে "থিম" হিসেবে না দেখিয়ে পুরনো/আলাদা মকআপ হিসেবে চিহ্নিত করুন।
- **স্ট্যাটাস:** FAIL

### KB-UI-12 — পরস্পরবিরোধী স্ট্যাটাস লেখা (MEDIUM)

- **বর্ণনা:** dark ছবিতে `Status: Ready — 86% complete, writing image to device...` — "Ready" আর "writing…" একই লাইনে। white ছবির ফুটারে `Ready.` যখন উপরে `Writing image... 86%` চলছে।
- **প্রত্যাশিত:** এক সময়ে একটাই অবস্থা — READY অথবা Writing (%, MB/s, বাকি সময়সহ)।
- **সম্পর্কিত স্কিল:** status-colors-and-errors, ux-color
- **প্রস্তাবিত ফিক্স:** স্ট্যাটাস লেখা একটিমাত্র state machine থেকে আসবে — READY / Writing / Verifying / Done।
- **স্ট্যাটাস:** FAIL

### KB-UI-13 — White মোডের START বোতাম ফেল + ফুটারের ভুল AA দাবি (HIGH)

- **বর্ণনা:** white ছবির START সবুজ `#009439`-এ সাদা লেখার কনট্রাস্ট **3.97:1** (AA ফেল); অথচ ফুটারে লেখা `Ready. KalaBoot uses high contrast mode for WCAG 2.2 AA accessibility.` — দাবি ও বাস্তবতা মেলে না।
- **প্রত্যাশিত:** START `#0B6E2F` (6.39:1) অথবা ফুটারের দাবি সরান।
- **সম্পর্কিত স্কিল:** wcag-color-contrast, manage-color-contrast
- **প্রস্তাবিত ফিক্স:** White মোডের START টোকেন `#0B6E2F`-এ বদলান; AA দাবি শুধু সব জোড়া পাস করলে তবেই লিখুন।
- **স্ট্যাটাস:** FAIL

### KB-UI-14 — ভার্সন নম্বরের অসামঞ্জস্য (LOW)

- **বর্ণনা:** dark ছবিতে `v2.1.0`, white ছবিতে `4.1`, final ছবিতে কোনো ভার্সন নেই।
- **প্রত্যাশিত:** তিন ছবিতে একই ভার্সন (অথবা কোনোটিতেই নয়)।
- **প্রস্তাবিত ফিক্স:** ভার্সন স্ট্রিং একটিমাত্র উৎস থেকে আসবে।
- **স্ট্যাটাস:** FAIL

### KB-UI-15 — লেবেলের অসামঞ্জস্য তিন ছবিতে (LOW)

- **বর্ণনা:** `UEFI (non CSM)` বনাম `UEFI (non-CSM)`; `(default)` বনাম `(Default)`; white-এ লেবেলে কোলন, অন্যগুলোতে নেই; white-এ শিরোনামে আন্ডারলাইন, অন্যগুলোতে নেই।
- **প্রত্যাশিত:** সব ছবি/থিমে একই লেবেল, বড় হাতের নিয়ম, বিরামচিহ্ন।
- **প্রস্তাবিত ফিক্স:** লেবেল স্ট্রিং একটিমাত্র টোকেন/অভিধান থেকে আসবে।
- **স্ট্যাটাস:** FAIL

### KB-UI-16 — ফাইনাল ছবিতে প্রগ্রেস বারের দুই প্রান্ত থেকে রেখা বেরিয়ে গেছে (LOW)

- **বর্ণনা:** প্রগ্রেস বারের বাম ও ডান প্রান্ত থেকে মাঝ-উচ্চতায় পাতলা অনুভূমিক রেখা বাইরে বেরিয়ে গেছে।
- **প্রত্যাশিত:** বার নিজের সীমানার ভেতরে থাকবে।
- **প্রস্তাবিত ফিক্স:** বার/ট্র্যাকের rendering ঠিক করুন।
- **স্ট্যাটাস:** FAIL

### KB-UI-17 — Volume label ফিল্ডে `▼` তির — বিভ্রান্তিকর affordance (LOW)

- **বর্ণনা:** final ছবিতে Volume label টেক্সট ফিল্ডে ড্রপডাউন-তির আছে; Rufus-এ সেটি সাধারণ টেক্সট ফিল্ড।
- **প্রত্যাশিত:** টেক্সট ফিল্ডে তির থাকবে না; অথবা তির থাকলে তার কাজ (ইতিহাস/পরামর্শ) ব্যাখ্যা থাকবে।
- **প্রস্তাবিত ফিক্স:** তির সরান অথবা টুলটিপ যোগ করুন।
- **স্ট্যাটাস:** FAIL

### KB-UI-18 — Dark মোড ছবিতে মূল ফিল্ড/বোতাম অনুপস্থিত (MEDIUM)

- **বর্ণনা:** dark ছবিতে Image option, Volume label, "Show/Hide advanced…" টগল, "Check device for bad blocks", CANCEL বোতাম, ৪টি ছোট আইকন, ফাইল-পাথ/টাইমার স্ট্যাটাস বার — কোনোটাই নেই; বদলে LOG/CLOSE বোতাম আছে।
- **প্রত্যাশিত:** থিম বদলে কম্পোনেন্ট হারাবে না — সব থিমে একই ফিল্ড/বোতাম থাকবে।
- **প্রস্তাবিত ফিক্স:** KB-UI-11-এর সঙ্গে একত্রে ঠিক করুন — একক লেআউট থেকে দুই থিম তৈরি করুন।
- **স্ট্যাটাস:** FAIL

### KB-UI-19 — White মোডে বোতামের ক্রম উল্টো (LOW)

- **বর্ণনা:** white ছবিতে CANCEL বামে, START ডানে; final ছবিতে START বামে, CANCEL ডানে।
- **প্রত্যাশিত:** সব থিমে একই বোতাম ক্রম।
- **প্রস্তাবিত ফিক্স:** বোতাম ক্রম একটিমাত্র লেআউট থেকে আসবে।
- **স্ট্যাটাস:** FAIL

### KB-UI-20 — কনট্রাস্ট গেট অমীমাংসিত: WCAG বনাম APCA (UNVERIFIED)

- **বর্ণনা:** thrillmade স্কিলগুলো APCA Lc-কে একমাত্র গেট বলে, WCAG-কে ঐচ্ছিক ক্রস-চেক বলে; ~১০টি স্কিল WCAG ৪.৫:১/৩:১-কে গেট ধরে। KalaBoot-এর রেকর্ড করা সিদ্ধান্ত WCAG 2.2, কিন্তু কোনো নথিতে গেট হিসেবে APCA/WCAG-এর পছন্দ লেখা নেই।
- **প্রত্যাশিত:** ডিজাইন টোকেন নথিতে লিখুন — গেট WCAG 2.2, APCA সম্পূরক।
- **প্রস্তাবিত ফিক্স:** টোকেন নথিতে গেট ঘোষণা করুন; APCA স্কোর থাকলে সম্পূরক হিসেবে নথিভুক্ত করুন।
- **স্ট্যাটাস:** UNVERIFIED (সিদ্ধান্তের অপেক্ষায়)

### KB-UI-21 — Figma space-এর `space.json` বিবরণ stale (LOW)

- **বর্ণনা:** বিবরণে "five screens" লেখা, আসলে ৬টি স্ক্রিন (Step 6 WARNING যোগ হয়েছে)।
- **প্রত্যাশিত:** বিবরণে ৬টি স্ক্রিন লেখা থাকবে।
- **প্রস্তাবিত ফিক্স:** `space.json` বিবরণ হালনাগাদ করুন (অডিটের বাইরে, ছোট metadata ঠিক)।
- **স্ট্যাটাস:** FAIL

### KB-UI-22 — অনুমোদিত ছবির ফাইল-ফরম্যাট অসঙ্গতি (LOW)

- **বর্ণনা:** `kalaboot-final-ui-approved.webp` এক্সটেনশন `.webp` হলেও ভেতরে আসলে PNG (`file` বলছে PNG image data; sha256 `39557aa5…` আগের `image-39557aa5.png`-এর সঙ্গে অভিন্ন)।
- **প্রত্যাশিত:** এক্সটেনশন ও ভেতরের ফরম্যাট এক হবে।
- **প্রস্তাবিত ফিক্স:** ফাইলটি আসল WebP-তে রূপান্তর করুন অথবা `.png` নামে রাখুন।
- **স্ট্যাটাস:** FAIL

### KB-UI-23 — Dark মোড ছবির সবুজ টোকেনের সঙ্গে মেলে না (HIGH)

- **বর্ণনা:** dark ছবির প্রগ্রেস `#2FFF7C`, START `#31FF7C` — অনুমোদিত টোকেন `#0B6E2F` নয়; প্রগ্রেসে vertical shading/gradient-সদৃশ ব্যান্ড আছে, টোকেনে flat রঙের কথা।
- **প্রত্যাশিত:** সব থিমে একই সবুজ টোকেন `#0B6E2F`, flat।
- **প্রস্তাবিত ফিক্স:** dark ছবির সবুজ `#0B6E2F`-এ বদলান (KB-UI-11-এর সঙ্গে একত্রে)।
- **স্ট্যাটাস:** FAIL

---

## Phase 15 — অননুমোদিত পরিবর্তন

কোনো পরিবর্তন করা হয়নি — শুধু এই প্রতিবেদন ফাইলটি তৈরি করা হয়েছে (`docs/ui-ux-audit-report-2026-12-24.md`)। আগের রিপোর্ট, ছবি, Figma space, skill ফাইল — সব অপরিবর্তিত।

## Phase 16 — চূড়ান্ত প্রতিবেদনের ২৪টি আইটেম

1. মোট ইনস্টল করা স্কিল: **৫২**
2. মোট পরীক্ষা করা স্কিল: **৫২**
3. মোট প্রাসঙ্গিক স্কিল ব্যবহৃত: **৪০টি সরাসরি/আংশিক** (SKILL.md পড়া + ফেজে ম্যাপ করা); ১২টি এই অডিটে ব্যবহৃত হয়নি (কারণ Phase 1-এ নথিভুক্ত)
4. অনুপলব্ধ/অব্যবহৃত স্কিল: টাইপোগ্রাফি ও রেসপন্সিভের বিশেষজ্ঞ স্কিল নেই; color-palette-extractor, color-management, color-motion, shadcn, brand-guidelines, canvas-design এই অডিটে ব্যবহৃত হয়নি
5. সম্পূর্ণ UI ইনভেন্টরি: Phase 2 — ৬ স্ক্রিন, ~৪৫টি কম্পোনেন্ট
6. মোট স্ক্রিন অডিট করা: **৬** (Figma সোর্স + ৩টি অনুমোদিত ছবি + ৫টি Rufus রেফারেন্স)
7. মোট উইন্ডো অডিট করা: **১টি মূল উইন্ডো + ৩টি ডায়ালগ + ১টি WARNING মোডাল**
8. মোট কম্পোনেন্ট অডিট করা: **~৪৫** (দৃশ্যমান)
9. মোট বোতাম/কন্ট্রোল পরীক্ষা করা: **০টি নিজে ক্লিক করে** — লাইভ প্রোব টুল নেই; দৃশ্যমান পরীক্ষা ~৪৫টি
10. মোট ব্যবহারকারী ওয়ার্কফ্লো পরীক্ষা করা: **০টি সম্পূর্ণ** — BLOCKED (নেটিভ অ্যাপ নেই)
11. রঙের অডিট: Phase 4 — টোকেন 6.39:1 পাস, কিন্তু ছবিগুলোতে ৪টি কনট্রাস্ট ফেল (প্রগ্রেস 2.53:1, final START 3.78:1, white START 3.97:1, Rufus-তুলনা 2.90:1)
12. টাইপোগ্রাফি অডিট: Phase 5 — হায়ারার্কি ঠিক, লেবেলের অসামঞ্জস্য (KB-UI-15), সংখ্যাগত স্পেসিফিকেশন নেই
13. UI/UX অডিট: Phase 3 — ২টি HIGH লেআউট ত্রুটি ছবিতে, ৩টি ছবি ৩টি আলাদা ডিজাইন
14. অ্যাক্সেসিবিলিটি অডিট: Phase 10 — মূল লেখা PASS, সবুজ কনট্রাস্টে ৩টি FAIL, কিবোর্ড/স্ক্রিন-রিডার NOT TESTED
15. থিম অডিট: Phase 9 — Figma টোকেন ঠিক (সোর্স-প্রমাণ), ছবিগুলো থিম নয় (FAIL)
16. রেসপন্সিভ অডিট: Phase 8 — stepper wrap ঠিক (harness-প্রমাণ), ISO ellipsis এখনো আছে, বাকি NOT TESTED
17. ইন্টার‌্যাকশন অডিট: Phase 6 — UNVERIFIED (নিজে ক্লিক করা যায়নি); SELECT chevron Figma-তে FIXED
18. রানটাইম যাচাই: Phase 12 — **BLOCKED**
19. ভিজ্যুয়াল রিগ্রেশন: Phase 13 — ছবি বনাম Figma out of sync; টোকেন বনাম ছবির সবুজ অসঙ্গতি
20. বাগ ও ত্রুটি: **আগের ৯টির মধ্যে ১টি FIXED (KB-UI-09, Figma-তে), ১টি আংশিক ঠিক (KB-UI-07), বাকি ৭টি এখনো খোলা; নতুন ১৪টি (KB-UI-10–23)**
21. ডিজাইন উন্নতির পরামর্শ: KB-UI-08/20 + Phase 3-এর স্পেসিং পরামর্শ + Reduced motion অনির্ধারিত
22. ব্লকড ও পরীক্ষা-অসম্ভব এলাকা: নেটিভ রানটাইম, কিবোর্ড/স্ক্রিন-রিডার, DPI/রিসাইজ, থিম স্থায়িত্ব, মোশন, APCA, Figma লাইভ প্রোব
23. প্রমাণ ও স্ক্রিনশট: `docs/ui/kalaboot-final-ui-approved.webp` (PNG ভেতরে, sha256 `39557aa5…`), `kalaboot-dark-mode.webp`, `kalaboot-white-mode.webp`, `screenshot1–5_en.png`, পিক্সেল স্যাম্পল (PIL), WCAG হিসাব (Python), Figma সোর্স `~/workspace/ts-spaces/kalaboot-figma-ui/index.html`, harness অডিট `audits/2026-12-23T19-02-10Z-317982061/report.json`, `npx skills list`, `skills-lock.json`, `cargo: command not found`, `find crates -type f` → 0
24. চূড়ান্ত UI/UX গুণমান মূল্যায়ন: **Figma প্রোটোটাইপ হিসেবে ভালো ভিত্তি — সোর্স-স্তরে KB-UI-01/02/09 ঠিক হয়েছে, থিম টোকেন ঠিক আছে। কিন্তু অনুমোদিত ছবিগুলোই এখন সবচেয়ে বড় সমস্যা: final ছবিতে ২টি HIGH লেআউট ত্রুটি + ২টি কনট্রাস্ট ফেল, dark/white ছবি একই UI-এর থিম নয়, তিন ছবিতে তিন রকম সবুজ। UI-কে "তৈরি" বলা যাবে না — প্রথমে একটিমাত্র লেআউট + `#0B6E2F` টোকেন থেকে dark/white ছবি পুনঃতৈরি করুন, KB-UI-01/02/03/10/11/13 ঠিক করুন, তারপর আবার অডিট করুন।**

## নতুন issue-র severity breakdown (KB-UI-10–23)

| Severity | সংখ্যা | ID |
|---|---|---|
| HIGH | ৪ | KB-UI-10, 11, 13, 23 |
| MEDIUM | ২ | KB-UI-12, 18 |
| LOW | ৭ | KB-UI-14, 15, 16, 17, 19, 21, 22 |
| UNVERIFIED | ১ | KB-UI-20 |
| **মোট নতুন** | **১৪** | |

আগের issue-সহ মোট: ২৩টি issue (KB-UI-01–23) — ১টি FIXED (KB-UI-09, Figma-তে), ১টি আংশিক ঠিক (KB-UI-07), বাকি ২১টি খোলা/UNVERIFIED।

## পদ্ধতির সীমাবদ্ধতা (সৎভাবে)

- স্ট্যাটিক পরীক্ষা, ডিজাইন পর্যালোচনা, পিক্সেল স্যাম্পল ও হিসাব — নিজে করা হয়েছে (প্রমাণসহ)।
- অটোমেটেড টেস্টিং — করা হয়নি (নেটিভ অ্যাপ নেই)।
- আসল রানটাইম যাচাই — BLOCKED।
- Figma পেজে সরাসরি প্রোব/ক্লিক — লাইভ ব্রাউজার টুল নেই বলে করা যায়নি; Figma-সংক্রান্ত ইন্টার‌্যাকশন দাবিগুলো সোর্স + harness অডিট-আর্টিফ্যাক্ট নির্ভর এবং UNVERIFIED হিসেবে চিহ্নিত।
- "উজ্জ্বল সবুজে সাদা 2.0:1" — আগের দাবিটি ভুল প্রমাণিত ছিল: সঠিক হিসাব `#1A9E46` = 3.49:1, `#00BD23` = 2.53:1; দুটোই AA ফেল, সিদ্ধান্ত অপরিবর্তিত।
