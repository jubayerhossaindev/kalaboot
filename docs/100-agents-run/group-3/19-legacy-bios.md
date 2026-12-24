# Agent 19 — Legacy BIOS: প্রথম 446 বাইট কে লেখে — উত্তর পাওয়া গেছে (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/09-legacy-bios.md`
("boot code কে লেখে, তা খুঁজে পাওয়া যায়নি — v1.0-এর আগে যাচাই জরুরি ফাঁক")

## সারসংক্ষেপ — প্রশ্নের উত্তর

**KalaBoot-এ প্রথম 446 বাইট কেউ লেখে না।** Rufus-এ লেখে `WriteMBR()`
(`src/format.c:762`) → ms-sys-এর `write_*_mbr()` (`src/ms-sys/br.c`) →
`mbr_*.h` টেমপ্লেট। KalaBoot-এ এই পুরো স্তরটাই port হয়নি: পরিকল্পনায় থাকা
`crates/kalaboot-core/src/mbr.rs` ফাইলটি **নেই**, `bootsectors.rs`-এ শুধু
PBR টেবিল আছে (MBR টেবিল নেই), আর `write_mbr()` বাইট 0..446 শূন্য রেখে দেয়।
নিচে প্রমাণসহ সম্পূর্ণ চিত্র দেওয়া হলো।

## ১. Rufus-এ কে লেখে (reference source পড়ে — `~/workspace/kalaboot-reference/rufus`)

### কল চেইন

```
FormatEx (ফরম্যাট) শেষে, format.c:1833 —
  "Thanks to Microsoft, we must fix the MBR AFTER the drive has been formatted"
  if (MBR partition) || (bootable && GPT):
      WriteMBR(hPhysicalDrive) && WriteSBR(hPhysicalDrive)
```

### `WriteMBR()` — `src/format.c:762` (যা করে)

1. **GPT হলে:** `write_rufus_msg_mbr()` — protective MBR (বার্তাসহ)।
2. **MBR হলে:** sector 0 পড়ে পার্টিশন type byte (offset `0x1C2`) ঠিক করে,
   bootable হলে active flag (`0x1BE` → `0x80`, WinPE masquerade-এ `0x81`)
   বসিয়ে sector 0 আবার লেখে।
3. তারপর boot ধরন অনুযায়ী **প্রথম 446 বাইটের boot code** লেখে
   (অগ্রাধিকার ক্রমে):
   - Windows image + dual UEFI/BIOS → Windows/Rufus MBR
   - Non-bootable বা UEFI-only → Zeroed MBR
   - Syslinux → `write_syslinux_mbr()`
   - GRUB 2.0 → `write_grub2_mbr()`
   - Grub4DOS → `write_grub4dos_mbr()`
   - ReactOS → `write_reactos_mbr()`
   - KolibriOS (FAT) → `write_kolibrios_mbr()`
   - না মিললে fallback: Rufus MBR (`use_rufus_mbr` বা masquerade) অথবা Windows 7 MBR
4. শেষে `IOCTL_DISK_UPDATE_PROPERTIES` দিয়ে system-কে জানায়।

### `write_*_mbr()` — `src/ms-sys/br.c` (আসল লেখক)

প্রতিটি ফাংশন একটি `#include "mbr_*.h"` টেমপ্লেট array-কে offset `0x0`-এ
লেখে, তারপর `write_bootmark()` (0x55AA, offset `0x1FE`)। টেমপ্লেটগুলো
পার্টিশন টেবিল (446..510) ও disk signature (440..443) ছোঁয় না:

| টেমপ্লেট (`src/ms-sys/inc/mbr_*.h`) | লেখা বাইট | কাজ |
|---|---|---|
| `mbr_rufus.h` | 440 | Rufus MBR |
| `mbr_syslinux.h` | 440 | Syslinux MBR |
| `mbr_win7.h` | 440 | Windows 7 MBR |
| `mbr_vista.h` | 440 | Vista MBR |
| `mbr_2000.h` | 440 | 2000/XP MBR |
| `mbr_kolibri.h` | 440 | KolibriOS MBR |
| `mbr_grub2.h` | 432 | GRUB 2.0 MBR |
| `mbr_msg_rufus.h` | 432 | Protective (বার্তা) MBR — GPT-তে |
| `mbr_grub.h` | 423 | Grub4DOS MBR |
| `mbr_reactos.h` | 267 | ReactOS MBR |
| `mbr_zero.h` | 446 | Zeroed MBR (সব শূন্য) |

(`write_data()` — `src/ms-sys/file.c:179` — offset-এ seek করে লেখে;
`write_bootmark()` — `br.c:253` — 0x55AA লেখে।)

### `AnalyzeMBR()` — `src/drive.c:1444` (`known_mbr[]` — `drive.c:1426`)

ডিস্কে আগে কোন MBR ছিল তা শনাক্ত করে লগে লেখে ("…has a Rufus Master Boot
Record") — `is_*_mbr()` ফাংশনগুলো একই `mbr_*.h` টেমপ্লেটের সঙ্গে
`contains_data()` দিয়ে মেলায়।

## ২. KalaBoot-এ কী আছে, কী নেই (কোড পড়ে যাচাই করা)

| উপাদান | KalaBoot-এ কোথায় | অবস্থা |
|---|---|---|
| MBR পার্টিশন টেবিল লেখা | `format/mod.rs` — `write_mbr()` (লাইন 120) | ✅ আছে — **কিন্তু** 512-বাইট buffer-এ বাইট 0..446 সব শূন্য, শুধু entry (446..462) + 0x55AA লেখে |
| MBR boot code লেখা (`write_*_mbr` সমতুল্য) | — | ❌ **নেই — কোথাও নেই** (সারা crate-এ grep: `mbr_rufus`/`mbr_code`/`boot_code` শূন্য ফল) |
| MBR টেমপ্লেট (`mbr_*.h` সমতুল্য) | — | ❌ **নেই** — `bootsectors.rs`-এ শুধু **PBR** টেবিল (`br_fat16_0x0`, `br_fat32_0x0`, `br_ntfs_0x0` …) আছে; এগুলো পার্টিশন boot record, MBR নয় |
| পরিকল্পিত `mbr.rs` | `docs/rufus-to-rust-port-plan.md:151` — "ms-sys → `kalaboot-core/src/mbr.rs`" | ❌ **ফাইলটি নেই** (`ls` করে নিশ্চিত) — পরিকল্পনা ছিল, বাস্তবায়ন হয়নি |
| `AnalyzeMBR` port | — | ❌ নেই |
| PBR লেখা | `format_ext.rs` — `write_pbr()` (লাইন 1587) | ✅ আছে (ms-sys PBR টেবিল ব্যবহার করে) |
| SBR লেখা | `format_ext.rs` — `write_sbr()` (লাইন 1424) | ✅ আছে (Grub4DOS/GRUB2/protective message) |
| MBR clear | `format_ext.rs` — `clear_mbr_gpt()` | ✅ আছে (শূন্য করা — উল্টো কাজ) |
| ISO mode-এ MBR পথ | `iso_mode.rs:169` — `write_mbr(&target_path, 0x0C, true)` → `format_fat32_at` → ফাইল কপি | ⚠️ `write_mbr`-এর পর boot code লেখার কোনো ধাপ নেই — **এখানেই ফাঁকটা ধরা পড়ে** |
| GPT protective MBR | `format/mod.rs` — `write_gpt()` | ⚠️ protective MBR type 0xEE লেখে, কিন্তু boot code শূন্য (Rufus-এর বার্তা-MBR নেই) |

## ৩. পরিণতি (mode অনুযায়ী)

| Mode | অবস্থা | কেন |
|---|---|---|
| **ISO mode + MBR + BIOS** (BIOS-only ISO) | ❌ **Boot করবে না — P0** | Sector 0-এর প্রথম 446 বাইট শূন্য। BIOS sector 0 লোড করে execute করতে যায় — শূন্য বাইট মানে boot নয়। PBR ঠিক থাকলেও MBR-ই active পার্টিশনের PBR-এ jump করে না। |
| **DD mode** (যেকোনো target) | ✅ ঠিক আছে | ISO-র নিজের MBR byte-for-byte কপি হয় — ISO-তে El Torito BIOS boot থাকলে সেটাই চলে। |
| **ISO mode + GPT + UEFI** | ✅ ঠিক আছে | UEFI MBR code execute করে না — ESP-র `.efi` থেকে boot হয়। শুধু Rufus-এর protective বার্তা-MBR নেই (legacy BIOS-এ ঢুকলে বার্তা দেখাবে না, boot-ও করবে না — সেটাই সঠিক)। |
| **ISO mode + MBR + UEFI (dual)** | ⚠️ UEFI-তে ঠিক, BIOS-এ নয় | UEFI পথ ঠিক; BIOS পথ উপরের মতো ভাঙা। |

## ৪. Port করার সুনির্দিষ্ট spec (বাস্তবায়নের জন্য — এই agent-এর ফাইল-সীমার বাইরে)

```rust
// নতুন ফাইল: crates/kalaboot-core/src/mbr.rs (port plan-এর নির্ধারিত জায়গা)
// উৎস: Rufus src/ms-sys/br.c + src/ms-sys/inc/mbr_*.h (GPLv2+, 1:1 port —
// KalaBoot GPLv3; NOTICE-তে ms-sys/Henrik Carlqvist কৃতিত্ব দিতে হবে)

// ১. টেমপ্লেট: ১১টি const byte array (উপরের টেবিলের আকার অনুযায়ী) —
//    mbr_rufus.h (440), mbr_syslinux.h (440), mbr_win7.h (440),
//    mbr_vista.h (440), mbr_2000.h (440), mbr_kolibri.h (440),
//    mbr_grub2.h (432), mbr_msg_rufus.h (432), mbr_grub.h (423),
//    mbr_reactos.h (267), mbr_zero.h (446) — byte-for-byte।
// ২. pub enum MbrKind { Rufus, Syslinux, Win7, Vista, Mbr2000, Kolibri,
//                      Grub2, Grub4Dos, ReactOs, Zero, ProtectiveMessage }
// ৩. pub fn write_mbr_boot_code<W: Write + Seek>(w, kind) -> Result<()>
//    — offset 0-এ টেমপ্লেট লেখে, 0x1FE-তে 0x55AA লেখে; পার্টিশন টেবিল
//    (446..510) ও disk signature (440..443) কখনো ছোঁয় না।
// ৪. pub fn analyze_mbr(image: &[u8]) -> Option<&'static str>
//    — টেমপ্লেটের সঙ্গে মিলিয়ে ধরন শনাক্ত (Rufus AnalyzeMBR-এর port)।
// ৫. হুক: iso_mode.rs-এ write_mbr()-এর পর — ISO-র boot ধরন অনুযায়ী
//    MbrKind বেছে write_mbr_boot_code() ডাকা (Syslinux ISO → Syslinux,
//    Windows ISO → Rufus/Win7, GRUB ISO → Grub2, ...); GPT হলে
//    ProtectiveMessage। Rufus-এর format.c:1833-এর মতো ফরম্যাটের পরেই।
// ৬. টেস্ট: temp ফাইলে write_mbr + write_mbr_boot_code → বাইট 0..440
//    টেমপ্লেটের সঙ্গে মেলে, 446..510 পার্টিশন entry অপরিবর্তিত, 0x55AA আছে।
```

## ৫. ভুল দাবি ধরা পড়েছে (সংশোধন দরকার — অন্য ফাইলে, এখানে শুধু নোট)

- `docs/port-fidelity-audit.md:69` — "ms-sys | MBR লেখা | `write_mbr` +
  `bootsectors.rs` (23 টেবিল)" — **ভুল**: `bootsectors.rs`-এ MBR টেবিল
  নেই, শুধু PBR টেবিল। MBR boot code লেখা হয়নি।
- `format_ext.rs:16-18` module doc — "boot-record writing (`WritePBR`,
  `WriteSBR`, `WriteMBR`, `ClearMBRGPT`)" — **বিভ্রান্তিকর**: `WriteMBR`
  বলতে এখানে শুধু পার্টিশন টেবিল লেখা বোঝায়, boot code নয়।

## ৬. রায় — ফাঁক মিটলো কি না

**প্রশ্নের উত্তর মিলেছে ("কে লেখে" → কেউ না, এবং ঠিক কী অনুপস্থিত তা চিহ্নিত
হয়েছে), কিন্তু ফাঁকটি কোড দিয়ে মেটেনি** — কারণ নতুন ফাইল `mbr.rs` বানানো
এই agent-এর ফাইল-সীমার (`settings.rs` / `feature_flags.rs` / `audit.rs` +
group-3 docs) বাইরে। উপরের §৪-এর spec অনুযায়ী port করলেই ফাঁক মিটবে।
**v1.0-এর আগে এটা P0:** ISO mode + MBR/BIOS USB এখন boot করবে না; যতদিন
না হয়, UI/tutorial/migration guide-এ MBR+BIOS নিয়ে সতর্কবার্তা লাগবে
(Agent 1, 5, 14-এর ডক দেখুন)। VM-এ Legacy BIOS boot পরীক্ষা (SeaBIOS) —
port-এর পরে, test disk image-এ, real disk নয়।
