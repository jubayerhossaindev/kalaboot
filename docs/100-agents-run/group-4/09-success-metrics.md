# Agent 09 — Success Metrics — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** Phase 8-এর ১৮টি metric-এর লক্ষ্য ও মাপার প্রস্তুতি যাচাই।

## যাচাই

- **১৮টি metric-এর লক্ষ্য লিখিতভাবে ঠিক আছে** (Phase 8): মূল ৭টি (M1–M7) + সহায়ক ১১টি (S1–S11)।
- **মাপা ফল এখনো নেই — এটাই সঠিক অবস্থা:** G8 pass-এর শর্ত ছিল "লক্ষ্য, মাপার পদ্ধতি ও owner ঠিক হওয়া", মাপা ফল নয়। কোড এখনো Windows-এ চলেনি, real-disk write হয়নি — তাই M2/M3/M7 মাপা সম্ভব নয়।
- **যা আংশিকভাবে মাপা গেছে (এই run-এ):**
  - **M2 (<১০ MB):** Linux release binary — GUI ৩৬০ KB, CLI ৮৮৪ KB (production-ready-report) — লক্ষ্যের অনেক নিচে। কিন্তু **Windows .exe মাপা হয়নি** — Windows build-এ আকার বাড়তে পারে (windows crate, manifest, resource)।
  - **M4 (verify ১০০%):** `verify_after_write` কোডে আছে ও test-এ পাস; কিন্তু আসল disk-এ verify হয়নি (G46 বাকি)।
  - **M5 (ভুল-ডিস্ক ০):** কোডে prevention আছে (`is_safe_target`); VM test বাকি।
  - **M6 (WCAG 2.2):** token-স্তরে পাস (Agent 14) — GUI-তে বাস্তব যাচাই বাকি (Phase 68)।
- **Benchmark-এর ভিত্তি হালনাগাদ:** Rufus 4.16 (১.৯ MB, ~৯৯ MB) ও Etcher 2.1.12 (২৬১ MB installer, ৯৮৬ MB install) — 2026-12-24-এ যাচাই করা, সঠিক (Agent 07)।

## ফাঁক / বাকি

- **S7 (NTFS + UEFI:NTFS)** Phase 31 spike-এর সিদ্ধান্তের ওপর নির্ভরশীল — FR-13-এর ফাঁক (data partition format হয় না, bootloader blob নেই) এই metric-কে ঝুঁকিতে ফেলেছে।
- **M1 (৩-ক্লিক), S2 (startup <২ সেকেন্ড), S1 (গতি):** Phase 67-এ মাপা হবে — এখনো কিছু মাপা হয়নি।
- **M7 (VM boot ১০০%):** Phase 65 E2E test বাকি — QEMU+OVMF-এ GPT/UEFI ও MBR/BIOS।
- **কোনো metric-এর লক্ষ্য বদলানোর প্রয়োজন দেখা যায়নি।**
