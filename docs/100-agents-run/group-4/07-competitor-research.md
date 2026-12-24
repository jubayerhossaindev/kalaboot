# Agent 07 — Competitor Research — হালনাগাদ যাচাই নোট

**তারিখ:** 2026-12-24 (web search দিয়ে যাচাই)
**দায়িত্ব:** Phase 5-এর ১১টি প্রতিযোগীর তথ্য 2026-12-24-এর latest দিয়ে যাচাই।

## যাচাই — মূল ৩টি (সবগুলোই Phase 5-এর তথ্যের সঙ্গে মিলেছে, কোনো নতুন version আসেনি)

| টুল | Phase 5-এ যা ছিল | 2026-12-24-এ web যাচাই | ফল |
|---|---|---|---|
| **Rufus** | **4.16** (17 Nov 2026), ১.৯ MB x64, GPLv3, Windows 8+ | 4.16-ই latest; rufus.ie + GitHub releases-এ 4.16 (17 Nov 2026); x64 ১.৯ MB, x86 ১.৮ MB, ARM64 ৫.২ MB; SHA-256 `8351a56c…d46cfc` | ✅ মিলেছে |
| **Ventoy** | **1.1.19** (4 Dec 2026) | 1.1.19-ই latest; ventoy.net news-এ 2026/12/04-এ 1.1.19 release; bug-fix only — GRUB2 regression (#3772, #3817), Ubuntu Server storage probe (#3810), Ventoy2Disk.sh sync (#3806); Windows zip ~১৬.৬ MB, Linux tarball ২০.৩ MB | ✅ মিলেছে |
| **balenaEtcher** | **2.1.12** (7 Dec 2026), Win installer ২৬১ MB, install-এ ৯৮৬ MB | 2.1.12-ই latest; GitHub release v2.1.12 (7 Dec 2026) — Balena rebrand-এর reskin release, নতুন feature নয়; Windows exe ২৬১.১ MB, SHA-256 `6d05593b…c078e`; Mac arm64 dmg ~১৯২–২০১ MB; Linux .rpm ১৫০.৯ MB | ✅ মিলেছে |

## নতুন তথ্য (Phase 5-এর পর)

- **Rufus 4.16-এর বিস্তারিত changelog:** AMI NTFS driver bug-এর workaround (runtime UEFI media validation), USB 3.2+ device রিপোর্ট, GRUB 2.16-এ update, UEFI DBX URL update, security fix — এগুলো KalaBoot-এর port-এও প্রাসঙ্গিক (বিশেষ করে NTFS/UEFI validation)।
- **Ventoy 1.1.19 bug-fix only:** 1.1.18-এর regression সারানো — নতুন feature নেই। KalaBoot-এর জন্য শিক্ষা: বড় feature release-এর পর regression আসে; KalaBoot-এর Phase 60–69 quality gate এই কারণেই গুরুত্বপূর্ণ।
- **Etcher 2.1.12 rebrand:** "balenaEtcher" নামে ফেরা + নতুন skin — কার্যকারিতায় বদল নেই; ভারী (Electron) সমস্যা বহাল।
- **UNetbootin (702, 2021) ও Win32 Disk Imager (1.0.0, 2017)** — এখনো থেমে আছে, কোনো নতুন release-এর খবর পাওয়া যায়নি।

## সিদ্ধান্ত

- **Phase 5-এর তথ্য হালনাগাদ — কোনো বদল লাগবে না।** তিনটি মূল প্রতিযোগীর version, আকার, দাম — সবই 2026-12-24-এ সঠিক।
- **GO বহাল** — কোনো প্রতিযোগী KalaBoot-এর পুরো প্রতিশ্রুতি (ছোট + হালকা + সহজ + auto GPT/MBR + ISO verify + ভুল-ডিস্ক ব্লক + cross-platform) দেয় না।
- **পরের যাচাই:** Phase 82 (v1.0 release)-এর আগে আবার যাচাই করতে হবে — ততদিনে Rufus 4.17+ আসতে পারে।
