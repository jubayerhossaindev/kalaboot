# KalaBoot UI/UX Modern Redesign — Main Window (C2) রিপোর্ট

**এজেন্ট:** C2 (main window) · **তারিখ:** ২০২৬-১২-২৫ · **শুধু একটি ফাইল বদলানো হয়েছে:**
`crates/kalaboot-windows/src/app.rs` (+১৪৭২ / −৪৭৫ লাইন) — আর এই রিপোর্ট।
Commit/push করা হয়নি, Figma ফাইল ছোঁয়া হয়নি, অন্য কোনো ফাইল ছোঁয়া হয়নি।

**নিয়ম মেনে চলা হয়েছে:** Native Win32/GDI-ই আছে (নতুন কোনো framework নয়);
কোনো code মোছা হয়নি; নতুন কোনো `#[allow(dead_code)]` যোগ করা হয়নি;
Rufus-এর flow/layout same-to-same আছে — শুধু visual/layout/state-presentation বদলেছে,
behavior বদলায়নি (নিচের scope-out তালিকা দেখুন)।

---

## ১. সারাংশ — কী বদলালো

| বিষয় | আগে | পরে |
|---|---|---|
| উইন্ডো (বাইরের) উচ্চতা | ৭১৬ px (collapsed ৬৬৬) | **৭১৯ px (collapsed ৬৭১)** — ৭৬৮ px স্ক্রিনের work area (~৭২৮ px) এর ভেতরেই আছে |
| Section header | ২টি (Drive / Format), divider অদৃশ্য | **৩টি (Drive / Format / Status)**, divider দেখা যায় |
| Subtitle / label / verify উচ্চতা | ১৪ / ১৫ / ১৪ px (বাংলা কাটা) | **১৮ / ১৭ / ১৮ px** |
| Footer | hard-coded লম্বা লেখা (~৪৩৪ px, কাটা) | `footer_text` key (~৩৭৮ px-এ আঁটে) |
| Volume label | ১১ অক্ষরে truncate | **পুরো PVD label** (যেমন `CCCOMA_X64FRE_EN-US_DV9`, ২২ অক্ষর) |
| Idle READY bar | পুরো সবুজ ভরা | **খালি track** (Rufus-এর মতো) |
| Verify / লেখা শেষে bar | সবুজ ভরা থাকত না / অসংগত | **পুরো সবুজ**; ব্যর্থ হলে **পুরো লাল** |
| Device ছাড়া Partition/Target/FS/Cluster | ভরা + enabled | **খালি + disabled** (Rufus-এর মতো) |
| নিচের বোতাম | সবসময় CANCEL | idle-তে **CLOSE**, verify/write-এ **CANCEL** |
| `#` checksum বোতাম | ছিল না | **আছে** (boot row-তে, `#` → verify হলে `✓`) |
| Advanced toggle chevron | drive toggle উল্টো (show=`⌃`) | **বন্ধ=`⌄`, খোলা=`⌃`** |
| Bad-passes combo | "Bad blocks: 1 pass" | **"1 pass" / "2 passes" / "4 passes"** |
| START/CANCEL hover | কোনো hover ছিল না | **hover-এ focus-রঙের border** |
| DPI বদল (মনিটর বদল) | font/layout পুরনো DPI-তেই থাকত | **WM_DPICHANGED: font rebuild + full relayout** |
| High contrast | OS dark/light-ই মানত | **Windows high-contrast theme মানা হয়** |
| `update_ui()` | প্রতি সেকেন্ডে combo ভেঙে বানাত, volume-এ caret লাফাত | **শুধু বদলালে লেখে** (dropdown খোলা থাকে, caret ঠিক থাকে) |
| FIDO download progress | timer tick-এ মুছে READY হতো | **download চলাকালীন ধরে রাখা হয়** |
| Verify/write চলাকালীন | বাকি control enabled থাকত | **বাকি control greyed/disabled** |
| Status line | শুধু "N devices found • সময়" | **"Using image: <ফাইল> • সময়"** (ISO থাকলে) |
| Verify line | ইংরেজি hard-coded, PASS-এ ৬৪ অক্ষরের hash (কাটা) | **বাংলা/ইংরেজি localized, PASS-এ ছোট রূপ** (hash Log + Checksum dialog-এ আছে) |

---

## ২. Control-ভিত্তিক আগে/পরে

### ২.১ Header (crow / title / subtitle / version)
- **Title:** y=২ → **y=০** (rect ২৪ px অপরিবর্তিত)। Subtitle: y=২৬, h=১৪ → **y=২৪, h=১৮** — বাংলা subtitle-এর descender এখন আঁটে, তবু separator (y=৪৪) থেকে ২ px পরিষ্কার থাকে।
- Crow, title, version-এর অবস্থান/আকার অপরিবর্তিত। Header separator (y=৪৪) অপরিবর্তিত, তবে pen-এর রঙ এখন `theme.divider` token (আগে `theme.border`; দুটোর মান দুই mode-এই এক — `#6E6E73` / `#767676` — তাই চোখে কোনো বদল নেই, শুধু token-সঠিক)।
- **Figma:** title y ২→০, subtitle y ২৬→২৪, h ১৪→১৮। বাকি header same-to-same।

### ২.২ Section header — Drive Properties (y=৪৮)
- **আগে:** STATIC-টি `bg_brush` দিয়ে opaque paint হতো, তাই WM_PAINT-এর divider লাইন তার নিচে ঢাকা পড়ত — divider অদৃশ্য ছিল (P1-4)।
- **পরে:** `WM_CTLCOLORSTATIC`-এ তিনটি section header-এর জন্য `SetBkMode(TRANSPARENT)` + hollow brush ফেরত দেওয়া হয় — divider লাইন এখন header-এর পেছন দিয়ে দেখা যায়। লেখার রঙ `theme.text` → **`theme.label`** (C1 token; dark `#E3E3E8`, light `#27272A`)।
- Header row উচ্চতা ২০ → **১৮ px**। Divider লাইন এখন row-এর মাঝখানে (y+৯)।
- **Figma:** section header row ২০→১৮ px; label-এর রঙ label token; divider দৃশ্যমান (label-এর শেষ থেকে ৮ px পরে শুরু, ডান margin x=৩৯২ পর্যন্ত)।

### ২.৩ Device label + combo (label y=৭০, combo y=৮৭)
- Label: y=৭৩, h=১৫ → **y=৭০, h=১৭**। Combo: y=৯০ → **y=৮৭** (আকার ৩৭৮×১৪০ অপরিবর্তিত)।
- **নতুন behavior-নিরপেক্ষ নিয়ম:** verify/write/download চলাকালীন device combo **disabled** হয় (আগে enabled থাকত)। Device না থাকলে combo খালি থাকে, কিন্তু enabled থাকে (Rufus-এর মতো — ব্যবহারকারী দেখতে পায় কোনো device নেই)।
- **Figma:** label y ৭৩→৭০, h ১৫→১৭; combo y ৯০→৮৭।

### ২.৪ Boot label + combo + `#` + SELECT (label y=১১২, row y=১২৯)
- Label: y=১১৫, h=১৫ → **y=১১২, h=১৭**। Boot combo: y=১৩২ → **y=১২৯**, প্রস্থ ২৫৯ অপরিবর্তিত। SELECT: y=১৩২ → **y=১২৯** (x=৩১৫, ৭৯×১৯ অপরিবর্তিত)।
- **`#` বোতাম (নতুন, D-07):** x=২৮১, ২৬×১৯, `BS_PUSHBUTTON`, boot combo (শেষ x=২৭৩) আর SELECT (শুরু x=৩১৫)-এর মাঝখানে। লেখা `#`; ISO verified হলে `✓`। Click করলে: verified হলে Checksum dialog খোলে (info বোতামের মতোই); ISO আছে কিন্তু verify চলছে না হলে checksum শুরু করে; ISO না থাকলে বোতাম disabled। **ISO select করলেই auto-verify শুরু হওয়ার behavior বদলায়নি** — `#` শুধু manual trigger, Rufus-এর মতো।
- Tooltip: "Compute image checksums" / "ইমেজ চেকসাম হিসাব করুন" (`acc_checksum`)।
- **Figma:** boot row-এ `#` বোতাম যোগ (২৮১, ২৬×১৯, ১৯ px উচ্চতা, SELECT-এর মতো style); boot combo ২৫৯ px-ই থাকে; `#`-এর দুই পাশে gap ৮ px করে।

### ২.৫ Image option label + combo (label y=১৫৪, combo y=১৭১)
- Label: y=১৫৭, h=১৫ → **y=১৫৪, h=১৭**। Combo: y=১৭৪ → **y=১৭১**।
- **নতুন নিয়ম:** device না থাকলে combo **disabled** (Rufus-এর মতো; লেখা ধূসর হয়); device থাকলে enabled। Item-এর লেখা অপরিবর্তিত ("Standard installation" বনাম "Standard Windows installation" — D-15, state.rs-এর মালিকানায়, এখানে বদলায়নি)।
- **Figma:** label y ১৫৭→১৫৪, h ১৫→১৭; combo y ১৭৪→১৭১।

### ২.৬ Partition / Target label + combo (label y=১৯৬, combo y=২১৩)
- Label: y=১৯৯, h=১৫ → **y=১৯৬, h=১৭**। Combo: y=২১৬ → **y=২১৩** (১৬৮×১৪০, x=১৪ / ২২৪ অপরিবর্তিত)।
- **নতুন নিয়ম (D-04):** device না থাকলে দুটো combo-র **item খালি করে দেওয়া হয় + disabled**; device এলে item ফিরে আসে আর আগের selection restore হয়। Verify/write চলাকালীন disabled।
- **Figma:** label y ১৯৯→১৯৬, h ১৫→১৭; combo y ২১৬→২১৩। No-device অবস্থায় combo খালি + greyed।

### ২.৭ Advanced drive toggle + info line (toggle y=২৩৮, info y=২৫৯)
- Toggle: y=২৪১ → **y=২৩৮**। Info line: y=২৬২, h=১৫ → **y=২৫৯, h=১৭**।
- **Chevron ঠিক (D-12):** `adv_toggle_label()` helper — বন্ধ অবস্থায় সবসময় `⌄`, খোলা অবস্থায় সবসময় `⌃`। i18n-এ drive toggle-এর string উল্টো ছিল ("show"-এ `⌃`, "hide"-এ `⌄`; format toggle ঠিক ছিল) — paint site-এ normalize করা হয়েছে। i18n table-টা C4-এর মালিকানায়, সেখানেও ঠিক করা উচিত (নোট)।
- Tooltip যোগ: "Toggle advanced options" (`acc_adv_toggle`)।
- Verify/write চলাকালীন toggle disabled।
- **Figma:** toggle y ২৪১→২৩৮; info y ২৬২→২৫৯, h ১৫→১৭; chevron দিক: বন্ধ=`⌄`, খোলা=`⌃`।

### ২.৮ Section header — Format Options (y=২৭৮)
- y=২৭৯ → **y=২৭৮**, row ২০ → **১৮ px**; divider + transparent background Drive header-এর মতোই।
- **Figma:** y ২৭৯→২৭৮, row ২০→১৮ px।

### ২.৯ Volume label + edit (label y=৩০০, edit y=৩১৭)
- Label: y=৩০৪, h=১৫ → **y=৩০০, h=১৭**। Edit: y=৩২১ → **y=৩১৭** (৩৭৮×১৯ অপরিবর্তিত)।
- **Volume label truncate বাদ (D-01):** `WM_APP_ISO_ANALYSED`-এ `lbl.truncate(11)` সরানো হয়েছে — এখন পুরো PVD label দেখায় (`CCCOMA_X64FRE_EN-US_DV9`, ২২ অক্ষর)। শুধু alphanumeric/underscore filter + uppercase আগের মতোই আছে। FAT ১১-অক্ষরের সীমা (যদি থাকে) লেখার সময় core/write path-এর কাজ — UI Rufus-এর মতো পুরো label দেখায়।
- **Caret fix (V-01):** `update_ui()` এখন volume edit-এ তখনই লেখে যখন edit-এর লেখা সত্যিই বদলেছে (`set_text_if_changed`) — ব্যবহারকারী টাইপ করার সময় caret আর লাফায় না।
- Device না থাকলে / busy থাকলে edit disabled।
- **Figma:** label y ৩০৪→৩০০, h ১৫→১৭; edit y ৩২১→৩১৭; label field-এ পুরো PVD label দেখাতে হবে।

### ২.১০ File system / Cluster label + combo (label y=৩৪২, combo y=৩৫৯)
- Label: y=৩৫০, h=১৫ → **y=৩৪২, h=১৭**। Combo: y=৩৬৭ → **y=৩৫৯**।
- Partition/Target-এর মতোই: device না থাকলে **খালি + disabled**, device এলে item + selection ফিরে আসে।
- **Figma:** label y ৩৫০→৩৪২, h ১৫→১৭; combo y ৩৬৭→৩৫৯।

### ২.১১ Advanced format toggle (y=৩৮৪)
- y=৩৯২ → **y=৩৮৪**। Chevron normalize Drive toggle-এর মতোই (format toggle-এর i18n string আগে থেকেই ঠিক ছিল)।
- Tooltip যোগ: `acc_adv_toggle`। Busy থাকলে disabled।
- **Figma:** y ৩৯২→৩৮৪; chevron বন্ধ=`⌄`, খোলা=`⌃`।

### ২.১২ Quick format / Extended label / Bad blocks / Bad passes (y=৪০৯ / ৪২৮ / ৪৪৭)
- Quick: y=৪১৭ → **y=৪০৯**। Extended: y=৪৩৬ → **y=৪২৮**। Bad blocks + passes: y=৪৫৫ → **y=৪৪৭** (checkbox ১৯৬ px, passes combo x=২২৪, ১৬৮ px অপরিবর্তিত)।
- **Bad-blocks checkbox (P1-1):** app.rs-এ জায়গা বাড়ানো হয়নি — C4 বাংলা label ছোট করেছে ("খারাপ ব্লক পরীক্ষা করুন", ~১৫১ px, ১৯৬ px-এ আঁটে)। এখানে কোনো বদল লাগেনি।
- **Bad-passes লেখা (D-13):** item থেকে "Bad blocks: " / "খারাপ ব্লক: " prefix বাদ — এখন "1 pass" / "2 passes" / "4 passes" (বাংলায় "১ পাস" ইত্যাদি)।
- **Enable নিয়ম:** Quick/Extended idle-তে enabled থাকে (device না থাকলেও — Rufus-এর মতো); Bad-blocks device না থাকলে disabled; Bad-passes শুধু তখনই enabled যখন bad-blocks checked + device আছে + busy নয়। Busy থাকলে চারটেই disabled।
- **Figma:** checkbox row y ৪১৭/৪৩৬/৪৫৫ → ৪০৯/৪২৮/৪৪৭; bad-passes item-এর লেখা "1 pass" ধরনের; checkbox প্রস্থ অপরিবর্তিত।

### ২.১৩ Section header — Status (নতুন, y=৪৭২, D-06)
- **নতুন control:** `ID_SECTION_STATUS = 135`, STATIC, "Status" / "স্ট্যাটাস" (`section_status` key), (১৪, ৪৭২, ৩৭৮, ১৮), bold। Divider + transparent background অন্য দুই header-এর মতোই।
- এই header-এর জন্য উইন্ডো ৩ px বড় হয়েছে (৭১৬ → ৭১৯) — বাকিটা micro-cut দিয়ে মেকআপ করা হয়েছে (নিচে §৩ দেখুন)। উইন্ডোর উচ্চতা সব অবস্থায় একই থাকে (danger লুকানো/দেখানো ছাড়া)।
- **Figma:** নতুন "Status" section header যোগ (y=৪৭২, ১৮ px row, divider ডানদিকে)। Verify line + danger panel এই section-এর নিচে।

### ২.১৪ Verify line (y=৪৯২, h=১৮)
- y=৪৮০, h=১৪ → **y=৪৯২, h=১৮** (বাংলা ১৮ px line-height-এর জন্য)।
- **Localized (C4 `verify_line_for_state`):** আগে inline English match ছিল ("SHA-256: PASS ✓ <hash>" ইত্যাদি hard-coded) — এখন `state.rs`-এর localized ফাংশন। Verify চলাকালীন "Computing image checksums: X% • MB/s • ETA" (Rufus wording, বাংলা সহ)।
- **PASS ছোট রূপ (V-11, C2 সিদ্ধান্ত):** PASS লাইনে ৬৪ অক্ষরের পুরো hash দেখালে ৩৭৮ px-এ কাটা পড়ে — তাই লাইনে শুধু "SHA-256: PASS ✓" / "SHA-256: সফল ✓" দেখায়। পুরো hash Log-এ আর Checksum dialog-এ আগের মতোই আছে।
- রঙ এখন C1 token দিয়ে: `theme.verify_ok` / `theme.verify_err` (আগের manual dark/light tint branch সরানো হয়েছে — মান একই)।
- **Figma:** verify line y ৪৮০→৪৯২, h ১৪→১৮; PASS অবস্থায় লাইন "SHA-256: PASS ✓" (hash নয়)।

### ২.১৫ Danger panel (y=৫১২, h=৪৪)
- y=৪৯৬ → **y=৫১২**; উচ্চতা ৪৪ px অপরিবর্তিত।
- **Overflow fix (P1-3):** app.rs-এ উচ্চতা বাড়ানো হয়নি — C4 `danger_blocked` string দুই লাইনে ছোট করেছে (EN "BLOCKED — SYSTEM DISK / KalaBoot never writes here…" , BN "ব্লক করা হয়েছে — সিস্টেম ডিস্ক / লেখা বন্ধ।…") — ২ লাইন × ১৮ px = ৩৬ px < ৪৪ px। এখানে কোনো বদল লাগেনি।
- Danger দেখানো/লুকানোতে `layout_dynamic` এখন শুধু visibility বদলালেই চলে (আগের মতোই)।
- **Figma:** danger panel y ৪৯৬→৫১২, h ৪৪ অপরিবর্তিত; ভেতরের লেখা দুই লাইন (C4-এর ছোট করা string)।

### ২.১৬ Progress bar (y=৫৬০, ৩৭৮×১৭)
- y=৫৪৬ → **y=৫৬০**।
- **Paint এখন C1 `draw_modern_progress` দিয়ে** (আগে manual FillRect/Rectangle): rounded track, ১ px border, fill track-এর ভেতরে (left+১ থেকে)। Text-এর split এখন fill-এর আসল boundary-তে (আগে ১ px এদিক-ওদিক হতো)।
- **Idle READY খালি (D-05):** `progress_paint(Idle)` → fraction ০.০ — আগে fraction ১.০ ছিল (পুরো সবুজ — ভুল success সংকেত)।
- **রঙ/অবস্থা C1 `progress_paint` দিয়ে:** Ready→খালি; Verifying/Writing→live fraction; Verified/Done→পুরো সবুজ (D-19); VerifyFailed/Error/Cancelled→**পুরো লাল** (fill + border `KB_DANGER`)।
- Text-এর রঙ token দিয়ে: fill-এর ওপর সাদা (`KB_ON_GREEN` — সবুজে ৬.৩৯:১, লালেও ৫.৭৪:১), track-এর ওপর theme text।
- **Figma:** progress bar y ৫৪৬→৫৬০; idle `--pct:0%` (খালি); done `--pct:100%` সবুজ; error লাল fill + লাল border।

### ২.১৭ START / CANCEL (y=৫৮১, ৭৯×১৯)
- y=৫৭৪ → **y=৫৮১**। START x=২১৭, CANCEL x=৩১২ অপরিবর্তিত (তবে `layout_dynamic`-এ CANCEL এখন right-edge-anchored — ডান margin বাম margin-এর সমান থাকে সব DPI-তে)।
- **Paint এখন C1 `draw_modern_button` দিয়ে** (আগে manual FillRect/DrawText/DrawFocusRect): ছোট radius, ১ px border, hover-এ focus-রঙের border, focus-এ solid ring (ভেতরে)।
- **Pressed CANCEL-এর রঙ ঠিক (C1 token):** আগে pressed CANCEL `theme.border` দিয়ে আঁকা হতো — এখন `theme.cancel_pressed_bg` + `theme.cancel_pressed_text` (white mode-এ আগের ৪.১৬:১ fail ঠিক করে)।
- **Disabled START-এর রঙ আগের মতোই রাখা হয়েছে:** সাদা লেখা ধূসর fill-এ (৫.১০:১)। `draw_modern_button`-কে `disabled()` দিলে `theme.disabled_text` (#808080) ধূসর fill-এ বসত (~১.৩:১, পড়া যায় না) — তাই disabled START-কে hover/focus ছাড়া enabled-state-এ আঁকা হয়, মন্তব্যসহ।
- **Label state অনুযায়ী (V-06):** idle-তে **CLOSE** / "বন্ধ করুন", verify/write-এ **CANCEL** / "বাতিল করুন" — `AppState::close_cancel_key()`-ই source of truth। Label বদলালেই শুধু বোতাম invalidate হয়।
- **Hover (V-13):** নতুন hover subclass (`crate::subclass` দিয়ে — windows-crate `SetWindowSubclass` সরাসরি নয়; static import-ই ব্যবহারকারীর PC-তে "Entry Point Not Found / GetWindowSubclass" error দিয়েছিল)। `WM_MOUSEMOVE` → hover flag + `TrackMouseEvent(TME_LEAVE)`; `WM_MOUSELEAVE` → flag clear; প্রতিবার flip-এ invalidate।
- **Figma:** START/CANCEL y ৫৭৪→৫৮১; hover অবস্থায় border focus-রঙের; focus ring solid ২ px; pressed CANCEL-এর রঙ cancel-pressed token; disabled START ধূসর fill + সাদা লেখা (আগের মতো)।

### ২.১৮ Icon row (y=৬০২, ২৪ px)
- y=৫৯৭ → **y=৬০২**। ছয়টি বোতামের অবস্থান/আকার অপরিবর্তিত (theme ১৪, info ৪৬, settings ৭৮, refresh ১১০, save-log ১৪২, speed-test ১৮২, ৯২ px চওড়া)।
- **Tooltip যোগ:** SELECT-এ `acc_select`, speed-test-এ `acc_speed_test` (আগে শুধু ৫টি icon-এ tooltip ছিল)। Busy থাকলে ছয়টিই disabled।
- **Figma:** icon row y ৫৯৭→৬০২; SELECT + speed-test-এ tooltip যোগ।

### ২.১৯ Log (y=৬২৮, elastic ১৮ px)
- y=৬২৩ → **y=৬২৮**। এক লাইন Consolas, উচ্চতা elastic (work area ছোট হলে ১৪ px পর্যন্ত ছোট হয়) — আগের মতোই।
- Busy থাকলেও log readable থাকে (read-only — disable করা হয়নি)।
- **Figma:** log y ৬২৩→৬২৮।

### ২.২০ Status line (y=৬৪৮, ১৪ px)
- y=৬৪৩ → **y=৬৪৮**।
- **"Using image:" লাইন (D-10 আংশিক):** ISO বাছা থাকলে আর কোনো ফাইল copy না হলে status line-এ এখন `Using image: <ফাইল> • HH:MM:SS` / `ব্যবহৃত ইমেজ: <ফাইল> • …` দেখায় (C4 `status_using_image` key + `format_eta`)। লেখার সময় busy text, download চলাকালীন download text আগের মতোই জেতে।
- **Figma:** status line y ৬৪৩→৬৪৮; ISO বাছা থাকলে "Using image: …" রূপ।

### ২.২১ Footer (y=৬৬৪, ১৪ px)
- y=৬৫৯ → **y=৬৬৪**।
- **কাটা ঠিক (P1-2):** hard-coded লম্বা লেখা (`…Gate: WCAG 2.2, APCA supplementary`, ~৪৩৪ px) বাদ — এখন `t1(lang, "footer_text", VERSION)` (C4 key: `KalaBoot v%s • WCAG 2.2 AA • Gate: WCAG 2.2`, ~৩৭৮ px-এ আঁটে)।
- **Figma:** footer y ৬৫৯→৬৬৪; লেখা `KalaBoot v%s • WCAG 2.2 AA • Gate: WCAG 2.2`।

---

## ৩. Layout গণিত — ৩ px কোথা থেকে এলো

Status header (+২০ px) যোগ করেও উইন্ডো মাত্র ৩ px বেড়েছে (৭১৬ → ৭১৯) — বাকি ১৭ px micro-cut দিয়ে মেকআপ:

| কাটা | px |
|---|---|
| Section header ২০ → ১৮ px (×২টি) | −৪ |
| Drive/format section-এর ভেতরের gap কমানো (label ১৫→১৭ px করে field-এর সঙ্গে লাগানো) | −৮ |
| Danger slot ৫০ → ৪৮ px (panel ৪৪ + gap ৪) | −২ |
| Bottom margin ৪ → ২ px | −২ |
| Progress→START gap ১১ → ৪ px, START→icon ২৩→২ px ইত্যাদি | −১ |
| **মোট কাটা** | **−১৭** |
| Status header + gap | +২০ |
| **নিট** | **+৩** |

চূড়ান্ত Y-map (৯৬-DPI px): header ০/২৪/৪৪ · drive ৪৮ · device ৭০/৮৭ · boot ১১২/১২৯ · image ১৫৪/১৭১ · partition ১৯৬/২১৩ · adv-drive ২৩৮/২৫৯ · format ২৭৮ · volume ৩০০/৩১৭ · fs ৩৪২/৩৫৯ · adv-format ৩৮৪ · quick/extended/bad ৪০৯/৪২৮/৪৪৭ · **status ৪৭২** · verify ৪৯২ · danger ৫১২ · progress ৫৬০ · START ৫৮১ · icon ৬০২ · log ৬২৮ · status ৬৪৮ · footer ৬৬৪ · client ৬৮০ · **outer ৭১৯** (collapsed ৬৭১)। সব chain const assert দিয়ে আটকানো আছে (test দেখুন)।

---

## ৪. C1 API — কোনটা কোথায় ব্যবহার হলো

| C1 API | কোথায় | কীসের জন্য |
|---|---|---|
| `theme::progress_paint` + `ProgressState` | `update_ui()`, `apply_theme()`, `WM_APP_DOWNLOAD_PROGRESS` | bar-এর fraction/fill/border — Idle/Complete/Error mapping (`progress_state_for`) |
| `winutil::draw_modern_button` | `WM_DRAWITEM` (START/CANCEL) | modern button paint (radius, border, hover, focus ring) |
| `winutil::draw_modern_progress` | `progress_wndproc_inner` (WM_PAINT) | modern progress paint (track/fill/border) |
| `winutil::ControlVisualState` | `WM_DRAWITEM` | enabled/hover/pressed/focused state |
| `winutil::handle_dpi_changed` | নতুন `WM_DPICHANGED` arm | DPI scale + window rect (subclass-এর কাজ) |
| `winutil::current_dpi` | `layout_dynamic()` | right-edge anchor গণনায় |
| `darkmode_ext::high_contrast_theme` + `is_high_contrast` | `App::new()`, `apply_theme()` | high-contrast theme resolve |
| `darkmode_ext::set_kb_theme` | `register_theme()` helper — `WM_CREATE` (apply_dark_mode-এর পরে) ও `apply_theme()` থেকে | subclass-এর `WM_CTLCOLOR*` pass-through-এ সঠিক theme register (D-14-এর এক অর্ধেক) |
| `darkmode_ext::scaled_right_edge_for_dpi` | `layout_dynamic()` | CANCEL / SELECT / `#`-এর left x — right margin সব DPI-তে সমান (P2-7) |
| `theme::focus_ring_color` / `draw_focus_ring` | সরাসরি নয় — `draw_modern_button`-এর ভেতরে | focus ring (D-03/V-03) |
| `theme::modern_radius` / `scaled_pen_width` | সরাসরি নয় — `draw_modern_button`/`draw_modern_progress`-এর ভেতরে | radius/pen (P2-3/P2-13) |
| `winutil::draw_modern_check_box` | **ব্যবহার হয়নি** — এটা C3/dialogs-এর কাজ, main window-এ checkbox owner-draw নয় | — |

**C4 API (state.rs / i18n.rs — ব্যবহার করেছি, edit করিনি):**
`UiSnapshot`/`UiChanges` (dirty-checking), `progress_bar_view_lang`,
`verify_line_for_state`, `close_cancel_key()`, `Status::is_busy()`,
`format_eta`, keys: `section_status`, `status_using_image`, `close_button`,
`footer_text`, `verify_computing`, `verify_pass`, `acc_checksum`,
`acc_adv_toggle`, `acc_select`, `acc_speed_test`।

**C4-এর diff-এ একটা ফাঁক (C2-তে workaround):** `UiSnapshot::diff` idle status line-এর জন্য শুধু
device count + elapsed দেখে — ISO বদলালে `status_line` flag ওঠে না। কিন্তু "Using image:"
override ISO path-এর ওপর নির্ভর করে। তাই status line-টা প্রতি `update_ui()`-তেই গণনা করা হয়,
তবে লেখা হয় শুধু `set_text_if_changed` দিয়ে (তুলনা করে) — অর্থাৎ write এখনও change-only,
শুধু flag-এর ওপর নির্ভর করা হয়নি। এটা ইচ্ছাকৃত, রিপোর্টে লিখে রাখা হলো — C4-এর diff-এ
`iso_selected` যোগ করলে flag দিয়েও চলত।

---

## ৫. D-14 — "দ্বিতীয় খালি bar" যাচাই

- পরীক্ষা করা screenshot (`image-7dc8d3bc.png`, আসল Windows, exe `99534a5`): সবুজ progress bar-এর নিচে
  START/CANCEL row-এ (logical y≈৫৭৪–৫৯১) পুরো প্রস্থ জুড়ে একটানা `#202020` — START সবুজ/ধূসর বা
  CANCEL-এর face কোথাও নেই।
- Code যাচাই: progress bar control একটাই (একবারই `create_progress` ডাকা হয়) — **দ্বিতীয় progress bar নেই**।
- Dark-mode child dispatch যাচাই (`darkmode_ext.rs`): `subclass_button_control` শুধু checkbox/radio/
  groupbox-এ লাগে; BS_PUSHBUTTON-এ শুধু `set_window_theme_dark`; START/CANCEL `BS_OWNERDRAW`
  (type 0xB) — কোনো arm-এই পড়ে না, তাই তাদের WM_PAINT hijack হয় না, `WM_DRAWITEM` আসার কথা।
- সবচেয়ে সম্ভাব্য ব্যাখ্যা (Linux থেকে পুরোপুরি প্রমাণ করা যায়নি): `99534a5`-এ কোনো KB theme register
  করা ছিল না, তাই subclass `WM_CTLCOLOR*`-এ Rufus palette (`#202020`) ফেরত দিত — আর owner-draw
  বোতামের background erase সেই রঙে হয়েছে, তার ওপর `WM_DRAWITEM` paint আসেনি/ঢাকা পড়েছে।
- **এই কাজে যা করা হয়েছে (দুটো অর্ধেকই):** (১) `WM_CREATE`-এ `apply_dark_mode`-এর **পরে**
  `register_theme()` — exact resolved theme (high-contrast সহ) register হয়, ফলে subclass
  pass-through করে app.rs-এর handler-এ; `apply_theme()`-তেও একই; (২) START/CANCEL এখন
  `draw_modern_button` দিয়ে explicit fill-এ আঁকা হয়, আর `WM_CREATE`-এ দুটো বোতামকে
  `InvalidateRect` দিয়ে জোর করে `WM_DRAWITEM` পাঠানো হয়।
- **বন্ধ হয়নি:** নতুন exe-র আসল-Windows screenshot এখনও দরকার — START/CANCEL row-এ সবুজ START +
  CANCEL face দেখা গেলেই D-14 বন্ধ হবে। Linux/Wine থেকে এটা প্রমাণ করা যায় না।

---

## ৬. যাচাইয়ের ফল

নিজের build directory: `CARGO_TARGET_DIR=$HOME/workspace/kalaboot/target-audit-c2` (sccache shared)।

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | **পাস** (শুধু `app.rs` format করা হয়েছে — অন্য agent-দের ফাইল ছোঁয়া হয়নি) |
| Linux clippy (`--all-targets`) | **পাস, ০ warning** |
| Linux test (`cargo test -p kalaboot-windows --bin kalaboot`) | **১২৪ পাস, ০ fail** |
| Windows MSVC clippy (`--target x86_64-pc-windows-msvc --all-targets`) | **কম্পাইল সফল; `app.rs`-এ ০ error, ০ warning** |
| Windows test (GNU target build + Wine দিয়ে চালানো) | **১৩৮ পাস, ০ fail** — এর মধ্যে নতুন ৪টি app.rs test: `adv_toggle_label_forces_chevron_by_state`, `short_pass_label_strips_prefix`, `progress_state_for_maps_status`, `shrink_for_only_takes_from_the_log` |
| Layout const assert (compile-time) | **পাস** — পুরো Y-chain + WIN_H=৭১৯ + collapsed ৬৭১ আটকানো |
| `cargo clippy … -- -D warnings` (Windows) | **ফেল — তবে শুধু অন্য ফাইলের warning-এ** (নিচে দেখুন) |

**`-D warnings`-এ বাকি warning (আমার ফাইল নয়, আমি edit করতে পারব না):**
- `state.rs` (C4): `progress_bar_view`, `verify_line` এখন unused — **কারণ আমার এই কাজই C1 contract অনুযায়ী
  `_lang` সংস্করণ ব্যবহার করতে বলেছে**; English wrapper দুটো এখন কেউ ডাকে না। `UiChanges::none`/`any`-ও unused।
- `dialogs.rs` (C3): `ID_NEWVER_PROGRESS`, `NewVersion`/`Log` variant, `show_new_version`,
  `LogDialogResult`, `show_log` unused।
- `dialogs_ext.rs` (C3): `dlu_x_to_px`, `dlu_y_to_px` unused।
- পরিবেশগত: `rc.exe failed; application manifest NOT embedded` (আগে থেকেই ছিল, C1-ও লিখেছে) —
  এই VM-এ `link.exe` নেই বলে MSVC test binary link-ও হয় না; তাই Windows test GNU target-এ বানিয়ে
  Wine দিয়ে চালানো হয়েছে (উপরে)।

**যা যাচাই হয়নি (আসল Windows দরকার):** নতুন exe আসল PC-তে খুলে — footer পুরো দেখা যায় কিনা
(৭১৯ px, work area ~৭২৮ px), D-14-এর START row ঠিক হয়েছে কিনা, Status header/divider দেখা যায় কিনা,
বাংলা subtitle/label/verify-তে descender কাটা পড়ে কিনা, White mode-তে header/divider পড়া যায় কিনা,
collapse (danger লুকানো) ঠিকমতো কাজ করে কিনা, hover/disable অবস্থা চোখে কেমন লাগে।

---

## ৭. Scope-এর বাইরে রাখা জিনিস (করিনি, করতে হবে না এই task-এ)

- **ISO select করলেই auto-verify শুরু** — behavior, বদলানো হয়নি (Rufus `#` না চাপলে শুরু করে না; KalaBoot-এর auto-verify আগের মতোই আছে; `#` শুধু manual trigger যোগ করেছে)।
- **১৯ px START/CANCEL/SELECT** — Rufus-parity-র সঙ্গে skill-এর ইচ্ছাকৃত সংঘাত; উচ্চতা বদলানো হয়নি।
- **V-03 default button, V-04 dialog focus, V-07 New Version dialog, V-08 boot-type dropdown,
  V-09 warning "do not show again", V-14 log Clear, V-16 Copy SHA-256 feedback, V-17 FIDO arrow
  feedback, V-18 checksum dialog empty state** — এই task-এ নয়; বেশিরভাগ C3/dialog-এর কাজ।
- **V-12** progress-bar font প্রতি paint-এ তৈরি হয় — আগের মতোই আছে (scope-out)।
- **D-08** SELECT split button আগেই আছে (`dialogs_ext`); app.rs-এ কিছু লাগেনি।
- **D-10** Rufus-এর two-pane status bar করা হয়নি — KalaBoot-এ এক লাইনের status line + "Using image:" লেখা।
- **D-11** Test speed বোতাম আগের মতোই আছে।
- **D-15** "Standard installation" বনাম "Standard Windows installation" — state.rs-এর মালিকানায়, বদলায়নি।
- **D-16, D-20, D-26** update-policy dialog / SHA512 hint / About content — C3/dialog scope।
- **D-18** "No new version…" transient bar message — করা হয়নি।
- **D-21** Rufus-এর advanced-drive checkbox-গুলো KalaBoot-এ নেই — adv-drive section toggle + info line-ই থাকে।
- **D-23/D-24/D-25/D-28/D-29** device-combo save icon / language menu / log docking / চওড়া Rufus উইন্ডো /
  crow header — বদলায়নি; header/log inline approved KalaBoot design।
- **D-30** verify line-এ MB/s + ETA আগের মতোই আছে — এখন Status header-এর নিচে, Rufus wording-সহ।
- **FIDO download cancel:** download চলাকালীন নিচের বোতামে CLOSE-ই লেখা থাকে (`close_cancel_key()` download
  চেনে না) — CANCEL চাপলে উইন্ডো বন্ধ হয় (আগের behavior)। Download-এর আলাদা cancel wiring behavior
  বদল হতো, তাই করা হয়নি; রিপোর্টে লিখে রাখা হলো।
- **i18n drive-toggle chevron:** source string-এ এখনও উল্টো আছে — app.rs paint site-এ normalize করা
  হয়েছে, কিন্তু i18n table-টা C4-এর মালিকানায় সেখানেও ঠিক করা উচিত।

---

## ৮. Figma change spec — সংক্ষেপ (প্রতিটা বদল, এক জায়গায়)

উইন্ডো ৪২২×৭১৯ (collapsed ৪২২×৬৭১); সব Y §৩-এর map অনুযায়ী। Header: title y=০, subtitle y=২৪ h=১৮।
Section header row ১৮ px (×৩: Drive ৪৮ / Format ২৭৮ / **Status ৪৭২**), label token রঙ, divider দৃশ্যমান।
Field label h=১৭ (সবগুলো), verify h=১৮, danger h=৪৪ (y=৫১২), progress y=৫৬০ (idle খালি, done সবুজ,
error লাল), START/CANCEL y=৫৮১ (hover border focus-রঙ, focus solid ring, pressed CANCEL cancel-pressed
token, disabled START ধূসর + সাদা), icon row y=৬০২, log y=৬২৮, status y=৬৪৮ ("Using image:" রূপ),
footer y=৬৬৪ (`KalaBoot v%s • WCAG 2.2 AA • Gate: WCAG 2.2`)। নতুন: `#` বোতাম (২৮১, ২৬×১৯)।
Bad-passes: "1 pass" ধরনের লেখা। No-device: Partition/Target/FS/Cluster খালি + greyed।
Busy: START ছাড়া বাকি input greyed; নিচের বোতাম CANCEL।

---

## ৯. খোলা বিষয় (parent / অন্য agent-দের জন্য)

1. **state.rs dead-code (C4):** `progress_bar_view` + `verify_line` wrapper এখন unused (এই C2 wiring-এর
   সরাসরি ফল)। C4 সিদ্ধান্ত নিক — wrapper দুটো মুছবে, না অন্য কোথাও ব্যবহার করবে। `UiChanges::none`/`any`-ও তাই।
2. **dialogs.rs / dialogs_ext.rs dead-code (C3):** `show_log`, `show_new_version`, `LogDialogResult`,
   `ID_NEWVER_PROGRESS`, `dlu_x_to_px/y` — C3-এর wiring-এ ব্যবহার হবে, না মুছবে।
3. **আসল-Windows যাচাই (§৬ শেষাংশ):** নতুন exe ব্যবহারকারীর PC-তে চালিয়ে footer, D-14, Status header,
   বাংলা descender, White mode, collapse, hover — ছয়টা জিনিস screenshot-এ দেখা দরকার।
4. **i18n drive-toggle chevron:** C4-এর table-এ "show_adv_drive"/"hide_adv_drive"-এর chevron উল্টো আছে;
   app.rs normalize করে, তবে source-ও ঠিক করা উচিত।
5. **FIDO download-এর CANCEL:** download চলাকালীন বোতামে CLOSE লেখা থাকে; আলাদা download-cancel
   behavior চাইলে সেটা নতুন সিদ্ধান্ত (behavior বদল) — এই task-এর বাইরে।
