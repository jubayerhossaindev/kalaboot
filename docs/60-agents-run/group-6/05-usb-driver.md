# Agent 5 — USB Driver / Windows USB Stack যাচাই

তারিখ: 2026-12-24 | Group 6

## ১. KalaBoot-এর USB stack আসলে কী (যাচাই করা কোড)

KalaBoot-এর কোনো নিজস্ব USB driver নেই — Rufus-এরও নেই। দুটোই Windows-এর দেওয়া stack ব্যবহার করে:

| স্তর | KalaBoot-এ কোথায় | অবস্থা |
|---|---|---|
| Disk enumeration | `kalaboot-core/src/disk.rs` — Windows: `\\.\PhysicalDriveN`, `IOCTL_STORAGE_QUERY_PROPERTY`, `IOCTL_DISK_GET_DRIVE_GEOMETRY_EX`; Linux: `/sys/block` + `/proc/partitions` | ✅ বাস্তবায়িত |
| Bus type শনাক্তকরণ | `disk.rs` — `STORAGE_BUS_TYPE` 7 = USB; Linux: sysfs path-এ `/usb` | ✅ বাস্তবায়িত |
| USB speed | `kalaboot-core/src/dev_ext.rs` — `UsbSpeed` enum (1.5 Mbps → 80 Gbps USB4), `version_to_speed`/`ssp_to_bps`/`get_max_bps` (pure অংশ) | ✅ pure অংশ বাস্তবায়িত |
| Device restart | `dev_ext.rs` — `cycle_device` / `cycle_port` (Rufus `CycleDevice`/`CyclePort`) | ⚠️ **stub — `NotSupported` ফেরত দেয়** |
| USB properties | `dev_ext.rs` — `get_usb_properties` (Rufus `GetUSBProperties`) | ⚠️ **stub — `NotSupported`** |
| Optical media | `dev_ext.rs` — `get_optical_media` | ⚠️ **stub (শুধু label parsing)** |
| SPTI / SMART | `kalaboot-core/src/smart.rs` — SAT pass-through opcode (0x85/0xA1), USB bridge opcode (Cypress 0x24, JMicron 0xDF, Sunplus 0xF8) | ✅ constants + pure logic; হার্ডওয়্যার পাঠ নেই |

## ২. কেন stub — আসল কারণ (কোডে লেখা আছে)

`dev_ext.rs`-এর মডিউল ডক অনুযায়ী: SetupAPI / CfgMgr / USB-hub ioctl-এর জন্য `setupapi.h`, `cfgmgr32.h`, `usbioctl.h` লাগে — এগুলো চালু করা `windows` 0.58 features-এ নেই। তাই ওই ফাংশনগুলো সৎভাবে `KalabootError::NotSupported` ফেরত দেয়, ভান করে না।

## ৩. যাচাইয়ের চেকলিস্ট (Windows মেশিনে, আসল USB দিয়ে)

1. `kalaboot-cli list` — USB stick দেখায় কি না, `removable=true`, `bus_type=USB`, সঠিক size/serial।
2. USB 2.0 vs USB 3.x stick — speed/property দেখায় কি না (stub থাকলে কী দেখায়, তা নোট করুন)।
3. লেখার পর ডিস্ক "eject"/পুনরায় চেনা — `cycle_device` stub থাকায় Windows-এ ডিস্ক পুনরায় enumerate হতে দেরি হয় কি না।
4. USB hub-এর পেছনে stick, USB-C adapter-এর পেছনে stick — enumeration-এ পার্থক্য আছে কি না।
5. VirtualBox/VMware-এ USB passthrough — এই VM-এ real-disk write নিষিদ্ধ, তাই শুধু `list` পর্যন্ত।

## ৪. সুপারিশ

- **v1.0-এর আগে সিদ্ধান্ত নিতে হবে:** `windows` crate-এর `Win32_Devices_DeviceAndDriverInstallation` (+ `CfgMgr32`) ও `Win32_Devices_Usb` feature চালু করে `cycle_device`/`cycle_port`/`get_usb_properties` বাস্তবায়ন করা, নাকি stub-ই থাকবে।
  - বাস্তবায়ন করলে: লেখার পর ডিস্ক সঠিকভাবে re-enumerate হবে; না করলে: ব্যবহারকারীকে নিজে USB খুলে আবার লাগাতে হতে পারে (Rufus এটা নিজে করে)।
  - খরচ ০ — শুধু কোডের কাজ; কোনো driver signing লাগে না, কারণ এটা Microsoft-এর inbox stack ব্যবহার।
- **কোনো নিজস্ব USB driver (WinUSB/libusb) লাগবে না** — KalaBoot block device হিসেবে লেখে, USB প্রোটোকল স্তরে নামে না। libusb যোগ করা ভুল পথ হবে।
- **কোনো driver signing/publish এই রানে করা হয়নি** (সীমা অনুযায়ী)।

## ৫. বাকি

- [ ] `windows` 0.58-এ প্রয়োজনীয় feature আছে কি না যাচাই করে stub বাস্তবায়নের পরিকল্পনা।
- [ ] আসল Windows + আসল USB-তে `list` ও লেখার পরের re-enumeration পরীক্ষা (VM test procedure: `docs/g46-vm-test-procedure.md`)।
