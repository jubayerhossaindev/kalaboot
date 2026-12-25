# KalaBoot টেস্ট কভারেজ রিপোর্ট

**তারিখ:** ২০২৬-১২-২৫
**কমিট:** `99534a5`
**মাপা হয়েছে Linux-এ (x86_64), Windows-এ নয়।**

## মূল সংখ্যা

| মাপ | সংখ্যা |
|---|---|
| **লাইন কভারেজ (সারা workspace)** | **৮৬.৯১% — ২৩,৬৭২ / ২৭,২৩৬ লাইন** |
| ফাংশন কভারেজ | ৮৮.২৭% — ২,০৬১ / ২,৩৩৫ |
| রিজিয়ন কভারেজ | ৮৭.৭৭% — ৩২,৫৭৬ / ৩৭,১১৬ |
| টেস্ট চালানো হয়েছে | **৭৪৫টি পাস, ০টি ফেল, ১টি ইগনোর** |

## প্রতি crate

| Crate | লাইন কভারেজ | ফাংশন কভারেজ | ফাইল |
|---|---|---|---|
| kalaboot-core | ৮৬.২৬% — ২০,১০৮ / ২৩,৩১২ | ৮৭.৮৯% | ৪১টি |
| kalaboot-cli | ৩৩.৬৪% — ৭২ / ২১৪ | ৩২.১৪% | ১টি (`main.rs`) |
| kalaboot-windows | ৯৪.১২% — ৩,৪৯২ / ৩,৭১০ | ৯৪.৫৫% | ১১টি |

## কীভাবে মাপা হয়েছে

- **টুল:** cargo-llvm-cov 0.9.4 (taiki-e/cargo-llvm-cov-এর GitHub release থেকে prebuilt binary, v0.9.4) + rustc 1.100.1 + llvm-tools-preview। সোর্স কোডে কোনো পরিবর্তন করা হয়নি।
- **কমান্ড:**
  ```sh
  CARGO_TARGET_DIR=$HOME/workspace/kalaboot/target-cov \
    ~/workspace/coverage-tools/cargo-llvm-cov llvm-cov \
    --workspace --jobs 1 --json \
    --output-path $HOME/workspace/kalaboot/target-cov/coverage.json \
    --summary-only
  ```
- কভারেজ ডেটা: `~/workspace/kalaboot/target-cov/coverage.json` (আলাদা target ডিরেক্টরি, মূল `target/` ছোঁয়া হয়নি)।
- সবচেয়ে কম কভারেজের ফাইল: `kalaboot-windows/src/main.rs` ০% (৬ লাইন — Linux-এ GUI entry point চলে না), `kalaboot-cli/src/main.rs` ৩৩.৬%, `kalaboot-windows/src/theme.rs` ৪৭.১%, `kalaboot-core/src/disk.rs` ৬৩.৮%, `kalaboot-core/src/secureboot.rs` ৬৬.৪%। ৫টি ফাইল ১০০%।

## সৎ সীমাবদ্ধতা — এই ৮৬.৯১% যা নয়

1. **এটা Linux-এ মাপা কভারেজ, পুরো প্রোডাক্টের নয়।** Windows-শুধু GUI কোড Linux-এ কম্পাইলই হয় না, তাই গণনার বাইরে — `app.rs`, `dialogs.rs`, `dism.rs`, `startup.rs`, `subclass.rs`, `winutil.rs`, `build.rs` মিলিয়ে প্রায় ৭,৪৭৫ লাইন মাপা হয়নি। `kalaboot-windows`-এর ৯৪.১২% মানে শুধু প্ল্যাটফর্ম-নিরপেক্ষ GUI লজিক (state/theme/uia ইত্যাদি), আসল Win32 GUI নয়।
2. **Windows-শুধু `cfg(windows)` ব্লক** কম্পাইল হওয়া ফাইলের ভেতরেও গণনার বাইরে। আসল Windows ডিস্ক-রাইট, VDS, DISM পথগুলো এই সংখ্যায় ধরা পড়েনি।
3. **CLI কভারেজ কম (৩৩.৬৪%)** — আসল ডিস্কে লেখা, `--yes` পথ ইত্যাদি টেস্টে চলে না।
4. **টেস্ট ফাইলগুলো (`tests/`) নিজেরা** হরের মধ্যে ধরা হয়নি — এটা স্ট্যান্ডার্ড নিয়ম (টেস্ট কোডের কভারেজ গোনা হয় না)। শুধু `src/`-এর executable লাইন গোনা হয়েছে (২৭,২৩৬ লাইন; `src/`-এর মোট ৭৯,৭২৭ লাইনের মধ্যে বাকিটা কমেন্ট, খালি লাইন ও ডেটা টেবিল)।
5. **ডেটা টেবিল** (`bootsectors.rs`, `wim_lzms_tables.rs`, `wim_vectors.rs` — শুধু বাইট টেবিল, কোনো ফাংশন নেই) executable কোড নয় বলে গণনার বাইরে।
6. **৮৬.৯১% লাইন কভারেজ মানে ১০০% সঠিকতা নয়** — টেস্ট পাস করা আর সব পথ ঠিকঠাক কাজ করা এক কথা নয়। এটা শুধু বলে: কোডের ৮৬.৯১% লাইন অন্তত একবার টেস্টে চলেছে।

## বাকি যা দরকার

- Windows runner-এ (GitHub Actions Windows job) একই মাপ চালালে Windows-শুধু কোডের আসল কভারেজ জানা যাবে — সেটাই হবে পুরো প্রোডাক্টের সত্যিকারের সংখ্যা।
- `kalaboot-cli` (৩৩.৬৪%) আর `disk.rs` / `secureboot.rs`-এর কম কভারেজের অংশে আরও টেস্ট লিখলে সংখ্যাটা বাড়বে।
