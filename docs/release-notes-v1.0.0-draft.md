# KalaBoot v1.0.0 — Release Notes (DRAFT)

> **⚠️ DRAFT — প্রকাশ হয়নি (NOT RELEASED)**
>
> এই নথিটি একটি **খসড়া মাত্র**। KalaBoot v1.0.0 এখনো প্রকাশ হয়নি।
> প্রকাশ করতে ব্যবহারকারীর অনুমোদন লাগবে — **gate G82**।
> এই ফাইল লেখা, GitHub-এ commit করা, বা কোথাও share করা মানেই প্রকাশ নয়।
> **কিছুই publish করবেন না** — যতক্ষণ না ব্যবহারকারী G82-তে "হ্যাঁ" বলেন।
>
> তারিখ: 2026-12-24 (ধাপ ৩-এ হালনাগাদ) | Workspace version এখনো `0.1.0`
> (লক্ষণীয় অসঙ্গতি: `kalaboot-windows` crate-এর version `1.0.0`, workspace-এর
> `0.1.0` — G82-র আগে এক করতে হবে) | Target version: `1.0.0`

---

## KalaBoot v1.0.0 — Bootable USB Creator

**KalaBoot** — Rufus-এর মতো bootable USB টুল, সম্পূর্ণ Rust-এ লেখা।
ISO/disk image থেকে bootable USB বানায় — ৩ ক্লিকে, নিরাপদে, ছোট আর হালকা।

- **এক লাইনে:** Rufus-এর গতি ও নিয়ন্ত্রণ + balenaEtcher-এর সহজতা + কারও চেয়ে
  ভালো নিরাপত্তা — একটা ছোট, হালকা, native, কালো-থিমের অ্যাপে, সম্পূর্ণ free।
- **লাইসেন্স:** GNU GPLv3 — open source, source code প্রকাশিত।
  KalaBoot হলো Rufus-এর (Copyright Pete Batard, GPLv3) Rust-এ port।
  Rufus-এর মূল লেখক ও GPLv3-এর কৃতিত্ব (attribution) `NOTICE`-এ আছে।

---

## কী আছে v1.0.0-তে

### ৩-ক্লিক Auto Mode

1. USB লাগান → KalaBoot খুলুন।
2. **SELECT** — ISO বাছুন। Partition scheme (GPT/MBR), Target system
   (UEFI/BIOS), File system (FAT32/NTFS) নিজে থেকে ঠিক হয়ে যাবে।
3. **START** — WARNING dialog-এ OK করুন। লেখা শেষ হলে **CLOSE**।

### নিরাপত্তা — সবচেয়ে আগে

- **System disk কখনো তালিকায় নয়।** OS যে ডিস্কে আছে, বা non-removable disk —
  সেখানে লেখা সম্পূর্ণ আটকানো (blocklist)। ভুল করে বাছলেও লাল danger panel
  (`BLOCKED — SYSTEM DISK`) + START disabled।
- **ISO SHA-256 verify — লেখার আগে ও পরে।** ISO বাছলেই SHA-256 গণনা শুরু;
  PASS না হলে START disabled। লেখার পর আবার পড়ে মেলানো হয়।
- **Double-confirm:** লেখার আগে WARNING dialog — "ALL DATA WILL BE
  DESTROYED" + ডিস্কের নাম, size, serial দেখানো হয়। CLI-তে `--yes` লাগবেই।
- **Bad-block check:** 1 pass option (default off) — খারাপ সেক্টর ও
  fake-capacity drive ধরা যায়।

### যা লিখতে পারে

- **ISO:** Windows 11/10, Ubuntu, Debian, Linux Live — এক ISO, এক USB।
- **Boot:** GPT + UEFI (non-CSM) ও MBR + BIOS — Auto Mode-এ ISO দেখে ঠিক হয়।
- **Format:** FAT32 (native Rust) + NTFS (OS format path / UEFI:NTFS split)।
- **বড় Windows ISO:** install.wim ৪ GB-র বেশি হলেও NTFS-এ লেখা যায়;
  FAT32 বাছলে 4 GB সীমা সম্পর্কে সতর্কতা দেখানো হয়।
- **Windows 11 bypass (opt-in, warned):** Windows User Experience dialog-এ
  ৬টি option — TPM 2.0 / Secure Boot / 4 GB RAM শর্ত সরানো, online Microsoft
  account ছাড়া local account, regional option, data collection বন্ধ,
  BitLocker auto-encryption বন্ধ। **সতর্কতা:** এটা Microsoft-এর "unsupported"
  install — update-এর নিশ্চয়তা নেই। CPU-র POPCNT/SSE4.2 শর্ত (Windows 11
  24H2+) bypass করা যায় না — Rufus-ও পারে না।

### UI

- Rufus layout same-to-same — Drive Properties, Device, Boot selection,
  Image option, Partition scheme, Target system, Format Options, Volume label,
  File system, Cluster size, Quick format, Status, START/CANCEL, log।
- **কালো থিম (Black theme)** + White Mode — theme default system-based,
  ব্যবহারকারী override করতে পারে।
- সাদা কাকের লোগো, লম্বা window, আয়তাকার সবুজ progress bar
  (%, MB/s, বাকি সময়, বর্তমান ফাইলের নাম)।
- সবুজ `#0B6E2F` + সাদা লেখা (6.39:1, WCAG 2.2 AA পাস)।
- **ভাষা:** বাংলা + ইংরেজি।

### ছোট আর হালকা (লক্ষ্য)

- Install/download **<১০ MB** (লক্ষ্য), চলার সময় memory **<১০০ MB** (লক্ষ্য)।
- Portable single `.exe` — install লাগে না।
- Native Rust GUI — কোনো web UI, Tauri, Electron নয়।

### CLI

```sh
kalaboot list                  # disk-এর তালিকা
kalaboot analyse <iso>         # ISO analyse + SHA-256
kalaboot write <iso> <disk> --yes   # DD write (সব ডেটা মুছে যাবে)
```

---

## ডাউনলোড (প্রকাশের পর — এখনো নয়)

> **এই অংশটি প্রকাশের সময় পূরণ করতে হবে। এখন কোনো download link নেই।**

- **Windows:** portable `.exe` — GitHub Releases থেকে (free)।
- **System requirement:** Windows 8+ (সঠিক minimum Phase 14-এর সিদ্ধান্ত
  অনুযায়ী — G82-র আগে নিশ্চিত করতে হবে)।
- **macOS / Linux:** v1.0-তে নেই — পরে আসবে (Phase 85–89)।
- **Signing সম্পর্কে সতর্কতা (আগে থেকে জানানো):** paid code-signing
  certificate কেনা হয়নি (বাজেট ০)। তাই Windows SmartScreen প্রথমবার
  সতর্কতা দেখাতে পারে। Self-sign + GitHub Artifact Attestations দিয়ে
  যাচাই করা যাবে — ডাউনলোড পাতায় এর ব্যাখ্যা থাকবে।

---

## যা v1.0-তে নেই

- ISO download, multi-boot (এক USB-তে অনেক ISO), Windows To Go,
  DOS bootable, Syslinux/GRUB, persistent Linux partition,
  drive-to-image (VHD/VHDX/FFU), exFAT/UDF/ReFS/ext2/3/4 format।
- macOS/Linux host — পরে আসবে।
- কোনো paid feature / paywall নেই — সব free।

---

## Known Issues (প্রকাশের আগে যাচাই করতে হবে)

এই তালিকাটি খসড়া — G82-র আগে হালনাগাদ করতে হবে:

1. **Port fidelity audit (AC-10) — শেষ (2026-12-24, ধাপ ২):** `docs/port-fidelity-audit.md`।
   Rufus-এর ৩০টি top-level `.c` ফাইলের মধ্যে ১টি পুরো ported, ১৬টি আংশিক,
   ১৩টি port হয়নি (ডাউনলোড/আপডেট, DOS/ext4/Syslinux/VHD, Secure Boot যাচাই,
   S.M.A.R.T. — v1.0-র scope-এর বাইরে বলে ইচ্ছাকৃত বাদ)। মূল পথ
   (disk → ISO → format → write → verify) port হয়েছে।
2. **আকার/মেমরি/গতির চূড়ান্ত মাপ বাকি** — `<১০ MB` ও `<১০০ MB` লক্ষ্য;
   Linux release binary (এই VM-এ): GUI 360 KB, CLI 884 KB — কিন্তু এগুলো
   Linux binary; **Windows `.exe`-র আসল আকার এখনো মাপা হয়নি** (GitHub
   windows runner-এ build হলে মাপা হবে — workflow-তে 10 MB check আছে)।
   মেমরি/গতির মাপও Windows-এ বাকি।
3. **নাম/trademark যাচাই বাকি** — "KalaBoot" নাম প্রকাশের আগে আবার যাচাই
   করতে হবে (Phase 4, R5)।
4. **Secure Boot:** 2011 Microsoft cert 2026-এ expire — পুরনো ISO-তে বুট
   সমস্যা হতে পারে; ISO-র নিজের signed bootloader ব্যবহার করা হয়।
5. **Signing:** SmartScreen সতর্কতা আসতে পারে (উপরে দেখুন)। পদ্ধতি লেখা
   আছে — `docs/g72-signing-procedure.md` (self-sign + Artifact Attestations)।
6. **CI/SBOM স্থিতি (2026-12-24, ধাপ ৩):** `cargo test` ৮৩ পাস, fmt/clippy
   পাস; SBOM তৈরি (`docs/sbom.md`, CycloneDX JSON — ৮২ প্যাকেজ); কিন্তু
   GitHub Actions workflow এখনো চলেনি (repo push হয়নি) — CI **untested**;
   `cargo audit` স্থানীয়ভাবে চালানো যায়নি (cargo-audit ইনস্টল নেই)।
7. **প্রথম real-disk write ও boot E2E বাকি** — পদ্ধতি লেখা আছে
   (`docs/g46-vm-test-procedure.md`); QEMU+OVMF VM-এ করতে হবে, G46
   অনুমোদনের পর।

---

## ধন্যবাদ ও কৃতিত্ব

- **Rufus** — Pete Batard ও contributors (GPLv3) — KalaBoot Rufus-এর port।
- KalaBoot Contributors — GPLv3-এর অধীনে open source।
- পূর্ণ changelog: [CHANGELOG.md](../CHANGELOG.md)
- পরিকল্পনা: `docs/phase-80-99-release-platforms-maintenance.md`

---

## G82-র আগে যা করতে হবে (Release Checklist — খসড়া)

- [x] Port fidelity audit (AC-10) পাস — 2026-12-24, ধাপ ২ (`docs/port-fidelity-audit.md`)
- [ ] প্রথম real-disk write + boot E2E (G46 অনুমোদন, পদ্ধতি: `docs/g46-vm-test-procedure.md`)
- [ ] CI প্রথমবার GitHub-এ চলা (push-এর পর) + `cargo audit` ফল
- [ ] Performance-এর চূড়ান্ত সংখ্যা (আকার, মেমরি, গতি) মাপা ও লেখা — Windows `.exe`-তে
- [ ] Version এক করা (workspace `0.1.0` বনাম `kalaboot-windows` `1.0.0`)
- [ ] "KalaBoot" নাম/trademark আবার যাচাই (Phase 83-এর আগে)
- [ ] Signing পথ চূড়ান্ত (G72 অনুমোদন) + SmartScreen ব্যাখ্যা লেখা
- [ ] Windows minimum version নিশ্চিত করা
- [ ] Known Issues হালনাগাদ করা
- [ ] **ব্যবহারকারীর অনুমোদন — gate G82**
- [ ] তারপরই GitHub Release তৈরি করা (এই ফাইলের DRAFT চিহ্ন সরিয়ে)
