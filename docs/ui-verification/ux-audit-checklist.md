# KalaBoot UX Audit Checklist — Figma P0 + D-01…D-30 যাচাই

**তারিখ/সময়:** ২০২৬-১২-২৫, ১৮:২৮ ঢাকা (১২:২৮ UTC)
**যাচাইকারী:** Wave 1 worker W6 — UX audit (শুধু audit, কোনো code edit নয়)
**Tree state (যাচাইয়ের মুহূর্তে):**
- HEAD commit: `449df7a` — "UI/UX deep audit + modern redesign (Rufus flow, native Win32)"
- Uncommitted পরিবর্তন: `crates/kalaboot-windows/src/app.rs` (M) — hang fix + W1 parallel-এ edit করছে; `.github/workflows/windows-gui-test.yml` (M)
- অর্থাৎ নিচের সব file:line এই মুহূর্তের tree-র; merge-এর পর W10 আবার যাচাই করবে।
- Checklist source: `docs/uiux-deep-audit-report.md` ও `docs/uiux-modern-redesign-report.md`

**চিহ্নের মানে:**
- ✅ = বর্তমান code-এ আছে, প্রমাণসহ যাচাই হয়েছে (code-level; real-Windows render আলাদা কথা)
- ❌ = নেই / ঠিক হয়নি / পার্থক্য রয়ে গেছে
- ⚠️ = আংশিক — কিছুটা হয়েছে, কিছুটা বাকি
- ❓ = যাচাই হয়নি — real Windows (আসল render / screenshot) লাগবে, অনুমান করে ✅ দেওয়া হয়নি
- ➖ = ইচ্ছাকৃত পার্থক্য (brief/design অনুযায়ী, fail নয়)

---

## ১. Figma P0 — মূল ৬টি item (আলাদা section)

| # | Item | ফল | প্রমাণ (file:line) | মন্তব্য |
|---|---|---|---|---|
| P0-1 | Device ছাড়া combo খালি+disabled | ✅ | `app.rs:2383-2391` (no-device-এ `CB_RESETCONTENT` দিয়ে item মোছা), `app.rs:2433-2437` (`set_enabled(..., has_device && !busy)` — Partition/Target/FS/Cluster) | Rufus-এর মতো আচরণ code-এ আছে। |
| P0-2 | Idle READY bar খালি (পুরো সবুজ নয়) | ✅ | `theme.rs:418-422` (`ProgressState::Idle` → fraction 0.0), `app.rs:696` (`Status::Ready => ProgressState::Idle`), `app.rs:540` comment | False-success আর নেই — code-level। আসল render দেখা বাকি। |
| P0-3 | Status section header | ✅ | `app.rs:3055-3057` (`section_status` control, `t(lang, "section_status")`), `app.rs:260` (`SECTION_STATUS_Y = 472`), `app.rs:2082` (place) | Header আছে; divider-সহ paint হয় (D-17 দেখো)। |
| P0-4 | START-disabled / idle-তে CLOSE | ✅ | `state.rs:653` (`start_enabled()` — verify fail / লেখা চললে / system disk-এ START বন্ধ), `state.rs:676-677` (`close_cancel_key()` — busy হলে "cancel", নইলে "close_button"), `app.rs:2464-2465`, `app.rs:3983`, `app.rs:2426` (`set_enabled(hd_start, snapshot.start_enabled && !busy)`) | Idle-তে CLOSE, verify/write-এ CANCEL — code-এ বাঁধা। |
| P0-5 | `#` (hash/checksum) বোতাম | ✅ | `app.rs:149` (`ID_HASH_BTN = 136`), `app.rs:2739` (boot row-তে তৈরি), `app.rs:2462` (ISO verify হলে "✓", নইলে "#"), `app.rs:4041` (click handler) | বোতাম আছে ও wired। |
| P0-6 | New Version / Log dialog | ✅ | `dialogs.rs:2215+` (`show_new_version`, Rufus 384×268 DLU → 672×503 px), `dialogs.rs:2395` (`LogDialogResult`), `app.rs:4708-4722` (NewerAvailable arm-এ `show_new_version` call), `app.rs:4081-4090` (💾 icon-এ `show_log`) | Dialog দুটোই আছে ও call site-এ wired। খোলা: Download চাপলে শুধু log হয় — live download wiring বাকি (redesign রিপোর্ট §১০.২)। |

**Figma P0 সারাংশ: ৬ ✅ / ০ ❌ / ০ ❓ (code-level)। আসল Windows-এ render যাচাই এখনো বাকি।**

---

## ২. Video পার্থক্য D-01…D-30 (একটা একটা করে)

### P0 পার্থক্য

| ID | পার্থক্য | ফল | প্রমাণ (file:line) | মন্তব্য |
|---|---|---|---|---|
| D-01 | Volume label ১১ অক্ষরে কাটা | ⚠️ | `app.rs:4517-4526` (পুরো PVD label নেওয়া হয়, "old 11-char truncate is gone" comment); `app.rs:4507-4511` (PVD volume id প্রথম, file-stem fallback) | Truncate আর নেই — কিন্তু label filter করে শুধু alphanumeric + `_` রাখা হয় (`app.rs:4520-4522`), তাই hyphen (`-`) হারিয়ে যায়: Rufus-এর "CCCOMA_X64FRE_EN-US_DV9" এখানে "CCCOMA_X64FRE_ENUS_DV9" হবে। পুরো দৈর্ঘ্য ✅, হুবহু label ❌। |
| D-02 | ISO সিলেক্ট করলেই auto-verify শুরু (Rufus-এ `#` না চাপলে নয়) | ❌ | `app.rs:4561` (`start_verify(hwnd, path)` — ISO select-এর পরেই), `app.rs:4041-4060` (comment-এই লেখা: "This does NOT remove the auto-verify on ISO…") | ইচ্ছাকৃতভাবে scope-এর বাইরে রাখা হয়েছে (redesign রিপোর্ট §৩) — behavior বদলায়নি। সিদ্ধান্ত লাগবে। |
| D-03 | Checksum-এর লেখা ("Verifying SHA-256..." বনাম Rufus "Computing image checksums: X%") | ✅ | `state.rs:111` (`verify_computing` key), `state.rs:139-142` ("Computing image checksums: 42.5% • 128 MB/s • ETA 00:00:23"), `i18n.rs` — `verify_computing` / `verify_computing_start` key আছে | Rufus wording live। |
| D-04 | Device ছাড়া Partition/Target/FS/Cluster-এ ভ্যালু ভরা | ✅ | `app.rs:2383-2391` (no-device else-branch: ৪ combo-র item মোছা), `app.rs:2433-2437` (disabled), `app.rs:2336-2355` (device এলে item ফিরিয়ে selection restore) | P0-1-এর সঙ্গে একই fix। |
| D-05 | Idle READY bar পুরো সবুজ | ✅ | `theme.rs:418-422`, `app.rs:696` (P0-2-এর প্রমাণ) | খালি bar code-এ বাঁধা। |

### P1 পার্থক্য

| ID | পার্থক্য | ফল | প্রমাণ (file:line) | মন্তব্য |
|---|---|---|---|---|
| D-06 | "Status" section header নেই | ✅ | `app.rs:3055-3057`, `app.rs:260`, `app.rs:2082` (P0-3-এর প্রমাণ) | আছে। |
| D-07 | `#` বোতাম নেই | ✅ | `app.rs:149`, `app.rs:2739`, `app.rs:4041` (P0-5-এর প্রমাণ) | আছে। |
| D-08 | SELECT split-button নয় | ✅ | `app.rs:4357-4380` (`WM_NOTIFY` / `BCN_DROPDOWN` arm — FIDO URL থাকলে dropdown-এ download শুরু, না থাকলে log) | Split-button আচরণ আছে; তবে popup menu নেই — dropdown সরাসরি download শুরু করে। |
| D-09 | Idle-তে CANCEL (Rufus-এ CLOSE) | ✅ | `state.rs:676-677`, `app.rs:2464-2465`, `app.rs:3983` (P0-4-এর প্রমাণ) | Idle CLOSE / busy CANCEL। |
| D-10 | Status bar আলাদা (Rufus: দুই pane + "Using image:" + timer) | ⚠️ | `app.rs:2558-2561` ("Using image: %s • ETA" লাইন), `app.rs:2559` (`format_eta(snapshot.elapsed_secs)`), `app.rs:3202-3210` (একটাই status line control) | "Using image:" + timer আছে, কিন্তু এক লাইনে — Rufus-এর দুই-pane status bar নয়। |
| D-11 | Toolbar icon ৫টা + "Test speed" বোতাম (Rufus-এ ৪টা icon, আর কিছু নেই) | ❌ | `app.rs:2092-2097` (৫ icon: theme/info/settings/refresh/save-log), `app.rs:3177-3202` (💾 + "Test speed" ৯২px বোতাম, `ID_SPEED_TEST`) | পার্থক্য রয়ে গেছে — redesign-এ সরানো হয়নি। |
| D-12 | Advanced toggle-এর chevron উল্টো | ✅ | `app.rs:658-670` (`adv_toggle_label` — বন্ধ=`⌄`, খোলা=`⌃`-তে normalize করে), test `app.rs:5302-5320` | দুই toggle-ই normalize হয়। |
| D-13 | "Bad blocks: 1 pass" (Rufus-এ শুধু "1 pass") | ✅ | `app.rs:682-689` (`short_pass_label` — "Bad blocks: " / "খারাপ ব্লক: " prefix কেটে "1 pass" / "2 passes" / "4 passes" করে) | Combo-তে শুধু pass সংখ্যা। |
| D-14 | দ্বিতীয় খালি bar (KalaBoot-এ অতিরিক্ত) | ❓ | Code-এ একটাই progress control (`app.rs:131` `ID_PROGRESS`; `darkmode_ext.rs:2496` `msctls_progress32` subclass) — দ্বিতীয় bar-এর উৎস code পড়ে পাওয়া যায়নি | Redesign রিপোর্টও বলেছে: আসল-Windows screenshot ছাড়া D-14 বন্ধ করা যাবে না। **যাচাই হয়নি — real Windows লাগবে।** |
| D-15 | "Standard installation" বনাম "Standard Windows installation" | ✅ | `app.rs:2296-2301` (Windows ISO-তে "Standard Windows installation", নইলে "Standard installation"), `i18n.rs:68-70` (`std_win_install` / `std_install`) | Rufus wording মিলেছে। |
| D-16 | Update-policy dialog প্রথমবার: Rufus-এ ডান groupbox খালি থাকে | ✅ | `dialogs.rs:2160` ("Check-now groupbox… title empty, like Rufus"), `dialogs.rs:2161-2189` (ভেতরে Check Now + Close বোতাম) | Code-level ঠিক আছে (redesign রিপোর্টে "replicate করা হয়নি" লেখা থাকলেও বর্তমান code-এ খালি-title groupbox আছে)। Rendered যাচাই বাকি। |
| D-17 | Section header-এর স্টাইল (KalaBoot-এ পুরো চওড়া dark strip; Rufus-এ বোল্ড লেখা + ডানে পাতলা rule line) | ✅ | `app.rs:3859-3873` (`WM_PAINT`-এ label + ডানে rule line আঁকা), `app.rs:2660` (header STATIC-এ hollow brush — divider ঢাকা পড়ে না) | Code-level ঠিক; আসল screenshot-এ divider দেখা যায় কিনা — **render যাচাই বাকি**। |
| D-18 | "No new version" আচরণ আলাদা | ❌ | `app.rs:4705-4707` (`UpToDate` arm-এ শুধু `log_line("Update check: KalaBoot is up to date.")` — ব্যবহারকারীকে কোনো dialog/message দেখানো হয় না) | Rufus "No new version" জানায়; KalaBoot চুপচাপ log-এ লেখে। |
| D-19 | Checksum-শেষে bar সবুজ + timer থেমে থাকা | ✅ | `app.rs:701` (`Status::Verified => ProgressState::Complete`), `app.rs:4396-4398` (elapsed timer শুধু writing/verifying-এ বাড়ে — checksum শেষে থামে) | Code-level নিয়ম বাঁধা; rendered যাচাই বাকি। |
| D-27 | Operation চললে control disable (Rufus-এ সব dimmed) | ✅ | `app.rs:2420-2457` (`busy = writing || status.is_busy() || downloading`; সব combo/button/checkbox `set_enabled(..., !busy)`) | Verify/write/download চললে বাকি control greyed হয়। |

### P2 পার্থক্য

| ID | পার্থক্য | ফল | প্রমাণ (file:line) | মন্তব্য |
|---|---|---|---|---|
| D-20 | SHA-512 hint নেই ("Use <Alt>-<H> to enable") | ❌ | `app.rs` / `dialogs.rs` / `i18n.rs`-এ "Alt" + SHA-512 hint খুঁজে পাওয়া যায়নি; SHA-512 শুধু checksum dialog-এ দেখানো হয় (`dialogs.rs:1389-1392`, `app.rs:4474`) | Hint কোথাও নেই। |
| D-21 | Disabled checkbox greying (Rufus-এ device ছাড়া ২টা checkbox ধূসর) | ❌ | `app.rs:2439-2440` (`set_enabled(hd_quick, !busy)` / `set_enabled(hd_extended, !busy)` — device-এর ওপর নির্ভর করে না; `hd_bad` শুধু `has_device`-গেটেড, `app.rs:2441`) | Quick format / Extended label checkbox device ছাড়াও সক্রিয় থাকে। |
| D-22 | Tooltip-এর ঘাটতি (Rufus-এ SELECT/toggle/cluster-এ tooltip) | ⚠️ | `app.rs:3611-3652` (৫ icon + ৫ text button-এ tooltip: `#`, toggle ×২, SELECT, speed test); comment-এই স্বীকার: "Partial V-10: combo tooltips and the CSM help button are out of scope" | Icon/button-এ হয়েছে; combo-তে tooltip নেই, CSM "?" বোতামই নেই। |
| D-23 | Device combo-র Save icon (Rufus-এ floppy-disk icon বোতাম) | ⚠️ | `app.rs:3177-3185` (💾 emoji বোতাম, `ID_SAVE_LOG_BTN`), `app.rs:4081-4090` (এখন সরাসরি save না করে **Log dialog খোলে**) | Icon আছে, কিন্তু আচরণ বদলেছে (এক ক্লিকে save → dialog) — ব্যবহারকারীকে জানানো দরকার এমন পরিবর্তন। Emoji glyph-এর render real Windows-এ যাচাই বাকি। |
| D-24 | ভাষার মেনু (Rufus-এ globe icon-এ ৩০+ ভাষা) | ✅ | `dialogs.rs:482-502` (Settings-এ "…" বোতামে `show_language_menu`, `LocaleSession::language_menu_entries()`), `dialogs.rs:66` (`uia::build_language_menu_entries`) | ভাষার মেনু আছে (Settings dialog-এর ভেতরে, globe icon নয় — placement আলাদা)। মেনুতে কয়টা ভাষা আসে তা এই audit-এ গোনা হয়নি। |
| D-25 | Log docking (Rufus-এ ডানে docked আলাদা window; KalaBoot-এ inline pane) | ➖ | `app.rs:3202` (`ID_LOG` inline log pane) + নতুন Log dialog (`dialogs.rs:2395`) | Audit-এই **ইচ্ছাকৃত পার্থক্য** হিসেবে চিহ্নিত — fail নয়। |
| D-26 | About dialog-এর credits/content পার্থক্য | ⚠️ | `dialogs_ext.rs:57-68` (`about_info` — KalaBoot blurb/copyrights, Rufus attribution-সহ), `dialogs.rs:1656-1661` (Rufus `IDD_ABOUT` 558×444 rect; "icon slot… stays empty — no icon is drawn yet (documented gap)") | KalaBoot-এর নিজের credits আছে (branding অনুযায়ী ঠিক); Rufus-এর content-এর সঙ্গে হুবহু মিল নেই; icon slot খালি — জানা gap। |
| D-28 | উইন্ডোর আকার (Rufus collapsed ≈৪৭৭×৫১৭, expanded ≈৪৭৭×৭১৭ আসল px) | ❌ | `app.rs:5288` (`WIN_H == 719`, collapsed 671 — test-এ বাঁধা), `app.rs:281` (719 px fit target) | KalaBoot 719/671 px — Rufus-এর চেয়ে চওড়া/আলাদা; header + log pane-এর জন্য ইচ্ছাকৃত আকার, parity নয়। |
| D-29 | KalaBoot header (কাক + title + v1.0.0) — Rufus-এ নেই | ➖ | — | Approved design অনুযায়ী **ইচ্ছাকৃত**, গণনার বাইরে (audit রিপোর্ট §২.৩)। |
| D-30 | "SHA-256:" verify লাইনের ধরন আলাদা | ✅ | `app.rs:2262-2270` (PASS form '✓'-এর পর truncate — পুরো ৬৪-char hash লাইনে নয়, Log/Checksum dialog-এ থাকে), `state.rs:209-212` (`verify_pass` key), `i18n.rs:127` ("SHA-256: PASS ✓ %s") | C2-র সিদ্ধান্ত (interaction V-11) implement করা হয়েছে — লাইনে short form। |

---

## ৩. Audit-এর বাকি finding-গুলো (layout / color / interaction — সংক্ষিপ্ত যাচাই)

Redesign-এর দাবি যাচাই করতে audit রিপোর্টের P1/P0 finding-গুলোও code পড়ে দেখা হয়েছে (D-তালিকার বাইরে, সম্পূরক):

### Layout (audit §৩)

| ID | Finding | ফল | প্রমাণ |
|---|---|---|---|
| P1-1 | বাংলা bad-blocks checkbox কাটা | ✅ | `i18n.rs:105` — BN ছোট করা হয়েছে: "খারাপ ব্লক পরীক্ষা করুন" (~151 px < 196 px) |
| P1-2 | Footer-এর লেখা ডানদিকে কাটা | ✅ | `i18n.rs:168-169` নতুন `footer_text` key; test `i18n.rs:994-995` — প্রস্থ < 378 px বাঁধা |
| P1-3 | Danger panel overflow (বাংলা ৩ লাইন, panel ৪৪px) | ❓ | `app.rs:224` (`DANGER_H = 44` — অপরিবর্তিত); বাংলা danger লাইন ছোট করা হয়েছে (`i18n.rs` — "লেখা বন্ধ। অন্য ডিভাইস বেছে নিন।") কিন্তু ২ লাইনে আঁটে কিনা render ছাড়া বলা যায় না — **real Windows লাগবে** |
| P1-4 | Section divider দেখা যায় না | ✅ code-level / ❓ render | `app.rs:2660` (hollow brush — divider ঢাকা পড়ে না); screenshot-এ দেখা যায় কিনা যাচাই হয়নি |
| P1-5 | বাংলা static-এর উচ্চতা কম | ✅ code-level | `app.rs:278` (subtitle 18 px), `app.rs:2083` (verify লাইন 18 px); label 17 px (redesign দাবি) |
| P1-6 | `WM_DPICHANGED` নেই | ✅ | `app.rs:4378-4393` (WM_DPICHANGED arm — font rebuild + full relayout), `winutil.rs:107` (`handle_dpi_changed`) |

### Color / WCAG (audit §৪)

| ID | Finding | ফল | প্রমাণ |
|---|---|---|---|
| V-01 (P0) | Dark mode-এ দুই প্যালেটের সংঘাত (token handler চলে না) | ✅ code-level / ❓ render | `darkmode_ext.rs:2605` (`apply_dark_mode`-এ `set_kb_theme` register), `darkmode_ext.rs:434` (`set_kb_theme`), `app.rs:713` (register call) — rendered dark mode-এ লাল/হলুদ/tint আসলেই দেখা যায় কিনা **real Windows লাগবে** |
| V-02 | চাপা CANCEL, white mode 4.16:1 | ✅ | `theme.rs:192-194` (`cancel_pressed_bg/text` field), redesign দাবি 6.90:1 |
| V-03 | Focus টোকেন dead; indicator অযাচাইকৃত | ✅ | `theme.rs:369` (`focus_ring_color`), `winutil::draw_focus_ring` |
| V-04 | READY-তে পুরো সবুজ ভরা bar | ✅ | `theme.rs:418-422` (Idle 0.0) |
| V-05 | Error/blocked-এ লাল fill নেই | ✅ | `theme.rs:433-437` (`ProgressState::Error` → লাল fill + লাল border) |
| V-06 | Tritanopia নোট | ➖ | লঙ্ঘন নয় — নোট মাত্র |
| V-07 | White-mode fix — rendered প্রমাণ বাকি | ❓ | Code-এ gate আছে; **আসল Windows-এ White-mode screenshot নেই — যাচাই হয়নি** |
| V-08 | Dialog bg তিন রকম | ✅ | `theme.rs:203` (`dlg_bg` token) |
| V-09 | Label/divider/footer টোকেন কোডে নেই | ✅ | `theme.rs:196-219` (`label`/`divider`/`dlg_bg`/`footer`/`disabled_text`/`danger`/`warning`/`verify_ok`/`verify_err`) |
| V-10 | ডকে ভুল সংখ্যা (disabled 5.74:1) | ✅ | `docs/ui/design-tokens.md:42` — আসল 5.10:1 লেখা আছে |
| V-11 | High-contrast টোকেন কলাম নেই | ✅ | `docs/ui/design-tokens.md:67` — High-contrast টোকেন section আছে |
| V-12 | Icon glyph/dropdown রঙ system-নির্ভর | ❓ | **যাচাই হয়নি — real Windows লাগবে** |

### Interaction (audit §৫)

| ID | Finding | ফল | প্রমাণ |
|---|---|---|---|
| V-01 | `update_ui()` প্রতি সেকেন্ডে combo ভেঙে বানায় + unconditional `SetWindowTextW` | ✅ | `state.rs` `UiSnapshot`/`UiChanges` dirty-check, `app.rs:572` (`set_text_if_changed`), `app.rs:2231-2247` (flag-gated write), `app.rs:2275` (dropdown খোলা থাকে) |
| V-02 | FIDO download progress timer tick-এ মুছে "READY" হয় | ✅ | `app.rs:395` (app-local `downloading` state), `app.rs:2485-2489` (download চললে নিজের bar/text) |
| V-03 | কোথাও default button নেই (Enter অচল) | ✅ | `dialogs.rs:297-309` (`DM_GETDEFID`/`DM_SETDEFID`) |
| V-04 | Dialog খুললে focus ভেতরে যায় না | ❓ | এই audit-এ focus-on-open-এর code খুঁজে পাওয়া যায়নি — **W10 আবার যাচাই করবে** |
| V-05 | Verify/write চলাকালীন বাকি control disable হয় না | ✅ | `app.rs:2420-2457` (D-27-এর প্রমাণ) |
| V-06 | CLOSE/CANCEL লেবেল কখনো বদলায় না | ✅ | `state.rs:676-677` (D-09-এর প্রমাণ) |
| V-07 | New Version dialog নেই, শুধু MessageBox | ✅ | `dialogs.rs:2215+`, `app.rs:4722` (P0-6-এর প্রমাণ) |
| V-08 | Boot combo-তে কোনো choice নেই (Rufus-এ ১০টি boot-type) | ❌ | `app.rs:2291` — boot combo-তে একটাই item (ISO-র নাম); ১০ boot-type যোগ করা হয়নি — redesign-এ scope-এর বাইরে রাখা হয়েছে, সিদ্ধান্ত লাগবে |
| V-09 | Warning-এ "Do not show again" checkbox নেই | ✅ | `i18n.rs:191-192` (`warning_dont_show_again`), `dialogs.rs:1090-1099` (`show_warning` suppression-aware + registry persist) |
| V-10 | Tooltip শুধু ৫ icon-এ | ⚠️ | D-22-এর প্রমাণ — combo/CSM বাকি |
| V-11 | PASS লাইনে পুরো ৬৪-অক্ষরের hash | ✅ | `app.rs:2262-2270` (short form — '✓'-এর পর truncate) |
| V-12 | Progress bar প্রতি paint-এ font বানায় | ⚠️ | `app.rs:3355`-এ `CreateFontW` এখনো paint পথে আছে (progress split-text paint); পুরোপুরি সরানো হয়েছে কিনা নিশ্চিত নয় |
| V-13 | START/CANCEL-এ hover state নেই | ⚠️ | Main window-এ hover আছে (`app.rs:732-761` hover-tracking subclass); dialog-এ hover নেই (redesign §১০.৭-এ খোলা) |
| V-14 | Log-এ Clear নেই | ✅ | `dialogs.rs:419` (`ID_LOG_CLEAR` handler) |
| V-15 | "Using image:" status line নেই | ✅ | `app.rs:2558` (D-10-এর প্রমাণ) |
| V-16 | Copy SHA-256-এ feedback নেই | ✅ | `dialogs.rs:392-404` (বোতাম "✓ Copied" হয় + note লাইনে confirmation) |
| V-17 | FIDO তীরের feedback শুধু Log-এ | ⚠️ | Dropdown-এ শুধু `log_line("Downloading Windows ISO via FIDO…")` (`app.rs:4370`); বোতাম/বারে আলাদা feedback পাওয়া যায়নি |

---

## ৪. সারসংক্ষেপ

### Figma P0 (৬টি)
- ✅ **৬** / ❌ **০** / ⚠️ **০** / ❓ **০** — code-level সব ঠিক আছে।

### D-01…D-30 (D-29 ইচ্ছাকৃত বলে গণনার বাইরে — মোট ২৯টি)
- ✅ **১৬** — D-03, D-04, D-05, D-06, D-07, D-08, D-09, D-12, D-13, D-15, D-16, D-17, D-19, D-24, D-27, D-30
- ❌ **৬** — D-02 (auto-verify), D-11 (৫ icon + Test speed), D-18 (No new version জানায় না), D-20 (SHA-512 hint নেই), D-21 (Quick/Extended checkbox device-গেটেড নয়), D-28 (উইন্ডোর আকার Rufus-parity নয়)
- ⚠️ **৫** — D-01 (hyphen হারায়), D-10 (এক লাইনের status bar), D-22 (combo tooltip নেই), D-23 (💾 এখন Log dialog খোলে), D-26 (About icon slot খালি)
- ❓ **১** — D-14 (দ্বিতীয় bar — real Windows screenshot লাগবে)
- ➖ **১** — D-25 (inline log pane — ইচ্ছাকৃত পার্থক্য)

### Audit-এর বাকি finding (সম্পূরক, §৩)
- Layout P1-1…P1-6: ✅ ৪ code-level, ❓ ২ (P1-3 বাংলা wrap render, P1-4 divider render)
- Color V-01…V-12: ✅ ৮ code-level, ❓ ৩ (V-01 rendered dark mode, V-07 White mode, V-12 icon রঙ), ➖ ১ (V-06 নোট)
- Interaction V-01…V-17: ✅ ১১, ❌ ১ (V-08 boot choice), ⚠️ ৩ (V-10, V-12, V-13 dialog hover, V-17), ❓ ১ (V-04 dialog focus)

### সবচেয়ে জরুরি খোলা বিষয়
1. **Real-Windows যাচাই বাকি (অনুমান করে ✅ দেওয়া হয়নি):** D-14 দ্বিতীয় bar, V-01 dark-mode render, V-07 White mode, P1-3/P1-4, D-17 divider, D-23 💾 emoji render।
2. **সিদ্ধান্ত লাগবে (behavior):** D-02 auto-verify বন্ধ করে `#`-এ শুরু করা, V-08 boot combo-তে ১০ boot-type যোগ করা।
3. **ছোট কিন্তু স্পষ্ট fail:** D-18 (UpToDate-এ কোনো জানান নেই), D-20 (SHA-512 hint), D-21 (checkbox device-gating), D-01-এর hyphen হারানো (filter `app.rs:4520-4522`)।
4. **ব্যবহারকারীকে জানানো দরকার:** 💾 icon এখন সরাসরি save না করে Log dialog খোলে (D-23)।

### সীমা
- শুধু code পড়ে যাচাই করা হয়েছে — কোনো build/test চালানো হয়নি, কোনো file edit করা হয়নি (এই রিপোর্ট ছাড়া)।
- `app.rs` যাচাইয়ের সময় uncommitted অবস্থায় ছিল (hang fix + W1-এর parallel edit) — line নম্বর merge-এর পর বদলাতে পারে; W10-কে merge-এর পর আবার যাচাই করতে হবে।
- বাংলা প্রস্থের সংখ্যা (±২০%) ও contrast ratio redesign রিপোর্টের দাবি অনুযায়ী নেওয়া হয়েছে — নিজে মাপা হয়নি।
