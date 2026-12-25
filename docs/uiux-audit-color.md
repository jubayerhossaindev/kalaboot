# KalaBoot UI/UX Deep Audit — Color / Contrast / WCAG

**তারিখ:** ২০২৬-১২-২৫ · **ভিত্তি:** commit `99534a5` · **ধরন:** read-only audit — কোনো code বদলানো হয়নি, Figma ছোঁয়া হয়নি, commit/push করা হয়নি
**অডিটর:** Color/Contrast/WCAG audit agent (ধাপ ২)

## পদ্ধতি

পড়া skill (`.agents/skills/` থেকে, প্রতিটার `SKILL.md`): `color-system-design`,
`color-system`, `color-theory`, `color-contrast`, `color-accessibility-expert`,
`contrast-master`, `apca-contrast`, `wcag-contrast`, `wcag-color-contrast`,
`wcag-audit-perceivable-color-contrast`, `wcag-audit-perceivable-color-blindness`,
`color-mode-and-theme`, `manage-color-contrast`, `status-colors-and-errors`,
`taste-color`, `brand-guidelines`, `theme-factory`।

> নোট: `brand-guidelines` আর `theme-factory` KalaBoot-এর সঙ্গে প্রাসঙ্গিক নয় —
> প্রথমটা Anthropic-এর ব্র্যান্ড রঙের skill, দ্বিতীয়টা স্লাইড/ডক থিমের টুলকিট।
> ওদের নিয়ম এখানে apply করা হয়নি; বাকি ১৫টা skill-এর নিয়ম apply করা হয়েছে।

**যাচাই করা source (শুধু পড়া):**

- `crates/kalaboot-windows/src/theme.rs` (KB টোকেন, একমাত্র সত্যের উৎস বলে দাবি)
- `crates/kalaboot-windows/src/darkmode_ext.rs` (Rufus `darkmode.c` পোর্ট — দ্বিতীয় প্যালেট)
- `crates/kalaboot-windows/src/app.rs` (WM_CTLCOLOR\*, WM_DRAWITEM, progress paint, crow)
- `crates/kalaboot-windows/src/dialogs.rs` (dialog header, `run_modal`)
- `crates/kalaboot-windows/src/state.rs` (`progress_bar_view`, `bar_fraction`, `bar_text`)
- `docs/ui/design-tokens.md`, `docs/ui-figma-parity-report.md`, `docs/video-bugs-fix-report.md`
- Figma source (শুধু পড়া): `~/workspace/ts-spaces/kalaboot-figma-ui/index.html`
- Screenshot (dark mode, আসল Windows): `~/workspace/user/media_library/image/image-7dc8d3bc.png`

**হিসাবের নিয়ম:** সব ratio WCAG 2.2 relative-luminance সূত্রে Python দিয়ে নতুন করে
হিসাব করা — `(L1+0.05)/(L2+0.05)`, sRGB linearize threshold 0.04045।
`design-tokens.md` / `theme.rs` কমেন্টের দাবিকৃত সংখ্যা অন্ধভাবে নেওয়া হয়নি;
অমিল থাকলে নিচে ধরা হয়েছে। APCA Lc APCA 0.0.98G (W3) ধ্রুবকে হিসাব করা —
**APCA এখানে সম্পূরক মাত্র, গেট নয়** (`color-system-design` + `design-tokens.md`
KB-UI-20 অনুযায়ী; WCAG 2.2-ই গেট)। APCA tier: body ≥ Lc 75, secondary ≥ 60,
large ≥ 45, non-text ≥ 15। Color-blindness simulation: Machado 2009 matrix,
severity 1.0 (protanopia / deuteranopia / tritanopia)।

**মানদণ্ড (WCAG 2.2 AA):** normal text ≥ 4.5:1, large text (≥24 px, বা ≥18.66 px bold)
≥ 3:1, non-text UI / border / focus / icon ≥ 3:1 (SC 1.4.11), রঙ কখনোই একমাত্র
সংকেত নয় (SC 1.4.1)। Disabled উপাদান SC 1.4.3 থেকে ছাড় পায়, তবে চেনা যাওয়ার
জন্য 3:1 discernibility floor ধরা হয়েছে (`contrast-master`, `manage-color-contrast`)।

## সারাংশ — এক নজরে

| বিষয় | ফল |
|---|---|
| KB টোকেন প্যালেট (theme.rs) — light/white mode | **সব text জোড়া পাস**; ১টা ব্যতিক্রম: চাপা CANCEL (নিচে V-02) |
| KB টোকেন প্যালেট — black mode (শুধু টোকেন হিসেবে) | সব text জোড়া পাস; verify tint fix সঠিক |
| **আসল dark-mode rendering** | **দুটো প্যালেটের সংঘাত — P0 (V-01):** dark mode-এ Rufus subclass প্যালেট (`#202020`/`#383838`/`#E0E0E0`) KB টোকেনকে override করে; ফলে danger panel-এর লাল, Warning হেডারের হলুদ, verify tint, muted hierarchy — সব হারিয়ে যায় |
| Progress bar | fill/track পাস; কিন্তু READY-তে পুরো সবুজ ভরা বার (Figma-তে খালি) আর error/blocked-এ লাল fill নেই (V-05) |
| Focus indicator | টোকেন আছে কিন্তু paint code পড়ে না — আসল indicator system `DrawFocusRect`, contrast যাচাই হয়নি (V-03) |
| Color-blindness | অর্থ কখনো শুধু রঙে নয় — লেখা/গ্লিফ সব জায়গায় আছে; তবে tritanopia-তে সবুজ-লাল luminance পার্থক্য মাত্র 1.49:1 (V-06) |
| White mode | ভিডিও-বাগ fix code-এ যাচাই হলো — gate + child theme reset আছে (V-08 দেখো) |
| নিষিদ্ধ সবুজ | কোডে live ব্যবহার নেই — শুধু কমেন্ট/ডকে উল্লেখ আছে ✓ |

**Violation গণনা: P0 × 1, P1 × 6, P2 × 5।** কোনো P0 text-contrast fail নেই
KB টোকেনে — P0-টা আর্কিটেকচারগত: dark mode-এ অডিট করা প্যালেটটাই আঁকা হয় না।

---

## ১. Token-by-token contrast টেবিল — KB প্যালেট (theme.rs)

### ১.১ Black mode (টোকেন হিসেবে — কিন্তু V-01 দেখো: dark mode-এ এগুলো আঁকা হয় না)

| জোড়া (fg on bg) | WCAG | APCA Lc | রায় |
|---|---|---|---|
| সাদা `#FFFFFF` on bg `#0A0A0A` (মূল লেখা) | **19.80:1** | −106.9 | ✓ AA/AAA |
| সাদা `#FFFFFF` on field `#1C1C1E` (combo/edit লেখা) | **17.01:1** | −104.4 | ✓ |
| muted `#C7C7CC` on bg `#0A0A0A` (subtitle/status/footer/log) | **11.76:1** | −73.7 | ✓ AA (APCA body 75-এর নিচে, secondary 60-এর ওপরে — নোট ১) |
| muted `#C7C7CC` on field `#1C1C1E` (log) | **10.10:1** | −71.2 | ✓ AA |
| label টোকেন `#E3E3E8` on bg (ডক/Figma মাত্র — কোডে নেই) | **15.48:1** | −89.9 | ✓ (তবে V-09) |
| সাদা on `#242426` (CANCEL bg) | **15.49:1** | −102.9 | ✓ |
| সাদা on চাপা CANCEL `#6E6E73` (border bg) | **5.07:1** | −77.1 | ✓ |
| সাদা on START `#0B6E2F` | **6.39:1** | −83.5 | ✓ AA |
| সাদা on START pressed `#095A27` | **8.39:1** | −90.1 | ✓ |
| সাদা on disabled START `#6E6E6E` | **5.10:1** | −77.2 | ✓ (তবে ডকে 5.74:1 লেখা — ভুল, V-10) |
| সাদা on danger `#C81E1E` (danger panel / হেডার) | **5.74:1** | −80.6 | ✓ AA |
| `#111111` on warning `#FFC400` (Warning হেডার) | **11.82:1** | 78.7 | ✓ AAA |
| সাদা on info `#005FCC` (টোকেন মাত্র, আঁকা হয় না) | **5.98:1** | −81.7 | ✓ |
| verify OK tint `#7ED491` on bg | **11.04:1** | −70.3 | ✓ AA (APCA 75-এর নিচে — নোট ১) |
| verify ERR tint `#FF8A80` on bg | **8.67:1** | −58.5 | ✓ AA (APCA 60-এর নিচে — নোট ১) |
| সবুজ `#0B6E2F` on bg (লেখায় নিষিদ্ধ) | **3.10:1** | −22.6 | ✗ FAIL — লেখায় ব্যবহার করা হয় না ✓ |
| লাল `#C81E1E` on bg (লেখায় নিষিদ্ধ) | **3.45:1** | −25.5 | ✗ FAIL — লেখায় ব্যবহার করা হয় না ✓ |

### ১.২ White mode

| জোড়া (fg on bg) | WCAG | APCA Lc | রায় |
|---|---|---|---|
| `#111111` on `#FFFFFF` (মূল লেখা) | **18.88:1** | 106.4 | ✓ AA/AAA |
| muted `#3F3F46` on `#FFFFFF` | **10.44:1** | 93.2 | ✓ |
| muted `#3F3F46` on `#F4F4F5` (CANCEL bg) | **9.50:1** | 87.0 | ✓ |
| `#111111` on `#F4F4F5` (CANCEL) | **17.18:1** | 100.2 | ✓ |
| label টোকেন `#27272A` on `#FFFFFF` (ডক/Figma মাত্র) | **14.89:1** | 101.5 | ✓ (তবে V-09) |
| সবুজ `#0B6E2F` on `#FFFFFF` (verify লেখা, light mode) | **6.39:1** | 80.9 | ✓ |
| লাল `#C81E1E` on `#FFFFFF` (verify লেখা, light mode) | **5.74:1** | 77.9 | ✓ |
| `#111111` on চাপা CANCEL `#767676` | **4.16:1** | 36.2 | ✗ **FAIL — V-02** |

### ১.৩ Non-text (SC 1.4.11 — ≥ 3:1)

| জোড়া | WCAG | APCA Lc | রায় |
|---|---|---|---|
| border `#6E6E73` on field `#1C1C1E` (black) | **3.36:1** | −26.6 | ✓ (margin মাত্র 0.36) |
| border `#6E6E73` on bg `#0A0A0A` (black, separator) | **3.90:1** | −29.1 | ✓ |
| border `#6E6E73` on CANCEL bg `#242426` (black) | **3.06:1** | −25.0 | ✓ (margin মাত্র 0.06 — ভঙ্গুর) |
| border `#767676` on `#FFFFFF` (white) | **4.54:1** | 70.9 | ✓ |
| border `#767676` on `#F4F4F5` (white, CANCEL) | **4.13:1** | 64.8 | ✓ |
| সবুজ fill `#0B6E2F` vs track `#000000` (black) | **3.29:1** | −23.6 | ✓ (margin 0.29) |
| সবুজ fill `#0B6E2F` vs track `#FFFFFF` (white) | **6.39:1** | 80.9 | ✓ |
| progress border `#6E6E73` vs track `#000000` | **4.14:1** | −30.1 | ✓ |
| progress border `#767676` vs track `#FFFFFF` | **4.54:1** | 70.9 | ✓ |
| focus `#005FCC` on `#FFFFFF` (light) | **5.98:1** | 79.1 | ✓ টোকেন হিসেবে — কিন্তু আঁকা হয় না (V-03) |
| focus `#4DA3FF` on `#0A0A0A` (dark) | **7.54:1** | −52.3 | ✓ টোকেন হিসেবে — কিন্তু আঁকা হয় না (V-03) |
| focus `#4DA3FF` on field `#1C1C1E` (dark) | **6.48:1** | −49.9 | ✓ টোকেন হিসেবে |
| focus `#4DA3FF` on START `#0B6E2F` | **2.43:1** | −28.9 | ✗ FAIL — START-এ focus ring এই রঙে আঁকলে ফেল (সুপ্ত, V-03) |
| focus `#005FCC` on START `#0B6E2F` | **1.07:1** | 0.0 | ✗ FAIL — সুপ্ত (V-03) |
| focus `#005FCC` on field `#1C1C1E` (ভুল mode-এ ব্যবহার হলে) | **2.84:1** | −21.9 | ✗ FAIL — টোকেন-mode গুলিয়ে গেলে ফেল (সুপ্ত) |

### ১.৪ Progress বার লেখা (দুই ভাগে আঁকা — `app.rs` progress_wndproc)

| অংশ | WCAG | রায় |
|---|---|---|
| সাদা লেখা on সবুজ fill `#0B6E2F` | **6.39:1** | ✓ |
| থিম লেখা on track — black mode (`#FFFFFF` on `#000000`) | **21.00:1** | ✓ |
| থিম লেখা on track — white mode (`#111111` on `#FFFFFF`) | **18.88:1** | ✓ |

পুরনো এক-রঙা paint-এর fail (light mode-এ 50%-এর নিচে 1.26:1) আর নেই —
split paint ঠিক আছে।

> **নোট ১ (APCA):** WCAG গেট পাস করলেও APCA body-tier (Lc 75) মিস করে তিনটি
> জোড়া: muted black `#C7C7CC` (−73.7), verify OK tint `#7ED491` (−70.3),
> verify ERR tint `#FF8A80` (−58.5; secondary-tier 60-ও মিস)। `apca-contrast`
> skill-এর নিজস্ব গেটে এগুলো body text হিসেবে ফেল; কিন্তু `color-system-design`
> skill আর KalaBoot-এর নিজের KB-UI-20 নিয়ম অনুযায়ী APCA সম্পূরক মাত্র, WCAG-ই
> গেট — তাই এগুলো **violation নয়, পর্যবেক্ষণ**। তবে verify ERR লেখাটা ছোট
> (12 px) আর গুরুত্বপূর্ণ — Lc 58.5 মানে APCA-র চোখে এটা "large/bold display"
> tier-এর কাছাকাছি, fluent body নয়। ভবিষ্যতে `#FF8A80`-কে আরও হালকা করলে
> (যেমন `#FFB3AE`-এর দিকে) APCA-ও উঠবে, WCAG-ও থাকবে।

---

## ২. আসলে আঁকা হয় যে প্যালেট — Rufus dark palette (darkmode_ext.rs)

`theme.rs`-এর KB টোকেন ছাড়াও দ্বিতীয় একটা প্যালেট আছে: Rufus `ui.h` থেকে পোর্ট করা
`dark_palette()` (`darkmode_ext.rs:90`) — `#202020` dialog bg, `#383838` control bg,
`#454545` hot bg, `#E0E0E0` normal text, `#808080` disabled text, `#646464` edge,
`#9B9B9B` hot edge, `#2980B9` toolbar icon, `#FFD700` gold fallback। এই প্যালেট
**শুধু dark mode-এ** subclass proc-গুলো দিয়ে আঁকা হয়। তার contrast:

| জোড়া | WCAG | রায় |
|---|---|---|
| `#E0E0E0` on `#202020` (সাধারণ লেখা) | **12.34:1** | ✓ |
| `#E0E0E0` on `#383838` (control-এর লেখা) | **8.88:1** | ✓ |
| `#808080` on `#202020` (disabled লেখা) | **4.13:1** | △ disabled ছাড় পেলেও 4.5-এর নিচে; 3:1 floor পাস |
| `#808080` on `#383838` (disabled লেখা, control bg) | **2.97:1** | ✗ **FAIL — 3:1 floor-ও ফেল (V-01-এর অংশ)** |
| `#646464` edge on `#202020` | **2.75:1** | ✗ **FAIL 1.4.11 (V-01)** |
| `#646464` edge on `#383838` | **1.98:1** | ✗ **FAIL 1.4.11 (V-01)** |
| `#9B9B9B` hot edge on `#202020` / `#383838` | **5.86:1 / 4.22:1** | ✓ |
| `#383838` control bg vs `#202020` dialog bg | **1.39:1** | ✗ surface আলাদা করা যায় না রঙে (V-01) |
| `#454545` hot bg vs `#202020` | **1.70:1** | ✗ hover আলাদা করা যায় না রঙে (V-01) |
| `#2980B9` toolbar icon on `#202020` | **3.79:1** | ✓ |
| `#2980B9` on `#383838` | **2.73:1** | ✗ FAIL (icon, V-01) |
| `#FFD700` gold on `#202020` / `#383838` | **11.62:1 / 8.36:1** | ✓ |

---

## ৩. Violation তালিকা

### V-01 — P0 — Dark mode-এ KB টোকেন override: দুই প্যালেটের সংঘাত

- **নিয়ম:** `color-system-design` (একটাই semantic token layer, pairing matrix-ই
  contract; component কখনো raw/palette value আঁকবে না) + `color-mode-and-theme`
  (hardcoded রঙ টোকেনের রূপ নিলে theme অনুসরণ করে না) + WCAG 1.4.11 / 1.4.1 +
  `status-colors-and-errors` (লাল = error, সব জায়গায় একই)।
- **কোথায়:** `darkmode_ext.rs:1258,1469,1649,1820,1965,2058,2207` (subclass gate-এর
  উল্টো দিক) + `darkmode_ext.rs:2136-2178` (`on_ctl_color_dlg/ctrl/static`) +
  `app.rs:4003-4031` (`apply_theme` → `dwm::win::apply_dark_mode`) +
  `dialogs.rs:555` (`run_modal` → `set_dark_mode_for_dlg` + `set_dark_mode_for_child`)।
- **প্রমাণ (mechanism):** `window_ctl_color_subclass` dark mode-এ `WM_CTLCOLORSTATIC /
  WM_CTLCOLOREDIT / WM_CTLCOLORLISTBOX / WM_CTLCOLORDLG` ধরে নিজে brush ফেরত দেয় —
  `DefSubclassProc` ডাকা হয় না, তাই `app.rs`-এর `WM_CTLCOLOR*` handler
  (danger লাল, verify tint, muted) আর `dialogs.rs`-এর handler (Warning হেডার)
  কখনো চলে না। White mode-এ gate pass-through দেয় বলে ওখানে সব ঠিক।
- **যা হারায় (black mode-এ, অর্থাৎ default থিমে):**
  1. **Danger panel লাল থাকে না** — `app.rs:2879,3020` (`KB_DANGER` brush + সাদা লেখা,
     5.74:1) কখনো আঁকে না; বদলে `#E0E0E0` লেখা on `#202020` (12.34:1 — পড়া যায়,
     কিন্তু **লাল সতর্কতা-সংকেতটাই নেই**)। Danger STATIC-এ `SS_NOTIFY` নেই
     (`app.rs:2260`, `ST_LEFT`) বলে accent রঙও পায় না। System disk বাছলে
     "BLOCKED" লেখাটা থাকে, লাল panel থাকে না।
  2. **Warning dialog-এর হলুদ হেডার থাকে না** — `dialogs.rs:630-637` (`#FFC400` bg +
     `#111111` লেখা, 11.82:1) override হয়ে `#202020` bg + `#E0E0E0` লেখা হয়।
     হেডার STATIC-ও `ST_LEFT`, `SS_NOTIFY` নেই (`dialogs.rs:692-704`)।
  3. **Verify tint হারায়** — `#7ED491` (11.04:1) / `#FF8A80` (8.67:1) বদলে
     `#E0E0E0` হয়; OK/failed-এর রঙ-পার্থক্য থাকে না (লেখার শব্দে অর্থ বাঁচে)।
  4. **Muted hierarchy সমতল হয়** — subtitle/status/footer/log-এর `#C7C7CC`
     (11.76:1) বদলে `#E0E0E0` হয়; primary/muted পার্থক্য মুছে যায়।
  5. **Field bg বদলে যায়** — `#1C1C1E` (Figma `--field`) বদলে `#383838`;
     dialog erase bg `#0A0A0A` (`dialogs.rs:206`, `theme.bg`) বনাম static bg
     `#202020` — একই dialog-এ দুই রঙের patchwork।
  6. Rufus প্যালেটের নিজের fail-গুলোও dark mode-এ live হয়: edge `#646464`
     2.75:1 / 1.98:1 (1.4.11 FAIL), disabled লেখা `#808080` on `#383838`
     2.97:1 (3:1 floor FAIL), control/dialog bg পার্থক্য 1.39:1।
- **স্ক্রিনশট নোট:** `image-7dc8d3bc.png` (dark mode) দেখে এই সংঘাত ধরা যায় না —
  `#1C1C1E` আর `#383838` ছোট স্ক্রিনশটে প্রায় একই দেখায়; code path-ই প্রমাণ।
  স্ক্রিনশটে label সাদা, field-এ border, verify লাইন আর সবুজ progress bar —
  দুই প্যালেটেই এগুলো পড়া যায়, তাই ছবি "ঠিক আছে" দেখায়।
- **Severity P0** — কারণ: (ক) অডিট করা টোকেন-প্যালেটটাই default থিমে আঁকা হয় না,
  ফলে §১-এর সব পাস dark mode-এ অর্থহীন; (খ) destructive-action-এর লাল সতর্কতা
  হারায় — `status-colors-and-errors`-এর "each colour means exactly one thing,
  used consistently everywhere" ভাঙে; (গ) theme.rs-এর contrast test-গুলো
  constant-এর ওপর চলে, rendered output-এর ওপর নয়, তাই CI এই override ধরতে
  পারে না।

### V-02 — P1 — চাপা CANCEL, white mode: লেখা 4.16:1 (AA fail)

- **নিয়ম:** WCAG 2.2 SC 1.4.3 (normal text ≥ 4.5:1); `taste-color` / `manage-color-contrast`
  (hover/pressed state-এর resolved রঙও matrix-এ যাচাই করতে হয়)।
- **কোথায়:** `app.rs:3095-3101` (`WM_DRAWITEM`: pressed CANCEL → `(theme.border, theme.text)`)।
- **প্রমাণ:** white mode-এ `#111111` on `#767676` = **4.16:1** (APCA Lc 36.2 — secondary
  tier 60-ও মিস)। CANCEL লেখা bold 12 px — 14 pt bold (18.66 px) সীমার নিচে, তাই
  large-text 3:1 প্রযোজ্য নয়; 4.5:1 লাগে। Dark mode-এ একই জোড়া
  `#FFFFFF` on `#6E6E73` = 5.07:1 পাস — শুধু white mode-এ ফেল।
- **Severity P1** — pressed state ক্ষণস্থায়ী হলেও চাপা অবস্থায় লেখা ফেল করে;
  fix: pressed CANCEL-এর bg `#767676` বদলে গাঢ় করা (যেমন `#5A5A5A`, সাদা লেখা
  7.2:1) বা লেখা `#000000` করা — তবে সেটা নতুন টোকেন সিদ্ধান্ত, এই audit শুধু ধরল।

### V-03 — P1 — Focus indicator: টোকেন আছে, আঁকা হয় না; আসল indicator যাচাই হয়নি

- **নিয়ম:** WCAG 2.2 SC 1.4.11 (focus ≥ 3:1) + SC 2.4.7 (focus visible) +
  `contrast-master` (focus indicator সব background-এ visible হতে হবে; `outline: none`-এর
  বদলে বিকল্প লাগে) + `color-system-design` (pairing matrix-এ focus/background সব
  surface-এ থাকতে হবে)।
- **কোথায়:** `theme.rs:118-121` (`Theme.focus` — `#[allow(dead_code)]`, কমেন্টেই লেখা
  "not read by the paint code yet") + `app.rs:3140-3144` (`WM_DRAWITEM`-এ শুধু
  START/CANCEL-এ `DrawFocusRect`) + `darkmode_ext.rs` (`render_button`-এও `DrawFocusRect`)।
- **প্রমাণ:** `KB_FOCUS #005FCC / KB_FOCUS_DARK #4DA3FF` কোনো paint code পড়ে না;
  `theme.rs`-এর `focus_indicators_meet_3_to_1` test শুধু constant যাচাই করে।
  আসল indicator system `DrawFocusRect` (dotted rect, OS-এর রঙ) — তার contrast
  কোনো surface-এর সঙ্গে কোডে যাচাই করা যায় না। আর টোকেনগুলো নিজেরাও সব surface-এ
  পাস করে না: `#4DA3FF` on START `#0B6E2F` = **2.43:1**, `#005FCC` on START =
  **1.07:1**, `#005FCC` on field `#1C1C1E` (ভুল mode-এ গেলে) = **2.84:1** —
  ভবিষ্যতে টোকেন wire করলেও START-এর ওপর focus ring ফেল করবে (double-ring বা
  বিপরীত রঙ লাগবে)।
- **Severity P1** — keyboard user-দের জন্য focus দেখা যাওয়া বাধ্যতামূলক; বর্তমান
  অবস্থা "টোকেন পাস" বলে দাবি করা হলেও rendered focus অযাচাইকৃত।

### V-04 — P1 — Progress bar: READY-তে পুরো সবুজ ভরা বার (Figma-বিরোধী, অর্থ-ভুল)

- **নিয়ম:** `status-colors-and-errors` (সবুজ = success/সম্পন্ন, শুধু সেটাই বোঝাবে;
  প্রতিটা রঙের একটাই অর্থ) + `taste-color` (এক accent, এক কাজ) + Figma parity।
- **কোথায়:** `state.rs:64-70` (`bar_fraction`: Ready/Verified/Done → 1.0) +
  `app.rs:414-429` (ProgressView init fraction 1.0, "READY")।
- **প্রমাণ:** Figma source-এ READY bar `--pct:0%`, fill width 0 (খালি track)।
  App-এ startup-এ bar পুরো সবুজ ভরা থাকে "READY" লেখাসহ — কিছু না করেই
  "সম্পন্ন"-র সবুজ সংকেত। `Verified`/`Done`-এ 1.0 ঠিক, `Ready`-তে 1.0 ভুল।
  স্ক্রিনশটে (verify চলাকালীন 22.2%) এটা ধরা পড়ে না — startup/READY অবস্থায় দেখা যায়।
- **Severity P1** — রঙের অর্থ-বিভ্রাট (false success signal); text "READY" থাকায়
  SC 1.4.1 লঙ্ঘন নয়, কিন্তু status-semantics ভাঙে।

### V-05 — P1 — Error/blocked অবস্থায় progress fill-এ লাল নেই (Figma-বিরোধী)

- **নিয়ম:** `status-colors-and-errors` (লাল = error, সব জায়গায় একই) + Figma parity।
- **কোথায়:** `app.rs:2506-2519` (progress_wndproc সবসময় `KB_GREEN` fill আঁকে;
  error/blocked শাখা নেই) + `state.rs:49-61,64-70` (`VerifyFailed` → "SHA-256 FAILED",
  fraction 0.0; `Error` → "ERROR", fraction 0.0)।
- **প্রমাণ:** Figma wrong-disk screen: `.progress.blocked .fill { background:
  var(--kb-danger); width: 100% }`, border-ও `--kb-danger` — লাল ভরা বার
  "BLOCKED — SYSTEM DISK"। App-এ blocked/error-এ bar খালি থাকে (শুধু track +
  লেখা); সবুজ কখনো লাল হয় না। লেখায় অর্থ বাঁচে (1.4.1 OK), কিন্তু Figma-র
  রঙ-সংকেত App-এ নেই।
- **Severity P1** — V-04-এর উল্টো দিক: সবুজ শুধু success নয়, error-ও সবুজ-বিহীন
  (খালি) দেখায়; দুটো মিলে progress bar-এর রঙ-ভাষা Figma থেকে আলাদা।

### V-06 — P1 — Color-blindness: tritanopia-তে সবুজ-লাল প্রায় এক (luminance 1.49:1)

- **নিয়ম:** WCAG 2.2 SC 1.4.1 (রঙ একমাত্র সংকেত নয়) + `color-system-design`
  (protanopia/deuteranopia/tritanopia-তে LMS-space simulation, redundant channel
  বাধ্যতামূলক) + `wcag-audit-perceivable-color-blindness` + `taste-color`
  (লাল-সবুজ একমাত্র সংকেত কখনো নয়: ✓/✕, লেখা, আকৃতি লাগে)।
- **প্রমাণ (Machado 1.0 simulation):**
  - protanopia: সবুজ `#0B6E2F` → `#4A4B45`, লাল `#C81E1E` → `#9C9B1E` — দুটোর
    luminance ratio **2.99:1** (আলাদা করা যায়)।
  - deuteranopia: সবুজ → `#463F49`, লাল → `#A3AB1E` — ratio **4.06:1**।
  - **tritanopia: সবুজ → `#1B5254`, লাল → `#C41E1E` — ratio মাত্র 1.49:1 —
    দুটো প্রায় একই উজ্জ্বলতা; রঙ দিয়েও, উজ্জ্বলতা দিয়েও আলাদা করা কঠিন।**
  - verify tint-গুলোও tritanopia-তে কাছাকাছি: OK `#7ED491` → `#84B2B5`
    (on black 8.50:1), ERR `#FF8A80` → `#FB8485` (8.24:1) — দুটোই হালকা, পার্থক্য
    প্রায় শুধু hue-তে।
- **তবে যা বাঁচায়:** কোথাও অর্থ শুধু রঙে নেই — verify লাইনে শব্দ আছে
  ("Verifying…/PASS/FAILED"), danger panel-এ লেখা আছে, Warning dialog-এ ⚠ glyph +
  লেখা আছে, progress bar-এ % + লেখা আছে। তাই SC 1.4.1 লঙ্ঘন হয়নি।
- **Severity P1** (সতর্কতা, লঙ্ঘন নয়) — V-01-এর কারণে dark mode-এ danger panel-এর
  লাল হারালে tritanopia user-দের জন্য লাল-সংকেতের redundancy আরও কমে; আর
  ভবিষ্যতে কোনো জায়গায় শুধু সবুজ/লাল fill দিয়ে status বোঝানো হলে tritanopia-তে
  সেটা ভেঙে যাবে।

### V-07 — P1 — White mode "ঠিক করা হয়েছে" — কিন্তু আসল Windows-এ যাচাই বাকি

- **নিয়ম:** `color-system-design` (pairing matrix দুই theme-এই rendered output-এ
  যাচাই করতে হবে) + `wcag-color-contrast` (token-level check যথেষ্ট নয়, rendered
  DOM/স্ক্রিনও scan করতে হয়)।
- **যাচাই:** `docs/video-bugs-fix-report.md`-এর White-mode fix code-এ আছে কি না
  দেখা হয়েছে — **আছে:** ৭টা subclass proc-এর গোড়ায় pass-through gate
  (`darkmode_ext.rs:1258,1469,1649,1820,1965,2058,2207` — `!is_dark_mode_enabled()`
  হলে `DefSubclassProc`) + light branch-এ `set_light_mode_for_child`
  (`darkmode_ext.rs:2348-2366,2405-2426` — সব child-এর `DarkMode_Explorer` /
  `DarkMode_CFD` theme সরানো)। Fix-এর যুক্তি ঠিক।
- **কিন্তু:** এই audit-এর হাতে White-mode-এর **কোনো আসল Windows screenshot নেই** —
  দেওয়া স্ক্রিনশট (`image-7dc8d3bc.png`) dark mode-এর। ভিডিও-বাগ রিপোর্টেও
  "আসল Windows-এ যাচাই বাকি" লেখা আছে। Combo dropdown list (`DarkMode_CFD`
  সরানোর পর), tooltip, checksum dialog-এর hash edit — light mode-এ এগুলোর রঙ
  code-পড়ে নিশ্চিত করা যায় না (system theme-এর ওপর নির্ভরশীল)।
- **Severity P1** — fix-টা code-এ ঠিক মনে হয়, কিন্তু "White mode পড়া যায়"
  দাবিটা এখনো rendered প্রমাণ ছাড়া।

### V-08 — P2 — Dialog-এর তিন রকম dark background (টোকেন অমিল)

- **নিয়ম:** `color-system-design` (প্রতিটা semantic টোকেনের প্রতি theme-এ একটাই
  mapping) + `color-mode-and-theme` (surface hierarchy lightness ধাপে, এক hue পরিবার)।
- **প্রমাণ:** dark dialog background তিন জায়গায় তিন রকম —
  `--kb-dlg-black #161617` (ডক + Figma; **কোডে কোথাও ব্যবহার হয় না**),
  `theme.bg #0A0A0A` (dialog `WM_ERASEBKGND`, `dialogs.rs:206`),
  Rufus `#202020` (dark-mode subclass-এ static bg, `darkmode_ext.rs:2136`)।
  একই dialog-এ erase `#0A0A0A` বনাম label-chip `#202020` — patchwork (V-01-এর অংশ,
  তবে টোকেন-স্তরে আলাদা সমস্যা: `--kb-dlg-*` টোকেনের কোনো code mapping নেই)।
- **Severity P2** — V-01 ঠিক হলে এই অমিলের অর্ধেক মিটবে; `#161617` টোকেনটা
  হয় wire করতে হবে, নয় ডক থেকে সরাতে হবে।

### V-09 — P2 — Label/divider/footer টোকেন ডকে আছে, কোডে নেই (বা fail করে)

- **নিয়ম:** `color-system-design` (semantic টোকেন component code-তে ব্যবহার হবে,
  raw value নয়; pairing matrix-এ সব টোকেন থাকবে)।
- **প্রমাণ:**
  - `--kb-label-black #E3E3E8` / `--kb-label-white #27272A` (ডক + Figma) —
    `theme.rs`-এ `KB_LABEL` নেই; app লেবেল আঁকে `theme.text` (`#FFFFFF`/`#111111`)
    দিয়ে — contrast পাস (19.80:1 / 18.88:1), কিন্তু টোকেনটা dead doc।
  - `--kb-divider-black #333336` on `#0A0A0A` = **1.57:1**, `--kb-divider-white
    #D9D9DE` on `#FFFFFF` = **1.41:1** — non-text 3:1-এর অনেক নিচে। কোডে এই টোকেন
    ব্যবহার হয় না (section divider `theme.border` দিয়ে আঁকা হয়, পাস), তবে
    ডক/Figma-তে "divider" নামে থাকা রঙ separator হিসেবে ব্যবহার হলে 1.4.11 ফেল।
  - `--kb-footer-black #141414` vs bg `#0A0A0A` = **1.07:1**, white `#F4F4F5` vs
    `#FFFFFF` = **1.10:1** — footer surface bg থেকে রঙে আলাদা করা যায় না;
    কোডেও footer `bg_brush`-এই আঁকা হয় (টোকেন unused)।
- **Severity P2** — বর্তমানে rendered fail নয় (ব্যবহার হয় না), তবে টোকেন-ডক
  আর কোডের drift; ভবিষ্যতে কেউ ডক দেখে divider/footer ব্যবহার করলে fail হবে।

### V-10 — P2 — ভুল contrast সংখ্যা ডকে (disabled + green-700 নামকরণ)

- **নিয়ম:** `color-accessibility-expert` (প্রতিটা সংখ্যার প্রমাণ file/line-এ
  grounded হতে হবে)।
- **প্রমাণ:**
  - `design-tokens.md`: `--kb-on-disabled #FFFFFF` "disabled bg-তে 5.74:1" —
    আসল হিসাব `#FFFFFF` on `#6E6E6E` = **5.10:1**। 5.74:1 আসলে সাদা on `#C81E1E`-এর
    সংখ্যা — ভুল copy। পাস তবু পাস (5.10 ≥ 4.5), কিন্তু সংখ্যাটা ভুল; parity
    রিপোর্টেও একই 5.74:1 পুনরাবৃত্তি হয়েছে।
  - `design-tokens.md` OKLCH টেবিল বনাম Figma: green-700 ডকে
    `oklch(0.38 0.10 145)` = `#095A27`, Figma-তে `oklch(47.16% 0.1285 149.03)`;
    green-600 ডকে `oklch(0.45 0.12 145)`, Figma-তে `oklch(52% 0.135 149)` —
    একই ধাপের দুই OKLCH triple, একই hex দাবি। OKLCH মানগুলো approximate/unverified।
- **Severity P2** — সংখ্যা-ভুল; contrast পাস থাকায় user-এর চোখে কিছু বদলায় না।

### V-11 — P2 — High-contrast / forced-colors টোকেন কলাম নেই

- **নিয়ম:** `color-system-design` (high-contrast টোকেন কলাম লেখা + forced-colors-এ
  রঙ-ছাড়া অর্থ টিকে থাকতে হবে; interactive control-এ আসল border থাকতে হবে) +
  `contrast-master` (`prefers-contrast` / `forced-colors` সাপোর্ট)।
- **প্রমাণ:** `dark_mode_from_setting` high contrast-এ dark mode বন্ধ করে
  (`darkmode_ext.rs`) — সেটা ভালো। কিন্তু এরপরও app নিজের custom রঙ আঁকে
  (সবুজ START, লাল danger, custom progress) — Windows High Contrast-এর system
  রঙ (`GetSysColor`) কোথাও পড়া হয় না; `Theme`-এ HC কলাম নেই; `prefers-contrast:
  more`-এর সমতুল্য কিছু নেই। HC mode-এ START সবুজ on সাদা 6.39:1 পড়া যায়,
  তাই ভয়াবহ নয় — তবে HC user-এর বেছে নেওয়া system প্যালেটকে app অগ্রাহ্য করে।
- **Severity P2** — Rufus-এরও একই সীমাবদ্ধতা (1:1 port); তবে skill-এর দাবি
  অনুযায়ী HC কলাম ডকে থাকা উচিত।

### V-12 — P2 — Icon-row glyph আর combo dropdown-এর রঙ system theme-এর ওপর নির্ভরশীল, যাচাই হয়নি

- **নিয়ম:** `wcag-color-contrast` (rendered রঙ যাচাই করতে হয়, token-level নয়) +
  `color-system-design` (icon/background pairing matrix-এ থাকবে, SC 1.4.11 ≥ 3:1)।
- **প্রমাণ:** icon-row বোতাম (◐ ⓘ ⚙ ↻ 💾, "Test speed" সহ) standard Win32 button —
  dark mode-এ `DarkMode_Explorer` theme, light mode-এ standard theme আঁকে; glyph-এর
  রঙ কোনো KB টোকেন নয়, code থেকে contrast বের করা যায় না। একইভাবে combo
  dropdown list (`DarkMode_CFD` / light system theme) আর tooltip-এর রঙ system-এর।
  স্ক্রিনশটে icon-গুলো দেখা যায় (সাদা glyph, কালো bg) — চোখে ঠিক লাগে, কিন্তু
  সংখ্যায় যাচাই হয়নি।
- **Severity P2** — স্ক্রিনশটে সমস্যা দেখা যায়নি; তবে CI-তে ধরা পড়ে না বলে
  Windows theme/সংস্করণ বদলে নীরবে ভাঙতে পারে।

---

## ৪. যেগুলো পাস করেছে (যাচাইকৃত, সংখ্যাসহ)

| বিষয় | প্রমাণ |
|---|---|
| START সবুজ `#0B6E2F` + সাদা লেখা | **6.39:1** AA পাস (দুই theme-এই একই) — `theme.rs:16,258` |
| নিষিদ্ধ সবুজ | কোডে live ব্যবহার নেই; শুধু `theme.rs:5-6` কমেন্ট আর ডকে ban-list আছে ✓ |
| Verify tint fix | Dark mode-এ `#0B6E2F` লেখা 3.10:1 / `#C81E1E` 3.45:1 ফেল — বদলে `#7ED491` 11.04:1 / `#FF8A80` 8.67:1; `theme.rs`-এ test `verify_dark_tints_meet_4_5_to_1` আছে ✓ (তবে V-01-এর কারণে dark mode-এ tint আঁকাই হয় না — fix-টা white-mode-পাস আর টোকেন-স্তরে সঠিক, rendered dark mode-এ অকার্যকর) |
| Progress split text | Fill-এ সাদা 6.39:1, track-এ থিম লেখা 21.00:1 / 18.88:1 ✓ |
| Progress fill/track | Black 3.29:1, white 6.39:1 — 1.4.11 পাস ✓ (আগের 2.66:1 fail ঠিক হয়েছে) |
| Border | Black field-এ 3.36:1 / bg-তে 3.90:1; white-এ 4.54:1 — 1.4.11 পাস ✓ (তবে black-এ margin মাত্র 0.36/0.06 — ভঙ্গুর, নিচে দেখো) |
| Muted text | দুই mode-এ 10:1-এর ওপরে ✓ |
| Warning হেডার (টোকেন হিসেবে) | `#111111` on `#FFC400` 11.82:1 AAA ✓ (তবে dark mode-এ আঁকা হয় না — V-01) |
| Danger panel (টোকেন হিসেবে) | সাদা on `#C81E1E` 5.74:1 ✓ (তবে dark mode-এ আঁকা হয় না — V-01) |
| White-mode gate | ৭টা subclass-এ pass-through + `set_light_mode_for_child` আছে ✓ (V-07: rendered যাচাই বাকি) |
| Figma faint টেক্সট | `#9A9A9A` on `#1E1E1E` 5.92:1, on `#2C2C2C` 4.96:1 — Figma frame-এর ছোট লেখাও পাস ✓; `#0D99FF` on `#1E1E1E` 5.57:1 পাস, তবে সাদা bg-তে 2.99:1 ফেল — Figma-তে link-রঙ হিসেবে সাদা bg-তে ব্যবহার হলে ফেল (Figma-only নোট) |
| Halation | Black mode pure `#000000` bg নয় (`#0A0A0A`), লেখা pure white `#FFFFFF` হলেও bg-এর সঙ্গে 19.80:1 — `color-theory`-এর "bg #121212–#1E1E1E, text #E0E0E0" সুপারিশের চেয়ে bg আরও গাঢ়; তবে Rufus-সমতা (same-to-same) এটাই চায়, আর contrast পাস করে |
| Theme default system-based | `Theme::resolve` + `dark_mode_from_registry` — OS অনুসরণ করে, manual override আছে ✓ (`color-mode-and-theme`-এর combined মডেল) |

## ৫. ভঙ্গুর margin (এখন পাস, কিন্তু সামান্য নাড়লেই ফেল)

| জোড়া | বর্তমান | ফেল হতে বাকি |
|---|---|---|
| border `#6E6E73` on CANCEL bg `#242426` (black) | 3.06:1 | 0.06 |
| border `#6E6E73` on field `#1C1C1E` (black) | 3.36:1 | 0.36 |
| সবুজ fill vs track `#000000` (black) | 3.29:1 | 0.29 |
| disabled লেখা `#808080` on `#202020` (Rufus palette) | 4.13:1 | 0.37 (4.5-এর নিচে আগেই) |

`color-system-design`-এর pairing matrix CI-তে gate করার দাবি অনুযায়ী, এই জোড়াগুলো
`theme.rs`-এর test-এ আছে (border/fill/track) — ভালো। কিন্তু Rufus প্যালেটের
জোড়া (`#646464` edge, `#808080` disabled) কোনো test-এ নেই — V-01 ঠিক না হলে
ওগুলো CI-তে ধরা পড়বে না।

## ৬. Figma বনাম App — রঙের অমিল (সংক্ষেপ)

| বিষয় | Figma | App | অবস্থা |
|---|---|---|---|
| READY progress fill | খালি (0%) | পুরো সবুজ (100%) | ✗ V-04 |
| Blocked progress fill | লাল `#C81E1E`, 100% | সবুজ নেই (খালি) / লাল নেই | ✗ V-05 |
| Danger panel | হালকা tint `rgba(200,30,30,.16)` + লাল লেখা/বর্ডার (frame-এ) | solid `#C81E1E` + সাদা লেখা (white mode-এ); dark mode-এ লালই নেই | △ ডিজাইন-ভিন্নতা + V-01 |
| Dialog bg | `#161617` | `#0A0A0A` (erase) / `#202020` (dark subclass) | ✗ V-08 |
| Label টোকেন | `#E3E3E8` / `#27272A` | `theme.text` দিয়ে আঁকা | △ V-09 |
| Green tonal OKLCH | 600: `oklch(52% 0.135 149)` | ডক: `oklch(0.45 0.12 145)` | △ V-10 |
| Crow | `#FFFFFF` / `#111111` (theme.logo) | একই | ✓ |
| Muted/border/track/focus টোকেন মান | ডক = Figma = theme.rs | একই মান | ✓ (টোকেন-স্তরে) |

## ৭. পরের ধাপের জন্য সুপারিশ (audit মাত্র — implement করা হয়নি)

1. **V-01 আগে:** dark mode-এ `window_ctl_color_subclass`-এর `WM_CTLCOLOR*` শাখা
   KB থিমের রঙ ফেরত দিক (অথবা main window/dialog-এ subclass-এর color শাখা
   সরিয়ে `app.rs`/`dialogs.rs` handler-কে চলতে দেওয়া হোক) — Rufus-সমতা বনাম
   KB টোকেন-এর সিদ্ধান্ত parent-এর। যেটাই হোক, rendered dark-mode screenshot
   দিয়ে যাচাই করতে হবে।
2. **V-02:** pressed CANCEL white mode-এর bg গাঢ় করা বা লেখা বদলানো।
3. **V-03:** focus ring আসলে আঁকা হোক KB টোকেনে (START-এর ওপর double-ring,
   কারণ একক রঙ 2.43:1/1.07:1 ফেল করে), আর rendered focus-এর test যোগ করা হোক।
4. **V-04/V-05:** `bar_fraction`-এ Ready → 0.0; error/blocked/verify-failed-এ
   লাল fill (Figma-মতো) — রঙের অর্থ Figma-র সঙ্গে মেলানো।
5. **V-07:** White mode-এর আসল Windows screenshot (combo dropdown খোলা অবস্থাসহ)
   নেওয়া।
6. CI-তে `theme.rs` test-এর পাশে Rufus প্যালেটের জোড়ার test যোগ করা (যতদিন ওই
   প্যালেট আঁকা হয়), আর `design-tokens.md`-এর 5.74:1 (disabled) সংখ্যাটা 5.10:1
   করা।
7. টোকেন-ডক পরিষ্কার করা: `--kb-dlg-*`, `--kb-label-*`, `--kb-divider-*`,
   `--kb-footer-*` — হয় কোডে wire করা, নয় "Figma-only / অব্যবহৃত" বলে চিহ্নিত করা।

## ৮. সীমাবদ্ধতা (এই audit যা দেখেনি)

- আসল Windows-এ White-mode screenshot নেই (V-07); dark-mode screenshot একটাই,
  ছোট (480 px) — সূক্ষ্ম রঙ (`#1C1C1E` বনাম `#383838`) তাতে আলাদা করা যায় না।
- Combo dropdown list, tooltip, context menu-র রঙ system theme-এর — code থেকে
  বের করা যায় না (V-12)।
- High-contrast mode-এ rendered অবস্থা দেখা হয়নি (V-11)।
- APCA Lc নিজের implementation-এ হিসাব করা (0.0.98G ধ্রুবক); ±2 Lc পর্যন্ত
  tool-ভেদে পার্থক্য হতে পারে — WCAG সংখ্যাগুলোই নির্ভরযোগ্য গেট।
- `theme.rs` test-এর luminance threshold 0.03928 (পুরনো), WCAG 2.2-এ 0.04045 —
  পার্থক্য নগণ্য, কোনো রায় বদলায় না।

---

*এই রিপোর্ট read-only audit। কোনো code, Figma file, বা ডক (এই ফাইল ছাড়া)
বদলানো হয়নি।*
