# Agent 12 — Prototype / UI-UX — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** Figma UI ৮ screen, clickable prototype, UI audit KB-UI-01–23।

## যাচাই

- **Figma space আছে:** `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` — ৮টি screen (Step 1–8): main, Ubuntu, download dialog, WUE dialog, checksum dialog, settings, wrong-disk warning, ISO verify।
- **অনুমোদিত ছবি ৩টি:** `docs/ui/kalaboot-final-ui-approved.webp` (final main screen, 86% progress), `kalaboot-dark-mode.webp` (READY), `kalaboot-white-mode.webp` (READY) — সবগুলো আছে।
- **UI approval:** ব্যবহারকারীর কাছ থেকে পাওয়া গেছে (2026-12-24) — G29 পাস।
- **UI audit KB-UI-01–23:** `docs/ui-ux-audit-report-2026-12-24.md` (৪৫৭ লাইন) ও `docs/ui-ux-audit-report.md`-এ আছে; Phase 20–29 spec §১২-এ কোন issue খোলা, কোনটি Figma-তে ঠিক হয়েছে, তা নথিভুক্ত।
- **ঠিক হওয়া উল্লেখযোগ্য issue:** KB-UI-01 (Show advanced drive properties একবারই), KB-UI-02 (Hide advanced format options সঠিক জায়গায়), KB-UI-09 (SELECT split-button ▼), KB-UI-16 (প্রগ্রেস বারের রেখা সীমানার বাইরে নয়), KB-UI-17 (Volume label ফিল্ডে ▼ তির নেই), KB-UI-19 (দুই থিমে START/CANCEL একই ক্রম)।
- **Native GUI shell কোডে আছে:** `crates/kalaboot-windows/src/app.rs`, `dialogs.rs`, `dialogs_ext.rs`, `state.rs`, `subclass.rs`, `taskbar.rs` — কিন্তু Windows-এ আসল GUI চালানো হয়নি (Linux VM)।

## ফাঁক / বাকি

- **KB-UI-07 আংশিক খোলা** (390 px-এ ellipsis যাচাই বাকি)।
- **KB-UI-13:** White ছবির ফুটারে ভুল "WCAG 2.2 AA" দাবি ছিল (START 3.97:1 ফেল থাকা সত্ত্বেও) — বিল্ডে ফুটারের দাবি শুধু তখনই লেখা যাবে যখন সব জোড়া পাস করে।
- **Prototype-এর ক্লিক flow বনাম আসল GUI:** Figma prototype-এর flow আর `kalaboot-windows` কোডের flow মিলিয়ে যাচাই হয়নি — Phase 50–57-এ করতে হবে।
