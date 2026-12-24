# Agent 03 — UX Research — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** ব্যবহারকারী গবেষণা, persona, ৩-ক্লিক flow, নতুন ব্যবহারকারীর test-এর প্রস্তুতি।

## যাচাই

- **৩-ক্লিক flow (PRD §৪):** Auto Mode — SELECT → START → CLOSE; ISO বাছলেই Partition scheme, Target system, File system নিজে থেকে ঠিক হয়। Flow ডকে আছে; কোডে Auto Mode-এর যুক্তি `iso.rs` (`analyse_iso`) + `iso_mode.rs` + `format/mod.rs`-এ আছে।
- **ভুল-ডিস্ক flow (FR-03):** system disk তালিকায় আসবে না; বাছার চেষ্টা করলে লাল danger panel + START disabled। কোডে একটাই safety gate — `disk::is_safe_target`, যা `write_dd` ও `write_iso_mode` দুটোতেই বাধ্যতামূলক (lib.rs-এর doc-এ লেখা)।
- **ISO verify flow (FR-07):** SHA-256 PASS না হলে START disabled — কোডে `hash.rs` (`sha256_file`, `checksums_file` — ৪টি hash এক pass-এ) আছে; GUI-তে START disabled-এর wiring production-ready-report-এ "ধাপ ১-এ ঠিক হয়েছে" বলে লেখা।
- **Figma ৮ screen:** `~/workspace/ts-spaces/kalaboot-figma-ui/index.html` আছে (Step 1–8) — main, Ubuntu, download dialog, WUE dialog, checksum dialog, settings, wrong-disk warning, ISO verify।
- **UI audit KB-UI-01–23:** `docs/ui-ux-audit-report-2026-12-24.md`-এ আছে; Phase 20–29 spec-এ অমিলগুলো নথিভুক্ত (§১২)।

## ফাঁক / বাকি

- **নতুন ব্যবহারকারীর test (M1, Phase 67) হয়নি** — ৫ জন নতুন ব্যবহারকারী দিয়ে ৩-ক্লিক মাপা বাকি; এটা Phase 67-এর কাজ, এখন নয়।
- **KB-UI-07 আংশিক খোলা:** 390 px-এ লম্বা ISO নামের ellipsis দৃশ্যমান যাচাই বাকি।
- **বাংলা UI-র ব্যবহারকারী test হয়নি** — Phase 69 i18n-এর পর।
