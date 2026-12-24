# KalaBoot UI — Figma parity রিপোর্ট (100% same-to-same)

**তারিখ:** ২০২৬-১২-২৪ · **ভিত্তি:** Figma space v11 (live) + `docs/rufus-original-sizes.md`
(আসল Rufus 4.16.2445) · **নিয়ম:** Figma আর Rufus doc-এর অমিলে Rufus doc জিতেছে
app-এর জন্য; Figma source-এর ভুল Figma-তেই ঠিক করা হয়েছে (শুধু source, publish নয়)।
**Commit/push করা হয়নি।**

## যাচাই (সব পাস)

| যাচাই | ফলাফল |
|---|---|
| `cargo fmt --all -- --check` | পাস |
| Linux clippy (`-p kalaboot-windows --all-targets`) | 0 warning, 0 error |
| Windows MSVC clippy (`CARGO_TARGET_DIR=~/workspace/.kb-winclippy`) | 0 warning, 0 error (শুধু rc.exe warning — error নয়) |
| `cargo test -p kalaboot-windows --bin kalaboot` | **99 পাস, 0 ফেল** (আগে 97; নতুন ২টি theme contrast test যোগ হয়েছে) |
| `cargo test -p kalaboot-core` | **385 পাস, 0 ফেল** |
| Figma source HTML parse | unclosed tag নেই; শুধু source বদলেছে, publish হয়নি |

## Crow logo — একটাই size (final)

approved image (`docs/ui/kalaboot-final-ui-approved.webp`, 1344×1728) মেপে ঠিক করা:
**কাক 56×26 px @100%, aspect 2.15:1** — app-এর `draw_crow` আগে থেকেই ঠিক ছিল, বদলানো হয়নি।
Figma-র standing crow (76×68, viewBox `0 0 72 64`) ভুল ছিল — Figma source-এ wide crow-তে
বদলে দেওয়া হয়েছে (viewBox `0 0 56 26`, body/head/beak/tail ellipse+polygon, eye hole)।

| জায়গা | আগে (Figma) | পরে (Figma) |
|---|---|---|
| Header crow | 76×68 | **131×61** (56×26 × 2.34) |
| Dialog crow | 48×43 | **48×22** |
| About crow | 82×73 | **82×38** |
| Topbar mini crow | 30×27 | **30×14** |
| Mobile header crow | 58×52 | **98×46** |
| Mobile About crow | 54×48 | **54×25** |

## ১. Size — main window (আগে → পরে, px @100%)

Window: `WIN_W` 422 অপরিবর্তিত, **`WIN_H` 704 → 753**। Client design 406×665 → **406×714**,
danger লুকানো অবস্থায় (effective) 406×611 → **406×660**, outer effective 422×650 → **422×699**।
Header 44 px, crow 56×26, title/subtitle আগের মতোই।

সবচেয়ে বড় visible gap ছিল **section header না থাকা** — Figma-তেও আছে, Rufus-এও আছে।
দুটো header যোগ হয়েছে (12 px bold, বামে লেখা + ডানে divider line, WM_PAINT-এ আঁকা):

| Control | আগে (y) | পরে (y) | মন্তব্য |
|---|---|---|---|
| **Drive Properties header** | ছিল না | **(14, 48, 378, 23)** | নতুন i18n key `section_drive_properties` |
| Device label / combo | 52 / 69 | **76 / 93** | +24 |
| Boot label / combo, SELECT | 94 / 111 | **118 / 135** | +24 |
| Image label / combo | 136 / 153 | **160 / 177** | +24 |
| Partition / Target label / combo | 178 / 195 | **202 / 219** | +24 |
| Advanced drive / info | 220 / 241 | **244 / 265** | +24 |
| **Format Options header** | ছিল না | **(14, 285, 378, 23)** | নতুন i18n key `section_format_options` |
| Volume label / edit | 262 / 279 | **313 / 330** | +51 |
| File system / Cluster label / combo | 308 / 325 | **359 / 376** | +51 |
| Advanced format | 350 | **401** | +51 |
| Quick / Extended / Bad blocks+passes | 375 / 394 / 413 | **426 / 445 / 464** | +51 |
| Verify line / Danger panel | 438 / 454 | **489 / 505** | +51 |
| **Progress bar** | (14, 508, 378, **19**) | **(14, 559, 378, 17)** | Rufus 17 px; +51, উচ্চতা −2 |
| START / CANCEL | 550 | **599** | gap progress→START 23 px (Rufus 21) |
| Icon row (৬টি বোতাম) | 573 | **622** | +49 (progress −2 px শোষণ) |
| Log edit | 599 | **648** | +49 |
| Status line | 629 | **678** | +49 |
| Footer | 645 | **694** | +49 |

`layout_dynamic`-এর সব base y একইভাবে বদলেছে (danger collapse −54 px আগের মতোই)।
Width অপরিবর্তিত: margin 14, full-width 378, half-column 168, ডান কলাম x=224।
`layout_dynamic`-এর x=0 pile-up bug fix আগের মতোই আছে।

## ২. Size — dialog (আগে → পরে)

`ok_cancel()` এখন সব dialog-এ একই নিয়মে: **88×23 px, right-aligned**
(Cancel = client_w − 102, OK = client_w − 206; client width `GetClientRect` থেকে)।
আগে ছিল 110×32, (250, y) / (370, y)।

| Dialog | আগে | পরে | কী বদলেছে |
|---|---|---|---|
| Warning | 520×300 | 520×300 | ⚠ glyph STATIC (20,52,30,30) যোগ; destroy/body/undone লেখা x 20→**56**, w 480→**444** |
| WUE | 560×470 | **560×337** | checkbox pitch 30→**19**, উচ্চতা 24→**19**; username edit (44,156)→**(44,129)** — **cb4-এর সঙ্গে overlap bug ঠিক হয়েছে**; CPU note y=235, বোতাম y=300 |
| Checksum | 560×330 | **527×269** | Rufus rect: MD5/SHA-1 edit (70,y,345,23) single-line; SHA-256 (70,77,345,41) ও SHA-512 (70,126,345,66) multiline; Copy (425,77,88,23); Note (16,196,495,28); বোতাম y=232 |
| Settings | 520×300 | 520×300 | content অপরিবর্তিত; শুধু বোতাম 88×23 right-aligned |
| About | 520×380 | **558×444** | version (79,13,469,22), blurb (79,39,469,162), copyrights (81,216,467,150), website link (81,372,467,22), License (81,405,88,23), বোতাম y=405 |
| License | 560×420 | **586×399** | text edit (12,13,562,310), GPL link (12,329,562,22), বোতাম y=360 |
| Selection | 520×(116+28n) | **546×(buttons_y+34)** | icon (11,11,35,38), message (61,9,471,40), choice (61,57+i×24,471,19); buttons_y = max(122, 74+24n) + 56 (username) + 56 (editions) |
| List | 520×(116+28n) | **546×(buttons_y+36)** | ⓘ icon (11,11,35,38) যোগ, message (61,9,471,40), item (61,57+i×21,471,19); buttons_y = 57+21n |
| Update Policy | 502×371 | 502×371 | **অপরিবর্তিত** — আগেই Rufus-এর সঙ্গে মিলেছিল (শুধু icon নেই) |

About/License-এ copyrights/text edit 21/20 px ছোট করা হয়েছে — website/GPL link-এর
জায়গা করতে (Rufus-এ link-এর slot নেই, link মুছে ফেলা হয়নি)।

## ৩. Icon

| জায়গা | আগে | পরে |
|---|---|---|
| Icon row (◐ ⓘ ⚙ ↻ 💾) | Segoe UI font (emoji fallback-এর ঝুঁকি), info বোতামে "i" | **Segoe UI Symbol** font; info বোতামে **"ⓘ"** (Figma-র info icon) |
| Warning dialog | কোনো icon ছিল না | **"⚠" glyph** (20,52,30,30), Segoe UI Symbol |
| Selection dialog | "⚠"/"?" — Segoe UI bold | **Segoe UI Symbol**, Rufus rect (11,11,35,38) |
| List dialog | কোনো icon ছিল না | **"ⓘ" glyph** (11,11,35,38), Segoe UI Symbol |
| Hash/log লেখা | Segoe UI | **Consolas monospace** (Figma) |
| Progress bar | border ছিল না | **1 px border** (theme.border) |

**বাকি:** আসল triangle আঁকা হয়নি (glyph placeholder), About/Update Policy/List-এ
crow icon-এর slot ফাঁকা, app.ico নেই (`IDI_APPLICATION` default)। এগুলো documented gap।

## ৪. Color (দুই mode)

| Token | আগে | পরে | Contrast |
|---|---|---|---|
| `--kb-muted` (black) | `#A8A8A8` (dead code, paint-এ ব্যবহৃত হতো না) | **`#C7C7CC`**, subtitle/status/footer/log-এ wire করা | bg-তে 11.76:1 |
| `--kb-muted` (white) | `#5A5A5A` (dead code) | **`#3F3F46`**, wire করা | bg-তে 10.44:1 |
| `--kb-border` (black) | `#757575` | **`#6E6E73`** (Figma) | field-এ 3.36:1, bg-তে 3.90:1 |
| CANCEL bg | `#1C1C1E` / `#ECECEC` | **`#242426` / `#F4F4F5`** (Figma `--field2`) | — |
| Progress track | `#1C1C1E` / `#E5E5E5` | **`#000000` / `#FFFFFF`** | fill/track **3.29:1** / 6.39:1 (আগে 2.66:1 — FAIL ছিল) |
| Verify লেখা (black mode) | সবুজ `#0B6E2F` 3.10:1 / লাল `#C81E1E` 3.45:1 — **FAIL** | **হালকা tint `#7ED491` 11.04:1 / `#FF8A80` 8.67:1** | নতুন test `verify_dark_tints_meet_4_5_to_1` পাস |
| Warning contrast দাবি | comment-এ 13.15:1 (ভুল — pure black-এর মান) | **11.82:1** (`#111111`-এর জন্য) | `theme.rs` + `design-tokens.md` ঠিক করা |
| Progress লেখা | এক রঙে (light mode-এ <50% হলে 1.26:1 — FAIL) | **দুই ভাগে আঁকা**: fill-এর ওপর সাদা, track-এর ওপর থিম লেখা (clip rect দিয়ে) | Figma-র মতো |
| Disabled token (Figma) | Black `#8E8E93`/`#111111`, White `#767676` | **দুই mode-এ `#6E6E6E` + `#FFFFFF`** (app-এর `KB_DISABLED`-এর সঙ্গে মিল) | সাদা লেখা 5.74:1 |
| Green `#0B6E2F` + সাদা | অপরিবর্তিত | **6.39:1** | AA পাস |

`Theme.muted`-এর `#[allow(dead_code)]` সরানো হয়েছে (এখন আসলেই ব্যবহৃত হয়)।
`design-tokens.md`-এ অনুপস্থিত token যোগ হয়েছে (logo, field2, label, divider, footer,
dlg, danger-bg, on-disabled, border, track, cancel, verify dark tint) এবং
`--kb-green-on-black` 3.29:1 → **3.10:1** সংশোধন করা হয়েছে।

## ৫. Font

| জায়গা | আগে | পরে |
|---|---|---|
| সব label/button/field | Segoe UI 12 px (base) | অপরিবর্তিত — Figma base-এর সঙ্গে মিলে |
| Icon/glyph control | Segoe UI | **Segoe UI Symbol 12 px** (নতুন `make_font_symbol`) |
| Log edit, hash edit | Segoe UI | **Consolas 12 px** (নতুন `make_font_mono`) |
| Section header | ছিল না | **Segoe UI bold 12 px** |
| বাংলা `update_check_now` | "এখনই পরীক্ষা করুন" (~97 px) — 88 px বোতামে কাটত | **"যাচাই করুন"** (~57 px) |
| বাংলা `copy_sha256` | "SHA-256 কপি করুন" (~100 px) — 88 px বোতামে কাটত | **"SHA-256 কপি"** (~70 px) |
| `update_frequency` বাংলা | "আপডেট পরীক্ষা করুন:" (~112 px) | অপরিবর্তিত — 140 px label-এ ধরে |
| `update_include_betas` বাংলা | "বিটা সংস্করণ অন্তর্ভুক্ত করুন" (~133 px) | অপরিবর্তিত — 140 px label-এ ধরে (proxy রক্ষণশীল) |

## ৬. Figma source-এ ঠিক করা (publish নয়)

`~/workspace/ts-spaces/kalaboot-figma-ui/index.html` — শুধু source, `.space-build`
ছোঁয়া হয়নি, build/publish করা হয়নি:

- Crow: viewBox `0 0 72 64` → `0 0 56 26`, standing path → wide crow shape; সব crow size উপরের টেবিল অনুযায়ী।
- Section heading: `.kb-sec h2` 46 px → **28 px**, `.ghost h2` / `.behind-status h2` 42 px → **28 px**,
  mobile 30 px → **28 px**; spec "28 px / 42 px" → "28 px / 28 px", token export `--kb-heading-size:42px` → 28px।
- Progress radius CSS 2 px → **3 px**; field radius CSS 4 px → **5 px** (শুধু field rule; বোতামের 4 px অপরিবর্তিত)।
- Disabled token: `:root` + `.kb.dark` + `.kb.white` + export + swatch + note — সব `#6E6E6E` / `#FFFFFF`।
- Spec text: "Crow logo 76×68 header" → "131×61 header", "progress 44px rectangular (radius 2)" → "(radius 3)"।

## বদলানো ফাইল

- `crates/kalaboot-windows/src/app.rs` — layout, header, progress, theme wiring, font
- `crates/kalaboot-windows/src/dialogs.rs` — ৮টি dialog, `ok_cancel`, নতুন font field
- `crates/kalaboot-windows/src/theme.rs` — token মান, verify dark tint, ২টি নতুন test
- `crates/kalaboot-windows/src/i18n.rs` — ২টি section key, ২টি বাংলা লেবেল ছোট করা
- `crates/kalaboot-windows/src/winutil.rs` — `make_font_family` / `make_font_symbol` / `make_font_mono`
- `docs/ui/design-tokens.md` — অনুপস্থিত token + সংখ্যা সংশোধন
- `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` — source মাত্র, publish নয়

## কী বাকি (আসল Windows screenshot যাচাই ছাড়া শেষ বলা যাবে না)

1. **আসল Windows-এ নতুন exe চালিয়ে screenshot যাচাই** — window size 422×753, section header,
   dialog layout, crow, বাংলা লেবেল (কাটে কিনা), progress border/split text।
2. Dialog icon আঁকা (warning triangle, About crow), app.ico।
3. New Version / Log আলাদা dialog, Save/Hash/persistence/?-help control।
4. Figma-তে Update Policy screen (Step 10) যোগ করা — parent-এর সিদ্ধান্ত লাগবে।
5. WM_DPICHANGED, focus-ring painting, tonal নামকরণের অমিল (নথি আছে, rename নয়)।
6. Combo dropdown 140 px, Device/Image full-width combo, "Status" header না থাকা — deliberate,
   design সিদ্ধান্ত হিসেবে নথিভুক্ত।
