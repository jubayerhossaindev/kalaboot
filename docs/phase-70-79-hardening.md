# KalaBoot — Phase 70–79: Hardening ও Beta (পরিকল্পনা ও পর্যালোচনা)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 70–79 সম্পূর্ণ — পরিকল্পনা ও পর্যালোচনা (plan/review), কার্যকর করা নয়
**আগের ধাপ:** Phase 0–69 শেষ (Quality gate পর্যন্ত)
**বাজেট সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): সব free-তে, ০ বাজেট।** কোনো paid tool, signing certificate, domain বা hosting খরচ নয়।
**লাইসেন্স:** GPLv3 — Rufus source-এর 1:1 port, Rust-এ (Phase 10 PRD Draft §০.২)।

> **এই ডকের সীমা — ভালো করে পড়ুন:** এটা **পরিকল্পনা ও পর্যালোচনার** ডক। এখানে যা লেখা আছে তার বেশিরভাগই **এখনো করা হয়নি** — signing করা হয়নি, release দেওয়া হয়নি, beta ব্যবহারকারী ডাকা হয়নি, telemetry চালু করা হয়নি, কোনো টাকা খরচ করা হয়নি। যা করা হয়েছে তা হলো: (১) CI workflow ফাইল লেখা (GitHub-এ push না হওয়া পর্যন্ত **পরীক্ষা হয়নি**), (২) secrets scan চালানো, (৩) `.gitignore` যোগ করা, (৪) `SECURITY.md` লেখা। বাকি সব — signing, SBOM প্রকাশ, update চালু, beta — **পরিকল্পনা মাত্র**, প্রতিটার জন্য আলাদা gate/অনুমোদন লাগবে।

---

## ১. সারসংক্ষেপ — প্রথমে উত্তর

| Phase | নাম | এই ডকে কী আছে | অবস্থা |
|---|---|---|---|
| 70 | Security Review | ভুল-ডিস্ক (R7 CRITICAL), elevation, ISO parser bounds, supply chain — পর্যালোচনা | ✅ পর্যালোচনা সম্পূর্ণ; কোডের যাচাই করা অংশ নিচে লেখা |
| 71 | Secrets Scan | পুরো repo-তে token/key/password খোঁজা | ✅ স্ক্যান সম্পূর্ণ — আসল secret পাওয়া যায়নি |
| 72 | Signing | Self-sign + GitHub Artifact Attestations মাত্র; paid cert নয় | ⛔ **STOP — কিছু sign করা হয়নি; G72-তে ব্যবহারকারীর অনুমোদন লাগবে** |
| 73 | SBOM | CycloneDX (Syft) — CI-তে plan করা; প্রকাশ হয়নি | 📋 পরিকল্পনা — CI workflow লেখা, GitHub-এ চলেনি |
| 74 | Updates | Velopack (free) + GitHub Releases | 📋 পরিকল্পনা মাত্র — কিছু চালু করা হয়নি |
| 75 | Telemetry Opt-in | Default OFF, opt-in মাত্র, কোনো ব্যক্তিগত তথ্য নয় | 📋 পরিকল্পনা মাত্র — telemetry কোড লেখা হয়নি |
| 76 | Beta Users | ছোট স্বেচ্ছাসেবী দল | 📋 পরিকল্পনা মাত্র — কাউকে ডাকা হয়নি |
| 77 | Beta Feedback | মতামত সংগ্রহের পথ | 📋 পরিকল্পনা মাত্র |
| 78 | Beta Triage | Bug বাছাই — critical আগে | 📋 পরিকল্পনা মাত্র |
| 79 | Staged Rollout | ১% → ৫% → ১০% → ৫০% → ১০০% | 📋 পরিকল্পনা মাত্র — কোনো release দেওয়া হয়নি |

**Milestone:** Beta তৈরি — এই ডকের পর নয়; Phase 76–79 বাস্তবে চালু হলে তবেই।

---

## ২. Phase 70 — Security Review (নিরাপত্তা পর্যালোচনা)

ভিত্তি: Phase 4 Risk Register (R1–R12), PRD-র NFR-05/06/07/11, error catalogue KB-E01–KB-E20। নিচের প্রতিটা ঝুঁকির পাশে (ক) কোডে এখন কী আছে (2026-12-24-এ পড়ে যাচাই করা), (খ) কী বাকি — দুটোই লেখা আছে।

### ২.১ ভুল ডিস্কে লেখা — R7, CRITICAL (সবচেয়ে বড় ঝুঁকি)

**কেন CRITICAL:** KalaBoot raw sector লেখে। ভুল ডিস্ক মানে ব্যবহারকারীর সব ডেটা মুছে যাওয়া — এটা recover করা যায় না। PRD NFR-05: ভুল ডিস্কে লেখার ঘটনা **শূন্য** — prevention-only, detection নয়।

**কোডে এখন যা আছে (যাচাই করা, `crates/kalaboot-core/src/disk.rs`, `write.rs`):**

| সুরক্ষা স্তর | কোডে কী আছে |
|---|---|
| একটাই safety gate | `is_safe_target(disk)` — disk নিরাপদ শুধু যখন `removable == true` **এবং** `is_system == false`। একটাই ফাংশন, সব লেখার পথ এটাই ব্যবহার করে। |
| Write path-এ enforce | `write_dd()` লেখার আগে `is_safe_target` যাচাই করে; না মিললে `KalabootError::UnsafeTarget` দিয়ে থামে — লেখা শুরুই হয় না। |
| System disk শনাক্ত | Windows-এ `system_disk_number()` (OS যে ডিস্কে আছে); Linux-এ root filesystem (`/`) যে ডিস্কে আছে। শনাক্ত করা না গেলে কোনো disk-কে "system নয়" বলে ধরে নেওয়া হয় না — সতর্ক পথ নেওয়া হয়। |
| UI স্তর | System disk তালিকায় এলেও blocked হিসেবে দেখানো হয় (PRD FR-03: লাল danger panel + START disabled); WARNING dialog-এ ডিস্কের নাম + size + serial দেখানো হয় (FR-04)। |
| লেখার পর যাচাই | `verify_after_write()` — লেখার পর আবার পড়ে SHA-256 মেলানো হয়; অর্ধেক লেখা disk "ভালো" বলে দেখানো হয় না (FR-18/FR-19, write.rs-এর test-এ নিশ্চিত)। |

**যা এখনো বাকি (Phase 70-এর সুপারিশ):**

1. **VM-এ system-disk test** — QEMU/VM-এ system disk-কে target হিসেবে বেছে লেখার চেষ্টা করলে প্রতিটা স্তরে (UI, `is_safe_target`, `write_dd`) আটকায় কি না, তার লিখিত test। Real disk-এ কখনো নয় — শুধু VM/test disk (G46-এর নিয়ম)।
2. **"USB HDD দেখানো" option-এর ঝুঁকি** — PRD FR-02-এ USB HDD দেখানোর option (default off) আছে। এই option চালু করলে non-removable disk-ও target হতে পারে — তাই option চালু থাকলেও system-disk blocklist কখনো বন্ধ করা যাবে না, আর UI-তে অতিরিক্ত সতর্কতা লাগবে। এটা Phase 52 (GUI Disk List UI)-এ যাচাই করতে হবে।
3. **Race condition যাচাই** — disk list করার পর USB খুলে অন্য disk লাগালে index বদলে যেতে পারে কি না; লেখার ঠিক আগে disk-এর serial/size আবার মিলিয়ে নেওয়া (re-validation) — Phase 43/46-এ test করতে হবে।
4. **Double-confirm** — WARNING dialog-এ "ALL DATA WILL BE DESTROYED" + ডিস্কের নাম/size/serial — এটা UI-তে আছে কি না, Phase 54-এ যাচাই করতে হবে।

### ২.২ Elevation (Admin অধিকার) — PRD FR-05, KB-E07

- Raw disk লিখতে Windows-এ admin অধিকার লাগে। Admin ছাড়া লেখা শুরু হবে না; elevation না পেলে পরিষ্কার বার্তা (Error 5 / `0x80070005`, error catalogue KB-E07 অনুযায়ী)।
- **ঝুঁকি:** elevation prompt-কে ব্যবহারকারী অভ্যাসবশত OK করে দিতে পারে — তাই elevation-এর ঠিক আগে WARNING dialog-এ ডিস্কের বিবরণ দেখানো বাধ্যতামূলক (FR-04), elevation-এর পরে নয়।
- **বাকি:** UAC prompt-এর সময় ডিস্কের বিবরণ আবার দেখানোর flow Phase 54-এ যাচাই করতে হবে।

### ২.৩ ISO parser — bounds ও fuzzing — NFR-06, KB-E03

**কোডে এখন যা আছে (যাচাই করা, `crates/kalaboot-core/src/iso.rs`, `hash.rs`, `format/mod.rs`):**

- ISO parser, hash ও format মডিউলে **`unsafe` ব্লক শূন্য** — অর্থাৎ memory safety-র জন্য Rust compiler-এর গ্যারান্টি কাজ করছে; হাতে লেখা pointer arithmetic নেই।
- ISO পড়া `read_exact` দিয়ে নির্দিষ্ট আকারের buffer-এ হয় — অসীম পড়া বা unchecked index-এর পথ কোডে দেখা যায়নি (এই পর্যালোচনায় পড়া অংশে)।

**যা এখনো বাকি (Phase 70-এর সুপারিশ):**

1. **Fuzzing (Phase 66-এর সঙ্গে):** ভাঙা/truncated ISO, ভুল header, অসম্ভব বড় size field দিয়ে parser-কে আক্রমণ করে crash/panic খোঁজা। Fuzzing-এ panic পাওয়া গেলে সেটা bug — ISO parser কখনো crash করবে না, ভুল ISO-তে পরিষ্কার error দেবে (KB-E03)।
2. **Bounds যাচাই:** ISO-র ভেতরের size/offset field-গুলো ফাইলের আসল আকারের সঙ্গে মিলিয়ে নেওয়া — field-এ লেখা আকার ফাইলের চেয়ে বড় হলে পড়া থামাতে হবে, `read_exact`-এর error-কে ব্যবহারকারী-বোধগম্য বার্তায় বদলাতে হবে।
3. **WIM/বড় ফাইল:** install.wim >4GB (FAT32 সীমা, FR-14) — parser-এ 4GB-র ওপরের offset-এ overflow হয় কি না, Phase 31 spike-এর সিদ্ধান্তের সঙ্গে মিলিয়ে যাচাই করতে হবে।
4. **Hash যাচাই:** লেখার আগে SHA-256 PASS না হলে START disabled (FR-07) — এটা Phase 45/53-এ test করতে হবে।

### ২.৪ Supply chain — NFR-07 (cargo-deny / cargo-audit / SBOM)

- **এখন যা আছে:** CI-তে `cargo audit` job (RustSec advisory DB) + Syft দিয়ে SBOM generation — `.github/workflows/ci.yml` দেখুন। কিন্তু workflow এখনো GitHub-এ চলেনি (পরীক্ষা হয়নি)।
- **বাকি:** `cargo-deny` (license + banlist + source) CI-তে যোগ করা — Phase 61-এর কাজের সঙ্গে মিলিয়ে। Dependency pin করা আছে (`Cargo.lock` commit করা) — lockfile ছাড়া build করা যাবে না। নতুন dependency যোগ করার আগে তার license GPLv3-এর সঙ্গে সঙ্গতিপূর্ণ কি না যাচাই করতে হবে (GPLv3 port — copyleft license-এর সঙ্গে বিরোধী license-এর dependency নেওয়া যাবে না)।
- **Skill নিরাপত্তা (R10):** skills.sh-এ malicious skill-এর ঘটনা আছে — শুধু official repo থেকে skill নেওয়া, SKILL.md পড়ে install করা (Phase 4 §৬)।

### ২.৫ অন্যান্য ঝুঁকি — সংক্ষেপে

| ঝুঁকি | অবস্থা / পরিকল্পনা |
|---|---|
| R1 NTFS লেখা | Phase 31 spike-এর সিদ্ধান্তের ওপর নির্ভরশীল; "native Rust NTFS writer" বলে দাবি করা যাবে না |
| R3 Signing ছাড়া SmartScreen | §৪ দেখুন — self-sign + attestations; ডাউনলোড পাতায় পরিষ্কার নির্দেশনা |
| R6 Secure Boot (2011 cert 2026-এ expire) | ISO-র নিজের signed bootloader ব্যবহার; নিজের self-signed bootloader ship করা যাবে না; পুরনো ISO-তে সতর্কতা |
| R8 TPM/Secure Boot bypass | শুধু explicit, warned, opt-in; সিদ্ধান্ত Phase 14-এ |
| R11 Agent-এর ভুল (paid কিছু কেনা) | Paid কাজে approval ছাড়া কিছু নয়; release/signing/real-disk-এ gate |
| Log-এ গোপন তথ্য | Log-এ disk serial দেখানো যায় (FR-04), কিন্তু কোনো token/password/log-এ কখনো নয় — Phase 71-এর scan-এ log ফাইলেও secret পাওয়া যায়নি |

---

## ৩. Phase 71 — Secrets Scan (গোপন তথ্য খোঁজা)

**কী করা হয়েছে (2026-12-24, এই phase-এ):** পুরো repo (`~/workspace/kalaboot/`, `target/` বাদে) grep দিয়ে খোঁজা হয়েছে:

| যা খোঁজা হয়েছে | ফল |
|---|---|
| `.env` ফাইল | **নেই** — একটাও `.env` ফাইল পাওয়া যায়নি |
| Private key ফাইল (`.pem`, `.key`, `.p12`, `.pfx`, `id_rsa*`) | **নেই** |
| Token pattern (`AKIA…`, `ghp_…`, `gho_…`, `github_pat_…`, `sk-…`, `xox…`, `-----BEGIN … PRIVATE KEY-----`) | **কোনো মিল নেই** |
| `password` / `secret` / `api_key` / `access_token` / `client_secret`-এর assignment | **২টি মিল — দুটোই false positive:** `.agents/skills/hallmark/scripts/fixtures/imagegen/imagegen.test.mjs`-এ `TOGETHER_API_KEY: 'offline-test-key'` — এটা test fixture-এর dummy placeholder মান, আসল key নয়। কোনো ব্যবস্থা লাগবে না, তবে ভবিষ্যতে test fixture-এও আসল key-এর মতো দেখতে মান ব্যবহার করা যাবে না। |

**সিদ্ধান্ত:** Repo-তে **আসল secret নেই** — Phase 71 পাস।

**প্রতিরোধ (এই phase-এ যোগ করা):**

- **`.gitignore` তৈরি করা হয়েছে** — `target/`, `*.exe`, `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `*.pfx`, `id_rsa*` — আগে `.gitignore` ছিলই না, এখন আছে।
- **Pre-commit hook (Phase 39-এর সঙ্গে):** commit-এর আগে secret scan চালানোর hook — এই phase-এ hook লেখা হয়নি, Phase 39-এ করার কথা; এখানে শুধু নোট করা হলো।
- **GitHub secret scanning:** public repo-তে GitHub-এর secret scanning free — repo GitHub-এ push হলে চালু আছে কি না যাচাই করতে হবে।
- **নিয়ম:** কোনো secret কখনো repo-তে commit করা যাবে না — প্রয়োজনে GitHub Secrets (CI-র জন্য) ব্যবহার করতে হবে, আর secret-এর মান কখনো log/chat/file-এ লেখা যাবে না।

---

## ৪. Phase 72 — Signing (স্বাক্ষর) — ⛔ STOP, কিছু করা হয়নি

> **এই phase-এ কিছু sign করা হয়নি, কোনো certificate কেনা হয়নি, কোনো টাকা খরচ করা হয়নি।** নিচের সবটাই পরিকল্পনা। Signing করতে হলে **G72 gate-এ ব্যবহারকারীর অনুমোদন লাগবে** — অনুমোদন ছাড়া এক ধাপও এগোনো যাবে না।

### ৪.১ সিদ্ধান্ত (Phase 4 §৪.১ ও Phase 7 §৪.১ থেকে)

| বিকল্প | দাম | সিদ্ধান্ত |
|---|---|---|
| DigiCert OV code signing | ~$696/বছর | ❌ কেনা হবে না — বাজেট ০ |
| Sectigo OV | ~$715/বছর (reseller ~$220–345, যাচাই হয়নি) | ❌ কেনা হবে না |
| SSL.com OV (সবচেয়ে সস্তা) | $129/বছর | ❌ কেনা হবে না |
| Azure Trusted Signing Basic | $9.99/মাস বলে এক সূত্রে (যাচাই হয়নি) | ❌ ব্যবহার করা হবে না, যতক্ষণ না free tier নিশ্চিত হয় |
| **Self-signed certificate** | **Free** | ✅ **Beta-তে ব্যবহার করা হবে** (G72 অনুমোদনের পর) |
| **GitHub Artifact Attestations** | **Free** (public repo) | ✅ **ব্যবহার করা হবে** (G72 অনুমোদনের পর) |
| SignPath (open-source project-এর জন্য free বলে এক সূত্রে) | Free বলে দাবি | ⚠️ **যাচাই করা হয়নি** — G72-এর আগে যোগ্যতা ও শর্ত যাচাই করে তবেই বিবেচনা; এখন কোনো প্রতিশ্রুতি নয় |

### ৪.২ Self-sign + attestations — কীভাবে কাজ করবে (পরিকল্পনা)

1. **Self-signed cert দিয়ে sign:** build-এর সময় `signtool` (Windows SDK, free) দিয়ে নিজের বানানো certificate-এ `.exe` sign করা হবে। এটা SmartScreen সতর্কতা দূর করে না — শুধু প্রমাণ করে ফাইলটা build-এর পর বদলানো হয়নি।
2. **GitHub Artifact Attestations:** GitHub Actions-এ build হওয়া artefact-এর provenance attestation (Sigstore-ভিত্তিক, free) — release-এর সঙ্গে যুক্ত থাকবে। ব্যবহারকারী `gh attestation verify` দিয়ে যাচাই করতে পারবে।
3. **SHA-256 প্রকাশ:** প্রতিটা release-এর SHA-256 checksum release note-এ লেখা থাকবে; ব্যবহারকারী ডাউনলোডের পর মিলিয়ে নেবে।
4. **SmartScreen সতর্কতা — মেনে নেওয়া হয়েছে (R3):** unsigned/self-signed exe-তে Windows SmartScreen সতর্ক করবে। ডাউনলোড পাতায় (GitHub Releases + Phase 83 website) পরিষ্কার লেখা থাকবে: কেন সতর্কতা আসে, কী করতে হবে ("More info" → "Run anyway"), আর কীভাবে attestation/SHA-256 দিয়ে যাচাই করতে হবে। Reputation সময়ের সঙ্গে বাড়ে — Rufus-ও একসময় unsigned ছিল।
5. **Paid cert শুধু ব্যবহারকারীর অনুমোদনে:** পরে যদি paid cert কেনার সিদ্ধান্ত হয়, তাহলে G72-এ আবার অনুমোদন লাগবে, আর বাজেট আবার লেখা হবে (Phase 4 §৪.৩)। এখন নয়।

### ৪.৩ G72 gate — কী লাগবে অনুমোদনের আগে

- [ ] SignPath-এর যোগ্যতা যাচাই (free কি না, শর্ত কী) — ফল লিখে রাখতে হবে
- [ ] Self-sign-এর ধাপ CI-তে লেখা (কিন্তু চালানো নয়)
- [ ] ডাউনলোড পাতার SmartScreen নির্দেশনার খসড়া
- [ ] ব্যবহারকারীর অনুমোদন (G72) — তারপরেই প্রথম sign

---

## ৫. Phase 73 — SBOM (উপাদানের তালিকা) — পরিকল্পনা

**কী করা হয়েছে (এই phase-এ):** CI workflow-এ SBOM job যোগ করা হয়েছে — `anchore/sbom-action@v0` (Syft, free ও open source) দিয়ে CycloneDX JSON তৈরি করে workflow artefact হিসেবে upload করা হবে। **কিন্তু workflow এখনো GitHub-এ চলেনি — SBOM এখনো তৈরি হয়নি।**

**পরিকল্পনা (G73):**

| বিষয় | পরিকল্পনা |
|---|---|
| Format | **CycloneDX JSON** (প্রধান) — CI-তে তৈরি হবে; প্রয়োজনে SPDX-ও তৈরি করা যাবে (Syft দুটোই পারে) |
| কখন তৈরি হবে | প্রতিটা push/PR-এ (CI artefact হিসেবে) + প্রতিটা release-এ (release-এর সঙ্গে যুক্ত) |
| কী থাকবে | সব direct + transitive Rust dependency — নাম, version, license, hash |
| যাচাই | SBOM-এ GPLv3-এর সঙ্গে বিরোধী license-এর dependency আছে কি না — `cargo-deny` দিয়ে যাচাই (Phase 61-এর সঙ্গে) |
| প্রকাশ | Release-এর সঙ্গে SBOM ফাইল দেওয়া হবে; GitHub Artifact Attestations দিয়ে SBOM-ও attest করা হবে |
| খরচ | ০ — Syft free, GitHub Actions public repo-তে free |

**বাকি:** প্রথম SBOM তৈরি হবে repo GitHub-এ push হয়ে CI চললে; তারপর SBOM-এর বিষয়বস্তু হাতে যাচাই করতে হবে (dependency-র license তালিকা ঠিক আছে কি না)।

---

## ৬. Phase 74 — Updates (হালনাগাদ) — পরিকল্পনা মাত্র

**কিছু চালু করা হয়নি।** পরিকল্পনা:

| বিষয় | পরিকল্পনা |
|---|---|
| Update framework | **Velopack** (free, open source) — Rust/Windows-এ কাজ করে; GitHub Releases-কে update feed হিসেবে ব্যবহার করে |
| Update server | আলাদা সার্ভার নেই — GitHub Releases (free) থেকেই update আসবে |
| চ্যানেল | Beta channel প্রথমে (Phase 79-এর staged rollout-এর সঙ্গে), তারপর Stable channel |
| Rollback | Velopack-এর rollback — নতুন version-এ সমস্যা হলে আগের version-এ ফেরা যাবে; rollback-এর test Phase 79-এর আগে করতে হবে |
| ব্যবহারকারীর নিয়ন্ত্রণ | Update নিজে থেকে install হবে না — ব্যবহারকারীকে জানানো হবে, সে চাইলে update করবে; "check for updates" Settings-এ থাকবে (FR-39) |
| খরচ | ০ — Velopack free, GitHub Releases free |

**বাকি:** Velopack integration-এর spike (Phase 74-এ) — Windows-এ Velopack-এর Rust binding কাজ করে কি না, update feed GitHub Releases থেকে ঠিকভাবে পড়ে কি না — তারপরেই সিদ্ধান্ত।

---

## ৭. Phase 75 — Telemetry Opt-in — পরিকল্পনা মাত্র, default OFF

**Telemetry কোড লেখা হয়নি, কিছু সংগ্রহ করা হচ্ছে না।** পরিকল্পনা (PRD NFR-11):

| নিয়ম | বিবরণ |
|---|---|
| Default | **OFF** — install-এর পর telemetry বন্ধ থাকবে; ব্যবহারকারী নিজে চালু না করলে কিছু পাঠানো হবে না |
| Opt-in | Settings-এ (FR-39) একটাই স্পষ্ট toggle — "Help improve KalaBoot by sending anonymous usage data" — চালু করলে তবেই পাঠানো হবে |
| কী পাঠানো যাবে | শুধু anonymous ব্যবহারের তথ্য — যেমন কোন feature ব্যবহার হয়েছে, কোন error code এসেছে, OS version, KalaBoot version |
| কী কখনো পাঠানো যাবে না | কোনো ব্যক্তিগত তথ্য নয় — ISO-র নাম/path, disk serial, volume label, file path, IP address, ব্যবহারকারীর নাম — কিছু নয় |
| কোথায় যাবে | Free tier / নিজের GitHub issue-ভিত্তিক feedback — কোনো paid analytics সার্ভিস নয়; Sentry-র paid tier ব্যবহার করা হবে না |
| বন্ধ করা | যেকোনো সময় Settings থেকে বন্ধ করা যাবে; বন্ধ করলে আর কিছু পাঠানো হবে না |

**বাকি:** Telemetry-র নকশা ও বাস্তবায়ন Phase 75-এ — তার আগে কোনো তথ্য সংগ্রহ করা হবে না।

---

## ৮. Phase 76–79 — Beta (পরিকল্পনা মাত্র)

**কোনো beta ব্যবহারকারী ডাকা হয়নি, কোনো beta release দেওয়া হয়নি।**

### ৮.১ Phase 76 — Beta Users (ছোট স্বেচ্ছাসেবী দল)

| বিষয় | পরিকল্পনা |
|---|---|
| কারা | ছোট দল — ৫–১০ জন স্বেচ্ছাসেবী; টেকনিশিয়ান ও সাধারণ ব্যবহারকারী মিশিয়ে; বাংলাদেশের ব্যবহারকারী থাকলে ভালো (বাংলা UI যাচাইয়ের জন্য) |
| কীভাবে ডাকা হবে | GitHub Discussions (free) + পরিচিত টেকনিশিয়ানদের ব্যক্তিগতভাবে জানানো — কোনো paid বিজ্ঞাপন নয় |
| শর্ত | স্বেচ্ছায়; beta মানে bug থাকতে পারে — এটা আগেই জানানো হবে; **beta-তে real disk-এ লেখার আগে backup নেওয়ার নির্দেশনা থাকবে** |
| যা দেওয়া হবে | Beta channel-এর build (self-signed + attestation + SHA-256 সহ) + কী test করতে হবে তার তালিকা |

### ৮.২ Phase 77 — Beta Feedback (মতামত সংগ্রহ)

| পথ | বিবরণ |
|---|---|
| GitHub Issues (প্রধান) | Bug report template (Phase 94-এর সঙ্গে) — version, OS, ধাপ, log attach করার জায়গা |
| GitHub Discussions | সাধারণ মতামত, feature অনুরোধ |
| In-app (opt-in) | "Send feedback" — log ফাইল attach করে issue খোলার লিঙ্ক; telemetry নয়, ব্যবহারকারী নিজে পাঠাবে |
| ভাষা | বাংলা + ইংরেজি — দুটোতেই feedback নেওয়া হবে |

### ৮.৩ Phase 78 — Beta Triage (Bug বাছাই)

| অগ্রাধিকার | কী | ব্যবস্থা |
|---|---|---|
| **P0 — Critical** | ভুল ডিস্কে লেখা, ডেটা মুছে যাওয়া, crash-এ লেখা থেমে যাওয়া | সঙ্গে সঙ্গে কাজ থামিয়ে fix; প্রয়োজনে beta বন্ধ করে rollback (Phase 74) |
| **P1 — High** | লেখা ব্যর্থ, verify fail, boot হয় না, UI-তে ভুল তথ্য | পরের beta build-এ fix |
| **P2 — Medium** | গতি কম, progress ভুল, ছোট UI সমস্যা | v1.0-এর আগে fix |
| **P3 — Low** | বানান, ছোট সাজানোর সমস্যা | v1.0-এর পরে ভাবা যাবে |

### ৮.৪ Phase 79 — Staged Rollout (ধাপে ধাপে ছাড়া)

| ধাপ | কারা পাবে | শর্ত (পরের ধাপে যাওয়ার আগে) |
|---|---|---|
| ১% | Beta দলের ভেতরের ছোট অংশ | ৪৮ ঘণ্টায় কোনো P0 bug নেই |
| ৫% | পুরো beta দল | ১ সপ্তাহে কোনো P0 bug নেই; P1-এর সংখ্যা কমছে |
| ১০% | Beta channel-এর সবাই (GitHub Releases-এ beta tag) | আগের ধাপের শর্ত + verify-after-write ১০০% |
| ৫০% | Stable channel-এর অর্ধেক (Velopack-এর staged rollout) | আগের ধাপের শর্ত + কোনো নতুন P0 নেই |
| ১০০% | সবাই (v1.0, G82 অনুমোদনের পর) | G82 — ব্যবহারকারীর অনুমোদন লাগবে |

**নিয়ম:** যেকোনো ধাপে P0 bug পাওয়া গেলে rollout থামবে, আগের ধাপে ফেরা হবে (rollback), fix-এর পর আবার শুরু হবে। v1.0 release (G82) ছাড়া ১০০%-এ যাওয়া যাবে না।

---

## ৯. Phase 70–79 — CI ও নিরাপত্তা পরিকাঠামো (যা এই phase-এ আসলে করা হয়েছে)

| # | কাজ | ফাইল | অবস্থা |
|---|---|---|---|
| 1 | CI workflow লেখা | `.github/workflows/ci.yml` | ✅ লেখা হয়েছে; **GitHub-এ চলেনি — পরীক্ষা হয়নি** |
| 2 | Secrets scan | এই ডকের §৩ | ✅ সম্পূর্ণ — আসল secret নেই |
| 3 | `.gitignore` যোগ করা | `.gitignore` | ✅ তৈরি — আগে ছিল না |
| 4 | `SECURITY.md` লেখা | `SECURITY.md` | ✅ তৈরি — vulnerability reporting GitHub Issues-এর মাধ্যমে; কোনো আসল contact (email) নেই |
| 5 | Signing | — | ⛔ করা হয়নি — G72 STOP |
| 6 | Release / beta | — | ⛔ করা হয়নি — G82 STOP |

### ৯.১ CI workflow-এ কী আছে (`.github/workflows/ci.yml`)

| Job | কী করে | Runner |
|---|---|---|
| `build-test` (ubuntu-latest) | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo build --release` | ubuntu-latest |
| `build-test` (windows-latest) | একই — Windows-এ build+test (KalaBoot-এর আসল platform) | windows-latest |
| `audit` | `cargo install cargo-audit --locked` → `cargo audit` (RustSec advisory DB) | ubuntu-latest |
| `sbom` | `anchore/sbom-action@v0` (Syft, free) → CycloneDX JSON → workflow artefact হিসেবে upload (৯০ দিন) | ubuntu-latest |

**যা CI-তে নেই (ইচ্ছাকৃতভাবে নয় — পরের ধাপে):** `cargo-deny` (Phase 61-এর সঙ্গে যোগ করা হবে), fuzzing (Phase 66), Windows-এ installer build (Phase 82-এর আগে নয়), signing (G72-এর আগে নয়)।

**সতর্কতা:** এই workflow GitHub-এ push না হওয়া পর্যন্ত পরীক্ষা হয়নি। প্রথম run-এ fail হলে workflow বা কোড ঠিক করতে হবে — check দুর্বল করে green করা যাবে না।

### ৯.২ স্থানীয় যাচাই (2026-12-24, এই মেশিনে)

| যাচাই | ফল |
|---|---|
| `cargo fmt --check` | ✅ পাস (rustc/cargo 1.100.1) |
| `cargo clippy` / `cargo test` (স্থানীয়) | এই phase-এ চালানো হয়নি — CI-তে চলবে (GitHub runner-এ) |
| Secrets scan | ✅ আসল secret নেই (§৩) |

---

## ১০. Gate তালিকা (G70–G79)

| Gate | Phase | ব্যবহারকারীর অনুমোদন লাগবে? | অবস্থা |
|---|---|---|---|
| G70 | Security Review | না | ✅ পর্যালোচনা সম্পূর্ণ (এই ডক) |
| G71 | Secrets Scan | না | ✅ স্ক্যান সম্পূর্ণ — secret নেই |
| G72 | Signing | **হ্যাঁ — STOP** | ⛔ কিছু sign করা হয়নি; অনুমোদন ছাড়া এগোনো যাবে না |
| G73 | SBOM | না | 📋 পরিকল্পনা — CI-তে job লেখা, এখনো চলেনি |
| G74 | Updates | না | 📋 পরিকল্পনা মাত্র (Velopack spike বাকি) |
| G75 | Telemetry Opt-in | না | 📋 পরিকল্পনা মাত্র (কোড লেখা হয়নি) |
| G76 | Beta Users | না | 📋 পরিকল্পনা মাত্র (কাউকে ডাকা হয়নি) |
| G77 | Beta Feedback | না | 📋 পরিকল্পনা মাত্র |
| G78 | Beta Triage | না | 📋 পরিকল্পনা মাত্র |
| G79 | Staged Rollout | না | 📋 পরিকল্পনা মাত্র (কোনো release নেই) |
| G82 | v1.0 Release | **হ্যাঁ** | ⛔ এখনো নয় |

---

## ১১. পরের ধাপ

1. **Repo GitHub-এ push করা** (Phase 38/82-এর কাজের সঙ্গে) — তারপর CI প্রথমবার চলবে; fail হলে ঠিক করতে হবে।
2. **Phase 80–81** — Release Notes ও Changelog লেখা।
3. **G72** — Signing-এর জন্য ব্যবহারকারীর অনুমোদন চাওয়া (SignPath যাচাই-সহ) — অনুমোদন না পেলে signing ছাড়াই beta এগোবে (self-sign-ও নয়)।
4. **Phase 76** — Beta দল ডাকা — G72-এর পরে, beta build তৈরি হলে।

---

## ১২. তথ্যসূত্র

- Phase 4 report: `docs/phase-4-planning-and-budget.md` (§৪ বাজেট ০, §৬ Risk Register R1–R12, গ্রুপ H Phase 70–79)
- Phase 7 report: `docs/phase-7-pricing-research.md` (§৪.১ signing-এর দাম ও free বিকল্প)
- Phase 10 PRD Draft: `docs/phase-10-prd-draft.md` (§৫ FR-02–FR-05, FR-07, FR-18/FR-19; §৬ NFR-05/06/07/11; §১১ OQ-05)
- কোড (2026-12-24-এ পড়ে যাচাই করা): `crates/kalaboot-core/src/disk.rs` (`is_safe_target`, `write_dd`-এর gate), `crates/kalaboot-core/src/write.rs` (`verify_after_write`), `crates/kalaboot-core/src/iso.rs` (কোনো `unsafe` নেই)
- CI: `.github/workflows/ci.yml` (এই phase-এ লেখা, GitHub-এ পরীক্ষা হয়নি)
- `SECURITY.md` (এই phase-এ লেখা), `.gitignore` (এই phase-এ তৈরি)
