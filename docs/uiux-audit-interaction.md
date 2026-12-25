# KalaBoot UI/UX Audit — Interaction / Flow / Smoothness (ধাপ ২)

**তারিখ:** ২০২৬-১২-২৫
**কমিট:** `99534a5`
**স্কোপ:** শুধু পড়া ও লেখা — কোনো code বদলানো হয়নি, Figma ছোঁয়া হয়নি, commit/push করা হয়নি।
**অডিটের ভিত্তি:** `~/workspace/kalaboot/.agents/skills/`-এর `ui-ux-pro-max`, `frontend-ui-engineering`, `webapp-testing`, `vercel-react-best-practices`, `brand-guidelines`-এর SKILL.md পড়া হয়েছে; `ui-ux-pro-max/references/quick-reference.md` ও `references/pro-rules.md`-এর প্রাসঙ্গিক নিয়ম (focus-states, dialog-focus, state-clarity, disabled-states, tooltip-on-interact, tooltip-keyboard, truncation-strategy, state-transition, submit-not-pre-disabled) যাচাই করা হয়েছে।
**যা পড়া হয়েছে:** `crates/kalaboot-windows/src/state.rs` (১০৩২ লাইন), `src/dialogs.rs` (১৭২৬ লাইন), `src/i18n.rs` (৭২৪ লাইন), `src/app.rs` (৪৩০৫ লাইন, মূল অংশ), `src/dialogs_ext.rs` (প্রাসঙ্গিক অংশ), `src/subclass.rs`/`src/uia.rs` (আংশিক), `docs/video-bugs-fix-report.md`, `docs/rufus-original-sizes.md`।
**ভিডিও:** `/tmp/kalaboot-video3/f_001.png` … `f_070.png` নিজে দেখা হয়েছে (১২টি ফ্রেম সরাসরি পর্যবেক্ষণ: f_001, f_003, f_005, f_010, f_015, f_020, f_030, f_040, f_050, f_055, f_060, f_065, f_070)। `docs/uiux-video-analysis.md` file-টি এই অডিটের সময় **তৈরি হয়নি** — তাই নিজের frame পর্যবেক্ষণই প্রমাণ।
**Figma:** `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` শুধু পড়া হয়েছে (১০টি screen: s1–s10; "New Version" screen নেই)।

> **সতর্কতা — ভিডিওটি আসলে কী দেখায়:** brief-এ বলা flow (launch → About → ISO select → checksum → START enable) ভিডিওর সঙ্গে পুরো মেলে না। আসল ভিডিওটি **Rufus 4.16.2445 (Portable)**-এর, KalaBoot-এর নয়। ভিডিওর ক্রম: ব্রাউজারে rufus.ie (f_003) → Explorer থেকে `rufus-4.16p.exe` চালানো (f_001) → প্রথমবার **Update Policy dialog** (f_005) → মূল window (Win10 ISO আগে থেকেই বাছা, f_010) → advanced expand (f_020) → Win11 ISO বাছা → **checksum computing 24% → 58% → 91%** (f_030/040/050) → boot dropdown (f_055) → **Log docked** (f_060) → **About dialog** (f_065) → CLOSE করে বেরিয়ে যাওয়া (f_070)। ভিডিওতে **কোনো USB device ছিল না (0 device), তাই START একবারও enable হয়নি**; Warning / WUE / লেখা / verify-after-write / Done — এই ধাপগুলো ভিডিওতে **নেই**, সেগুলো শুধু code পড়ে যাচাই করা হয়েছে।

---

## ১. Flow তুলনা — Rufus (ভিডিও) বনাম KalaBoot (code)

| ধাপ | Rufus (ভিডিওতে দেখা গেছে) | KalaBoot (code অনুযায়ী) | মিল |
|---|---|---|---|
| ১. প্রথম চালু | Update Policy dialog প্রথমে আসে, মূল window-এর ওপরে modal (f_005) | একই: `WM_APP_STARTUP_CHECKS` → `set_update_check` → `show_update_policy` (`app.rs:3704`, `dialogs.rs:1553`)। Admin warning-ও একই handler-এ, session-এ একবার (`admin_warning_shown`) | ✅ মিল |
| ২. মূল window | Device খালি ("0 devices"), Boot-এ ISO নাম, Image option greyed, Partition/Target greyed-খালি (f_010) | Device খালি, Boot-এ ISO নাম, Image option-এ ২–৩টি choice, Partition/Target সবসময় ভরা থাকে (GPT/UEFI/MBR/BIOS) — ISO না থাকলেও combo-গুলো সক্রিয় | ⚠️ আংশিক — Rufus-এ ISO/device না থাকলে Partition/Target greyed থাকে; KalaBoot-এ সক্রিয় থাকে |
| ৩. Advanced expand | "Show advanced drive properties" চাপলে checkbox-গুলো আসে, window লম্বা হয় (f_015→f_020); tooltip "Toggle advanced options" (f_015) | একই toggle আছে (`ID_ADV_DRIVE`/`ID_ADV_FORMAT`, `app.rs:3244,3285`); **কিন্তু advanced checkbox-গুলোতে কোনো tooltip নেই**; আর collapse (`danger_visible=false`) বাস্তবে কাজ করে কিনা তা আগের রিপোর্টেও অমীমাংসিত (নিচে "খোলা প্রশ্ন" দেখো) | ⚠️ আংশিক |
| ৪. ISO বাছা | SELECT → file picker → Boot combo-তে নাম, Volume label PVD থেকে ভরে, "Using image: …" status line-এ (f_010) | একই path: `on_iso_chosen` → worker-এ `analyse_iso` → `WM_APP_ISO_ANALYSED` → label + Auto Mode (`app.rs:693`, `state.rs: apply_iso_auto`)। **কিন্তু "Using image:" status line নেই** — KalaBoot-এর status line-এ শুধু device সংখ্যা / লেখার অগ্রগতি | ⚠️ আংশিক |
| ৫. Checksum computing | Progress bar **সবুজ ভরে** "Computing image checksums: 24.0%" লেখা bar-এর ভেতরে; **CLOSE → CANCEL** হয়ে যায়; **সব control greyed** (boot combo, SELECT, partition/target, volume label); status bar-এ elapsed timer 00:00:34 → 00:02:14 (f_030/040/050) | Bar-এ live %/MB/s/ETA আছে (video-bug fix-এর পর) — ভালো। **কিন্তু:** CLOSE → CANCEL লেবেল বদলায় না (সবসময় "CANCEL", V-06); **control-গুলো disable হয় না** (শুধু START + bad-passes, V-05); bar-এর লেখা "Verifying SHA-256… 42.5%" — Rufus-এর "Computing image checksums: …%" শব্দবন্ধ নয় | ⚠️ আংশিক |
| ৬. Checksum শেষ | Bar আবার পুরো সবুজ "READY", CLOSE ফিরে আসে, Log-এ MD5/SHA1/SHA256 লাইন (f_060) | `Status::Verified` → bar পূর্ণ, লেখা "SHA-256 PASS"; verify line-এ "SHA-256: PASS ✓ <৬৪ অক্ষরের hash>"; Log-এ MD5/SHA-1/SHA-256/SHA-512 লাইন (`app.rs:3530`) | ⚠️ আংশিক — লেখা আলাদা; hash পুরোটা সরু verify line-এ দেখানো হয় (V-11) |
| ৭. Boot dropdown | Boot combo খুললে boot-type-এর তালিকা: Non bootable, Win11 ISO, MS-DOS, FreeDOS, Syslinux 4.07/6.04, ReactOS, Grub 2.16, Grub4DOS, UEFI:NTFS (f_055) | Boot combo-তে **একটাই item** (ISO ফাইলের নাম বা placeholder); কোনো `CBN_SELCHANGE` handler নেই — dropdown খুলে কোনো choice নেই (V-08) | ❌ ভিন্ন |
| ৮. Log | মূল window-এর **ডানে docked আলাদা window**, Clear / Save / Close button (f_060/065) | Log মূল window-এর ভেতরে inline pane (approved UI অনুযায়ী ইচ্ছাকৃত পার্থক্য); Save Log icon আছে, **Clear button নেই** (V-14) | ⚠️ ইচ্ছাকৃত পার্থক্য + ছোট ঘাটতি |
| ৯. About | About dialog: version, website/email লিংক, License button, OK (f_065); Log-এর ওপরে modal | `show_about` আছে (`dialogs.rs:1179`): URL tooltip, License button, Close — কাঠামো একই | ✅ মিল |
| ১০. Checksum dialog | (ভিডিওতে খোলা হয়নি) | `show_checksum` আছে: MD5/SHA-1/SHA-256/SHA-512, Copy SHA-256 button (`dialogs.rs:893`) | ✅ আছে (ভিডিওতে যাচাই হয়নি) |
| ১১. START enable | ভিডিওতে **কখনো enable হয়নি** (0 device) | `start_enabled()` (`state.rs`): safe disk + ISO + SHA-256 PASS + লেখা চলছে না — নিয়ম ঠিক | ✅ নিয়ম মিল (ভিডিওতে প্রমাণ নেই) |
| ১২. Warning → WUE → লেখা → Done | ভিডিওতে **নেই** | Code-এ আছে: `on_start_clicked` → elevation pre-check → NTFS-ISO-mode guard → BootCheck worker → `proceed_after_boot_check` → Warning (`show_warning`) / WUE (`show_wue`) / Selection / List dialog; লেখার পর verify-after-write → Done (`state.rs: Status::VerifyingAfterWrite/Done/Cancelled`) | ✅ code-এ আছে, আসল Windows-এ যাচাই বাকি |
| ১৩. New Version | ভিডিওতে আসেনি (update check-এ "No new release version found" — Log-এ, f_060) | **New Version dialog নেই** — শুধু `MessageBoxW` warn_box (`app.rs:3757`); release notes / Download button / download progress নেই (V-07) | ❌ ভিন্ন |
| ১৪. Download ISO (FIDO) | ভিডিওতে নেই | SELECT split-button-এর তীর (FIDO পাওয়া গেলে `BS_SPLITBUTTON`-এ বদলায়, `dialogs_ext.rs:1602`) → `start_fido_download`; অগ্রগতি মূল bar-এ দেখায় | ⚠️ আছে, কিন্তু অগ্রগতি ১ সেকেন্ডের timer-এ মুছে যায় (V-02) |

**সারাংশ:** মূল flow-র কঙ্কাল (launch → update policy → ISO → verify → checksum dialog → About → Settings → Warning → WUE → Selection/List) KalaBoot-এ আছে। কিন্তু **checksum চলাকালীন আচরণ, CLOSE↔CANCEL, boot-type dropdown, New Version dialog** — এই চারটি জায়গায় Rufus-এর সঙ্গে স্পষ্ট পার্থক্য আছে।

---

## ২. Violation তালিকা

Severity: **P0** = মূল flow ভাঙে / ভুল disk-এ লেখার ঝুঁকি; **P1** = interaction ভাঙে বা Rufus-এর সঙ্গে স্পষ্ট flow পার্থক্য; **P2** = ছোট ঘাটতি / polish।

### P1

#### V-01 — `update_ui()` প্রতি সেকেন্ডে ও প্রতি progress message-এ combo ভেঙে আবার বানায়; volume label-এ টাইপ করার সময় caret লাফায়
- **নিয়ম:** ui-ux-pro-max `state-transition` / `focus-not-obscured`; frontend-ui-engineering "re-render optimization" (অপ্রয়োজনীয় পুনর্নির্মাণ নয়); vercel-react-best-practices `rerender-*` / `js-batch-dom-css`-এর মূলনীতি — অপরিবর্তিত UI আবার লিখবে না।
- **প্রমাণ:** `app.rs:3459-3466` — `WM_TIMER` (১ সেকেন্ড) শর্ত ছাড়াই `update_ui()` ডাকে। `update_ui()`-তে (`app.rs:1649-1710`) প্রতিবার Boot combo-তে `CB_RESETCONTENT` + আবার item যোগ, Image-option combo-তেও একই; `set_text(hd_volume, …)` প্রতিবার। `set_text` কোনো change-check ছাড়াই সরাসরি `SetWindowTextW` করে (`winutil.rs:161-166`) — edit-এ `WM_SETTEXT` করলে caret শুরুতে ফিরে যায়, selection মুছে যায়।
- **ফল:** (ক) Volume label field-এ টাইপ করার সময় প্রতি ১ সেকেন্ডে caret লাফিয়ে শুরুতে চলে যায়; (খ) Image-option বা Boot combo-র dropdown খোলা থাকলে ১ সেকেন্ডের মধ্যে `CB_RESETCONTENT`-এ dropdown বন্ধ/খালি হয়ে যায়; (গ) verify চলাকালীন প্রতি chunk-এ একই কাজ হয় — অর্থাৎ verify-র সময় dropdown খোলাই যায় না।
- **ঠিক করার দিক (code বদল নয়, শুধু নির্দেশ):** শুধু বদলানো text-ই লিখতে হবে (আগের মানের সঙ্গে তুলনা করে), combo rebuild শুধু item সত্যিই বদলালে, আর timer tick-এ `update_ui()`-র বদলে শুধু elapsed/status অংশ update করতে হবে।

#### V-02 — FIDO ISO download-এর progress প্রতি ১ সেকেন্ডে মুছে গিয়ে "READY" হয়ে যায়
- **নিয়ম:** ui-ux-pro-max Priority 2 "Loading feedback" — চলমান কাজের feedback হারানো যাবে না; এটা ঠিক সেই bug যা verify-র ক্ষেত্রে ঠিক করা হয়েছে (`docs/video-bugs-fix-report.md` Bug ২) — download-এর ক্ষেত্রে একই defect রয়ে গেছে।
- **প্রমাণ:** `app.rs:3813-3852` — `WM_APP_DOWNLOAD_PROGRESS` handler নিজেই comment-এ লিখেছে "there is no Downloading variant yet" এবং `update_ui()` না ডেকে সরাসরি bar আঁকে, কারণ `update_ui` download progress মুছে দেবে। কিন্তু `WM_TIMER` প্রতি সেকেন্ডে `update_ui()` ডাকে (`app.rs:3466`), যা `progress_bar_view(&Status::Ready)` থেকে bar-কে পূর্ণ "READY"-তে ফিরিয়ে দেয়। অর্থাৎ download চলাকালীন bar প্রতি সেকেন্ডে download-% ↔ READY-র মধ্যে ঝাপসা/লাফায়।
- **ঠিক করার দিক:** `Status`-এ Downloading variant যোগ করে `update_ui()`-কেই download-aware করা (verify-র `progress_bar_view` fix-এর মতো)।

#### V-03 — কোথাও default button নেই: Enter চাপলে START চলে না, dialog-এ OK চলে না
- **নিয়ম:** frontend-ui-engineering — "Every interactive element must be keyboard accessible"; WAI-ARIA APG dialog pattern (Enter = default action); ui-ux-pro-max `dialog-focus`।
- **প্রমাণ:** START/CANCEL `BS_OWNERDRAW | ST_TABSTOP` মাত্র (`app.rs:2274-2293`) — `BS_DEFPUSHBUTTON` নেই। Dialog-এর `ok_cancel()`-এ OK button `BS_PUSHBUTTON | ST_TABSTOP` (`dialogs.rs:654-665`); পুরো codebase-এ `BS_DEFPUSHBUTTON` শুধু `darkmode_ext.rs`-এর string-match-এ আছে, কোনো button-এ ব্যবহৃত হয়নি। `IsDialogMessageW` Enter-কে default button-এ পাঠায় শুধু default button থাকলে — এখানে নেই, তাই Enter কিছুই করে না।
- **ফল:** Keyboard-শুধু ব্যবহারকারী Enter দিয়ে START করতে পারে না, কোনো dialog-এ Enter দিয়ে OK করতে পারে না — Tab + Space ছাড়া উপায় নেই। Rufus-এ START default button।

#### V-04 — Dialog খুললে focus ভেতরে যায় না
- **নিয়ম:** ui-ux-pro-max `dialog-focus` — "Move focus into a modal on open, keep Tab inside, close on Escape and return focus to the opener on close (WAI-ARIA APG)"; frontend-ui-engineering Focus Management।
- **প্রমাণ:** `run_modal()` (`dialogs.rs:544-575`)-এ শুধু `EnableWindow(parent, FALSE)` + `SetForegroundWindow(dlg)` আছে; কোনো `SetFocus` নেই — পুরো `dialogs.rs`/`dialogs_ext.rs`-এ `SetFocus` একবারও নেই। Tab আটকে থাকে `IsDialogMessageW`-তে (ভালো), ESC কাজ করে (IDCANCEL, ভালো), কিন্তু খোলার মুহূর্তে focus কোনো control-এ থাকে না — প্রথম Tab না চাপা পর্যন্ত Space/Enter অচল, screen reader-ও dialog-এর ভেতরে কোথায় আছে বুঝতে পারে না।
- **ফল:** V-03-এর সঙ্গে মিলে dialog-গুলো keyboard-এ প্রায় অচল অবস্থায় খোলে। (মূল window-এ এটা ঠিক আছে: `WM_CREATE`-এ Device combo-তে `SetFocus` করা হয়, `app.rs:2905`।)

#### V-05 — Checksum verify / লেখা চলাকালীন বাকি সব control সক্রিয় থাকে
- **নিয়ম:** ui-ux-pro-max `disabled-states` + "Loading feedback"; Rufus-এর আচরণই নিয়ম (same-to-same)।
- **প্রমাণ:** ভিডিও f_030/040/050-এ checksum চলাকালীন Boot combo, SELECT, Partition/Target, Volume label — সব greyed। KalaBoot-এ `EnableWindow` ডাকা হয় শুধু দুই জায়গায়: START (`app.rs:1656`) আর bad-block passes (`app.rs:1765`)। Verify বা write চলাকালীন user Partition scheme / Target / File system বদলাতে পারে, নতুন ISO বাছতে পারে, WUE toggle করতে পারে। `iso_analysis_seq` guard (`app.rs:3495`, `app.rs:3530`) পুরনো ফল প্রয়োগ হতে দেয় না — data নিরাপদ, কিন্তু UI এমন input-কে আমন্ত্রণ জানায় যার কোনো অর্থ নেই ওই মুহূর্তে।
- **ফল:** ব্যবহারকারী verify-র মাঝে setting বদলে ভাববে সেটা প্রয়োগ হয়েছে; আসলে বদলানো মান verify শেষে Auto Mode/ISO_ANALYSED handler-এ overwrite হতে পারে।

#### V-06 — CLOSE/CANCEL button-এর লেখা কখনো বদলায় না — idle অবস্থাতেও "CANCEL"
- **নিয়ম:** ui-ux-pro-max `state-clarity` — state বদলালে লেবেল/চেহারা বদলাতে হবে; Rufus same-to-same।
- **প্রমাণ:** `WM_DRAWITEM` (`app.rs:3136-3140`)-এ ID_CANCEL-এর লেখা সবসময় `t(lang, "cancel")` = "CANCEL" / বাংলায় "বাতিল"। `i18n.rs:119`-এ `"close" => "Close" / "বন্ধ করুন"` key আছে, কিন্তু মূল button-এ কোথাও ব্যবহৃত হয় না। ভিডিওতে Rufus idle-এ "CLOSE" (f_010/060) আর checksum/write চলাকালীন "CANCEL" (f_030/050) দেখায়। `on_cancel_clicked` (`app.rs:1419`)-এর আচরণ ঠিক (লেখা চললে cancel-flag, নইলে window বন্ধ), শুধু লেবেলটাই ভুল।
- **ফল:** Idle অবস্থায় "CANCEL" দেখে ব্যবহারকারী ভাবতে পারে কোনো চলমান কাজ বাতিল হবে; বাংলায় "বাতিল" আরও বিভ্রান্তিকর। (এই লেবেল-বিভ্রাট video-bugs রিপোর্টের Bug ৪-এর দ্বিতীয় dialog নিয়ে বিভ্রান্তিতেও অবদান রেখেছিল।)

#### V-07 — New Version dialog নেই — শুধু এক লাইনের MessageBox
- **নিয়ম:** Flow same-to-same (Rufus `IDD_NEW_VERSION`, `docs/rufus-original-sizes.md` §2.9: 672×503 px, release notes RichEdit, Download URL edit, download progress bar, Download button)।
- **প্রমাণ:** `app.rs:3757-3773` — `WM_APP_UPDATE_CHECKED` → `NewerAvailable` হলে শুধু `warn_box(hwnd, "KalaBoot — Update available", "A newer KalaBoot version is available: {v}.")` — অর্থাৎ `MessageBoxW` (`dialogs.rs:1720`)। `dialogs.rs`-এ `show_new_version` বলে কিছু নেই; Figma-তেও (index.html) "New Version" screen নেই। Download-এর কোনো UI path নেই — user-কে নিজে kalaboot.org-এ যেতে হয়।
- **ফল:** আপডেট flow অসম্পূর্ণ: কী বদলেছে (release notes) জানা যায় না, app-এর ভেতর থেকে download করা যায় না।

### P2

#### V-08 — Boot combo dropdown-এ কোনো choice নেই
- **নিয়ম:** ui-ux-pro-max — যে control choice-র প্রতিশ্রুতি দেয় (dropdown তীর) তার choice থাকতে হবে; Rufus same-to-same।
- **প্রমাণ:** Boot combo `CBS_DROPDOWNLIST` (`app.rs:1925-1940`), item একটাই — ISO ফাইলের নাম বা placeholder; `WM_COMMAND`-এ `ID_BOOT`-এর কোনো arm নেই। ভিডিও f_055-এ Rufus-এর একই combo খুললে ১০টি boot-type দেখায় (Non bootable, MS-DOS, FreeDOS, Syslinux 4.07/6.04, ReactOS, Grub 2.16, Grub4DOS, UEFI:NTFS)। KalaBoot-এ boot-type বাছার কোনো UI-ই নেই — ISO-র ধরন শুধু auto-detect-এর ওপর নির্ভরশীল।
- **নোট:** এটা ইচ্ছাকৃত সরলীকরণ হতে পারে (3-click লক্ষ্য), কিন্তু তাহলে combo-র বদলে read-only field-ই সঠিক control হতো — dropdown তীর বিভ্রান্তিকর।

#### V-09 — Warning dialog-এ Rufus-এর "Do not show this message again" checkbox নেই
- **নিয়ম:** Flow same-to-same (Rufus `IDD_NOTIFICATION`: checkbox + More information / Abort / Yes / No)।
- **প্রমাণ:** `show_warning` (`dialogs.rs:683-767`) — header, ⚠ glyph, disk বিবরণ, OK/Cancel মাত্র; checkbox নেই, "More information" নেই। প্রতিবার লেখার আগে একই warning আসবে, বন্ধ করার উপায় নেই।
- **নোট:** Warning-এর লাল/হলুদ header strip আর disk বিবরণ (নাম/size/serial/drive) ঠিক আছে — শুধু suppression option-টাই বাকি।

#### V-10 — Tooltip শুধু ৫টি icon button-এ; বাকি সব control-এ নেই
- **নিয়ম:** ui-ux-pro-max `tooltip-on-interact` + `tooltip-keyboard`; frontend-ui-engineering ARIA labels।
- **প্রমাণ:** Tooltip বসানো হয় শুধু `init_accessibility`-র ৫টি icon-এ (`app.rs:2785-2805`: theme, checksum, settings, refresh, save-log) আর dialog-এ About URL + Selection username-এ (`dialogs.rs:1238,1423`)। নেই: (ক) **Speed-test icon (৬ষ্ঠ icon)** — `init_accessibility`-র তালিকায় নেই, `acc_speed` বলে কোনো i18n key-ও নেই; (খ) Advanced drive/format checkbox-গুলো — Rufus-এ f_015-এ "Toggle advanced options" tooltip দেখা গেছে, KalaBoot-এ নেই; (গ) Partition/Target/File system/Cluster combo, SELECT button, "?" CSM help button — CSM help button KalaBoot-এ **অস্তিত্বেই নেই** (Rufus-এ 226,97 DLU-তে আছে); (ঘ) tooltip শুধু hover-এ আসে — keyboard focus-এ tooltip দেখানোর ব্যবস্থা নেই (`tooltip-keyboard` নিয়ম)।
- **ফল:** Theme toggle-কে paint bug ভাবার ঘটনা (video-bugs রিপোর্ট) icon-গুলোতে ঠিক হয়েছে; একই সমস্যা speed-test icon আর advanced toggle-এ রয়ে গেছে।

#### V-11 — Verify PASS লাইনে পুরো ৬৪ অক্ষরের SHA-256 দেখানো হয় — সরু লাইনে কাটা যায়, কোনো tooltip নেই
- **নিয়ম:** ui-ux-pro-max `truncation-strategy` — truncate করলে ellipsis + tooltip/expand-এ পুরো text দিতে হবে।
- **প্রমাণ:** `app.rs:1640-1644` — verify line: `"SHA-256: PASS ✓  {sha256}"` — ৬৪ hex অক্ষর এক লাইনের static label-এ। Rufus মূল window-এ hash দেখায় না (শুধু Log + Checksum dialog-এ)। এই লাইনে কোনো tooltip নেই; লম্বা hash কাটা গেলে user পুরোটা দেখতে পারে না (Checksum dialog খুলতে হয়)।
- **ঠিক করার দিক:** Verify line-এ শুধু "SHA-256: PASS ✓" রাখা, hash শুধু Log/Checksum dialog-এ (Rufus-এর মতো)।

#### V-12 — Progress bar প্রতি paint-এ font বানায়; অপরিবর্তিত text-ও আবার লেখা হয় (অপ্রয়োজনীয় repaint)
- **নিয়ম:** vercel-react-best-practices `rerender-*` / `js-batch-dom-css` (মূলনীতি: একই কাজ বারবার নয়); ui-ux-pro-max Priority 3 Performance।
- **প্রমাণ:** Progress-bar `WM_PAINT` (`app.rs:2517-2535`) প্রতিবার `CreateFontW` করে আবার `DeleteObject` করে — paint-প্রতি GDI object তৈরি/ধ্বংস। `update_ui()` প্রতিবার `set_text` করে verify line, status line, volume label, progress text-এ — মান একই থাকলেও (V-01-এরই অংশ, কিন্তু repaint দিক থেকে আলাদা)। মূল window-এর `WM_ERASEBKGND` পুরো client area `FillRect` করে (`app.rs:2969`), আর `layout_dynamic()` পুরো window `InvalidateRect(hwnd, None, TRUE)` করে (`app.rs:1535`)।
- **ফল:** Verify/write-র সময় ঘন ঘন progress message-এ অপ্রয়োজনীয় repaint চাপ; ধীর মেশিনে flicker-এর ঝুঁকি। (বর্তমান frame পর্যবেক্ষণে flicker প্রমাণিত হয়নি — এটা code-স্তরের ঝুঁকি, P2-ই থাকবে।)

#### V-13 — Owner-drawn START/CANCEL-এ hover state নেই
- **নিয়ম:** ui-ux-pro-max `state-clarity` — hover/pressed/disabled আলাদা দেখাতে হবে।
- **প্রমাণ:** `WM_DRAWITEM` (`app.rs:3084-3140`)-এ শুধু enabled / pressed / disabled + focus rect (`DrawFocusRect`, `itemState & 16`) আছে; hover track করা হয় না (কোথাও `WM_MOUSEMOVE`/hover handling নেই)। Standard button-গুলো OS-এর hover পায়, কিন্তু START/CANCEL (সবচেয়ে গুরুত্বপূর্ণ দুটি button) mouse hover-এ কোনো প্রতিক্রিয়া দেয় না।
- **ফল:** ছোট, কিন্তু START-এর ওপর mouse নিলে কিছুই বদলায় না — button "জীবন্ত" মনে হয় না।

#### V-14 — Log pane-এ Save আছে, Clear নেই
- **নিয়ম:** Rufus same-to-same (Log window: Clear / Save / Close, f_060)।
- **প্রমাণ:** Log save-এর জন্য `ID_SAVE_LOG_BTN` আছে (`app.rs:3173`); Clear-এর কোনো control/key/handler নেই (`Clear`/`clear_log` খুঁজে পাওয়া যায়নি)। লম্বা session-এ log বাড়তেই থাকে, খালি করার উপায় নেই।
- **নোট:** Log-কে inline pane রাখা approved UI অনুযায়ী ইচ্ছাকৃত — শুধু Clear-টাই ঘাটতি।

#### V-15 — Status line-এ "Using image:" নেই; elapsed timer verify-র পর থেমে যায়
- **নিয়ম:** Rufus same-to-same; ui-ux-pro-max "Loading feedback"।
- **প্রমাণ:** ভিডিওতে Rufus-এর status bar সবসময় "Using image: Win11_25H2…iso | 00:02:26" দেখায় (f_030/060)। KalaBoot-এর `status_line` (`state.rs`) idle-এ শুধু `"N device(s) found • HH:MM:SS"` দেখায়; আর `WM_TIMER` (`app.rs:3460-3464`) `elapsed_secs` বাড়ায় শুধু writing বা VerifyingIso অবস্থায় — verify শেষ হলে timer থেমে যায় (00:02:26-এর মতো চলমান elapsed আর দেখা যায় না)।

#### V-16 — "Copy SHA-256" চাপলে কোনো feedback নেই
- **নিয়ম:** ui-ux-pro-max Forms & Feedback — প্রতিটা action-এর দৃশ্যমান প্রতিক্রিয়া থাকতে হবে।
- **প্রমাণ:** `ID_COPY_SHA256` handler (`dialogs.rs:250-254`-এর আশপাশ) শুধু `copy_to_clipboard` ডাকে; কোনো toast/status/লেখা বদল নেই। Copy হয়েছে কিনা user বুঝতে পারে না (clipboard খুলে দেখা ছাড়া)।
- **ফল:** ছোট, কিন্তু checksum dialog-এর একমাত্র action button-টিই নীরব।

#### V-17 — FIDO split-button-এর তীর: FIDO না থাকলে click শুধু Log-এ এক লাইন লেখে
- **নিয়ম:** ui-ux-pro-max "Forms & Feedback" — error/feedback ব্যবহারকারীর চোখের সামনে থাকতে হবে, লুকানো log-এ নয়।
- **প্রমাণ:** `WM_NOTIFY`/`BCN_DROPDOWN` handler (`app.rs:3438-3462`): FIDO URL না থাকলে শুধু `log_line("FIDO is not available…")` — button-এর কাছে কোনো চিহ্ন নেই। Log pane ছোট/নিচে থাকে; user তীর চেপে কিছু না ঘটতে দেখে ভাববে button ভাঙা। SELECT button-এ কোনো tooltip-ও নেই (V-10) যে তীরটা কী করে।
- **নোট:** Split-button-এ বদলানোটা নিজে ঠিক আছে (`set_split_button`, `dialogs_ext.rs:1602`) — শুধু অনুপলভ্যতার feedback-টাই লুকানো।

#### V-18 — Checksum dialog ISO ছাড়াও খোলা যায় — চারটি field-ই "—"
- **নিয়ম:** frontend-ui-engineering "Meaningful Empty and Error States" — ফাঁকা screen নয়, কারণসহ empty state দেখাতে হবে।
- **প্রমাণ:** Info/checksum icon (`ID_INFO_BTN`, `app.rs:3159`) যেকোনো সময় `show_checksum` ডাকে; `sums=None` হলে চারটি field-ই "—" (`dialogs.rs:893-960`)। `checksum_note` text আছে (`i18n.rs:169`), কিন্তু "—"-এর মানে (এখনো verify হয়নি) dialog-এর ভেতরে স্পষ্ট নয়। (ভিডিও ২-এর frame 017-এ এই "—" ভরা dialog-ই দেখা গিয়েছিল।)
- **ফল:** P2 — user ভাবতে পারে checksum হিসাব ব্যর্থ হয়েছে, আসলে এখনো শুরুই হয়নি।

---

## ৩. যা ঠিক আছে (positive — এই audit-এ violation পাওয়া যায়নি)

- **START-এর নিয়ম** (`state.rs: start_enabled`): safe disk + ISO + SHA-256 PASS ছাড়া enable হয় না; system disk-এ danger panel + START disabled; নতুন ISO বাছলে আগের PASS বাতিল হয় (`on_iso_selected`) — ভিডিওতে 0 device-এ START greyed থাকার সঙ্গে মিলেছে।
- **Verify live feedback** (video-bug fix-এর পর): `%`, MB/s, ETA — verify line + bar দুই জায়গাতেই; timer tick আর `%` মুছে ফেলে না; stale ISO-র progress/ফল `seq` দিয়ে বাতিল হয় (`app.rs:3495`, `app.rs:3530`)।
- **Focus rect:** START/CANCEL owner-drawn হলেও focus-এ `DrawFocusRect` আছে (`app.rs:3131`); WCAG 2.2 focus indicator-এর দাবি মেটে।
- **Tab order:** creation order = visual order (উপর থেকে নিচে), সব interactive control-এ `WS_TABSTOP`, static label-এ নেই; message loop `IsDialogMessageW` দিয়ে Tab চালায় (`app.rs:1817`, `app.rs:4254`)। মূল window-এ initial focus Device combo-তে (`app.rs:2905`)।
- **Modal dialog:** parent disable + `IsDialogMessageW` দিয়ে Tab আটকে থাকে + ESC-এ বন্ধ হয় (`dialogs.rs:544-575`, `dialogs.rs:334`); tooltip dialog বন্ধ হলে pop হয় (`dialogs.rs:340-346`)।
- **Dialog flow-র ক্রম:** START → elevation check → NTFS-guard (ISO mode-এ NTFS নেই বলে আগেই জানায়) → BootCheck worker → Warning → WUE → লেখা — ভুল ক্রম নেই; double-START guard (`boot_check_pending`) আর এক-ধরনের worker একটাই (`WorkerRegistry`) — double-write হতে পারে না।
- **Admin warning session-এ একবার** (`admin_warning_shown`, `app.rs:3704`) আর startup check মূল window দেখানোর পরে post হয় — "open hoina" deadlock আর নেই।
- **Progress bar-এর লেখা** fill boundary-তে ভাগ করে দুই রঙে আঁকা হয় — সবুজের ওপর সাদা, খালি অংশে theme text (`app.rs:2526-2560`) — পড়া যায়।
- **Theme toggle tooltip** (৫টি icon) video-bug fix-এর পর আছে; White mode-এর light pass-through gate-ও ঠিক হয়েছে।
- **Danger panel / collapse-এর layout code** (`layout_dynamic`, `app.rs:1462-1535`) যুক্তিসম্মত — নিচের control-গুলো Y-তে সরে, X অপরিবর্তিত থাকে (আগের x=0 bug-এর fix-সহ)।

---

## ৪. Native Win32-এ যা সত্যিই সম্ভব নয় / প্রযোজ্য নয় (ভান নয়)

- **Smooth animation (ui-ux-pro-max `state-transition`):** Win32 native control-এ expand/collapse, dialog open, theme বদল — সবই snap হয়; Rufus-ও তাই করে। CSS/GSAP-এর মতো transition এখানে প্রযোজ্য নয় — এটা violation নয়, platform-এর সীমা।
- **Blur / backdrop / rounded window:** Native Win32 dialog-এ backdrop blur বা rounded corner নেই (DWM-এ আংশিক সম্ভব, কিন্তু Rufus-ও ব্যবহার করে না; same-to-same-এর বাইরে)।
- **Skeleton loading:** Web-এর skeleton UI Win32-এ নেই; এর native সমতুল্য — progress bar + live text — KalaBoot-এ আছে।
- **Toast notification:** Win32-এ toast নেই; MessageBox / log line-ই native feedback।
- **Disabled control-এ tooltip:** Win32 tooltip disabled window-এ fire করে না — তাই disabled START-এর ওপর hover করে "কেন disabled" বোঝানো সরাসরি সম্ভব নয় (parent-window relay দিয়ে আংশিক সম্ভব, Rufus-ও করে না)। এর বদলে verify line / danger panel-ই কারণ জানায় — সেটাই সঠিক জায়গা।
- **Reduced-motion:** কোনো animation নেই বলে প্রযোজ্য নয়।
- **vercel-react-best-practices:** ৭০টি নিয়মের প্রায় সবই React/Next.js-নির্দিষ্ট (Suspense, bundle, RSC) — KalaBoot native Win32 Rust-এ প্রযোজ্য নয়। শুধু মূলনীতিটা প্রযোজ্য: অপ্রয়োজনীয় re-render/পুনর্লিখন নয় (V-01, V-12-এ ধরা হয়েছে)।
- **brand-guidelines skill:** এটা Anthropic-এর brand (Poppins/Lora font, কমলা accent) — KalaBoot-এর brand-এর সঙ্গে সম্পর্ক নেই। KalaBoot-এর নিজস্ব brand (কালো theme, কাকের logo, Rufus-এর layout) — এই skill apply করলে same-to-same + KalaBoot brand ভাঙত, তাই ইচ্ছাকৃতভাবে apply করা হয়নি।
- **webapp-testing skill:** Playwright দিয়ে local webapp test করার skill — native Win32 exe-এ প্রযোজ্য নয়। এই audit তাই static code read + video frame পর্যবেক্ষণ — live interaction test Linux-এ সম্ভব নয়; আসল Windows-এ চোখে দেখা যাচাই এখনো বাকি।

---

## ৫. খোলা প্রশ্ন / আসল Windows-এ যাচাই বাকি

1. **Collapse (danger panel লুকানো) বাস্তবে কাজ করে কিনা** — MEMORY-তেও খোলা আছে ("cause not found statically")। `layout_dynamic()` code পড়ে ঠিক মনে হয়; আসল Windows-এ system disk বেছে দেখতে হবে footer/status bar সরে কিনা।
2. **V-01-এর dropdown-বন্ধ হওয়া** আসল Windows-এ চোখে দেখা যাচাই হয়নি — code থেকে নিশ্চিত, কিন্তু ব্যবহারকারী image-option dropdown খুলে ১ সেকেন্ড অপেক্ষা করলে কী হয়, তা video-তে নেই।
3. **Warning / WUE / লেখা / Done flow** — ভিডিওতে নেই; শুধু code পড়ে যাচাই হয়েছে। প্রথম আসল-disk লেখা (VM/test disk) user-এর অনুমতি ছাড়া করা যাবে না।
4. **V-04 (dialog focus)** — dialog খুলে প্রথম Tab না চেপে keyboard-এ কী হয়, আসল Windows-এ যাচাই বাকি।
5. **FIDO download progress** (V-02) — আসল Windows-এ download চালিয়ে bar-এর আচরণ দেখা বাকি।

---

## ৬. অগ্রাধিকার সারাংশ

| # | Violation | Severity |
|---|---|---|
| V-01 | `update_ui()` প্রতি সেকেন্ডে combo rebuild + volume caret লাফানো | P1 |
| V-02 | FIDO download progress timer tick-এ মুছে যায় | P1 |
| V-03 | কোথাও default button নেই (Enter অচল) | P1 |
| V-04 | Dialog খুললে focus ভেতরে যায় না | P1 |
| V-05 | Verify/write চলাকালীন বাকি control disable হয় না | P1 |
| V-06 | CLOSE/CANCEL লেবেল কখনো বদলায় না | P1 |
| V-07 | New Version dialog নেই, শুধু MessageBox | P1 |
| V-08 | Boot combo-তে কোনো choice নেই | P2 |
| V-09 | Warning-এ "Do not show again" checkbox নেই | P2 |
| V-10 | Tooltip শুধু ৫ icon-এ; speed-test/advanced/combo-তে নেই; CSM "?" button নেই | P2 |
| V-11 | Verify PASS লাইনে পুরো ৬৪-অক্ষরের hash, tooltip ছাড়া | P2 |
| V-12 | Progress bar প্রতি paint-এ font বানায়; অপরিবর্তিত text আবার লেখা | P2 |
| V-13 | START/CANCEL-এ hover state নেই | P2 |
| V-14 | Log-এ Clear button নেই | P2 |
| V-15 | "Using image:" status line নেই; elapsed timer verify-র পর থামে | P2 |
| V-16 | Copy SHA-256-এ কোনো feedback নেই | P2 |
| V-17 | FIDO তীরের অনুপলভ্যতা শুধু Log-এ জানানো হয় | P2 |
| V-18 | ISO ছাড়া Checksum dialog খুললে চারটি "—" | P2 |

**P0: শূন্য।** মূল safety নিয়ম (system disk block, verify-ছাড়া START নয়, double-write guard) ঠিক আছে। সবচেয়ে বড় কাজ V-01 + V-02 (একই root cause: `update_ui()`-র অন্ধ পুনর্লিখন), তারপর V-03 + V-04 (keyboard flow)।
