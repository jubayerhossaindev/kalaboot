# Agent 15 — Spike NTFS — ফাঁক নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** NTFS strategy (Phase 31 spike, risk R1, FR-13) — কোডে কী আছে, কী ফাঁক।

## যাচাই — কোডে যা আছে

- **সিদ্ধান্ত নথিভুক্ত** (`crates/kalaboot-core/src/ntfs.rs`-এর doc): KalaBoot-এ **কোনো native Rust NTFS writer নেই** — হাতে NTFS structure লিখলে silent corruption-এর ঝুঁকি। এটা Phase 31 spike-এর সিদ্ধান্ত, risk R1-এর সঙ্গে মিলেছে।
- **পথ ১ — OS format path** (`ntfs::format_ntfs_os`): Windows-এ `format.com <letter>: /FS:NTFS /Q /Y` — OS-ই filesystem structure-এর মালিক, Rufus-এর `FormatEx` পথের মতো। Drive letter না থাকলে বা non-Windows-এ `NotSupported` + পরিষ্কার বার্তা।
- **পথ ২ — UEFI:NTFS split** (`format::write_uefi_ntfs_split`): GPT-তে 64 MiB FAT32 ESP + NTFS-typed data partition; ESP FAT32-এ format করা হয়; `Fat32Writer` দিয়ে ফাইল লেখা যায়।
- **VDS পথও আছে:** `vds.rs` (~১,৩০০ লাইন) — `format_volume_vds`, delete/initialize partition, ESP mount/toggle — Rufus-এর `drive.c`-র VDS ব্যবহারের port।

## ফাঁক — সৎভাবে (FR-13 শর্তসাপেক্ষ থাকার কারণ)

1. **Data partition format হয় না:** `UefiNtfsSplit`-এ `data_ntfs_formatted: bool` **সবসময় `false`** — partition-এর layout লেখা হয়, কিন্তু NTFS format করা হয় না। NTFS format করতে হলে split-এর পর আলাদা করে OS format path (`format_ntfs_os`) চালাতে হবে — সেই দুই ধাপের সংযোগ (split → OS format → ISO copy) কোথাও একসাথে বাঁধা নেই।
2. **UEFI:NTFS bootloader blob নেই:** `bootloader_present: bool` **সবসময় `false`** — `uefi-ntfs.img` KalaBoot-এর সঙ্গে bundle করা হয়নি। এটা ছাড়া NTFS partition-এ UEFI boot হবে না। Rufus-এর `res/uefi/uefi-ntfs.img` GPLv3-এর অধীনে — port/bundle করার পথ খোলা আছে, কিন্তু সিদ্ধান্ত ও কাজ হয়নি।
3. **Phase 31 spike-এর আলাদা ডক নেই:** সিদ্ধান্ত শুধু কোডের doc-comment-এ আছে; Phase 31-এর Go/No-Go লিখিতভাবে হয়নি।
4. **Windows-এ পরীক্ষা হয়নি:** OS format path (`format.com`) ও VDS — দুটোই Windows-only; এই Linux VM-এ চালানো যায়নি।

## বাকি

- Split → OS format → ISO copy — পুরো chain-এর integration (Phase 59)।
- `uefi-ntfs.img`-এর সিদ্ধান্ত: Rufus-এর blob GPLv3-তে bundle করা, নাকি নিজে বানানো — Phase 31-এর Go/No-Go-তে ঠিক করতে হবে।
- Windows VM-এ NTFS format + boot test (Phase 65)।
