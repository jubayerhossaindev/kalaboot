# Rufus Original Size — Deep Research (প্রতিটা Screen)

Source: `~/workspace/kalaboot-reference/rufus/src/rufus.rc` (Rufus 4.17.2459),
`rufus.c`, `ui.c`, `ui_data.h`, `stdlg.c` + ব্যবহারকারীর আসল Rufus screenshot
(`image-69bbb0aa.png`, 950×1234)। তারিখ: 2026-12-24।

## 0. Dialog Unit → Pixel কীভাবে হিসাব হয়

- সব dialog-এর font একটাই: **Segoe UI Symbol, 9pt** (`FONT 9, "Segoe UI Symbol"`).
- Rufus `GetDialogBaseUnits()`-কে বিশ্বাস করে না (`ui.c:120` — "returns garbage data")।
  নিজে `MapDialogRect({0,0,4,8})` দিয়ে base unit বের করে।
- 96 DPI-তে Segoe UI Symbol 9pt-এর base unit: **X=7, Y=15**।
  তাই **px = DLU_x × 7/4, py = DLU_y × 15/8** (100% DPI)।
- DPI scale: `fScale = GetDeviceCaps(LOGPIXELSX) / 96.0` (`rufus.c:2856,3730`)।
  আসল pixel = 100%-pixel × fScale।
- Screenshot cross-check: Device combo (DLU 196×10) ছবিতে ~896×40px,
  START (DLU 45×10) ছবিতে ~193×41px → ছবিতে ~4.3 px/DLU (X), ~4.0 px/DLU (Y)।
  অর্থাৎ ছবিটা ~2.3× scale-এ (ব্যবহারকারীর display ~225–250% বা capture upscale)।
  Grounding box-এ ±5% ভুল থাকতে পারে — DLU-ই নির্ভরযোগ্য, px আনুমানিক।

## 1. Main Dialog — IDD_DIALOG (সবচেয়ে গুরুত্বপূর্ণ)

- Dialog: `12, 12, 232, 326` DLU → client **406 × 611 px @100%**
  (বাইরের window frame + title bar সহ ≈ 422 × 650 px @100%)।
- Style: `DS_SETFONT | DS_MODALFRAME | DS_CENTER | WS_MINIMIZEBOX | WS_POPUP | WS_CAPTION | WS_SYSMENU`,
  ExStyle `WS_EX_ACCEPTFILES`। Caption "Rufus 4.17.2459"।
- **Margin (সব DLU → px @100%):** বাম 8 = 14px, ডান 8 = 14px (control শেষ 224, dialog 232),
  উপরে 6 = 11px (প্রথম label y=6), নিচে 22 = 41px (button শেষ 304, dialog 326) —
  নিচের margin বড়, screenshot-এও তাই দেখা যায়।

### 1.1 প্রতিটা Control-এর Rect (x, y, w, h — DLU; px @100% বন্ধনীতে)

| Control | x | y | w | h | px (x, y, w, h) |
|---|---|---|---|---|---|
| Drive Properties (section header label) | 8 | 6 | 53 | 12 | (14, 11, 93, 23) |
| Device (label) | 8 | 21 | 216 | 8 | (14, 39, 378, 15) |
| Device (combo) | 8 | 30 | 196 | 10 | (14, 56, 343, 19) |
| Save "…" (hidden button) | 210 | 30 | 14 | 12 | (368, 56, 25, 23) |
| Boot selection (label) | 8 | 43 | 216 | 8 | (14, 81, 378, 15) |
| Boot selection (combo) | 8 | 52 | 148 | 10 | (14, 98, 259, 19) |
| Hash "#" (hidden button) | 162 | 52 | 10 | 12 | (284, 98, 18, 23) |
| SELECT (button) | 180 | 52 | 45 | 10 | (315, 98, 79, 19) |
| Image option (label) | 8 | 65 | 216 | 8 | (14, 122, 378, 15) |
| Image option (combo) | 8 | 74 | 96 | 30 | (14, 139, 168, 56) |
| Persistence slider | 125 | 76 | 34 | 8 | (219, 143, 60, 15) |
| Persistence size (edit) | 160 | 74 | 36 | 12 | (280, 139, 63, 23) |
| Persistence units (combo) | 200 | 74 | 24 | 30 | (350, 139, 42, 56) |
| Partition scheme (label) | 8 | 87 | 96 | 8 | (14, 163, 168, 15) |
| Partition scheme (combo) | 8 | 96 | 96 | 30 | (14, 180, 168, 56) |
| Target system (label) | 128 | 87 | 96 | 8 | (224, 163, 168, 15) |
| Target system (combo) | 128 | 96 | 96 | 30 | (224, 180, 168, 56) |
| "?" CSM help | 226 | 97 | 8 | 15 | (396, 182, 14, 28) |
| Show advanced drive properties (checkbox, hidden) | 8 | 109 | 216 | 10 | (14, 204, 378, 19) |
| List USB Hard Drives (checkbox) | 8 | 119 | 216 | 10 | (14, 223, 378, 19) |
| Add fixes for old BIOSes (checkbox) | 8 | 129 | 216 | 10 | (14, 242, 378, 19) |
| Enable runtime UEFI media validation (checkbox) | 8 | 139 | 216 | 10 | (14, 261, 378, 19) |
| Format Options (section header label) | 8 | 152 | 57 | 12 | (14, 285, 100, 23) |
| Volume label (label) | 8 | 167 | 216 | 8 | (14, 313, 378, 15) |
| Volume label (edit) | 8 | 176 | 216 | 12 | (14, 330, 378, 23) |
| File system (label) | 8 | 189 | 96 | 8 | (14, 354, 168, 15) |
| File system (combo) | 8 | 198 | 96 | 30 | (14, 371, 168, 56) |
| Cluster size (label) | 128 | 189 | 96 | 8 | (224, 354, 168, 15) |
| Cluster size (combo) | 128 | 198 | 96 | 30 | (224, 371, 168, 56) |
| Show advanced format options (checkbox, hidden) | 8 | 211 | 216 | 10 | (14, 396, 378, 19) |
| Quick format (checkbox) | 8 | 221 | 216 | 10 | (14, 414, 378, 19) |
| Create extended label and icon files (checkbox) | 8 | 231 | 216 | 10 | (14, 433, 378, 19) |
| Check device for bad blocks (checkbox) | 8 | 241 | 112 | 10 | (14, 452, 196, 19) |
| Bad blocks passes (combo) | 128 | 241 | 96 | 10 | (224, 452, 168, 19) |
| Status (label) | 8 | 254 | 23 | 9 | (14, 476, 40, 17) |
| Progress bar | 8 | 273 | 216 | 9 | (14, 512, 378, 17) |
| About "Multi Toolbar" (hidden button) | 8 | 294 | 74 | 10 | (14, 551, 130, 19) |
| Test "T" (hidden button) | 90 | 294 | 12 | 10 | (158, 551, 21, 19) |
| START (default button) | 124 | 294 | 45 | 10 | (217, 551, 79, 19) |
| CLOSE (button) | 178 | 294 | 45 | 10 | (312, 551, 79, 19) |

নোট: Combo-র h=30 DLU হলো dropdown খোলা অবস্থার উচ্চতা; বন্ধ অবস্থায় দেখা যায় ~10 DLU (19px)।
Edit-এর h=12 DLU (23px)। Progress bar h=9 DLU (17px)। Button h=10 DLU (19px)।

### 1.2 Gap / Spacing / Alignment (DLU থেকে বের করা)

- **বাম margin:** 8 DLU (14px) — সব control x=8 থেকে শুরু।
- **ডান margin:** 8 DLU (14px) — full-width control শেষ x=224 (8+216), dialog 232।
- **Label → field gap:** 1 DLU (~2px) — label h=8, শেষের 1 DLU পরেই field
  (যেমন Device label y=21+8=29, combo y=30)।
- **Field → পরের label gap:** 3 DLU (~6px) — যেমন Device combo শেষ y=40,
  Boot label y=43; Boot combo শেষ 62, Image label 65; Image combo শেষ ~84,
  Partition label 87; Partition combo শেষ 106, advanced checkbox 109।
- **Section header → প্রথম label gap:** 3 DLU — Format Options header শেষ 164,
  Volume label 167; Drive Properties header শেষ 18, Device label 21।
- **Checkbox pitch:** 10 DLU (19px) — 109, 119, 129, 139, 211, 221, 231, 241।
- **Half-width column:** বাম কলাম x=8 w=96, ডান কলাম x=128 w=96;
  মাঝের gap = 128 − (8+96) = **24 DLU (42px)**। এই gap-ই `sw`
  (separator width) হিসেবে runtime-এ মাপা হয়।
- **Label কলাম:** Partition/Target label y=87, field y=96 — একই row-তে দুটো label
  একই y, দুটো combo একই y (alignment)।
- **Status → progress gap:** 10 DLU (19px) — Status label শেষ 263, progress 273।
- **Progress → button gap:** 12 DLU (23px) — progress শেষ 282, button 294।
- **START ↔ CLOSE gap:** 9 DLU (16px) — START শেষ 169, CLOSE 178।
- **Button row ডান margin:** 9 DLU (16px) — CLOSE শেষ 223, dialog 232।
- **Section header:** 12 DLU উঁচু (23px), ছোট বড় হাতের section নাম।
- **SELECT button:** Boot combo-র ডানে, x=180 w=45 — combo (8+148=156) থেকে gap 24 DLU?
  না: combo শেষ 156, SELECT শুরু 180 → gap 24 DLU (42px)। Hash "#" button (162, w=10)
  এই gap-এর ভেতরে লুকানো থাকে।

### 1.3 Runtime Layout (শুধু .rc নয় — code যা করে)

- **`GetBasicControlsWidth` (`ui.c:115`):** base unit `MapDialogRect({0,0,4,8})` থেকে;
  checkbox ভেতরের spacing 12 DLU (Win10+ 10), dropdown 15 DLU (Win10+ 13);
  `cbw = spacing × sz.cx / 4`, `ddw = spacing × sz.cx / 4`;
  `mw` (বাম margin) = Partition combo-র left; `sw` = Target.left − Partition.right;
  `bh` (button height) = Save button-এর উচ্চতা; `ssw` = Save.left − Device.right;
  `sbw` (ছোট button width) = toolbar `TB_GETIDEALSIZE` থেকে।
- **`ResizeDialogs` (`ui.c:255`):** dialog border `dbw` মাপে; `fw` (full width) =
  সবচেয়ে লম্বা checkbox text / image option text / boot selection text + `ddw`,
  কমপক্ষে `2×hw + sw`; `bw` (button width) = max(`(fw−2×ssw−sw)/4`,
  `(bsw+sbw−sw)/3`, `hw/2 − ssw`); `hw = max(hw, 2×bw + ssw)`;
  `fw = max(fw, 2×hw + sw)`; `bsw = max(bsw, fw − bw − 2×ssw − sbw)`।
  অর্থাৎ **dialog-এর width text-এর উপর নির্ভর করে runtime-এ বদলায়** —
  .rc-র 232 DLU শুধু শুরু।
- **`PositionMainControls` (`ui.c:311`):** dialog width সেট করে
  `fw + 2×mw + dbw`; Label / Persistence-size / Progress-এর উচ্চতা dropdown-এর
  উচ্চতা (`ddh`)-তে মেলায়; toolbar, device list (`fw − ssw − sbw`), boot combo,
  persistence slider/size/units, target help "?"-এর position ঠিক করে।
- **`AdjustForLowDPI` (`ui.c:520`, `rufus.c:2238`-এ WM_INITDIALOG থেকে call):**
  `fScale >= 1.3` হলে কিছু করে না। তার নিচে প্রতিটা row-group-কে নিচে সরায় —
  `ddy = 4` (px, cumulative: প্রতি group-এ dy += 4, Quick format-এর পর +1)।
  `section_vpos[1] += 9×ddy`, `section_vpos[2] += 16×ddy + 1`,
  advanced section height += 3×ddy (+1 format-এ)। শেষে `ResizeDialogs(dy + 2×ddy)`।
  `adjust_dpi_ids` table (`ui_data.h:183`) — 17টা row-group, প্রতিটায় 5টা পর্যন্ত
  control ID (Device row, Boot row, Image row, Partition/Target row, advanced
  toolbar, List USB HDD, Old BIOS fixes, UEFI validation, Format header,
  Label row, File/Cluster row, advanced format toolbar, Quick format,
  Extended label, Bad blocks row, Status, Progress)।
- **Advanced section toggle (`ToggleAdvancedDeviceOptions` / `ToggleAdvancedFormatOptions`,
  `ui.c:595`):** `shift = advanced section height` (runtime-এ মাপা:
  toolbar top থেকে section-এর শেষ control-এর bottom পর্যন্ত);
  নিচের section-গুলো `section_vpos` অনুযায়ী shift করে (`MoveCtrlY`),
  toggle-এর control-গুলো Show/Hide করে, `ResizeDialogs(shift)` দিয়ে dialog-এর
  উচ্চতা বদলায়। Advanced বন্ধ থাকলে dialog ছোট, খুললে বড় — এটাই Rufus-এর
  expand/collapse।
- **`section_vpos[3]`:** তিনটা section-এর vertical position
  (`rc.top + 2×sz.cy/3` থেকে হিসাব) — section header-গুলোর baseline।
- **Log dialog docking (`rufus.c:2425-2455`):** Log window main dialog-এর ডানে
  বসে (`Point.x = DialogRect.right + offset`), না আঁটলে main dialog-কে বামে সরায়;
  Windows 10-এর invisible border-এর জন্য `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)`
  দিয়ে offset ঠিক করে। `log_displayed` toggle-এ focus Start button-এ ফেরে।
- **Owner-draw button tweak (`rufus.c:2916-2919`):** `fScale`-এর উপর নির্ভর করে
  button text-এর top/left 1–1.5px × fScale সরানো হয়।
- **Icon DPI (`stdlg.c:2110`):** 16px icon `GetSystemMetrics(SM_CXSMICON)` থেকে,
  32px icon `32.0 × fScale`, 20/24/28/32/40/48/54/64 bucket-এ round করা হয়।

## 2. বাকি ৯টা Dialog — প্রতিটার Size + Control Rect (DLU)

সব dialog-এর font একই: Segoe UI Symbol 9pt। px @100% = DLU × 7/4 (X), × 15/8 (Y)।

### 2.1 IDD_ABOUTBOX — About (319 × 237 DLU → 558 × 444 px)

| Control | x | y | w | h |
|---|---|---|---|---|
| Icon (IDI_ICON) | 11 | 8 | 20 | 20 |
| About blurb (RichEdit) | 45 | 7 | 268 | 107 |
| Copyrights (RichEdit, scroll) | 46 | 115 | 267 | 91 |
| License (button) | 46 | 216 | 50 | 12 |
| OK (default button) | 253 | 216 | 50 | 12 |

Margin: বাম 11 (icon) / 45–46 (text), নিচে 9 DLU (216+12=228, dialog 237)।
OK ডানে: 253+50=303, dialog 319 → ডান margin 16 DLU (28px)।

### 2.2 IDD_HASH — Checksums (301 × 110 DLU → 527 × 206 px)

| Control | x | y | w | h |
|---|---|---|---|---|
| MD5: (label) | 9 | 10 | 18 | 8 |
| MD5 (edit, readonly) | 40 | 9 | 197 | 12 |
| SHA1: (label) | 9 | 26 | 20 | 8 |
| SHA1 (edit) | 40 | 25 | 197 | 12 |
| SHA256: (label) | 9 | 42 | 27 | 8 |
| SHA256 (edit, multiline) | 40 | 41 | 197 | 22 |
| SHA512: (label) | 9 | 69 | 27 | 8 |
| SHA512 (edit, multiline) | 40 | 67 | 197 | 35 |
| OK (default button) | 243 | 86 | 50 | 12 |

Row pitch 16 DLU (label y: 10, 26, 42; SHA512 label 69 — SHA256 edit লম্বা বলে gap বেশি)।
Label কলাম x=9, field x=40 (gap 31 DLU-র মধ্যে label width 18–27)।
OK ডানে: 243+50=293, dialog 301 → ডান margin 8 DLU। নিচে: 86+12=98, dialog 110 → 12 DLU।

### 2.3 IDD_LICENSE — License (335 × 213 DLU → 586 × 399 px)

| Control | x | y | w | h |
|---|---|---|---|---|
| License text (edit, multiline, scroll) | 7 | 7 | 321 | 176 |
| Close (default button) | 278 | 192 | 50 | 12 |

Margin: 7 DLU চারদিকে (উপরে/বাম 7, ডান 335−328=7, নিচে 213−204=9)।

### 2.4 IDD_LOG — Log (366 × 326 DLU → 641 × 611 px)

| Control | x | y | w | h |
|---|---|---|---|---|
| Log edit (multiline, scroll, no border) | 0 | 0 | 366 | 296 |
| Clear (button) | 192 | 305 | 50 | 12 |
| Save (button) | 249 | 305 | 50 | 12 |
| Close (default button) | 306 | 305 | 50 | 12 |

Edit পুরো dialog জুড়ে (0,0,366,296), button row নিচে y=305।
Button gap: 249−(192+50)=7 DLU; 306−(249+50)=7 DLU। ডান margin: 366−356=10 DLU।
নিচে: 305+12=317, dialog 326 → 9 DLU।

### 2.5 IDD_NOTIFICATION — Warning/Confirm (263 × 73 DLU → 460 × 137 px)

| Control | x | y | w | h |
|---|---|---|---|---|
| Line (full-width, top) | 0 | 0 | 263 | 35 |
| Static (full-width) | 0 | 0 | 263 | 34 |
| Icon (warning) | 6 | 6 | 20 | 20 |
| Message text | 35 | 6 | 219 | 20 |
| "Do not show this message again" (checkbox) | 8 | 39 | 248 | 10 |
| More information (button, hidden) | 8 | 53 | 76 | 14 |
| Abort (button, hidden) | 91 | 53 | 50 | 14 |
| Yes (button, hidden) | 148 | 53 | 50 | 14 |
| No (default button) | 205 | 53 | 50 | 14 |

Button height 14 DLU (26px) — main dialog-এর 10 DLU থেকে বড়।
Button row y=53, শেষ 67, dialog 73 → নিচে 6 DLU।
Icon 20×20, x=6 y=6; text x=35 (icon শেষ 26 → gap 9 DLU)।
Button gap: 148−(91+50)=7, 205−(148+50)=7 DLU। ডান margin: 263−255=8 DLU।
এই dialog-ই Rufus-এর WARNING dialog (KalaBoot Step 8-এর মডেল)।

### 2.6 IDD_SELECTION — Choice dialog (312 × 71 DLU → 546 × 133 px, বাড়ে)

| Control | x | y | w | h |
|---|---|---|---|---|
| Line / Static (full-width) | 0 | 0 | 312 | 47 / 46 |
| Icon | 6 | 6 | 20 | 20 |
| Message text | 35 | 5 | 269 | 8 |
| Choice 1..16 (radio, প্রতিটা 13 DLU pitch) | 35 | 18, 31, 44, 57, … | 269 | 10 |
| Username edit (hidden) / Edition combo (hidden) | 197 | 57 | 0 | 9 |
| OK (default button) | 196 | 53 | 50 | 12 |
| Cancel (button) | 254 | 53 | 50 | 12 |

Dialog-এর উচ্চতা choice-এর সংখ্যা অনুযায়ী runtime-এ বাড়ে (প্রতি choice +13 DLU)।
OK/Cancel gap: 254−(196+50)=8 DLU। ডান margin: 312−304=8 DLU।

### 2.7 IDD_LIST — List dialog (312 × 59 DLU → 546 × 111 px, বাড়ে)

| Control | x | y | w | h |
|---|---|---|---|---|
| Line / Static (full-width) | 0 | 0 | 312 | 32 / 31 |
| Icon | 6 | 6 | 20 | 20 |
| Message text | 35 | 5 | 269 | 8 |
| List item 1..16 (প্রতিটা 11 DLU pitch) | 35 | 17, 28, 39, 50, … | 269 | 10 |
| OK (button) | 254 | 40 | 50 | 12 |

Item pitch 11 DLU (প্রথম item y=17, তারপর 28, 39…)। Dialog উচ্চতা item-এর
সংখ্যা অনুযায়ী বাড়ে। OK ডানে: 254+50=304, dialog 312 → ডান margin 8 DLU।

### 2.8 IDD_UPDATE_POLICY — Update policy (287 × 198 DLU → 502 × 371 px)

**এই dialog-ই KalaBoot-এর screenshot-এর "Check for updates" dialog-এর original।**

| Control | x | y | w | h |
|---|---|---|---|---|
| Icon (IDI_ICON) | 11 | 8 | 20 | 20 |
| Policy text (RichEdit, scroll) | 45 | 8 | 236 | 132 |
| Settings (groupbox) | 45 | 145 | 165 | 46 |
| Check for updates (label) | 51 | 158 | 80 | 10 |
| Update frequency (combo) | 133 | 158 | 66 | 12 |
| Include beta versions (label) | 51 | 173 | 80 | 10 |
| Include betas (combo) | 133 | 173 | 66 | 30 |
| (Check now groupbox) | 210 | 145 | 71 | 46 |
| Check Now (button) | 221 | 158 | 50 | 11 |
| Close (default button) | 221 | 173 | 50 | 11 |

**KalaBoot-এর screenshot-এর bug-এর কারণ:** Rufus-এ label **80 DLU (140px)** চওড়া
("Check for updates" পুরো লেখা আঁটে), combo x=133। KalaBoot-এর dialog-এ label
সরু ছিল বলে "Check for"-এ কাটা গেছে। আর Rufus-এ উপরে **policy RichEdit
(45,8,236,132)** + দুটো **groupbox** (Settings 45,145,165,46; Check-now
210,145,71,46) আছে — KalaBoot-এর dialog-এ সেগুলো নেই বলে সাদা ফাঁকা দেখাচ্ছে।
Label → combo gap: 133−(51+80)=2 DLU। দুই row-র pitch: 158→173 = 15 DLU।
Groupbox ভেতরে label/combo: groupbox y=145, control y=158 → ভেতরের top padding 13 DLU।
Check Now/Close button 50×11 DLU, gap 4 DLU (158+11=169 → 173)।
Dialog margin: নিচে 198−191=7 DLU; ডানে 287−281=6 DLU।

### 2.9 IDD_NEW_VERSION — New version (384 × 268 DLU → 672 × 503 px)

| Control | x | y | w | h |
|---|---|---|---|---|
| Your version (label) | 10 | 8 | 366 | 8 |
| Latest version (label) | 10 | 19 | 366 | 8 |
| "A newer version is available…" (label) | 10 | 32 | 366 | 8 |
| Website link (centered text) | 10 | 49 | 366 | 9 |
| Release Notes (groupbox) | 8 | 63 | 367 | 111 |
| Release notes (RichEdit) | 15 | 77 | 352 | 88 |
| Download (groupbox) | 8 | 177 | 367 | 58 |
| Download URL (edit) | 15 | 191 | 351 | 11 |
| Download progress | 15 | 212 | 270 | 11 |
| Download (default button) | 293 | 212 | 74 | 11 |
| Close (button) | 167 | 245 | 50 | 12 |

Label pitch: 8→19→32 (11, 13 DLU)। Groupbox padding: ভেতরের control groupbox
থেকে 7 DLU ভেতরে (15−8), উপরে 14 DLU (77−63)। Progress → Download button gap:
293−(15+270)=8 DLU। নিচে: 245+12=257, dialog 268 → 11 DLU।

## 3. Screenshot Measurement (ব্যবহারকারীর Rufus screenshot)

- `image-69bbb0aa.png` (950×1234): Device combo bbox ≈ x28–923, y169–209 px;
  START bbox ≈ x514–707, y1104–1145 px (visual grounding, ±5%)।
- DLU অনুপাত: combo 196 DLU → 896px (4.57 px/DLU), START 45 DLU → 193px (4.29 px/DLU);
  উচ্চতা: 10 DLU → ~40px (4.0 px/DLU)।
- 100% DPI-তে 1.75 px/DLU (X) / 1.875 px/DLU (Y) হওয়ার কথা — ছবি ~2.3× scale-এ,
  অর্থাৎ display ~225–250% DPI বা capture upscale। **DLU-ই সত্য; screenshot px আনুমানিক।**

## 4. KalaBoot-এর জন্য সারাংশ (Layout agent-এর কাজ)

1. Main window client size **406 × 611 px @100%** (232×326 DLU) — 580 বা 700 নয়।
   Outer window ≈ 422 × 650 px @100% (frame + title bar সহ), × fScale।
2. বাম/ডান margin 14px, label→field gap 2px, field→label gap 6px,
   checkbox pitch 19px, half-column gap 42px, button h 19px, progress h 17px,
   START/CLOSE 79×19px, gap 16px।
3. Update Policy dialog Rufus-এর মতো করে বানাতে হবে — label 140px চওড়া,
   policy RichEdit + 2টা groupbox সহ (2.8 দেখো)।
4. Runtime: dialog width text অনুযায়ী বদলায় (`ResizeDialogs`), low DPI-তে
   row shift (`AdjustForLowDPI`), advanced section expand/collapse-এ dialog
   উচ্চতা বদলায় — এগুলো KalaBoot-এর `layout_dynamic()`-এ port করতে হবে।
5. Logo: header-এ কাকের ছবি — approved image (`kalaboot-final-ui-approved.webp`)
   অনুযায়ী ছোট, title-এর বামে, blob নয় (নিচের section 5 দেখো)।

## 5. Logo — Approved Design অনুযায়ী

- Approved image-এ crow logo: header-এর বামে, সাদা কাকের silhouette,
  "KalaBoot" title-এর উচ্চতার প্রায় সমান (~40–46px @100% DPI),
  title থেকে ~12–16px gap।
- KalaBoot-এর আসল Windows screenshot-এ logo অনেক বড় (~100×60px) সাদা blob
  দেখাচ্ছে — `draw_crow` (app.rs) আর Figma header-এর crow দুটোই এই size-এ
  ঠিক করতে হবে: ছোট, পরিষ্কার কাকের আকৃতি, title-এর সঙ্গে vertically centered।

## 6. আসল Screenshot থেকে মাপা (2026-12-24, Rufus 4.16.2445 Portable, dark mode)

ব্যবহারকারীর নিজের PC-র screenshot (`image-962f2c3c.png`, 475×546 px, window পুরো image জুড়ে)।
Visual grounding দিয়ে মাপা (±5%)। অবস্থা: কোনো device নেই ("0 devices found"),
advanced section বন্ধ (List USB HDD / Quick format ইত্যাদি checkbox দেখা যাচ্ছে না)।

### 6.1 মাপা Rect (capture px; window 475×546)

| Control | x | y | w | h |
|---|---|---|---|---|
| Window (outer) | 0 | 0 | 475 | 546 |
| Device combo | 14 | 94 | 445 | 22 |
| Boot selection combo | 15 | 140 | 300 | 23 |
| SELECT button | 365 | 140 | 94 | 23 |
| Partition scheme combo | 14 | 159 | 202 | 24 |
| Target system combo | 257 | 159 | 202 | 24 |
| Volume label edit | 15 | 264 | 444 | 24 |
| File system combo | 15 | 309 | 201 | 25 |
| Cluster size combo | 257 | 309 | 201 | 25 |
| READY progress bar | 15 | 432 | 445 | 24 |
| START button (greyed) | 258 | 477 | 94 | 24 |
| CLOSE button | 365 | 476 | 94 | 25 |
| Status bar ("0 devices found") | 0 | 520 | 475 | 25 |

### 6.2 DLU হিসাবের সঙ্গে মিল

- **Horizontal ১০০% মিলেছে:** বাম margin 3.0% (DLU 3.4%), Device combo width 93.7%
  (DLU 93.1%), Boot combo 63.3% (63.8%), SELECT 19.8% (19.4%), half-column x 54.1%
  (55.2%), START x 54.4% (53.4%), CLOSE x 76.8% (76.7%) — সব ±1%-এর মধ্যে।
- **Capture scale ~1.17×:** window width 475 / 406 (100% client) = 1.17; control
  height 22–25px বনাম DLU 19–23px — ব্যবহারকারীর display ~125% scale-এ
  (image downscale-এর পরেও অনুপাত একই)।
- **Vertical ছোট:** window height 546, যেখানে full DLU height 611×1.17=715 হওয়ার
  কথা — কারণ advanced section বন্ধ থাকায় `ToggleAdvanced` dialog-কে ছোট করেছে
  (section-গুলো উপরে উঠে এসেছে)। এটাই runtime collapse behavior-এর প্রমাণ।
- **Status bar:** full-width, ~25px উঁচু, নিচে "0 devices found" — KalaBoot-এর
  screenshot-এর log-এও "disk refresh finished: 0 device(s)" এসেছিল, একই অবস্থা।
- **START greyed:** device/ISO না থাকলে START disabled — KalaBoot-এও একই নিয়ম।
