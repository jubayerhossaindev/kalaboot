# KalaBoot UI/UX Video Analysis — আসল Rufus 4.16.2445

- **উৎস ভিডিও:** `~/workspace/user/media_library/video/48/48cd01c1b6f1ac66d3de59e528739c5115a7af831b07478742182055787e3b28.mp4` — ৩৪৯.৬ সেকেন্ড, ১৩৬৪×৭৬৮, ৩০fps
- **ফ্রেম:** `/tmp/kalaboot-video3/f_001.png` … `f_070.png` (প্রতি ৫ সেকেন্ডে ১টা, ১২৮০×৭২১) — ৭০টাই দেখা হয়েছে, গুরুত্বপূর্ণ জায়গা crop করে ২×–৪× zoom-এ যাচাই করা হয়েছে
- **রেকর্ডের তারিখ:** ২০২৬-১২-২৫, ব্যবহারকারীর PC (Windows 10 Pro x64, Build 19045.6456)
- **Rufus:** 4.16.2445 (Portable), dark mode
- **তুলনার ফাইল:** `image-7dc8d3bc.png` (নতুন KalaBoot exe, Win10 ISO, verifying 22.2%), `image-7d8ebc14.png` (পুরনো KalaBoot, size সমস্যার সময়ের)
- **রেফারেন্স ডক:** `~/workspace/kalaboot/docs/rufus-original-sizes.md`
- **নিয়ম:** শুধু পর্যবেক্ষণ; কোনো code বদলানো হয়নি

## ০. সবচেয়ে গুরুত্বপূর্ণ সংশোধন — টাস্ক ব্রিফের তিনটে ভুল

১. **ISO-টা Win11 23H2 নয়, Win11 25H2।** Boot combo, Checksums dialog-এর title (f_053), Log-এর "Using image: Win11_25H2_English_x64_v2.iso (7.9 GB)" এবং "Detected: Windows 11 ISO (Build 26200.8037)" — সব জায়গায় **Win11_25H2_English_x64_v2.iso**। Build 26200 মানেই 25H2। ব্রিফে লেখা "Win11_23H2" ভুল।
২. **ভিডিওতে কোনো USB লেখা হয়নি।** পুরো ৩৪৯ সেকেন্ডে একবারও USB device প্লাগ করা হয়নি ("0 devices found" পুরোটা সময়), START কখনো enable হয়নি, কোনো Warning dialog, লেখা, verify-after-write বা Done screen আসেনি। ব্রিফের "START enable → লেখা/verify/Done পর্যন্ত" — এই ভিডিওতে সেটা **নেই**। এই রিপোর্ট দিয়ে লেখা/verify/Done যাচাই করা যাবে না; সেটার জন্য আলাদা ভিডিও লাগবে।
৩. **প্রথম ISO-টা Win10।** ব্যবহারকারী প্রথমে `Win10_22H2_English_x64v1.iso` (৫.৭ GB) সিলেক্ট করেন, পরে বদলে `Win11_25H2_English_x64_v2.iso` (৭.৯ GB) নেন। Checksum হিসাব করা হয়েছে শুধু Win11 ISO-র (৩.২% → ৯৮.৩%)।

## ১. পুরো Flow Timeline (ফ্রেম নম্বর + ভিডিও সময়)

ফ্রেম `f_N`-এর সময় = (N−1)×৫ সেকেন্ড।

| ফ্রেম | সময় | যা ঘটল |
|---|---|---|
| f_001 | ০:০০ | File Explorer: `This PC > Downloads > Programs`, `rufus-4.16p.exe` (১,৯৩৯ KB, ১২/২৪/২০২৬ ৫:৫৬ PM) সিলেক্ট করা। ১৪টা item। পাশে `rufus-4.16.exe`, `kalaboot.exe`/`kalaboot_2.exe`/`kalaboot_3.exe` ও আছে |
| f_002 | ০:০৫ | **"Rufus update policy" prompt** — "Do you want to allow Rufus to check for application updates online?" (? icon; More information / Yes / No)। চালুর পর `rufus.ini` তৈরি হয়েছে (১৫টা item) |
| f_003 | ০:১০ | **ব্রাউজার:** rufus.ie/en/ — Download টেবিল (rufus-4.16.exe Standard ১.৯ MB, rufus-4.16p.exe Portable ১.৯ MB, x86 ১.৮ MB, ARM64 ৫.২ MB; Date 2026.11.17)। "More information"-এ ক্লিক করায় খুলেছে |
| f_004 | ০:১৫ | Desktop; update-policy prompt এখনো খোলা (মাঝখানে) |
| f_005–f_007 | ০:২০–০:৩০ | **"Update policy and settings" dialog** (প্রথমবার) — ডানদিকের groupbox **খালি** (Check Now / Close button নেই, §৩.২ দেখো)। f_007-এ কার্সর X-এ |
| f_008 | ০:৩৫ | আবার update-policy Yes/No prompt; কার্সর **Yes**-এ |
| f_009 | ০:৪০ | **মেইন উইন্ডো প্রথমবার** — "Rufus 4.16.2445 (Portable)", collapsed (advanced বন্ধ), কোনো ISO/device নেই। Device খালি, Boot: "Disk or ISO image (Please select)", START greyed, status bar "0 devices found", bar-এ "READY" |
| f_010 | ০:৪৫ | **Win10 ISO সিলেক্ট** — Boot: `Win10_22H2_English_x64v1.iso`, Image option: "Standard Windows installation", Volume label: **"CCCOMA_X64FRE_EN-US_DV9" (পুরো ২২ অক্ষর)**, status bar: "Using image: Win10_22H2_English_x64v1.iso", `#` বোতাম নীল ✓ |
| f_011 | ০:৫০ | একই অবস্থা; কার্সর নিচের toolbar icon-গুলোর উপর |
| f_012–f_013 | ০:৫৫–১:০০ | **About Rufus dialog** — Version 4.16 (Build 2445), Copyright © 2011-2026 Pete Batard, লিংক, Additional Copyrights scroll (f_013-এ স্ক্রল করা: "UI redesign concept by Fahad Al-Riyami" ইত্যাদি) |
| f_014 | ১:০৫ | **Rufus License dialog** — GPL লেখা মাঝখান থেকে স্ক্রল করা ("7. Additional Terms" দেখা যাচ্ছে), Close button |
| f_015 | ১:১০ | মেইন উইন্ডো; "Show advanced drive properties"-এর উপর tooltip: **"Toggle advanced options"** |
| f_016–f_017 | ১:১৫–১:২০ | **দুটো advanced section-ই খোলা** — উইন্ডো লম্বা হয়েছে; List USB Hard Drives / Quick format / Create extended label… দেখা যাচ্ছে। f_017-এ উইন্ডো উপরে টেনে নেওয়া (title bar স্ক্রিনের একদম উপরে) |
| f_018 | ১:২৫ | Drive advanced আবার বন্ধ; progress bar-এ **"No new version of Rufus was found"** (ব্যাকগ্রাউন্ড update check-এর ফল, ক্ষণস্থায়ী) |
| f_019 | ১:৩০ | দুটো advanced আবার খোলা; bar আবার "READY" (মেসেজ মিলিয়ে গেছে) |
| f_020 | ১:৩৫ | **ISO বদল: Win11_25H2** — Boot: `Win11_25H2_English_x64_v2.iso`, status bar বদলেছে; Volume label **একই** "CCCOMA_X64FRE_EN-US_DV9" (দুটো ISO-র PVD label একই) |
| f_021 | ১:৪০ | **"Update policy and settings" আবার** (ঘড়ি icon-এ ক্লিক) — এবার ডানদিকে **Check Now + Close button আছে** |
| f_022 | ১:৪৫ | About dialog আবার (স্ক্রল করা অবস্থায়) |
| f_023 | ১:৫০ | কার্সর **`#` বোতামে** (hover — চৌকো বোতাম, ভেতরে ✓ glyph) |
| f_024 | ১:৫৫ | **Checksum শুরু: "Computing image checksums: 3.2%"**, timer **00:00:04**, CLOSE → **CANCEL**, সব control dimmed/disabled |
| f_025–f_052 | ২:০০–৪:১৫ | Checksum চলছে: ৬.৬% → ৯.৯% → ১৩.৫% → ১৭.০% → ২০.৫% → ২৪.০% → ২৭.২% → ৩০.৬% → ৩৪.১% → ৩৭.৬% → ৪১.১% → **৪৪.৫%** → ৪৮.০% → ৫১.৫% → ৫৪.৭% → ৫৮.৪% → ৬১.৬% → ৬৪.৪% → ৬৭.৬% → ৭১.১% → ৭৪.৩% → ৭৭.৬% → ৮১.১% → ৮৪.৪% → ৮৭.৮% → ৯১.৩% → ৯৪.৮% → **৯৮.৩%** (timer ০০:০০:০৯ → ০০:০২:২৪)। গতি প্রায় **০.৭%/সেকেন্ড**, MB/s বা ETA কিছু দেখায় না |
| f_053 | ৪:২০ | **Checksums dialog** — MD5 / SHA1 / SHA256 ভ্যালু, SHA512-তে hint লেখা। পেছনে bar **পুরো সবুজ, "READY"**, timer থেমে আছে **00:02:26** |
| f_054 | ৪:২৫ | Checksums dialog বন্ধ; bar এখনো পুরো সবুজ READY; "Cluster size"-এর উপর tooltip |
| f_055–f_056 | ৪:৩০–৪:৩৫ | **Boot selection dropdown খোলা** — ১০টা item (Non bootable, Win11 ISO, MS-DOS, FreeDOS, Syslinux 4.07, Syslinux 6.04, ReactOS, Grub 2.16, Grub4DOS 0.4.6a, UEFI:NTFS); highlight Syslinux 6.04 → Grub4DOS 0.4.6a-তে সরে |
| f_057 | ৪:৪০ | Dropdown বন্ধ; Win11 ISO-ই সিলেক্টেড আছে |
| f_058 | ৪:৪৫ | কার্সর CLOSE বোতামে (hover highlight) |
| f_059–f_060 | ৪:৫০–৪:৫৫ | **Log window docked** (মেইন উইন্ডোর ডানে) — পুরো log (§৩.৬); f_060-এ স্ক্রল করা (Win11 analysis + hash লাইন) |
| f_061 | ৫:০০ | Update policy dialog আবার; কার্সর Close-এ |
| f_062 | ৫:০৫ | Log আবার; কার্সর log toolbar icon-এ |
| f_063 | ৫:১০ | **"Checking for Rufus updates..." ছোট popup** — "(i) No new version of Rufus was found."; মেইন bar-এও একই মেসেজ; Log-এ দ্বিতীয় update-check লাইন |
| f_064 | ৫:১৫ | Popup মিলিয়ে গেছে; policy dialog খোলা, কার্সর Check Now-এ; bar-এ এখনো "No new version..." |
| f_065–f_066 | ৫:২০–৫:২৫ | About dialog আবার (fade-in/out হতে দেখা যায় — f_065-এ আধা-স্বচ্ছ, f_066-এ বন্ধ হচ্ছে) |
| f_067 | ৫:৩০ | মেইন + Log; bar "READY" (সবুজ); Log-এ তৃতীয় update-check সেট |
| f_068–f_069 | ৫:৩৫–৫:৪০ | **ভাষার মেনু খোলা** (globe icon) — ৩০+ ভাষা (English, Arabic, Bulgarian, Chinese Simplified/Traditional, Croatian, Czech, Danish, Dutch, Finnish, French, German, Greek, Hebrew, Hungarian, Indonesian, Italian, Japanese, Korean, Latvian, Lithuanian, Malay, Norwegian, Persian, Polish, Portuguese Brazilian/Standard, Romanian, Russian, Serbian, Slovak, Slovenian, Spanish, Swedish, Thai, Turkish, Ukrainian…); দেখানো অংশে **বাংলা চোখে পড়েনি** |
| f_070 | ৫:৪৫ | **Rufus বন্ধ** — শুধু Explorer; `rufus.ini` আছে (১ KB, Configuration settings, ১২/২৫/২০২৬ ৪:১৬ PM)। ঘড়ি ৪:১৭ PM |

## ২. মেইন উইন্ডো — বিস্তারিত (collapsed ও expanded)

### ২.১ আকার ও অবস্থান (ফ্রেম থেকে মাপা, ±১০px)

- ভিডিও ফ্রেম ১২৮০×৭২১, আসল স্ক্রিন ১৩৬৪×৭৬৮ → স্কেল ×১.০৬৬।
- **Collapsed (f_009):** ≈ ৪৪৮×৪৮৫ ফ্রেম-px ≈ **৪৭৭×৫১৭ আসল px**। মাঝখানের চেয়ে একটু উপরে-ডানে (x ≈ ৪৪৮–৮৯৬, y ≈ ৬৫–৫৫০)।
- **Expanded, দুটো advanced খোলা (f_017):** ≈ ৪৪৮×৬৭৩ ফ্রেম-px ≈ **৪৭৭×৭১৭ আসল px** — ১৩৬৬×৭৬৮ স্ক্রিনে work area (~৭২৮px) প্রায় পুরোটা ভরে যায়, নিচে মাত্র ~১১px ফাঁকা থাকে। চওড়া বদলায় না, শুধু লম্বা হয়।
- তুলনা: `rufus-original-sizes.md` অনুযায়ী full dialog ২৩২×৩২৬ DLU = ৪০৬×৬১১ px @১০০% DPI; collapsed অবস্থা তার চেয়ে ছোট — এটাই runtime collapse-এর প্রমাণ।

### ২.২ Section ও control (collapsed, f_009 crop-zoom যাচাই)

- **Title bar:** "Rufus 4.16.2445 (Portable)" — ভার্সন title bar-এই লেখা। Minimize / Maximize / Close। কোনো in-window header/logo নেই।
- **"Drive Properties"** — বোল্ড সাদা লেখা, ডানে পাতলা ধূসর rule line (পুরো চওড়া strip নয়, শুধু লেখার ডানে একটা লাইন)।
- **Device** — label হালকা ধূসর; combo খালি, dark field, ডানে dropdown arrow। Combo-র ডান প্রান্তে **floppy-disk "Save" icon বোতাম** (f_016-এ স্পষ্ট)।
- **Boot selection** — combo-তে placeholder ধূসর লেখা: "Disk or ISO image (Please select)"। Combo-র ডানে **`#` বোতাম** (ছোট চৌকো, ভেতরে ✓ glyph — crop-zoom-এ নিশ্চিত) আর তার ডানে **SELECT split button** (বামে "SELECT" লেখা, ডানে উল্লম্ব দাগ + ▼ arrow — ISO ডাউনলোড মেনুর জন্য)। SELECT-এর উপর hover করলে tooltip: **"Click to select or download an image..."**।
- **Image option** — "Standard Windows installation" (ISO থাকলে; device না থাকলে combo disabled, লেখা ধূসর)।
- **Partition scheme / Target system** — device না থাকলে **খালি + disabled** (arrow-ও ফিকে)। দুটো একই row-তে, বাম/ডান কলাম।
- **"Show advanced drive properties"** — chevron **নিচে (˅)** + "Show…" (বন্ধ অবস্থা)। Hover-এ tooltip "Toggle advanced options"।
- **"Format Options"** — Drive Properties-এর মতো header + rule line।
- **Volume label** — edit খালি; device না থাকলে লেখা ধূসর/disabled চেহারা।
- **File system / Cluster size** — খালি + disabled।
- **"Show advanced format options"** — chevron নিচে (˅) + "Show…"।
- **"Status"** — **section header আছে** (বোল্ড + rule line)। এর নিচে progress bar।
- **Progress bar (idle)** — dark ধূসর খালি track, মাঝখানে সাদা "READY"। **খালি থাকে, সবুজ নয়।**
- **নিচের toolbar** — **৪টা নীল icon** (বাম থেকে: ভাষা/globe, ঘড়ি/update policy, sliders/settings, document/log)। কোনো "Test speed" বোতাম নেই।
- **START** — device/ISO শর্ত না মিললে **disabled (ধূসর লেখা)**; **CLOSE** enabled (সাদা লেখা, border)।
- **Status bar** — নিচে পুরো চওড়া strip, উপরে পাতলা divider line; বাম pane-এ "0 devices found", ডান pane **খালি** (timer শুধু operation চললে দেখায়); দুই pane-এর মাঝে উল্লম্ব divider।

### ২.৩ Expanded অবস্থা (f_016–f_017, crop-zoom যাচাই)

- Toggle-এর লেখা বদলে যায়: **"Hide advanced drive properties"** + chevron **উপরে (˄)**; "Hide advanced format options" + ˄।
- Drive advanced (৩টা checkbox): ☐ **List USB Hard Drives** (enabled), ☐ **Add fixes for old BIOSes (extra partition, align, etc.)** — **ধূসর/disabled** (device নেই বলে), ☐ **Enable runtime UEFI media validation** — **ধূসর/disabled**।
- Format advanced (৩টা checkbox + combo): ☑ **Quick format** (checked), ☑ **Create extended label and icon files** (checked), ☐ **Check device for bad blocks** (ধূসর/disabled) + ডানে **"1 pass"** combo (disabled, ধূসর)।
- "Hide advanced format options"-এর উপর focus rectangle দেখা যায় (কীবোর্ড focus)।
- ISO থাকলে: Boot combo-তে সাদা লেখায় ISO নাম; `#` বোতাম **নীল ✓** (enabled-এর চিহ্ন — "hash হিসাব হয়ে গেছে" নয়; hash হিসাব হয় শুধু `#` ক্লিক করলে, Log-এ প্রমাণ আছে)।
- Volume label edit-এ "CCCOMA_X64FRE_EN-US_DV9" — ধূসর লেখা (device না থাকায় edit disabled চেহারা)।

### ২.৪ Progress bar ও timer-এর আচরণ (সবচেয়ে গুরুত্বপূর্ণ নিয়মগুলো)

- **Idle:** bar খালি (dark), লেখা "READY" (সাদা, মাঝখানে)।
- **Checksum চলছে (f_024–f_052):** সবুজ fill বাম থেকে ডানে বাড়ে; লেখা বার-এর মাঝখানে সাদা: **"Computing image checksums: X%"** (এক দশমিক, যেমন ৩.২%, ৪৪.৫%)। Fill লেখার নিচ দিয়ে গেলেও লেখা সাদাই থাকে, পড়া যায়। **MB/s নেই, ETA নেই।**
- **গতি:** ~০.৭%/সেকেন্ড (৭.৯ GB ISO, মোট ~২ মিনিট ২৫ সেকেন্ড)। ৫ সেকেন্ডে ~৩.৪% করে বাড়ে, একদম নিয়মিত।
- **Timer (status bar ডান pane):** শুধু operation চললে দেখায়, `HH:MM:SS` (০০:০০:০৪ → ০০:০২:২৪)। Elapsed time গোনে, countdown নয়।
- **Checksum শেষে (f_053 থেকে):** bar **পুরো সবুজ ভরা থাকে**, লেখা "READY"; timer **০০:০২:২৬-এ থেমে থাকে**, ০০:০০:০০-তে ফেরে না। অর্থাৎ "READY" মানেই bar খালি নয় — আগের operation-এর fill থেকে যায়।
- **CLOSE → CANCEL:** operation চললে CLOSE বোতামের লেখা **CANCEL** হয়ে যায়; শেষ হলে আবার CLOSE। START পুরোটা সময় disabled থাকে (device নেই)।
- **Operation চললে:** Device/Boot/SELECT/`#`/সব combo **dimmed/disabled** দেখায়; `#` বোতাম ধূসর ✓-তে ফেরে।
- **Update-check মেসেজ ক্ষণস্থায়ী:** "No new version of Rufus was found" bar-এ দেখায় (f_018), কয়েক সেকেন্ড পর (বা পরের interaction-এ) আবার "READY" (f_019)। একই ঘটনা f_063–f_065-এ: popup + bar-এ মেসেজ, তারপর READY।

## ৩. প্রতিটা Dialog — বিস্তারিত

### ৩.১ "Rufus update policy" prompt (f_002, f_008) — IDD_NOTIFICATION

- ছোট dialog, মাঝখানে; title "Rufus update policy"; বামে নীল **?** icon (বৃত্তে প্রশ্নবোধক)।
- লেখা: "Do you want to allow Rufus to check for application updates online?"
- বোতাম এক row-তে: **More information** (বামে) | **Yes** | **No** (ডানে)। "Do not show this message again" checkbox এই prompt-এ **দেখা যায়নি** (ফ্রেমে নেই)।
- "More information" চাপলে ব্রাউজারে rufus.ie খোলে (f_003) **আর** Update policy and settings dialog খোলে (f_005)।

### ৩.২ "Update policy and settings" dialog (f_005–f_007, f_021, f_061, f_063–f_064) — IDD_UPDATE_POLICY

Crop-zoom (২×) যাচাই করা হয়েছে — দুই রকম খোলা অবস্থার মধ্যে **আসল পার্থক্য আছে**:

- **প্রথমবার (f_005, More information থেকে, মেইন উইন্ডো এখনো খোলেনি): ডানদিকের groupbox খালি — Check Now / Close বোতাম নেই।** শুধু বামদিকে Settings groupbox।
- **পরে (f_021, toolbar ঘড়ি icon থেকে, মেইন উইন্ডো খোলা): ডানদিকে "Check Now" (উপরে) + "Close" (নিচে) বোতাম আছে।**
- Title bar: USB icon + "Update policy and settings" + X। উপরে বামে USB stick icon।
- RichEdit লেখা (bold অংশসহ): **"Update Policy:"** — "If you choose to allow this program to check for application updates, you agree that the following information may be collected on our server(s): • Your operating system's architecture and version • The version of the application you use • Your IP address" — "For the purpose of generating private usage statistics, we may keep the information collected, **for at most a year**. However, we will not willingly disclose any of this individual data to third parties." — **"Update Process:"** — "Rufus does not install or run background services, therefore update checks are performed only when the main application is running. Internet access is of course required when checking for updates." লেখার শেষে text caret (|) দেখা যায় — RichEdit focused।
- Settings groupbox: "Check for updates" label + combo **"Daily (Default)"**; "Include beta versions" label + combo **"No"**। Label চওড়া — "Check for updates" পুরো আঁটে।
- Dialog dark theme-এই রেন্ডার হয় (সাদা নয়)।

### ৩.৩ About Rufus (f_012–f_013, f_022, f_065–f_066) — IDD_ABOUTBOX

- Title "About Rufus"; উপরে বামে USB icon।
- **"Rufus - The Reliable USB Formatting Utility"** (বোল্ড), "Version 4.16 (Build 2445)", "Copyright © 2011-2026 Pete Batard", নীল লিংক: https://rufus.ie, mailto:support@akeo.ie, "Report bugs or request enhancements at:" https://github.com/pbatard/rufus/issues।
- **"Additional Copyrights:"** — স্ক্রল করা যায় এমন বাক্স (ডানে scrollbar): "GNU General Public License (GPL) v2 or later", "FreeDOS support from the FreeDOS project: …", "ISO extraction support from libcdio by Rocky Bernstein et al.: …", "WIM image manipulation support from wimlib by Carl Thijssen and Eric Biggers: …", **"UI redesign concept by Fahad Al-Riyami — Used with kind authorization"**, "Rufus icon by PC Unleashed: Freeware", "Additional icons courtesy of Axialis Software: https://www.axialis.com/ CC BY-ND 4.0, when used as native resolution bitmaps", "Boot record handling from ms-sys by Henrik Carlqvist: …"।
- বোতাম: **License** (বামে নিচে) | **OK** (ডানে নিচে)। Dialog dark theme।
- f_065–f_066-এ dialog খোলা/বন্ধের সময় **fade (আধা-স্বচ্ছ) transition** দেখা যায়।

### ৩.৪ Rufus License (f_014) — IDD_LICENSE

- Title "Rufus License"; GPL লেখা স্ক্রল করা বাক্সে (ডানে scrollbar, thumb মাঝামাঝি)।
- দেখা যাওয়া অংশ: "…fixed term (regardless of how the transaction is characterized), the Corresponding Source conveyed under this section must be accompanied by the Installation Information. But this requirement does not apply if neither you nor any third party retains the ability to install modified object code on the User Product (for example, the work has been installed in ROM)." … "7. Additional Terms"।
- বোতাম: **Close** (ডানে নিচে)।

### ৩.৫ Checksums dialog (f_053, crop-zoom যাচাই) — IDD_HASH

- Title = ISO ফাইলের নাম: **"Win11_25H2_English_x64_v2.iso"**। মেইন উইন্ডোর উপর মাঝখানে বসে।
- **MD5:** `c16460573757f216b26414d089b353a2`
- **SHA1:** `dff95e2d7bb100c151a50a3331e56e15dc2a15f9`
- **SHA256:** `768984706b909479417b2366438909440f2967f1f05c6a9195ed2667254e465e3` (২ লাইনে wrap হয়)
- **SHA512:** বাক্সের ভেতরে ধূসর hint লেখা: **"Use <Alt>-<H> (in the main application window) to enable."** — SHA512 ডিফল্টে বন্ধ, Alt+H চাপলে চালু হয়।
- Label বামে ("MD5:", "SHA1:", "SHA256:", "SHA512:"), ভ্যালু readonly edit বাক্সে।
- বোতাম: **OK** (ডানে নিচে)।
- খেয়াল: hash-এর ভ্যালু Log-এও একইভাবে লেখা হয় ("Computing hash for 'E:\Windows 10 ISO\Win11_25H2_English_x64_v2.iso'..." তারপর MD5/SHA1/SHA256 লাইন)।

### ৩.৬ Log window (f_059–f_060, f_062, f_067) — IDD_LOG

- মেইন উইন্ডোর **ডানে dock করে** (মেইন উইন্ডো বামে সরে যায়)। Title "Log", X বোতাম।
- Monospace হালকা ধূসর লেখা, near-black ব্যাকগ্রাউন্ড; ডানে vertical scrollbar; নিচে ডানে **Clear | Save | Close** (Save-এ focus rectangle দেখা যায়)।
- পুরো log (f_059 crop থেকে হুবহু):

```
Rufus x64 v4.16.2445 (Portable)
Windows version: Windows 10 Pro x64 (Build 19045.6456)
Syslinux versions: 4.07/2013-07-25, 6.04/pre1
Grub versions: 0.4.6a, 2.16
System locale ID: 0x0409 (en-US)
Will use default UI locale 0x0409
SetNDTA: Successfully set NoDriveTypeAutorun to 0x0000009E
Localization set to 'en-US'
0 devices found
Found 5 additional UEFI revocation filters from remote SBAT
Found 4 active Secure Boot certificate entries from remote
Found 1 revoked Secure Boot certificate entries from remote
Scanning image...
ISO analysis:
  Image is a UDF image
Disk image analysis:
  Image does not have a Boot Marker
UEFI bootloaders analysis:
  • /bootmgr.efi*
  Signed by 'Microsoft Windows Production PCA 2011'
  SVN version 1.0 is lower than required minimum SVN version 11.0!
  WARNING: '/bootmgr.efi' has been revoked by Windows SVN
  • /efi/boot/bootx64.efi*
  Signed by 'Microsoft Windows Production PCA 2011'
  SVN version 1.0 is lower than required minimum SVN version 11.0!
  WARNING: '/efi/boot/bootx64.efi' has been revoked by Windows SVN
ISO label: 'CCCOMA_X64FRE_EN-US_DV9'
  Detected: Windows 10 ISO (Build 19041.2965)
  Size: 5.8 GB (Projected)
  Has a >4GB file
  Uses: EFI
  Uses: Bootmgr (BIOS and UEFI)
  Uses: Install.wim (version 0.1.13)
Using image: Win10_22H2_English_x64v1.iso (5.7 GB)
Checking for UEFI DBX updates...
Checking for Rufus updates...
Checking release channel...
No new release version found.
Scanning image...            <- Win11 ISO-র জন্য আবার
ISO analysis: ... (একই ধাঁচ)
  Detected: Windows 11 ISO (Build 26200.8037)
  Size: 8.0 GB (Projected)
  ...
Using image: Win11_25H2_English_x64_v2.iso (7.9 GB)
Computing hash for 'E:\Windows 10 ISO\Win11_25H2_English_x64_v2.iso'...
MD5: c16460573757f216b26414d089b353a2
SHA1: dff95e2d7bb100c151a50a3331e56e15dc2a15f9
SHA256: 768984706b909479417b2366438909440f2967f1f05c6a9195ed2667254e465e3
Checking for UEFI DBX updates...   <- Check Now চাপলে আবার
Checking for Rufus updates...
Checking release channel...
No new release version found.
```

- লক্ষণীয়: Win10 ISO-র জন্য **"Computing hash" লাইন নেই** (hash হিসাব হয়নি), Win11-র জন্য আছে — কারণ ব্যবহারকারী শুধু Win11-র সময় `#` চেপেছিলেন। ISO-গুলো `E:\Windows 10 ISO\` ফোল্ডারে থাকে।
- দুটো ISO-রই UEFI bootloader-এ **SVN revocation WARNING** আসে (bootmgr.efi / bootx64.efi, SVN 1.0 < 11.0) — Rufus এটা log-এ লেখে, কিন্তু UI-তে কোনো warning dialog দেখায় না।
- "Checking for UEFI DBX updates..." — Rufus স্টার্টআপে ও Check Now-এ DBX আপডেটও চেক করে।

### ৩.৭ "Checking for Rufus updates..." popup (f_063) — IDD_NOTIFICATION

- ছোট dialog, নীল (i) icon; লেখা: "Checking for Rufus updates..." (title-সদৃশ) + "No new version of Rufus was found."।
- Check Now চাপার পর আসে; পরের ফ্রেমে (৫ সেকেন্ড পর) আর নেই — নিজে মিলিয়ে যায় বা ক্লিকে বন্ধ হয় (ফ্রেম থেকে নিশ্চিত নয়)।

### ৩.৮ Boot selection dropdown (f_055–f_056)

- খোলা অবস্থায় dark list, নীল highlight; ১০টা item:
  `Non bootable`, `Win11_25H2_English_x64_v2.iso` (বর্তমান ISO-টাই একটা item), `MS-DOS`, `FreeDOS`, `Syslinux 4.07`, `Syslinux 6.04`, `ReactOS`, `Grub 2.16`, `Grub4DOS 0.4.6a`, `UEFI:NTFS`
- Dropdown Partition scheme row-কে ঢেকে ফেলে। Highlight কীবোর্ড/মাউসে সরে (Syslinux 6.04 → Grub4DOS 0.4.6a)। Esc/বাইরে ক্লিকে বন্ধ, ISO বদলায় না।

### ৩.৯ ভাষার মেনু (f_068–f_069)

- Globe icon-এ ক্লিক করলে **উপরের দিকে খোলে** (বোতাম নিচে বলে মেনু স্ক্রিনের উপর পর্যন্ত ওঠে), স্ক্রল করা যায় (ডানে scrollbar)।
- ক্রম: English (English) প্রথমে, তারপর Arabic, Bulgarian, Chinese Simplified, Chinese Traditional, Croatian, Czech, Danish, Dutch, Finnish, French, German, Greek, Hebrew, Hungarian, Indonesian, Italian, Japanese, Korean, Latvian, Lithuanian, Malay, Norwegian, Persian, Polish, Portuguese Brazilian, Portuguese Standard, Romanian, Russian, Serbian, Slovak, Slovenian, Spanish, Swedish, Thai, Turkish, Ukrainian… (নিচে আরও আছে, স্ক্রিনের বাইরে)।
- **দেখানো অংশে বাংলা (Bengali/বাংলা) নেই।** পুরো লিস্ট স্ক্রল করে দেখা হয়নি, তাই "Rufus-এ বাংলা নেই" বলা যাবে না — শুধু এই ভিডিওতে দেখা যায়নি।
- বর্তমান ভাষা (English)-র পাশে checkmark চিহ্ন আছে বলে মনে হয় (মেনুর নিচের প্রান্তে আংশিক দেখা গেছে, নিশ্চিত নয়)।

### ৩.১০ ব্রাউজার (f_003) — Rufus-এর অংশ নয়, কিন্তু flow-এর অংশ

- rufus.ie/en/ পেজ; "Download" সেকশন; Latest releases টেবিলে 4.16-এর ৪টা build (Standard/Portable/x86/ARM64)। এটা ব্যবহারকারী নিজে ব্রাউজারে দেখেছেন — Rufus-এর UI নয়।

## ৪. Rufus-এর আচরণের নিয়ম (সংক্ষেপে)

1. **প্রথম চালু:** `rufus.ini` তৈরি হয়; update-policy prompt আসে (Yes/No/More information)। Yes চাপলে মেইন উইন্ডো খোলে ও ব্যাকগ্রাউন্ডে update check চলে।
2. **ISO সিলেক্ট করলেই:** Boot combo-তে নাম, Image option "Standard Windows installation", Volume label-এ ISO-র **PVD label পুরোটা**, status bar-এ "Using image: <নাম>"। **Hash অটো হিসাব হয় না** — `#` চাপতে হয়।
3. **Device না থাকলে:** Partition/Target/File system/Cluster খালি + disabled; "Add fixes for old BIOSes" ও "Enable runtime UEFI media validation" disabled; START disabled। কিন্তু Quick format / Create extended label checkbox enabled থাকে।
4. **Advanced toggle:** লেখা ও chevron একসঙ্গে বদলায় — বন্ধ: "Show…" + ˅; খোলা: "Hide…" + ˄; উইন্ডোর উচ্চতা বদলায়, চওড়া বদলায় না।
5. **Checksum:** শুধু `#` ক্লিক করলে শুরু; লেখা "Computing image checksums: X%"; CLOSE→CANCEL; timer elapsed গোনে; শেষে bar পুরো সবুজ READY + timer থেমে থাকে; Checksums dialog-এ MD5/SHA1/SHA256, SHA512-তে Alt+H hint।
6. **Update check:** স্টার্টআপে একবার (log-এ ৩ লাইন) + Check Now-এ আবার; ফল bar-এ ক্ষণস্থায়ী মেসেজ হিসেবে দেখায়, তারপর READY।
7. **Log:** toolbar-এর document icon-এ dock/undock হয়; Clear/Save/Close।
8. **ভাষা:** globe icon-এ লম্বা মেনু, উপরের দিকে খোলে।

## ৫. KalaBoot-এর সঙ্গে পার্থক্যের তালিকা

Severity: **P0** = ভুল তথ্য/আচরণ (আগে ঠিক করা উচিত) · **P1** = চোখে পড়া দৃশ্যমান পার্থক্য · **P2** = ছোট পার্থক্য · **INTENDED** = ইচ্ছাকৃত (approved design) · **?** = এই ভিডিও/স্ক্রিনশট দিয়ে যাচাই করা যায়নি।

### P0 — ভুল তথ্য / ভুল আচরণ

| # | পার্থক্য | প্রমাণ |
|---|---|---|
| D-01 | **Volume label ১১ অক্ষরে কাটা:** KalaBoot (7dc8d3bc) দেখায় "CCCOMA_X64F"; Rufus দেখায় পুরো **"CCCOMA_X64FRE_EN-US_DV9"** (২২ অক্ষর, f_010/f_016/f_020)। Edit field-এ পুরো label আঁটে — Rufus কাটে না | f_010, f_016; image-7dc8d3bc |
| D-02 | **Checksum অটো-স্টার্ট:** KalaBoot ISO সিলেক্ট করলেই SHA-256 verify শুরু করে (7dc8d3bc-তে "Verifying… 22.2%")। Rufus ISO সিলেক্ট করলে hash হিসাব করে না — `#` চাপলে শুরু হয় (f_010-এ `#` নীল হলেও Log-এ Win10-র "Computing hash" লাইন নেই; f_023–f_024-এ `#` চাপার পরেই শুরু) | f_010, f_023, f_024, f_059 |
| D-03 | **Checksum-এর লেখা আলাদা:** Rufus: bar-এর ভেতরে **"Computing image checksums: X%"**। KalaBoot: bar-এর ভেতরে "Verifying SHA-256... X%" + আলাদা লাইনে "SHA-256: Verifying... X% • 59 MB/s • ETA 00:01:20"। Rufus checksum-এ **MB/s বা ETA কিছু দেখায় না** | f_024–f_052; image-7dc8d3bc |
| D-04 | **Device ছাড়া combo-তে ভ্যালু ভরা:** Rufus-এ device না থাকলে Partition scheme / Target system / File system / Cluster size **খালি + disabled** (f_009/f_016)। KalaBoot-এ device ছাড়াই MBR + "BIOS (or UEFI-CSM)" + FAT32 (7dc8d3bc) বা GPT + "UEFI (non-CSM)" + NTFS (7d8ebc14) ভরা থাকে — Rufus-এর নিয়ম ভাঙে | f_009, f_016; দুটো KalaBoot স্ক্রিনশট |
| D-05 | **Idle READY bar ভরা:** Rufus idle-তে bar **খালি (dark)** + "READY" (f_009)। KalaBoot idle-তে bar **পুরো সবুজ** + "READY" (image-7d8ebc14)। Rufus-এ bar পুরো সবুজ হয় শুধু checksum-এর পরে (f_053) | f_009, f_053; image-7d8ebc14 |

### P1 — চোখে পড়া দৃশ্যমান পার্থক্য

| # | পার্থক্য | প্রমাণ |
|---|---|---|
| D-06 | **"Status" section header নেই:** Rufus-এ "Status" বোল্ড header + rule line আছে (f_009–f_070 সব ফ্রেম)। KalaBoot-এর দুটো স্ক্রিনশটেই Status header নেই; তার বদলে "SHA-256: …" লাইন | f_009; image-7dc8d3bc, image-7d8ebc14 |
| D-07 | **`#` (hash) বোতাম নেই:** Rufus-এ Boot combo ও SELECT-এর মাঝে চৌকো ✓ বোতাম (disabled-এ ধূসর, ISO থাকলে নীল; f_009/f_010 crop-zoom)। KalaBoot-এ ওই জায়গা ফাঁকা — hash দেখার/চালানোর কোনো বোতাম নেই | f_009, f_010, f_023 |
| D-08 | **SELECT split button নয়:** Rufus-এর SELECT-এর ডানে ▼ dropdown অংশ আছে (ISO ডাউনলোড মেনু)। KalaBoot-এর SELECT সাধারণ বোতাম, ▼ নেই | f_009 crop; দুটো KalaBoot স্ক্রিনশট |
| D-09 | **CLOSE-এর বদলে CANCEL (idle-তে):** Rufus idle-তে CLOSE দেখায়; CANCEL শুধু operation চললে (f_024)। KalaBoot idle-তে (কোনো ISO নেই) **CANCEL** দেখায় (image-7d8ebc14) | f_009, f_024; image-7d8ebc14 |
| D-10 | **Status bar:** Rufus দুই pane — বামে "0 devices found", ডানে timer (শুধু operation-এ)। KalaBoot এক লাইনে **"0 device(s) found • 00:00:00"** — "device(s)" বানান আলাদা, idle-তেও timer 00:00:00 দেখায় | f_009, f_024; image-7d8ebc14 |
| D-11 | **Toolbar icon ৫টা + "Test speed":** Rufus-এ ৪টা icon (ভাষা, ঘড়ি, sliders, log), আর কিছু নেই। KalaBoot-এ ৫টা icon + **"Test speed" বোতাম** — Rufus-এ নেই এমন UI | f_009; image-7dc8d3bc, image-7d8ebc14 |
| D-12 | **Advanced toggle-এর chevron উল্টো:** Rufus বন্ধ অবস্থায় **˅ + "Show…"**, খোলা অবস্থায় **˄ + "Hide…"**। KalaBoot বন্ধ অবস্থাতেও **^ + "Show advanced drive properties"** দেখায় (image-7dc8d3bc, 7d8ebc14) — chevron দিক ভুল। ("Hide advanced format options"-এর ^ ঠিক আছে, কারণ ওটা খোলা) | f_009, f_015, f_016; দুটো KalaBoot স্ক্রিনশট |
| D-13 | **"Bad blocks: 1 pass":** Rufus-এ শুধু **"1 pass"** (f_016)। KalaBoot-এ "Bad blocks: 1 pass" (7dc8d3bc) | f_016; image-7dc8d3bc |
| D-14 | **দ্বিতীয় খালি bar:** image-7dc8d3bc-তে সবুজ progress bar-এর নিচে আরেকটা খালি dark bar/field দেখা যায়। Rufus-এ Status-এর নিচে একটাই bar | image-7dc8d3bc; f_009 |
| D-15 | **"Standard installation" বনাম "Standard Windows installation":** Rufus ISO থাকলে "Standard Windows installation" (f_010)। KalaBoot Win10 ISO থাকলে **"Standard installation"** (7dc8d3bc)। তবে পুরনো স্ক্রিনশটে (7d8ebc14, ISO নেই) KalaBoot-এও "Standard Windows installation" ছিল — build/অবস্থা ভেদে বদলায় কি না যাচাই দরকার | f_010; image-7dc8d3bc, image-7d8ebc14 |
| D-16 | **Update-policy dialog (প্রথমবার):** Rufus-এ প্রথমবার খুললে ডানদিকের groupbox **খালি** — Check Now / Close বোতাম থাকে না (f_005 crop-zoom)। KalaBoot-এর dialog-এ প্রথমবারেও বোতাম থাকে কি না — মেলাতে হবে | f_005 বনাম f_021 |
| D-17 | **Section header-এর স্টাইল:** Rufus-এ header শুধু বোল্ড লেখা + ডানে পাতলা rule line। KalaBoot-এ header-এর পেছনে পুরো চওড়া dark strip/bar দেখা যায় ("Drive Properties"/"Format Options") | f_009 crop; দুটো KalaBoot স্ক্রিনশট |

### P2 — ছোট পার্থক্য / যাচাই করার বিষয়

| # | পার্থক্য | প্রমাণ |
|---|---|---|
| D-18 | **"No new version…" ক্ষণস্থায়ী মেসেজ:** Rufus update check-এর ফল bar-এ দেখিয়ে কয়েক সেকেন্ড পর READY-তে ফেরে (f_018→f_019, f_063→f_065)। KalaBoot-এ এই আচরণ আছে কি? | f_018, f_019, f_063–f_065 |
| D-19 | **Checksum-শেষে bar সবুজ + timer থেমে থাকা:** Rufus checksum-এর পর bar পুরো সবুজ READY থাকে, timer 00:02:26-এ থেমে থাকে (f_053–f_054)। KalaBoot verify-শেষে কী দেখায় — মেলাতে হবে | f_053, f_054 |
| D-20 | **SHA512 hint:** Rufus Checksums dialog-এ SHA512 বাক্সে "Use <Alt>-<H> (in the main application window) to enable." (f_053)। KalaBoot-এর checksum dialog-এ এই hint / Alt+H আছে কি? | f_053 |
| D-21 | **Disabled checkbox greying:** Rufus-এ device ছাড়া "Add fixes for old BIOSes" ও "Enable runtime UEFI media validation" ধূসর/disabled (f_016)। KalaBoot-এ এই দুটো checkbox-এর state কী — মেলাতে হবে | f_016 |
| D-22 | **Tooltip:** Rufus-এ "Click to select or download an image..." (SELECT), "Toggle advanced options" (advanced toggle), "Cluster size" (f_009/f_015/f_054)। KalaBoot-এ tooltip আছে কি? | f_009, f_015, f_054 |
| D-23 | **Device combo-র Save icon:** Rufus-এ Device combo-র ডান প্রান্তে floppy-disk icon বোতাম (f_016)। KalaBoot-এ আছে কি? | f_016 |
| D-24 | **ভাষার মেনু:** Rufus-এ globe icon-এ ৩০+ ভাষার মেনু, উপরের দিকে খোলে (f_068–f_069)। KalaBoot-এ ভাষা বদলের মেনু আছে কি? (দেখানো অংশে বাংলা নেই) | f_068, f_069 |
| D-25 | **Log docking:** Rufus-এ Log মেইন উইন্ডোর ডানে dock হয়, Clear/Save/Close (f_059)। KalaBoot-এ log কীভাবে দেখায় — মেলাতে হবে | f_059–f_060 |
| D-26 | **About dialog:** Rufus-এ Version/Copyright/লিংক/Additional Copyrights (Fahad Al-Riyami, PC Unleashed, Axialis, ms-sys…) + License বোতাম (f_012–f_013)। KalaBoot About-এর content মেলাতে হবে (KalaBoot-এর নিজের credit/GPL নোট থাকা উচিত) | f_012, f_013 |
| D-27 | **Operation চললে control disable:** Rufus checksum চললে সব control dimmed + SELECT/`#` disabled + CLOSE→CANCEL (f_024–f_052)। KalaBoot verify চলার সময় (7dc8d3bc) SELECT/CLOSE-এর state কেমন — স্ক্রিনশট crop করা বলে দেখা যায়নি | f_024; image-7dc8d3bc (নিচে crop) |
| D-28 | **উইন্ডোর আকার:** Rufus collapsed ≈ ৪৭৭×৫১৭, expanded ≈ ৪৭৭×৭১৭ (আসল px, এই PC-তে)। KalaBoot 99534a5-এর ৪২২×৭১৬-এর সঙ্গে DPI/scale হিসাব করে মেলাতে হবে — চওড়ায় ~৫৫px পার্থক্য দেখা যাচ্ছে (Rufus চওড়া) | §২.১ |

### INTENDED — ইচ্ছাকৃত পার্থক্য (ভুল নয়, কিন্তু লিখে রাখা)

| # | পার্থক্য | মন্তব্য |
|---|---|---|
| D-29 | **KalaBoot header (কাক + "KalaBoot / Bootable USB Creator" + v1.0.0):** Rufus-এর মেইন উইন্ডোতে এমন header নেই; ভার্সন title bar-এ লেখা ("Rufus 4.16.2445 (Portable)")। KalaBoot-এর header approved design অনুযায়ী — রাখা উচিত, তবে ভার্সন title bar-এ না header-এ — এটা সিদ্ধান্তের বিষয় | f_009; image-7dc8d3bc |
| D-30 | **KalaBoot-এর "SHA-256: …" লাইন:** Rufus-এ নেই; KalaBoot verify-র MB/s + ETA দেখায় (Rufus দেখায় না)। এটা Rufus-এর চেয়ে **বেশি তথ্য** দেয় — রাখা না রাখা সিদ্ধান্তের বিষয়, তবে "Status" header-এর বদলে নয়, তার সঙ্গে থাকা উচিত | f_024; image-7dc8d3bc |

### ? — এই ভিডিও দিয়ে যাচাই করা যায়নি (পরের ধাপের জন্য)

- **START → Warning dialog → লেখা → verify-after-write → Done:** ভিডিওতে নেই (device ছিল না)। Rufus-এর WARNING dialog (IDD_NOTIFICATION), "Do not show this message again" checkbox, লেখার সময় progress লেখা/গতি, শেষে "READY" বা Done — আলাদা ভিডিও লাগবে।
- **Windows User Experience (WUE) dialog, ISO ডাউনলোড dialog, "Wrong disk" warning:** ভিডিওতে আসেনি।
- **Log window-এর Save/Clear-এর কাজ, ভাষা বদলালে UI বদলায় কি না:** ভিডিওতে চাপা/বদলানো হয়নি।
- **KalaBoot-এর নিচের অংশ (7dc8d3bc crop করা):** START/CLOSE বোতাম ও status bar ওই স্ক্রিনশটে দেখা যায়নি — নতুন পূর্ণ স্ক্রিনশট লাগবে।

## ৬. যাচাই করা হয়েছে (আগে জানা দাবিগুলো)

| দাবি | ফল |
|---|---|
| Rufus-এ "Status" section header আছে | ✅ সত্য — সব ফ্রেমে আছে (f_009–f_070) |
| Checksum লেখা "Computing image checksums: X%" | ✅ সত্য — f_024–f_052, এক দশমিক, MB/s/ETA ছাড়া |
| Volume label পুরোটা "CCCOMA_X64FRE_EN-US_DV9" | ✅ সত্য — ২২ অক্ষর, Win10 ও Win11 দুটো ISO-তেই একই (f_010, f_016, f_020) |
| Status bar-এ "Using image: … \| 00:00:04" | ✅ আংশিক সত্য — বামে "Using image: Win11_25H2_English_x64_v2.iso", ডানে timer 00:00:04 (f_024); কিন্তু ISO-টা 25H2, 23H2 নয় |
| KalaBoot volume label ১১ অক্ষরে কাটে | ✅ সত্য — "CCCOMA_X64F" (image-7dc8d3bc) |
| KalaBoot-এ "Verifying SHA-256... X%" | ✅ সত্য — image-7dc8d3bc |
| Update dialog-এ "Check for" কাটা যাওয়া | ⚠️ এই ভিডিওর Rufus dialog-এ label পুরো আঁটে ("Check for updates", f_005/f_021 crop) — KalaBoot-এর পুরনো bug-এর সঙ্গে সরাসরি তুলনা এই ভিডিও দিয়ে হয় না |
| Rufus dialog ২৩২×৩২৬ DLU | ✅ আকারের সঙ্গে সামঞ্জস্যপূর্ণ — collapsed ≈ ৪৭৭×৫১৭ আসল px, expanded ≈ ৪৭৭×৭১৭ (এই PC-র DPI-তে) |

## ৭. পরের ধাপের জন্য নোট (কোড বদলের এজেন্টদের জন্য নয়, যাচাইয়ের জন্য)

1. D-01 (volume label truncate) ও D-04 (device ছাড়া combo ভরা) — দুটোই ব্যবহারকারী চোখে দেখবে এমন ভুল; সবার আগে।
2. D-02/D-03 (checksum অটো-স্টার্ট + লেখা) — আচরণের পার্থক্য; 1:1 port-এর নিয়মে Rufus-এর মতো `#` ক্লিকে শুরু হওয়া উচিত, নাকি KalaBoot-এর অটো-verify ইচ্ছাকৃত — সিদ্ধান্ত লাগবে।
3. D-05/D-06/D-09/D-10 (READY bar, Status header, CANCEL, status bar) — একসঙ্গে ঠিক করা যায়, সবই নিচের অংশের।
4. D-12 (chevron উল্টো) — ছোট কিন্তু চোখে পড়ে।
5. লেখা/verify/Done যাচাইয়ের জন্য USB লাগানো অবস্থার নতুন ভিডিও লাগবে — এই রিপোর্ট সেটা কভার করে না।
6. image-7dc8d3bc crop করা — START/CLOSE/status bar দেখা যায়নি; KalaBoot-এর পূর্ণ স্ক্রিনশট (footer সহ) লাগবে D-27 মেলাতে।

---
*রিপোর্ট: Video Analysis agent — ৭০/৭০ ফ্রেম দেখা হয়েছে। কোনো code বদলানো হয়নি, Figma ছোঁয়া হয়নি।*
