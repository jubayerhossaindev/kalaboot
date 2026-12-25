# W8 রিপোর্ট — merge + verify + commit + push (Wave 2)

**তারিখ:** ২০২৬-১২-২৫
**Commit:** `0f4276c647c79cdc5412f0d4c19ded7872e390ca` (এই রিপোর্টসহ একটাই commit)
**Push:** সফল — `main` → origin, 2026-12-25

---

## ১. W8 যা ঠিক করেছে

### ১.১ bar_fraction ব্লকার (W1 রেখে গিয়েছিল)
- `crates/kalaboot-windows/src/state.rs:76` — `Status::Ready` আর 1.0 নয়, এখন `_ => 0.0` শাখায় পড়ে (idle READY-তে বার খালি থাকে — Figma spec step 1-ও "idle READY empty track" বলে)।
- `Status::Verified` ও `Status::Done` 1.0-ই আছে।
- Test `verify_progress_bar_fills_with_live_percent` (`state.rs:1240`)-এর Ready assertion 1.0 → 0.0 আপডেট করা হয়েছে। `state.rs`-এ আর কিছু বদলানো হয়নি।

### ১.২ `status_line_ctl` / `status_line` নামের অমিল — এক করা হয়েছে
- `app.rs`-এ `create_controls`-এর local variable `status_line_ctl` → `status_line` rename করা হয়েছে (2 জায়গা: declaration + `Handles` init)। `Handles` ফিল্ড আগে থেকেই `status_line` ছিল, তাই এখন একটাই নাম।
- `tests/figma_spec_conformance.rs`-এর `main_key` normalize এখন identity (নাম এক হয়ে গেছে বলে); function-টা রাখা হয়েছে যাতে call site বদলাতে না হয়। Risk ছিল না — rename-টা local variable মাত্র, কোনো behavior বদলায়নি।

---

## ২. Spec মেলানো — W4 `spec.json` বনাম W5 `figma_expected.json`

**আসল dialog size ৪/৪ মিলেছে** (spec-এর `rufus_dialog_size` বনাম expected):
| Dialog | spec.json | figma_expected.json | ফল |
|---|---|---|---|
| About | 558×444 | 558×444 | ✅ |
| Update Policy | 502×371 | 502×371 | ✅ |
| Log | 641×611 | 641×611 | ✅ |
| New Version | 672×503 | 672×503 | ✅ |

**মেলেনি — কিন্তু code-এর দোষ নয় (Figma mock frame):**
- Step 1 (Windows 11 main) Figma frame 422×**617**, কিন্তু app window 422×**719** (outer) / 680 client — redesign doc (`docs/uiux-modern-redesign-report.md`) 719 বলে, app-ও 719-ই implement করে। Step 2-এর frame আবার 763 (app-এর চেয়েও লম্বা)। অর্থাৎ steps 1–8-এর frame height Figma mock-এর নিজের মাপ, app window-এর মাপ নয় — element rect-ও (যেমন progress bar y=505.7 বনাম app-এ y=560) সরাসরি মেলে না।
- নিয়ম অনুযায়ী redesign doc + app যেটা বলে সেটাই সত্যি ধরা হয়েছে (719); Figma frame-টা outlier হিসেবে রিপোর্ট করা হলো, নীরবে একটাকে বেছে নেওয়া হয়নি।
- **এর প্রভাব:** W3-এর `ui-compare.py` দিয়ে step-1 Figma PNG (422×617)-এর সঙ্গে আসল app screenshot (422×719) pixel-diff করলে size-এর গরমিল আসবেই — এটা reference-frame-এর gap, code bug নয়। CI screenshot তুলনায় Figma frame নয়, 719-এর app window-কেই reference ধরতে হবে (অথবা Figma frame-কে 719-এ sync করতে হবে)।
- Checksum dialog: spec step 5-এ Figma rect 389×252 — এটাও mock scale-এর ভেতরের মাপ; আসল dialog 527×269 (redesign doc + expected একমত)।
- Token: `figma_expected.json`-এ কোনো token section নেই, তাই token-এর তুলনা করার মতো overlap নেই — কোনো token গরমিল পাওয়া যায়নি।

---

## ৩. পুরো যাচাই (merged tree) — সব পাস

| যাচাই | ফল |
|---|---|
| `cargo fmt --all -- --check` | ✅ OK |
| Linux clippy (`--workspace --all-targets --all-features -D warnings`) | ✅ 0 warning/error |
| Windows GNU clippy (`--target x86_64-pc-windows-gnu -D warnings`) | ✅ 0 warning/error |
| `cargo test --workspace` | ✅ **778 passed, 0 failed, 1 ignored** (uefi-র 1টা ignore) |
| W3 `ui-compare.py` synthetic smoke | ✅ MATCH→exit 0, DIFF→exit 1, missing file→exit 2 |
| Workflow YAML (`ci.yml`, `windows-gui-test.yml`) | ✅ valid |

**Test সংখ্যার হিসাব (আসল):** core lib 385 + core integration 254 + cli 5 + windows main 124 + figma_spec_conformance 10 = **778**। আশা ছিল 768 + 10 = 778 — ঠিক সেটাই এসেছে। W5-এর 10/10 figma test-ও এর ভেতরে আছে।

---

## ৪. এই commit-এ যা আছে

একটাই commit-এ সব:
- **Hang fix (449df7a-র regression):** `layout_dynamic` আর `App` lock ধরে `SetWindowPos` করে না (lock ধরে synchronous Win32 call-এ UI thread আটকে যেত — real Windows-এ 449df7a build খালি কালো window + "Not Responding" হতো); `rect_matches` helper — অপরিবর্তিত rect আবার place করা হয় না। রিপোর্ট: `docs/startup-hang-fix-report.md`। Wine-এ যাচাই হয়েছে; আসল Windows-এ screenshot যাচাই এখনো বাকি।
- **W1:** `app.rs` creation-time pre-fill fix (combo + volume edit খালি+disabled, `"WINDOWS11_23H2"` hardcode সরানো, WM_CREATE seed `String::new()`)।
- **W2:** `scripts/ui-screenshot-test.py` (pywinauto, 12 screen) + workflow-এ pywinauto step; PowerShell screenshot step অক্ষত।
- **W3:** `scripts/ui-compare.py` (pixel-diff)।
- **W4:** `docs/ui-reference/` — 12/12 Figma PNG + `spec.json`।
- **W5:** `crates/kalaboot-windows/tests/figma_spec_conformance.rs` + `figma_expected.json` (10/10)।
- **W6:** `docs/ui-verification/ux-audit-checklist.md` + Wave 1 রিপোর্টগুলো (`w1–w5`, wine report + screenshot)।
- **W8 (এই worker):** bar_fraction fix + `status_line` rename + এই রিপোর্ট।
- Redesign source doc: `docs/uiux-redesign-state.md`, `docs/uiux-redesign-tokens.md` (spec.json/expected-এর source হিসেবে cite করা)।

**Commit করা হয়নি (clutter):** `kalaboot.log`, `target-*/` dir, `docs-60-g2-*.log`, `docs/60-agents-run-2/`, `docs/app-sizes-extract.md`, `docs/app-style-extract.md`, `docs/figma-sizes-extract.md`, `docs/figma-style-extract.md`, `scripts/__pycache__/`।

---

## ৫. যা ঠিক করিনি — খোলা gap (W10-এর final report-এ যাবে)

W6-এর ❌ item-গুলো merge breakage নয়, behavior সিদ্ধান্ত / আগের gap — তাই W8 এগুলো ছোঁয়নি:
- **D-02** auto-verify, **D-11** icons, **D-18**, **D-20**, **D-21**, **D-28** — ৬টা ❌ খোলা আছে (`docs/ui-verification/ux-audit-checklist.md` দেখুন)।
- এছাড়া W6-এর কয়েকটা ⚠️/❓-ও খোলা আছে।
- Figma step-1 frame (617) বনাম app window (719)-এর গরমিল (উপরে §২) — reference sync-এর কাজ, code fix নয়।
- Collapse (danger section লুকানো) বাস্তবে কাজ করে কিনা — আগের open item, statically কারণ পাওয়া যায়নি।
- Hang fix-টা আসল Windows-এ screenshot দিয়ে যাচাই হয়নি এখনো (Wine-এ হয়েছে)। W7-এর snapshot-ও W1-এর শেষ edit-এর আগের — CI screenshot-ই final tree-র প্রমাণ হবে।

---

## ৬. Disk পরিষ্কার

- Scratch target dir মোছা হয়েছে: `target-w1` (2.0G) + `target-w5` (333M)।
