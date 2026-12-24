# Agent 20 — ARM64 Support: Target ইনস্টল + Check পাস + CI Plan (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/10-arm-support.md`
(ফাঁক ছিল: কোনো `aarch64` target নেই, CI-তে ARM নেই — এই রানে ধাপ ১ মিটেছে)

## এই রানে যা করা হয়েছে (আসল কাজ, অনুমান নয়)

### ১. `aarch64-pc-windows-msvc` target ইনস্টল করা হয়েছে

```sh
rustup target add aarch64-pc-windows-msvc   # rust-std ডাউনলোড + ইনস্টল, ফ্রি
rustup target list --installed
# aarch64-pc-windows-msvc
# x86_64-pc-windows-gnu
# x86_64-pc-windows-msvc
# x86_64-unknown-linux-gnu
```

### ২. `cargo check` ARM64-এ পাস — তিনটি crate-ই

| Crate | কমান্ড | ফলাফল |
|---|---|---|
| `kalaboot-core` | `cargo check -p kalaboot-core --target aarch64-pc-windows-msvc` | ✅ পাস (32.78s) |
| `kalaboot-cli` | `cargo check -p kalaboot-cli --target aarch64-pc-windows-msvc` | ✅ পাস (27.92s) |
| `kalaboot-windows` (GUI) | `cargo check -p kalaboot-windows --target aarch64-pc-windows-msvc` | ✅ পাস (46.78s), **116টি warning** — আগে থেকেই আছে (x86_64-এও), ARM-নির্দিষ্ট নয় |

অর্থ: `windows` 0.58 crate arch-agnostic বলে core/CLI/GUI-র কোড ARM64-এ
compile হয়। **ফাঁকটা এখন আর build স্তরে নেই — পরীক্ষার স্তরে।**

## ৩. CI plan (doc — workflow ফাইল এই agent-এর সীমার বাইরে বলে কোডে যোগ করা হয়নি)

`.github/workflows/ci.yml`-এর matrix-এ যোগ করার draft (পরের রান/maintainer-এর জন্য):

```yaml
strategy:
  matrix:
    include:
      - os: windows-latest
        target: x86_64-pc-windows-msvc
      - os: windows-latest
        target: aarch64-pc-windows-msvc   # ← নতুন job
steps:
  - uses: dtolnay/rust-toolchain@stable
    with:
      targets: ${{ matrix.target }}
  - run: cargo check -p kalaboot-core -p kalaboot-cli -p kalaboot-windows
      --target ${{ matrix.target }}
```

- খরচ ০ (GitHub Actions free tier)। Release-এ artifact নাম:
  `kalaboot-1.0-arm64.exe` (x64: `kalaboot-1.0-x64.exe` থেকে আলাদা)।
- Update channel-এ `download_url_arm64` ইতিমধ্যে আছে (`net.rs` —
  Group 6 যাচাই করেছে), তাই release-এর পর ARM64 URL স্বয়ংক্রিয়ভাবে মিলবে।

## যা আগে থেকেই ARM-সচেতন ছিল (Group 6-এর ফল, অপরিবর্তিত)

- `pe_parser.rs` — `IMAGE_FILE_MACHINE_ARM64` (0xAA64)।
- `secureboot.rs` — `Arch::Arm64`, `machine_to_arch(0xAA64)` (টেস্টসহ)।
- `net.rs` — `parse_update(body, "arm64")` → `download_url_arm64`।
- ISO arch শনাক্তকরণ — `-arm64`/`-aarch64` suffix।

## বাকি (সৎভাবে)

- [ ] **ARM64 Windows ডিভাইস/VM-এ smoke test হয়নি** — `list` + DD write +
  UEFI boot। এই VM-এ ARM64 Windows নেই; ডিভাইস থাকলে ব্যবহারকারীকে জানাতে হবে।
- [ ] ARM64 build-এ MBR/BIOS অপশন লুকানো/নিষ্ক্রিয় করা (ARM64-এ Legacy BIOS
  নেই — UI + core যাচাই; Agent 19-এর MBR কাজের সঙ্গে বাঁধা)।
- [ ] CI-তে ARM64 job যোগ করা (উপরের draft অনুযায়ী — workflow ফাইল এডিট বাকি)।
- [ ] `cargo build --release --target aarch64-pc-windows-msvc` দিয়ে আসল
  ARM64 exe তৈরি + আকার মাপা (check পাস হয়েছে, link/build হয়নি — link-এর
  জন্য Windows ARM64 linker লাগতে পারে)।
- [ ] v1.0-এ ARM64 না থাকলে README-তে স্পষ্ট লেখা: "v1.0 শুধু x86_64 Windows;
  ARM64 পরে আসছে"।
