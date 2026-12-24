# Agent 3 — UEFI Boot Path বিশ্লেষণ

> তারিখ: 2026-12-24 | Group 3, Agent 3 | উৎস: `crates/kalaboot-core/src/`
> (`format/mod.rs`, `iso.rs`, `secureboot.rs`, `iso_mode.rs`) + Rufus
> reference (`~/workspace/kalaboot-reference/rufus/src`, তুলনার জন্য)।

## ১. UEFI boot পথ — কীভাবে কাজ করে (KalaBoot-এ)

```
ISO (El Torito EFI entry / efi/boot/bootx64.efi)
  → analyse_iso(): is_uefi_bootable = true
  → ব্যবহারকারী Partition scheme: GPT + Target system: UEFI (non-CSM)
  → write_gpt(EfiSystem): protective MBR + GPT header + ESP
  → format_fat32(): ESP-তে FAT32
  → ISO mode: ফাইল কপি (EFI/boot/bootx64.efi সহ)
  → install.wim > 4 GiB হলে UEFI:NTFS split:
    ছোট FAT32 ESP (UEFI:NTFS bootloader) + NTFS data partition
```

## ২. কোড যাচাই (আসল কোড পড়ে)

### GPT লেখা — `format/mod.rs`
- `write_gpt(path, kind)`: protective MBR + primary header + backup header
  + একটি partition (BasicData বা EfiSystem)। যাচাই করা হয়েছে:
  - `GPT_NUM_ENTRIES = 128`, `GPT_ENTRY_SIZE = 128` — UEFI spec default।
  - ESP-এর type GUID `C12A7328-F81F-11D2-BA4B-00A0C93EC93B` — সঠিক
    (little-endian byte order-সহ)।
  - BasicData GUID `EBD0A0A2-B9E5-4433-87C0-68B6B72699C7` — সঠিক।
  - CRC-32 (IEEE 802.3, poly `0xEDB88320`) header ও entries-এর জন্য।
  - `write_gpt_partitions`: 1–128 partition, usable range যাচাই,
    ছোট image-এ ("needs at least 67 sectors") error।
  - প্রথম partition LBA 2048 (1 MiB alignment, Rufus-style)।
- **ফাঁক:** Disk GUID "fixed" (`FIXED` GUID ব্যবহার করা হয় — কোডে মন্তব্য
  দেখুন) — প্রতিটি USB-তে একই disk GUID থাকলে দুটি KalaBoot USB একসঙ্গে
  লাগালে OS বিভ্রান্ত হতে পারে। সুপারিশ: random GUID তৈরি করা।

### UEFI শনাক্তকরণ — `iso.rs`
- El Torito catalog: validation entry `0x01`, platform `0xEF` = EFI,
  default entry `0x88` = bootable। `is_uefi_bootable` সত্য হয় যখন
  El Torito EFI entry **অথবা** `efi/boot/bootx64.efi` / `bootia32.efi` /
  `bootaa64.efi` থাকে।
- **ফাঁক:** একাধিক boot entry-ওয়ালা catalog-এ শুধু default entry দেখা হয়;
  section header entry থাকলে দ্বিতীয় (EFI) entry মিস হতে পারে। Windows
  ISO-তে সাধারণত default entry-ই x86 হয় আর EFI ফাইল-চেক তা ধরে ফেলে,
  তাই বাস্তবে ঝুঁকি কম — তবু নথিভুক্ত রইলো।

### Secure Boot revocation — `secureboot.rs`
- `parse_dbx` (DBX), `parse_sbat_level` + `is_revoked_by_sbat` (SBAT),
  `is_revoked_by_svn`, `is_revoked_by_cert` (thumbprint),
  `is_bootloader_revoked(pe, inputs)` — সম্মিলিত সিদ্ধান্ত।
- `efi_image_parse`, `pe256` — PE image-এর hash।
- **ফাঁক:** embedded DBX-এর timestamp পুরনো হতে পারে; DBX আপডেটের
  freshness যাচাই Agent 1 (T4) ও Agent 10-এর doc-এ আছে।

### NTFS কৌশল — `format/mod.rs::ntfs_strategy`
- KalaBoot **নিজে NTFS লেখে না** (Phase 31 spike সিদ্ধান্ত): Windows-এ
  OS format পথ (`FormatEx`/VDS) ব্যবহার হয়; UEFI:NTFS split-এ FAT32
  ESP + NTFS data partition। সিদ্ধান্তটি সঠিক — হাতে লেখা NTFS
  silent corruption-এর ঝুঁকি এড়ায়।

## ৩. Boot পথের চেকলিস্ট (পরীক্ষার সময়)

| # | পরীক্ষা | প্রত্যাশা | অবস্থা |
|---|---|---|---|
| 1 | GPT ESP GUID | `C12A7328-...` | কোডে যাচাই ✓ |
| 2 | Protective MBR signature `55 AA` | sector 0-র শেষে | fixture test-এ যাচাই ✓ (Agent 7) |
| 3 | Primary + backup header "EFI PART" | LBA 1 ও শেষ LBA | fixture test-এ যাচাই ✓ |
| 4 | UEFI:NTFS split (> 4 GiB install.wim) | ESP + NTFS দুটি partition | কোড আছে; VM boot পরীক্ষা বাকি |
| 5 | OVMF-তে boot (QEMU) | `bootx64.efi` চলে | VM পরীক্ষা বাকি (Agent 6) |
| 6 | Secure Boot ON-এ boot | signed bootloader, revoked নয় | VM পরীক্ষা বাকি |
| 7 | CSM/Legacy BIOS পথ | MBR + x86 El Torito | কোড আছে (`write_mbr`); পরীক্ষা বাকি |
| 8 | ARM64 (`bootaa64.efi`) | GPT + aa64 | কোডে শনাক্তকরণ আছে; পরীক্ষা বাকি |

## ৪. বাকি কাজ
- Disk GUID random করা (প্রতি USB-তে আলাদা)।
- El Torito section-header entry পার্স করা (একাধিক boot entry)।
- OVMF VM-এ আসল boot পরীক্ষা (G46-এর পর, Agent 6-এর পদ্ধতিতে)।
