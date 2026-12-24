# Agent 10 — ARM64 Windows Support: ফাঁক ও পরিকল্পনা

তারিখ: 2026-12-24 | Group 6

## ১. বর্তমান অবস্থা (যাচাই করা)

| বিষয় | অবস্থা |
|---|---|
| ইনস্টল করা Rust target | শুধু `x86_64-pc-windows-msvc`, `x86_64-pc-windows-gnu`, `x86_64-unknown-linux-gnu` — **কোনো `aarch64` target ইনস্টল নেই** |
| CI | `.github/workflows/ci.yml` — `ubuntu-latest`, `windows-latest` (x86_64); ARM runner/target নেই। `windows-gui-test.yml` — শুধু x86_64 বাইনারি, 10 MB size check |
| Cargo.toml | workspace-এ কোনো `[target.aarch64-...]` সেকশন নেই; version 0.1.0 |
| `windows` crate 0.58 | ARM64 Windows-এ চলে (crate-টি arch-agnostic), তবে এই VM-এ যাচাই করা হয়নি |

## ২. কোডে ARM-সংক্রান্ত যা ইতিমধ্যে আছে (ভালো খবর)

- **PE/COFF machine type:** `pe_parser.rs` — `IMAGE_FILE_MACHINE_ARM` (0x01C0), `IMAGE_FILE_MACHINE_ARM64` (0xAA64) constant আছে।
- **Secure Boot arch:** `secureboot.rs` — `Arch` enum-এ `Arm32`/`Arm64`, `machine_to_arch(0xAA64) → Arch::Arm64` (টেস্টসহ)।
- **Update channel:** `net.rs` — `parse_update(body, "arm64")` — ARM64 ডাউনলোড URL (`download_url_arm64`) পড়া যায়; x64 না মিললে plain `download_url`-এ fallback (টেস্টসহ)।
- **ISO arch শনাক্তকরণ:** `iso_ext.rs` / `pe_parser.rs` — `-arm64`/`-aarch64` suffix শনাক্তকরণ; `secureboot.rs`-এ `"arm"` EFI arch নাম।
- **অর্থ:** ISO/PE/Secure Boot স্তরে ARM64 চেনা যায় — **ফাঁকটা বাইনারি/build স্তরে, detection স্তরে নয়।**

## ৩. ফাঁক (কী নেই)

1. **ARM64 বাইনারি build হয় না** — target ইনস্টল নেই, CI-তে নেই, cross-compile সেটআপ নেই।
2. **ARM64 Windows-এ পরীক্ষা হয়নি** — Win32 API কল (`disk.rs`-এর IOCTL, `dev_ext.rs`-এর stub) ARM64-এ একইভাবে কাজ করবে কি না, যাচাই হয়নি। তাত্ত্বিকভাবে হ্যাঁ (একই Win32 API), কিন্তু পরীক্ষা ছাড়া দাবি করা যাবে না।
3. **ARM64 UEFI bootloader পথ:** `write_gpt` + ESP-তে `bootmgfw.efi` (ARM64) — ISO থেকে আসে, KalaBoot শুধু কপি করে; তবে ARM64 ISO-র El Torito/ESP শনাক্তকরণ পরীক্ষা হয়নি।
4. **x64 emulation বিভ্রান্তি:** ARM64 Windows-এ x64 KalaBoot emulation-এ চলতে পারে — কিন্তু disk IOCTL + admin elevation emulation-এ পরীক্ষা হয়নি; native ARM64-ই সঠিক পথ।
5. **Syslinux/GRUB (BIOS) on ARM:** ARM64-এ Legacy BIOS নেই — ARM64-এ শুধু UEFI পথ; MBR/BIOS অপশন ARM64 build-এ লুকানো/নিষ্ক্রিয় করা উচিত (নইলে ব্যবহারকারী unbootable USB বানাবে)।

## ৪. পরিকল্পনা (ক্রম অনুযায়ী, বাজেট ০)

| ধাপ | কাজ | খরচ |
|---|---|---|
| 1 | `rustup target add aarch64-pc-windows-msvc` + `cargo build --target aarch64-pc-windows-msvc` (এই VM-এ নয় — Windows ARM64 toolchain লাগে না, cross-compile Linux থেকেও হয়; তবে link-এর জন্য `lld` লাগতে পারে) | ০ |
| 2 | CI-তে ARM64 build job যোগ করা (`ci.yml`-এ matrix-এ `aarch64-pc-windows-msvc`) | ০ (GitHub Actions free) |
| 3 | ARM64 Windows VM/ডিভাইসে smoke test: `list` + DD write + UEFI boot (VM test procedure অনুযায়ী) | ০ (ডিভাইস থাকলে) |
| 4 | ARM64 build-এ MBR/BIOS অপশন নিষ্ক্রিয় করা (UI + core যাচাই) | ০ |
| 5 | রিলিজে `kalaboot-1.0-arm64.exe` প্রকাশ (GitHub Releases) + update channel-এ `download_url_arm64` | ০ |

## ৫. বাকি

- [ ] ধাপ ১: ARM64 target দিয়ে build চেষ্টা (এই রানে করা হয়নি — toolchain যাচাই বাকি)।
- [ ] ধাপ ৩-এর জন্য ARM64 Windows টেস্ট পরিবেশ (ডিভাইস/VM নেই — ব্যবহারকারীর কাছে থাকলে জানাতে হবে)।
- [ ] v1.0-এ ARM64 না থাকলে, README-তে স্পষ্ট লেখা: "v1.0 শুধু x86_64 Windows; ARM64 পরে আসছে"।
