# Agent 06 — VM Lab

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## অবস্থা — এই VM-এ VM চালানো যায়নি

- `qemu-system-x86_64` / `qemu-img`: **এই VM-এ ইনস্টল নেই** (`which`-এ
  পাওয়া যায়নি)।
- OVMF firmware-ও নেই। তাই Group 3-এর QEMU+OVMF procedure শুধু কাগজে
  যাচাই করা হয়েছে, live boot test হয়নি (G46 বাকি — আগের মতোই)।

## Procedure (Group 3-এর নথি অনুযায়ী, পুনঃযাচাই)

1. QEMU + OVMF ইনস্টল (Windows-এ: QEMU Windows build; Linux-এ: distro package)।
2. KalaBoot দিয়ে test USB image বানানো (real disk নয় — file-backed image)।
3. `qemu-system-x86_64 -bios OVMF.fd -hda test.img -boot d` দিয়ে UEFI boot।
4. Secure Boot on/off দুই অবস্থায় পরীক্ষা (OVMF with Secure Boot:
   `OVMF_CODE.secboot.fd`)।
5. BIOS (SeaBIOS) পথ আলাদাভাবে পরীক্ষা।

## এই রানে নতুন যাচাই-তালিকা (VM-এ চালানোর জন্য)

- DBX multi-list: revoked bootloader-সহ ISO দিয়ে বুট বাতিল হয় কিনা।
- NTFS ISO-mode: `uefi-ntfs.img` না থাকায় এখন ব্যর্থ হওয়ার কথা — VM-এ
  নিশ্চিত করা।
- WIM apply: `install.wim` apply করা image দিয়ে Windows setup বুট হয় কিনা।
- ZIP-bomb ISO: crafted ZIP payload দিয়ে crash হয় না — unit টেস্টে
  ঢাকা আছে, VM-এ GUI পথে যাচাই বাকি।

## বাকি

VM চালানো (QEMU+OVMF ইনস্টল + উপরের তালিকা) — Windows VM বা QEMU-সহ
Linux VM লাগবে।
