# Group 5 — Signing / SBOM / License / DevOps / Release (Agent 11–13)

তারিখ: 2026-12-24। Signing/publish/push করা হয়নি — G72 অনুমোদন ছাড়া করা যাবে না।

## ১১. Signing

- Procedure আছে: `docs/g72-signing-procedure.md` (১৩৫ লাইন)।
- **করা হয়নি:** কোনো certificate নেই (বাজেট ০), কোনো binary sign করা হয়নি,
  SmartScreen সতর্কতা নিয়ে ব্যবহারকারীকে জানানোর ধাপ বাকি। G72 gate খোলা আছে।

## ১২. SBOM / License

- SBOM: `docs/kalaboot-sbom.cyclonedx.json` — **৮২টি component**।
- যাচাই (টেস্টে পিন করা): SBOM-এর ৮২টি component-ই `Cargo.lock`-এ আছে;
  `kalaboot-core`, `kalaboot-cli`, `sha2`, `clap` সবাই আছে।
- **⚠️ ঘাটতি — SBOM অসম্পূর্ণ:** `Cargo.lock`-এ ১১১টি প্যাকেজ, SBOM-এ ৮২টি।
  **৩১টি প্যাকেজ SBOM-এ নেই**, যার মধ্যে সরাসরি dependency-ও আছে:
  `flate2`, `rsa`, `rand`, `sha1` (+ `der`, `pkcs1`, `pkcs8`, `num-bigint-dig`,
  `miniz_oxide`, `crc32fast` সহ আরও ২৩টি transitive)। SBOM সম্ভবত আংশিক
  স্ক্যান থেকে বানানো। **v1.0.0-র আগে SBOM আবার বানাতে হবে**
  (built workspace থেকে Syft / `cargo metadata` ভিত্তিতে) এবং
  `g5_sbom_reports_its_gaps` টেস্টটি তখন আপডেট করতে হবে।
- License: GPLv3 (1:1 port, source প্রকাশের শর্তসহ); log header-এ
  "KalaBoot 0.1.0 (GPLv3, 1:1 port of Rufus)" আছে (টেস্টে পিন করা)।

## ১৩. DevOps / Release

- `ci.yml` যাচাই: fmt + clippy (`-D warnings`) + `cargo test --workspace` +
  release build (ubuntu + windows) + `cargo audit` + Syft SBOM artifact।
  কোনো secret নেই, কোনো paid action নেই।
- `windows-gui-test.yml` যাচাই: উপরের E2E সেকশন দেখুন।
- **CI এখনো একবারও চলেনি** — repo push হয়নি। প্রথম run-এ ব্যর্থ হলে
  workflow দুর্বল করা যাবে না — কোড/workflow ঠিক করতে হবে (ci.yml-এর নোট)।
- Release notes draft আছে: `docs/release-notes-v1.0.0-draft.md`।
- জানা release ঝুঁকি (Phase 60–69 থেকে): `kalaboot-cli` ও `kalaboot-windows`
  — দুটোরই binary নাম `kalaboot`; একটার পর একটা build করলে
  `target/release/kalaboot` overwrite হয়। Release-এর আগে নাম আলাদা করতে হবে।
