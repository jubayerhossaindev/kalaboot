# Agent 4 — Migration Guide: Rufus থেকে KalaBoot-এ আসা

তারিখ: 2026-12-24 | Group 6

---

## বাংলা

### KalaBoot কী

KalaBoot হলো Rufus-এর GPLv3 1:1 port — সম্পূর্ণ Rust-এ লেখা, একই layout, একই flow। আপনার Rufus-এর অভ্যাস বদলাতে হবে না: Drive নির্বাচন → ISO নির্বাচন → Partition scheme → File system → START — সব একই জায়গায়।

### Rufus থেকে যা একই থাকবে

| Rufus-এ যা করতেন | KalaBoot-এ |
|---|---|
| ISO image নির্বাচন | একই — ISO image mode ও DD image mode দুটোই আছে |
| GPT / UEFI (non-CSM) | একই — GPT + UEFI, MBR + BIOS |
| FAT32 / NTFS | একই; 4 GB-এর বড় ফাইল থাকলে UEFI:NTFS split |
| Windows 11 ISO (TPM/Secure Boot/MS account বাইপাস) | একই — Windows User Experience (WUE) অপশন |
| FreeDOS / Syslinux / GRUB বুট | একই boot type |
| Checksum (SHA-256) যাচাই | একই — লেখার আগে ও পরে verify |
| Log সংরক্ষণ | একই — Save Log |

### যা আলাদা (ভালোর দিকে)

- **Windows-only নয়:** ভবিষ্যতে macOS/Linux — Rufus শুধু Windows-এ চলে।
- **হালকা:** native Rust, Electron নয় — balenaEtcher-এর মতো ভারী নয়।
- **Secure Boot ঝামেলা নেই:** Ventoy-এর MOK ঝামেলার মতো কিছু নেই।
- **৩ ক্লিক:** ISO → Drive → START — auto GPT/MBR ও UEFI/BIOS।

### মাইগ্রেশনের ধাপ

1. **Rufus-এর ISO ফাইলগুলো রেখে দিন** — একই ISO KalaBoot-এ চলবে; নতুন করে ডাউনলোড লাগবে না।
2. **KalaBoot ডাউনলোড করুন** (GitHub Releases) — ইনস্টল লাগে না, portable।
3. **প্রথমবার একটা পুরনো/অতিরিক্ত USB দিয়ে পরীক্ষা করুন** — আসল কাজের USB-তে যাওয়ার আগে।
4. **Rufus-এর সেটিংস মনে রাখার দরকার নেই** — KalaBoot-এর ডিফল্ট Rufus-এর ডিফল্টের মতোই: GPT/UEFI + NTFS (Windows ISO-তে), FAT32 (অন্য ISO-তে)।
5. **Persistent storage / Windows To Go:** Rufus-এর এই অপশনগুলো KalaBoot v1.0-এ আছে কি না, রিলিজ নোট দেখে নিন — না থাকলে Rufus পাশাপাশি রাখুন।

### সতর্কতা

- KalaBoot-ও ডিস্কের **সব ডেটা মুছে ফেলে** — লেখার আগে ব্যাকআপ নিন।
- KalaBoot কখনো system disk-এ লেখে না — ভুল ডিস্ক নির্বাচনের ঝুঁকি Rufus-এর চেয়ে কম, তবে `list`-এ ডিস্ক যাচাই করুন।

---

## English

### What KalaBoot is

KalaBoot is a GPLv3 1:1 port of Rufus, written entirely in Rust, with the same layout and the same flow. Your Rufus habits carry over: pick Drive → pick ISO → Partition scheme → File system → START.

### What stays the same

| In Rufus | In KalaBoot |
|---|---|
| ISO image selection | Same — ISO image mode and DD image mode |
| GPT / UEFI (non-CSM) | Same — GPT + UEFI, MBR + BIOS |
| FAT32 / NTFS | Same; UEFI:NTFS split for files over 4 GB |
| Windows 11 ISO (TPM / Secure Boot / MS account bypass) | Same — Windows User Experience (WUE) options |
| FreeDOS / Syslinux / GRUB boot | Same boot types |
| Checksum (SHA-256) verification | Same — verify before and after writing |
| Saving the log | Same — Save Log |

### What is different (for the better)

- **Not Windows-only:** macOS/Linux later — Rufus is Windows-only.
- **Lightweight:** native Rust, no Electron — nothing like balenaEtcher's weight.
- **No Secure Boot hassle:** no MOK enrolment like Ventoy.
- **3 clicks:** ISO → Drive → START, with automatic GPT/MBR and UEFI/BIOS.

### Migration steps

1. **Keep your Rufus ISOs** — the same ISOs work in KalaBoot; no re-download needed.
2. **Download KalaBoot** (GitHub Releases) — portable, no install.
3. **Test first on a spare USB stick** before using your working one.
4. **No settings to memorise** — KalaBoot defaults match Rufus defaults: GPT/UEFI + NTFS (Windows ISOs), FAT32 (other ISOs).
5. **Persistent storage / Windows To Go:** check the release notes whether v1.0 has them — if not, keep Rufus alongside for those jobs.

### Warning

- KalaBoot also **erases all data on the disk** — back up first.
- KalaBoot never writes to the system disk, so the wrong-disk risk is lower than Rufus — but still verify the disk in the list before pressing START.

---

## বাকি

- [ ] v1.0 রিলিজ নোট দিয়ে "Persistent / Windows To Go আছে কি না" অংশটি চূড়ান্ত করা।
- [ ] স্ক্রিনশটসহ সংস্করণ (UI চূড়ান্ত হওয়ার পর)।
