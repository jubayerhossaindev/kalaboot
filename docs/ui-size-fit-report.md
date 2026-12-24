# UI size fit রিপোর্ট — 768 px স্ক্রিনে window আঁটানো

**তারিখ:** ২০২৬-১২-২৫ রাত ২:৩৬ • **Build:** commit `46c0e97`-এর exe-র screenshot
**Screenshot:** `~/workspace/user/media_library/image/image-7d8ebc14.png` (আসল size **593×763**, 580×757 নয়)
**ব্যবহারকারীর অভিযোগ:** "ui size thik hoinai" — footer taskbar-এর পেছনে লুকানো, title/subtitle গায়ে লাগানো

---

## ১. মাপা ফল (PIL দিয়ে pixel-precise, অনুমান নয়)

Screenshot-এর সাদা pixel-এর row বিশ্লেষণ করে মেপেছি (separator line = client y 44 → client origin image y = 31):

| জিনিস | মাপা (client px) | Design | মন্তব্য |
|---|---|---|---|
| Separator line | y = 44 | 44 | ✓ ঠিক |
| Title glyph "KalaBoot" | y 12–28 (17 px) | static 3–29 | static-এর ভেতরেই আছে |
| Subtitle glyph "Bootable USB Creator" | y 35–43 (9 px) | static 30–44 | static-এর ভেতরেই আছে |
| **Title–subtitle gap** | **7 px** (28 → 35) | — | গায়ে লাগানো নয়, তবে subtitle separator-এর **1 px** উপরে (43 → 44) — এটাই চোখে "গায়ে লাগানো" লাগে |
| **Crow** | y 10–33, x 14–69 | y 8–34 | **centered-ই আছে** (center 21.5 ≈ header center 22) — আগের "5 px নিচে" মাপাটা ভুল image size (580×757) দিয়ে করা হয়েছিল, এটা noise |
| Status "0 device(s) found" | y 681–689 | static 678–692 | **full layout** — window collapse হয়নি |
| Log box top | image y ≈ 679 | full: 648 / collapsed: 594 | **full layout** নিশ্চিত |
| Taskbar top | image y ≈ 727 | work area ≈ 728 px | Footer (client 694–708 → image 725–739) taskbar-এর পেছনে — **অভিযোগ সত্যি** |

**সংশোধন:** আগের মাপায় title/subtitle "1 px overlap" বলা হয়েছিল — pixel বিশ্লেষণে overlap নেই, gap 7 px। আসল header সমস্যা: subtitle separator line-এর গায়ে (1 px) লেগে আছে, আর পুরো text block header-এর নিচের দিকে চেপে আছে। Crow নাড়ানোর দরকার নেই — code-এর polygon-ই প্রমাণ করে crow y 10–34, center 22 = header center।

## ২. আসল কারণ — ৩টা, একসঙ্গে

1. **Window work area-র চেয়ে লম্বা:** outer **753 px** > work area **~728 px** (1366×768 screen, taskbar ~40 px)। নিচের ~25 px (footer-সহ) taskbar-এর পেছনে যায়।
2. **Stale saved placement ফিরিয়ে আনে:** `apply_saved_placement` registry থেকে আগের 753 px rect ফিরিয়ে আনত — WM_CREATE-এ `layout_dynamic` collapse করলেও (699) তারপর saved rect আবার 753 করে দিত। আর `load_window_placement`-এর fallback default ছিল **580×1120** (layout fix-এর আগের size!) — নতুন install-এ প্রথম launch-এই 1120 px লম্বা window খুলত।
3. **Collapse বাস্তবে কাজ করছে না (খোলা প্রশ্ন):** code-এ `danger_visible=false` হলে shift −54 হওয়ার কথা, কিন্তু screenshot-এ status 678-এ (full layout) — control-গুলো collapse-ই হয়নি। Static analysis-এ কারণ খুঁজে পাইনি (WM_SIZE handler নেই, `layout_dynamic`-এর call site মাত্র ২টা, `blocked=false` নিশ্চিত)। এই fix-এর পর window যেভাবেই হোক 716/666-এ আঁটবে, তাই ব্যবহারকারীর সমস্যা মিটবে — কিন্তু collapse কেন কাজ করেনি, সেটা আলাদা করে দেখা বাকি।

## ৩. কী বদলেছি (শুধু geometry/layout)

### ৩.১ Window height: 753 → **716 px** (client 714 → 677)

| জায়গা | আগে | পরে | বাঁচল |
|---|---|---|---|
| Section header row (×2) | 23 px | **20 px** | 6 |
| Log height | 28 px | **18 px** (এক লাইন Consolas + border) | 10 |
| Progress → START gap | 23 px | **11 px** | 12 |
| Danger panel | 48 px | **44 px** (২ লাইন 12 px bold আঁটে) | 4 |
| Bottom margin | 6 px | **4 px** | 2 |
| **মোট** | | | **34 px** |

নতুন full-layout map (client y, 96-DPI): header sep 44, Drive section 48, Device 73/90, Boot 115/132, Image 157/174, Partition 199/216, adv drive 241, Format section 279, Volume 304/321, FS 350/367, adv format 392, Quick 417, Extended 436, Bad 455, verify 480, danger 496–540, progress **546**, START **574**, icon row **597**, log **623–641**, status **643**, footer **659–673**, client bottom **677**। Collapsed (danger লুকানো): shift −50 → outer **666**, client 627।

`WIN_H` এখন chain থেকে derive করা (`FOOTER_Y + 14 + BOTTOM_MARGIN + NONCLIENT_H`) — তিনটে আর কখনো আলাদা হতে পারবে না। Dynamic Y-গুলো (`PROGRESS_Y`/`START_Y`/`ICON_ROW_Y`/`LOG_Y`/`STATUS_Y`/`FOOTER_Y`) এখন একটাই constant — `create_controls` আর `layout_dynamic` একই মান ব্যবহার করে।

### ৩.২ Work-area clamp + centering (নতুন)

- `winutil.rs`-এ নতুন `work_area()` — `SystemParametersInfo(SPI_GETWORKAREA)`, fail হলে full screen fallback।
- `fitted_layout()` — চাওয়া height work area-র চেয়ে বেশি হলে log-ই শুধু ছোট হয় (সর্বনিম্ন 14 px); বাকি সব control design position-এ থাকে। `layout_dynamic` এখন log-কে move + resize দুটোই করে, status/footer-ও shrink অনুযায়ী ওঠে।
- `apply_saved_placement` — saved rect-এর height fitted layout height-এ cap হয়, width `WIN_W`-এ cap হয়; rect বদলালে বা work area-র বাইরে গেলে window **work area-র মাঝখানে center** হয় (y=0-তে আটকে থাকে না); fitting saved position আগের মতোই রাখা হয়।
- `uia.rs`-এ stale default **580×1120 → 422×716**।

### ৩.৩ Header: title/subtitle

- Title font **−24 → −22**, static (78, 2, 220, 24); subtitle static (80, **26**, 240, 14), font −14 আগের মতোই।
- আশা করা glyph: title ~10–26, subtitle ~31–41 → **gap ~5 px**, separator থেকে clearance ~3 px। Title 2 px ছোট হওয়া design থেকে সামান্য সরে আসা — −24 font-এর line box 26 px static-এ overflow করত বলেই এটা দরকার ছিল।
- Crow: **কিছু বদলাইনি** — যাচাই করে দেখেছি vertically centered-ই আছে (y 10–34, center 22)।

## ৪. 768 px স্ক্রিনে হিসাব (work area 728 px)

| State | Outer | Work area-তে | Center করলে top margin |
|---|---|---|---|
| Full (danger দেখা যাচ্ছে) | **716** | 12 px ফাঁকা | 6 px |
| Collapsed (স্বাভাবিক) | **666** | 62 px ফাঁকা | 31 px |

Elastic log shrink work area 712 px পর্যন্ত cover করে (716 → 712)। তার চেয়ে ছোট work area-তে (যেমন double-height taskbar) footer আবার clip হতে পারে — সেটা এই task-এর বাইরে, রিপোর্টে লিখে রাখলাম।

## ৫. যাচাই

- `cargo fmt --all -- --check` — পাস
- Linux clippy — **0 warning/error**
- Windows MSVC clippy (`--target x86_64-pc-windows-msvc --all-targets`) — শুধু পরিচিত `rc.exe manifest NOT embedded` warning (আগের থেকেই আছে); আর কোনো warning নেই
- `cargo test --workspace` (Linux) — **38 suite সব ok, 0 fail** (app.rs-এর test Windows-only, Linux-এ compile-ই হয় না)
- নতুন test: layout invariant-গুলো এখন **compile-time const assert** (`app.rs` tests module) — control সরলে build-ই fail করবে; `shrink_for`-এর runtime test-ও আছে। MSVC target-এ test target compile করে যাচাই করেছি (const assert compile time-এ evaluate হয়)।
- নতুন `#[allow(dead_code)]` নেই; কোনো behavior/logic বদলাইনি; কোনো code মুছিনি।

## ৬. বদলানো file

- `crates/kalaboot-windows/src/app.rs` — constants, সব Y position, `fitted_layout`/`shrink_for`, `layout_dynamic`, `apply_saved_placement`, title font −22, divider y+10, tests module
- `crates/kalaboot-windows/src/winutil.rs` — নতুন `work_area()`
- `crates/kalaboot-windows/src/uia.rs` — default placement 580×1120 → 422×716

**Commit/push করা হয়নি** (parent-এর কাজ)।

## ৭. বাকি

1. **আসল Windows-এ screenshot যাচাই** — window 422×716 (collapsed 422×666) work area-র মাঝখানে, footer taskbar-এর উপরে দেখা যায় কিনা; title/subtitle gap; White mode-এও header ঠিক কিনা।
2. **Figma sync দরকার** — app এখন Figma থেকে সরে গেছে: section row 20 (Figma 23), log 18 (Figma 28), START gap 11 (Figma 23), danger 44 (Figma 48), WIN_H 716 (Figma 753), title −22 (Figma −24), subtitle y 26 (Figma 30)। Figma space update করতে হবে।
3. **Collapse কেন কাজ করেনি** — খোলা প্রশ্ন (section ২.৩): `layout_dynamic` code-এ ঠিক থাকলেও ব্যবহারকারীর machine-এ full layout দেখাচ্ছিল। এই fix-এ window যেভাবেই হোক আঁটবে, কিন্তু root cause-টা আলাদা করে দেখা উচিত।
4. Work area < 712 px হলে footer clip হতে পারে (elastic log-এর সীমা)।
