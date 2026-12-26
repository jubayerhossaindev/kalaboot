# KalaBoot UI Parity Round 2 — রিপোর্ট (আংশিক: CI pending)

**তারিখ:** ২০২৬-১২-২৬ (ঢাকা সময় সকাল)
**Local commit:** `7d850aa` — "UI parity round 2: dialog clipping fix, main-window Figma sync, same-theme CI screenshots"
**ভিত্তি:** `docs/uiux-final-verification-report.md` (commit `0e146be`-র মাপা verdict, ২০২৬-১২-২৫)
**নিয়ম:** কোনো exe upload/link করা হয়নি। Budget 0।

> ⚠️ **এই রিপোর্ট আংশিক।** Code fix + merge + local test শেষ, Figma sync শেষ — কিন্তু **push আটকে গেছে** (নিচে §৭ দেখো), তাই **CI চলেনি, same-theme pixel-diff মাপা হয়নি**। "100% same"-এর চূড়ান্ত verdict দেওয়া যাচ্ছে না — push হয়ে CI green + comparison শেষ হলে এই রিপোর্ট আপডেট করতে হবে।

---

## ১. কী ঠিক হলো

| # | বিষয় (report ref) | অবস্থা |
|---|---|---|
| 1 | Dialog bottom কাটা (§৭.১) — Update Policy "Close" অর্ধেক, About "License"/"OK" নেই, Checksum "Copy SHA-256" কাটা | ✅ **Root cause নিশ্চিত + fix** — `dialogs.rs:852` `open_dialog()`: client size সরাসরি window size হিসেবে `CreateWindowExW`-এ দেওয়া হতো; caption (~30 px) client area খেয়ে ফেলত। এখন `AdjustWindowRectExForDpi()` দিয়ে client→window rect convert (per-monitor DPI)। একটাই জায়গা, সব dialog এখান দিয়ে যায় (Warning, WUE, Checksum, Settings, About, License, Update Policy, New Version, Log)। Windows render-এ যাচাই CI screenshot-এ বাকি। |
| 2 | Same-theme তুলনা (§৫, §৮.৫) | ✅ **CI-তে ব্যবস্থা হয়েছে** — workflow-এ light run + dark run (registry `AppsUseLightTheme=0`/`SystemUsesLightTheme=0`, `app.rs:939–943` launch-এ সরাসরি পড়ে — broadcast/relogin লাগে না)। `ui-compare.py`-তে `--theme`/`--reference-theme`, theme-mismatch warning, `--commit` provenance। Force-Black CLI flag কোডে নেই — ভবিষ্যতের কাজ হিসেবে নোট করা আছে। |
| 3 | Figma frame sync (§৮.৫) | ✅ **শেষ** — kalaboot-figma-ui space: Step 1 frame এখন 422×719 expanded / 422×671 collapsed (toggle-সহ), mobile Boot-selection লেবেল wrap হয়ে পুরোটা দেখায় (123 px overflow ঠিক), Step 1 + ৫ dialog-এর labelled White-mode reference frame যোগ হয়েছে (bg #FFFFFF, text #111111, field #FFFFFF, border #767676)। |
| 4 | Structural S1–S10 (§৬.১) | ✅ **বেশিরভাগ শেষ** — S1 Image option শুধু Windows ISO-তে দেখায়; S2 advanced format default collapsed; S5 icon row ৪টা (theme toggle + "Test speed" hidden); S7/D-14 খালি box চিহ্নিত (inline log pane `ID_LOG`) + hidden; S3 নম্বর badge ①②③; S10 Target "?" help বোতাম (Rufus MSG_151/152)। S4 SHA-256 লাইন + S6 footer + S9 version chip — অপরিবর্তিত (রিপোর্টে সিদ্ধান্ত হিসেবে নোট করা হয়নি — পরের round-এ দেখতে হবে)। |
| 5 | Per-element geometry (§৬) | ✅ **১৭টার মধ্যে ১৬টা ৫ px-এর ভেতরে** (Group B-র নিজের হিসাব, collapsed state, spec.json-এর বিপরীতে) — margin 14→28, width 378→366, START 96×25, CLOSE 79×25, progress bar 24 px, expander 366×24। বাকি: crow (header paint, আগের মতোই) আর footer version লাইন +25 px (structural — Figma-র একটাই footer band, app-এ status + version দুটো row)। |
| 6 | D-18 / D-20 / D-21 / D-28 | ✅ D-18: "No new version" status line-এ জানায়; ✅ D-20: SHA-512 hint ("Use <Alt>-<H> (in the main application window) to enable") + **Alt+H handler যোগ হয়েছে** (`WM_SYSKEYDOWN`, flag toggle, শুধু দেখানো নিয়ন্ত্রণ করে); ✅ D-21: Quick/Extended device-গেটেড; ✅ D-28: লিখিত সিদ্ধান্ত — Figma spec (422×719/671) জিতবে, Rufus parity নয়, size বদলানো হয়নি। |
| 7 | Log জড়িয়ে যাওয়া (§৭.৩) | ✅ Root cause: `lines.join("\n")` — Win32 multiline EDIT lone `\n` গিলে ফেলে। `join("\r\n")` করা হয়েছে। |
| 8 | Uncommitted report | ✅ `docs/uiux-final-verification-report.md` এই round-এর commit-এ যোগ হয়েছে। |

## ২. Update-check fail-এর কারণ (তদন্ত, §৭.৩)

`Win32 error 2148270105` = `0x800C0019` — TLS certificate validation fail (URLMON/WinINet)। Call chain: `dialogs_ext.rs:1548` `check_for_updates()` → `https://kalaboot.org/version.txt` → `URLDownloadToFileW`। এই VM থেকে যাচাই: `kalaboot.org` resolve হয়, কিন্তু HTTPS-এ সার্ভার handshake-এর মাঝে সংযোগ ছেড়ে দেয় (curl empty reply) — বৈধ cert + `version.txt` কিছুই serve করে না। **User-এর PC-তেও একই fail হবে** — runner-এর দোষ নয়, সার্ভার-সাইড। Fix: kalaboot.org-এ valid TLS cert সহ `version.txt` publish করা, অথবা URL GitHub raw-এ সরানো।

## ৩. Local verification (যাচাই করা হয়েছে)

- `cargo test --workspace` (Linux): **৭৭৮ passed, 0 failed, 1 ignored** — আগের সমান।
- `cargo fmt --all -- --check`: clean। `cargo clippy --workspace --all-targets` (Linux): clean।
- Windows-GNU clippy: প্রথমে 1 error (Group B-র D-18 কাজে `&str` vs `String`, `app.rs:5059`) + 1 warning — দুটোই merge-এ ঠিক করা হয়েছে, এখন clean।
- `figma_spec_conformance` integration test: 3 fail ছিল (stale expectation) — `figma_expected.json` + test নতুন Figma-true মানে আপডেট করা হয়েছে, এখন **10/10 pass**। App-এর layout মান বদলানো হয়নি।

## ৪. যা যাচাই হয়নি (CI pending)

- আসল Windows runner-এ build + hang নেই + first paint — CI-তে বাকি।
- Dialog কাটা ঠিক হয়েছে কিনা screenshot প্রমাণ — CI dark/light screenshot-এ বাকি।
- Same-theme pixel-diff % (আগে vs পরে) — CI screenshot + `ui-compare.py` দিয়ে মাপা বাকি।
- Per-element grounding CI screenshot-এ — বাকি।
- ①②③ glyph, 25 px START/CLOSE, hide/show transition — আসল Windows-এ দেখা বাকি।

## ৫. জানা ঝুঁকি / খোলা বিষয়

1. **Combined-open state overflow:** Image row (49 px) + format open (44 px) একসাথে হলে window 812 px (expanded) / 764 px (collapsed) — 768 px স্ক্রিনের work area (~728 px) ছাড়িয়ে যায়, footer taskbar-এর পেছনে যাবে। একা-একা প্রতিটা state ফিট করে। Fixed 719 window + Figma-true layout-এর গাণিতিক ফল।
2. **Footer version লাইন +25 px** (structural, §১.৫ দেখো)।
3. **Progress bar +4 px** (506-এর বদলে 510) — section chain-এ আর জায়গা নেই।
4. **Theme toggle + "Test speed" hidden, কিন্তু code রয়ে গেছে** (reversible)। 💾 সরানো হয়নি — Figma-র ৪র্থ icon-ই "Show the log", 💾-ই Log dialog খোলার একমাত্র পথ।
5. **D-18 popup নয়, status line** — ইচ্ছাকৃত: check startup-এ auto চলে, Rufus-ও তখন চুপ থাকে।
6. **Dark run-এ 02-update-policy ও 07-new-version SKIP হওয়া expected** — light run-এই `UpdateInterval` save হয়ে যায়।

## ৬. User-এর কাছে চাওয়ার decision (আগের মতোই pending — কিছুই সিদ্ধান্ত নেওয়া হয়নি)

- **D-02 auto-verify:** ISO সিলেক্ট করলেই verify শুরু হবে কিনা (`app.rs:4561`-এ auto-verify আছে)। ছোঁয়া হয়নি।
- **V-08 boot combo:** Rufus-এর ১০ boot-type যোগ হবে কিনা। ছোঁয়া হয়নি।
- **Group C Patch 3 (WUE dialog Rufus default checked):** user-visible আচরণ বদলায় — explicit approval ছাড়া ছোঁয়া হয়নি।

## ৭. Push blocker — CI চলেনি কেন

Commit `7d850aa` local-এ আছে (`origin/main`-এর ১ commit এগিয়ে), কিন্তু `git push origin main` তিনবার fail করেছে — এই session-এ background egress restriction (`read_only_preparation`) + remote disconnect ("send-pack: unexpected disconnect", "curl 56 Connection died")। **পরের ধাপ: parent/main agent-কে push করতে হবে** (অথবা restriction কাটলে আবার চেষ্টা)। Push হলেই CI চলবে — তারপর CI watch → same-theme comparison → এই রিপোর্টের §৪–§৫ আপডেট + চূড়ান্ত verdict।

## ৮. Commit

- `7d850aa` — UI parity round 2 (9 files, +1259/−290): dialog clipping fix, main-window Figma sync, same-theme CI screenshots, Alt+H handler, conformance expectation update, verification report commit।
- CI run ID: নেই (push হয়নি বলে CI trigger হয়নি)।
