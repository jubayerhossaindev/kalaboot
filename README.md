# KalaBoot — Bootable USB Creator

> **KalaBoot** — Rufus-এর মতো bootable USB টুল, সম্পূর্ণ Rust-এ লেখা।
> KalaBoot is a Rufus-like bootable USB creator, written entirely in Rust.

**লাইসেন্স / License:** GNU GPLv3 — দেখুন [LICENSE](LICENSE) ও [NOTICE](NOTICE)।
KalaBoot is a port of Rufus (Copyright Pete Batard, GPLv3) — নতুন করে Rust-এ
লেখা; Rufus-এর কোনো code/icon/asset কপি করা হয়নি।

---

## ⚠️ নিরাপত্তা সতর্কতা / Safety warning

**KalaBoot ডিস্কের সব ডেটা মুছে ফেলে।** লেখার আগে:

1. `kalaboot-cli list` দিয়ে নিশ্চিত হোন কোন ডিস্কটা আপনার USB।
2. KalaBoot **কখনো system disk-এ লেখে না** — system disk ও non-removable
   disk সবসময় block করা থাকে (`is_safe_target`)।
3. `write`-এ `--yes` লাগবেই — ভুলে লেখা আটকাতে।

**KalaBoot erases the target disk completely.** Before writing:

1. Run `kalaboot-cli list` and confirm which disk is your USB stick.
2. KalaBoot **never writes to the system disk** — system and
   non-removable disks are always blocked (`is_safe_target`).
3. `write` requires `--yes` — so an accidental write cannot happen.

> পরীক্ষায় (tests) কখনো আসল ডিস্ক ব্যবহার করা হয় না — শুধু temp ফাইল।
> Tests never touch a real disk — temp files only.

---

## বৈশিষ্ট্য / Features (Core — Phases 30–49, Format 58–59)

| কাজ | অবস্থা |
|---|---|
| Disk list — নাম, size, serial, removable, system-disk blocklist | ✅ |
| ISO 9660 analyse — El Torito BIOS/UEFI boot, Windows শনাক্ত | ✅ |
| SHA-256 verify — লেখার আগে (`sha256_file`, 1 MiB chunk) | ✅ |
| DD write — progress (%, MB/s, ETA), cancel | ✅ |
| Verify-after-write — লেখার পর আবার SHA-256 মেলানো | ✅ |
| GPT / MBR partition writer | ✅ |
| FAT32 formatter (native Rust: BPB, FATs, root dir) | ✅ |
| NTFS — OS format path (FormatEx/VDS), UEFI:NTFS split | 📄 সিদ্ধান্ত: `format::ntfs_strategy()` |

## বিল্ড / Build

```sh
# Rust toolchain (rustup) লাগবে — cargo 1.100+ 
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Windows টার্গেট চেক (Linux থেকে):

```sh
rustup target add x86_64-pc-windows-msvc
cargo check -p kalaboot-core --target x86_64-pc-windows-msvc
```

## ব্যবহার / Usage

```sh
# ডিস্কের তালিকা — SAFE চিহ্নিত ডিস্কেই লেখা যায়
kalaboot-cli list

# ISO যাচাই — Windows/UEFI/BIOS শনাক্ত + SHA-256
kalaboot-cli verify Win11_23H2_English_x64.iso

# লেখা — --yes ছাড়া চলবে না; system disk সবসময় refused
kalaboot-cli write --iso Win11_23H2_English_x64.iso --disk 1 --yes
```

লেখার সময় progress দেখায়: `% + MB/s + ETA`। লেখা শেষে আবার verify হয় —
মিললে `READY`, না মিললে error।

## Workspace কাঠামো / Layout

```
kalaboot/
├── Cargo.toml                  # workspace (core, cli, windows)
├── LICENSE                     # GPLv3 (full text)
├── NOTICE                      # Rufus attribution
├── crates/
│   ├── kalaboot-core/          # disk, iso, hash, write, format
│   │   ├── src/{lib,disk,iso,hash,write,error}.rs
│   │   ├── src/format/mod.rs   # GPT/MBR/FAT32 + ntfs_strategy()
│   │   └── tests/core_api.rs
│   ├── kalaboot-cli/           # clap CLI: list / verify / write
│   └── kalaboot-windows/       # Windows GUI backend (native Win32)
└── docs/                       # PRD, planning, UI reference
```

## বাজেট / Budget

**০ টাকা** — সব free: Rust, GitHub, GitHub Actions। কোনো paid crate,
signing certificate, domain বা hosting নেই।

## আরও তথ্য

- PRD: `docs/phase-10-prd-draft.md` (৪০টি FR)
- Planning ও বাজেট: `docs/phase-4-planning-and-budget.md`
- UI reference: `docs/ui/kalaboot-final-ui-approved.webp`
