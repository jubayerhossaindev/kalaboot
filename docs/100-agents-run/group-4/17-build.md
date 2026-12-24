# Agent 17 — Build — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** Workspace গঠন, build, fmt/clippy/test — কোড বদল না করে শুধু যাচাই।

## যাচাই (নিজে চালিয়ে)

- **Workspace গঠন:** `Cargo.toml` (workspace, resolver 2) — members: `crates/kalaboot-core`, `crates/kalaboot-cli`, `crates/kalaboot-windows`। workspace package: version `0.1.0`, edition 2021, license `GPL-3.0-only`। release profile: LTO on, codegen-units 1।
- **`cargo test --workspace`: ৪২৮ পাস, ০ ফেল** (core lib ৩২৩, core_api ৩, crash_safety ৪, filesystem ৫, fixtures ৬, partition ৫, CLI ৫, windows ৭৭, doc-test ০)।
- **মোট কোড:** `crates/`-এ ~৭০,১৭৪ লাইন (core + windows + CLI, test-সহ)।
- **Binary আকার (Linux, production-ready-report):** GUI `kalaboot` ৩৬০ KB, CLI `kalaboot-cli` ৮৮৪ KB — <১০ MB লক্ষ্যের অনেক নিচে। Windows .exe মাপা হয়নি।
- **`kalaboot-windows`-এর build ফাইল:** `build.rs`, `kalaboot.manifest`, `kalaboot.rc` — Windows manifest + resource আছে।

## ফাঁক / বাকি

- **CI untested:** GitHub Actions workflow লেখা ও YAML যাচাই করা, কিন্তু GitHub-এ চলেনি — repo এখনো GitHub-এ নেই, এমনকি local git repo-ও নয় (production-ready-report)।
- **Windows build মাপা হয়নি:** এই VM Linux; Windows `.exe`-র আকার, signing, SmartScreen — সব বাকি (Phase 38, 72)।
- **`cargo audit` চালানো যায়নি:** `cargo-audit` ইনস্টল নেই (production-ready-report) — supply chain যাচাই আংশিক।
- **Clippy warning:** audit-এ 152 warning (dead_code বেশি) — `cargo clippy -- -D warnings` পাসের দাবি (production-ready-report) আর audit-এর 152 warning-এর মধ্যে অমিল আছে — কোনটা কোন flag-এ চালানো হয়েছে, তা পরের run-এ মেলাতে হবে।
- **Workspace version বনাম UI version:** Cargo version `0.1.0`, UI-তে `v1.0.0` — দুটোর মিল যাচাই বাকি (Agent 11)।
