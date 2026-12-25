# Wine Verification রিপোর্ট — KalaBoot (W7)

**তারিখ:** ২০২৬-১২-২৫ (ঢাকা সময় ~১৮:৩০–১৮:৪২)
**কাজ:** Wave 1 worker W7 — Wine-এ exe চালিয়ে screenshot প্রমাণ (hang আছে কিনা + main window-এর সব control দেখা যায় কিনা)
**ফল (এক লাইনে): Hang নেই।** Window পুরো paint হয়েছে, update policy dialog এসেছে, Escape-এ dialog বন্ধ হয়ে পুরো main window repaint হয়েছে, প্রসেস ৩+ মিনিট বেঁচে ছিল।

---

## ১. কোন tree test করা হয়েছে

Race condition এড়াতে আসল repo ছোঁয়া হয়নি — পুরো repo-র copy বানানো হয়েছে `~/workspace/kalaboot-wine-check/`-এ, build + Wine run সব ওই copy-তে।

| বিষয় | মান |
|---|---|
| Copy করার সময় | ২০২৬-১২-২৫ ~১৮:৩০ ঢাকা |
| HEAD commit | `449df7a` — "UI/UX deep audit + modern redesign (Rufus flow, native Win32)", 2026-12-25 17:40 +06 |
| Uncommitted পরিবর্তন (copy-তে অন্তর্ভুক্ত) | `crates/kalaboot-windows/src/app.rs` (startup-hang fix — `rect_matches()` skip + lock release + checkpoint) এবং `.github/workflows/windows-gui-test.yml` — copy করার মুহূর্তে working tree-তে যা ছিল ঠিক তাই |
| Test করা `app.rs`-এর sha256 | `f9a332f523b0107cb506900b58a17a2caf52479a8303252a89d6633047bcf843` |
| **সতর্কতা** | Copy করার **পরে** W1 আসল repo-তে `app.rs` আরও edit করেছে — রিপোর্ট লেখার সময় আসল repo-র `app.rs`-এর sha256 আলাদা (`005a6ba7…`)। তাই এই exe **copy-সময়ের snapshot**-এর; W1-এর পরের edit-গুলো এতে নেই। নতুন exe-র জন্য আবার Wine যাচাই লাগবে। |

## ২. Build

```sh
cd ~/workspace/kalaboot-wine-check
cargo build --release -p kalaboot-windows --target x86_64-pc-windows-gnu
```

- **ফল:** সফল। `target/x86_64-pc-windows-gnu/release/kalaboot.exe` — **৩,৩১৩,৯৮৫ bytes**
- exe sha256: `2f7237fdd7d79a51d2bce27d605fc2425c1275c3fccf37a71853217f946fe534`
- টুলচেইন: cargo 1.100.1, rustc 1.100.1, MinGW gcc 13-win32 (`x86_64-w64-mingw32-gcc`), sccache wrapper
- **বাধা (রেকর্ডের জন্য):** প্রথম build চেষ্টা runtime restart-এ মাঝপথে থেমে যায় (কোনো exe তৈরি হয়নি); দ্বিতীয় চেষ্টায় link ব্যর্থ হয় — VM restart-এর পর `/usr/bin/x86_64-w64-mingw32-gcc` ছিল না। সিস্টেমের os-intent replay নিজে থেকেই MinGW ফিরিয়ে আনে (gcc 13-win32, binutils 2.41), তারপর একই command-এ build সফল হয় (incremental resume, ৪৭ সেকেন্ড)। apt লক নিয়ে সিস্টেম replay-র সঙ্গে কয়েকবার সংঘর্ষ হয়েছে — এটা পরিবেশের ঘটনা, KalaBoot-এর নয়।

## ৩. Wine-এ চালানো

- Wine **9.0** (Ubuntu), Xvfb `:99` — 1280×1024×24 virtual display (কোনো window manager নেই, তাই screenshot-এ window-র title bar দেখা যায় না)
- Fresh `WINEPREFIX` — copy-র ভেতরে `wineprefix/` (আসল `~/.wine` ছোঁয়া হয়নি)
- Screenshot পদ্ধতি: `xwd -root` → `ffmpeg` → PNG (PIL দিয়ে pixel মাপা হয়েছে)
- চালানো: `wine ../target/x86_64-pc-windows-gnu/release/kalaboot.exe` (run dir: copy-র `run/`; `kalaboot.log` exe-র পাশে, `target/.../release/`-এ লেখা হয়েছে)

### Log-এর checkpoint (hang-এর জায়গা পেরিয়ে গেছে)

```
WM_CREATE: App created
WM_CREATE: controls created
main window created
main window shown — entering message loop
disk refresh finished: 1 device(s)
disks applied            ← 449df7a এখানে আটকাত (layout_dynamic → SetWindowPos)
startup checks running
startup checks done
```

- `disks applied` + `startup checks done` — দুটো checkpoint-ই পেরিয়েছে; `449df7a`-র hang-এর জায়গা (`layout_dynamic`-এর প্রথম `place()`) আর আটকায় না।
- প্রসেস চালু হওয়ার পর **৩+ মিনিট বেঁচে ছিল** (শেষ check-এও alive), log-এ আর কোনো error নেই।

## ৪. Screenshot-এ কী দেখা গেল

### `wine-main.png` — main window (update policy dialog Escape-এ বন্ধ করার পর)
- Crow logo, **KalaBoot / Bootable USB Creator**, v1.0.0 — সব paint হয়েছে
- **Drive Properties:** Device combo (খালি), Boot selection + SELECT বোতাম
- Image option combo (খালি), Partition scheme + Target system combo (খালি), "Show advanced drive properties"
- **Format Options:** Volume label, File system + Cluster size combo (খালি), "Hide advanced format options", Quick format ✓, "Create extended label and icon files" ✓, "Check device for bad blocks" + 1 pass
- **Status:** "SHA-256: select an ISO to verify", READY bar (খালি track), START (ধূসর/disabled), CLOSE
- Icon row (৫টি icon) + Test speed, log strip, status `1 device(s) found • 00:00:00`, footer `KalaBoot v1.0.0 • WCAG 2.2 AA • Gate: WCAG 2.2`
- Window-র দৃশ্যমান অংশ pixel মেপে **৪১৬×৬৩৯ px** (কালো border/title bar threshold-এ ধরা পড়ে না, তাই outer size এর চেয়ে সামান্য বড় হবে; ডিজাইনের collapsed ৪২২×৬৭১-এর সঙ্গে সামঞ্জস্যপূর্ণ)
- READY bar-এর মাঝখানের pixel **`#0A0A0A`** (খালি track) — idle READY সবুজ ভরা নয় ✅

### `wine-dialog.png` — Update Policy dialog (প্রথম screenshot থেকে crop)
- First-run-এ dialog এসেছে: "KalaBoot can check for new versions at kalaboot.org…", Settings group, "Check for updates:" combo, "Include beta versions", "Check now" ও "Close" বোতাম — সব paint হয়েছে।
- **Input response-এর প্রমাণ:** dialog-এর Close বোতামে xdotool click কাজ করেনি, কিন্তু **Escape চাপার পর dialog বন্ধ হয়ে পুরো main window repaint হয়েছে** — message loop বেঁচে আছে, window input নিচ্ছে।

## ৫. পর্যবেক্ষণ (bug দাবি নয়, Wine-এ যা দেখা গেল)

1. **Volume label এখনো `WINDOWS11_23H2` দেখায়** (steady state-এও)। কারণ code পড়ে দেখা গেল: `update_ui()` volume edit-এ লেখে শুধু যখন `changes.volume_label` true হয় (`app.rs:2401`); creation-এর pre-fill (`app.rs:2901`, state-এ `3730` লাইনে `"WINDOWS11_23H2"`) কখনো বদলায় না বলে pre-fill-ই থেকে যায়। এটা `docs/startup-hang-fix-report.md` §৪(১)-এর creation pre-fill ঘাটতির সঙ্গে মিলে যায় — hang নয়, UI-state নোট।
2. **Device combo খালি, তবু status `1 device(s) found`** — আগের Wine যাচাইয়ের (`startup-hang-fix-report.md`) সঙ্গে একই আচরণ। Wine-এ পাওয়া "device" আসল USB নয়; Device combo-তে কিছু ওঠে না।
3. **READY / START / CLOSE / checkbox label-এর পরে `□` (খালি বাক্স) glyph** দেখা যায় — সম্ভবত Wine-এ Segoe UI Symbol-এর icon glyph নেই বলে। আসল Windows-এ এটা নাও থাকতে পারে; Wine-only rendering নোট।
4. Xvfb-তে window manager নেই বলে **window-র title bar screenshot-এ নেই** — "Not Responding" title চোখে দেখা যায়নি; hang না থাকার প্রমাণ log checkpoint + প্রসেস alive + Escape-এ response, title দেখে নয়।

## ৬. সীমা (সততা)

- **Wine প্রমাণ নয় আসল Windows-এর।** আসল Windows-এ যাচাই ব্যবহারকারী করবেন — এই রিপোর্ট শুধু Wine-এ যা দেখা গেল তাই বলছে।
- Wine-এ কোনো আসল USB device ছিল না, কোনো ISO select করা হয়নি, START চাপা হয়নি — লেখা/verify/finish flow যাচাই হয়নি।
- Test করা exe copy-সময়ের snapshot; W1-এর পরের `app.rs` edit-গুলো এতে নেই।
- Commit/push করা হয়নি (নির্দেশ অনুযায়ী) — শুধু প্রমাণ file লেখা হয়েছে।

## ৭. প্রমাণ file

- `docs/ui-verification/wine-main.png` — main window, dialog বন্ধ করার পর (1280×1024 screenshot থেকে সরাসরি)
- `docs/ui-verification/wine-dialog.png` — Update Policy dialog-এর crop (প্রথম screenshot থেকে, 505×380)
- এই রিপোর্ট: `docs/ui-verification/wine-report.md`
- Scratch copy (repo-র বাইরে, আসল tree নয়): `~/workspace/kalaboot-wine-check/` — build, Wine prefix, log (`target/x86_64-pc-windows-gnu/release/kalaboot.log`), exe সব ওখানে। Wine প্রসেস + Xvfb রিপোর্ট শেষে বন্ধ করা হয়েছে।
