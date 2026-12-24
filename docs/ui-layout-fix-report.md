# KalaBoot UI Layout Fix — রিপোর্ট

**তারিখ:** ২০২৬-১২-২৪
**কাজ:** আসল Windows screenshot-এ ভাঙা UI layout ঠিক করা — approved Figma design ও Rufus-এর original size-এর সঙ্গে মেলানো
**Scope:** শুধু geometry/theme — কোনো behavior/logic/ID/string বদল হয়নি (নতুন control-এর নতুন string ছাড়া), কোনো control মোছা হয়নি, নতুন `#[allow]` যোগ হয়নি।
**Commit/push:** করা হয়নি (নির্দেশ অনুযায়ী)।

---

## ১. Source of truth — DLU → px হিসাব

Rufus-এর dialog unit (DLU) pixel নয়। Dialog font **Segoe UI Symbol 9pt**-এর base unit **X=7, Y=15** @96 DPI:

- `px_x = DLU_x × 7/4`
- `px_y = DLU_y × 15/8`

Main dialog `IDD_DIALOG DIALOGEX 12, 12, 232, 326` → **232×326 DLU = 406×611 px @100%** (client)। Outer ≈ 422×650 px।

ব্যবহারকারীর screen-এ display scale **~2.34×** (তার Rufus screenshot 950×1234): 406×2.34 ≈ 950, 611×2.34 ≈ 1430। Screenshot-এর 1234 height 1430-র চেয়ে ছোট, কারণ ওটা Rufus 3.20-র capture (dialog ~283 DLU, 4.17-র 326 DLU-র চেয়ে ছোট) — আর vertical scale ~2.0×, horizontal ~2.36–2.42×। তাই Figma-তে **uniform 2.34×** ব্যবহার করা হয়েছে, non-uniform scale নয়, content clip-ও নয়।

Rufus নিজে `GetDialogBaseUnits()` বিশ্বাস করে না (`ui.c:120`) — `MapDialogRect({0,0,4,8})` দিয়ে base unit বের করে, আর `fScale = LOGPIXELSX/96` দিয়ে scale করে। KalaBoot-ও একই পথে গেছে (নিচে §৪ দেখুন)।

**যাচাই — Rufus 4.16.2445 আসল screenshot (475×546, dark mode, no device), doc-এর section 6:** horizontal layout DLU হিসাবের সঙ্গে **±1%-এর মধ্যে মিলেছে** — বাম margin 3.0% বনাম 3.4%, Device combo 93.7% বনাম 93.1%, Boot 63.3% বনাম 63.8%, SELECT 19.8% বনাম 19.4%, half-column x 54.1% বনাম 55.2%, START x 54.4% বনাম 53.4%, CLOSE x 76.8% বনাম 76.7%। Capture scale ~1.17× (display ~125%)। Vertical ছোট (546 বনাম full 611×1.17=715), কারণ advanced section বন্ধ — ToggleAdvanced collapse-এর প্রমাণ।

---

## ২. app.rs — geometry (Rufus original, 100% px)

| জিনিস | আগে | পরে |
|---|---|---|
| `WIN_W` / `WIN_H` (outer, danger-shown) | 580 / 1120 | **422 / 704** (collapsed outer 422×650, client 406×611) |
| Margin `m` / field width `w` | 28 / 524 | **14 / 378** |
| Half-column | — | বাম x=14 w=168, ডান x=224 w=168, gap 42px |
| Body font / bold | -15 | **-12** |
| Title font | -34 | **-24** |
| Subtitle font | -17 | **-14** |
| Header | — | 44px; divider y=44; title (78,3,220,26), subtitle (80,30,240,14), version (318,10,74,16) right-aligned |
| Crow logo | 146×56px, title-র (x=150) উপর উঠতো | **~56×26px**, x12–68, y8–34; body Ellipse(18,16,54,34), head Ellipse(44,8,60,23), beak (58,12),(68,16),(58,20), tail (20,22),(12,14),(14,30), eye Ellipse(50,12,54,16) |
| Device label / combo | — | (14,52,168,15) / (14,69,378,140 dropdown) — full-width (approved design) |
| Boot label / combo / SELECT | — | (14,94,168,15) / (14,111,259,140) / (315,111,79,19) |
| Image label / combo | — | (14,136,168,15) / (14,153,378,140) — full-width |
| Partition / Target label | — | (14/224,178,168,15) |
| Partition / Target combo | — | (14/224,195,168,140) |
| adv_drive / adv_drive_info | — | (14,220,300,19) / (14,241,378,15, hidden slot) |
| Volume label / edit | — | (14,262,168,15) / (14,279,378,19) |
| FS / Cluster label | — | (14/224,308,168,15) |
| FS / Cluster combo | — | (14/224,325,168,140) |
| adv_format | — | (14,350,320,19) |
| Quick / Extended format | পাশাপাশি ছিল | **stacked full-width** (Rufus অনুযায়ী): (14,375,378,19) ও (14,394,378,19) |
| Bad blocks / passes | — | (14,413,196,19) / (224,413,168,140) |
| Verify | — | (14,438,378,14) |
| Danger panel | — | (14,454,378,48, hidden) |
| Progress bar | 40px | **(14,508,378,19)** |
| START / CANCEL | — | **(217,550,79,19) / (312,550,79,19)** — Rufus position, center-right |
| Icon row | — | y=573 (24×24 buttons x=14,46,78,110,142 + speed test (182,573,92,24)) |
| Log / Status / Footer | — | (14,599,378,28) / (14,629,378,14) / (14,645,378,14) |
| Progress text font | -17 | **-12** |
| `layout_dynamic()` shift | -62 | **-54** (danger 48 + gap 6) |
| Separator | — | WM_PAINT-এ (14,44)→(392,44) |

`layout_dynamic()`-এ আগে একটা bug ছিল: icon move list-এ `ID_SAVE_LOG_BTN` + `ID_SPEED_TEST` move হতো না — এখন যোগ করা হয়েছে।

**Combo dropdown height:** `.rc`-তে device/boot h=10 DLU, বাকি h=30 DLU; CreateWindowExW-এর height = dropdown height। বর্তমান **140px-ই রাখা হয়েছে** (দৃশ্যমান layout-এ প্রভাব নেই, usability ভালো)।

**যা KalaBoot-এ নেই (Rufus-এ আছে):** persistence slider/size/units control নেই (`persistence_size: 0` state field শুধু); advanced-drive checkbox 3টা (List USB HDD / Old BIOS / UEFI validation) নেই — adv_drive expander + adv_drive_info (hidden STATIC) আছে। Log EDIT সবসময় visible।

---

## ৩. Screenshot-এর সমস্যা → কীভাবে ঠিক হলো

| Screenshot-এর সমস্যা | কারণ | সমাধান |
|---|---|---|
| Window সরু, field ছোট | WIN_W=580, WIN_H=1120, margin 28, field 524 — আন্দাজে বানানো | Rufus original 422×704 outer / 406×611 client, margin 14, field 378 |
| Section gap অসমান | gap-গুলো inconsistent ছিল | Rufus gap: label→field 2px, field→label 6px, checkbox pitch 19px, half-column gap 42px |
| Crow logo অনেক বড়, অদ্ভুত জায়গায়, সাদা blob | `draw_crow` 146×56px, title-র উপর উঠতো | ~56×26px, title-র বামে, vertically centered, overlap নয়; body/head/beak/tail/eye-র অনুপাত ধরে ছোট করা |
| "Check for updates" dialog-এ "Check for" label কাটা | 120px width + bold 15px font (~145px দরকার ছিল) | Update Policy dialog পুরো rewrite — doc 2.8 অনুযায়ী (নিচে §৫); dialog font -15 → -12; freq label 140px |
| Dialog সাদা (main window কালো) | Dialog class-এ background brush নেই, default erase সাদা; WM_CTLCOLORSTATIC আগে থেকেই theme bg_brush ফেরত দিত বলে label-র পেছনে কালো rectangle দেখাতো | `dialog_wndproc_inner`-এ **WM_ERASEBKGND** arm: `FillRect(hdc, client_rect, data.bg_brush)` + `LRESULT(1)` |

---

## ৪. fScale / DPI scaling — কেন দরকার ছিল

আগে: process per-monitor V2 aware ছিল (`SetProcessDpiAwarenessContext`), manifest-এ `<dpiAware>true</dpiAware>`, কিন্তু window-র সব coordinate fixed pixel ছিল। Windows bitmap-scale করে না — high-DPI-তে fixed pixel window ছোট দেখাতো। সেটাই bug ছিল।

এখন (`winutil.rs`-এ নতুন):
- `DPI_SCALE: OnceLock<f32>`, `dpi_scale()` (`GetDpiForSystem()/96`, 0 হলে 1.0), `sx(v)` (round করে scale, negative font height-ও কাজ করে)।
- `ctl()` এখন x/y/w/h-কে `sx()` দিয়ে scale করে (main window + সব dialog একসঙ্গে; সব call site-এ literal/96-DPI মান)।
- `make_font()` height scale করে (সব font)।
- `app.rs`: `layout_dynamic` move_to-তে `sx(y)`, window SetWindowPos-এ `sx(WIN_W)`, `sx(WIN_H+shift)`; `create_progress`-এর ভেতরে sx(x/y/w/h); draw_crow-র সব coordinate sx(); separator sx(); progress font `sx(-12)`; `run()` CreateWindowExW-তে `sx(WIN_W)`, `sx(WIN_H)`।
- `dialogs.rs`: `open_dialog` w/h scale (`sx(w), sx(h)`) centre_over-এর আগে; tooltip-এর hardcoded scale 1.0 → `dpi_scale()`।
- `apply_saved_placement` saved physical rect ব্যবহার করে — scale করা হয়নি (ঠিক)। WM_GETMINMAXINFO নেই।

ফলে ব্যবহারকারীর PC-তে Windows নিজে scale করে window-কে ~950×1234-এ দেখাবে (Rufus-এর মতো) — app code-এ 406×611-ই থাকে।

**বাকি:** **WM_DPICHANGED re-layout এখনো TODO** — window অন্য monitor-এ drag করলে startup scale-ই থাকে। winutil comment-এ লেখা আছে। System DPI দিয়ে initial scale (window primary monitor-এ খোলে ধরে)।

---

## ৫. dialogs.rs — "Check for updates" dialog (doc 2.8 অনুযায়ী rewrite)

| জিনিস | আগে | পরে |
|---|---|---|
| Dialog size | 520×300 | **502×371** (287×198 DLU) |
| Dialog font | -15 | **-12** (Rufus 9pt; সব dialog-এ প্রযোজ্য — About/Hash/License ইত্যাদি) |
| Policy text box | — | EDIT (79,15,413,248), plain readonly multiline (About-এর style: `ES_LEFT\|ES_MULTILINE\|ES_READONLY\|ST_BORDER\|ST_VSCROLL`, tab stop নয়; RichEdit GUI-তে কোথাও নেই) |
| Settings groupbox | — | (79,272,289,86), title `update_settings_group` ("Settings" / "সেটিংস") |
| "Check for updates" label | 120px, কাটতো | (89,296,140,19), bold — Rufus rect (80 DLU = 140px) |
| Frequency combo | — | (233,296,116,120 dropdown) |
| "Include beta versions" label | — | (89,324,140,19), bold |
| Betas combo | — | (233,324,116,120) |
| Check-now groupbox | — | (368,272,124,86), title "" (খালি, Rufus অনুযায়ী) |
| Check Now button | — | (387,296,88,21) |
| Close button | — | **(387,324,88,21), ID_OK দিয়ে** (ID_CANCEL নয় — যাতে বিদ্যমান OK handler `collect_dialog_result` দিয়ে save করে; Rufus-এর মতো Close = save, window ✕/WM_CLOSE = discard; handler বদল হয়নি, caller logic অপরিবর্তিত) |
| Background | সাদা | WM_ERASEBKGND-এ theme bg_brush (dark হলে কালো, light হলে সাদা) |

**নতুন i18n key** (`i18n.rs`, EN+BN, `ALL_KEYS`-এ যোগ; বিদ্যমান string বদল হয়নি):
- `update_policy_text` — EN: "KalaBoot can check for new versions at kalaboot.org. The check downloads a small version file and compares it with the version you are running. No personal information is sent, and the check only runs as often as you choose below." / BN: "KalaBoot kalaboot.org থেকে নতুন সংস্করণ পরীক্ষা করতে পারে। এই পরীক্ষায় একটি ছোট সংস্করণ ফাইল ডাউনলোড করে বর্তমান সংস্করণের সঙ্গে তুলনা করা হয়। কোনো ব্যক্তিগত তথ্য পাঠানো হয় না, এবং নিচে নির্বাচিত সময় অনুযায়ীই শুধু পরীক্ষা চলে।"
- `update_settings_group` — EN "Settings" / BN "সেটিংস"।
- `update_frequency` = "Check for updates:" (colon সহ; Rufus-এ colon নেই), BN "আপডেট পরীক্ষা করুন:"।

**সত্য তথ্য:** `dialogs_ext.rs`-এ `check_for_updates()` শুধু `https://kalaboot.org/version.txt` download করে প্রথম line (latest version) তুলনা করে; কোনো personal data পাঠায় না; version file এখনো নেই (no release published) বলে check `CheckFailed` দেয়।

**Caveat:**
- Bengali label "আপডেট পরীক্ষা করুন:" (~170px) 140px label-এ কাটতে পারে — Rufus rect-ই রাখা হয়েছে (English ঠিকঠাক; আগের 120px/15px-এর চেয়ে অনেক ভালো)। Rufus dynamic resize করে, KalaBoot করে না।
- Icon (Rufus IDI_ICON (11,8,20,20)) বাদ — KalaBoot dialog-এ icon নেই (About-এও নেই), crow আঁকার handler নেই; policy box-এর বামে ~60px ফাঁকা strip থাকে।

---

## ৬. Figma space update — 950px frame, 9 screen

**File:** `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` + `space.json`

- Frame **950px** চওড়া (406×2.34), rect **2.34×** scale (Device combo 343×19 → ~803×44)। Frame label: **"100% = 406×611 px (232×326 DLU), shown at ~2.3× = user's display scale"**।
- **145টি exact replacement** (Python script, count assert-সহ): `--pad` 38→33, base font 17→28, heading 30→42, field height 54→44, START 60→44, progress 46→44, field radius 8→5, section gap 34→14, grid gap 22→98, button gap 14→37, checkbox 26→30, icon button 48→56, dialog padding/gap, warning dialog 580→787px, modal stage padding 36/40→49/54, hash row, danger panel — সব 2.34×-এ।
- Responsive (@media max-width:900px): `--pad` 20→24, font 16→20, crow 58×46→92×43, title 27→39, body gap 28→10, field font 15.5→20, progress txt 13.5→20।
- **Crow symbol redraw** (app crow অনুযায়ী): viewBox "0 0 100 80" → **"0 0 56 26"** (৪ জায়গা); body ellipse cx24 cy17 rx18 ry9, head ellipse cx40 cy7.5 rx8 ry7.5, beak M46 4 L56 8 L46 12 Z, tail M8 14 L0 6 L2 22 Z, eye circle cx40 cy6 r2 (fill `var(--bg,#2c2c2c)`)। পা (legs) ও wing highlight বাদ — app crow-র মতো। `.kb-head .crow` 86×68→**131×61**, `.dlg-head .crow` 38×30→**82×38**, `.crow-mini` 30×24→**39×18**।
- **Step 1 — no-device state** (Rufus 4.16 measured screenshot অনুযায়ী): Device select খালি (একটা empty option), Boot selection "Disk or ISO image (Please select)" (check badge নেই), Image option row বাদ, advanced sections collapsed (fmt-adv hidden), Volume label খালি, **START disabled (greyed)**, CANCEL→**CLOSE** (enabled), status bar **"0 devices found"**, log line "disk refresh finished: 0 device(s)"। JS wiring-ও বদলানো হয়েছে (`wireProgress` readyPath "0 devices found", cancelLabel "CLOSE") যাতে runtime-এ overwrite না হয়। Measured rect ×2 = Figma 2.34× rect: window 950×1092, Device (28,188,890,44), Boot (30,280,600,46), SELECT (730,280,188,46), Partition (28,318,404,48), Target (514,318,404,48), Volume (30,528,888,48), FS (30,618,402,50), Cluster (514,618,402,50), READY (30,864,890,48), START (516,954,188,48), CLOSE (730,952,188,50), Status bar (0,1040,950,50)। Figma flexbox-এ absolute position নয় — CSS gap/padding দিয়ে approximate match (measured rect ±5% error-সহ); frame height content-driven (collapsed বলে full 1430-র চেয়ে কম, ~1092-এর কাছাকাছি + header)।
- **Step 9 — About · credits dialog (নতুন):** standalone frame **1306×1039** (558×444 @100% × 2.34), `.frame-wrap.wide` দিয়ে; icon (44,35,82×38 — crow aspect ধরে রাখতে 82×89 box-এর বদলে 82×38, top 60), blurb (185,30,1097,470), copyrights (189,505,1093,400), License (189,948,206,54), OK (1037,948,206,54)। `.about-dlg`-এ `kb dark` class আছে বলে theme toggle (Black/White) বাকি ৮টা screen-এর সঙ্গে একসঙ্গে বদলায়।
- 8 → **9 screens** সর্বত্র: `<title>`, topbar, layers panel ("Step 9 — About · credits"), flow note, right-panel spec (Frame 950, padding 33, section gap 14, field 44, START 44, progress 44, base/heading 28/42), tokens export, copySpec, `space.json` description ("nine screens")।
- JS syntax যাচাই: `node --check` **পাস**।

### বাকি ৯টা dialog-ও একই scale-এ (doc section 2)
About 558×444→1306×1039, Hash 527×206→1233×482, License 586×399, Log 641×611, Notification 460×137, Selection 546×133 (বাড়ে), List 546×111 (বাড়ে), Update Policy 502×371, New Version 672×503। FIDO/WUE-র DLU নেই (`.rc`-তে IDD_FIDO/IDD_WUE নেই, code-এ dynamic তৈরি) — width frame ratio 950/700=1.357× দিয়ে approximate, internal measurement 2.34×। Checksum dialog modal হিসেবে stage width-এই থাকে (`.dialog.wide` 100% = 884; আসল 1233 নয়, কারণ 950 frame-এর ওপর modal; internal measurement 2.34×, SHA256 wrap হবে — Rufus-এও multiline)।

---

## ৭. About credits — KalaBoot-adapted text (app-এর About dialog-এর জন্য draft)

Rufus-এর আসল credits (`~/workspace/kalaboot/docs/rufus-about-credits.txt`) থেকে adapt করা। "Rufus icon by PC Unleashed" ও "UI redesign concept by Fahad Al-Riyami" লাইন KalaBoot crow logo / KalaBoot UI credits-এ বদলানো হয়েছে; বাকি third-party attribution রাখা হয়েছে (port-এ প্রযোজ্য)। কোনো ব্যক্তির নাম invent করা হয়নি। Figma Step 9-এ এই text-ই বসানো হয়েছে।

```
KalaBoot is a 1:1 port of Rufus by Pete Batard to Rust:
https://rufus.ie/
GNU General Public License (GPL) v3 or later

KalaBoot interface by the KalaBoot project:
https://kalaboot.org/
Rufus layout ported 1:1 under GPLv3, with the KalaBoot black theme and crow header

KalaBoot crow mark by the KalaBoot project:
https://kalaboot.org/

Additional icons courtesy of Axialis Software:
https://axialis.com/
CC BY-ND 4.0, when used as native resolution bitmaps

Boot record handling from ms-sys by Henrik Carlqvist:
http://ms-sys.sourceforge.net/
GNU General Public License (GPL) v2 or later

FreeDOS support from the FreeDOS project:
https://www.freedos.org/
GNU General Public License (GPL) v2 or later, with binary redistribution allowed

ISO extraction support from libcdio by Rocky Bernstein et al.:
https://www.gnu.org/software/libcdio
GNU General Public License (GPL) v3 or later

WIM image manipulation support from wimlib by Carl Thijssen and Eric Biggers:
https://wimlib.net
GNU General Public License (GPL) v3 or later

Syslinux support from Syslinux by H. Peter Anvin et al.:
https://syslinux.org/
GNU General Public License (GPL) v2 or later

Grub4DOS support from Grub4DOS by chenall, itself based on GRUB Legacy by the Free Software Foundation:
https://github.com/chenall/grub4dos
GNU General Public License (GPL) v2 or later

GRUB 2 support from GNU GRUB by the Free Software Foundation:
https://www.gnu.org/software/grub
GNU General Public License (GPL) v3 or later

ReactOS support & additional FAT and time-conversion handling by ReactOS:
https://www.reactos.org/
https://svn.reactos.org/reactos/trunk
GNU General Public License (GPL) v2 or later

Bad blocks testing and ext2/ext3 formatting from e2fsprogs by Theodore Ts'o et al.:
http://e2fsprogs.sourceforge.net/
GNU General Public License (GPL) v3 compatible

Large FAT32 volume formatting from fat32format by Tom Thornhill:
http://www.ridgecrop.demon.co.uk/index.htm?fat32format.htm
GNU General Public License (GPL) v2 or later

XML parsing support from ezxml by Aaron Voisine:
https://ezxml.sourceforge.net/
MIT license

fmifs.dll usage based on Formatx by Mark Russinovich:
https://svn.reactos.org/reactos/trunk/reactos/dll/win32/fmifs
Public Domain

Device enumeration based on TestUSBDriveEject.cpp by ahmd:
https://www.codeguru.com/forum/showthread.php?p=1951973
Public Domain

Handle search & process enumeration from System Informer by wj32 & dmex:
https://systeminformer.sourceforge.io/
GNU General Public License (GPL) v3 or later

Decompression support from BusyBox/Bled:
https://www.busybox.net/
https://github.com/pbatard/bled
GNU General Public License (GPL) v2 or later

USB vs HDD and additional functions calls derived from smartmontools:
https://sourceforge.net/projects/smartmontools
GNU General Public License (GPL) v2 or later

Partition and FS Type identification from GNU fdisk and GPT fdisk:
https://www.gnu.org/software/fdisk
https://www.rodsbooks.com/gdisk
https://salsa.debian.org/debian/gdisk
GNU General Public License (GPL) v2 or later

Speed/ETA computation from GNU wget:
https://www.gnu.org/software/wget
GNU General Public License (GPL) v3 or later

Additional bootloaders from KolibriOS:
https://kolibrios.org/
GNU General Public License (GPL) v2 or later

MD5 digest functions by Ron Rivest, Colin Plumb et al.
Public Domain

SHA1 digest functions from GnuPG:
https://www.gnupg.org/
GNU General Public License (GPL) v3 or later

SHA256 digest functions from 7-zip by Igor Pavlov and Crypto++ by Wei Dai:
https://7-zip.org/
https://github.com/weidai11/cryptopp/
Public Domain

SHA512 digest functions from libtomcrypt:
https://github.com/libtom/libtomcrypt
Public Domain

PE256 digest functions from U-Boot:
https://github.com/u-boot/u-boot
GNU General Public License (GPL) v2 or later

About and License dialogs inspired by WinSCP by Martin Prikryl
https://winscp.net/
GNU General Public License (GPL) v3 or later

Check for Update dialog inspired by TortoiseSVN & TortoiseGit
https://tortoisesvn.net/, https://tortoisegit.org/
GNU General Public License (GPL) v2 or later

Dark Mode support by ozone10
https://github.com/ozone10

Regular Expression parser from tiny-regex-c by Jim Huang (jserv):
https://github.com/jserv/cregex
BSD 2-Clause

All other references can be found in the source.
```

Blurb (About dialog-এর উপরের box, app-এর `about_info` থেকে):
> **KalaBoot 1.0.0**
> Bootable USB Creator — a free, open-source tool to create bootable USB drives. Released under the GNU General Public License v3.
>
> Copyright © 2026 KalaBoot contributors.
> Based on Rufus © 2011-2026 Pete Batard, GPLv3.
> https://kalaboot.org/

**Open question — Axialis line:** নির্দেশ অনুযায়ী রাখা হয়েছে, কিন্তু যাচাই: `kalaboot.rc`-তে কোনো icon/bitmap resource নেই (grep ফাঁকা) — port Axialis icon ship করে না। এই line app-এর About-এ রাখা হবে কিনা, সিদ্ধান্ত বাকি।

---

## ৮. যাচাইয়ের ফল (২০২৬-১২-২৪, এই turn-এ আবার চালানো)

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | **পাস** |
| `cargo clippy --workspace --all-targets -- -D warnings` (Linux) | **0 error** (winutil/app/dialogs cfg(windows) বলে Linux-এ check হয় না) |
| `cargo clippy --target x86_64-pc-windows-msvc --workspace --all-targets -- -D warnings` (CARGO_TARGET_DIR=~/workspace/.kb-winclippy) | **exit 0** — সতর্কবার্তা: "rc.exe failed; application manifest NOT embedded — comctl32 v6 subclass APIs may fail at runtime" (এই Linux box-এ rc.exe নেই বলে build-environment warning, clippy error নয়) |
| `cargo test -p kalaboot-windows --bin kalaboot` | **97 passed, 0 failed** (i18n coverage test নতুন key-সহ পাস) |
| Figma JS syntax (`node --check`) | **পাস** |

---

## ৯. কী বাকি থাকলো (সৎভাবে)

1. **আসল Windows-এ screenshot যাচাই বাকি** — এই fix-এর পর exe চালিয়ে main window + update dialog-এর screenshot দেখে মেলাতে হবে। এটা ছাড়া কাজ শেষ বলা যাবে না।
2. **WM_DPICHANGED re-layout TODO** — window অন্য monitor-এ drag করলে startup scale-ই থাকে।
3. **Approved .webp image নতুন size-এ আবার বানানো বাকি** (`kalaboot-final-ui-approved.webp` 1344×1728, `kalaboot-dark-mode.webp`, `kalaboot-white-mode.webp`) — নিজে media edit করা হয়নি।
4. **Axialis line প্রশ্ন** — app-এর About-এ রাখা হবে কিনা (উপরে §৭ দেখুন)।
5. **Bengali label clipping** — "আপডেট পরীক্ষা করুন:" (~170px) 140px label-এ কাটতে পারে; Rufus dynamic resize করে, KalaBoot করে না।
6. **Footer text truncation** — footer text (70 char) 378px-এ 12px font-এ কাটবে (~455px দরকার); string বদল নিষেধ, আগেও 524px-এ কাটতো।
7. **Dialog icon বাদ** — update dialog-এ Rufus-এর icon-এর জায়গায় ~60px ফাঁকা strip থাকে (KalaBoot dialog-এ icon নেই)।
8. **SetProcessDpiAwarenessContext static import** — Win10 1703+ লাগে; runtime loading-এ বদলানো বাকি (আগের known issue)।
9. **Figma space publish/sync বাকি** — source update করা হয়েছে, space-টি artifact tools দিয়ে ship করতে হবে (AGENTS.md অনুযায়ী `.space-build/` hand-edit নয়)।

---

## ১০. বদলানো file-গুলো (commit হয়নি)

- `crates/kalaboot-windows/src/app.rs` — geometry, crow, layout_dynamic, DPI scale (364 line বদল)
- `crates/kalaboot-windows/src/dialogs.rs` — WM_ERASEBKGND, update dialog rewrite (159 line বদল)
- `crates/kalaboot-windows/src/winutil.rs` — `dpi_scale()` / `sx()` (52 line বদল)
- `crates/kalaboot-windows/src/i18n.rs` — 2টি নতুন key EN+BN (12 line বদল)
- `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` — 950px rescale, crow redraw, Step 1 no-device, Step 9 About
- `~/workspace/ts-spaces/kalaboot-figma-ui/space.json` — description "nine screens"
- Reference doc: `~/workspace/kalaboot/docs/rufus-original-sizes.md` (DLU+px rect, section 6 measured screenshot)
- Credits source: `~/workspace/kalaboot/docs/rufus-about-credits.txt`
