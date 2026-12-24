# Group 5 — ১০টি Agent Run রিপোর্ট

তারিখ: 2026-12-24। Scope: KalaBoot (GPLv3 1:1 port of Rufus, Rust-only)।
নিয়ম মেনে চলা হয়েছে: budget ০, কোনো real-disk write নয়, কোনো
signing/publish/push নয়, কোনো paid কিছু নয়।

## প্রতিটি agent কী করলো

| # | Agent | ফলাফল | কোথায় |
|---|---|---|---|
| 1 | Visual Regression | অনুমোদিত ছবি দেখে যাচাই; ৮টি screen-এর চেকলিস্ট লেখা হয়েছে। Screen 3 (Writing 86%) ছবির সঙ্গে মিলে। বাকি ৭টি screen-এর live screenshot যাচাই বাকি (Windows GUI এই পরিবেশে চালানো যায় না)। | `group-5/01-visual-regression.md` |
| 2 | Performance Budget | মাপা হয়েছে: GUI binary 0.348 MiB, CLI 0.861 MiB (বাজেট <10 MB ✅); `--help` peak RSS ~11.3 MiB (বাজেট <100 MB ✅); startup ~1.4 ms ✅। Write/verify গতি ও Windows GUI memory মাপা হয়নি — বাকি। | `group-5/02-performance-budget.md` |
| 3 | Portable Mode | Design লেখা: installer নেই, শুধু portable exe; settings exe-র পাশে `kalaboot.ini` থাকলে portable। `settings_path()` কোডে বাস্তবায়ন + test। GUI wiring বাকি। | `group-5/03-portable-mode.md`, `crates/kalaboot-core/src/settings.rs` |
| 4 | Settings | Settings dialog-এর spec (১১টি setting, default-সহ) + core-এ `Settings` বাস্তবায়ন (plain `key=value`, dependency নেই, নষ্ট লাইন সহনশীল)। ৫টি unit test পাস। GUI dialog বসানো বাকি। | `group-5/04-settings.md`, `crates/kalaboot-core/src/settings.rs` |
| 5 | Interactive Tutorial | ৫ ধাপের tutorial লেখা — বাংলা + English, highlight-সহ। GUI overlay বাস্তবায়ন বাকি। | `group-5/05-interactive-tutorial.md` |
| 6 | Feature Flag | Design + ৮টি flag-এর তালিকা + `FlagSet` বাস্তবায়ন (env override `KALABOOT_FEATURE_*`, safety gate flag-এর বাইরে)। ৪টি unit test পাস। Settings dialog-এ দেখানো বাকি। | `group-5/06-feature-flags.md`, `crates/kalaboot-core/src/feature_flags.rs` |
| 7 | Kill Switch | ৪ স্তরের design: in-app CANCEL, release প্রত্যাহার (revoked-version ফাইল), rollback, জরুরি যোগাযোগ। Audit-এ `kill_switch_activated` kind যোগ। Revoked-version চেকের code বাকি। | `group-5/07-kill-switch.md`, `crates/kalaboot-core/src/audit.rs` |
| 8 | Audit Trail | Design + ১৩টি event kind + redaction নিয়ম (পুরো path/serial/hash নয়)। `audit.rs` বাস্তবায়ন (dependency ছাড়া JSON-lines)। ৪টি unit test পাস। GUI/CLI wiring + log rotation বাকি। | `group-5/08-audit-trail.md`, `crates/kalaboot-core/src/audit.rs` |
| 9 | Threat Intelligence | মাসিক নজরদারি পদ্ধতি + প্রথম স্ক্যান (2026-12-24): ভুয়া KalaBoot পাওয়া যায়নি; তবে "Kala" নামে আলাদা অ্যাপ আছে — বিভ্রান্তির ঝুঁকি নথিভুক্ত। Official domain/org ঠিক হওয়া বাকি। | `group-5/09-threat-intelligence.md` |
| 10 | Trademark Watch | ১০ দফা চেকলিস্ট; web search-এ software class-এ সংঘাতের প্রমাণ মেলেনি — তবে এটি clearance নয়। USPTO/EUIPO/DPDT/WIPO-তে আনুষ্ঠানিক খোঁজ বাকি। | `group-5/10-trademark-watch.md` |

## কোডে যা যোগ হয়েছে

- `crates/kalaboot-core/src/settings.rs` — Settings + portable path (নতুন)
- `crates/kalaboot-core/src/feature_flags.rs` — ৮টি flag + FlagSet (নতুন)
- `crates/kalaboot-core/src/audit.rs` — append-only audit log (নতুন)
- `crates/kalaboot-core/src/lib.rs` — তিনটি module + re-export (সম্পাদনা)
- নতুন dependency: শূন্য।

## পরীক্ষার ফল

- Standalone harness (`/tmp/kb-g5-test`, তিনটি ফাইলের কপি): **১৩টি test পাস**।
- `cargo check -p kalaboot-core`: **পাস** (lib compile হয়)।
- ⚠️ In-tree `cargo test -p kalaboot-core --lib` **আগে থেকেই ভাঙা** —
  `net.rs` (unclosed delimiter, লাইন 646–648) ও `locfile.rs`-এ
  test-profile-এর compile error; এই group-এর কোডের সঙ্গে সম্পর্ক নেই,
  আমি ওই দুটি ফাইল ছুঁইনি। তাই নতুন module-গুলোর test standalone
  harness-এ চালানো হয়েছে। In-tree test ভাঙা অবস্থাটা ঠিক করা বাকি।

## কী বাকি (সবচেয়ে গুরুত্বপূর্ণ)

1. GUI wiring: settings load, Settings dialog, tutorial overlay, flag
   override UI, audit event ডাকা, kill-switch revoked check — design ও
   core code তৈরি, কিন্তু `kalaboot-windows`-এ বসানো হয়নি।
2. Windows-এ live যাচাই: visual regression screenshot, GUI binary
   size/memory, write/verify গতি (VM + test disk)।
3. Trademark: USPTO/EUIPO/DPDT/WIPO-তে আনুষ্ঠানিক খোঁজ।
4. In-tree `cargo test` ভাঙা (`net.rs`/`locfile.rs`) — আলাদা group-এর কাজ।
5. Kill-switch revoked ফাইল প্রকাশের ধাপ release প্রক্রিয়ায় যোগ করা।

## সারাংশ (বাংলায়)

১০টি agent-এর মধ্যে **১০টিই run হয়েছে**। ৩টি agent (Settings,
Feature Flag, Audit Trail) আসল Rust কোড + test দিয়েছে; Portable Mode
settings কোডের সঙ্গে যুক্ত; Performance Budget আসল মাপ দিয়েছে (সব
বাজেট পাস); Visual Regression অনুমোদিত ছবি দেখে ৮ screen-এর চেকলিস্ট
দিয়েছে; Tutorial, Kill Switch, Threat Intelligence, Trademark Watch
design/তালিকা/প্রথম স্ক্যান দিয়েছে।

সৎ সীমা: GUI-তে কিছুই বসানো হয়নি (শুধু design + core code); live
Windows যাচাই হয়নি; trademark clearance হয়নি; in-tree cargo test
আগে থেকে ভাঙা। কোনো real-disk write, signing বা publish করা হয়নি।
