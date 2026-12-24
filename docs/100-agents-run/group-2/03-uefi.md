# Agent 03 — UEFI

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## যাচাই করা হয়েছে

- **GPT:** `disk.rs`/`vhd.rs` — GPT GUID deterministic নয় (Group 1-এর ফাঁক
  এখনো আছে; এই গ্রুপের স্কোপের বাইরে)।
- **El Torito:** `iso.rs:80-94` — boot catalog পড়া হয় (`read_boot_catalog`),
  BIOS/UEFI bootable নির্ণয় হয়; খারাপ catalog বাতিল হয়
  (`iso_with_bad_el_torito_catalog_is_rejected` টেস্ট)। Group 3-এর
  "section-header পার্স হয় না" ফাঁকটি এখনো আছে — multi-section El Torito
  (section header extension) পার্স করা হয় না; সাধারণ Windows/Linux ISO-তে
  একটাই section থাকে বলে v1.0-এর জন্য ব্লকার নয়, তবে নথিভুক্ত রইলো।
- **Secure Boot revocation:** `secureboot.rs` — DBX multi-list walk এই রানে
  শক্ত করা হয়েছে (দেখুন `11-secure-boot.md`); SBAT/SVN/cert যাচাই আগের
  মতোই আছে।
- **Arch চেনা:** `machine_to_arch` — `0x8664` x64, `0x014C` x86, `0xAA64`
  ARM64, অচেনা → `Unknown` (টেস্ট `arch_mapping` পাস)।

## ফলাফল

- নতুন ফাঁক পাওয়া যায়নি; Group 3-এর ২টি ফাঁকের ১টি (DBX) ঠিক হয়েছে,
  ১টি (El Torito section header) বাকি।
- `uefi-ntfs.img` blob এখনো নেই — NTFS ISO-mode বুট করবে না (Group 1-এর
  ফাঁক, এই গ্রুপের স্কোপের বাইরে)।

## বাকি

1. El Torito section-header extension পার্স করা।
2. GPT GUID deterministic করা।
3. VM-এ (OVMF) আসল UEFI boot যাচাই — QEMU এই VM-এ নেই (দেখুন
   `06-vm-lab.md`)।
