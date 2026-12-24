# KalaBoot — Production-Ready Report (ধাপ ১ + ২ + ৩, চূড়ান্ত)

> তারিখ: 2026-12-24 | লেখক: ধাপ ৩ এজেন্ট | ভাষা: বাংলা
>
> এই report-টি সৎভাবে লেখা — যা যাচাই হয়েছে শুধু তাই দাবি করা হয়েছে।
> যা যাচাই হয়নি, তা "বাকি" হিসেবে লেখা আছে; কিছু বাড়িয়ে বলা হয়নি।

---

## সারাংশ — এক লাইনে

**KalaBoot কোডের দিক থেকে production-এর খুব কাছে, কিন্তু এখনো
production-ready নয়।** Linux-এ সব test পাস (৮৩টি), fmt/clippy পাস,
লাইসেন্স ঠিক, SBOM তৈরি, CI workflow লেখা — কিন্তু Windows-এ আসল GUI
চালানো, আসল disk-এ লেখা, আর boot যাচাই — এই তিনটির একটিও এখনো হয়নি।
সেগুলো ছাড়া v1.0 প্রকাশ করা যাবে না।

---

## ১. চূড়ান্ত সংখ্যা (ধাপ ৩-এ নিজে চালিয়ে যাচাই করা, 2026-12-24)

| যাচাই | ফল |
|---|---|
| `cargo test --workspace` | **৮৩ পাস, ০ ফেল** (core unit ৬০ + core API ৩ + CLI ৫ + GUI ১৫; doc-test ০) |
| `cargo fmt --all -- --check` | ✅ পাস |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ পাস (কোনো warning নেই) |
| Release binary (Linux, এই VM-এ) | GUI `kalaboot` ৩৬০ KB, CLI `kalaboot-cli` ৮৮৪ KB — ১০ MB লক্ষ্যের অনেক নিচে |
| Windows `.exe` আকার | ❌ মাপা হয়নি (এই VM Linux; Windows build GitHub runner-এ হবে) |
| `cargo audit` | ❌ চালানো যায়নি — `cargo-audit` ইনস্টল নেই, ধাপ ৩-এ `cargo install` করা হয়নি |
| SBOM | ✅ তৈরি — ৮২ প্যাকেজ (CycloneDX 1.6 JSON + `docs/sbom.md`) |
| CI workflow | ⚠️ লেখা ও YAML যাচাই করা, কিন্তু **GitHub-এ চলেনি — untested** |
| Real-disk write | ⛔ করা হয়নি (G46 অনুমোদন লাগবে) |
| Signing | ⛔ করা হয়নি (G72 অনুমোদন লাগবে) |
| Release/publish | ⛔ করা হয়নি (G82 অনুমোদন লাগবে; release notes DRAFT মাত্র) |
| Push (GitHub) | ⛔ করা হয়নি — repo এখনো GitHub-এ নেই, এমনকি local git repo-ও নয় |

Test সংখ্যার ধারা: ধাপ ১-এ ৭৮ → ধাপ ২-এ ৮৩ → ধাপ ৩-এ **৮৩ (অপরিবর্তিত,
কোনো regression নেই)**। ধাপ ৩-এ নতুন test যোগ হয়নি — ধাপ ৩ ছিল যাচাই,
SBOM, আর gate প্রস্তুতির ধাপ।

---

## ২. ধাপ ১ — কী ঠিক হলো (FR ফাঁক পূরণ)

- FR ফাঁক পূরণ করা হয়েছে: elevation pre-check, ISO mode (DD write-এর
  পাশাপাশি), checksum dialog-এ ৪টি hash (MD5/SHA-1/SHA-256/SHA-512),
  NTFS OS format path + UEFI:NTFS split, Save Log, bad-block check,
  WUE (Windows User Experience) dialog-এর প্রয়োগ, GUI-তে
  verify-after-write wiring।
- `cargo test` ৪৭ → **৭৮ পাস**।
- সূত্র: ধাপ ১-এর হস্তান্তর (এই report-টি ধাপ ৩-এর; ধাপ ১-এর বিস্তারিত
  `docs/full-build-report.md`-এর §৫-এর ঘাটতি তালিকার বিপরীতে মিলিয়ে নেওয়া)।

## ৩. ধাপ ২ — কী ঠিক হলো (accessibility, licence, port fidelity)

- **Accessibility:** Tab focus (`IsDialogMessage`), native UIA
  (progress-এর window text = accessible name), field border contrast
  ৩:১, focus indicator ৩:১, text contrast ৪.৫:১ — সবই test-এ ধরা আছে
  (`theme::tests`, GUI ১৫ test-এর অংশ)।
- **i18n:** বাংলা + ইংরেজি string table (৫৫ key, দুই ভাষায় coverage test)।
- **Licence:** সব crate `GPL-3.0-only` — workspace ও প্রতিটা crate-এ একই
  string (ধাপ ৩-এ `Cargo.toml` মিলিয়ে যাচাই করা হয়েছে)।
- **Port fidelity audit:** `docs/port-fidelity-audit.md` — Rufus-এর ৩০টি
  top-level `.c` ফাইলের মধ্যে **১টি পুরো ported, ১৬টি আংশিক, ১৩টি port
  হয়নি** (ডাউনলোড/আপডেট, DOS/ext4/Syslinux/VHD, Secure Boot যাচাই,
  S.M.A.R.T. — v1.0 scope-এর বাইরে বলে ইচ্ছাকৃত বাদ)। মূল পথ
  (disk → ISO → format → write → verify) port হয়েছে।
- `cargo test` ৭৮ → **৮৩ পাস**।

## ৪. ধাপ ৩ — কী করা হলো (এই ধাপ)

### ৪.১ CI যাচাই

- `.github/workflows/ci.yml` ও `windows-gui-test.yml` — দুটোই **YAML valid**
  (Python `yaml.safe_load` দিয়ে যাচাই)। ci.yml-এ ৩টি job
  (build-test: ubuntu+windows, audit, sbom/Syft); windows-gui-test.yml-এ
  ১টি job, ১১টি ধাপ (build, test, binary size < 10 MB check, CLI smoke
  test read-only, GUI launch smoke test)।
- **কিন্তু:** repo GitHub-এ push হয়নি — তাই কোনো workflow এখনো চলেনি।
  CI-র স্থিতি সৎভাবে **untested**। প্রথম push-এর পর প্রথম run-ই আসল পরীক্ষা;
  fail করলে workflow বা কোড ঠিক করতে হবে — check দুর্বল করা যাবে না
  (ci.yml-এ এই নির্দেশ লেখাই আছে)।
- স্থানীয়ভাবে CI-র মূল check-গুলো চালিয়ে দেখা হয়েছে: fmt ✅, clippy ✅,
  test ✅ (৮৩ পাস)। এতে শুধু Linux-এর অংশ যাচাই হলো; Windows runner-এর
  অংশ (Windows build, GUI launch smoke) যাচাই হয়নি।

### ৪.২ cargo audit — করা যায়নি (সীমা লেখা হলো)

- `cargo-audit` এই VM-এ ইনস্টল নেই। ধাপ ৩-এর নিয়ম অনুযায়ী `cargo install`
  করা হয়নি। তাই RustSec advisory DB-র বিরুদ্ধে vulnerability যাচাই
  **হয়নি — স্থিতি অজানা**।
- CI-র `audit` job GitHub-এ প্রথম push-এর পর চলবে (`cargo install
  cargo-audit --locked` + `cargo audit`)। তার আগে কোনো dependency-তে
  known vulnerability আছে কি না, তা জানা নেই — এটা v1.0-র আগে অবশ্যই
  জানতে হবে।

### ৪.৩ SBOM — তৈরি হয়েছে

- `docs/kalaboot-sbom.cyclonedx.json` (CycloneDX 1.6) + `docs/sbom.md`
  + পুনরায় তৈরির স্ক্রিপ্ট `scripts/generate-sbom.py`।
- উৎস: `Cargo.lock` + স্থানীয় registry cache (cargo-cyclonedx ইনস্টল
  নেই বলে Cargo.lock থেকে সরাসরি তৈরি)।
- **৮২ প্যাকেজ:** workspace crate ৩টি + crates.io crate ৭৯টি।
- লাইসেন্স: ৭৪টির license স্থানীয়ভাবে যাচাই করা — সব permissive
  (MIT OR Apache-2.0: ৫৫, MIT: ৫, Apache-2.0: ১, অন্যান্য permissive
  সংমিশ্রণ) + workspace-এর ৩টি GPL-3.0-only। **কোনো proprietary বা
  GPL-বিরোধী dependency নেই।**
- ৮টি crate-র license স্থানীয়ভাবে যাচাই হয়নি (`r-efi`, `serde_derive`,
  `windows_aarch64_*`, `windows_i686_*`, `windows_x86_64_gnullvm`) —
  এগুলো Windows-target-only বলে Linux host-এর cache-এ নেই। GitHub-এর
  Windows runner-এ Syft (CI sbom job) এগুলো যাচাই করবে।
- `Cargo.lock` বদলালে SBOM আবার তৈরি করতে হবে (স্ক্রিপ্ট আছে; CI-তেও
  Syft স্বয়ংক্রিয়ভাবে করবে)।

### ৪.৪ G46 / G72 / G82 প্রস্তুতি

| Gate | অবস্থা | নথি |
|---|---|---|
| **G46** প্রথম real-disk write | ⛔ করা হয়নি; **পদ্ধতি লেখা হয়েছে** | `docs/g46-vm-test-procedure.md` |
| **G72** signing | ⛔ করা হয়নি; **পদ্ধতি লেখা হয়েছে** | `docs/g72-signing-procedure.md` |
| **G82** v1.0 release | ⛔ publish করা হয়নি; **release notes draft হালনাগাদ করা হয়েছে** | `docs/release-notes-v1.0.0-draft.md` |

- **G46 পদ্ধতি:** QEMU+OVMF VM-এ Windows চালিয়ে, নতুন 16 GB test disk
  image-কে দ্বিতীয় disk হিসেবে লাগিয়ে write; আগে system-disk blocklist-এর
  negative test; তারপর লেখা disk QEMU+OVMF-এ boot করিয়ে E2E যাচাই।
  এই VM-এ QEMU/OVMF নেই — তাই চালানো হয়নি, শুধু লেখা হয়েছে।
- **G72 পদ্ধতি:** Windows signtool (self-signed cert, PowerShell) অথবা
  Linux osslsigncode (এই VM-এ ইনস্টল নেই — `/usr/bin/signtool` আসলে
  Java jar-এর tool, Windows signtool নয়) + GitHub Artifact Attestations
  (workflow ধাপ + `gh attestation verify`)। সৎ সতর্কতা লেখা আছে:
  self-sign SmartScreen সতর্কতা সরায় না। কোনো cert বানানো হয়নি,
  কিছু sign করা হয়নি, টাকা খরচ হয়নি (বাজেট ০)।
- **G82:** release notes draft হালনাগাদ করা হয়েছে — port fidelity audit
  শেষ (checklist-এ টিক), CI/SBOM/G46 স্থিতি Known Issues-এ যোগ, version
  অসঙ্গতি (workspace `0.1.0` বনাম `kalaboot-windows` `1.0.0`) নথিভুক্ত।
  **কিছু publish করা হয়নি; DRAFT চিহ্ন আছে।**

---

## ৫. Production-ready হলো কিনা — সৎ উত্তর

**না, এখনো নয়।** নিচের যেকোনো একটিও বাকি থাকলে v1.0 প্রকাশ করা উচিত নয়:

| # | বাকি কাজ | কেন আটকায় |
|---|---|---|
| ১ | **GitHub-এ push + CI প্রথম run** (ব্যবহারকারীকে জানিয়ে) | CI untested; Windows build/GUI launch smoke এখনো প্রমাণিত নয় |
| ২ | **`cargo audit` ফল** (CI-র audit job) | Known vulnerability আছে কি না জানা নেই |
| ৩ | **G46: VM/test disk-এ প্রথম write + QEMU boot E2E** | আসল কাজটাই (USB-তে লেখা + boot) এখনো একবারও হয়নি |
| ৪ | **Windows-এ GUI চালিয়ে দেখা** (Windows VM বা GitHub runner) | GUI শুধু type-check হয়েছে; আসল Windows-এ render/আচরণ অজানা |
| ৫ | **Windows `.exe`-র আসল আকার/মেমরি/গতি মাপা** | <10 MB / <100 MB লক্ষ্য Windows-এ প্রমাণিত নয় (Linux binary ৩৬০ KB/৮৮৪ KB শুধু ইঙ্গিত) |
| ৬ | **G72: signing** (self-sign + attestations) | Unsigned exe-তে SmartScreen সতর্কতা আসবে; ব্যবহারকারীকে আগেই জানাতে হবে |
| ৭ | **"KalaBoot" নাম/trademark যাচাই** | প্রকাশের আগে করতে হবে (Phase 4, R5) |
| ৮ | **Version এক করা** (workspace `0.1.0` বনাম `kalaboot-windows` `1.0.0`) | Release-এর আগে ঠিক করতে হবে |
| ৯ | **Windows minimum version নিশ্চিত করা** | Release notes-এ এখনো "Phase 14-এর সিদ্ধান্ত অনুযায়ী" লেখা |
| ১০ | **SBOM-এর ৮টি unverified crate-র license যাচাই** (CI Syft job) | পূর্ণ license compliance-এর জন্য |

**যা ইতিমধ্যে শক্ত:** ৮৩ test পাস, fmt/clippy clean, safety (system-disk
blocklist, SHA-256 verify, double-confirm) কোডে আছে ও test-এ ধরা আছে,
licence একরকম (GPL-3.0-only), SBOM তৈরি, বাজেট ০ ধরে রাখা হয়েছে,
কোনো real-disk write / signing / publish করা হয়নি।

---

## ৬. পরের ধাপ (অগ্রাধিকার ক্রমে)

1. ব্যবহারকারীকে জানিয়ে repo GitHub-এ push করা (push-এর আগে জানাতে হবে —
   এই ধাপে push করা হয়নি)।
2. CI প্রথম run দেখা — fail করলে ঠিক করা; `cargo audit` ফল দেখা।
3. Windows VM (QEMU+OVMF) জোগাড় করে G46 অনুমোদন চাওয়া → VM/test disk-এ
   write + boot E2E (`docs/g46-vm-test-procedure.md` অনুযায়ী)।
4. Windows-এ GUI চালিয়ে দেখা + `.exe` আকার/মেমরি মাপা।
5. G72 অনুমোদন চাওয়া → self-sign + attestations
   (`docs/g72-signing-procedure.md` অনুযায়ী)।
6. নাম/trademark যাচাই, version এক করা, Windows minimum version ঠিক করা।
7. G82 অনুমোদন চাওয়া → তবেই GitHub Release (DRAFT নয়, আসল v1.0)।

---

## ৭. এই ধাপে তৈরি/হালনাগাদ ফাইল

- `docs/production-ready-report.md` — এই report
- `docs/sbom.md` + `docs/kalaboot-sbom.cyclonedx.json` — SBOM (৮২ প্যাকেজ)
- `scripts/generate-sbom.py` — SBOM পুনরায় তৈরির স্ক্রিপ্ট
- `docs/g46-vm-test-procedure.md` — G46 পদ্ধতি (চালানো হয়নি)
- `docs/g72-signing-procedure.md` — G72 পদ্ধতি (sign করা হয়নি)
- `docs/release-notes-v1.0.0-draft.md` — হালনাগাদ (DRAFT-ই আছে, publish হয়নি)

**খরচ:** ০ টাকা। **Real-disk write:** ০টি। **Signing:** ০টি। **Publish:** ০টি। **Push:** ০টি।
