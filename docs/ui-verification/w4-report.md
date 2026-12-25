# W4 রিপোর্ট — Figma reference PNG / spec

**Worker:** W4 (Wave 1) · **তারিখ:** ২০২৬-১২-২৫ · **Theme:** Black (system dark)
**Source:** `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` (শুধু পড়া হয়েছে, edit করা হয়নি)
**Commit/push:** করা হয়নি (নির্দেশ অনুযায়ী)

## ফল — ১২/১২ screen-এর PNG হয়েছে, কোনোটারই শুধু spec নয়

`docs/ui-reference/`-এ:

| Step | Screen | PNG | Size @100% |
|---|---|---|---|
| 1 | Windows 11 main | `01-windows-11-main.png` | 422×617 |
| 2 | Ubuntu 22.04 | `02-ubuntu-2204.png` | 422×763 |
| 3 | Download ISO | `03-download-iso.png` | 422×517 |
| 4 | Windows User Experience | `04-windows-user-experience.png` | 422×433 |
| 5 | Checksum | `05-checksum.png` | 422×465 |
| 6 | Wrong-disk warning | `06-wrong-disk-warning.png` | 422×601 |
| 7 | ISO verify (SHA-256) | `07-iso-verify-sha256.png` | 422×655 |
| 8 | Warning dialog | `08-warning-dialog.png` | 422×746 |
| 9 | About · credits | `09-about-credits.png` | 558×445 |
| 10 | Update Policy | `10-update-policy.png` | 502×371 |
| 11 | Log dialog | `11-log-dialog.png` | 422×377 |
| 12 | New Version | `12-new-version.png` | 422×393 |

`spec.json` — ১২টা screen-এরই প্রতিটা `[data-spec]` element + প্রতিটা `[data-role]` control-এর @100% rect, hex color, label/text, disabled state; সঙ্গে Black + White দুই theme-এর পুরো token টেবিল (`docs/uiux-redesign-tokens.md` + Figma CSS থেকে)। Step 9-এর About text আলাদা করে `expected_text`-এ দেওয়া হয়েছে (নিচে দেখো)।

## পদ্ধতি

- এই VM-এ প্রথমে কোনো headless browser ছিল না (`chromium`/`google-chrome`/`firefox` কিছুই নেই, Playwright/Puppeteer-ও নেই)।
- Playwright-এর installer Chrome ডাউনলোড করতে ৩ বার 30s timeout-এ ব্যর্থ হয় (CDN ধীর), তাই `curl` দিয়ে Chrome for Testing 161.0.8219.4 (207 MB) সরাসরি ডাউনলোড করে `playwright-core` দিয়ে চালানো হয়েছে — কোনো paid tool নয়, budget 0।
- `page.emulateMedia({ colorScheme: 'dark' })` দিয়ে System theme → **Black** ধরা হয়েছে (KalaBoot-এর approved black UI)।
- প্রতিটা screen আলাদা করে capture করা হয়েছে: `#step-N .kb` element screenshot (Figma chrome — topbar/panel/stepper/label — CSS দিয়ে লুকিয়ে)। Raw capture 950 px চওড়া (Step 9: 1306 px, Step 10: 1175 px), PIL (Lanczos) দিয়ে 422 px-এ downscale, aspect preserved।
- **Step 8 আসল Warning overlay-সহ:** Figma page-এ Warning dialog ডিফল্টে hidden (`warn-overlay`); START-এ DOM click করে overlay খুলে তারপর screenshot নেওয়া হয়েছে, পরে Cancel দিয়ে বন্ধ করা হয়েছে। Click-এর পর Figma-র নীল `[data-spec]` selection tooltip দেখা যাচ্ছিল বলে সেটা সরিয়ে নেওয়া হয়েছে — final PNG-এ ওই tooltip নেই।
- সব PNG চোখে দেখে যাচাই করা হয়েছে (Step 1, 6, 8, 10 পুরো দেখা; 422 px deliverable-ও দেখা)।

## যা পারিনি / সীমাবদ্ধতা (স্পষ্ট করে)

1. **মাপা height 719 px নয়।** Task-এ "desktop frame 422×719" বলা থাকলেও Figma frame-এর আসল মাপা height: Step 1 = **422×617** (collapsed), Step 2 = 422×763 (advanced drive properties খোলা বলে), Step 8 = 422×746 (overlay-সহ)। 719 px হলো Figma note-এর app window-এর হিসাব (Status header-সহ), frame-এর নয়। Stretch করে 719 বানানো হয়নি — aspect নষ্ট হতো বলে faithful মাপটাই রাখা হয়েছে; `spec.json`-এর `height_note`-এ এটা লেখা আছে।
2. **White mode-এর PNG বানানো হয়নি** — শুধু Black theme capture করা হয়েছে। White mode-এর রঙ `spec.json`-এর `tokens.white`-এ আছে, কিন্তু White PNG নেই। দরকার হলে একই script-এ `colorScheme: 'light'` দিয়ে আবার চালালেই হবে।
3. **Step 9 (About)-এ per-element spec নেই** — Figma source-এ About dialog-এর ভেতরে কোনো `data-spec`/`data-role` নেই (একটাই বড় credits div), তাই `spec_elements`/`controls` খালি। বদলে blurb + credits-এর প্রথম লাইনগুলো + License/OK বাটন `expected_text`-এ verbatim যোগ করা হয়েছে।
4. **Dialog screen 3/4/11/12-এ control-level spec পাতলা** — ভেতরের select/input-গুলোর বেশিরভাগের `data-role` নেই, তাই spec dialog container + যেগুলোর role আছে সেগুলো পর্যন্ত। Rect/color/text যা মাপা গেছে সবই আছে, বানানো কিছু নেই।
5. **এগুলো Figma space-এর render, আসল Win32 app-এর screenshot নয়** — app বনাম Figma তুলনা করতে হলে এই PNG-গুলো reference হিসেবে ব্যবহার করতে হবে; app-এর দিকের screenshot এই worker-এর scope-এর বাইরে।

## ফাইল

- `docs/ui-reference/01-windows-11-main.png` … `12-new-version.png` (১২টা PNG)
- `docs/ui-reference/spec.json` (১২ screen, rect/color/text @100% + Black/White tokens)
- এই রিপোর্ট: `docs/ui-verification/w4-report.md`

## পুনঃব্যবহারের নোট (পরের worker-দের জন্য)

- Chromium + script এখানে আছে: `~/workspace/w4-scratch/` (`chrome/chrome-linux64/chrome`, `shoot.js`, `build.py`, `raw/`-এ 950 px raw capture, `raw-spec.json`)। White mode বা নতুন Figma-র জন্য `shoot.js`-এ শুধু `colorScheme` বদলে চালালেই হবে। Repo-র বাইরের scratch, repo-তে কিছু যোগ হয়নি।
- File ownership মানা হয়েছে: repo-তে শুধু নতুন `docs/ui-reference/*` + এই রিপোর্ট file-টাই ছোঁয়া হয়েছে; Figma space source edit করা হয়নি।
