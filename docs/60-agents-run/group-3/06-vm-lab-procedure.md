# Agent 6 — VM Lab Procedure (QEMU + OVMF, GitHub Actions Windows Runner)

> তারিখ: 2026-12-24 | Group 3, Agent 6 | ভিত্তি: `docs/g46-vm-test-procedure.md`
> (G46 gate) + `.github/workflows/windows-gui-test.yml` (যা আছে তা পড়ে)।
> এই doc **পদ্ধতি মাত্র** — এই ধাপে কোনো VM চালানো হয়নি, কোনো real-disk
> write করা হয়নি। প্রথম real-disk write-এর জন্য ব্যবহারকারীর অনুমোদন
> (gate G46) লাগবে।

## ১. নীতি (ভাঙা যাবে না)
1. **আসল disk কখনো নয়** — host-এর কোনো physical disk/USB-তে লেখা হবে না।
   শুধু VM-এর virtual disk বা আলাদা test disk image।
2. **System-disk গেট আগে** — লেখার আগে প্রমাণ করতে হবে: VM-এর system
   disk-কে target বাছলে UI, `is_safe_target`, আর `write_dd` — তিন স্তরেই আটকায়।
3. **Test disk-এ দরকারি ডেটা নেই** — test image নতুন করে বানানো হবে।
4. **অনুমোদন ছাড়া নয়** — G46 অনুমোদন পেলে তবেই ধাপ ৩ শুরু।

## ২. পথ A — Local QEMU + OVMF (UEFI boot যাচাইয়ের মূল পথ)

### ২.১ যা লাগবে
| জিনিস | কীভাবে (বিনামূল্যে) | অবস্থা |
|---|---|---|
| QEMU (`qemu-system-x86_64`, `qemu-img`) | `sudo apt install qemu-system-x86` (Debian/Ubuntu) | এই VM-এ নেই |
| OVMF (`OVMF_CODE_4M.fd`, `OVMF_VARS_4M.fd`) | `sudo apt install ovmf` | এই VM-এ নেই |
| Windows 10/11 VM image | ব্যবহারকারীর Windows ISO + licence | নেই — ব্যবহারকারী দেবেন |
| Test ISO | Ubuntu Desktop বা Windows 11 ISO | নেই — ব্যবহারকারী/পরীক্ষক দেবেন |
| KalaBoot Windows build | `cargo build --release` (Windows-এ) বা CI artifact | CI এখনো চলেনি (repo push হয়নি) |

### ২.২ Test disk image বানানো (host-এ, নিরাপদ)
```bash
# 8 GiB test USB image (sparse file — আসল disk নয়)
qemu-img create -f qcow2 test-usb.qcow2 8G
# বিকল্প: raw image
qemu-img create -f raw test-usb.img 8G
```

### ২.৩ Windows VM চালানো (UEFI)
```bash
cp /usr/share/OVMF/OVMF_VARS_4M.fd OVMF_VARS-test.fd   # প্রতি test-এ নতুন VARS
qemu-system-x86_64 \
  -machine q35 -m 4096 -smp 2 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,format=raw,file=OVMF_VARS-test.fd \
  -hda windows-vm.qcow2 \
  -drive file=test-usb.qcow2,format=qcow2,if=virtio \
  -usb -device usb-tablet \
  -display gtk
```
- Windows VM-এর ভেতরে KalaBoot চালান → test USB (virtio disk) target হিসেবে দেখা যাবে।
- **সতর্কতা:** VM-এর ভেতরে `is_safe_target` virtio disk-কে removable
  নাও চিনতে পারে — এটাই G46-এর যাচাইয়ের অংশ: নিরাপদ disk-কেও ভুলভাবে
  আটকানো, বা system disk-কে ভুলভাবে ছাড়া — দুটোই ধরা পড়তে হবে।

### ২.৪ Boot যাচাই (KalaBoot-এর লেখা USB দিয়ে boot)
```bash
# লেখা শেষে test USB image দিয়ে সরাসরি boot করে দেখা:
qemu-system-x86_64 \
  -machine q35 -m 2048 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,format=raw,file=OVMF_VARS-test.fd \
  -drive file=test-usb.qcow2,format=qcow2,if=virtio,bootindex=0
```
- প্রত্যাশা: UEFI firmware ESP-র `bootx64.efi` চালায় → installer boot হয়।
- Legacy BIOS যাচাই: `-bios /usr/share/seabios/bios.bin` (SeaBIOS) দিয়ে
  MBR পথ পরীক্ষা।
- Secure Boot ON যাচাই: OVMF-এর Secure Boot variant (`OVMF_CODE_4M.secboot.fd`)
  থাকলে তা দিয়ে; না থাকলে এই ধাপ "পরীক্ষা হয়নি" হিসেবে লেখা হবে।

### ২.৫ প্রতিটি test-এর রেকর্ড (লিখতে হবে)
| ক্ষেত্র | উদাহরণ |
|---|---|
| তারিখ, tester | 2026-12-24, নাম |
| KalaBoot build | commit / CI artifact |
| ISO | নাম, SHA-256 |
| Target | image ফাইল, আকার |
| ফলাফল | write OK / verify OK / boot OK / ব্যর্থতার বিবরণ |
| Log | Save Log ফাইল সংযুক্ত |

## ৩. পথ B — GitHub Actions Windows Runner (ইতিমধ্যে আছে)

`.github/workflows/windows-gui-test.yml` (2026-12-24-এ লেখা) যা করে:
1. `fmt + clippy + cargo test --workspace`
2. Release build — `kalaboot.exe` + `kalaboot-cli.exe`
3. CLI smoke test — `list` (read-only, কোনো write নয়)
4. GUI launch smoke test — প্রসেস বেঁচে আছে কিনা
5. Binary size check — লক্ষ্য < 10 MB

**যা করে না (স্পষ্ট সীমা):** real-disk write নয়, E2E boot test নয়
(runner-এ QEMU/OVMF নেই), GUI-র ভেতরের ক্লিক নয়।

**এই agent-এর সুপারিশ (workflow-এ যোগ করার জন্য, push-এর পর):**
- `cargo audit` ধাপ (Agent 2) — free।
- `cargo test -p kalaboot-core --test fixtures` ধাপ (Agent 7-এর
  fixture test) — Linux runner-এও চলে।
- Windows runner-এ `blank-1m.img`-এর উপর `write_gpt` পরীক্ষা — temp
  ফাইলে, কোনো real disk নয়।

## ৪. পথ C — Linux-এ CLI পরীক্ষা (এই VM-এ করা যায়)
- `cargo test -p kalaboot-core` (fixture test-সহ) — এই run-এ করা হয়েছে।
- `kalaboot-cli verify <iso>` — read-only, নিরাপদ।
- `kalaboot-cli write` — **Linux-এও real-disk write নয়** — শুধু G46
  অনুমোদনের পর VM/test disk-এ।

## ৫. বাকি কাজ
- G46 অনুমোদন (ব্যবহারকারী) — তারপরই ধাপ ২.৩–২.৪।
- QEMU/OVMF-সহ মেশিনের ব্যবস্থা (এই VM-এ নেই)।
- Windows ISO + licence (ব্যবহারকারী)।
- Repo push হলে CI workflow প্রথমবার চালানো।
