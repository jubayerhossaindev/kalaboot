# Group 5 রিপোর্ট — Windows GUI / QA / Security / Release / Platform (২০টি agent)

তারিখ: 2026-12-24। ১০০-agent run-এর Group 5। আগের ৮৭টির মধ্যে পরের ২০টি agent।
নিয়ম মেনে করা হয়েছে: source এডিট শুধু নতুন test ফাইল হিসেবে
(`crates/kalaboot-core/tests/g5_*.rs`), অন্য কোনো `.rs` ফাইল ছোঁয়া হয়নি;
real-disk write নয়, signing/publish/push নয়, paid কিছু নয়, code duplicate নয়।

## সারাংশ

- **২০টির মধ্যে ২০টিই run হয়েছে।**
- **নতুন test: ৭টি ফাইল, ৩৮টি টেস্ট — ৩৮টিই পাস।**
  (`cargo test -p kalaboot-core --test g5_*`, প্রতিটি ফাইল আলাদাভাবে চালিয়ে
  যাচাই করা; `rustfmt --check` পাস।)
- **২টি আসল ফল (finding) পাওয়া গেছে** — দুটোই টেস্টে পিন করে রাখা হয়েছে,
  ফিক্স করা হয়নি (source এডিট নিষেধ ছিল বলে)।

## প্রতিটা agent কী করলো

| # | Agent | কাজ | ফলাফল |
|---|---|---|---|
| ১ | Windows GUI | Figma ৮ screen বনাম `app.rs`/`state.rs` মিল যাচাই | START/GPT/UEFI/NTFS/volume label — সব কন্ট্রোল আছে; টেস্টে পিন করা |
| ২ | Windows API Research | Win32 API ব্যবহার যাচাই | `windows 0.58`, VDS, IOCTL, UIA — কোডে আছে; Windows-এ চালানো হয়নি |
| ৩ | QA/Test | Test plan + ৭টি নতুন integration test ফাইল | **৩৮টি টেস্ট, সব পাস** |
| ৪ | E2E Test | `windows-gui-test.yml` procedure যাচাই | ধাপগুলো ঠিক আছে; launch smoke-ই সীমা; workflow এখনো চলেনি |
| ৫ | Fuzzing | `fuzz/` ক্রেট + malformed-input টেস্ট | ২ টার্গেট + corpus আছে; ৬৪ mutation-এ panic নেই |
| ৬ | Benchmark/Profiling | Speed গণিত + মাপা | গণিত পিন করা; SHA-256 16 MiB ২.১৩ সেকেন্ড — তবে লোডের মধ্যে মাপা, প্রতিনিধিত্বমূলক নয় |
| ৭ | Localization/i18n | en+bn string table coverage | **১৪০ key, en = bn হুবহু**; ≥৭৫% bn স্ট্রিং বাংলা স্ক্রিপ্টে |
| ৮ | Security/Threat Modeling | থ্রেট নোট | Safety gate একটাই; audit redaction; privacy default |
| ৯ | Hardening | Defaults/cancel/elevation যাচাই | ভাঙা settings-এ panic নেই; cancel কাজ করে |
| ১০ | Secrets | Secrets scan | **আসল secret পাওয়া যায়নি**; CI-তে কোনো `secrets.*` নেই |
| ১১ | Signing | G72 procedure যাচাই | Procedure আছে (১৩৫ লাইন); **signing করা হয়নি** — অনুমোদন ছাড়া করা যাবে না |
| ১২ | SBOM/License | SBOM ↔ Cargo.lock মিল যাচাই | ৮২ component সব lock-এ আছে; **কিন্তু ৩১ প্যাকেজ SBOM-এ নেই** (নিচে দেখুন) |
| ১৩ | DevOps/Release | CI workflow YAML যাচাই | fmt/clippy/test/build/audit/SBOM — সব ধাপ আছে; **CI এখনো চলেনি** |
| ১৪ | Monitoring/Analytics | Telemetry/audit/log যাচাই | Telemetry ডিফল্ট OFF; local audit log + log header আছে |
| ১৫ | Beta/Community | Beta procedure লেখা | Beta দেওয়া হয়নি; GitHub release-ভিত্তিক procedure লেখা হয়েছে |
| ১৬ | macOS | অবস্থা যাচাই | **Shell বানানো হয়নি — শুধু design** (Phase 80–99 ডক অনুযায়ী) |
| ১৭ | Linux | Linux পথ যাচাই | `/sys/block` disk তালিকা কাজ করে; সব টেস্ট Linux-এ পাস; GTK4 shell বানানো হয়নি |
| ১৮ | Maintenance/Dependency Update | Lock/audit অবস্থা + procedure | ১১১ প্যাকেজ; `cargo audit` CI-তে আছে, চলেনি |
| ১৯ | Gate | Gate চেকলিস্ট | G46/G72 ছোঁয়া হয়নি; SBOM + audit গ্যাপ gate-এর আগে ঠিক করতে হবে |
| ২০ | Incident/Recovery | Incident procedure লেখা | Kill-switch + flag ব্যবস্থা আছে; rollback/audit procedure লেখা হয়েছে |

## মূল ফলাফল

1. **Safety gate শক্ত:** `is_safe_target` (removable + non-system) — ৪-কম্বিনেশন
   matrix, unsafe target-এ write প্রত্যাখ্যান, tamper-এ verify ব্যর্থ — সব টেস্টে পাস।
2. **i18n সম্পূর্ণ:** ১৪০টি key-তে en ও bn-এর set হুবহু এক।
3. **Fuzz-প্রস্তুতি আছে:** `fuzz/` ক্রেট, ২ টার্গেট, seed corpus; ভাঙা ISO-তে panic নয়।
4. **Secrets পরিষ্কার:** কোডবেসে কোনো আসল secret নেই।

## ⚠️ বাকি / ঘাটতি (সৎভাবে)

1. **SBOM অসম্পূর্ণ — release-এর আগে ঠিক করতে হবে।** SBOM-এ ৮২টি component,
   Cargo.lock-এ ১১১টি প্যাকেজ। **৩১টি প্যাকেজ SBOM-এ নেই**, যার মধ্যে
   `flate2`, `rsa`, `rand`, `sha1` (সরাসরি dependency) আছে। টেস্ট
   `g5_sbom_reports_its_gaps` এই ঘাটতি পিন করে রেখেছে।
2. **`basename_only()` Linux-এ Windows পাথ ফাঁস করে।** `C:\Users\jubayer\x.iso`
   Linux-এ পুরোটাই audit log-এ যায় (ব্যবহারকারীর নামসহ)। টেস্ট
   `g5_audit_windows_path_limitation_documented` পিন করে রেখেছে; ফিক্স বাকি।
3. **GUI আসল Windows-এ চালানো হয়নি; CI একবারও চলেনি** (repo push হয়নি)।
   Windows-এ binary আকার, RSS, startup, আসল USB গতি, QEMU boot — সবই বাকি।
4. **G46 (প্রথম real-disk write) ও G72 (signing) ছোঁয়া হয়নি** — অনুমোদন লাগবে।
5. **Benchmark সংখ্যা প্রতিনিধিত্বমূলক নয়** — SHA-256 ৭.৫ MiB/s এসেছে ১০০-agent
   run-এর লোডের মধ্যে; Rufus-এর সঙ্গে তুলনা হয়নি।
6. ছোট: en এন্ট্রি ১৪৫টি বনাম bn ১৪৩টি (key-set এক, সম্ভবত en-এ ২টি duplicate);
   binary নামের সংঘর্ষ (`kalaboot-cli` বনাম `kalaboot-windows` — দুটোই `kalaboot`)।
7. macOS/Linux shell, beta release, `cargo-deny`, দীর্ঘ cargo-fuzz run — বাকি।

## ফাইল

- টেস্ট: `crates/kalaboot-core/tests/g5_qa_safety.rs`, `g5_security.rs`,
  `g5_i18n_settings.rs`, `g5_sbom_ci.rs`, `g5_fuzz_inputs.rs`,
  `g5_benchmark.rs`, `g5_release.rs` (৩৮টি টেস্ট)।
- বিস্তারিত ডক: `docs/100-agents-run/group-5/` —
  `01-gui-figma-parity.md`, `02-qa-e2e-fuzz-benchmark.md`, `03-i18n.md`,
  `04-security-hardening-secrets.md`, `05-signing-sbom-devops-release.md`,
  `06-platforms-monitoring-beta-maintenance-gate-incident.md`।
