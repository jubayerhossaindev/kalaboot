# Agent 11 — Design System — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** Design token, layout, spacing — Phase 20–29 spec ও `docs/ui/design-tokens.md`-এর সঙ্গে মিল।

## যাচাই

- **একটিমাত্র token উৎস:** `docs/ui/design-tokens.md` — `--kb-green #0B6E2F`, `--kb-danger #C81E1E`, `--kb-warning #FFC400`, `--kb-info #005FCC`।
- **Layout সংখ্যা (Figma সোর্স থেকে):** frame 700 px, window padding 38 px, section gap 34 px, field height 54 px, START height 60 px, progress height 46 px, progress radius 3 px (আয়তাকার, full-round নয়), base font 17 px / heading 30 px — Phase 20–29 spec §২-এ নথিভুক্ত।
- **কোডে token-এর প্রতিফলন:** `crates/kalaboot-windows/src/theme.rs` (২৪২ লাইন) — field border 3:1 যাচাইয়ের test আছে (`field_borders_meet_3_to_1`, test-এ পাস); `darkmode_ext.rs`, `dwm.rs` — dark title bar, accent।
- **Version একটিমাত্র উৎস থেকে:** `v1.0.0` — Cargo workspace version `0.1.0` লেখা আছে, কিন্তু UI-তে `v1.0.0` দেখানোর কথা (KB-UI-14) — workspace version (0.1.0) ও UI version (v1.0.0)-এর মধ্যে অমিল আছে কি না, Phase 50–59-এ যাচাই করতে হবে। UI-তে দেখানো version কোডের `Cargo.toml`-এর version থেকে আসে কি না, তা এখনো নিশ্চিত নয়।
- **লেবেলের বানান:** `UEFI (non-CSM)`, `4096 bytes (Default)`, লেবেলে কোলন নেই — spec-এ নথিভুক্ত; কোডে `locales.rs` (৩৮ locale, ১৫,৯৭৬ key/value) string table থেকে আসে।

## ফাঁক / বাকি

- **অনুমোদিত ছবিতে নিষিদ্ধ সবুজ আছে** (final প্রগ্রেস `#00BD23`, START `#239654` ইত্যাদি) — টোকেনই চূড়ান্ত, ছবির পিক্সেল-স্যাম্পল নয় (Phase 20–29 spec §১২)। বিল্ডে `#0B6E2F`-ই ব্যবহার করতে হবে (Agent 13)।
- **Typography:** নেটিভ ফন্ট এখনো চূড়ান্ত নয় (UNVERIFIED); line height / letter spacing সংখ্যায় নথিভুক্ত নেই (NOT TESTED)।
- **KB-UI-07 আংশিক খোলা:** 390 px-এ লম্বা ISO নামের ellipsis দৃশ্যমান যাচাই বাকি।
