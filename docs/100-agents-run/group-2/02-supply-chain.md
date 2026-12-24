# Agent 02 — Supply Chain (Cargo.lock লাইসেন্স পুনঃযাচাই)

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## পদ্ধতি

`Cargo.lock`-এর প্রতিটা প্যাকেজের লাইসেন্স যাচাই করা হয়েছে:

1. স্থানীয় registry (`~/.cargo/registry/src/*/Cargo.toml`)-তে `license =` পড়া।
2. স্থানীয়ভাবে নেই এমন ৯টি প্যাকেজের জন্য crates.io index cache + ওয়েব
   (crates.io / docs.rs / rustc `tidy/deps.rs`) দিয়ে যাচাই।

## ফলাফল — ১১৫টি প্যাকেজ

| শ্রেণি | সংখ্যা |
|---|---|
| স্থানীয়ভাবে যাচাই হয়েছে, permissive (MIT / Apache-2.0 / BSD / ISC / Zlib / Unicode-3.0 / Unlicense / 0BSD) | ১০৩ |
| ওয়েব দিয়ে যাচাই হয়েছে, permissive | ৯ |
| KalaBoot নিজের crate (GPLv3 — নিজের কোড) | ৩ |
| **GPL / AGPL dependency** | **০** |

## ওয়েব দিয়ে যাচাই করা ৯টি

| প্যাকেজ | সংস্করণ | লাইসেন্স |
|---|---|---|
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later (নিচের নোট দেখুন) |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |

`windows-* 0.52.6` পরিবারের লাইসেন্স একই রিলিজ লাইনের sibling crate
(`windows_aarch64_msvc-0.52.6.crate` স্থানীয় cache থেকে extract করে যাচাই:
`license = "MIT OR Apache-2.0"`) দিয়ে নিশ্চিত করা হয়েছে — ৫টি target crate
আলাদাভাবে ডাউনলোড করা হয়নি (শুধু target-specific, এই Linux VM-এ build হয় না)।

## নোট — r-efi ও LGPL

`r-efi` triple-licensed: MIT / Apache-2.0 / LGPL-2.1-or-later। KalaBoot
এটি MIT/Apache-2.0 বিকল্পে ব্যবহার করে (rustc-ও `tidy/deps.rs`-এ একই সিদ্ধান্ত
নিয়েছে: "LGPL is not acceptable, but we use it under MIT OR Apache-2.0")।
কোনো LGPL-শুধু শর্ত প্রযোজ্য হয় না, তবে রিলিজের `THIRD-PARTY-LICENSES`-এ
এই বিকল্পটি লেখা থাকা উচিত।

## বাকি

- `cargo-deny` বা `cargo audit` দিয়ে স্বয়ংক্রিয় চেক এখনো CI-তে নেই
  (দেখুন `20-build-reproducibility.md` — CI draft-এ `cargo deny` ধাপ আছে)।
- Group 3-এর রিপোর্টে ৮৮টি প্যাকেজ ছিল; এখন ১১৫টি — গাছ বেড়েছে, তবু
  কোনো copyleft dependency ঢোকেনি।
