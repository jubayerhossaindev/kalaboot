# KalaBoot UI/UX Final Verification Report — Wave 2, W10

**তারিখ:** ২০২৬-১২-২৫ (ঢাকা সময় রাত ~১৯:১০–১৯:৪৫)
**Worker:** W10 — side-by-side comparison + final report + exe link (Wave 2-এর শেষ worker)
**Commit:** `0e146be` (স্থানীয় HEAD-ও `0e146be` — মিলেছে)
**নিয়ম:** কোনো commit/push/source edit করা হয়নি। Budget 0। যা যাচাই হয়নি, তা "যাচাই হয়নি" লেখা হয়েছে।

---

## ১. সংক্ষিপ্ত verdict — "100% same" নয়

**না, KalaBoot-এর UI Figma reference-এর সঙ্গে 100% same নয়।** মাপা প্রমাণ:

| পরিমাপ | ফল |
|---|---|
| Pixel-diff, raw (theme-সহ, threshold 10, tolerance 1.0%) | **97.0–97.9% গরমিল** — সব জোড়ায় DIFF (exit 1) |
| Pixel-diff, theme-normalized (CI ছবি invert করে, threshold 25) | Main band **38–40%**, About **14.2%**, Update Policy **20.2%** — তবু DIFF |
| Pixel-diff, theme-normalized (threshold 60) | Main band **~13%**, About **9.8%**, Update Policy **13.0%** — তবু DIFF |
| Per-element geometry (visual grounding, ১৭টি control) | x-এ **−7 থেকে +15 px**, y-এ **−49 থেকে +48 px**, w-এ **−67 থেকে +56 px**, h-এ **−12 থেকে +1 px** গরমিল |

**সবচেয়ে বড় একক কারণ:** Figma reference **কালো (black) theme**-এ, আর CI screenshot **সাদা (light/system) theme**-এ render হয়েছে। একই theme-এ কোনো তুলনাই হয়নি — black-theme CI screenshot নেই, light-theme Figma reference-ও নেই। Theme বাদ দিলেও (invert করে মাপলেও) **10–40% structural গরমিল** থাকে: বাড়তি "Image option" row, খোলা advanced format options (৩টি checkbox), আলাদা section spacing, ছোট বোতাম (START/CLOSE 19 px বনাম Figma 27 px), ৫ icon + "Test speed" (Figma-তে ৪ icon), আলাদা লেখা (Update Policy/About-এর text Figma-র মতো নয়)।

**তবে এটা ব্যর্থতা নয় — এটা মাপা অবস্থা।** App খোলে, hang করে না, মূল layout/flow Rufus-এর মতোই আছে, idle READY bar খালি দেখা গেছে, crow কাকের মতোই দেখা যায়। নিচে যা মিলেছে, যা মেলেনি, আর যা যাচাই হয়নি — সব আলাদা করে লেখা হলো।

---

## ২. CI status — ✅ দুটো workflow-ই green

| Workflow | Run ID | Conclusion | সময় (ঢাকা) |
|---|---|---|---|
| CI | 51788860984 | ✅ success | ১৮:৫৯:৪৯–১৯:০৩:৫৬ |
| Windows GUI Test | 51788861053 | ✅ success | ১৮:৫৯:৪৯–১৯:০৭:০৩ |

- headSha: `0e146be740e6ee576a923ab327b512a473bf1e77`। শুধু latest run-ই চলেছে।
- CI job: build+test (ubuntu + windows), cargo audit, SBOM — সব success।
- Windows GUI Test job: windows-gui (build + test + launch smoke) — success।
- আগের run-এ (78a0435) PIL missing-এ GUI Test fail হয়েছিল — W8b-র fix-এ সেটা আর নেই।

---

## ৩. Exe — ⚠️ download link হয়নি (approval timeout)

**Exe আছে, link নেই।** Upload-এর চেষ্টা করা হয়েছিল, কিন্তু approval-এর সময় শেষ হয়ে গেছে:

- Upload চেষ্টা: `/opt/hatch/bin/remote-storage upload-file --path ~/workspace/kalaboot-ci-0e146be/kalaboot-windows-binaries/target/release/kalaboot.exe`
- ফল: `Error: file upload was not approved; nothing was uploaded` — `approval_expired`, approval_id `connector-attempt-35f6bc8c42bd9c46eb2279cb45958968e59f6eea32c2f2571d4cd24fc8f54e31`
- **আমি আবার চেষ্টা করিনি** — নির্দেশ অনুযায়ী, approval ছাড়া retry করা যাবে না। Link পেতে user-কে approval দিতে হবে, তারপর আবার upload চালাতে হবে।

**Exe-র আসল তথ্য (যাচাই করা):**

| বিষয় | মান |
|---|---|
| Local path | `~/workspace/kalaboot-ci-0e146be/kalaboot-windows-binaries/target/release/kalaboot.exe` |
| Size | 3,164,160 bytes |
| SHA-256 | `2591d434ceef2fe0cc41d8c081b644279c5adc61b8addaa3909dfc13b81369da` |
| Commit | `0e146be` |

⚠️ **Path-এ সংশোধন:** Task-এ লেখা path (`kalaboot-windows-binaries/kalaboot.exe`) ভুল — exe আসলে `kalaboot-windows-binaries/target/release/`-এর ভেতরে। প্রথম upload-চেষ্টা ওই ভুল path-এ `NotFound` হয়েছিল; সঠিক path-এ চেষ্টা করলে approval timeout হয়েছে। `kalaboot-cli.exe`-ও একই folder-এ আছে (823,296 bytes, sha256 `cf9dfcea…098df0c`)।

---

## ৪. Screenshot — ৮টি, OK=6, SKIP=6, ERROR=0

`~/workspace/kalaboot-ci-0e146be/` থেকে (W9b-র download, sha256 মিলেছে):

| # | ফাইল | Size | অবস্থা |
|---|---|---|---|
| 1 | `kalaboot-ui-screenshots-pywinauto/01-main.png` | 422×671 | OK — main window (collapsed) |
| 2 | `02-update-policy.png` | 502×371 | OK — Update Policy dialog |
| 3 | `03-checksum.png` | 527×269 | OK — Checksum dialog |
| 4 | `04-settings.png` | 520×300 | OK — Settings dialog |
| 5 | `05-about.png` | 558×444 | OK — About dialog |
| 6 | `06-log.png` | 641×611 | OK — Log dialog |
| 7 | `kalaboot-windows-binaries/gui-screenshot-01.png` | 1024×768 | PowerShell full-desktop — main window |
| 8 | `gui-screenshot-02.png` | 1024×768 | PowerShell full-desktop — ০১-এর প্রায় হুবহু একই state (শুধু পেছনের terminal log একটু scroll হয়েছে) |

**pywinauto SKIP ৬টি (expected, fail নয়):** 07-new-version (update check: up to date — আসলে update check fail করেছিল, §৭ দেখো), 08-download-iso (FIDO window আসেনি), 09-wue, 10-wrong-disk-warning, 11-iso-verify, 12-warning-dialog — সবগুলোই write flow / ISO / USB চায়, runner-এ তা নেই।

**সব CI screenshot light theme-এ।** Settings dialog-এ Theme: "System (follow Windows)" — runner-এর Windows (Windows Server 2025 Datacenter, Build 26100) light theme-এ চলছে বলে app-ও light-এ render হয়েছে। Figma reference (`docs/ui-reference/`, theme_captured: black) কালো theme-এ। **তাই একই theme-এ কোনো pixel তুলনা সম্ভব হয়নি।**

---

## ৫. Pixel-diff — `scripts/ui-compare.py` (W3), কোনো stretch করা হয়নি

**পদ্ধতি:** size gap থাকলে stretch করা হয়নি। Main-এ Figma frame (422×617, কোনো OS title bar নেই) বনাম app screenshot (422×671, উপরে ~29 px OS title bar আছে — row scan-এ মাপা: row 0–9 ফাঁকা সাদা, row 10–19 title text, row 29 থেকে app content)। তাই শুধু overlapping band crop করে মেলানো হয়েছে: Figma row 0–280 বনাম app client row 0–280 (screenshot row 29–309), আর Figma row 290–617 বনাম app client row 290–617। About-এ Figma PNG 558×445, app 558×444 — Figma-র শেষ ১ row কেটে 558×444 করা হয়েছে (stretch নয়, ১ px crop)।

### ৫.১ Raw diff (যেমন আছে, threshold 10, tolerance 1.0%)

| জোড়া | Diff | Pixel | Verdict |
|---|---|---|---|
| Update Policy (502×371 = 502×371, একই size) | **97.86%** | 182,255 / 186,242 | ❌ DIFF (exit 1) |
| About (558×444, ১ px crop-এর পর) | **97.93%** | 242,631 / 247,752 | ❌ DIFF (exit 1) |
| Main top band (422×280, header + Drive Properties) | **97.49%** | 115,195 / 118,160 | ❌ DIFF (exit 1) |
| Main bottom band (422×327, Format Options + Status) | **97.01%** | 133,872 / 137,994 | ❌ DIFF (exit 1) |
| Checksum (527×269 বনাম Figma 422×465) | — | — | ⚠️ **তুলনা করা যায়নি** — Figma step 5 standalone dialog নয়, main window-এর ভেতরে checksum panel-এর mock (debian ISO, আসল hash value-সহ); CI-টা standalone dialog, ISO ছাড়া "–" placeholder-সহ |
| Log (641×611 বনাম Figma 422×377) | — | — | ⚠️ **তুলনা করা যায়নি** — Figma step 11 আসল dialog-এর mock frame (422×377); আসল dialog 641×611 (spec: 366×326 DLU) |
| Settings (520×300) | — | — | ⚠️ **Figma reference-ই নেই** — `docs/ui-reference/`-এ ১২টি PNG-র মধ্যে Settings dialog নেই |

### ৫.২ Theme-normalized diagnostic (CI ছবি invert করে — theme-এর প্রভাব বাদ দিয়ে)

Raw 97%+ মূলত theme inversion (সাদা bg বনাম #141416 bg)। Invert করার পর:

| জোড়া | thr 10 | thr 25 | thr 40 | thr 60 |
|---|---|---|---|---|
| Main top band | 97.88% | 38.13% | 23.94% | 13.32% |
| Main bottom band | — | 40.09% | 28.57% | 13.69% |
| About | 87.90% | 14.20% | 12.47% | 9.78% |
| Update Policy | 87.76% | 20.16% | 15.48% | 12.96% |

(তুলনার জন্য: invert না করে thr 60-এও raw diff 94.8–96.6% থাকে — theme-ই প্রধান কারণ। Blur + invert করলেও 80–88% থাকে, কারণ Figma-র "কালো" #141416=20, invert-করা সাদা 0 — ২০-এর পার্থক্য threshold 10-এর বেশি।)

**পড়ার নিয়ম:** threshold বাড়ালে font AA / ১–২ px shift / রঙের ছোট পার্থক্য মাফ হয়। thr 60-এও Main-এ **~13%** গরমিল থাকে — এটা আর theme নয়, আসল structural পার্থক্য (বাড়তি row, খোলা checkbox, আলাদা spacing, আলাদা লেখা)। কোনো threshold-এই কোনো জোড়া 1.0% tolerance-এর নিচে আসেনি — **সব DIFF**।

### ৫.৩ কেন pixel-diff এত বেশি — সৎ ব্যাখ্যা

1. **Theme উল্টো** (সবচেয়ে বড়): প্রায় প্রতিটা pixel-এর রং উল্টো।
2. **Layout shift:** একই control ৪–৪৯ px এদিক-ওদিক (পরের section দেখো) — text-heavy UI-তে ১–২ px shift-ই প্রায় সব text pixel-কে গরমিল বানায়।
3. **Font rendering আলাদা:** Figma mock-এর font/weight বনাম native Win32 Segoe UI।
4. **আসল structural পার্থক্য:** নিচের list দেখো।

**সীমা:** pixel-diff "কেন" গরমিল তা বলে না; সংখ্যাগুলো শুধু "কতটা" বলে। "কেন"-টা visual grounding + চোখে দেখা থেকে নেওয়া হয়েছে।

---

## ৬. Per-element comparison — CI main (01-main.png) বনাম Figma Step 1

**পদ্ধতি:** `muse.visual_grounding` দিয়ে দুই ছবিতেই প্রতিটা control-এর bounding box মাপা হয়েছে। App-এর y থেকে OS title bar-এর **29 px** বাদ দিয়ে client coordinate করা হয়েছে (row scan-এ মাপা)। Grounding-এর নির্ভুলতা আনুমানিক **±5 px** — ৫ px-এর কম পার্থক্যকে "মিলেছে" ধরা হয়েছে। Figma-র rect `spec.json` step 1-এর সঙ্গে cross-check করা হয়েছে (যেমন START: spec-এ (212.3, 539.4, 95.9, 24.9), grounding-এ (211, 511, 97, 26) — y-তে ~28 px তফাৎ, কারণ grounding footer-সহ পুরো frame-কে ধরেছে; spec-এর মানই ঠিক ধরা হয়েছে যেখানে grounding সন্দেহজনক)।

| # | Control | Figma (x, y, w, h) | App client (x, y, w, h) | Δx | Δy | Δw | Δh | মন্তব্য |
|---|---|---|---|---|---|---|---|---|
| 1 | Crow logo (header) | (15, 7, 69, 38) | (21, 15, 55, 30) | +6 | +8 | −14 | −8 | App-এর crow ছোট; তবে দেখতে কাকই লাগে (spec 56×26-এর কাছাকাছি) |
| 2 | Device combo | (28, 117, 366, 24) | (21, 104, 380, 25) | −7 | −13 | +14 | +1 | App-এর combo চওড়া, বাম margin কম (21 বনাম 28) |
| 3 | Boot selection combo | (28, 166, 248, 24) | (21, 151, 260, 23) | −7 | −15 | +12 | −1 | একই ধরন |
| 4 | `#` (hash) button | (280, 166, 26, 24) | (289, 150, 25, 24) | +9 | −16 | −1 | 0 | প্রায় মিলেছে (y-ছাড়া) |
| 5 | SELECT button | (310, 166, 61, 24) | (323, 150, 78, 24) | +13 | −16 | +17 | 0 | App-এর SELECT চওড়া (split chevron-সহ মোট ~78 px) |
| 6 | Partition scheme combo | (28, 214, 178, 24) | (21, 224, 170, 22) | −7 | **+10** | −8 | −2 | নিচে নেমেছে — কারণ App-এ বাড়তি "Image option" row আছে (§৬.১) |
| 7 | Target system combo | (216, 214, 178, 24) | (231, 224, 170, 22) | +15 | **+10** | −8 | −2 | একই কারণ |
| 8 | Show advanced drive properties | (28, 246, 366, 24) | (22, 249, 299, 20) | −6 | +3 | **−67** | −4 | App-এর বোতাম পুরো চওড়া নয় — ডানদিকে ~67 px ফাঁকা |
| 9 | Volume label input | (28, 343, 366, 28) | (21, 298, 380, 25) | −7 | **−45** | +14 | −3 | App-এ ~45 px উপরে — Figma-র section gap বড়, App compact |
| 10 | File system combo | (28, 391, 179, 25) | (21, 347, 170, 23) | −7 | **−44** | −9 | −2 | একই কারণ |
| 11 | Cluster size combo | (216, 391, 178, 25) | (231, 347, 170, 23) | +15 | **−44** | −8 | −2 | একই কারণ |
| 12 | Show/Hide advanced format options | (28, 424, 366, 24) | (21, 375, 322, 21) | −7 | **−49** | **−44** | −3 | App-এ খোলা অবস্থায় "Hide…" লেখা; বোতামও ছোট |
| 13 | Progress bar (READY) | (28, 478, 366, 24) | (21, 494, 380, 18) | −7 | +16 | +14 | **−6** | App-এর bar ৬ px চাপা |
| 14 | START button | (211, 511, 97, 26) | (224, 515, 81, 18) | +13 | +4 | −16 | **−8** | App-এর START ছোট (81×18 বনাম 97×26) |
| 15 | CLOSE button | (315, 511, 79, 26) | (320, 515, 81, 18) | +5 | +4 | +2 | **−8** | একই — উচ্চতা ৮ px কম |
| 16 | Icon row (নিচের icon-গুলো) | (28, 511, 94, 26) | (22, 536, 150, 22) | −6 | **+25** | **+56** | −4 | App-এ ৫ icon + "Test speed" বোতাম — D-11, দেখেই বোঝা যায় |
| 17 | Footer | (0, 560, 422, 29) | (21, 608, 300, 17) | — | **+48** | — | — | ⚠️ w/h তুলনীয় নয় (Figma-তে পুরো footer band, App-এ শুধু text লাইন মাপা হয়েছে); y +48 px-ই আসল তথ্য — App-এর window লম্বা (671 বনাম 617) |

**সারাংশ:** একটাও control চার দিকেই (x, y, w, h) ৫ px-এর ভেতরে মেলেনি। y-এর পার্থক্য section-ভেদে চিহ্ন বদলায় (−16 থেকে +48) — মানে এটা uniform shift নয়, **section spacing-ই আলাদা**। সবচেয়ে বড় গরমিল: Volume/FS/Cluster −44/−49 px, footer +48 px, expander বোতাম −44/−67 px চওড়া, icon row +56 px চওড়া।

### ৬.১ Structural পার্থক্য (শুধু px নয় — জিনিসপত্রের উপস্থিতি/অনুপস্থিতি)

| # | বিষয় | Figma Step 1 | CI App (01-main.png) |
|---|---|---|---|
| S1 | "Image option" row ("Standard Windows installation") | ❌ নেই | ✅ আছে — Boot selection আর Partition scheme-এর মাঝে (এই row-ই scheme/target-কে +10 px নামিয়েছে) |
| S2 | Advanced format options | বন্ধ (collapsed) — শুধু "Show advanced format options" বোতাম | **খোলা (expanded)** — "Quick format" ✓, "Create extended label and icon files" ✓, "Check device for bad blocks" + "1 pass" combo দেখা যাচ্ছে |
| S3 | Section header-এ নম্বর badge (①②③) | ✅ আছে (Drive Properties ①, Format Options ②, Status ③) | ❌ নেই — শুধু bold লেখা + ডানে rule line |
| S4 | "SHA-256: select an ISO to verify" লাইন | ❌ নেই (Status section-এ শুধু READY bar) | ✅ আছে — Status header-এর নিচে, READY bar-এর উপরে |
| S5 | Icon row | ৪টি icon | **৫টি icon + "Test speed" বোতাম** (D-11) |
| S6 | Footer | "0 devices found" (বামে) + "00:00:00" (ডানে) | "2 device(s) found • 00:00:00" + নিচে "KalaBoot v1.0.0 • WCAG 2.2 AA • Gate: WCAG 2.2" |
| S7 | বোতামের নিচে খালি box | ❌ নেই | ✅ আছে — icon row-এর নিচে পুরো চওড়া খালি bordered box (~17 px উঁচু, screenshot y≈611–628) — **D-14-এর "দ্বিতীয় খালি bar" চোখে দেখে নিশ্চিত হলো** (§৭) |
| S8 | OS title bar | ❌ নেই (Figma frame client-only) | ✅ আছে — "KalaBoot — Bootable USB Creator", ~29 px (এই কারণে সব app y-তে 29 px offset) |
| S9 | Header-এ version | "v1.0.0" chip (ডানে, গোল pill) | "v1.0.0" plain text (ডানে উপরে) |
| S10 | "?" help বোতাম (Target system-এর পাশে) | ✅ আছে (spec: (357.1, 218.5, 14.2, 14.2)) | ❌ CI screenshot-এ দেখা যায়নি |

---

## ৭. CI screenshot থেকে নতুন পাওয়া বিষয় (W6-এ ছিল না)

### ৭.১ Dialog-এর নিচের অংশ কাটা যাচ্ছে — নতুন, গুরুত্বপূর্ণ

তিনটি dialog-এই নিচের content capture-এর কিনারায় কাটা:

| Dialog | যা দেখা গেছে |
|---|---|
| Update Policy (502×371) | "Check now" বোতাম পুরো দেখা যায়, কিন্তু তার নিচের **"Close" বোতাম অর্ধেক কাটা** (শুধু উপরের অর্ধেক + "Cl…" লেখা দেখা যায়, zoom করে নিশ্চিত)। "Include beta versions" row-ও কিনারায়। |
| About (558×444) | **"License" আর "OK" বোতাম একদম দেখা যায় না** — capture-এর নিচে নেই। প্রথম paragraph-এর ডানদিকের লেখা কাটা ("Released", "Pete Batard," অর্ধেক)। নিচের ~১৫ px-এ main window-এর READY bar উঁকি দিচ্ছে। |
| Checksum (527×269) | বামের label কাটা ("MD5" অর্ধেক, "SHA-…" পড়া যায় না), ডানের **"Copy SHA-256" বোতাম কাটা**, নিচের note লাইন ("All four checksums are computed…") অর্ধেক কাটা, নিচের ~২৫ px-এ main window উঁকি দিচ্ছে। |

**সম্ভাব্য কারণ (প্রমাণ-ভিত্তিক অনুমান, নিশ্চিত নয়):** dialog-গুলো 502×371 / 558×444 / 527×269 size-এ window হিসেবে বানানো হয়েছে **title bar-সহ** (~29–31 px), কিন্তু ভেতরের content ওই পুরো height ধরে সাজানো — ফলে client area ~30 px ছোট হয়ে নিচের ~30 px overflow করে। Main window-এ এই সমস্যা নেই (footer পুরো দেখা যায়)। **যাচাই হয়নি:** এটা আসল Windows-এও হয় কিনা, নাকি শুধু pywinauto capture-এর offset — আবার screenshot নিয়ে (বা আসল PC-তে) যাচাই লাগবে।

### ৭.২ D-14 — দ্বিতীয় খালি bar: চোখে দেখে নিশ্চিত ✅

Main window-এ READY bar-এর নিচে, icon row-এর নিচে, পুরো চওড়া একটা **খালি bordered box** আছে (screenshot y≈611–628, ~17 px উঁচু; row scan-এ y=611 আর y=628-এ পুরো চওড়া horizontal border line পাওয়া গেছে)। Figma-তে এরকম কিছু নেই। W6-এ D-14 ❓ ছিল ("real Windows screenshot ছাড়া বন্ধ করা যাবে না") — CI screenshot-এ bar-টা স্পষ্ট দেখা যাচ্ছে, তাই **D-14 এখন "আছে" হিসেবে নিশ্চিত**। কোন control এটা (inline log pane নাকি status line) — code দেখে নিশ্চিত করা হয়নি।

### ৭.৩ Log dialog — লেখা জড়িয়ে যাচ্ছে + update check fail

Log dialog-এ (06-log.png) লেখা: `Language: English (English) (en-US)KalaBoot 1.0.0 – Ready.2 device(s) found.Update check failed: Win32 error 2148270105` — লাইনগুলোর মাঝে **space/newline নেই** ("(en-US)KalaBoot", "Ready.2 device(s)")। আর update check runner-এ **fail করেছে: Win32 error 2148270105 (0x800C0019)** — এ কারণেই 07-new-version SKIP হয়েছে ("no newer version" নয়, check-টাই fail)। Log dialog-এর বাকি ~৮০% জায়গা ফাঁকা সাদা — Figma step 11-এর মতো Clear/Save/Close বোতাম CI capture-এ দেখা যায়নি (নিচে কাটা থাকতে পারে, §৭.১-এর মতো)।

### ৭.৪ Render-level-এ যা মিলেছে বলে দেখা গেল (positive)

- ✅ Main window খোলে, **hang নেই** — CI runner-এ (আসল Windows Server 2025) window render হয়েছে, pywinauto ৬টি screenshot নিয়েছে। (W8-র hang fix-এর পর এটাই প্রথম আসল-Windows প্রমাণ — তবে user-এর নিজের PC-তে যাচাই এখনো বাকি।)
- ✅ **Idle READY bar খালি** — READY bar-এ সবুজ fill নেই, শুধু "READY" লেখা (P0-2 render-এ মিলেছে)।
- ✅ **Crow কাকের মতোই দেখা যায়** — light theme-এ কালো কাক, perched shape স্পষ্ট (desktop screenshot-এও)।
- ✅ Device combo-তে ২টি device, Partition GPT, Target UEFI (non-CSM), FS NTFS, Cluster "4096 bytes (Default)" — ভরা অবস্থায় দেখা গেছে।
- ✅ Tooltip কাজ করে — desktop screenshot-এ "Click to select or download an image…" tooltip দেখা যাচ্ছে।
- ✅ Footer পুরো দেখা যায় — "2 device(s) found • 00:00:00" + "KalaBoot v1.0.0 • WCAG 2.2 AA • Gate: WCAG 2.2"।
- ✅ Section header-এ bold লেখা + ডানে rule line দেখা যায় (D-17 render-এ মিলেছে)।
- ✅ 💾 icon floppy-disk glyph হিসেবে render হয়েছে (icon row zoom-এ দেখা গেছে, D-23)।
- ✅ Checksum dialog-এ ৪টি hash field (MD5/SHA-1/SHA-256/SHA-512) + Copy বোতাম + note লাইন আছে — ISO ছাড়া "–" দেখায়।

---

## ৮. খোলা gap-এর তালিকা (কিছুই লুকানো হয়নি)

### ৮.১ W6-এর ❌ ৬টি — এখনো খোলা (CI screenshot-এও বহাল)

| ID | বিষয় | CI screenshot-এ অবস্থা |
|---|---|---|
| D-02 | ISO সিলেক্ট করলেই auto-verify শুরু (Rufus-এ `#` না চাপলে নয়) | ❌ খোলা — code-এ `app.rs:4561`-এ auto-verify আছে; CI-তে ISO ছিল না বলে render-এ দেখা যায়নি। **সিদ্ধান্ত লাগবে।** |
| D-11 | Toolbar-এ ৫ icon + "Test speed" (Rufus-এ ৪ icon, আর কিছু নেই) | ❌ **CI screenshot-এ চোখে দেখে নিশ্চিত** — ৫ icon + "Test speed" বোতাম স্পষ্ট |
| D-18 | "No new version" জানায় না (শুধু log-এ লেখে) | ❌ খোলা — runner-এ update check fail করলেও user-কে কিছু জানানো হয়নি, শুধু log-এ "Update check failed" |
| D-20 | SHA-512 hint নেই ("Use <Alt>-<H> to enable") | ❌ খোলা — Figma step 5-এ hint-টা আছে, CI checksum dialog-এ SHA-512 field-এ শুধু "–", hint দেখা যায়নি |
| D-21 | Quick/Extended checkbox device-গেটেড নয় | ❌ খোলা (code-level) — CI-তে ২টি device ছিল বলে render থেকে বিচার করা যায়নি; device ছাড়া অবস্থার screenshot নেই |
| D-28 | উইন্ডোর আকার Rufus-parity নয় | ❌ খোলা — App 422×671 (collapsed) / 719 (expanded); Rufus collapsed ≈477×517। **ইচ্ছাকৃত আকার** (header + log pane-এর জন্য), parity নয় |

### ৮.২ W6-এর ⚠️ ৫টি — আংশিক

| ID | বিষয় | অবস্থা |
|---|---|---|
| D-01 | Volume label hyphen হারায় (filter শুধু alphanumeric + `_` রাখে) | ⚠️ — CI-তে ISO ছিল না, label খালি; render থেকে যাচাই হয়নি |
| D-10 | Status bar এক লাইনে (Rufus-এ দুই pane) | ⚠️ — "Using image:" + timer আছে, কিন্তু এক লাইনে |
| D-22 | Combo-তে tooltip নেই, CSM "?" বোতাম নেই | ⚠️ — icon/button-এ tooltip আছে (desktop screenshot-এ দেখা গেছে); combo tooltip / "?" বোতাম নেই |
| D-23 | 💾 icon এখন সরাসরি save না করে Log dialog খোলে | ⚠️ — আচরণ বদলেছে; user-কে জানানো দরকার |
| D-26 | About dialog: credits/content পার্থক্য, icon slot খালি | ⚠️ — CI About-এ প্রথম paragraph + copyright box দেখা গেছে; Figma-র দ্বিতীয় box / License-OK বোতাম capture-এ কাটা (§৭.১) |

### ৮.৩ W6-এর ❓ — CI screenshot-এ যা মিলল / যা মিলল না

| ID | বিষয় | অবস্থা |
|---|---|---|
| D-14 | দ্বিতীয় খালি bar | ✅ **নিশ্চিত — bar-টা আছে** (§৭.২)। ❓ থেকে "আছে"-তে গেল |
| V-01 | Rendered dark mode (দুই প্যালেটের সংঘাত) | ❓ **যাচাই হয়নি** — CI screenshot সব light theme; dark-mode render-এর কোনো CI screenshot নেই |
| V-07 | White mode readable কিনা | ⚠️ আংশিক — light-mode render পড়া যায় (কালো লেখা, সাদা bg), কিন্তু Figma-তে light reference নেই বলে তুলনা হয়নি; WCAG contrast মাপা হয়নি |
| V-12 | Icon glyph/dropdown রঙ system-নির্ভর | ❓ যাচাই হয়নি — icon-গুলো light theme-এ দেখা গেছে, রঙের সঠিকতা মাপা হয়নি |
| P1-3 | বাংলা danger panel wrap (২ লাইনে আঁটে কিনা) | ❓ যাচাই হয়নি — CI screenshot ইংরেজি locale-এ; বাংলা render নেই |
| P1-4 | Section divider render | ✅ দেখা গেছে — header-এ rule line আছে |
| V-04 | Dialog খুললে focus ভেতরে যায় না | ❓ যাচাই হয়নি — screenshot থেকে focus বোঝা যায় না (শুধু Settings-এ OK বোতামে focus rect দেখা গেছে) |

### ৮.৪ pywinauto SKIP ৬ screen — যাচাই হয়নি

07-new-version, 08-download-iso, 09-wue, 10-wrong-disk-warning, 11-iso-verify, 12-warning-dialog — এগুলো write flow / ISO / USB ছাড়া ধরা যায় না। **আসল USB + ISO দিয়ে আসল PC-তে (বা VM-এ) যাচাই লাগবে।** বিশেষ করে WUE dialog আর Warning dialog (START চাপলে আসে) — এগুলো ছাড়া write flow-র UI যাচাই হয়নি।

### ৮.৫ Theme / reference gap — সবচেয়ে বড় যাচাই-গ্যাপ

- **White mode PNG নেই** — Figma reference শুধু black theme-এ (`theme_captured: black`)। Light-mode Figma reference নেই।
- **Black-theme CI screenshot নেই** — runner light theme-এ চলায় সব screenshot light-এ। একই theme-এ তুলনা করার উপায় নেই।
- **Figma frame gap:** Step 1 frame 422×**617**, app full window 422×**719**, pywinauto main screenshot 422×**671** (collapsed) — তিনটা আলাদা height। এটা reference-frame-এর gap, code bug নয় (W8 §২)। কিন্তু এর মানে: Figma frame-কে 719/671-এ sync না করা পর্যন্ত **কোনো full-window pixel তুলনাই অর্থবহ হবে না**।
- **Wine ≠ আসল Windows:** W7-এর Wine evidence (hang নেই) পুরনো snapshot-এর (W1-এর শেষ edit-এর আগের)। CI runner-এর screenshot আসল Windows-এর প্রমাণ, Wine-এর নয় — তবে সেটা Windows Server 2025 runner, user-এর নিজের PC নয়।
- **Collapse (danger section লুকানো) বাস্তবে কাজ করে কিনা** — যাচাই হয়নি (আগের open item; statically কারণ পাওয়া যায়নি)।
- **Hang fix আসল PC-তে যাচাই হয়নি** — CI runner-এ window খুলেছে, এটাই প্রমাণ; user-এর PC-তে exe চালিয়ে দেখা বাকি।

### ৮.৬ Interaction audit-এর বাকি খোলা বিষয় (W6 §৩)

- **V-08 ❌:** Boot combo-তে ১টাই item (ISO-র নাম); Rufus-এর ১০ boot-type নেই — সিদ্ধান্ত লাগবে।
- **V-10 ⚠️:** Combo tooltip নেই, CSM "?" বোতাম নেই।
- **V-12 ⚠️:** Progress bar paint পথে `CreateFontW` এখনো আছে কিনা নিশ্চিত নয়।
- **V-13 ⚠️:** Dialog-এ hover state নেই (main window-এ আছে)।
- **V-17 ⚠️:** FIDO dropdown-এর feedback শুধু Log-এ, বোতাম/bare-এ নয়।
- **New Version Download live wiring বাকি** (P0-6-এর নোট) — Download চাপলে শুধু log হয়।

---

## ৯. "100% same" হতে আর কী লাগবে

1. **একই theme-এ screenshot:** runner-কে dark theme-এ চালিয়ে (বা app-কে Black mode force করে) black-theme CI screenshot নেওয়া, অথবা Figma-র light-mode reference বানানো। এখনকার 97%+ diff-এর বেশিরভাগটাই theme।
2. **Figma frame sync:** Step 1 frame-কে app-এর আসল size-এ (collapsed 671 / expanded 719) sync করা, যাতে full-window pixel-diff অর্থবহ হয়।
3. **Dialog clipping fix (§৭.১):** dialog size title bar-সহ হিসাব করা, যাতে Close/License/OK বোতাম কাটা না যায় — তারপর আবার screenshot নিয়ে যাচাই।
4. **D-02 / V-08 সিদ্ধান্ত:** auto-verify বন্ধ করা হবে কিনা, boot combo-তে ১০ type যোগ হবে কিনা — এগুলো behavior সিদ্ধান্ত, user-এর অনুমোদন লাগবে।
5. **বাকি ৬ screen-এর যাচাই:** USB + ISO দিয়ে আসল PC/VM-এ WUE, Warning, ISO-verify, Download-ISO, New Version, Wrong-disk-warning।
6. **D-11 / D-18 / D-20 / D-21 / D-28-এর fix** (বা ইচ্ছাকৃত পার্থক্য হিসেবে লিখিত সিদ্ধান্ত)।
7. **D-14-এর খালি bar-টা কী** — control চিহ্নিত করে রাখা বা সরানো।

---

## ১০. তথ্যসূত্র (সব ফাইল যাচাই করা হয়েছে)

| উৎস | Path |
|---|---|
| CI re-watch রিপোর্ট | `docs/ui-verification/w9b-report.md` |
| Merge রিপোর্ট (frame gap) | `docs/ui-verification/w8-report.md` |
| Pixel-diff tool + usage | `scripts/ui-compare.py`, `docs/ui-verification/w3-report.md` |
| UX audit checklist | `docs/ui-verification/ux-audit-checklist.md` |
| Figma reference (12 PNG + spec) | `docs/ui-reference/` (`spec.json` — step 1 controls, step 5/9/10/11-এর `rufus_dialog_size`) |
| CI screenshot + exe | `~/workspace/kalaboot-ci-0e146be/` (pywinauto ৬ + PowerShell ২ + `target/release/kalaboot.exe`) |
| এই যাচাইয়ের কাজের ফাইল | `/tmp/w10/` (crop/invert/blur copy + `*.json` diff রিপোর্ট — `/tmp`, স্থায়ী নয়) |

**যাচাইয়ের সীমা:** শুধু CI screenshot + Figma PNG + code-পড়া প্রমাণ ব্যবহার করা হয়েছে। কোনো build/test চালানো হয়নি, কোনো source file edit করা হয়নি, কোনো commit/push করা হয়নি। Visual grounding-এর নির্ভুলতা ±5 px। Pixel-diff threshold 10 (W3 default), tolerance 1.0% — কোনো threshold-এই কোনো জোড়া MATCH হয়নি।
