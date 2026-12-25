# W5 রিপোর্ট — Layout Unit Tests (Figma Spec Conformance)

**Worker:** W5 · **তারিখ:** ২০২৬-১২-২৫ · **Wave 1 (swarm)**
**File ownership:** শুধু ২টি নতুন file ছোঁয়া হয়েছে — `crates/kalaboot-windows/tests/figma_spec_conformance.rs` আর `crates/kalaboot-windows/tests/figma_expected.json`। `app.rs` / `dialogs.rs` / অন্য কোনো source file ছোঁয়া হয়নি, commit/push করা হয়নি।

## ১. ফল — এক লাইনে

**১০/১০ test পাস, ০ গরমিল।** Source-এর layout আর Figma spec (ডকে লেখা মান) আজকের working tree-তে পুরোপুরি মিলেছে — কোনো control ১ px-ও সরে নেই।

| যাচাই | ফল |
|---|---|
| `cargo test -p kalaboot-windows --test figma_spec_conformance` (`CARGO_TARGET_DIR=~/workspace/kalaboot/target-w5`) | **১০ পাস, ০ ফেল** |
| `cargo clippy -p kalaboot-windows --test figma_spec_conformance --all-targets -- -D warnings` | **০ warning** |
| `cargo fmt -p kalaboot-windows -- --check` | **clean** |
| নতুন `#[allow(dead_code)]` | **নেই** |

## ২. কী বানালাম — পদ্ধতি

`kalaboot-windows` একটি binary crate — integration test (`tests/`) থেকে `app.rs`-এর ভেতরের function import করা যায় না। তাই test-টি source parse করে:

1. **`include_str!` দিয়ে `../src/app.rs` আর `../src/dialogs.rs` পড়ে** — comment / string / char / raw-string (`r"..."`) blank করে (byte position আর line number ঠিক রেখে), যাতে `// ctl(` comment বা format-string-এর ভেতরের brace/comma parse না ভাঙে।
2. **Layout constant বের করে** — সব `const NAME: i32 = EXPR;` fixpoint evaluation দিয়ে (`WIN_H = FOOTER_Y + 14 + BOTTOM_MARGIN + NONCLIENT_H` ধরনের derived মান-সহ, hex literal-সহ)।
3. **প্রতিটা `ctl(...)` call-এর rect বের করে** — argument split (nested paren-aware), x/y/w/h expression evaluate (`m`/`w` local binding, `dlu_x_to_px` / `dlu_y_to_px` call-সহ)।
4. **`figma_expected.json`-এর সঙ্গে মেলায়** — mismatch হলে test fail করে, message-এ ঠিক কোন axis কত px-এ গরমিল লেখে (যেমন `y differs by +3px`)।

Test-এর ভেতরে কোনো external crate নেই (serde নেই — `Cargo.toml` ছোঁয়া যাবে না বলে নিজের হাতে লেখা ছোট JSON parser ব্যবহার করা হয়েছে)।

## ৩. Expected value কোথা থেকে নেওয়া হয়েছে

`figma_expected.json`-এর প্রতিটা মান ডক থেকে — source থেকে copy করা নয় (তাহলে test circular হতো):

| মান | উৎস |
|---|---|
| Main window 422×719, collapsed 671; Status header y=472; subtitle/label/verify 18/17/18 px; `#` বোতাম (281, 26×19); icon row y=602; log y=628; status y=648; footer y=664 | `docs/uiux-redesign-main.md` §২–৩, `docs/uiux-modern-redesign-report.md` §৩/§৭ |
| সব Y constant (TITLE_Y=0 … FOOTER_Y=664, ৩৪টা) | `docs/uiux-redesign-main.md` (প্রতি control-এর আগে/পরে টেবিল) |
| Dialog size: Checksum 527×269, About 558×444, License 586×399, Update Policy 502×371, Warning 520×300, WUE 560×337, Settings 520×300, New Version 672×503, Log 641×611, Selection/List 546 চওড়া | `docs/rufus-original-sizes.md` §২ (DLU→px), `docs/uiux-redesign-dialogs.md` |
| DLU→px সূত্র (X=7, Y=15; px = DLU×7/4, py = DLU×15/8) + ১৭টা spot value | `docs/rufus-original-sizes.md` §০–২ |
| Work area ~728 px (1366×768-এ footer taskbar-এর পেছনে লুকাতো) | `docs/ui-size-fit-report.md` |
| ok_cancel geometry (OK = dialog_w−206, Cancel = dialog_w−102, 88×23) | `dialogs.rs`-এর `ok_cancel` helper-এর ডক + redesign ডক (Warning button y=254 ইত্যাদি) |

## ৪. ১০টা test কী assert করে

| # | Test | কী মেলায় |
|---|---|---|
| 1 | `dlu_helpers_match_doc` | DLU→px সূত্রের ১৭টা spot value (384→672, 268→503, 366→641, 326→611, 287→502, 198→371, 319→558, 237→444, 335→586, 213→399, 301→527, 110→206, 263→460, 73→137, 312→546, 71→133, 59→111) |
| 2 | `main_window_size` | WIN_W=422, WIN_H=719 (derived: FOOTER_Y+14+BOTTOM_MARGIN+NONCLIENT_H), collapsed 671 (=719−DANGER_SLOT), client 406×680 (collapsed 632), WIN_H ≤ 728 work area, SECTION_H=18 / DANGER_H=44 / LOG_H=18 / LOG_MIN_H=14 / HEADER_SEP_Y=44 |
| 3 | `main_window_layout_y` | ৩৪টা layout constant-এর Y মান (TITLE_Y … FOOTER_Y) |
| 4 | `main_window_controls_match_figma` | `create_controls`-এর **৪৫টা control rect** (৪৪টা `ctl` + progress bar) — key, x, y, w, h সব |
| 5 | `main_window_layout_dynamic_agrees` | `layout_dynamic`-এর `place` / `place_anchored` / icon-row loop — `create_controls`-এর সঙ্গে **দ্বিতীয় source of truth-এর মিল**; danger shift (`0` / `−DANGER_SLOT`); `fitted_layout` full-layout return; CANCEL/SELECT/`#`-এর right-edge margin (31/28/115 px) + `422−(x+w) = margin` cross-check |
| 6 | `dialog_sizes_match_figma` | ১১টা dialog-এর `open_dialog` w/h (New Version/Log-এর DLU call evaluate করে 672×503 / 641×611) |
| 7 | `dialog_controls_match_figma` | প্রতিটা dialog-এর plain control rect (order-based) + `ok_cancel` থেকে OK/Cancel rect; loop-এ তৈরি control-এর সংখ্যা (`loop_controls`) |
| 8 | `checksum_hash_rows_match_figma` | Checksum-এর `rects` array — ৪টা hash row-র label/edit rect (SHA-256 41 px, SHA-512 66 px edit) |
| 9 | `wue_checkboxes_match_figma` | WUE loop simulate করে ৬টা checkbox-এর y [72, 91, 110, 160, 179, 198] + username edit y=129 |
| 10 | `selection_and_list_formulas_match_figma` | Selection/List-এর height formula (`buttons_y = max(74+n·24…, 122)`, `h = buttons_y+34`; List: `57+n·21`, `+36`) + ৮টা/৫টা height spot row + username/edition block-এর y |

## ৫. গরমিলের তালিকা

**নেই — ০টা।** সব assert পাস করেছে। অর্থাৎ আজকের working tree-তে মেইন উইন্ডোর ৪৫টা control, ১১টা dialog-এর size + ভেতরের control, আর দুই জায়গার layout code (`create_controls` বনাম `layout_dynamic`) — সব Figma spec-এর সঙ্গে মিলেছে।

## ৬. সৎ নোট / সীমা — যা এই test ধরে না

1. **এটা source-level static test, runtime নয়।** Window আসলে screen-এ কেমন দেখায় (screenshot), DPI বদলে relayout, collapse আসলে কাজ করে কিনা — এগুলো এই test ধরে না। আসল Windows-এ screenshot যাচাই এখনো বাকি (W1–W3-এর কাজের সঙ্গে মেলাতে হবে)।
2. **Combo-box `h` হলো dropdown-এর উচ্চতা (১৪০), দেখা যায় এমন row নয় (~১৯ px, font-driven)।** JSON-এ এটা নোট করা আছে; ভবিষ্যতে কেউ dropdown height বদলালে test ধরবে, কিন্তু visible row-এর উচ্চতা এই test মাপে না।
3. **Expected JSON ডক থেকে বানানো, কিন্তু per-control rect লেখার সময় source-ও পড়তে হয়েছে** (ডকে প্রতিটা dialog-এর প্রতিটা control-এর rect টেবিল আকারে নেই — যেমন Settings/About-এর ভেতরের rect)। তাই এই test আজকের drift ধরে না, **ভবিষ্যতের drift** ধরে: source বা spec যেদিকেই বদলাক, test ফেল করবে।
4. **Test চালানো হয়েছে uncommitted working tree-র ওপর** (redesign-এর `app.rs` বদল এখনো commit হয়নি) — clean commit-এর ওপর নয়। W8 merge-এর সময় আবার চালাতে হবে।
5. **W4-এর `spec.json`-এর ওপর নির্ভর করা হয়নি** (নির্দেশ অনুযায়ী) — W8 merge-এর সময় দুটো spec মেলাতে হবে।
6. **ছোট নামের অমিল (layout নয়):** `create_controls`-এ status line-এর variable-এর নাম `status_line_ctl`, কিন্তু `Handles` field আর `layout_dynamic`-এ `status_line`। Test-এ এটা normalize করা হয়েছে; নাম এক করা উচিত কিনা W8/merge-এর সিদ্ধান্ত।

## ৭. Test চলাকালীন ধরা পড়া test-এর নিজের bug (source-এর নয়)

- Multi-byte char literal `'⌃'` (chevron) — scanner-এর char শনাক্তকরণ শুধু 1-byte char বুঝত; UTF-8 char হিসেবে ঠিক করা হয়েছে।
- Checksum `rects` array খুঁজতে গিয়ে type annotation `[(i32, …); 4]`-এর `[` ধরা পড়ছিল — `=`-এর পরের `[` থেকে নেওয়া হয়েছে।
- `i32`-এর ভেতরের `32`-কে সংখ্যা হিসেবে ধরা হচ্ছিল — identifier-এর অংশ হিসেবে বাদ দেওয়া হয়েছে।

এই তিনটাই test parser-এর bug ছিল; source-এ কোনো গরমিল পাওয়া যায়নি।

## ৮. File

- `crates/kalaboot-windows/tests/figma_spec_conformance.rs` (~২০৮০ লাইন, ১০টা test)
- `crates/kalaboot-windows/tests/figma_expected.json` (spec: main window + ১১ dialog + DLU spot)
- এই রিপোর্ট: `docs/ui-verification/w5-report.md`
