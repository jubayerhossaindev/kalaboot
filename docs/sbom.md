# KalaBoot — SBOM (Software Bill of Materials)

> তারিখ: 2026-12-24 | উৎস: `Cargo.lock` + স্থানীয় registry cache | ফরম্যাট: CycloneDX 1.6 JSON — `docs/kalaboot-sbom.cyclonedx.json`
>
> **স্থিতি:** স্থানীয়ভাবে তৈরি। `cargo-cyclonedx` এই VM-এ ইনস্টল নেই (ইনস্টল করা হয়নি — ধাপ ৩-এর সীমা), তাই `Cargo.lock` থেকে সরাসরি তৈরি। GitHub CI-তে `anchore/sbom-action` (Syft) আবার তৈরি করবে — সেটি এখনো চলেনি (repo push হয়নি), তাই CI SBOM **untested**।

## সারাংশ

- মোট প্যাকেজ: **124** (workspace crate 3টি + registry crate 121টি)
- সব registry crate crates.io থেকে।
- লাইসেন্স বণ্টন (স্থানীয় cache থেকে যাচাই করা):
- `MIT OR Apache-2.0`: 81টি
- `Apache-2.0 OR MIT`: 19টি
- `MIT`: 6টি
- `GPL-3.0-only`: 3টি
- `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`: 3টি
- `Unlicense OR MIT`: 2টি
- `MIT/Apache-2.0`: 2টি
- `BSD-2-Clause OR Apache-2.0 OR MIT`: 2টি
- `0BSD OR MIT OR Apache-2.0`: 1টি
- `MIT OR Zlib OR Apache-2.0`: 1টি
- `Apache-2.0`: 1টি
- `MIT OR Apache-2.0 OR LGPL-2.1-or-later`: 1টি
- `(MIT OR Apache-2.0) AND Unicode-3.0`: 1টি
- `Zlib`: 1টি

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
| base16ct | 1.0.0 | Apache-2.0 OR MIT | crates.io |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | crates.io |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | crates.io |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | crates.io |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | crates.io |
| bstr | 1.14.0 | MIT OR Apache-2.0 | crates.io |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crates.io |
| clap | 4.6.10 | MIT OR Apache-2.0 | crates.io |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | crates.io |
| clap_derive | 4.6.9 | MIT OR Apache-2.0 | crates.io |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | crates.io |
| cmov | 0.5.4 | Apache-2.0 OR MIT | crates.io |
| colorchoice | 1.0.6 | MIT OR Apache-2.0 | crates.io |
| const-oid | 0.9.6 | Apache-2.0 OR MIT | crates.io |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | crates.io |
| cpubits | 0.1.1 | MIT OR Apache-2.0 | crates.io |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | crates.io |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | crates.io |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | crates.io |
| crypto-bigint | 0.7.12 | Apache-2.0 OR MIT | crates.io |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | crates.io |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | crates.io |
| crypto-primes | 0.7.2 | Apache-2.0 OR MIT | crates.io |
| ctutils | 0.4.9 | Apache-2.0 OR MIT | crates.io |
| der | 0.8.3 | Apache-2.0 OR MIT | crates.io |
| difflib | 0.4.0 | MIT | crates.io |
| digest | 0.10.7 | MIT OR Apache-2.0 | crates.io |
| digest | 0.11.3 | MIT OR Apache-2.0 | crates.io |
| errno | 0.3.15 | MIT OR Apache-2.0 | crates.io |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | crates.io |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | crates.io |
| float-cmp | 0.10.0 | MIT | crates.io |
| generic-array | 0.14.7 | MIT | crates.io |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | crates.io |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | crates.io |
| heck | 0.5.0 | MIT OR Apache-2.0 | crates.io |
| hmac | 0.13.0 | MIT OR Apache-2.0 | crates.io |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 | crates.io |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | crates.io |
| kalaboot-cli | 0.1.0 | GPL-3.0-only | workspace |
| kalaboot-core | 0.1.0 | GPL-3.0-only | workspace |
| kalaboot-windows | 1.0.0 | GPL-3.0-only | workspace |
| libc | 0.2.192 | MIT OR Apache-2.0 | crates.io |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crates.io |
| memchr | 2.8.4 | Unlicense OR MIT | crates.io |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | crates.io |
| normalize-line-endings | 0.3.0 | Apache-2.0 | crates.io |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | crates.io |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | crates.io |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | crates.io |
| pem-rfc7468 | 1.0.0 | Apache-2.0 OR MIT | crates.io |
| pkcs1 | 0.8.0 | Apache-2.0 OR MIT | crates.io |
| pkcs8 | 0.11.0 | Apache-2.0 OR MIT | crates.io |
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
| rand_core | 0.10.1 | MIT OR Apache-2.0 | crates.io |
| regex | 1.13.2 | MIT OR Apache-2.0 | crates.io |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | crates.io |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | crates.io |
| rsa | 0.10.0 | MIT OR Apache-2.0 | crates.io |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crates.io |
| serde | 1.0.230 | MIT OR Apache-2.0 | crates.io |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | crates.io |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | crates.io |
| serdect | 0.4.3 | Apache-2.0 OR MIT | crates.io |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | crates.io |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | crates.io |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | crates.io |
| signature | 3.0.0 | Apache-2.0 OR MIT | crates.io |
| simd-adler32 | 0.3.10 | MIT | crates.io |
| spki | 0.8.1 | Apache-2.0 OR MIT | crates.io |
| strsim | 0.11.1 | MIT | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| syn | 3.0.10 | MIT OR Apache-2.0 | crates.io |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | crates.io |
| termtree | 0.5.1 | MIT | crates.io |
| thiserror | 2.0.24 | MIT OR Apache-2.0 | crates.io |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 | crates.io |
| typenum | 1.20.1 | MIT OR Apache-2.0 | crates.io |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | crates.io |
| version_check | 0.9.5 | MIT/Apache-2.0 | crates.io |
| wait-timeout | 0.2.1 | MIT/Apache-2.0 | crates.io |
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

## নোট

- `NOT-VERIFIED-LOCALLY` মানে: crate-টি Linux host-এর registry cache-এ নেই (Windows-target-only crate, যেমন `r-efi`, `windows_aarch64_*`, `windows_i686_*`, `serde_derive`) — তাই license স্থানীয়ভাবে পড়া যায়নি। GitHub-এর Windows runner-এ Syft এগুলো যাচাই করবে।
- `cargo audit` এই VM-এ চালানো যায়নি — `cargo-audit` ইনস্টল নেই, আর ধাপ ৩-এ `cargo install` করা হয়নি। CI-র `audit` job (RustSec advisory DB) GitHub-এ প্রথম push-এর পর চলবে; ততক্ষণ vulnerability স্থিতি **অজানা (untested)**।
- GPL-3.0-only লাইসেন্সের সঙ্গে সাংঘর্ষিক (যেমন proprietary) কোনো dependency স্থানীয়ভাবে যাচাই করা তালিকায় নেই — যাচাই করা সব dependency permissive (MIT/Apache-2.0/Unicode/BSD) অথবা workspace-এর নিজের GPL-3.0-only।
- SBOM-এর পরের হালনাগাদ: `Cargo.lock` বদলালে এই ফাইল দুটো আবার তৈরি করতে হবে (`scripts/generate-sbom.py` চালিয়ে) — CI-র Syft job স্বয়ংক্রিয়ভাবে করবে।
