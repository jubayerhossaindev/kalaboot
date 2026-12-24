# Group 5 — Monitoring / Beta / macOS / Linux / Maintenance / Gate / Incident (Agent 14–20)

তারিখ: 2026-12-24।

## ১৪. Monitoring / Analytics

- Telemetry ডিফল্ট OFF (`Settings.update_check = false`) — KalaBoot ডিফল্টে
  কোনো network request করে না, কোনো analytics সার্ভিস নেই (বাজেট ০)।
- যা আছে: local audit log (`AuditEvent`, JSON লাইন), Rufus-ধাঁচের log
  (`log_header` + `save_log`, `[LEVEL] message` ফরম্যাট) — টেস্টে পিন করা।
- Procedure: সমস্যা হলে ব্যবহারকারী log ফাইল পাঠায়; কোনো auto-upload নেই।
  Crash report পাঠানোর কোনো ব্যবস্থা নেই — ইচ্ছাকৃত (privacy)।

## ১৫. Beta / Community

- Beta release দেওয়া হয়নি; কোনো beta চ্যানেল/ফোরাম এখনো নেই।
- Beta procedure (এই রিপোর্টের সিদ্ধান্ত): প্রথম beta শুধু GitHub release-এ
  (draft, pre-release ট্যাগ), SBOM সহ, "Windows-এ পরীক্ষা করুন, USB-তে
  লেখার আগে VM/test disk ব্যবহার করুন" সতর্কতাসহ। Community feedback
  GitHub Issues-এ — কোনো paid সার্ভিস নয়।

## ১৬. macOS

- অবস্থা (Phase 80–99 ডক অনুযায়ী): **macOS shell বানানো হয়নি — শুধু design
  লেখা হয়েছে।** AppKit shell (G85) ও macOS signing (G86) বাকি।
- Core-এ macOS পথ: `list_disks` Linux/macOS-এ `/sys/block` + `/proc/partitions`
  fallback ব্যবহার করে; system disk কখনো safe target নয়।

## ১৭. Linux

- Core Linux পথ আছে ও টেস্ট হয়: `/sys/block` থেকে disk তালিকা, removable
  ফ্ল্যাগ, system disk শনাক্তকরণ। এই task-এর সব ৩৮টি টেস্ট Linux-এ পাস।
- **GTK4 shell বানানো হয়নি** (G87/G88 বাকি); Linux-এ GUI শুধু stub।
- Linux packaging (AppImage/Flatpak/deb) — কোনো সিদ্ধান্ত হয়নি, paid কিছু নয়।

## ১৮. Maintenance / Dependency Update

- `Cargo.lock`-এ ১১১টি প্যাকেজ। CI-তে `cargo audit` ধাপ আছে (RustSec DB),
  কিন্তু এখনো চলেনি (push হয়নি)।
- Procedure: মাসে একবার `cargo update` + `cargo audit` + `cargo test`;
  major bump-এ আলাদা PR; `cargo-deny` যোগ করা বাকি (Phase 61-এর পরিকল্পনা)।
- `fuzz/` ক্রেটের নিজস্ব `Cargo.lock` আছে — আপডেটের সময় দুটোই দেখতে হবে।

## ১৯. Gate

- Gate চেকলিস্ট (এই গ্রুপের রায়):
  - ✅ Core safety gate + write/verify টেস্ট (৩৮টি, সব পাস)
  - ✅ i18n key-set সম্পূর্ণ (en = bn, ১৪০ key)
  - ✅ Fuzz corpus + malformed-input টেস্ট
  - ⚠️ SBOM অসম্পূর্ণ (৩১ প্যাকেজ বাদ) — release gate-এর আগে ঠিক করতে হবে
  - ⚠️ `basename_only` Windows-পাথ ফাঁস (Linux) — ফিক্স বাকি
  - 🔒 G46 (প্রথম real-disk write — VM/test disk) — **ছোঁয়া হয়নি**
  - 🔒 G72 (signing) — **ছোঁয়া হয়নি**
  - 🔒 CI প্রথম run — push-এর পরে
- এই গ্রুপ কোনো gate খোলেনি বা বন্ধ করেনি — শুধু অবস্থা নথিভুক্ত করেছে।

## ২০. Incident / Recovery

- Kill-switch: `AuditKind::KillSwitchActivated` + feature flag ব্যবস্থা আছে
  (`ALL_FLAGS`: wue, persistence, badblocks, update_check, tutorial_v2,
  secureboot_helper, advanced_drive_props, white_mode — ৮টি flag, টেস্টে পিন করা)।
- Incident procedure:
  1. ভুল write / ভুল disk ধরা পড়লে: audit log সংরক্ষণ, flag দিয়ে
     সংশ্লিষ্ট ফিচার বন্ধ করা (kill-switch), নতুন release নয় — flag পরিবর্তন।
  2. ভাঙা ISO / crash: log + ISO-র SHA-256 + audit লাইন সংগ্রহ; fuzz
     corpus-এ ইনপুট যোগ করা; regression test (`g5_fuzz_inputs.rs`-এর ধাঁচে) লেখা।
  3. Rollback: আগের release binary + SBOM artifact GitHub-এ রাখা;
     কোনো auto-update নেই বলে ভুল version নিজে থেকে ছড়ায় না।
  4. Real-disk দুর্ঘটনা হলে: G46 procedure (`docs/g46-vm-test-procedure.md`)
     অনুযায়ী VM/test disk-এ পুনরাবৃত্তি করে যাচাই, তারপরেই ফিক্স।
- এখনো কোনো incident ঘটেনি; procedure-টি পরীক্ষা (drill) করা হয়নি।
