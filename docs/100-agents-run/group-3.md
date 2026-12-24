# Group 3 রিপোর্ট — ১০০-Agent Run (UI/Settings/Flags + Domain/Docs/ARM)

- তারিখ: ২০২৬-১২-২৪
- গ্রুপ: ২০টি agent (Visual Regression, Performance Budget, Portable Mode, Settings, Interactive Tutorial, Feature Flag, Kill Switch, Audit Trail, Threat Intelligence, Trademark Watch, Domain, Email & Newsletter, Code Documentation, Migration Guide, USB Driver, Encryption, Diagnostics, Disk Clone, Legacy BIOS, ARM Support)
- ভিত্তি: ৬০-agent run-এর রিপোর্ট (`docs/60-agents-run-report.md`) — Group 5 ও 6-এর বাকি ফাঁক
- বিস্তারিত: `docs/100-agents-run/group-3/` (২০টি ডক)

## সারসংক্ষেপ

| বিষয় | ফলাফল |
|---|---|
| ২০টির মধ্যে run হয়েছে | **২০টি** |
| `cargo check -p kalaboot-core` | ✅ **পাস** (১টি warning — `zip.rs:232`-এ `unused_mut`, আগে থেকেই আছে, আমার ফাইল নয়) |
| `cargo test -p kalaboot-core --lib` | ✅ **৩৪০ passed, ০ failed** (গাছ এখন স্থিতিশীল — ৬০-agent রিপোর্টের সময়কার `pki.rs`/`net.rs` compile error আর নেই) |
| নতুন কোড | শুধু `settings.rs`, `feature_flags.rs`, `audit.rs` — নতুন টেস্ট **৯টি** |
| Legacy BIOS ফাঁক | ❌ কোড দিয়ে মেটেনি, কিন্তু **প্রশ্নের উত্তর মিলেছে** (নিচে দেখুন) |
| ARM64 | ✅ **Target ইনস্টল + তিন crate-ই check পাস** |
| Real-disk write / signing / publish / খরচ | **০** |

## প্রতিটা agent কী করলো

| # | Agent | কী করলো | ফলাফল |
|---|---|---|---|
| 1 | Visual Regression | ৮ screen-এর চেকলিস্ট হালনাগাদ; রেফারেন্স ফাইল যাচাই | চেকলিস্ট তৈরি; live screenshot বাকি (Windows VM লাগবে) |
| 2 | Performance Budget | CLI release নতুন করে build করে মাপা | CLI **0.994 MiB** (আগে 0.861 — বেড়েছে, তবু বাজেটের ১০ ভাগের ১ ভাগ); RSS **11.35 MiB**; সব বাজেট ✅ |
| 3 | Portable Mode | Portable শনাক্তকরণ যাচাই + টেস্ট | টেস্ট পাস; audit log-ও exe-র পাশে যায় (নতুন); Windows live যাচাই বাকি |
| 4 | Settings | `Settings::load_for_exe` helper + ৩ টেস্ট; GUI wiring design | **কোড হয়েছে**; wiring-এর সঠিক জায়গা পাওয়া গেছে (`app.rs:213`-এ theme হার্ডকোড) — dialog কোড বাকি |
| 5 | Interactive Tutorial | ৫ ধাপের চূড়ান্ত content (বাংলা + English) | Content তৈরি; MBR/BIOS ধাপে সতর্কবার্তা যোগ (Agent 19-এর ফাঁক); overlay কোড বাকি |
| 6 | Feature Flag | `FlagSet::all_with_state()` (dialog-এর জন্য) + ৪ টেস্ট | **কোড হয়েছে**; ৮টি flag অপরিবর্তিত; dialog wiring বাকি |
| 7 | Kill Switch | Revoked-list পার্স + env ব্রেক + `kill_switch_active()` + ৩ টেস্ট | **Pure core হয়েছে**; fetch + GUI disable বাকি |
| 8 | Audit Trail | `AuditLogger` + `audit_log_path()` + ২ টেস্ট; wiring টেবিল; rotation design | **কোড হয়েছে**; GUI/CLI থেকে ডাকা + rotation বাকি |
| 9 | Threat Intelligence | নতুন web search (২টি খোঁজ) | "KalaBoot" নামে ভুয়া download **পাওয়া যায়নি**; "Kala" কিবোর্ড অ্যাপ বিভ্রান্তির ঝুঁকি |
| 10 | Trademark Watch | Web search + আনুষ্ঠানিক খোঁজের চেকলিস্ট | সংঘাতের প্রমাণ মেলেনি — তবে **এটা clearance নয়**; USPTO/EUIPO/DPDT/WIPO খোঁজ বাকি |
| 11 | Domain | DNS + RDAP + Robtex আবার যাচাই | **এখনো নিশ্চিত করা যায়নি** (DNS sinkhole; RDAP 404 খালি body — প্রমাণ নয়); GitHub Pages-ই পরিকল্পনা |
| 12 | Email & Newsletter | সিদ্ধান্ত পর্যালোচনা + release-day চেকলিস্ট | GitHub Releases + Discussions-ই "নিউজলেটার"; কোনো ইমেইল পাঠানো হয়নি |
| 13 | Code Documentation | আমার ৩ ফাইলে missing-doc **৪ → ০**; পুরো crate নতুন করে মাপা | Doc যোগ হয়েছে; `wim.rs` (৯৫) সবচেয়ে বড় ফাঁক — অন্য ফাইল, বাকি |
| 14 | Migration Guide | পর্যালোচনা + ৪টি সুনির্দিষ্ট সংশোধন তালিকা | মূল ফাইলে হাত দেওয়া হয়নি (সীমার বাইরে); MBR সতর্কতা জরুরি |
| 15 | USB Driver | `dev_ext.rs` stub আবার যাচাই | Stub এখনো আছে (`NotSupported`); SetupAPI spike বাকি |
| 16 | Encryption | সিদ্ধান্ত পুনর্যাচাই | v1.0-এ encryption নয় (অপরিবর্তিত); SHA-256-ই প্রতিকার |
| 17 | Diagnostics | `collect_diagnostics()`-এর সম্পূর্ণ spec | Design পূর্ণ; `log.rs:16`-এ হার্ডকোড version নিশ্চিত; কোড বাকি |
| 18 | Disk Clone | `clone_disk()` + `write_stream`-এর সম্পূর্ণ spec | Design পূর্ণ; বাস্তবায়ন + টেস্ট বাকি |
| 19 | Legacy BIOS | **প্রথম 446 বাইট কে লেখে — উত্তর পাওয়া গেছে** | ❌ কোড দিয়ে মেটেনি (নতুন ফাইল লাগে, সীমার বাইরে); বিস্তারিত নিচে |
| 20 | ARM Support | `aarch64-pc-windows-msvc` ইনস্টল + check | ✅ **তিন crate-ই ARM64 check পাস**; CI draft তৈরি; ডিভাইসে smoke test বাকি |

## কোড পরিবর্তন (শুধু অনুমোদিত ৩ ফাইল)

- `crates/kalaboot-core/src/settings.rs` — `Settings::load_for_exe(exe_dir)`
  (startup wiring helper) + ৩টি নতুন টেস্ট + ২টি `///` doc।
- `crates/kalaboot-core/src/feature_flags.rs` — `FlagSet::all_with_state()`
  + kill-switch pure core: `parse_revoked_versions`, `version_is_revoked`,
  `kill_switch_env_active`, `kill_switch_active` + ৪টি নতুন টেস্ট।
- `crates/kalaboot-core/src/audit.rs` — `audit_log_path()`, `AuditLogger`
  + ২টি নতুন টেস্ট + ২টি `///` doc।
- যাচাই: `cargo check -p kalaboot-core` পাস; `rustfmt --check` আমার ৩ ফাইলে
  clean; নতুন টেস্টসহ পুরো lib **৩৪০ passed, ০ failed**।

## Legacy BIOS — সবচেয়ে জরুরি ফাঁক: কী পাওয়া গেল

**প্রশ্নের উত্তর মিলেছে: KalaBoot-এ প্রথম 446 বাইট কেউ লেখে না।**

- Rufus-এ লেখে `WriteMBR()` (`src/format.c:762`, ফরম্যাটের পর `format.c:1833`
  থেকে ডাকা) → ms-sys-এর `write_*_mbr()` (`src/ms-sys/br.c`) → ১১টি
  `mbr_*.h` টেমপ্লেট (Rufus 440 B, Syslinux 440 B, Win7 440 B, GRUB2 432 B
  ইত্যাদি, offset 0-এ, পার্টিশন টেবিল ছোঁয় না) + `write_bootmark` (0x55AA)।
- KalaBoot-এ: পরিকল্পিত `crates/kalaboot-core/src/mbr.rs` **ফাইলটিই নেই**;
  `bootsectors.rs`-এ শুধু PBR টেবিল (MBR টেবিল নেই); `write_mbr()` বাইট
  0..446 শূন্য রাখে; `iso_mode.rs:169`-এর পর boot code লেখার কোনো ধাপ নেই।
- **পরিণতি (P0):** ISO mode + MBR + BIOS USB boot করবে না। DD mode ঠিক আছে
  (ISO-র নিজের MBR কপি হয়), GPT/UEFI ঠিক আছে।
- **ফাঁক কোড দিয়ে মেটেনি** — কারণ `mbr.rs` নতুন ফাইল বানানো এই গ্রুপের
  ফাইল-সীমার বাইরে। `group-3/19-legacy-bios.md`-এ সম্পূর্ণ port spec দেওয়া
  আছে (১১ টেমপ্লেট, ফাংশন signature, হুকের জায়গা, টেস্ট) — সেটা করলেই মিটবে।
- বোনাস: `port-fidelity-audit.md:69` ও `format_ext.rs`-এর module doc-এ
  "ms-sys MBR লেখা port হয়েছে" বলে যে ভুল দাবি আছে, তা ধরা পড়েছে।

## ARM64 — ফাঁক আংশিক মিটেছে

- `rustup target add aarch64-pc-windows-msvc` করা হয়েছে; `cargo check`
  **তিন crate-তেই পাস** (core, cli, windows GUI — GUI-তে ১১৬টি আগে-থেকেই-থাকা
  warning)। CI-তে ARM64 job-এর draft তৈরি। বাকি: ARM64 Windows ডিভাইস/VM-এ
  smoke test, ARM64 build-এ MBR/BIOS অপশন লুকানো, release build + link।

## GUI wiring — আগের মতোই বাকি (তবে এখন সঠিক জায়গা জানা গেছে)

- Settings load: `app.rs:213`-এ theme হার্ডকোড `System` — `Settings::load_for_exe`
  helper তৈরি, কিন্তু GUI কোডে ডাকা হয়নি।
- Settings dialog, tutorial overlay, audit event ডাকা, kill-switch চেক —
  সবই design/spec পর্যায়ে; GUI কোড এই গ্রুপের সীমার বাইরে ছিল।

## কী বাকি (অগ্রাধিকার ক্রমে)

1. **P0:** `mbr.rs` port (Agent 19-এর spec অনুযায়ী) + VM-এ Legacy BIOS boot পরীক্ষা।
2. GUI wiring: settings load, Settings dialog, tutorial overlay, audit event,
   kill-switch চেক (`app.rs`/`dialogs.rs`)।
3. ARM64: CI job যোগ + ডিভাইসে smoke test।
4. Trademark আনুষ্ঠানিক খোঁজ (USPTO/EUIPO/DPDT/WIPO) + domain লাইভ ICANN যাচাই।
5. `wim.rs`/`payload.rs`-এর missing-doc; `diagnostics.rs` + `clone_disk` বাস্তবায়ন;
   SetupAPI spike; migration guide-এ ৪টি সংশোধন।

## সীমা মানা হয়েছে

- Real-disk write: ০টি | Signing: ০টি | Publish / push: ০টি | খরচ: ০ টাকা
- শুধু অনুমোদিত ফাইল ছোঁয়া হয়েছে: `settings.rs`, `feature_flags.rs`,
  `audit.rs` + `docs/100-agents-run/group-3/`। অন্য কোনো source ফাইল এডিট করা হয়নি।
