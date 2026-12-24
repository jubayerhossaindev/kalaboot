# Agent 06 — Budget — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** Phase 4-এর বাজেট ০-এর অগ্রগতি যাচাই — কোনো paid খরচ হয়েছে কি না।

## যাচাই

- **মোট নগদ খরচ: ০ টাকা — বহাল।** এই run-এ কোনো কিছু কেনা হয়নি, কোনো paid tool/service ব্যবহার করা হয়নি, কোনো checkout করা হয়নি।
- **Free বিকল্পগুলো ব্যবহার হচ্ছে:** Rust toolchain (free), VS Code + rust-analyzer (free), GitHub public repo (free — তবে repo এখনো GitHub-এ নেই, local মাত্র), GitHub Actions/CI (workflow লেখা, কিন্তু GitHub-এ চলেনি — untested), Velopack/SBOM (SBOM তৈরি, CycloneDX, ৮২ প্যাকেজ)।
- **Signing:** paid cert কেনা হয়নি (সবচেয়ে সস্তা OV $129/বছর থেকে DigiCert EV $1,272/বছর — সবই বাজেটের বাইরে)। পরিকল্পনা অনুযায়ী self-sign + GitHub Artifact Attestations (free) — Phase 72-এ, ব্যবহারকারীর অনুমোদন সাপেক্ষে।
- **Domain/hosting:** কিছু কেনা হয়নি; GitHub Pages-এর free ঠিকানা ব্যবহারের পরিকল্পনা বহাল।
- **Apple Developer ($99/বছর):** কেনা হয়নি; macOS-এ unsigned .app-এর পরিকল্পনা বহাল (Phase 86)।
- **Phase 7-এর দাম যাচাই (2026-12-24):** PowerISO $39.95, WinToUSB Pro $29.95, AOMEI Pro $49.95/বছর — এগুলো প্রতিযোগীদের দাম, KalaBoot-এর খরচ নয়। KalaBoot free forever বহাল।

## ফাঁক / বাকি

- **SignPath free-র দাবি যাচাই হয়নি** — Phase 72-এ যোগ্যতা যাচাই করে তবেই বিবেচনা; এখন কোনো প্রতিশ্রুতি নয়।
- **AOMEI lifetime দামে উৎসভেদ** ($59.95 বনাম $69.95) — ব্যবহারের আগে যাচাই করতে হবে (Phase 7-এর নোট)।
- **GitHub repo এখনো নেই** — public repo না থাকলে GitHub Actions/Pages/Releases-এর free সুবিধা এখনো ব্যবহার হচ্ছে না; এটা বাজেটের সমস্যা নয়, কিন্তু release path-এর ফাঁক।
