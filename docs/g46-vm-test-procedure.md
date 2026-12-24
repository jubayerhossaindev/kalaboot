# G46 — প্রথম Real-Disk Write: VM/Test Disk পদ্ধতি

> **⛔ STOP — এখনো করা হয়নি, চালানো হয়নি**
>
> এই নথি শুধু **পদ্ধতি**। প্রথম real-disk write-এর জন্য ব্যবহারকারীর
> অনুমোদন লাগবে (**gate G46**) — অনুমোদন ছাড়া এক ধাপও এগোনো যাবে না।
> এই ধাপে (ধাপ ৩, 2026-12-24) কিছু লেখা হয়নি, কোনো disk-এ write করা
> হয়নি, কোনো VM চালানো হয়নি।
>
> তারিখ: 2026-12-24 | অবস্থা: **প্রস্তুতি মাত্র — অনুমোদনের অপেক্ষায়**

---

## ১. নীতি (ভাঙা যাবে না)

1. **আসল disk কখনো নয়।** Host-এর কোনো physical disk/USB-তে লেখা হবে না —
   শুধু VM-এর virtual disk বা একটি আলাদা test disk image।
2. **System disk blocklist যাচাই আগে।** লেখার আগে প্রমাণ করতে হবে:
   VM-এর system disk-কে target বাছলে UI, `is_safe_target`, আর `write_dd`
   — তিন স্তরেই আটকায়।
3. **Test disk-এ কোনো দরকারি ডেটা থাকবে না।** Test disk image নতুন করে
   বানানো হবে; তার ভেতরের সব ডেটা মুছে যাবে — এটাই ধরে নিয়ে এগোতে হবে।
4. **অনুমোদন ছাড়া নয়।** G46 অনুমোদন পেলে তবেই ধাপ ২-এর কাজ শুরু।

---

## ২. যা লাগবে (প্রস্তুতি)

| জিনিস | কেন | অবস্থা (2026-12-24) |
|---|---|---|
| QEMU (`qemu-system-x86_64`, `qemu-img`) | VM + test disk image | ❌ এই VM-এ নেই — ইনস্টল করতে হবে (`apt install qemu-system-x86 ovmf`) |
| OVMF firmware (`OVMF_CODE_4M.fd`, `OVMF_VARS_4M.fd`) | UEFI boot যাচাই | ❌ এই VM-এ নেই — `ovmf` প্যাকেজের সঙ্গে আসে |
| Windows 10/11 VM (QEMU-তে) | KalaBoot চালানোর জায়গা — KalaBoot Windows-only GUI | ❌ নেই — Windows ISO + licence ব্যবহারকারীর ব্যবস্থা করতে হবে |
| Test ISO (যেমন Ubuntu Desktop বা Windows 11 ISO) | USB-তে লেখার উৎস | ❌ নেই — ব্যবহারকারী/পরীক্ষক দেবেন |
| KalaBoot Windows build (`kalaboot.exe`, `kalaboot-cli.exe`) | GitHub `windows-gui-test` workflow-এর artifact, বা Windows-এ `cargo build --release` | ⏳ workflow এখনো চলেনি (repo push হয়নি) |

> এই VM-এ QEMU/VirtualBox নেই, RAM/disk-ও সীমিত — তাই local VM এখানে
> চালানো হয়নি। VM-এর কাজ আলাদা মেশিনে (ব্যবহারকারীর PC বা QEMU-সহ VM)
> করতে হবে।

---

## ৩. ধাপে ধাপে পদ্ধতি (G46 অনুমোদনের পর)

### ধাপ ১ — Test disk image বানানো (host-এ, Linux)

```sh
# 16 GB খালি test disk image (qcow2 নয় — raw, যাতে USB-র মতো আচরণ করে)
qemu-img create -f raw /tmp/kalaboot-test-disk.raw 16G

# নিরাপত্তা: image-টি যে আসলেই নতুন খালি ফাইল, তা নিশ্চিত করো
ls -l /tmp/kalaboot-test-disk.raw
```

### ধাপ ২ — Windows VM চালু করা (test disk দ্বিতীয় disk হিসেবে)

```sh
qemu-system-x86_64 \
  -m 4096 -smp 2 \
  -drive file=/path/to/windows-vm.qcow2,if=virtio,format=qcow2 \
  -drive file=/tmp/kalaboot-test-disk.raw,if=virtio,format=raw \
  -bios /usr/share/OVMF/OVMF_CODE_4M.fd \
  -net none -display gtk
```

- VM-এর ভেতরে test disk-টি **দ্বিতীয় disk** হিসেবে দেখা যাবে; VM-এর
  system disk (প্রথম disk) কখনো target হবে না।
- নেটওয়ার্ক বন্ধ (`-net none`) — ISO download বা update check-এর
  দরকার নেই; KalaBoot-এ network feature নেই-ই।

### ধাপ ৩ — Safety যাচাই (লেখার আগে, VM-এর ভেতরে)

1. KalaBoot খুলে Device তালিকায় দেখো: VM-এর **system disk তালিকায় নেই**
   (blocklist কাজ করছে)।
2. `kalaboot-cli list` চালিয়ে একই তালিকা মেলাও।
3. (Negative test) CLI-তে জোর করে system disk-এর নম্বর দিয়ে
   `write` চালানোর চেষ্টা করো — **refuse হতে হবে** (`write_dd`
   system-disk check)। এই চেষ্টায় কিছু লেখা হবে না — refuse-ই প্রমাণ।

### ধাপ ৪ — প্রথম write (test disk-এ)

1. VM-এর ভেতরে KalaBoot-এ test ISO বাছো (SELECT)।
2. Device-এ **test disk** বাছো — নাম, size (16 GB), serial মিলিয়ে নাও।
3. Partition scheme / Target system / File system Auto Mode-এ ঠিক
   হয়েছে কি না দেখো।
4. START → WARNING dialog-এ disk-এর নাম/size/serial পড়ে OK করো।
5. লেখা শেষে verify (SHA-256 re-read) PASS হতে হবে।
6. CLI পথেও একই write একবার করো: `kalaboot-cli write <iso> <disk> --yes`
   (disk নম্বর test disk-এরই হতে হবে)।

### ধাপ ৫ — Boot যাচাই (E2E: লেখা USB-টি আসলেই boot হয় কি না)

```sh
# VM বন্ধ করে, লেখা test disk image-টি boot disk হিসেবে QEMU-তে চালাও
qemu-system-x86_64 \
  -m 4096 \
  -drive file=/tmp/kalaboot-test-disk.raw,format=raw \
  -bios /usr/share/OVMF/OVMF_CODE_4M.fd \
  -boot order=c -display gtk
```

- **UEFI (GPT) ISO-র ক্ষেত্রে:** OVMF boot menu-তে USB/ESP entry দেখা
  যাবে; ISO-র bootloader চালু হবে।
- **MBR/BIOS ISO-র ক্ষেত্রে:** SeaBIOS (`-bios` ছাড়া) দিয়ে একইভাবে
  চালিয়ে MBR boot যাচাই করো।
- Boot না হলে: লেখা image-র প্রথম সেক্টর (MBR/GPT) আর ESP-র ফাইল
  তালিকা পরীক্ষা করো — সমস্যা KalaBoot-এর লেখায়, না ISO-তে, তা আলাদা করো।

### ধাপ ৬ — ফলাফল লেখা

- প্রতিটা ধাপের ফল (PASS/FAIL, স্ক্রিনশট/লগ) `docs/g46-test-results.md`-এ
  লেখো — সফল হলেও, ব্যর্থ হলেও।
- FAIL হলে: real-disk write আবার নয় — কোড ঠিক করে আবার ধাপ ৩ থেকে।

---

## ৪. গ্রহণযোগ্যতা (G46 পাস মানে)

- [ ] System disk তিন স্তরে (UI / `is_safe_target` / `write_dd`) block হয়
- [ ] Test disk-এ ISO write + verify PASS (GUI ও CLI — দুই পথে)
- [ ] লেখা disk QEMU+OVMF-এ UEFI boot হয় (GPT ISO) — অথবা MBR ISO-তে BIOS boot হয়
- [ ] কোনো host physical disk-এ লেখা হয়নি
- [ ] ফলাফল `docs/g46-test-results.md`-এ লেখা আছে

---

## ৫. যা এই পদ্ধতিতে যাচাই হয় না

- আসল USB stick-এ লেখা (physical USB passthrough আলাদা ধাপ — G46-র
  পর, ব্যবহারকারীর আলাদা অনুমোদনে, একটি খালি spare USB-তে)।
- আসল PC-তে (bare metal) boot — শুধু QEMU-তে boot যাচাই হয়।
- Secure Boot-সহ boot — OVMF-এ Secure Boot enable করে আলাদা যাচাই লাগবে।
