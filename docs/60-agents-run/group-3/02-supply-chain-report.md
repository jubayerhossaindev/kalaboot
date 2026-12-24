# Agent 2 — Supply Chain Report (Dependency যাচাই)

> তারিখ: 2026-12-24 | Group 3, Agent 2 | উৎস: `Cargo.lock` (88 প্যাকেজ)
> + স্থানীয় cargo registry cache (`~/.cargo/registry/src/`)।
> পদ্ধতি: প্রতিটি প্যাকেজের `Cargo.toml`-এর `license` ক্ষেত্র পড়া হয়েছে।
> `cargo-audit` / `cargo-deny` এই VM-এ ইনস্টল নেই — তাই **RUSTSEC
> advisory যাচাই করা হয়নি** (বাকি কাজ, নিচে দেখুন)। কোনো dependency
> ইনস্টল/আপডেট করা হয়নি, `Cargo.lock` বদলানো হয়নি।

## ১. সারসংক্ষেপ

- মোট প্যাকেজ: **88** (workspace crate 3টি + registry crate 85টি)।
  - লক্ষ্য করুন: পুরনো SBOM (`docs/sbom.md`, 2026-12-23) বলেছিল 82টি —
    lock ফাইল এরপর বেড়েছে; SBOM আপডেট করা দরকার।
- স্থানীয়ভাবে লাইসেন্স যাচাই হয়েছে: **77টি**।
- যাচাই হয়নি (স্থানীয় cache-এ নেই): **11টি** — নিচে §৩ দেখুন।
- যাচাই হওয়া 77টির **সবগুলোই permissive** (MIT / Apache-2.0 পরিবার,
  Unlicense, Zlib, 0BSD, Unicode-3.0)। **কোনো GPL/LGPL/AGPL dependency নেই।**
- GPLv3 প্রজেক্ট হিসেবে এটি ভালো: permissive dependency GPLv3-এর সঙ্গে সামঞ্জস্যপূর্ণ।

## ২. লাইসেন্স বণ্টন (যাচাই হওয়া 77টি)

| License | সংখ্যা |
|---|---:|
| MIT OR Apache-2.0 | 57 |
| Apache-2.0 OR MIT | 3 |
| MIT | 6 |
| Unlicense OR MIT | 2 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2 |
| MIT/Apache-2.0 | 2 |
| 0BSD OR MIT OR Apache-2.0 | 1 |
| MIT OR Zlib OR Apache-2.0 | 1 |
| Apache-2.0 | 1 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 1 |
| Zlib | 1 |

## ৩. যাচাই হয়নি — 11টি (কারণসহ)

| Crate | Version | কারণ |
|---|---|---|
| kalaboot-cli, kalaboot-core | 0.1.0 | workspace crate — GPL-3.0-only (জানা) |
| kalaboot-windows | 1.0.0 | workspace crate — GPL-3.0-only (জানা) |
| r-efi | 7.2.0 | Windows-শুধু transitive dep; Linux cache-এ নেই |
| serde_derive | 1.0.230 | Linux cache-এ extract হয়নি |
| windows_aarch64_msvc, windows_aarch64_gnullvm, windows_i686_gnu, windows_i686_gnullvm, windows_i686_msvc, windows_x86_64_gnullvm | 0.52.6 | Windows target-শুধু crate; Linux build-এ নামে না |

এই 8টি registry crate-এর লাইসেন্স crates.io-তে সাধারণত MIT OR Apache-2.0
(`windows-*`, `r-efi`, `serde_derive`) — কিন্তু **এই রিপোর্টে তা যাচাই করা
হয়নি**, শুধু অনুমান হিসেবে লেখা হলো। Windows runner-এ (CI) `cargo deny`
বা license চেক চালিয়ে যাচাই করতে হবে।

## ৪. Direct dependency (মূল নির্ভরতা)

| Crate | Version | License (যাচাই করা) | কাজ |
|---|---|---|---|
| thiserror | 2.0.24 | MIT OR Apache-2.0 | error enum |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | SHA-256/512 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | zip/gzip (WUE/ISO) |
| clap | 4.6.10 | MIT OR Apache-2.0 | CLI |
| libc | 0.2.192 | MIT OR Apache-2.0 | Unix FFI (core) |
| windows | 0.58.0 | MIT OR Apache-2.0 | Win32 API |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | dev-dependency (test) |
| assert_cmd, predicates | 2.2.2 / 3.1.4 | MIT OR Apache-2.0 | dev-dependency (CLI test) |

**নিরাপত্তা-সংবেদনশীল পর্যবেক্ষণ:** `sha2` (hash) ও `flate2`
(decompression) সরাসরি অবিশ্বস্ত ইনপুট (ISO/zip) প্রক্রিয়া করে — এদের
আপডেটে বিশেষ নজর দিতে হবে। `regex` (1.13.2) আছে — ReDoS ঝুঁকির জন্য
শুধু ছোট, নির্দিষ্ট pattern-এ ব্যবহারের নিয়ম রাখা উচিত।

## ৫. যা করা হয়নি (সৎ সীমা)

1. **RUSTSEC advisory চেক হয়নি** — `cargo-audit` ইনস্টল নেই, নেটওয়ার্ক
   advisory DB টানা হয়নি। CI-তে `cargo audit` (free, GitHub Action)
   যোগ করা বাকি।
2. **Windows-শুধু 8টি crate-এর লাইসেন্স স্থানীয়ভাবে যাচাই হয়নি** (§৩)।
3. **SBOM পুরনো** — `docs/sbom.md` + `kalaboot-sbom.cyclonedx.json`
   (82 প্যাকেজ) বনাম বর্তমান lock (88 প্যাকেজ)। SBOM পুনরায় তৈরি বাকি।
4. কোনো crate-র source কোড audit করা হয়নি (শুধু metadata)।

## ৬. সুপারিশ (বিনামূল্যে)

1. CI-তে যোগ করুন (free): `cargo audit` + `cargo deny check licenses`
   (allowlist: MIT, Apache-2.0, Unlicense, Zlib, 0BSD, Unicode-3.0,
   BSD-*, ISC; deny: GPL/LGPL/AGPL dependency)।
2. `Cargo.lock` কমিট রাখা বাধ্যতামূলক — reproducible build-এর ভিত্তি।
3. SBOM প্রতিটি release-এ পুনরায় তৈরি করা (`cargo-cyclonedx` বা Syft)।
4. Direct dependency বাড়ানোর আগে: ছোট, সুপরিচিত, maintained crate
   বাছা; `cargo tree` দিয়ে transitive dependency দেখা।

## ৭. পূর্ণ লাইসেন্স তালিকা (88টি)

| Crate | Version | License |
|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| aho-corasick | 1.1.5 | Unlicense OR MIT |
| anstream | 1.0.1 | MIT OR Apache-2.0 |
| anstyle | 1.0.15 | MIT OR Apache-2.0 |
| anstyle-parse | 1.0.1 | MIT OR Apache-2.0 |
| anstyle-query | 1.1.6 | MIT OR Apache-2.0 |
| anstyle-wincon | 3.0.12 | MIT OR Apache-2.0 |
| assert_cmd | 2.2.2 | MIT OR Apache-2.0 |
| autocfg | 1.5.2 | Apache-2.0 OR MIT |
| bitflags | 2.13.2 | MIT OR Apache-2.0 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 |
| bstr | 1.14.0 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| clap | 4.6.10 | MIT OR Apache-2.0 |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 |
| clap_derive | 4.6.9 | MIT OR Apache-2.0 |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 |
| colorchoice | 1.0.6 | MIT OR Apache-2.0 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 |
| difflib | 0.4.0 | MIT |
| digest | 0.10.7 | MIT OR Apache-2.0 |
| errno | 0.3.15 | MIT OR Apache-2.0 |
| fastrand | 2.5.0 | Apache-2.0 OR MIT |
| flate2 | 1.1.11 | MIT OR Apache-2.0 |
| float-cmp | 0.10.0 | MIT |
| generic-array | 0.14.7 | MIT |
| getrandom | 0.4.4 | MIT OR Apache-2.0 |
| heck | 0.5.0 | MIT OR Apache-2.0 |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 |
| kalaboot-cli | 0.1.0 | NOT-IN-LOCAL-CACHE |
| kalaboot-core | 0.1.0 | NOT-IN-LOCAL-CACHE |
| kalaboot-windows | 1.0.0 | NOT-IN-LOCAL-CACHE |
| libc | 0.2.192 | MIT OR Apache-2.0 |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| memchr | 2.8.4 | Unlicense OR MIT |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| normalize-line-endings | 0.3.0 | Apache-2.0 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 |
| once_cell | 1.21.4 | MIT OR Apache-2.0 |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 |
| predicates | 3.1.4 | MIT OR Apache-2.0 |
| predicates-core | 1.0.10 | MIT OR Apache-2.0 |
| predicates-tree | 1.0.13 | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| r-efi | 7.2.0 | NOT-IN-LOCAL-CACHE |
| regex | 1.13.2 | MIT OR Apache-2.0 |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| serde_core | 1.0.230 | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | NOT-IN-LOCAL-CACHE |
| sha2 | 0.10.9 | MIT OR Apache-2.0 |
| simd-adler32 | 0.3.10 | MIT |
| strsim | 0.11.1 | MIT |
| syn | 2.0.119 | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| tempfile | 3.27.0 | MIT OR Apache-2.0 |
| termtree | 0.5.1 | MIT |
| thiserror | 2.0.24 | MIT OR Apache-2.0 |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT |
| version_check | 0.9.5 | MIT/Apache-2.0 |
| wait-timeout | 0.2.1 | MIT/Apache-2.0 |
| windows | 0.58.0 | MIT OR Apache-2.0 |
| windows-core | 0.58.0 | MIT OR Apache-2.0 |
| windows-implement | 0.58.0 | MIT OR Apache-2.0 |
| windows-interface | 0.58.0 | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| windows-link | 0.101.0 | MIT OR Apache-2.0 |
| windows-result | 0.2.0 | MIT OR Apache-2.0 |
| windows-strings | 0.1.0 | MIT OR Apache-2.0 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 |
| windows_aarch64_gnullvm | 0.52.6 | NOT-IN-LOCAL-CACHE |
| windows_aarch64_msvc | 0.52.6 | NOT-IN-LOCAL-CACHE |
| windows_i686_gnu | 0.52.6 | NOT-IN-LOCAL-CACHE |
| windows_i686_gnullvm | 0.52.6 | NOT-IN-LOCAL-CACHE |
| windows_i686_msvc | 0.52.6 | NOT-IN-LOCAL-CACHE |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 |
| windows_x86_64_gnullvm | 0.52.6 | NOT-IN-LOCAL-CACHE |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 |
| zlib-rs | 0.6.10 | Zlib |
