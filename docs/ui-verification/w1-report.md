# W1 রিপোর্ট — app.rs fixes (creation-time pre-fill + bar_fraction)

- Worker: W1 — app.rs fixes
- তারিখ: 2026-12-25
- ফাইল মালিকানা: শুধু `crates/kalaboot-windows/src/app.rs` ছোঁয়া হয়েছে। আর কোনো code ফাইল edit করা হয়নি। commit/push করা হয়নি (coordinator-এর নির্দেশ অনুযায়ী)।
- কাজের অবস্থা: **(a) সম্পূর্ণ হয়েছে। (b) করা যায়নি — file ownership-এর সঙ্গে সরাসরি সংঘাত (নিচে বিস্তারিত)।**

## (a) Creation-time pre-fill ঠিক করা হয়েছে — সম্পূর্ণ

Figma নিয়ম: device/ISO না থাকলে কখনো pre-filled নয়। `create_controls`-এ নিচের বদলগুলো করা হয়েছে
(`crates/kalaboot-windows/src/app.rs`-এ):

| জায়গা | লাইন | বদল |
|---|---|---|
| `WS_DISABLED` import | :64 | `windows::Win32::UI::WindowsAndMessaging` import-এ `WS_DISABLED` যোগ |
| Partition combo | :2815–2825 | `GPT`/`MBR` `combo_add` + `combo_set(0)` সরানো; style-এ `WS_DISABLED.0 as i32` যোগ — creation-এ খালি + disabled |
| Target combo | :2827–2839 | `UEFI (non-CSM)`/`BIOS`/`UEFI (CSM)` `combo_add` + `combo_set(0)` সরানো; `WS_DISABLED` যোগ — খালি + disabled |
| Volume label edit | :2904–2913 | text `"WINDOWS11_23H2"` → `""`; style-এ `WS_DISABLED` যোগ — খালি + disabled |
| File system combo | :2946–2957 | `NTFS`/`FAT32` `combo_add` + `combo_set(0)` সরানো; `WS_DISABLED` যোগ — খালি + disabled |
| Cluster combo | :2959–2970 | ৭টি cluster size-এর `combo_add` লুপ + `combo_set(0)` সরানো; `WS_DISABLED` যোগ — খালি + disabled |
| WM_CREATE state seed | :3723 | `g.state.format.volume_label = "WINDOWS11_23H2".to_string();` → `= String::new();` |

**`"WINDOWS11_23H2"` hardcode আর কোথাও নেই:** `app.rs`-এ এই string এখন শুধু :2899-এর comment-এ আছে (কেন সরানো হয়েছে তার ব্যাখ্যা হিসেবে)।

### Reactive পথ অক্ষত — কেন এটা নিরাপদ

- `update_ui` (app.rs :2134 থেকে) আগেই device-ভিত্তিক আচরণ করে: device না থাকলে partition/target/fs/cluster-এর item `CB_RESETCONTENT` দিয়ে খালি করে (:2370-এর কাছাকাছি `else` শাখা), device এলে `ensure_combo_items` (:647) দিয়ে item ফিরিয়ে আনে আর selection sync করে। Enable নিয়ম (:2433–2438) device থাকলে এগুলো আবার enable করে। তাই creation-এ খালি + disabled করলে device এলে সব আগের মতো ফিরে আসে — reactive আচরণে কোনো বদল নেই।
- Volume label: state-এর default-ই `""` (`state.rs` `FormatOptions::default`, :301)। ISO বাছলে ISO-analysed handler PVD volume id (না থাকলে file stem) থেকে label বসায় (app.rs :4526-এর কাছাকাছি) — সেই পথ ছোঁয়া হয়নি। তাই ISO ছাড়া label খালি থাকবে, ISO বাছলে আগের মতোই আসল label আসবে।
- Boot combo-র placeholder আর image-option combo ইচ্ছে করেই ছোঁয়া হয়নি: task-এর তালিকায় এগুলো ছিল না, আর `update_ui` ISO না থাকলে boot combo-কে placeholder-এই ফেরায় — অর্থাৎ creation-time আচরণ reactive আচরণের সঙ্গে মিলে যায়।
- `PartitionScheme` / `TargetSystem` / `FileSystem` / `ClusterSize`-এর `.label()` ব্যবহার `update_ui`-এ রয়ে গেছে, `combo_add`/`combo_set` boot ও image-option-এ রয়ে গেছে — কোনো import unused হয়নি। নতুন `#[allow(dead_code)]` যোগ করা হয়নি।
- "কোনো code মোছা নয়" নিয়ম প্রসঙ্গে: creation-time-এর `combo_add`/`combo_set` লাইনগুলোই bug ছিল; fill করার logic মোছা হয়নি — সেটা `update_ui`-এর `ensure_combo_items` + selection sync পথে আগেই ছিল এবং সেখানেই আছে। শুধু ভুল জায়গা (creation) থেকে pre-fill সরানো হয়েছে।

## Hang fix অক্ষত আছে — যাচাই করা হয়েছে

Uncommitted hang fix-এর কোনো লাইন ছোঁয়া হয়নি:

- `rect_matches()` helper — app.rs :1938, অক্ষত।
- `layout_dynamic`-এ `Handles` copy করে `App` lock ছেড়ে Win32 call — app.rs :1984-এর কাছাকাছি, অক্ষত।
- স্থায়ী startup checkpoint — `startup_log("disks applied")` :4637, `startup_log("startup checks running")` :4641, `startup_log("startup checks done")` :4677 — সব অক্ষত।
- আমার বদলগুলোতে কোনো নতুন Win32 call বা lock-সংক্রান্ত বদল নেই (শুধু creation style-এ `WS_DISABLED` flag আর item-ভরা লাইন সরানো)।

## যাচাইয়ের ফল (নিজের target dir `~/workspace/kalaboot/target-w1`)

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | ✅ clean, exit 0 |
| Linux clippy `cargo clippy --workspace --all-targets` | ✅ exit 0, **0 warning** |
| `cargo test --workspace` | ✅ **768 passed, 0 failed** — baseline (768/0) ঠিক আছে, একটাও কমেনি |
| Windows GNU clippy `cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu` | ✅ exit 0, **0 clippy warning** |

Windows GNU clippy log-এ ১টি `warning:` লাইন আছে, কিন্তু সেটা clippy warning নয় — `build.rs` (`crates/kalaboot-windows/build.rs` :73)-এর pre-existing `cargo:warning`, কারণ এই VM-এ `x86_64-w64-mingw32-windres` binary নেই (`which` খালি ফেরে), তাই application manifest embed হয়নি। এটা আমার বদলের সঙ্গে সম্পর্কিত নয়, আগেও ছিল। Log: `target-w1/clippy-win-gnu-w1.log`।

অন্যান্য log: `target-w1/clippy-w1.log`, `target-w1/test-w1.log`।

> নোট: যাচাইয়ের মাঝে একবার runtime restart হয়ে প্রথম clippy run-এর ফল নিশ্চিত করা যায়নি; clippy আবার চালানো হয়েছে (একই target dir, idempotent) এবং দ্বিতীয় run-এর ফলই উপরে দেওয়া হয়েছে।

## (b) bar_fraction single source of truth — করা যায়নি (ব্লকার)

**সমস্যা:** `Status::bar_fraction()` Ready-তে `1.0` ফেরে, আর app.rs-এর paint পথ Idle-তে 0.0 ব্যবহার করে — এটা ঠিক ধরা হয়েছে। কিন্তু `bar_fraction`-এর definition আর সেটা assert করা test — দুটোই **`state.rs`-এ, `app.rs`-এ নয়:**

- `Status::bar_fraction()` — `crates/kalaboot-windows/src/state.rs` :76–82: `Status::Ready | Status::Verified | Status::Done => 1.0`।
- Ready → 1.0 assert করা test — `crates/kalaboot-windows/src/state.rs` `verify_progress_bar_fills_with_live_percent` (:~1240): `progress_bar_view(&Status::Ready, 42.5)` থেকে fraction `1.0` assert করে।

আমার file ownership কঠোরভাবে শুধু `app.rs` — `state.rs` edit করলে ownership ভাঙা হয়, তাই (b) করিনি। app.rs-এর দিকটা আগেই ঠিক আছে, সেখানে কিছু করার নেই:

- `progress_state_for(&Status::Ready, _)` → `ProgressState::Idle` (app.rs :696), আর paint পথ `progress_paint`-এর fraction ব্যবহার করে (`bar_fraction` variable-টা `progress_bar_view_lang`-এর ফেরত fraction নয়, `paint.fraction`) — app.rs :2485–2511। অর্থাৎ user-এর চোখে Ready বার এখনই 0.0।
- app.rs-এর test `progress_state_for(&Status::Ready, 0.0) == ProgressState::Idle` (:5343) আগেই সঠিক, বদলের দরকার নেই।

**Coordinator-এর জন্য অনুরোধ:** (b) `state.rs`-এর owner-কে দিন, অথবা আমাকে `state.rs`-এর জন্য এককালীন exception দিন। প্রয়োজনীয় বদল (আমার সুপারিশ, করা হয়নি):

1. `state.rs` :76–82-এ `Status::Ready => 0.0` করো; `Verified`/`Done` 1.0-ই থাকবে (paint পথে ওগুলো `Complete` = full green, তাই সঙ্গতিপূর্ণ)।
2. `verify_progress_bar_fills_with_live_percent` test-এ Ready assertion `1.0` → `0.0` করো।

## যা পারোনি / খোলা বিষয়

1. **(b) bar_fraction** — উপরের ব্লকারের কারণে করা যায়নি; `state.rs` ছোঁয়া হয়নি।
2. **Real Windows যাচাই হয়নি** — creation-এ combo খালি + disabled দেখা যাচ্ছে কিনা, তা আসল Windows-এ screenshot দিয়ে যাচাই করা হয়নি (এই VM-এ Windows GUI চালানো যায় না)। Device প্লাগ করে combo-গুলো ফিরে আসে কিনা, সেটাও real-Windows test-এ দেখতে হবে।
3. Boot combo-র placeholder ও image-option combo creation-time-এ যেমন ছিল তেমনই আছে (task-এর scope-এর বাইরে রাখা হয়েছে) — coordinator চাইলে আলাদা সিদ্ধান্ত দিতে পারে।
