# KalaBoot — Phase 7: Pricing Research (দাম গবেষণা)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 7 সম্পূর্ণ — gate approval ছাড়াই চলেছে (G7)
**আগের ধাপ:** Phase 0–4 শেষ, Phase 5 (Competitor Research, ১১টি প্রতিযোগী) শেষ, Phase 6 (Market Research) শেষ
**বাজেট সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): সব free-তে, ০ বাজেট — KalaBoot v1.0 free forever।**
**লাইসেন্স সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): Rufus source code-এর 1:1 port Rust-এ, GPLv3-এর অধীনে open source হিসেবে প্রকাশ।** এই সিদ্ধান্ত আগের clean-room নিয়মকে **বদলে দিয়েছে** — Phase 10 PRD Draft-এর §০.২-এর clean-room নিয়ম (Rufus code কপি করা যাবে না) আর প্রযোজ্য নয়; Phase 11 (PRD Review)-এ PRD-র ওই অংশ হালনাগাদ করতে হবে।

> **যাচাইয়ের সীমা:** এই প্রতিবেদনের দাম 2026-12-24-এ public web search দিয়ে যাচাই করা। কোনো কিছু কেনা হয়নি, কোনো দোকান থেকে checkout করা হয়নি। দাম বদলায় — **ব্যবহারের আগে (কেনার সময়) অফিসিয়াল পাতায় আবার যাচাই করতে হবে।** যেখানে দাম উৎসভেদে আলাদা, সেখানে "যাচাই-করা হয়নি / ব্যবহারের আগে যাচাই করতে হবে" লেখা হয়েছে। কোনো দাম বানানো হয়নি।

---

## ১. সারসংক্ষেপ — প্রথমে উত্তর

| বিষয় | উত্তর |
|---|---|
| প্রতিযোগীদের দাম কেমন | **প্রায় সবাই free** — মূল ৫টি টুল (Rufus, Ventoy, balenaEtcher, UNetbootin, YUMI) সম্পূর্ণ free; paid শুধু পাশের বিভাগের টুলে (PowerISO $39.95, WinToUSB Pro $29.95, AOMEI Pro $49.95/বছর) |
| KalaBoot-এর দাম | **০ টাকা, free forever** — v1.0-তে কোনো paid edition, trial সীমা, paywall, subscription নেই |
| কেন free | বাজারটাই free-র বাজার (Phase 6: Rufus ১০০ মিলিয়ন+ download, সব free); paid করলে Rufus/Ventoy-র বিরুদ্ধে দাঁড়ানো যাবে না; GPLv3 port হিসেবে source প্রকাশ করতেই হবে — free-ই একমাত্র সঙ্গতিপূর্ণ মডেল |
| KalaBoot-এর খরচ (০ বাজেটে) | Signing, domain, hosting — সবকিছুর free বিকল্প আছে (GitHub Releases/Pages/Attestations, self-sign, SignPath — যাচাই সাপেক্ষে); paid কিছু কেনা হবে না |
| সিদ্ধান্ত | **GO বহাল** — free মডেলেই KalaBoot টিকবে, কারণ প্রতিযোগীরাও free, আর KalaBoot-এর খরচ ০ টাকায় চলে |

---

## ২. প্রতিযোগীদের দাম — পুরো তালিকা

Phase 5-এর ১১টি প্রতিযোগীর দাম, 2026-12-24-এ যাচাই করা:

| # | টুল | দাম / মডেল | License | Free-তে কী মেলে | Paid-তে কী মেলে |
|---|---|---|---|---|---|
| 1 | **Rufus 4.16** | **Free — ০ টাকা** | GPLv3 | **সবকিছু** — কোনো paid edition নেই, কোনো সীমা নেই | — (কিছু নেই) |
| 2 | **Ventoy 1.1.19** | **Free — ০ টাকা** | GPLv3 | **সবকিছু** — multi-boot-সহ সব feature free | — (কিছু নেই; donation ঐচ্ছিক) |
| 3 | **balenaEtcher 2.1.12** | **Free — ০ টাকা** | Apache 2.0 | **সবকিছু** — কোনো paid edition নেই | — (কিছু নেই; balenaCloud আলাদা সার্ভিস) |
| 4 | **UNetbootin 702** | **Free — ০ টাকা** | GPLv2+ | **সবকিছু** | — |
| 5 | **YUMI Py 1.1.18** | **Free — ০ টাকা** | Open source | **সবকিছু** | — (donation ঐচ্ছিক) |
| 6 | **Raspberry Pi Imager 2.1.0** | **Free — ০ টাকা** | Apache 2.0 | **সবকিছু** | — |
| 7 | **WinToUSB 10.9** | **Freemium** — Free (personal), **Pro $29.95**, **Enterprise $199.95** | Proprietary | Personal use-এ মৌলিক Windows To Go | Clone, BitLocker, VHDX, business use — সব paid |
| 8 | **PowerISO 9.5** | **$39.95 এককালীন** (trial: 300 MB সীমা) | Proprietary | Trial — 300 MB-র বেশি image বানানো/এডিট করা যায় না | পূর্ণ version — $39.95 একবার, lifetime update |
| 9 | **Easy2Boot 2.22** | **Free / donationware** | আংশিক closed-source | **সবকিছু** (donation ঐচ্ছিক) | — |
| 10 | **Win32 Disk Imager 1.0.0** | **Free — ০ টাকা** | GPLv2 | **সবকিছু** | — |
| 11 | **AOMEI Partition Assistant** | **Freemium** — Standard free, **Pro $49.95/বছর বা $59.95 lifetime** (২ PC) | Proprietary | Partition-এর মৌলিক কাজ | Bootable media (WinPE), Windows To Go — Pro-তে paywall-এর পেছনে |

**দাম যাচাইয়ের অবস্থা (2026-12-24):**
- **যাচাই করা হয়েছে (এই দিনের search-এ):** PowerISO $39.95 এককালীন — একাধিক স্বতন্ত্র সূত্রে মিলেছে (poweriso.bitbucket.io pricing guide, designwithfocus.com, cysoro.com — সব Dec 2026-এ যাচাই করা)। AOMEI Pro $49.95/বছর — অফিসিয়াল pricing পাতা থেকে নেওয়া সূত্রে মিলেছে (the64th.com, geekbyter.com, Dec 2026); তবে lifetime দামে উৎসভেদ আছে — এক সূত্রে $59.95 (current price), আরেক সূত্রে $69.95 (reference price) — **lifetime দাম ব্যবহারের আগে যাচাই করতে হবে।**
- **Phase 5 থেকে নেওয়া, এই দিনে আবার যাচাই করা হয়নি:** WinToUSB Pro $29.95 / Enterprise $199.95 — **ব্যবহারের আগে যাচাই করতে হবে।**
- **Free টুলগুলোর "free" অবস্থা** Phase 5-এর অফিসিয়াল সাইট ও license-এর ভিত্তিতে নিশ্চিত — Rufus/Ventoy GPLv3, Etcher/Pi Imager Apache 2.0 — এগুলো license-এর তথ্য, দামের মতো বদলায় না।

### ২.১ দামের প্যাটার্ন — যা দেখা গেল

1. **মূল প্রতিযোগীরা সবাই সম্পূর্ণ free।** Rufus, Ventoy, Etcher, UNetbootin, YUMI, Pi Imager, Win32 Disk Imager — সাতটির কোনো paid edition নেই। এই বাজারে paid মডেল নিয়ম নয়, ব্যতিক্রম।
2. **Paid শুধু পাশের বিভাগে।** PowerISO (ISO editor), WinToUSB (Windows To Go), AOMEI (partition manager) — bootable USB তাদের মূল কাজ নয়; bootable USB তাদের একটা feature মাত্র, আর সেটাই paywall-এর পেছনে। এটাই Phase 5-এর শিক্ষা: **"bootable media" feature-কে paywall-এ রাখলে ব্যবহারকারী free বিকল্প খোঁজে।**
3. **Freemium = ব্যবহারকারীর বিরক্তি।** WinToUSB-র free edition personal use মাত্র; clone/BitLocker/VHDX চাইলে Pro লাগে। AOMEI-র bootable media Pro-তে। ব্যবহারকারী এই paywall-কে অভিযোগ হিসেবে জানায় (Phase 6, §৪.২)।
4. **Trial সীমা = কার্যত paid।** PowerISO-র trial-এ 300 MB-র বেশি image বানানো যায় না — Windows ISO (৫ GB+) লেখা যায় না। Bootable USB-র জন্য PowerISO কার্যত paid-ই।
5. **Donation মডেল আছে, চাপ নেই।** Ventoy, YUMI, Easy2Boot donation নেয় — কিন্তু কোনো feature donation-এর পেছনে নয়। এটাই free টুলের সম্মানজনক পথ।

---

## ৩. KalaBoot কেন free — যুক্তি

### ৩.১ বাজারের যুক্তি

- **বাজারটাই free-র বাজার।** Phase 6: Rufus ১০০ মিলিয়ন+ download, Ventoy ৮২,২৫৬ GitHub star, Etcher ৩৪,৯৭০ star — সব free টুল। ব্যবহারকারী এই কাজের জন্য টাকা দেওয়ার অভ্যাসই করেনি। KalaBoot paid হলে ব্যবহারকারী জিজ্ঞেস করবে: "Rufus free-তে যা দেয়, তার জন্য টাকা দেব কেন?"
- **প্রধান প্রতিদ্বন্দ্বী Rufus সম্পূর্ণ free।** Rufus-এর বিরুদ্ধে paid মডেলে দাঁড়ানো মানে শুরু থেকেই হারা — কারণ Rufus-এর চেয়ে ভালো হতে হবে, আবার তার ওপর টাকাও চাইতে হবে। অসম্ভব সমীকরণ।
- **বাংলাদেশের বাজার দাম-সংবেদনশীল।** Phase 6: বাংলাদেশে কম্পিউটার ব্যবহারকারী মাত্র ১১.৮%, পুরনো PC বেশি, টেকনিশিয়ান-কেন্দ্রিক বাজার — এখানে paid টুলের জায়গা প্রায় নেই। Free-ই একমাত্র পথ।

### ৩.২ লাইসেন্সের যুক্তি (GPLv3 port)

- **ব্যবহারকারীর সিদ্ধান্ত (2026-12-24): Rufus source-এর 1:1 port Rust-এ, GPLv3-এর অধীনে।** GPLv3-এর অধীনে প্রকাশিত সফটওয়্যারের source সবার জন্য খোলা থাকতে হবে — closed-source paid edition বানানো GPLv3-এর চেতনার বিরুদ্ধে যাবে, আর port-এর ভিত্তি Rufus-এর GPLv3 code হওয়ায় KalaBoot-কেও GPLv3-তেই থাকতে হবে। **Free (as in freedom) আর free (as in price) এখানে একসঙ্গে আসে।**
- **নোট:** Phase 10 PRD Draft-এর §০.২ এখনো clean-room নিয়ম লেখে (Rufus code কপি করা যাবে না, লাইসেন্স সিদ্ধান্ত হয়নি) — সেটা এই GPLv3 port সিদ্ধান্তের **আগের** অবস্থা। Phase 11 (PRD Review)-এ PRD-র §০.২, §১২, §১৪ (NFR-14) ও §১১-এর OQ-03 হালনাগাদ করতে হবে: clean-room নয়, GPLv3 1:1 port; লাইসেন্স GPLv3, চূড়ান্ত।

### ৩.৩ কৌশলের যুক্তি

- **Free-ই KalaBoot-এর সবচেয়ে বড় অস্ত্র।** Paid টুলের বিরুদ্ধে (PowerISO, WinToUSB, AOMEI) free থাকা মানেই জেতা — ব্যবহারকারী প্রথমে free বিকল্প খোঁজে।
- **Free মানে দ্রুত ছড়ানো।** GitHub Releases (free) + বাংলা YouTube/Facebook টিউটোরিয়াল (free) + টেকনিশিয়ানের word-of-mouth (free) — কোনো paid বিজ্ঞাপন ছাড়াই ছড়ানো যাবে (Phase 6, §৫.৩)।
- **Free মানে আস্থা।** Open source + কোনো telemetry default ON নয় (Phase 10, NFR-11: default OFF, opt-in মাত্র) — Etcher-এর telemetry default ON অভিযোগের বিপরীত। ব্যবহারকারী free + open + no-telemetry টুলকে বেশি বিশ্বাস করে।

### ৩.৪ যা KalaBoot করবে না (দামের দিক থেকে)

| # | করবে না | কেন |
|---|---|---|
| 1 | কোনো paid edition / Pro version | Rufus/Ventoy-র বিরুদ্ধে দাঁড়ানো যাবে না; GPLv3-র সঙ্গে সঙ্গতিপূর্ণ নয় |
| 2 | Trial সীমা (যেমন 300 MB) | PowerISO-র মতো কার্যত paid হয়ে যাবে; Windows ISO-ই লেখা যাবে না |
| 3 | কোনো feature paywall-এ রাখা | WinToUSB/AOMEI-র মতো ব্যবহারকারীর বিরক্তির কারণ হবে |
| 4 | Subscription / মাসিক ফি | একটা USB লেখার টুলের জন্য subscription অযৌক্তিক; কেউ দেবে না |
| 5 | বিজ্ঞাপন (অ্যাপের ভেতরে) | Etcher-এর balenaCloud promo-র মতো বিরক্তিকর; আস্থা কমাবে |
| 6 | Telemetry বিক্রি / তথ্য বিক্রি | গোপনীয়তার লঙ্ঘন; KalaBoot-এর প্রতিশ্রুতির বিরুদ্ধে |

**Donation:** ঐচ্ছিক donation (GitHub Sponsors, free) পরে ভাবা যাবে — কিন্তু কোনো feature donation-এর পেছনে নয়, আর donation চাপিয়ে দেওয়া যাবে না। এটা Phase 82 (v1.0 Release)-এর আগে সিদ্ধান্ত হবে, এখন নয়।

---

## ৪. KalaBoot-এর খরচ — ০ টাকায় কীভাবে চলে

বাজেট ০ টাকা (Phase 4, §৪)। যেখানে সাধারণত টাকা লাগে, সেখানে free বিকল্প:

### ৪.১ Signing — সবচেয়ে বড় paid খরচের জায়গা

| বিকল্প | দাম (যাচাই: 2026-12-24) | অবস্থা |
|---|---|---|
| DigiCert OV code signing (নিজের token/HSM) | **$696/বছর**; token-সহ $840/বছর; KeyLocker cloud-সহ $996/বছর | **কেনা হবে না** — বাজেট ০ |
| DigiCert EV code signing | **$972–$1,272/বছর** (storage অনুযায়ী) | **কেনা হবে না** |
| Sectigo OV (official store) | **$715/বছর**; ৫ বছরের plan-এ $536.25/বছর থেকে | **কেনা হবে না** |
| Sectigo OV (reseller) | ~$220–$345/বছর বলে বিজ্ঞাপিত | **কেনা হবে না — দামও যাচাই করা হয়নি, ব্যবহারের আগে যাচাই করতে হবে** |
| SSL.com OV (সবচেয়ে সস্তা) | **$129/বছর** (1-year list price); EV $349/বছর | **কেনা হবে না** |
| Microsoft Azure Trusted Signing — Basic | **$9.99/মাস** (5,000 signature) বলে এক সূত্রে পাওয়া গেছে | **ব্যবহার করা হবে না, যতক্ষণ না free tier নিশ্চিত হয় — দাম যাচাই করা হয়নি, ব্যবহারের আগে যাচাই করতে হবে** |
| **GitHub Artifact Attestations** | **Free** (public repo) | ✅ **ব্যবহার করা হবে** — Phase 72 |
| **Self-signed certificate** | **Free** (নিজে বানানো) | ✅ **ব্যবহার করা হবে** — Beta-তে; SmartScreen সতর্কতা সম্পর্কে ব্যবহারকারীকে জানানো হবে |
| **SignPath** (open-source project-এর জন্য) | **Free** বলে এক সূত্রে পাওয়া গেছে (qualifying open-source project) | ⚠️ **যাচাই করা হয়নি** — Phase 72-এ যোগ্যতা ও শর্ত যাচাই করে তবেই বিবেচনা; এখন কোনো প্রতিশ্রুতি নয় |

**নোট:** 2026-এর মার্চ থেকে publicly trusted code signing certificate-এর মেয়াদ সর্বোচ্চ ~৪৬০ দিন — অর্থাৎ এটা কার্যত বার্ষিক খরচ, একবার কিনলেই শেষ নয়। এটাই আরেকটা কারণ কেন paid cert KalaBoot-এর মডেলে চলে না: প্রতি বছর $129–$1,272 খরচ, ০ বাজেটে অসম্ভব।

**SmartScreen-এর প্রভাব:** Unsigned/self-signed exe-তে Windows SmartScreen সতর্ক করবে — এটা মেনে নেওয়া হয়েছে (Phase 4, R3)। ডাউনলোড পাতায় পরিষ্কার লেখা থাকবে কেন সতর্কতা আসে, কী করতে হবে। Paid cert শুধু তখনই, যখন ব্যবহারকারী পরে আলাদা করে অনুমোদন দেন — এখন নয়।

### ৪.২ Domain ও Hosting — free বিকল্প

| খরচের জায়গা | Paid দাম (যাচাই: 2026-12-24) | KalaBoot-এর free বিকল্প | খরচ |
|---|---|---|---|
| Domain (.com) | ~$10–$20/বছর (Namecheap: register $15.98, renew $19.98/বছর + $0.20 ICANN fee — Nov 2026-এ যাচাই করা) | **কেনা হবে না।** GitHub Pages-এর free ঠিকানা (`kalaboot.github.io` ধরনের) | ০ |
| Website hosting | সাধারণত $5+/মাস | **GitHub Pages (free)** — Phase 83 | ০ |
| Release hosting / download | — | **GitHub Releases (free, public repo)** — Phase 82 | ০ |
| Update server | — | **Velopack + GitHub Releases (free, open source)** — Phase 74 | ০ |
| CI (build/test) | — | **GitHub Actions (public repo-তে free)** — Phase 38 | ০ |
| Apple Developer (macOS notarisation) | **$99/বছর** (Apple-এর অফিসিয়াল পাতায় নিশ্চিত) | **কেনা হবে না।** macOS-এ unsigned .app GitHub-এ দেওয়া হবে; ব্যবহারকারী right-click → Open করে চালাবেন — Phase 86 | ০ |
| Google Play Console | $25 এককালীন (এক সূত্রে) | প্রযোজ্য নয় — KalaBoot desktop টুল, মোবাইল অ্যাপ নয় | ০ |
| Trademark / আইনজীবী | Paid | নিজে web search + USPTO/WIPO free search; প্রকাশের আগে আবার যাচাই (Phase 83-এর আগে) | ০ |

### ৪.৩ মোট খরচের হিসাব

| সময় | Paid খরচ (যদি সব paid পথ নেওয়া হতো) | KalaBoot-এর আসল খরচ |
|---|---|---|
| প্রথম বছর | Code signing ($129–$996) + Apple Developer ($99) + domain (~$15–$20) + hosting (~$60) ≈ **$300–$1,175** | **০ টাকা** |
| প্রতি বছর পরে | Signing renewal + Apple + domain + hosting ≈ **$300–$1,175/বছর** | **০ টাকা** |

**সতর্কতা:** উপরের paid মোট অঙ্ক বিভিন্ন উৎসের দামের যোগফল — এটা একটা অনুমান, কোনো কোট নয়। দামগুলো ব্যবহারের আগে আবার যাচাই করতে হবে। মূল কথা বদলায় না: paid পথে প্রতি বছর কয়েকশো ডলার লাগতো, KalaBoot-এর free পথে ০ টাকা লাগে।

---

## ৫. Free মডেলের ঝুঁকি ও মোকাবিলা

| # | ঝুঁকি | প্রভাব | মোকাবিলা |
|---|---|---|---|
| P1 | **Signing ছাড়া SmartScreen সতর্কতা** — ব্যবহারকারী ভয় পেয়ে install করবে না | MEDIUM | Self-sign + GitHub attestations; ডাউনলোড পাতায় পরিষ্কার নির্দেশনা; reputation সময়ের সঙ্গে বাড়ে (Rufus-ও একসময় unsigned ছিল) |
| P2 | **Free মানে "কম দামি" ভাবা** — কেউ কেউ free টুলকে কম বিশ্বাস করে | LOW | GPLv3 open source + GitHub-এ public code + SBOM + attestations — স্বচ্ছতাই আস্থা |
| P3 | **কোনো আয় নেই — রক্ষণাবেক্ষণের খরচ কে দেবে** | LOW | রক্ষণাবেক্ষণ agent দিয়ে, ০ টাকায়; hosting/CI সব free; কোনো সার্ভার খরচ নেই |
| P4 | **Donation না এলে** | LOW | Donation পরিকল্পনার অংশ নয় — KalaBoot donation-এর ওপর নির্ভর করে না |
| P5 | **পরে paid cert লাগলে** | MEDIUM | Phase 72-এ gate: ব্যবহারকারীর অনুমোদন ছাড়া কেনা হবে না; অনুমোদন দিলে বাজেট আবার লেখা হবে (Phase 4, §৪.৩) |

---

## ৬. সিদ্ধান্ত

1. **KalaBoot free forever** — v1.0-তে কোনো paid edition, trial সীমা, paywall, subscription, বিজ্ঞাপন নেই। এটা ব্যবহারকারীর ০ বাজেট সিদ্ধান্তের সঙ্গে মিলে যায়, আর GPLv3 port সিদ্ধান্তের সঙ্গেও।
2. **প্রতিযোগীদের দাম এই সিদ্ধান্তকে সমর্থন করে** — মূল প্রতিযোগীরা সবাই free; paid শুধু পাশের বিভাগে, আর সেখানেই paywall ব্যবহারকারীর অভিযোগের কারণ।
3. **সব খরচের free বিকল্প আছে** — signing (GitHub attestations + self-sign), domain/hosting (GitHub Pages), CI/release (GitHub Actions/Releases), update (Velopack)। মোট খরচ ০ টাকা।
4. **SignPath যাচাই বাকি** — Phase 72-এ যোগ্যতা যাচাই করে তবেই বিবেচনা করা হবে; এখন কোনো প্রতিশ্রুতি নয়।
5. **পরের ধাপ:** Phase 8 — Success Metrics (সাফল্যের মাপ ঠিক করা)।

---

## ৭. তথ্যসূত্র (যাচাই: 2026-12-24, public web search)

- PowerISO $39.95 এককালীন: poweriso.bitbucket.io/pricing.html (8 Nov 2026-এ poweriso.com থেকে পড়া); designwithfocus.com/blog/best-iso-software/ (Dec 2026-এ যাচাই করা); cysoro.com/blog/best-iso-burning-software/ (Dec 2026)
- AOMEI Pro $49.95/বছর: the64th.com/what-is-partition-assistant/ (21 Dec 2026, অফিসিয়াল pricing পাতা থেকে); geekbyter.com/review/disk-managers/aomei-partition-assistant-professional-review/ (8 Dec 2026) — lifetime দামে উৎসভেদ ($59.95 বনাম $69.95), যাচাই করতে হবে
- WinToUSB Pro $29.95 / Enterprise $199.95: Phase 5 report থেকে — এই দিনে আবার যাচাই করা হয়নি, ব্যবহারের আগে যাচাই করতে হবে
- Code signing দাম: postquantumfield.com/blog/code-signing-certificates-compared/ (1 Dec 2026-এ DigiCert/Sectigo/Azure পড়া); my-ssl.com/learn/code-signing-certificate-price (4 Dec 2026); softforja.com/blog/best-code-signing-software/ (10 Dec 2026); ssl.sh/compare/best-code-signing-certificate/ (10 Nov 2026) — reseller দাম ও SignPath free-র দাবি এই সূত্রগুলো থেকে, সরাসরি যাচাই করা হয়নি
- Apple Developer $99/বছর: developer.apple.com/programs/enroll/ (অফিসিয়াল)
- Domain .com ~$10–$20/বছর: canaibuild.com/guides/cost-to-build-and-host-an-ai-app/ (13 Nov 2026, Namecheap $15.98 register / $19.98 renew)
- আগের ধাপ: Phase 4 report (`docs/phase-4-planning-and-budget.md`, §৪ বাজেট ০), Phase 5 report (`docs/phase-5-competitor-research.md`, §২–§৩ দাম), Phase 6 report (`docs/phase-6-market-research.md`, §৪.২ অভিযোগ), Phase 10 PRD Draft (`docs/phase-10-prd-draft.md`, §৮ NG-10, §১১ OQ-03/OQ-05)
