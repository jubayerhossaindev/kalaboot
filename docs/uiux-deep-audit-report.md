# KalaBoot UI/UX Deep Audit রিপোর্ট

**তারিখ:** ২০২৬-১২-২৫
**কমিট:** `99534a5` (audit-এর সময়ের tree)
**ভাষা:** বাংলা। Skill/টুলের নাম প্রয়োজনে ইংরেজিতে।

## ১. ভূমিকা — কেন এই audit, কীভাবে হয়েছে

ব্যবহারকারী ২০২৬-১২-২৫-এ বলেছেন: UI/UX smooth, crisp, sharp নয়; কোনো UI/UX rules/guidelines মানা হচ্ছে না; সব UI/UX skill দিয়ে গভীরে audit করতে হবে; UI/UX flow 100% same-to-same হতে হবে (আসল Rufus-এর video দেখে); তারপর প্রতিটা screen আলাদা করে, flow মেনে, modern UI/UX করতে হবে — পুরনো Win native style নয়, যদি সম্ভব হয়।

এই রিপোর্ট audit-এর অংশ (ধাপ ১ + ২)। Redesign-এর অংশ আলাদা রিপোর্টে: `docs/uiux-modern-redesign-report.md`।

**পদ্ধতি:** ৪ জন audit agent, প্রত্যেকে read-only (কোনো code বদলায়নি, Figma ছোঁয়নি):
- **Video analysis** — আসল Rufus 4.16.2445-এর ৩৪৯ সেকেন্ডের video-র ৭০টা frame (প্রতি ৫ সেকেন্ডে ১টা) দেখে পুরো flow document করা + KalaBoot-এর ২টা screenshot-এর সঙ্গে frame-by-frame তুলনা।
- **Layout / typography / crispness audit** — ১৫টা skill পড়ে `app.rs`, `winutil.rs`, `theme.rs`, `i18n.rs`, Figma source ও docs যাচাই।
- **Color / contrast / WCAG audit** — ১৭টার মধ্যে ১৫টা skill পড়ে, Python দিয়ে WCAG 2.2 ratio + APCA Lc + color-blindness simulation নিজে হিসাব করে (ডকের দাবিকৃত সংখ্যা অন্ধভাবে নেওয়া হয়নি)।
- **Interaction / flow / smoothness audit** — ৫টা skill পড়ে `state.rs`, `dialogs.rs`, `i18n.rs`, `app.rs`, ভিডিওর ফ্রেম ও Figma যাচাই।

**Skill-গুলো:** `~/workspace/kalaboot/.agents/skills/`-এ install করা ৫২টা skill-এর মধ্যে UI/UX-relevant সবগুলো পড়া হয়েছে (তালিকা §৫-এ)। Pending skill (image-to-ui, design-taste-frontend, core-web-vitals, figma, accessibility, tailwind-design-system) এই audit-এ install করা হয়নি — ওগুলো background timeline-এ আলাদা হবে (`docs/skills-pending-background.md`)।

**Severity:** P0 = চোখে পড়ে এমন ভাঙা/ভুল, অবিলম্বে ঠিক করা দরকার; P1 = গুরুতর, ব্যবহারকারী আটকায় বা নিয়মের স্পষ্ট লঙ্ঘন; P2 = ছোট ঘাটতি/অসঙ্গতি।

**সৎ সীমা (আগেই পড়ে নিন):**
- বাংলা প্রস্থের সংখ্যা **আনুমানিক (±২০%)** — Nirmala UI-র metric এই Linux VM-এ নেই; আসল Windows-এ `GetTextExtentPoint32W` দিয়ে মাপা হয়নি।
- আসল Windows-এ screenshot যাচাই বাকি (divider, বাংলা clipping, White mode, multi-monitor DPI, collapse)।
- ভিডিওতে কোনো USB লেখা হয়নি (পুরো ৩৪৯ সেকেন্ড "0 devices found") — লেখার flow (Warning/WUE/লেখা/verify-after-write/Done) এই ভিডিও দিয়ে যাচাই করা যায়নি; শুধু code থেকে যাচাই হয়েছে।

## ২. Video deep analysis — আসল Rufus-এর flow

**Video:** আসল Rufus 4.16.2445 (Portable), ব্যবহারকারীর PC-তে, ৩৪৯ সেকেন্ড, 1364×768, 30fps। Frame: `/tmp/kalaboot-video3/f_001.png` … `f_070.png`। Original: `~/workspace/user/media_library/video/48/48cd01c1b6f1ac66d3de59e528739c5115a7af831b07478742182055787e3b28.mp4`। বিস্তারিত timeline (frame নম্বর সহ) ও প্রতিটা screen-এর বিবরণ: `docs/uiux-video-analysis.md` (৩৩৪ লাইন)।

### ২.১ Brief-এর ৩টা ভুল ধরা পড়েছে (নিজে মেপে যাচাই করা)
1. **ISO-টা Win11 23H2 নয়, Win11 25H2** — `Win11_25H2_English_x64_v2.iso` (Boot combo, Checksums dialog-এর title, Log-এর "Detected: Windows 11 ISO (Build 26200.8037)" — সব জায়গায় 25H2)।
2. **ভিডিওতে কোনো USB লেখা হয়নি** — পুরো সময় "0 devices found", START কখনো enable হয়নি, Warning dialog / লেখা / verify-after-write / Done কিছুই আসেনি।
3. প্রথম ISO ছিল Win10 (`Win10_22H2_English_x64v1.iso`); checksum হয়েছে শুধু Win11 ISO-র (৩.২% → ৯৮.৩%, ~০.৭%/সেকেন্ড, MB/s বা ETA ছাড়া)।

### ২.২ Rufus-এর flow (সংক্ষেপে)
File Explorer থেকে rufus-4.16p.exe → প্রথমবার Update Policy dialog → About Rufus dialog → ISO select (Win10, তারপর Win11 v2) → "Computing image checksums: X%" (live %, bar ভরে, CLOSE → CANCEL, সব control greyed, status bar-এ elapsed timer) → checksum শেষে bar পুরো সবুজ READY, timer থেমে থাকে → Checksums dialog (MD5/SHA-1/SHA-256 ভ্যালু সহ) → Log window (ডানে docked, পুরো log) → Boot dropdown-এর ১০টা item (Non bootable, Win11 ISO, MS-DOS, FreeDOS, Syslinux 4.07/6.04, ReactOS, Grub 2.16, Grub4DOS, UEFI:NTFS) → ভাষার মেনু (৩০+ ভাষা)।

### ২.৩ KalaBoot-এর সঙ্গে পার্থক্য (D-01…D-30)
আগে জানা পার্থক্যগুলো যাচাই করে সত্য পাওয়া গেছে: "Status" header আছে; "Computing image checksums: X%"; volume label পুরো "CCCOMA_X64FRE_EN-US_DV9" (২২ অক্ষর — Win10 ও Win11 দুটো ISO-রই একই label); status bar-এ "Using image: …" + timer।

| ID | পার্থক্য | Severity |
|---|---|---|
| D-01 | Volume label ১১ অক্ষরে কাটা ("CCCOMA_X64F" বনাম পুরো "CCCOMA_X64FRE_EN-US_DV9") | P0 |
| D-02 | KalaBoot ISO সিলেক্ট করলেই অটো verify শুরু করে (Rufus `#` না চাপলে শুরু করে না) | P0 |
| D-03 | Checksum-এর লেখা আলাদা ("Verifying SHA-256... X%" বনাম "Computing image checksums: X%") | P0 |
| D-04 | Device ছাড়া KalaBoot-এ Partition/Target/FS/Cluster-এ ভ্যালু ভরা থাকে (Rufus-এ খালি+disabled) | P0 |
| D-05 | Idle READY bar KalaBoot-এ পুরো সবুজ (Rufus-এ খালি, শুধু checksum-এর পরে সবুজ) | P0 |
| D-06 | "Status" section header নেই | P1 |
| D-07 | `#` (hash) বোতাম নেই | P1 |
| D-08 | SELECT split-button নয় | P1 |
| D-09 | Idle-তে CANCEL (Rufus-এ CLOSE; CANCEL শুধু operation চললে) | P1 |
| D-10 | Status bar আলাদা (Rufus দুই pane + "Using image:" + timer) | P1 |
| D-11 | Toolbar icon ৫টা + "Test speed" বোতাম (Rufus-এ ৪টা icon, আর কিছু নেই) | P1 |
| D-12 | Advanced toggle-এর chevron উল্টো | P1 |
| D-13 | "Bad blocks: 1 pass" (Rufus-এ শুধু "1 pass") | P1 |
| D-14 | দ্বিতীয় খালি bar (KalaBoot-এ অতিরিক্ত) | P1 |
| D-15 | "Standard installation" বনাম "Standard Windows installation" | P1 |
| D-16 | Update-policy dialog প্রথমবার: Rufus-এ ডান groupbox খালি থাকে (Check Now/Close নেই) | P1 |
| D-17 | Section header-এর স্টাইল আলাদা (KalaBoot-এ পুরো চওড়া dark strip; Rufus-এ বোল্ড লেখা + ডানে পাতলা rule line) | P1 |
| D-18 | "No new version" আচরণ আলাদা | P1 |
| D-19 | Checksum-শেষে bar সবুজ + timer থেমে থাকা (আচরণের নিয়ম) | P1 |
| D-20 | SHA-512 hint নেই ("Use <Alt>-<H> to enable") | P2 |
| D-21 | Disabled checkbox greying (Rufus-এ device ছাড়া ২টা checkbox ধূসর) | P2 |
| D-22 | Tooltip-এর ঘাটতি (Rufus-এ SELECT/toggle/cluster-এ tooltip) | P2 |
| D-23 | Device combo-র Save icon (Rufus-এ floppy-disk icon বোতাম) | P2 |
| D-24 | ভাষার মেনু (Rufus-এ globe icon-এ ৩০+ ভাষা) | P2 |
| D-25 | Log docking (Rufus-এ ডানে docked আলাদা window; KalaBoot-এ inline pane — ইচ্ছাকৃত পার্থক্য) | P2 |
| D-26 | About dialog-এর credits/content পার্থক্য | P2 |
| D-27 | Operation চললে control disable (Rufus-এ সব dimmed; KalaBoot-এ হয় না) | P1 |
| D-28 | উইন্ডোর আকার (Rufus collapsed ≈৪৭৭×৫১৭, expanded ≈৪৭৭×৭১৭ আসল px) | P2 |
| D-29 | KalaBoot header (কাক + title + v1.0.0) — Rufus-এ নেই; approved design অনুযায়ী ইচ্ছাকৃত | — |
| D-30 | "SHA-256:" verify লাইনের ধরন আলাদা | P2 |

## ৩. Layout / typography / crispness audit

বিস্তারিত: `docs/uiux-audit-layout.md` (৪৩৭ লাইন)। Skill: ui-ux-pro-max, frontend-design, frontend-ui-engineering, impeccable, hallmark, design-system, design-tokens, design-token-audit, design-token, canvas-design, shadcn, web-design-guidelines, vercel-composition-patterns, emil-design-eng, apple-design।

**ফল: P0 ০টি, P1 ৬টি, P2 ১৬টি।**

### P1
| ID | Violation | প্রমাণ |
|---|---|---|
| P1-1 | বাংলা "Check device for bad blocks" checkbox কাটা — "ডিভাইসে খারাপ ব্লক পরীক্ষা করুন" ~৩১৫px দরকার, জায়গা ১৯৬px (`app.rs:2211`) — শেষের "পরীক্ষা করুন" দেখাই যাবে না | ইংরেজিতে কোনোমতে ধরে বলে ধরা পড়েনি |
| P1-2 | Footer-এর লেখা ডানদিকে কাটা — ৭০ অক্ষর ~৪০০–৪৩৫px, জায়গা ৩৭৮px (`app.rs:2406`) | footer সবসময় দৃশ্যমান |
| P1-3 | Danger panel overflow — লেখা আসলে ৩ লাইনে wrap হয় (comment বলে ২ লাইন), বাংলা ৩ লাইন ≈৫৪px বনাম panel ৪৪px — safety-critical লেখার শেষ লাইন কাটা যাবে | ভুল ডিস্কে লেখা আটকানোর সতর্কতা |
| P1-4 | Section divider দেখা যায় না — WM_PAINT-এ divider আঁকা হলেও STATIC-এর `bg_brush` background তার ওপরে paint হয়, line ঢেকে যায় | আসল screenshot-এ যাচাই দরকার — যদি দেখা যায়, finding বাতিল |
| P1-5 | বাংলা static-এর উচ্চতা কম — subtitle ১৪px / label ১৫px / verify ১৪px, অথচ Nirmala UI line-height ~১৮–২১px — নিচের মাত্রা (ু, ূ) কাটা যাওয়ার ঝুঁকি | বাংলা UI-তেই সমস্যা |
| P1-6 | `WM_DPICHANGED` নেই — multi-monitor-এ ভিন্ন DPI-তে window ভুল scale-এ থাকে (`winutil.rs`-এ TODO হিসেবে লেখাই আছে) | layout correctness ভাঙে |

### P2 (সংক্ষেপে)
Volume edit ১৯px বনাম Rufus ২৩px; START/CANCEL ১৯px < WCAG 2.2 §2.5.8-এর ২৪px (তবে Rufus-ও ১৯px ব্যবহার করে — parity জেতে, তাই P2); progress/START radius ০ বনাম Figma ~১.৫px; 💾 icon colour-emoji fallback-এর ঝুঁকি; "Test speed" hard-coded ইংরেজি; `NONCLIENT_H=39` মাপা constant; fractional DPI-তে rounding drift; token drift (label/divider/footer token `theme.rs`-এ নেই, `app.rs`-এ raw hex literal)।

### যা পাস করেছে
Crow logo Figma path-এর সঙ্গে point-for-point মিলেছে (অনুবাদ +12,+8 যাচাই করা); DPI scaling-এর ভিত্তি ঠিক; contrast token test-সহ বাঁধা; progress split-text; focus/keyboard; layout const-assert। Dialog (`dialogs.rs`) এই ধাপের scope-এ ছিল না।

### Rufus-parity বনাম skill-এর ইচ্ছাকৃত সংঘাত (§৫)
কিছু জায়গায় skill-এর নিয়ম আর Rufus-parity পরস্পরবিরোধী — সেখানে **brief জেতে, violation নয়** (যেমন body ১২px বনাম skill-এর ১৬px; ১৯px button বনাম ৪৪px touch target)। এগুলো audit-এ চিহ্নিত আছে, redesign-এ বদলানো হয়নি।

## ৪. Color / contrast / WCAG audit

বিস্তারিত: `docs/uiux-audit-color.md` (৪৭১ লাইন)। Skill: color-system-design, color-system, color-theory, color-contrast, color-accessibility-expert, contrast-master, apca-contrast, wcag-contrast, wcag-color-contrast, wcag-audit-perceivable-color-contrast, wcag-audit-perceivable-color-blindness, color-mode-and-theme, manage-color-contrast, status-colors-and-errors, taste-color (`brand-guidelines` Anthropic-এর ব্র্যান্ড skill আর `theme-factory` স্লাইড-থিম টুলকিট — প্রাসঙ্গিক নয় বলে apply করা হয়নি, রিপোর্টে লেখা আছে)। সব ratio Python দিয়ে নিজে হিসাব করা।

**ফল: P0 ১টি, P1 ৬টি, P2 ৫টি।**

### P0
| ID | Violation | প্রমাণ |
|---|---|---|
| V-01 | **Dark mode-এ দুই প্যালেটের সংঘাত** — `window_ctl_color_subclass` (`darkmode_ext.rs`) `WM_CTLCOLOR*` ধরে Rufus প্যালেট (`#202020`/`#383838`/`#E0E0E0`) ফেরত দেয়, `app.rs`/`dialogs.rs`-এর KB handler কখনো চলে না। ফলে default black theme-এ danger panel-এর লাল, Warning হেডারের হলুদ (`#FFC400`), verify tint (`#7ED491`/`#FF8A80`), muted hierarchy — সব হারিয়ে যায়; আর Rufus প্যালেটের নিজের fail-ও live হয় (edge `#646464` 2.75:1/1.98:1, disabled `#808080` on `#383838` 2.97:1)। অর্থাৎ `theme.rs`-এর contrast test-গুলো constant যাচাই করে, rendered dark mode যাচাই করে না | সবচেয়ে বড় ধরা |

### P1
| ID | Violation | প্রমাণ |
|---|---|---|
| V-02 | চাপা CANCEL, white mode — `#111111` on `#767676` = **4.16:1** (AA fail) | White mode |
| V-03 | Focus টোকেন (`KB_FOCUS`) আছে কিন্তু paint code পড়ে না (`Theme.focus` dead); আসল indicator system `DrawFocusRect`, contrast অযাচাইকৃত; টোকেন START-এর ওপর আঁকলেও ফেল করত (2.43:1/1.07:1) | Focus |
| V-04 | READY-তে পুরো সবুজ ভরা বার (Figma-তে খালি, 0%) — false success | D-05-এর সঙ্গে মিলে |
| V-05 | Error/blocked-এ লাল fill নেই (Figma-তে লাল 100%) | Progress state |
| V-06 | Tritanopia-তে সবুজ-লাল luminance পার্থক্য মাত্র 1.49:1; তবে অর্থ কোথাও শুধু রঙে নেই (লেখা/গ্লিফ আছে), তাই SC 1.4.1 লঙ্ঘন হয়নি — **লঙ্ঘন নয়, নোট** | Color-blindness |
| V-07 | White-mode fix code-এ যাচাই হলো (৭টা subclass gate + `set_light_mode_for_child` আছে) — কিন্তু আসল Windows-এ White-mode screenshot নেই, rendered প্রমাণ বাকি | যাচাই বাকি |

### P2
| ID | Violation |
|---|---|
| V-08 | Dialog bg তিন রকম (`#161617` ডক-only / `#0A0A0A` / `#202020`) |
| V-09 | Label/divider/footer টোকেন ডকে আছে, কোডে নেই (divider 1.57:1/1.41:1) |
| V-10 | ডকে ভুল সংখ্যা (disabled 5.74:1 লেখা, আসল 5.10:1) |
| V-11 | High-contrast টোকেন কলাম নেই |
| V-12 | Icon glyph/dropdown রঙ system-নির্ভর, যাচাই হয়নি |

### যা পাস করেছে
START সবুজ 6.39:1, verify tint fix (টোকেন-স্তরে), progress split-text (6.39:1/21:1), fill/track 3.29:1/6.39:1, border, muted (10:1+), নিষিদ্ধ সবুজ কোডে live নেই, APCA পর্যবেক্ষণ (verify ERR tint Lc −58.5, WCAG পাস হলেও APCA body-tier মিস — violation নয়, সম্পূরক নোট)।

## ৫. Interaction / flow / smoothness audit

বিস্তারিত: `docs/uiux-audit-interaction.md` (২০০ লাইন)। Skill: ui-ux-pro-max (+quick-reference/pro-rules), frontend-ui-engineering, webapp-testing, vercel-react-best-practices, brand-guidelines। **সতর্কতা:** vercel-react-best-practices (React-নির্দিষ্ট) ও brand-guidelines (Anthropic brand) KalaBoot-এ প্রযোজ্য নয় বলে ইচ্ছাকৃতভাবে apply করা হয়নি; webapp-testing (Playwright) native exe-এ প্রযোজ্য নয়।

**ফল: P0 ০টি, P1 ৭টি, P2 ১১টি।** Safety নিয়ম (system disk block, verify-ছাড়া START নয়, double-write guard) ঠিক আছে।

### P1
| ID | Violation | প্রমাণ |
|---|---|---|
| V-01 | `update_ui()` প্রতি ১ সেকেন্ডে ও প্রতি progress message-এ combo ভেঙে আবার বানায় (`CB_RESETCONTENT`) আর volume label-এ unconditional `SetWindowTextW` করে — dropdown ১ সেকেন্ডে বন্ধ হয়ে যায়, টাইপ করার সময় caret লাফায় | সবচেয়ে বড় smoothness bug |
| V-02 | FIDO download progress একইভাবে timer tick-এ মুছে গিয়ে "READY" হয় (verify bug-এর fix download-এ হয়নি) | Download flow |
| V-03 | কোথাও default button নেই (Enter অচল) | Keyboard |
| V-04 | Dialog খুললে focus ভেতরে যায় না | Keyboard |
| V-05 | Verify/write চলাকালীন বাকি control disable হয় না (Rufus-এ সব greyed হয়) | D-27-এর সঙ্গে মিলে |
| V-06 | CLOSE/CANCEL লেবেল কখনো বদলায় না (সবসময় "CANCEL") | D-09-এর সঙ্গে মিলে |
| V-07 | New Version dialog নেই, শুধু MessageBox | Dialog ঘাটতি |

### P2
| ID | Violation |
|---|---|
| V-08 | Boot combo-তে কোনো choice নেই (Rufus-এ ১০টি boot-type) |
| V-09 | Warning-এ "Do not show again" checkbox নেই |
| V-10 | Tooltip শুধু ৫ icon-এ (speed-test icon, advanced toggle, combo-তে নেই; CSM "?" button-ও নেই) |
| V-11 | PASS লাইনে পুরো ৬৪-অক্ষরের hash |
| V-12 | Progress bar প্রতি paint-এ font বানায় (`CreateFontW`/`DeleteObject` প্রতি paint) |
| V-13 | START/CANCEL-এ hover state নেই |
| V-14 | Log-এ Clear নেই |
| V-15 | "Using image:" status line নেই |
| V-16 | Copy SHA-256-এ feedback নেই |
| V-17 | FIDO তীরের feedback শুধু Log-এ |

### যা পাস করেছে
START-এর নিয়ম, verify live %/MB/s/ETA, focus rect, Tab order, modal Tab-trap + ESC, BootCheck ক্রম, admin warning একবার, progress bar-এর দুই রঙের লেখা।

### Win32-এ সম্ভব নয় (ভান না করে নোট করা)
Smooth animation, blur/rounded window, skeleton, toast, disabled control-এ tooltip।

## ৬. সারাংশ — সংখ্যায়

| Audit | P0 | P1 | P2 | মোট |
|---|---|---|---|---|
| Video পার্থক্য (D-01…D-30) | ৫ | ১৪ | ১০ | ৩০ (D-29 ইচ্ছাকৃত, গণনার বাইরে) |
| Layout | ০ | ৬ | ১৬ | ২২ |
| Color | ১ | ৬ | ৫ | ১২ |
| Interaction | ০ | ৭ | ১১ | ১৮ |

সবচেয়ে গুরুতর ৩টি: **color V-01 (P0, dark mode-এ theme token render হয় না)**, **video D-01 (volume label কাটা)**, **interaction V-01 (প্রতি সেকেন্ডে combo ভেঙে বানানো)**।

## ৭. খোলা যাচাই (আসল Windows-এ)
- Collapse (danger panel লুকানো) বাস্তবে কাজ করে কিনা — code পড়ে ঠিক মনে হয়, আসল Windows-এ যাচাই বাকি (আগের রিপোর্টেও অমীমাংসিত)।
- Section divider (layout P1-4) screenshot-এ দেখা যায় কিনা।
- বাংলা clipping (P1-1/1-2/1-3/1-5) বাংলা screenshot-এ।
- White mode rendered (color V-07) ও multi-monitor DPI (layout P1-6)।
- V-01/V-02/V-04 আসল Windows-এ চোখে দেখা যাচাই।

## ৮. Source file
- `docs/uiux-video-analysis.md` (ভিডিও timeline + D-01…D-30)
- `docs/uiux-audit-layout.md` (layout/typography/crispness)
- `docs/uiux-audit-color.md` (color/contrast/WCAG/APCA)
- `docs/uiux-audit-interaction.md` (interaction/flow/smoothness)
- Redesign: `docs/uiux-modern-redesign-report.md`
