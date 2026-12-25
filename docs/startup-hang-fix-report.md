# Startup Hang Fix রিপোর্ট — KalaBoot (commit `449df7a` → fix, uncommitted)

**তারিখ:** ২০২৬-১২-২৫
**সমস্যা:** নতুন exe (commit `449df7a`, UI/UX redesign) চালালে main window খোলে কিন্তু ভেতরটা ফাঁকা কালো থাকে, ~১৩ সেকেন্ড পর title হয়ে যায় "Not Responding", আর কখনো recover করে না।
**অবস্থা:** ঠিক করা হয়েছে, Wine-এ যাচাই করা হয়েছে। **Commit/push করা হয়নি** — parent করবে। আসল Windows-এ screenshot যাচাই এখনো বাকি।

---

## ১. আসল কারণ (প্রমাণসহ)

### সংক্ষেপে
UI thread আটকে যেত `update_ui()` → `layout_dynamic()`-এর **প্রথম `SetWindowPos` কলে** (title static, `hwnd=0x10062`, rect 78,0,220,24)। ওই call কখনো return করত না। তাই message loop-এ আর ফেরা হতো না — কোনো control paint হতো না, timer চলত না, admin warning / update policy dialog আসত না, click-এ কিছু হতো না।

### প্রমাণের শৃঙ্খল
1. **ব্যবহারকারীর ভিডিও** (`video/c0/c0055ff2...mp4`, ~৩৪ সেকেন্ড): window খোলে ফাঁকা কালো, শুধু নিচে log strip আর status text "0 device(s) found • 00:00:00" দেখা যায়; ~১৩ সেকেন্ডে title "Not Responding" হয়; ভিডিওর মধ্যে কখনো recover করে না; admin dialog দেখা যায় না।
2. **Wine-এ reproduce:** `449df7a`-র exe Wine-এ চালিয়ে একই আচরণ পাওয়া গেছে (খালি কালো window, শুধু START বোতাম আর scrollbar-এর টুকরো paint হয়)। আর `99534a5` (শেষ working build) একই Wine-এ **পুরো window paint করে** আর first-run update policy dialog দেখায় — তাই regression-টা redesign-এ, Wine-এ নয়।
3. **Log checkpoint দিয়ে সংকীর্ণ করা:** `kalaboot.log`-এ temporary checkpoint বসিয়ে ধাপে ধাপে দেখা গেছে, log থামে এখানে:
   ```
   disk refresh finished: 1 device(s)
   DIAG: apply_disks enter
   DIAG: apply_disks -> update_ui
   DIAG: update_ui enter
   ... (update_ui-র সব section শেষ)
   DIAG: update_ui -> layout_dynamic
   DIAG: layout_dynamic lock ok
   DIAG: place enter hwnd=0x10062 x=78 y=0 w=220 h=24   ← এরপর আর কিছু নেই
   ```
   অর্থাৎ `WM_CREATE` পুরো শেষ, message loop শুরু, `WM_APP_DISKS` dispatch হয়, `apply_disks` → `update_ui` চলে, `layout_dynamic`-এর প্রথম `place()` (title)-তে আটকায়।
4. **gdb stack trace (hung process):** thread আটকে ছিল `NtUserSetWindowPos` → win32u internal → `NtWaitForAlertByThreadId` (server reply-র অপেক্ষা) — কোনো Rust mutex-এ নয়, `SetWindowPos`-এর ভেতরে। `/proc`-এ thread state ছিল `futex_do_wait`।
5. **পুরনো vs নতুন `layout_dynamic`:** `99534a5`-র `layout_dynamic` শুধু নিচের অর্ধেক (progress/START/CANCEL/log/status/footer/icon row) সরাত, আর `move_to` ছিল `SWP_NOMOVE|SWP_NOSIZE` — ওপরের control (title/subtitle/label/combo) কখনো re-place করত না। `449df7a`-র redesign **৪২টা control-এর পুরো rect** (x,y,w,h) আবার assert করে — প্রথমটাই title, যেটা creation-এর rect-এই আছে (অপরিবর্তিত rect)। Window visible অবস্থায় অপরিবর্তিত rect-এ `SetWindowPos` করলেই block হয়; hidden window-এ (WM_CREATE-র ভেতরে) একই call চলে — তাই WM_CREATE-র `layout_dynamic` সফল হতো, আর message loop থেকে call-টা আটকাত।
6. **Admin dialog কেন আসেনি:** `WM_APP_STARTUP_CHECKS` `WM_CREATE`-এ post করা হয়, কিন্তু disk-enumeration worker তার আগেই শেষ করে `WM_APP_DISKS` post করে দেয় (race — Wine-এ worker <১ সেকেন্ডে শেষ)। FIFO অনুযায়ী `WM_APP_DISKS`-ই আগে dispatch হয়, আর তার handler-এই hang হয় — তাই admin warning / update policy dialog-এর turn কখনো আসে না। এটা code-এর bug নয়, timing race; hang ঠিক হলে dialog স্বাভাবিকভাবে আসে (নিচে Wine যাচাই দেখুন)।

### Window কেন "ছোট" মনে হয়েছিল
Window আসলে ছোট ছিল না। ভিডিওর frame মেপে window outer ~**৪০৯×৬৫৯ px** — ডিজাইনের collapsed size ৪২২×৬৭১-এর সঙ্গে মিলে যায় (device না থাকলে danger panel লুকানো থাকে বলে collapsed-ই সঠিক size)। "ছোট" মনে হওয়ার কারণ: ভেতরে কিছু paint হয়নি বলে শুধু log strip + status line দেখা যাচ্ছিল। Size logic (`fitted_layout`, work-area clamp, stale saved placement cap — `99534a5`-র fix) অপরিবর্তিত আছে, এতে কোনো bug পাওয়া যায়নি।

---

## ২. কী বদলানো হলো (শুধু `crates/kalaboot-windows/src/app.rs`)

Redesign-এর visual কিছু ছোঁয়া হয়নি; কোনো code মোছা হয়নি; নতুন `#[allow(dead_code)]` নেই।

1. **`rect_matches()` helper (নতুন):** `GetWindowRect` + `MapWindowPoints` দিয়ে দেখে control-টা target rect-এই আছে কিনা। Query fail করলে `false` ফেরত দেয় — তখন control-টা সবসময় (re)place হয়।
2. **`layout_dynamic`-তে skip:** `place` / `place_anchored` — control target rect-এ থাকলে `SetWindowPos` call-ই করে না। আসল move (danger toggle, DPI change) তখনো হয়, কারণ rect তখন আলাদা হয়। Main window resize-ও একই নিয়মে skip হয় (outer size মিলে গেলে)।
3. **Lock release:** `layout_dynamic` এখন `Handles` copy করে `App` lock ছেড়ে দেয়, তারপর `SetWindowPos` করে। আগে পুরো function জুড়ে lock ধরে ~৪২টা synchronous Win32 send করা হতো — এটা `ecf7aa0` WM_CREATE deadlock-এর একই anti-pattern (সেখানে `create_controls` lock ধরে চলত)। `Handles`-এ `#[derive(Clone, Copy)]` যোগ করা হয়েছে (সব field HWND, তাই নিরাপদ)।
4. **স্থায়ী startup checkpoint (২টি, একবার per startup):** `WM_APP_DISKS` handler-এ `apply_disks`-এর পরে `"disks applied"`, আর `WM_APP_STARTUP_CHECKS` handler-এ `"startup checks running"` / `"startup checks done"`। ভবিষ্যতে আবার hang হলে log-এ ঠিক কোথায় থেমেছে দেখা যাবে। Temporary `DIAG:` checkpoint-গুলো সব সরিয়ে দেওয়া হয়েছে।

---

## ৩. যাচাইয়ের ফল

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | পাস |
| Linux clippy (`--workspace --all-targets`) | **0 warning** |
| Windows GNU-target clippy (`-p kalaboot-windows --target x86_64-pc-windows-gnu`) | **0 warning, 0 error** (MSVC clippy এই VM-এ চলে না — CI-তে যাচাই হবে) |
| `cargo test --workspace` | **৭৬৮ পাস, ০ ফেল** (৩৮ suite সব ok; `449df7a`-র সমান) |
| Wine reproduce (আগে) | `449df7a` hang করে (log title `place`-এ থামে); `99534a5` ঠিক চলে |
| Wine যাচাই (fix-এর পর) | **Hang নেই।** Log: `disk refresh finished` → `disks applied` → `startup checks running`; screenshot-এ পুরো window paint হয়েছে (crow, KalaBoot title, v1.0.0, Drive Properties, Device combo খালি, Boot placeholder + SELECT, update policy dialog, SHA-256 line, READY bar, START ধূসর, CLOSE, icon row, status "1 device(s) found • 00:00:00", footer "KalaBoot v1.0.0 • WCAG 2.2 AA") |
| READY bar pixel যাচাই | Bar-এর মাঝখানে pixel `#0A0A0A` (খালি track), "READY" লেখা সাদা — সবুজ ভরা নয় |

**সৎ সীমা:** Wine আসল Windows নয়। Fix-টা Wine-এ hang-এর জায়গাটা (redundant `SetWindowPos`) সরিয়ে দেয়, আর real Windows-এও একই redundant call-ই বাদ যায় — কিন্তু আসল Windows-এ screenshot যাচাই না হওয়া পর্যন্ত "ঠিক হয়েছে" বলা যাবে না। নতুন exe দিয়ে ব্যবহারকারীকে যাচাই করতে বলতে হবে।

---

## ৪. Figma Step 1-এর P0 আচরণ — code পড়ে যাচাই (নতুন)

`449df7a`-তে দাবি করা ৪টি P0 আচরণ চলমান build-এ যাচাই করা হলো (code পড়ে + Wine screenshot + pixel মেপে)।

### (১) Device/ISO না থাকলে Partition / Target / File system / Cluster / Volume label খালি ও disabled
- **Steady state (disk refresh-এর পর, ~১ সেকেন্ড): ✅ আছে।** `update_ui()`-তে device না থাকলে `CB_RESETCONTENT` দিয়ে চারটা combo-ই খালি করা হয়, আর `set_enabled(..., has_device && !busy)` দিয়ে চারটা combo + volume edit disable করা হয়। Volume label-এর default `""` (`FormatOptions::default`, `state.rs:301`), আর `update_ui` সেটা edit-এ লেখে।
- **⚠️ Creation / first-paint-এ ঘাটতি (রিপোর্ট করা হলো, ঠিক করা হয়নি):** `create_controls` combo-গুলো **pre-filled করে বানায়** — Partition-এ GPT/MBR + `combo_set(0)` (GPT দেখায়), Target-এ UEFI (non-CSM)/BIOS/UEFI (CSM) + select 0, File system-এ NTFS/FAT32 + select 0 (NTFS দেখায়), Cluster-এ ৭টা size + select 0; আর সবগুলো **enabled** অবস্থায় বানানো হয়। Volume edit বানানো হয় hardcode `"WINDOWS11_23H2"` লেখা দিয়ে (`app.rs` volume creation)। খালি+disabled অবস্থাটা আসে **reactively**, প্রথম `update_ui` (WM_APP_DISKS-এর পর) থেকে — creation থেকে নয়। তাই disk enumeration শেষ হওয়ার আগে first paint-এ window-তে GPT / UEFI (non-CSM) / NTFS / 4096 + "WINDOWS11_23H2" দেখা যায়। দ্রুত machine-এ ~১ সেকেন্ডের মধ্যে ঠিক হয়ে যায়; ধীর enumeration-এ дольше থাকে। Figma P0-র "কোনো pre-filled GPT/UEFI/NTFS নয়" দাবি steady state-এ সত্য, creation state-এ নয়। **এই ঘাটতি ঠিক করতে হলে `create_controls`-এ combo-গুলো খালি + disabled করে বানাতে হবে (আর volume edit `""` দিয়ে) — সেটা এই task-এর বাইরে, তাই করা হয়নি; সিদ্ধান্ত parent-এর।**

### (২) Idle READY খালি track (সবুজ ভরা নয়)
- **✅ আছে।** `progress_state_for(Ready)` → `ProgressState::Idle` → `progress_paint` fraction `0.0`। Wine screenshot-এর pixel মাপা: bar-এর ভেতর `#0A0A0A` (খালি track), সাদা "READY" লেখা।
- **Caveat (latent inconsistency, user-এর চোখে পড়ে না):** `Status::bar_fraction()` Ready-র জন্য `1.0` ফেরত দেয়, আর test-ও সেটা assert করে (`state.rs:1242`) — অথচ paint path-এ `progress_paint(Idle)` = `0.0`। `update_ui`-র দুই জায়গাতেই `progress_bar_view_lang`-এর fraction `_` দিয়ে ফেলে দেওয়া হয় (শুধু text নেওয়া হয়), তাই আজ এর কোনো visible প্রভাব নেই। কিন্তু দুটো source of truth পরস্পরবিরোধী — ভবিষ্যতে কেউ `bar_fraction()` ব্যবহার করলে idle READY হঠাৎ সবুজ ভরা দেখাবে।

### (৩) Status section header আছে
- **✅ আছে।** `section_status` control `t(lang, "section_status")` ("Status" / "স্ট্যাটাস", `i18n.rs:139-140`) দিয়ে বানানো হয়, `layout_dynamic` সেটা place করে (`SECTION_STATUS_Y`), আর `WM_PAINT`-এ divider line আঁকা হয়। (Wine screenshot-এ update policy dialog-এর আড়ালে পড়ে গেছে বলে visually আলাদা করে দেখা যায়নি; "Drive Properties" header একই পদ্ধতিতে render হয়ে দেখা যাচ্ছে।)

### (৪) Idle-তে CLOSE (START disabled)
- **✅ আছে (steady state)।** `start_enabled()` — safe disk নেই / ISO নেই / verify হয়নি → `false` → `set_enabled(hd_start, ...)` দিয়ে START disable। `close_cancel_key()` idle-তে `"close_button"` ফেরত দেয়, আর `WM_DRAWITEM` প্রতিবার paint-এ সেটা live পড়ে CLOSE আঁকে। Wine screenshot-এ START ধূসর (disabled) আর CLOSE বোতাম দেখা যাচ্ছে।
- **Creation transient (ঘাটতি, উপরের (১)-এর মতো):** START বোতাম enabled অবস্থায় বানানো হয়; প্রথম `update_ui`-তেই disable হয়। CANCEL বোতামের window text বানানো হয় `"cancel"` দিয়ে, কিন্তু owner-draw paint প্রথম paint থেকেই CLOSE আঁকে — তাই label-টা শুরু থেকেই ঠিক থাকে।

---

## ৫. যা বাকি আছে

1. **আসল Windows-এ যাচাই (P0):** নতুন exe (এই fix-সহ) ব্যবহারকারীর PC-তে চালিয়ে screenshot নেওয়া — window পুরো paint হয় কিনা, admin dialog + update policy dialog আসে কিনা, footer দেখা যায় কিনা, dark/White mode ঠিক কিনা।
2. **Creation-time pre-fill ঘাটতি (উপরে §৪(১)):** combo + volume label + START-কে creation থেকেই খালি/disabled করে বানানো — সিদ্ধান্ত ও কাজ parent-এর (এই task-এ redesign না করার নির্দেশ ছিল)।
3. **`bar_fraction()` বনাম `progress_paint` অসঙ্গতি (§৪(২)):** Ready-র fraction এক জায়গায় `1.0`, আরেক জায়গায় `0.0` — একটা source of truth করা উচিত।
4. **CI:** Windows MSVC clippy + Windows GUI Test এই VM-এ চালানো যায়নি — push-এর পর CI green দেখতে হবে।
5. **Commit/push করা হয়নি** — শুধু `crates/kalaboot-windows/src/app.rs` বদলেছে (১৪৩ লাইন; `.github/workflows/windows-gui-test.yml`-এর modification আর untracked docs ফাইলগুলো অন্য agent-এর, ছোঁয়া হয়নি)।
