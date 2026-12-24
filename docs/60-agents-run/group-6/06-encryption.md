# Agent 6 — Encryption: ISO/USB-তে প্রয়োজনীয়তা বিশ্লেষণ + Design

তারিখ: 2026-12-24 | Group 6

## ১. বর্তমান অবস্থা (যাচাই করা কোড)

- **KalaBoot-এ ISO/USB encryption নেই — এবং Rufus-এও নেই।** কোডে `encrypt|AES|LUKS|VeraCrypt` খুঁজে শূন্য ফল (শুধু WUE-তে BitLocker-সম্পর্কিত একটি ব্যতিক্রম, নিচে দেখুন)।
- একমাত্র encryption-সম্পর্কিত কোড: `kalaboot-core/src/wue.rs` — `disable_bitlocker_auto_encryption` → `autounattend.xml`-এ `PreventDeviceEncryption=true` (Rufus `UNATTEND_DISABLE_BITLOCKER`-এর port)। অর্থাৎ: **Windows ইনস্টলের সময় স্বয়ংক্রিয় BitLocker চালু হওয়া আটকানো**, USB-কে encrypt করা নয়।

## ২. প্রয়োজনীয়তা বিশ্লেষণ — আসলে কী দরকার?

| প্রশ্ন | উত্তর |
|---|---|
| Bootable USB-কে encrypt করলে কি তা boot করবে? | **না, সাধারণভাবে।** BIOS/UEFI encrypted পার্টিশন পড়তে পারে না; bootloader-কে আগে decrypt করতে হয়। তাই "encrypted bootable USB" মানে আলাদা unencrypted boot পার্টিশন + encrypted data পার্টিশন — জটিল, Rufus-এর scope-এর বাইরে। |
| ব্যবহারকারী আসলে কী চায়? | বেশিরভাগ ক্ষেত্রে: (ক) ISO ফাইলটা যাচাই করা (tamper হয়নি তো?) — এটা **hash**, encryption নয়; (খ) USB-তে রাখা ব্যক্তিগত ফাইল সুরক্ষিত রাখা। |
| (ক)-এর উত্তর KalaBoot-এ আছে কি? | ✅ হ্যাঁ — `hash.rs` (SHA-256/MD5/SHA-1/SHA-512, `checksums_file`), লেখার পর `verify_after_write` (FR-19)। ISO-র checksum মিলিয়ে নেওয়াই সঠিক প্রতিকার। |
| (খ)-এর উত্তর কী? | OS-এর নিজস্ব টুল: Windows-এ BitLocker To Go, Linux-এ LUKS — KalaBoot-এর লেখা USB-কে পরে OS দিয়ে encrypt করা যায়। KalaBoot-কে নিজে encrypt করতে হবে না। |

## ৩. Design সিদ্ধান্ত (সুপারিশ)

1. **v1.0-এ encryption feature যোগ করা হবে না।** কারণ: bootable USB-র সঙ্গে সাংঘর্ষিক, Rufus parity-র বাইরে, ভুল করলে ব্যবহারকারীর USB unbootable হবে।
2. **যা থাকবে (ইতিমধ্যে আছে):**
   - লেখার আগে ISO-র SHA-256 যাচাই (UI-তে checksum দেখানো)।
   - লেখার পর verify-after-write।
   - WUE-তে `PreventDeviceEncryption` অপশন (ইতিমধ্যে port করা)।
3. **ভবিষ্যতের (v2.0+) বিবেচনা — শুধু design, কোড নয়:**
   - **Data পার্টিশন encrypt (optional, boot পার্টিশন আলাদা):** GPT-তে দুটি পার্টিশন — ছোট FAT32 ESP (boot) + বড় data পার্টিশন; data পার্টিশনে BitLocker To Go / LUKS header। ঝুঁকি: Windows ইনস্টলার ওই পার্টিশন দেখে বিভ্রান্ত হতে পারে; Secure Boot-এর সঙ্গে সম্পর্ক নেই।
   - **ISO ডাউনলোডের সময় HTTPS + checksum** — ইতিমধ্যে `net.rs`-এ HTTPS পথ আছে; checksum যাচাই UI-তে বাধ্যতামূলক করা।
   - **কোনো password/pin KalaBoot সংরক্ষণ করবে না** — key management-এর দায় নেওয়া হবে না।
4. **করতে হবে না:** নিজস্ব AES implementation (ভুল হওয়ার ঝুঁকি), VeraCrypt/LUKS-এর re-implementation, encrypted ISO format আবিষ্কার।

## ৪. বাকি

- [ ] UI-তে ISO checksum দেখানো/যাচাইয়ের প্রবাহ নিশ্চিত করা (Figma UI-তে আছে কি না)।
- [ ] ডকুমেন্টেশনে (README/FAQ) লেখা: "KalaBoot USB encrypt করে না — কেন, আর কী করবেন"।
