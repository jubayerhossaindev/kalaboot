# Group 5 — Windows GUI / Windows API Research (Agent 1–2)

তারিখ: 2026-12-24। যাচাই: কোড পড়ে + টেস্ট। আসল Windows-এ চালানো হয়নি।

## ১. Windows GUI — Figma ৮ স্ক্রিন বনাম কোড

- Figma সোর্স: `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` — Step 1–8 সবগুলোই আছে
  (Step 1 Windows 11 main frame, Step 8 Warning dialog · START সহ)।
- GUI কোড: `crates/kalaboot-windows/src/app.rs` (৩,০৬৬ লাইন), `state.rs` (৭০৫ লাইন)।
- Rufus-parity কন্ট্রোল কোডে আছে (টেস্টে পিন করা: `g5_gui_source_has_rufus_parity_controls`):
  `ID_START`, `PartitionScheme` (GPT/MBR), `TargetSystem` (UEFI/BIOS),
  `FileSystem` (NTFS/FAT32), `volume_label`, START বোতাম রং `#0B6E2F` (সবুজ,
  সাদা লেখায় কনট্রাস্ট ৬.৪:১)।
- `state.rs`-এ: `Status`, `WriteMode`, `FileSystem`, `ClusterSize`,
  `PartitionScheme`, `TargetSystem`, `AppState`, `start_enabled()`,
  `apply_iso_auto()` (ISO দেখে GPT/UEFI অটো-সিলেকশন), `selected_disk_blocked()`।
- ISO মোডে NTFS নেই — কোডে স্পষ্ট সতর্কতা আছে (UEFI:NTFS bootloader লাগবে)।

## ২. Windows API Research

- `kalaboot-core` Windows-এ `windows 0.58` ক্রেট ব্যবহার করে: VDS, USB,
  WinTrust, Registry, RestartManager, ISCSI/VirtualDiskService সহ।
- ডিস্ক এনুমারেশন: `\\.\PhysicalDriveN`, `IOCTL_STORAGE_QUERY_PROPERTY`,
  `IOCTL_DISK_GET_DRIVE_GEOMETRY_EX` (lib.rs ডক অনুযায়ী)।
- GUI-তে Win32: `app.rs`, `dialogs.rs`, `dwm.rs`, `taskbar.rs`, `uia.rs`
  (UI Automation), `subclass.rs`, `darkmode_ext.rs`।

## সীমা (সৎভাবে)

- GUI আসল Windows-এ একবারও চালানো হয়নি — শুধু কোড পড়ে যাচাই।
  Linux-এ `kalaboot-windows` শুধু stub `main` ("KalaBoot GUI needs Windows")।
- GitHub Actions `windows-gui-test.yml` এখনো চলেনি (repo push হয়নি)।
- Figma-র পিক্সেল-স্তরের মিল (spacing/padding) চোখে দেখে যাচাই হয়নি —
  শুধু কন্ট্রোল/ফ্লো-স্তরের মিল যাচাই হয়েছে।
