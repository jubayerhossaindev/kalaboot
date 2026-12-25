# KalaBoot UI/UX Deep Audit — Layout / Typography / Crispness

**তারিখ:** ২০২৬-১২-২৫ · **Repo:** `~/workspace/kalaboot`, commit `99534a5`
**Scope:** শুধু main window-এর layout, typography ও crispness (read-only — কোনো code বদলানো হয়নি)
**পড়া হয়েছে:** `crates/kalaboot-windows/src/app.rs` (৪৩০৫ লাইন), `src/winutil.rs`,
`src/theme.rs`, `src/i18n.rs` (label-এর জন্য), `docs/rufus-original-sizes.md`,
`docs/ui-figma-parity-report.md`, `docs/ui-size-fit-report.md`,
`docs/video-bugs-fix-report.md`, `docs/ui/design-tokens.md`,
Figma source `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` (শুধু পড়া),
approved reference `docs/ui/kalaboot-final-ui-approved.webp`।
**Skill:** নিচের ১৫টি skill-এর `SKILL.md` (ও প্রাসঙ্গিক reference) পড়ে apply করা হয়েছে।

## সীমা — সৎভাবে

- **আসল Windows নেই এই audit-এ।** Linux VM থেকে code পড়ে যাচাই করা হয়েছে। বাংলা label-এর
  pixel-প্রস্থ Windows-এ `GetTextExtentPoint32W` দিয়ে মাপা হয়নি — Nirmala UI-র
  গড় advance (~0.8em @ 12px) ধরে হিসাব করা হয়েছে, তাই প্রস্থের সংখ্যাগুলো
  **আনুমানিক (±২০%)**, নিশ্চিত নয়। যেখানে নিশ্চিত নয়, সেখানে "যাচাই দরকার" লেখা আছে।
- Nirmala UI / Segoe UI-র আসল font metric এই machine-এ নেই — line-height-এর দাবিগুলো
  font-এর সাধারণ metric (Segoe UI ~1.25em, Nirmala UI ~1.5em) থেকে বের করা।
- Dialog (`dialogs.rs`) এই ধাপের scope-এ ছিল না — শুধু main window audit করা হয়েছে।

## সারাংশ

| মাত্রা | রায় |
|---|---|
| P0 (crash / data loss / সম্পূর্ণ ভাঙা) | **০টি** — layout-এ P0 কিছু পাওয়া যায়নি |
| P1 (চোখে পড়ে, ব্যবহারকারী আটকায়) | **৬টি** — সবচেয়ে বড়: বাংলা bad-blocks label কাটা, footer কাটা, danger panel overflow, section divider ঢাকা পড়া, multi-monitor DPI, বাংলা static-এর উচ্চতা |
| P2 (ছোট বিচ্যুতি / drift / polish) | **১৬টি** |
| Rufus-এর সঙ্গে size মিল | বেশিরভাগ control **ঠিক** (নিচের টেবিল) — বিচ্যুতিগুলো fit-fix-এর documented trade-off |
| Crow logo | Figma path-এর সঙ্গে **point-for-point মিলেছে** (অনুবাদ +12,+8 যাচাই করা) |
| Contrast / token | আগের audit-এর fix-গুলো code-এ আছে (theme.rs-এ test-সহ); token drift কিছু আছে (P2) |

---

## ১. Skill-by-skill নিয়মের সারাংশ

প্রতিটা skill থেকে এই audit-এ যা যা apply করা হয়েছে — শুধু layout/typography/crispness-এর অংশ।

| Skill | এই audit-এ ব্যবহৃত নিয়ম |
|---|---|
| **ui-ux-pro-max** (+ `quick-reference.md`, `pro-rules.md`) | Contrast 4.5:1 / 3:1; touch target ন্যূনতম 44×44; touch gap 8px+; spacing scale 4/8pt; body 16px / line-height 1.5; text <12px নয়; SVG icon, emoji নয়; focus ring 2–4px; color-ই একমাত্র সংকেত নয়; `dynamic-type` (system text scaling); `truncation-strategy` (wrap-কে প্রাধান্য, truncate করলে tooltip); `number-tabular`; `focus-not-obscured` (WCAG 2.2); `web-target-size` 24×24 (WCAG 2.2 AA) |
| **frontend-design** | একটা typeface-ই যথেষ্ট, দুটো হলে স্পষ্ট আলাদা; type scale (Elements of Typographic Style); line-length <80ch; structural device (border/divider) শুধু তথ্য বহন করলে; boldness এক জায়গায়; copy plain ভাষায়, action-এর নামেই CTA |
| **frontend-ui-engineering** | Consistent spacing scale (মান বানানো নয়); type hierarchy না ভাঙা; semantic token, raw hex নয়; contrast 4.5:1/3:1; color-ই একমাত্র indicator নয়; keyboard accessible; loading/empty/error state; AI aesthetic এড়ানো (একই radius সব জায়গায় নয়, oversized padding নয়) |
| **impeccable** (+ `craft-floor.md`) | Brief-ই জেতে (Rufus same-to-same brief skill-এর ওপরে); contrast body ≥4.5:1; spacing — tight group, generous separation, heading-এর ওপরে বেশি space; type — measure 65–75ch, tracking floor −0.04em, balanced heading; states (hover/disabled/loading/error/empty/focus); Unicode glyph/emoji icon হিসেবে নয়; elevation একবারই (border **অথবা** shadow) |
| **hallmark** (Floor) | সব রঙ ও font token দিয়ে (literal নয়); একটাই primary button style, একটাই container width, একটাই column gap, nesting level অনুযায়ী একটাই radius; label কখনো tracked capitals নয়; body 16px+; দুটো family-র বেশি নয়; focus-visible instant |
| **design-system** | Token hierarchy Primitive > Semantic > Component; component-এ primitive নয়; dark mode-এ pure white/black নয়, off-white/dark-gray; focus-visible ring 2px + offset; hardcoded hex/px নয়; reduced motion |
| **design-tokens / design-token** | Token category (color/spacing/type/radius/motion); spacing scale 4px base; type ramp + line-height (heading 1.1–1.3, body 1.4–1.6); light+dark দুটো palette-ই intentional, শুধু invert নয় |
| **design-token-audit** | Token coverage %; hard-coded value inventory; একই উদ্দেশ্যে একই token; redundant/deprecated token; gap (token হওয়া উচিত এমন value) |
| **canvas-design** | কিছু overlap করবে না, সবকিছু canvas-এর ভেতরে, breathing room; crisp geometric shape; minimal text visual accent হিসেবে |
| **shadcn** | Semantic color (`bg-primary` ধরনের), raw value নয়; `gap-*`, `space-y-*` নয়; এক মাপের দুই দিক `size-*`; Dialog-এ Title আবশ্যক; icon-এ sizing class নয়; component-এর ভেতরে custom markup নয় |
| **web-design-guidelines** (Vercel) | Icon-only button-এ `aria-label`; form control-এ label; `transition: all` নয়; `font-variant-numeric: tabular-nums` সংখ্যার কলামে; text container লম্বা content সামলাবে (truncate/clamp/break-words); flex child-এ `min-w-0`; hover state থাকবে; `…` (ellipsis) ব্যবহার |
| **vercel-composition-patterns** | Boolean prop-এর বদলে composition; explicit variant; state provider-এ — **Win32 Rust-এ সরাসরি প্রযোজ্য নয়** (React pattern); শুধু নীতিটা নেওয়া হয়েছে: control-এর variant (START/CANCEL/disabled/pressed) explicit state হিসেবে আছে কিনা |
| **emil-design-eng** | Press feedback instant (scale 0.97 / 100–160ms); `transition: all` নয়, exact property; ease-out (ease-in নয়); UI animation <300ms; keyboard action-এ animation নয়; tooltip — প্রথমটায় delay, পরেরগুলো instant; reduced motion |
| **apple-design** | Pointer-down-এ instant feedback; interruptible animation; tracking size-specific (বড় text-এ negative, body-তে ~0); leading size-এর বিপরীতে; platform system font-ই default; Dynamic Type সম্মান (layout text-এর সঙ্গে scale হবে); reduced motion = cross-fade, slide নয়; feedback চার রকম (status/completion/warning/error) |

---

## ২. Violation তালিকা — P1

### P1-1. বাংলা "Check device for bad blocks" checkbox কাটা যায় — লেখার শেষাংশ দেখাই যায় না

- **নিয়ম:** ui-ux-pro-max `truncation-strategy` (wrap-কে প্রাধান্য; কাটলে full text tooltip/expand-এ দিতে হবে),
  `compact-label-overflow`; frontend-design — copy legible হতে হবে; web-design-guidelines — text container লম্বা content সামলাবে।
- **প্রমাণ:** `app.rs:2211–2224` — bad-blocks checkbox `(14, 455, 196, 19)`:
  `ctl("BUTTON", t(lang, "bad_blocks"), BS_AUTOCHECKBOX | ST_TABSTOP, m, 455, 196, 19, …)`।
  বাংলা লেখা (`i18n.rs:97`): "ডিভাইসে খারাপ ব্লক পরীক্ষা করুন" — ৩১ অক্ষর।
  Nirmala UI 12px-এ গড় advance ~9.6px ধরে লেখা ≈ 298px + checkbox বাক্স ~13px + gap ~4px ≈ **315px**,
  জায়গা **196px** — **~119px overflow**। শেষের "পরীক্ষা করুন" পুরো কাটা যাবে। ২০% ভুল ধরলেও (~252px) কাটা নিশ্চিত।
  ইংরেজি "Check device for bad blocks" (২৭ অক্ষর, ~170px + 17px = ~187px) 196px-এ কোনোমতে ধরে — তাই
  ইংরেজিতে ধরা পড়েনি, বাংলায় ধরা পড়বে। Rufus-এও এই checkbox 196px (rufus-original-sizes.md) —
  কিন্তু Rufus-এ বাংলা UI নেই, KalaBoot-এ আছে, তাই Rufus-এর মাপ এখানে যথেষ্ট নয়।
- **তীব্রতা:** P1 — বাংলা ব্যবহারকারীর কাছে একটি control-এর লেখা অসম্পূর্ণ; কী করছে বোঝা যায় না।

### P1-2. Footer-এর লেখা ডানদিকে কাটা যায়

- **নিয়ম:** ui-ux-pro-max `truncation-strategy`; web-design-guidelines — text container লম্বা content সামলাবে।
- **প্রমাণ:** `app.rs:2395–2407` — footer `(14, 659, 378, 14)`, font −12 Segoe UI।
  লেখা: `"KalaBoot v1.0.0  •  WCAG 2.2 AA  •  Gate: WCAG 2.2, APCA supplementary"` — ৭০ অক্ষর।
  Segoe UI 12px-এ গড় ~5.7–6.2px/অক্ষর ধরে ≈ **400–435px**, জায়গা **378px** — **~25–55px overflow**,
  অর্থাৎ "supplementary"-এর শেষাংশ কাটা যাওয়ার সম্ভাবনা প্রবল। STATIC (SS_LEFT) কাটা লেখায়
  ellipsis দেয় না, tooltip-ও নেই। Approved reference image-এ লেখাটা পুরো দেখায় (Figma render),
  কিন্তু app-এর 378px static-এ সেটা প্রমাণ নয় — আসল Windows-এ `GetTextExtentPoint32W` দিয়ে মাপা দরকার।
- **তীব্রতা:** P1 — footer সবসময় দৃশ্যমান; কাটা footer অপেশাদার দেখায়।

### P1-3. Danger panel-এর লেখা 44px-এ আঁটে না — বাংলা লেখার শেষ লাইন কাটা যায়

- **নিয়ম:** ui-ux-pro-max `line-height` 1.5, `truncation-strategy`; frontend-design — line-length ও
  real content দিয়ে layout যাচাই (placeholder দিয়ে নয়)।
- **প্রমাণ:** `app.rs:2261` — danger `(14, 496, 378, DANGER_H=44)`, font bold −12।
  `DANGER_H`-এর comment বলে "its two lines of 12 px bold fit in 44 px" — কিন্তু আসল লেখা দুই লাইন নয়।
  `i18n.rs:110–116` (`danger_blocked`): ইংরেজি লাইন ২ —
  "This disk holds the operating system. KalaBoot will never write to it. Choose another device."
  (~97 অক্ষর ≈ 680px) 378px-এ wrap হয়ে **২ লাইন** হয়; লাইন ১-সহ মোট **৩ লাইন** × 15px ≈ 45px > 44px।
  বাংলা আরও খারাপ: লাইন ২ "এই ডিস্কে অপারেটিং সিস্টেম আছে। KalaBoot এতে কখনও লিখবে না। অন্য ডিভাইস বেছে নিন।"
  (~700px) wrap হয়ে ২ লাইন, Nirmala UI line-height ~18px × ৩ লাইন ≈ **54px > 44px — ~10px overflow**,
  অর্থাৎ বাংলা danger লেখার শেষ লাইন কাটা যাবে। SS_LEFT wrap করে (SS_LEFTNOWORDWRAP নয়),
  তাই লেখা wrap হবে — কিন্তু panel-এর উচ্চতা যথেষ্ট নয়।
- **তীব্রতা:** P1 — এটা safety-critical লেখা (ভুল ডিস্কে লেখা আটকানোর সতর্কতা); শেষ লাইন না দেখা গেলে
  ব্যবহারকারী পুরো বার্তা পাবে না।

### P1-4. Section header-এর divider line দেখাই যায় না (ঢাকা পড়ে)

- **নিয়ম:** frontend-design — structural device (divider) তথ্য বহন করবে, সাজসজ্জা নয়;
  impeccable craft-floor — spacing/divider-এর উদ্দেশ্য থাকতে হবে।
- **প্রমাণ:** `app.rs:2997–3005` (WM_PAINT) — section header-এর divider আঁকা হয়
  `MoveToEx(sx(14) + size.cx + sx(8), …); LineTo(sx(392), …)` দিয়ে, লেখার মাপ
  `GetTextExtentPoint32W` দিয়ে নিয়ে — হিসাব ঠিক। কিন্তু divider-টা parent window-এর WM_PAINT-এ আঁকা হয়,
  আর তার ওপরে section header STATIC control-টি বসে `(14, 48, 378, 20)` / `(14, 279, 378, 20)`
  (`app.rs:1878–1883`, `:2081–2090`)। `WM_CTLCOLORSTATIC` handler (`app.rs:3078–3082`-এর generic branch)
  সব static-এর background হিসেবে `bg_brush` ফেরত দেয় — child control parent-এর পরে paint হয়,
  তাই static-টি নিজের rect (y 48–68) `bg` রঙে ভরে divider line-টা (y 58, x লেখার শেষ+8 → 392)
  **পুরো ঢেকে দেয়**। Header separator (y=44) ঢাকা পড়ে না — তার ওপরে কোনো control নেই — কিন্তু
  দুটো section divider-ই অদৃশ্য হওয়ার কথা। Figma-তে divider আছে (`.kb-sec h2` — label + rule),
  parity report-এ "divider line to its right (painted in WM_PAINT)" বলে দাবি আছে, কিন্তু
  paint order-এর এই সমস্যাটা code-এ ধরা পড়েনি। আসল Windows screenshot-এ যাচাই দরকার
  (২০২৬-১২-২৫-এর user screenshot-এ divider-এর উল্লেখ নেই)।
- **তীব্রতা:** P1 — Figma parity-র দাবি করা একটি visual element আসলে render-ই হয় না (যদি screenshot-এ
  divider দেখা যায়, তাহলে এই finding ভুল — তখন বাতিল করতে হবে)।

### P1-5. বাংলা label-এর static উচ্চতা font-এর line-height-এর চেয়ে ছোট — নিচের মাত্রা কাটা যায়

- **নিয়ম:** ui-ux-pro-max `dynamic-type` (text বড় হলে truncation নয়), `line-height` 1.5;
  apple-design — leading size-এর বিপরীতে, script-এর ascender/descender অনুযায়ী বাড়াতে হবে;
  design-tokens — body line-height 1.4–1.6।
- **প্রমাণ:** Segoe UI-র line-height ~1.25em, কিন্তু বাংলা fallback font Nirmala UI-র ~1.5em —
  একই −12 font-এ বাংলা লাইনের জন্য ~18px দরকার, অথচ static-গুলো 14–15px:
  - Subtitle: `app.rs:215–221` — `SUBTITLE_H = 14`, font −14। Nirmala UI 14px-এ line ≈ 21px।
    "বুটেবল ইউএসবি ক্রিয়েটর"-এর নিচের মাত্রা (ু, ূ) baseline-এর ~4–5px নিচে যায় — 14px rect-এ
    ২–৩px কাটা যাওয়ার সম্ভাবনা। ইংরেজিতেও Segoe UI 14px-এর line ~17px > 14px — size-fit report-এর
    pixel মাপায় subtitle glyph y 35–43, static 30–44: "Bootable"-এর "p"-এর descender ঠিক
    43–44-এ শেষ, অর্থাৎ ~1px clip-এর ইঙ্গিত আগেই ছিল।
  - সব field label: `app.rs:1889–2160` — label static `(…, 15)` উচ্চতা 15px, font −12।
    বাংলা label ("ড্রাইভ প্রোপার্টিজ" নয় — field label: device/boot/volume/file-system ইত্যাদি,
    `locales.rs`-এর বাংলা) — Nirmala UI 12px line ~18px > 15px, ~2–3px ঝুঁকি।
  - Verify line: `app.rs:2250–2257` — `(14, 480, 378, 14)`, font −12। বাংলা verify লেখা
    ("SHA-256: যাচাই করতে একটি ISO নির্বাচন করুন", ৪২ অক্ষর ≈ 350px — প্রস্থে ধরে) উচ্চতায়
    একই সমস্যা; আর live progress লেখা ("Verifying… 22.2% • 59 MB/s • ETA 00:01:20", ~50 অক্ষর ≈ 320px)
    প্রস্থে ধরে।
  - Title (`TITLE_H = 24`, font −22): "KalaBoot"-এ descender নেই, নিরাপদ। Section header
    (20px, bold −12): 20px > ~18px, নিরাপদ।
- **তীব্রতা:** P1 — বাংলা UI-তেই সমস্যা, আর ব্যবহারকারী বাংলায় কথা বলেন; প্রতিটা label-এ
  নিচের মাত্রা কাটা গেলে পুরো UI-ই ভাঙা দেখাবে। আসল Windows-এ বাংলা screenshot-ই চূড়ান্ত প্রমাণ।

### P1-6. `WM_DPICHANGED` নেই — অন্য monitor-এ টেনে নিলে layout ভুল scale-এ থাকে

- **নিয়ম:** ui-ux-pro-max `breakpoint-consistency`, layout §5; apple-design — layout text/setting-এর
  সঙ্গে scale হবে; frontend-ui-engineering — responsive (320/768/1024/1440 যাচাই)।
- **প্রমাণ:** `winutil.rs:54–56`-এ নিজেই লেখা আছে: "this is the *system* DPI at startup. If the window
  is dragged to a monitor with a different DPI, `WM_DPICHANGED` re-layout is still TODO — the window
  keeps its startup scale until then।" `dpi_scale()` `GetDpiForSystem()` থেকে একবারই নেওয়া হয়
  (`winutil.rs:60–68`, OnceLock)। Process per-monitor-V2 DPI aware (`app.rs:4129–4130`), তাই
  Windows bitmap-scale করে blur করে না — বরং window ভুল size-এ থেকে যায়: 234% monitor থেকে
  100% monitor-এ নিলে window ~2.3× বড় দেখাবে (950px চওড়া), উল্টোটা হলে ছোট। ব্যবহারকারীর
  display ~234% — single-monitor-এ ঠিক, multi-monitor-এ ভাঙা।
- **তীব্রতা:** P1 — crispness-এর দিক থেকে blur নেই (ভালো), কিন্তু layout correctness multi-monitor-এ ভাঙে।

---

## ৩. Violation তালিকা — P2

### P2-1. Volume label edit Rufus-এর চেয়ে 4px ছোট

- **নিয়ম:** Rufus 1:1 parity (brief); frontend-ui-engineering — spacing/type scale-এ consistent থাকা।
- **প্রমাণ:** `app.rs:2095–2105` — volume edit `(14, 321, 378, 19)`। Rufus
  (`docs/rufus-original-sizes.md` §1.1): Volume label edit `(14, 330, 378, 23)` — **19 বনাম 23**।
  12px Segoe UI edit-এ ~21px দরকার (15px লাইন + padding/border); 19px-এ লেখা border ঘেঁষে বসে,
  বাংলা descender border ছুঁতে পারে। Figma-ও 19px-এর পক্ষে (field 44px mock ≈ 18.8px real) —
  অর্থাৎ Figma আর app একমত, Rufus থেকে সরে গেছে। Button 19px Rufus-এর সঙ্গে মিলে (10 DLU) — শুধু edit-টাই নয়।

### P2-2. START / CANCEL / SELECT-এর উচ্চতা 19px — WCAG 2.2 target-size 24px-এর নিচে

- **নিয়ম:** ui-ux-pro-max `web-target-size` (WCAG 2.2 AA §2.5.8 — pointer target ন্যূনতম 24×24 CSS px),
  `touch-target-size` 44×44; web-design-guidelines — touch target।
- **প্রমাণ:** `app.rs:2274–2300` — START `(217, 574, 79, 19)`, CANCEL `(312, 574, 79, 19)`,
  SELECT `(315, 132, 79, 19)`; checkbox row-গুলোও 19px pitch (`app.rs:2195–2235`)।
  START↔CANCEL gap 16px (`docs/rufus-original-sizes.md` §1.2) — spacing exception-ও মেলে না
  (exception-এর জন্য target-দের মধ্যে ≥24px clearance লাগে)। Icon-row button 24×24
  (`app.rs:2302–2365`) — WCAG minimum-এ ঠিক ঠিক মেলে। তবে এটা desktop mouse app, touch নয় —
  আর Rufus-ও 19px button ব্যবহার করে — তাই P2, P1 নয়। Footer-এ "Gate: WCAG 2.2" দাবি থাকায়
  এই বিচ্যুতিটা নথিভুক্ত থাকা উচিত।

### P2-3. Progress bar ও START/CANCEL-এর corner square — Figma-তে radius আছে

- **নিয়ম:** hallmark — nesting level অনুযায়ী একটাই radius; design-tokens — radius scale;
  frontend-ui-engineering — design system-এর radius মানা।
- **প্রমাণ:** Figma `index.html:130` — `.progress { border-radius:3px }` (frame scale 2.34× → ~1.3px @100%);
  `.btn-start/.btn-cancel { border-radius:4px }` (→ ~1.7px @100%)। App-এ progress bar
  `Rectangle()` দিয়ে আঁকা (`app.rs:2520–2523`) আর START/CANCEL `FillRect` (`app.rs:3115–3117`) —
  দুটোই **radius 0**। পার্থক্য ~1–2px, 100% DPI-তে চোখে প্রায় ধরা পড়ে না, 234%-এ ~3–4px হয়।
  Native combo/edit control-গুলো Windows 11-এ নিজের rounded corner পায় — owner-drawn control-গুলো
  square থাকায় দুই রকম corner এক window-এ মেশে।

### P2-4. Save-log icon "💾" — colour emoji fallback-এর ঝুঁকি

- **নিয়ম:** ui-ux-pro-max pro-rules — "No Emoji as Structural Icons" (vector icon, emoji নয়);
  impeccable craft-floor — Unicode glyph/emoji icon হিসেবে নয়।
- **প্রমাণ:** `app.rs:2350–2360` — `"💾"` (U+1F4BE) `font_symbol` (Segoe UI Symbol) দিয়ে আঁকা।
  `winutil.rs`-এর comment বলে Segoe UI Symbol ব্যবহার করা হয়েছে যাতে colour-emoji face-এ
  fallback না যায় — কিন্তু U+1F4BE Segoe UI Symbol-এ monochrome glyph হিসেবে থাকার নিশ্চয়তা নেই;
  না থাকলে Windows **Segoe UI Emoji**-তে fallback করে রঙিন floppy disk দেখাবে — ◐ ⓘ ⚙ ↻
  (সব monochrome symbol)-এর পাশে একটাই রঙিন icon হবে। আসল Windows-এ যাচাই দরকার।
  (Figma-তে save icon-টি SVG outline, emoji নয় — `index.html:604–607`-এর icon-row SVG দেখুন।)

### P2-5. "Test speed" button-এর লেখা hard-coded ইংরেজি — i18n নেই

- **নিয়ম:** frontend-design — copy-তে consistency, একই ভাষা সব জায়গায়; web-design-guidelines — locale/i18n।
- **প্রমাণ:** `crates/kalaboot-core/src/speed.rs:403` — `BUTTON_LABEL = "Test speed"`;
  `app.rs:2362–2370` — icon-row-তে সরাসরি ব্যবহার, `t(lang, …)` নয়। বাংলা UI-তে বাকি সব label
  বাংলা হলেও এই button ইংরেজি থাকবে। 92px চওড়া button-এ "Test speed" (~65px) ধরে।

### P2-6. `NONCLIENT_H = 39` — মাপা constant, runtime-এ query করা হয় না

- **নিয়ম:** web-design-guidelines — layout read render-এ নয়, batch করা; design-token-audit — hard-coded value।
- **প্রমাণ:** `app.rs:183–185` — "Non-client height … from the measured 753−714 on the old layout"।
  `WIN_H = FOOTER_Y + 14 + BOTTOM_MARGIN + NONCLIENT_H` (`app.rs:227`) — outer size
  `CreateWindowExW(sx(WIN_W), sx(WIN_H))` দিয়ে সেট হয়। আসল non-client height Windows version /
  theme / title-bar setting অনুযায়ী বদলায়; 39px-এর অনুমান ভুল হলে client area 677px-এর চেয়ে
  ছোট/বড় হবে — footer ভাসবে বা clip হবে। সঠিক পথ: `GetSystemMetrics(SM_CYCAPTION)` +
  frame + `AdjustWindowRectEx` দিয়ে হিসাব করা। এখনো কোথাও `SM_CYCAPTION`/`AdjustWindowRect`
  ব্যবহার হয়নি (grep-এ পাওয়া যায়নি)।

### P2-7. Fractional DPI-তে rounding drift — বাম/ডান margin অসমান হয়

- **নিয়ম:** apple-design — pixel alignment; impeccable — alignment deliberate হতে হবে।
- **প্রমাণ:** `winutil.rs:71–74` — `sx()` প্রতিটা মান আলাদা করে `.round()` করে। 125% DPI-তে:
  বাম margin `sx(14)` = 18, window `sx(422)` = 528, ডান প্রান্ত `sx(392)` = 490 →
  ডান margin 528−490 = **38px বনাম বাম 18px** (100%-এ 14 বনাম 14)। 150%-এ: sx(14)=21, sx(422)=633,
  sx(392)=588 → ডান 45 বনাম বাম 21। অর্থাৎ fractional DPI-তে ডানদিকের ফাঁকা জায়গা বামদিকের
  প্রায় দ্বিগুণ দেখায়। কারণ: প্রতিটা coordinate আলাদা round করা হয়, right edge থেকে হিসাব করা হয় না।
  100% ও 200%-এ সমস্যা নেই; 125%/150%/175%-এ আছে।

### P2-8. Progress bar-এর font প্রতিটা WM_PAINT-এ নতুন করে তৈরি হয়

- **নিয়ম:** ui-ux-pro-max performance §3 — layout/paint-এ অপ্রয়োজনীয় কাজ নয়; design-system — font token একবার তৈরি।
- **প্রমাণ:** `app.rs:2530–2546` — `progress_wndproc_inner` WM_PAINT-এ প্রতিবার `CreateFontW(sx(-12), …, 700, …, "Segoe UI")`
  করে, শেষে `DeleteObject`। Verify/copy চলার সময় bar ঘন ঘন repaint হয় — প্রতিবার GDI font object
  তৈরি/মোছা। কাজ করে, কিন্তু wasteful; `App`-এর ছয়টা font-এর মতো একবার তৈরি করে রাখা যেত।
  এছাড়া `lfQuality = 0` (DEFAULT_QUALITY) — ClearType স্পষ্টভাবে চাওয়া হয়নি; system setting-এর ওপর নির্ভরশীল।

### P2-9. Token drift — design-tokens.md-এর কিছু token theme.rs-এ নেই, আর app.rs-এ raw literal আছে

- **নিয়ম:** design-system — component-এ primitive নয়, semantic token; design-token-audit — coverage ও hard-coded inventory; hallmark Floor 1 — সব রঙ token দিয়ে।
- **প্রমাণ:**
  - `design-tokens.md`-এ আছে কিন্তু `theme.rs`-এ নেই: `--kb-label` (`#E3E3E8`/`#27272A`),
    `--kb-divider` (`#333336`/`#D9D9DE`), `--kb-footer` (`#141414`/`#F4F4F5`),
    `--kb-dlg` (`#161617`), `--kb-danger-bg`। Label-এ app `theme.text` (`#FFFFFF`/`#111111`) ব্যবহার করে —
    contrast পাস করে, কিন্তু Figma-র label token-এর সঙ্গে মেলে না।
  - Header separator ও section divider আঁকা হয় `theme.border` (`#6E6E73`) দিয়ে (`app.rs:2986`, `:3002`) —
    Figma-র divider token `#333336` নয়।
  - Footer band নেই: Figma `.kb-foot`-এর background `var(--footer)` (`index.html:165`), app-এ footer
    window background-এর ওপরেই বসে (`app.rs:2406`)।
  - Raw literal: `app.rs:2552` `0xFF_FF_FF`, `app.rs:2569` `0xFF_FF_FF`/`0x11_11_11`,
    `app.rs:3020` `0xFF_FF_FF` — `KB_ON_GREEN`/`KB_TEXT_WHITE` token থাকা সত্ত্বেও।
  - `Theme.focus` token আছে কিন্তু `#[allow(dead_code)]` — paint code `DrawFocusRect` ব্যবহার করে
    (`app.rs:3131–3133`), token-টি পড়া হয় না।

### P2-10. নিচের cluster-এর gap 2px — log/status/footer গায়ে গায়ে

- **নিয়ম:** ui-ux-pro-max spacing-scale 4/8pt, `whitespace-balance`; impeccable — tight group, generous separation।
- **প্রমাণ:** `app.rs:203–212` — PROGRESS_Y 546, START_Y 574 (gap 11), ICON_ROW_Y 597 (gap 4),
  LOG_Y 623 (gap 2), STATUS_Y 643 (gap 2), FOOTER_Y 659 (gap 2), bottom margin 4।
  ওপরের অংশে gap 6px rhythm (label→field 2px, field→label 6px) থাকলেও নিচে 2px-এ নেমে এসেছে —
  log/status/footer তিনটে আলাদা লাইন হয়েও প্রায় একটাই block-এর মতো দেখায়।
  এটা fit-fix-এর documented trade-off (716px-এ আঁটাতে), তাই P2 — তবে 768px-এর চেয়ে বড়
  screen-এ (যেখানে জায়গা আছে) এই compression-এর দরকার নেই, অথচ সব screen-এ একই।

### P2-11. Section row 20px (Rufus 23px), progress→START gap 11px (Rufus 23px), bottom margin 4px (Rufus 41px)

- **নিয়ম:** Rufus 1:1 parity (brief); ui-ux-pro-max spacing-scale।
- **প্রমাণ:** `app.rs:190–198` — SECTION_H 20 (ছিল 23), LOG_H 18 (ছিল 28), gap 11 (ছিল 23),
  BOTTOM_MARGIN 4 (ছিল 6; Rufus-এর dialog bottom margin 41px — তবে Rufus-এ footer/status/log নেই,
  তাই সরাসরি তুলনা চলে না)। সবগুলো `docs/ui-size-fit-report.md` §3-এ documented trade-off —
  753→716px fit-এর জন্য। Figma sync হয়েছে বলে দাবি (2026-12-25 ~02:56), কিন্তু Figma mock-এ
  section row-এর উচ্চতা স্পষ্টভাবে pin করা নেই (`.kb-sec h2` শুধু font-size 28px, `index.html:84`) —
  Figma-তে 20px হয়েছে কিনা যাচাই হয়নি।

### P2-12. Log-এর elastic shrink 14px-এ Consolas লাইন কাটে

- **নিয়ম:** ui-ux-pro-max `dynamic-type`, line-height; frontend-ui-engineering — state-এ content না ভাঙা।
- **প্রমাণ:** `app.rs:196–198` — `LOG_H = 18`, `LOG_MIN_H = 14`। Consolas 12px-এর এক লাইনে ~15px +
  border 2px = ~17px দরকার। `fitted_layout` (`app.rs:1448–1457`) work area 712px-এর নিচে গেলে
  log-কে 14px পর্যন্ত ছোট করে — তখন এক লাইনের লেখার ~3px কাটা যাবে (descender/নিচের অংশ)।
  716px fit-এর জন্য 712px পর্যন্ত cover করে, তার নিচে (double-height taskbar) footer-ও clip হতে পারে —
  size-fit report §4-এ এটা স্বীকার করা আছে।

### P2-13. Crow-এর 1px detail fractional DPI-তে আনুপাতিকভাবে বাড়ে না

- **নিয়ম:** canvas-design — crisp geometric shape; apple-design — frame-level smoothness।
- **প্রমাণ:** `app.rs:2708–2765` — পা 2px pen, পায়ের আঙুল/mouth/tail লাইন 1px pen, চোখ 2×2px ellipse।
  `sx()` প্রতিটা coordinate round করে, কিন্তু pen width-ও integer: 125% DPI-তে 1px লাইন 1px-ই থাকে
  (round(1.25) = 1), অথচ silhouette 1.25× বড় হয় — detail তুলনামূলকভাবে পাতলা হয়ে যায়।
  150%-এ 1px → round(1.5) = 2px হয় (ঠিক), 125%/175%-এ অসামঞ্জস্য। 100% ও 200%-এ ঠিক।
  Crow-এর geometry Figma-র সঙ্গে মিলেছে (যাচাই: Figma path `M53.6 9.8…` + (12,8) = app polygon
  (66,18)…; পা Figma `M28.5 21.6` → app (40,30); চোখ Figma cx44.2/cy5.9 r0.9 → app ellipse
  (55,13)–(57,15); wing seam Figma `M34.8 10…` → app (47,18)…) — geometry-তে কোনো ভুল নেই,
  শুধু fractional DPI-তে stroke-এর rounding।

### P2-14. System text size (Dynamic Type) সম্মান করা হয় না

- **নিয়ম:** apple-design §15 — user's text-size setting সম্মান করতে হবে, layout text-এর সঙ্গে scale হবে;
  ui-ux-pro-max `dynamic-type`।
- **প্রমাণ:** Font সব fixed: `make_font(false, -12)` / bold −12 / title −22 / subtitle −14
  (`app.rs:2871–2876`)। Windows-এর "Make text bigger" setting (বা `SystemParametersInfo`
  non-client metrics) পড়া হয় না — বড় text setting-এও font 12px-ই থাকে, আর control-এর
  rect-ও বদলায় না। Win32-এ এটা করা যায় (SPI + font rebuild + relayout), কিন্তু Rufus-ও করে না —
  Rufus parity-র সঙ্গে সাংঘর্ষিক, তাই P2। একই কারণে `make_font_family`-এ `lfCharSet = 0`
  (ANSI_CHARSET, `winutil.rs`) — বাংলা fallback পুরোপুরি GDI font-linking-এর ওপর নির্ভরশীল;
  কোনো codepoint-এ linking ব্যর্থ হলে tofu box (▯) দেখাবে — আসল Windows-এ বাংলা screenshot-ই প্রমাণ।

### P2-15. Focus indicator token-এর বদলে system dotted rect

- **নিয়ম:** design-system — focus-visible ring 2px + offset; ui-ux-pro-max `focus-states` 2–4px,
  `focus-appearance` 3:1; hallmark Floor 6 — focus-visible instant।
- **প্রমাণ:** START/CANCEL-এ `DrawFocusRect` (`app.rs:3131–3133`) — 1px dotted XOR rect।
  `theme.rs`-এ `KB_FOCUS` (`#005FCC` / `#4DA3FF`, 3:1 test-সহ) token আছে, কিন্তু
  `Theme.focus` field-এ `#[allow(dead_code)]` — paint code পড়ে না। সবুজ START-এর ওপর dotted
  rect-এর visibility borderline (XOR dotted কালো/সাদা মেশে)। Native control-গুলো system focus rect পায় —
  সেটা ঠিক। Keyboard tab order creation order অনুযায়ী (`app.rs:1816–1819`) ও
  `IsDialogMessageW` দিয়ে চলে — ভালো।

### P2-16. ছোটখাটো drift — stale comment, title tracking, tooltip

- **নিয়ম:** design-token-audit — doc/code drift; apple-design §15 — tracking size-specific।
- **প্রমাণ:**
  - `app.rs:1873`-এর comment "23 px row" — SECTION_H এখন 20, comment stale।
  - Figma title `letter-spacing: -.02em` (`.kb-title`, `index.html:77`) — app-এ `SetTextCharacterExtra`
    ব্যবহার হয়নি, tracking 0। "KalaBoot" −22 bold-এ পার্থক্য ~2px — চোখে প্রায় ধরা পড়ে না।
  - Tooltip: emil-design-eng অনুযায়ী প্রথম hover-এ delay, পরেরগুলো instant হওয়া উচিত —
    `create_tooltip` (`app.rs:2798–2807`) একটাই spec ব্যবহার করে, subsequent-instant behaviour নেই।
    ছোট বিষয় — tooltip-এর অস্তিত্বটাই video-bugs fix-এ যোগ হয়েছে, ভালো।

---

## ৪. Size consistency — Rufus বনাম Figma বনাম App (main window, px @100%)

| Control | Rufus (.rc → px) | Figma (mock ÷ 2.34) | App (`app.rs`) | মন্তব্য |
|---|---|---|---|---|
| Window outer | 422 × 650 | 422 × 716 | **422 × 716** (collapsed 666) | Rufus-এর 650-এ footer/status/log নেই; 716 fit-fix |
| Client | 406 × 611 | 406 × 677 | **406 × 677** (collapsed 627) | ✓ |
| Margin বাম/ডান | 14 / 14 | 14 / 14 | **14 / 14** | ✓ |
| Device combo | (14, 56, 343, 19) | full 378 | (14, 90, 378, 19) | App full-width (Rufus-এ Save "…" button-এর জায়গা) — deliberate |
| Boot combo / SELECT | (14, 98, 259) / (315, 98, 79, 19) | 259 / 79 | **(14, 132, 259) / (315, 132, 79, 19)** | ✓ |
| Image combo | (14, 139, 168) | 378 | (14, 174, 378) | App full-width — deliberate |
| Partition / Target combo | (14, 180, 168) / (224, 180, 168) | 168 / 168 | **(14, 216, 168) / (224, 216, 168)** | ✓ |
| Half-column gap | 42 | 42 | **42** (224 − 182) | ✓ |
| Volume edit | (14, 330, 378, **23**) | 378 × ~19 | (14, 321, 378, **19**) | **P2-1: 4px ছোট** |
| FS / Cluster combo | (14, 371, 168) / (224, 371, 168) | 168 / 168 | **(14, 367, 168) / (224, 367, 168)** | ✓ |
| Checkbox pitch | 19 | 19 | **19** (417/436/455) | ✓ |
| Bad-blocks checkbox | (14, 452, 196, 19) | 196 | (14, 455, 196, 19) | প্রস্থ ✓, কিন্তু **বাংলা লেখা কাটে (P1-1)** |
| Progress bar | (14, 512, 378, **17**) | 378 × ~19, radius ~1.3 | (14, 546, 378, **17**), radius 0 | উচ্চতা ✓, radius **P2-3** |
| START / CANCEL | (217, 551, 79, 19) / (312, 551, 79, 19) | 79 × 19 | **(217, 574, 79, 19) / (312, 574, 79, 19)** | ✓ (কিন্তু 19px < WCAG 24px — P2-2) |
| Progress → START gap | 23 | 23 | **11** | fit trade-off (P2-11) |
| Section header row | 23 | ~20? (pin করা নেই) | **20** | fit trade-off (P2-11) |
| Crow | — (Rufus-এ নেই) | 56 × 26 @100% | **56 × 26, x 12–68, y 8–34** | ✓ Figma-র সঙ্গে point-for-point মিল |
| Title / subtitle | — | −24 / −14 (mock) | **−22 / −14**, y 2 / 26 | Title −24 → −22 fit-fix; subtitle y 26 |
| Icon button | — | ~19 × 19 (mock ÷ 2.34) | **24 × 24**, gap 8 | App Figma-র চেয়ে বড় — ভালো (WCAG 24px minimum মেলে) |
| Log | — | ~19 | **18** (min 14) | P2-12 |
| Bottom margin | 41 (dialog) | — | **4** | fit trade-off (P2-11) |

**যা ঠিক আছে (বিশেষভাবে):** label→field gap 2px, field→label gap 6px, half-column 168px,
ডান কলাম x=224, START/CANCEL অবস্থান ও gap 16px, combo dropdown উচ্চতা 140px,
`layout_dynamic`-এ একটাই constant source (create_controls আর layout_dynamic drift করতে পারে না),
const-assert দিয়ে layout invariant test-এ বাঁধা (`app.rs:4265+` — WIN_H ≤ 728, chain-এর যোগফল)।

---

## ৫. যেখানে Brief জেতে — Skill-এর সঙ্গে সংঘাত (ইচ্ছাকৃত, violation নয়)

| Skill-এর নিয়ম | KalaBoot-এ যা করা হয়েছে | কেন ঠিক আছে |
|---|---|---|
| ui-ux-pro-max: body 16px, line-height 1.5 | Body 12px, line-height ~1.25 (Win32 static) | Rufus-এর dialog font Segoe UI Symbol 9pt → 12px — 1:1 port-এর brief জেতে (impeccable: "The brief wins") |
| ui-ux-pro-max: spacing scale 4/8pt | Rufus DLU-র অনিয়মিত gap (2/6/11/42px) | Rufus-এর মাপই spec; scale বানানো যাবে না |
| ui-ux-pro-max: touch target 44×44 | Button 19px, icon 24×24 | Desktop mouse app; Rufus-ও 19px — তবে WCAG 2.2 gate-এর দাবির সঙ্গে tension আছে (P2-2 দেখুন) |
| hallmark: একটাই radius per level | Native control (OS radius) + owner-drawn square | Win32 native control-এর radius OS দেয়; owner-drawn-এ radius যোগ করা যায়, কিন্তু Rufus-এ square |
| frontend-design: distinctive, templated নয় | Rufus layout same-to-same | Brief-ই Rufus-এর layout; distinctiveness crow + black theme-এ |
| vercel-composition-patterns (React) | প্রযোজ্য নয় | Win32 Rust — component model-ই আলাদা; variant state explicit আছে (pressed/disabled/enabled) |
| shadcn (React) | প্রযোজ্য নয় | শুধু transferable নিয়ম (semantic token, label) apply করা হয়েছে |
| canvas-design (poster/art) | প্রযোজ্য নয় | শুধু "কিছু overlap করবে না, crisp" নীতিটা নেওয়া হয়েছে |

---

## ৬. Win32-এ যা সত্যিই সম্ভব নয় / সীমাবদ্ধতা

- **CSS-এর মতো line-height / letter-spacing control নেই।** GDI static control font-এর
  internal leading ব্যবহার করে; বাংলা fallback font-এর বড় line-height-এর জন্য static-এর
  উচ্চতা বাড়ানো ছাড়া উপায় নেই (P1-5-এর fix এটাই — font বদলানো নয়)।
- **Border-radius owner-drawn control-এ হাতে আঁকতে হয়** (`RoundRect`) — সম্ভব, কিন্তু Rufus-এ
  square; Figma-র ~1.5px radius-এর জন্য RoundRect যোগ করা যায় (P2-3)।
- **Dynamic Type / system text scaling** Win32-এ SPI দিয়ে পড়া যায়, কিন্তু Rufus-ও করে না —
  করলে পুরো layout rebuild লাগে (সব rect font-এর ওপর নির্ভরশীল)।
- **44px touch target** desktop Rufus-parity-র সঙ্গে যায় না — 19px button-ই Rufus।
- **Fractional DPI-তে sub-pixel** GDI-তে নেই — integer rounding-ই একমাত্র উপায় (P2-7, P2-13)।
- **Animation/spring** (apple-design/emil-design-eng-এর বেশিরভাগ) — GDI immediate-mode paint-এ
  transition নেই; progress bar-ও instant update হয়। এটা সীমাবদ্ধতা নয়, বৈশিষ্ট্য: animation
  না থাকায় reduced-motion-এর প্রশ্নই ওঠে না।
- **Tooltip subsequent-instant, focus ring 2px** — Win32 API দিয়ে করা যায় (`SetTextCharacterExtra`,
  `DrawFocusRect`-এর বদলে custom focus paint), কিন্তু native look থেকে সরে যায়।

---

## ৭. আসল Windows-এ যাচাই-বাকি (এই audit-এর প্রমাণ ছাড়া শেষ করা যাবে না)

1. **বাংলা UI screenshot** — bad-blocks checkbox (P1-1), footer (P1-2), danger panel (P1-3),
   subtitle/label-এর নিচের মাত্রা (P1-5) — কাটে কিনা চোখে দেখা।
2. **Section divider** (P1-4) — "Drive Properties" / "Format Options"-এর ডানে line দেখা যায় কিনা।
3. **💾 icon** (P2-4) — monochrome নাকি রঙিন emoji।
4. **Multi-monitor** (P1-6) — window অন্য DPI-র monitor-এ টেনে নিলে কী হয়।
5. **125%/150% DPI** (P2-7, P2-13) — বাম/ডান margin ও crow detail।
6. **Work area < 712px** (P2-12) — log 14px-এ লেখা কাটে কিনা।
7. **Footer প্রস্থ** — `GetTextExtentPoint32W` দিয়ে 70 অক্ষরের আসল প্রস্থ মাপা (P1-2-এর
   আনুমানিক হিসাবের বদলে)।
8. **Volume edit 19px** (P2-1) — বাংলা লেখা border ছোঁয় কিনা।

---

## ৮. ভালো দিক (যা audit-এ পাস করেছে)

- **Crow logo Figma-র সঙ্গে point-for-point মিলেছে** — silhouette polygon, পা, চোখ, wing seam,
  mouth line, tail line সব Figma path + (12,8) অনুবাদ; 1×/2×/3× render যাচাইয়ের দাবি আছে
  (`docs/crow-port-report.md`)।
- **DPI scaling-এর ভিত্তি ঠিক** — `sx()` সব rect/font-এ একইভাবে, `.round()` দিয়ে pixel alignment;
  per-monitor-V2 aware বলে bitmap blur নেই; work-area clamp + centering আছে
  (`apply_saved_placement`, stale 753px/580×1120 rect cap হয়)।
- **Contrast token-গুলো test-সহ বাঁধা** — `theme.rs`-এ WCAG 4.5:1 / 3:1 test আছে; verify-line-এর
  dark-mode tint fix (3.10:1 → 11.04:1) code-এ আছে।
- **Progress bar-এর split-text** — fill/track সীমানায় দুই রঙে লেখা, দুই mode-এই readable;
  1px border আছে।
- **Focus/keyboard** — tab order creation order, `IsDialogMessageW`, START/CANCEL-এ focus rect,
  icon button-এ accessible name + tooltip।
- **Layout invariant const-assert** — control সরলে build-ই fail করে; `layout_dynamic`-এ
  x=0 pile-up bug-এর fix আছে।
- **Icon consistency** — ◐ ⓘ ⚙ ↻ সব Segoe UI Symbol 12px, একই 24×24 button, 8px gap।

---

*এই রিপোর্ট শুধু পড়ে লেখা — কোনো code, Figma file বা commit ছোঁয়া হয়নি।*
