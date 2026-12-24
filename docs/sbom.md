# KalaBoot — SBOM (Software Bill of Materials)

> তারিখ: 2026-12-24 | উৎস: `Cargo.lock` + স্থানীয় registry cache | ফরম্যাট: CycloneDX 1.6 JSON — `docs/kalaboot-sbom.cyclonedx.json`
>
> **স্থিতি:** স্থানীয়ভাবে আবার তৈরি (100-agent run report-এর P1 — আগের SBOM-এ ৩১টি প্যাকেজ missing ছিল)। `cargo-cyclonedx` এই VM-এ ইনস্টল নেই, তাই `Cargo.lock` থেকে সরাসরি তৈরি। GitHub CI-তে `anchore/sbom-action` (Syft) আবার তৈরি করবে — সেটি এখনো চলেনি (repo push হয়নি), তাই CI SBOM **untested**।

## সারাংশ

- মোট প্যাকেজ: **115** (workspace crate 3টি + registry crate 112টি)
- সব registry crate crates.io থেকে।
- যাচাই: **SBOM component 115 = Cargo.lock প্যাকেজ 115** — missing ০, অতিরিক্ত ০।
- লাইসেন্স যাচাই: **115/115** — আগের ৯টি `NOT-VERIFIED-LOCALLY` এখন সব যাচাইকৃত (নিচে দেখুন)।
- SHA-256 checksum: ১১২টি registry crate-র সবগুলো `Cargo.lock`-এর checksum-এর সঙ্গে মিলেছে।

## লাইসেন্স বণ্টন

- `MIT OR Apache-2.0`: 78টি
- `Apache-2.0 OR MIT`: 12টি
- `MIT`: 8টি
- `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`: 3টি
- `GPL-3.0-only`: 3টি
- `BSD-2-Clause OR Apache-2.0 OR MIT`: 2টি
- `Unlicense OR MIT`: 2টি
- `(MIT OR Apache-2.0) AND Unicode-3.0`: 1টি
- `0BSD OR MIT OR Apache-2.0`: 1টি
- `Apache-2.0`: 1টি
- `BSD-3-Clause`: 1টি
- `MIT OR Apache-2.0 OR LGPL-2.1-or-later`: 1টি
- `MIT OR Zlib OR Apache-2.0`: 1টি
- `Zlib`: 1টি

## GPL যাচাই — ফলাফল

- **বাইরের (third-party) dependency-তে GPL / AGPL: ০টি।** KalaBoot-এর GPL-3.0-only লাইসেন্সের সঙ্গে সাংঘর্ষিক কোনো strong-copyleft dependency নেই।
- `GPL-3.0-only`: শুধু **৩টি নিজের workspace crate** — `kalaboot-core`, `kalaboot-cli`, `kalaboot-windows` (KalaBoot নিজেই GPLv3, Rufus-এর 1:1 port হিসেবে)।
- **১টি LGPL উল্লেখ আছে, GPL নয়:** `r-efi 7.2.0` — `MIT OR Apache-2.0 OR LGPL-2.1-or-later`। এটি OR-তালিকা, অর্থাৎ MIT বা Apache-2.0 শর্তে ব্যবহার করা যায়; LGPL শুধু একটি বিকল্প হিসেবে তালিকায় আছে, বাধ্যতামূলক নয়। তাই এটিকে GPL dependency হিসেবে গোনা হয়নি — তবে নজরে রাখার মতো একমাত্র copyleft-সম্পর্কিত এন্ট্রি এটিই।

## যাচাই ফলাফল (2026-12-24, পুনর্নির্মাণের পর)

| যাচাই | ফলাফল |
|---|---|
| Cargo.lock প্যাকেজ সংখ্যা | 115 |
| SBOM component সংখ্যা | 115 |
| SBOM-এ missing প্যাকেজ | ০ |
| SBOM-এ অতিরিক্ত component | ০ |
| লাইসেন্স যাচাইকৃত | 115/115 |
| SHA-256 checksum মিল | 112/112 (registry crate) |
| GPL / AGPL dependency | ০ |
| CycloneDX সংস্করণ | 1.6 (`bomFormat: CycloneDX`, বৈধ UUID serialNumber) |

## আগের ঘাটতি যা এবার ঠিক হয়েছে

1. **৯টি প্যাকেজের লাইসেন্স যাচাইকৃত:** আগের SBOM-এ এগুলোর লাইসেন্স ফাঁকা ছিল, কারণ এই Linux VM-এ এগুলো ডাউনলোডই হয়নি (Windows-target / wasm / proc-macro dependency)। `cargo fetch` দিয়ে .crate ফাইল নামিয়ে প্রতিটির `Cargo.toml` থেকে লাইসেন্স নেওয়া হয়েছে:
   - `r-efi 7.2.0` — MIT OR Apache-2.0 OR LGPL-2.1-or-later
   - `serde_derive 1.0.230` — MIT OR Apache-2.0
   - `wasi 0.11.1+wasi-snapshot-preview1` — Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
   - `windows_aarch64_gnullvm 0.52.6`, `windows_i686_gnu 0.52.6`, `windows_i686_gnullvm 0.52.6`, `windows_i686_msvc 0.52.6`, `windows_x86_64_gnullvm 0.52.6` — MIT OR Apache-2.0
   - `zerocopy-derive 0.8.66` — BSD-2-Clause OR Apache-2.0 OR MIT
2. **৩টি লাইসেন্স SPDX আকারে ঠিক করা হয়েছে:** upstream-এ `MIT/Apache-2.0` (slash-রূপ, বৈধ SPDX expression নয়) লেখা ছিল — `num-bigint-dig 0.8.6`, `version_check 0.9.5`, `wait-timeout 0.2.1` — SBOM-এ `MIT OR Apache-2.0` হিসেবে লেখা হয়েছে।
3. **serialNumber এখন আসল UUID** (আগে ছিল `urn:uuid:kalaboot-sbom-2026-12-24`, যা বৈধ UUID নয়) এবং timestamp পুনর্নির্মাণের সময়ের।

## পূর্ণ তালিকা

| Crate | Version | License | উৎস |
|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | crates.io |
| aho-corasick | 1.1.5 | Unlicense OR MIT | crates.io |
| anstream | 1.0.1 | MIT OR Apache-2.0 | crates.io |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | crates.io |
| anstyle-parse | 1.0.1 | MIT OR Apache-2.0 | crates.io |
| anstyle-query | 1.1.6 | MIT OR Apache-2.0 | crates.io |
| anstyle-wincon | 3.0.12 | MIT OR Apache-2.0 | crates.io |
| assert_cmd | 2.2.2 | MIT OR Apache-2.0 | crates.io |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | crates.io |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | crates.io |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | crates.io |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | crates.io |
| bstr | 1.14.0 | MIT OR Apache-2.0 | crates.io |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crates.io |
| clap | 4.6.10 | MIT OR Apache-2.0 | crates.io |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | crates.io |
| clap_derive | 4.6.9 | MIT OR Apache-2.0 | crates.io |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | crates.io |
| colorchoice | 1.0.6 | MIT OR Apache-2.0 | crates.io |
| const-oid | 0.9.6 | Apache-2.0 OR MIT | crates.io |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | crates.io |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | crates.io |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | crates.io |
| der | 0.7.10 | Apache-2.0 OR MIT | crates.io |
| difflib | 0.4.0 | MIT | crates.io |
| digest | 0.10.7 | MIT OR Apache-2.0 | crates.io |
| errno | 0.3.15 | MIT OR Apache-2.0 | crates.io |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | crates.io |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | crates.io |
| float-cmp | 0.10.0 | MIT | crates.io |
| generic-array | 0.14.7 | MIT | crates.io |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | crates.io |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | crates.io |
| heck | 0.5.0 | MIT OR Apache-2.0 | crates.io |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | crates.io |
| kalaboot-cli | 0.1.0 | GPL-3.0-only | workspace |
| kalaboot-core | 0.1.0 | GPL-3.0-only | workspace |
| kalaboot-windows | 1.0.0 | GPL-3.0-only | workspace |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | crates.io |
| libc | 0.2.192 | MIT OR Apache-2.0 | crates.io |
| libm | 0.2.16 | MIT | crates.io |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crates.io |
| memchr | 2.8.4 | Unlicense OR MIT | crates.io |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | crates.io |
| normalize-line-endings | 0.3.0 | Apache-2.0 | crates.io |
| num-bigint-dig | 0.8.6 | MIT OR Apache-2.0 | crates.io |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | crates.io |
| num-iter | 0.1.46 | MIT OR Apache-2.0 | crates.io |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | crates.io |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | crates.io |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | crates.io |
| pem-rfc7468 | 0.7.0 | Apache-2.0 OR MIT | crates.io |
| pkcs1 | 0.7.5 | Apache-2.0 OR MIT | crates.io |
| pkcs8 | 0.10.2 | Apache-2.0 OR MIT | crates.io |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | crates.io |
| predicates | 3.1.4 | MIT OR Apache-2.0 | crates.io |
| predicates-core | 1.0.10 | MIT OR Apache-2.0 | crates.io |
| predicates-tree | 1.0.13 | MIT OR Apache-2.0 | crates.io |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | crates.io |
| quote | 1.0.47 | MIT OR Apache-2.0 | crates.io |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | crates.io |
| rand | 0.8.8 | MIT OR Apache-2.0 | crates.io |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | crates.io |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | crates.io |
| regex | 1.13.2 | MIT OR Apache-2.0 | crates.io |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | crates.io |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | crates.io |
| rsa | 0.9.10 | MIT OR Apache-2.0 | crates.io |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crates.io |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | crates.io |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | crates.io |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | crates.io |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | crates.io |
| signature | 2.2.0 | Apache-2.0 OR MIT | crates.io |
| simd-adler32 | 0.3.10 | MIT | crates.io |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | crates.io |
| spin | 0.9.9 | MIT | crates.io |
| spki | 0.7.3 | Apache-2.0 OR MIT | crates.io |
| strsim | 0.11.1 | MIT | crates.io |
| subtle | 2.6.1 | BSD-3-Clause | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| syn | 3.0.10 | MIT OR Apache-2.0 | crates.io |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | crates.io |
| termtree | 0.5.1 | MIT | crates.io |
| thiserror | 2.0.24 | MIT OR Apache-2.0 | crates.io |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 | crates.io |
| typenum | 1.20.1 | MIT OR Apache-2.0 | crates.io |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | crates.io |
| version_check | 0.9.5 | MIT OR Apache-2.0 | crates.io |
| wait-timeout | 0.2.1 | MIT OR Apache-2.0 | crates.io |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crates.io |
| windows | 0.58.0 | MIT OR Apache-2.0 | crates.io |
| windows-core | 0.58.0 | MIT OR Apache-2.0 | crates.io |
| windows-implement | 0.58.0 | MIT OR Apache-2.0 | crates.io |
| windows-interface | 0.58.0 | MIT OR Apache-2.0 | crates.io |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | crates.io |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | crates.io |
| windows-result | 0.2.0 | MIT OR Apache-2.0 | crates.io |
| windows-strings | 0.1.0 | MIT OR Apache-2.0 | crates.io |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | crates.io |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | crates.io |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | crates.io |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | crates.io |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | crates.io |
| zlib-rs | 0.6.10 | Zlib | crates.io |
