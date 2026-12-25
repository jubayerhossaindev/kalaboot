# W3 রিপোর্ট — UI Pixel-Diff Comparison Script

**Worker:** W3 (Wave 1) · **তারিখ:** 2026-12-25 · **Commit/push করা হয়নি** (coordinator-এর নির্দেশ অনুযায়ী)
**Script:** `scripts/ui-compare.py` (শুধু এই একটাই file ছোঁয়া হয়েছে)

## কী বানানো হয়েছে

`scripts/ui-compare.py` — CI screenshot (আসল app window) বনাম Figma reference PNG-এর
pixel-by-pixel তুলনা করে। শুধু **Python standard library + Pillow** ব্যবহার করা হয়েছে
(স্থানীয় Pillow 10.2.0 দিয়ে যাচাই করা)। কোনো নতুন dependency নেই, budget 0।

## Usage

```bash
python3 scripts/ui-compare.py --screenshot shot.png --reference ref.png \
    [--spec regions.json] [--threshold 10] [--tolerance 1.0] \
    [--json-out out.json] [--md-out out.md] [--diff-out diff.png]
```

| Argument | বাধ্যতামূলক | মানে |
|---|---|---|
| `--screenshot` | হ্যাঁ | CI screenshot PNG |
| `--reference` | না | Figma reference PNG। না দিলে `docs/ui-reference/` থেকে screenshot-এর নামে খোঁজা হয় |
| `--spec` | না | Regions JSON: `{"regions": [{"name": "header", "rect": [x, y, w, h]}]}` — rect reference coordinate-এ |
| `--threshold` | না | per-channel abs diff threshold, default **10** (0–255) |
| `--tolerance` | না | MATCH হতে সর্বোচ্চ overall diff%, default **1.0** |
| `--json-out` | না | JSON রিপোর্ট path |
| `--md-out` | না | Markdown রিপোর্ট path |
| `--diff-out` | না | Diff image PNG path (গরমিল pixel লাল দিয়ে mark করা) |

### Exit code

| Code | মানে |
|---|---|
| `0` | **MATCH** — diff% ≤ tolerance |
| `1` | **DIFF** — তুলনা সফল, কিন্তু গরমিল tolerance-এর বেশি (CI-তে fail হিসেবে ধরা যাবে) |
| `2` | **ERROR** — missing file, size mismatch, খালি/কালো screenshot, ভুল argument |

### Example

```bash
python3 scripts/ui-compare.py \
  --screenshot ci/main-window.png \
  --reference docs/ui-reference/main-window.png \
  --spec docs/ui-verification/regions-main.json \
  --json-out docs/ui-verification/main.json \
  --md-out docs/ui-verification/main.md \
  --diff-out docs/ui-verification/main-diff.png
echo $?   # 0 = MATCH, 1 = DIFF, 2 = ERROR
```

## Diff পদ্ধতি

- **Threshold:** প্রতিটি pixel-এর R, G, B channel আলাদাভাবে দেখা হয়। কোনো একটা channel-এর
  absolute difference **> 10** হলেই pixel-টি গরমিল হিসেবে গোনা হয়। 10-এর নিচের পার্থক্য
  (anti-aliasing, PNG recompression, সামান্য rendering পার্থক্য) উপেক্ষা করা হয়।
- **Overall diff%:** গরমিল pixel / মোট pixel × 100। Verdict: diff% ≤ tolerance (default 1.0%) হলে
  MATCH, নাহলে DIFF।
- **Per-region diff%:** spec JSON-এ দেওয়া প্রতিটি rect-এর ভেতরে একই নিয়মে আলাদা করে হিসাব হয়।
  Rect reference coordinate-এ (422×719) দিতে হয়; বাইরের rect হলে সেই region-এ error লেখা হয়।
- **Diff image:** align করা screenshot-এর copy, যেখানে প্রতিটি গরমিল pixel-কে খাঁটি লাল
  `(255, 0, 0)` দিয়ে বসানো হয় — বাকি pixel অপরিবর্তিত থাকে।

## Align নিয়ম

- **Reference size ধরা হয় 422×719** (Figma, 100% DPI)। Reference-এর size এর চেয়ে আলাদা হলে
  reference-এর নিজের size-কেই target ধরা হয়, আর note হিসেবে রিপোর্টে লেখা হয়।
- **Screenshot সমান size:** যেমন আছে তেমন ব্যবহার।
- **Screenshot বড় (যেমন 1920×1080 full desktop):** desktop background = চার কোণের সবচেয়ে
  common রং ধরে, সেই রং থেকে আলাদা pixel-গুলোর bounding box থেকে window rect খোঁজা হয়।
  Coarse mask-এর পর চার edge **full resolution-এ refine** করা হয় (pixel-perfect crop),
  তারপর reference size-এ LANCZOS resize। Window-এর aspect reference-এর aspect-এর 15%-এর
  মধ্যে আর size reference-এর 50%-এর বেশি হতে হয়, নাহলে detection বাতিল হয়।
- **Screenshot ছোট:** upscale করা হয় না — clean error (exit 2)। ছোট screenshot upscale
  করলে blur/interpolation-এর ভুল diff দেখাতো।

## Edge case handling (crash নয়, স্পষ্ট error + exit 2)

- ফাইল নেই / corrupt / অসমর্থিত mode → `ERROR: ... ফাইল পাওয়া যায়নি / খোলা যায়নি`
- ছোট screenshot → `ERROR: Size mismatch: ...`
- বড় screenshot-এ window খুঁজে না পেলে → `ERROR: Size mismatch: ... window খুঁজে পাওয়া যায়নি`
- প্রায় সম্পূর্ণ কালো screenshot (mean ≤ 8, stddev ≤ 2) বা একরঙা screenshot →
  `ERROR: ... কালো/খালি মনে হচ্ছে` — mean/stddev সংখ্যাসহ
- ভুল `--threshold` (0–255-এর বাইরে) / `--tolerance` (0–100-এর বাইরে) → error
- ভুল spec JSON / ভুল region rect → error (spec) বা সেই region-এ error লেখা হয় (rect)

## Test-এর ফল (synthetic PNG, `/tmp/uic`-এ)

Reference: 422×719 synthetic window (কালো bg, ধূসর header, সবুজ START button, device area)।
Spec: header `[0,0,422,60]`, start_button `[20,640,382,50]`, device_area `[20,100,382,100]`।

| # | Test | Command (সংক্ষেপে) | ফল |
|---|---|---|---|
| T1 | Identical image | `--screenshot shot_same.png --reference ref.png --spec spec.json` | **MATCH, diff 0.0%** (0/303418 px), সব region 0.0%, exit 0 |
| T2 | Rect সরানো/রং বদলানো | button সবুজ→লাল, device area-তে হলুদ patch | **DIFF, diff 8.47%** (25694/303418 px), start_button 100.0%, device_area 16.13%, header 0.0%, exit 1 |
| T2b | Diff image যাচাই | `t2_diff.png`-এ লাল pixel গোনা | **25694টি লাল pixel** — JSON-এর diff_pixels-এর সাথে হুবহু মিল |
| T3 | বড় screenshot (1920×1080, window offset 300,150) | `--screenshot shot_big.png --reference ref.png` | **MATCH, diff 0.0%** — window rect pixel-perfect খুঁজে crop হয়েছে, exit 0 |
| T4 | Size mismatch (ছোট, 200×300) | `--screenshot shot_small.png` | `ERROR: Size mismatch ... ছোট`, exit **2** |
| T5 | কালো screenshot | `--screenshot shot_black.png` | `ERROR: ... কালো/খালি মনে হচ্ছে (mean RGB [0.0, 0.0, 0.0], stddev 0.00)`, exit **2** |
| T6 | Missing file | `--screenshot nope.png` | `ERROR: Screenshot ফাইল পাওয়া যায়নি: nope.png`, exit **2** |
| T7 | `--reference` ছাড়া, reference dir খালি | `--screenshot shot_same.png` | `ERROR: ... docs/ui-reference/ ডিরেক্টরি খালি/নেই`, exit **2** |
| T8 | ভুল threshold (300) | `--threshold 300` | `ERROR: --threshold 0–255 এর মধ্যে হতে হবে`, exit **2** |

**নোট:** প্রথমে T3-তে 0.39% diff এসেছিল — coarse mask-এর rounding-এ crop ২ px বড় হয়েছিল।
Full-resolution edge refinement যোগ করার পর T3 **0.0%** হয়েছে।

Output উদাহরণ (T2-এর Markdown রিপোর্ট):

```markdown
## Verdict: DIFF
Overall diff: **8.47%** (25694 / 303418 pixels)
| Region | Rect (x, y, w, h) | Pixels | Diff | Diff % |
|---|---|---|---|---|
| header | [0, 0, 422, 60] | 25320 | 0 | 0.0% |
| start_button | [20, 640, 382, 50] | 19100 | 19100 | 100.0% |
| device_area | [20, 100, 382, 100] | 38200 | 6161 | 16.13% |
```

## সীমা / যা এখনো নেই

- **Figma reference PNG এখনো নেই:** `docs/ui-reference/` ডিরেক্টরি বর্তমানে খালি/অনুপস্থিত।
  `--reference` না দিলে script clean error দেয় (T7); আসল তুলনার জন্য Figma থেকে PNG export
  করে `docs/ui-reference/<screen>.png` নামে রাখতে হবে, অথবা `--reference` দিয়ে সরাসরি path দিতে হবে।
- **Window detection background-নির্ভর:** বড় screenshot-এ window খুঁজতে চার কোণের রং-কে
  desktop background ধরা হয়। Screenshot-এর কোণে window-এর অংশ থাকলে, বা desktop wallpaper
  window-এর রঙের খুব কাছাকাছি হলে detection ভুল হতে পারে — তখন clean error হয়, ভুল diff নয়।
- **DPI/scale:** reference 422×719 (100% DPI) ধরা হয়। CI screenshot অন্য DPI-তে তোলা হলে
  window rect খুঁজে scale করা হয়, কিন্তু font rendering-এর DPI পার্থক্য (যেমন 125% vs 100%)
  threshold 10-এর বেশি diff তৈরি করতে পারে — সেক্ষেত্রে tolerance বাড়াতে হবে বা একই DPI-তে
  screenshot নিতে হবে।
- **Pixel-diff, অর্থাৎ structural নয়:** layout একই রেখে text বদলালেও pixel diff ধরা পড়ে,
  আবার ছোট কিন্তু অর্থবহ পার্থক্য (যেমন 1 px shift) tolerance-এর নিচে চাপা পড়তে পারে।
  Per-region diff দেখে কোন অংশে গরমিল সেটা বোঝা যায়, কিন্তু "কেন" গরমিল তা script বলে না —
  diff image দেখে মানুষকে বিচার করতে হয়।
- **Performance:** pixel loop pure Python — 422×719 image-এ ~1–2 সেকেন্ড লাগে; বড়
  screenshot-এর window detection-এ আরো ~1 সেকেন্ড। CI-এর জন্য যথেষ্ট, কিন্তু অনেক
  screenshot একসাথে চালালে সময় বাড়বে।
- **Region spec:** regions JSON হাতে বানাতে হয়; Figma থেকে region rect auto-generate করা হয় না।
