# Agent 01 — Penetration Test (পুনঃযাচাই)

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

Group 3-এর ৮টি আক্রমণের পথ আবার যাচাই করা হয়েছে, আর এই রানে ঠিক করা
ফাঁকগুলো আক্রমণকারীর চোখে পুনঃপরীক্ষা করা হয়েছে।

## এই রানে বন্ধ হওয়া পথ

| # | আক্রমণের পথ | অবস্থা |
|---|---|---|
| 1 | ZIP bomb — ক্ষতিকর ZIP-এ GB-আকারের entry | **বন্ধ।** `zip.rs`: per-entry 64 MiB cap (`MAX_ZIP_ENTRY_BYTES`) + মোট 512 MiB cap + `take()` দিয়ে decode-ও bounded। Regression টেস্ট `zip_bomb_regression` (0.66 s)। |
| 2 | WIM header lie — `uncompressed_size` দিয়ে বিশাল allocation | **বন্ধ।** `wim.rs::chunk_layout`: chunk সংখ্যা `size_in_wim`-এ বাঁধা; chunk table-ও resource-এর ভেতরে বাঁধা; `read_resource_data`-র প্রথম allocation 64 MiB cap। টেস্ট `chunk_layout_rejects_header_claimed_chunk_count`। |
| 3 | WIM apply-তে পুরো blob RAM-এ রাখা (multi-GiB ফাইল → OOM) | **বন্ধ।** `write_stream_to` এখন incremental `Sha1` দিয়ে chunk-by-chunk hash করে; পুরো blob আর জমা হয় না। (Solid blob এখনো পুরোটা পড়ে — শেয়ার্ড resource বলে অনিবার্য।) |
| 4 | DBX-এ দ্বিতীয় signature list-এর revoked hash মিস | **বন্ধ।** `parse_dbx` সব list পড়ে; malformed trailing list আগের hash মুছতে পারে না (fail-closed)। টেস্ট ২টি নতুন। |
| 5 | Dialog null-pointer dereference (UB) | **বন্ধ।** `dialogs.rs`: `dialog_data_mut` helper + ৯টি site-এ early-return; `run_modal` এখন `Option<Box<DialogData>>`, পয়েন্টার উইন্ডো জীবিত থাকতেই ধরা হয়। |

## এখনো খোলা পথ (P0/P1)

1. **দ্বৈত write (P1):** `on_start_clicked` (`app.rs:539`) `start_enabled()` চেক করে, কিন্তু
   চেক আর state-flip-এর মাঝে lock ছাড়া হয় — দ্রুত দুবার START চাপলে দুটি
   write thread একই disk-এ লিখতে পারে। `JoinHandle` কোথাও রাখা হয় না
   (`app.rs:512, 521, 879`, `dialogs_ext.rs:1222, 1328, 1723`)। প্রতিকার:
   `state.rs`-এ একটিমাত্র `OperationGuard` (JoinHandle + cancel token) — এই
   গ্রুপের স্কোপের বাইরে (`app.rs`/`state.rs` ছোঁয়া যায়নি), দেখুন
   `17-threading-concurrency.md`।
2. **Symlink absolute target (P1):** WIM apply-তে symlink target যাচাই হয় না —
   crafted WIM-এর symlink `/etc/...` বা `C:\...`-তে নির্দেশ করতে পারে। DISM-ও
   একই আচরণ করে, তাই v1.0-এ নথিভুক্ত সীমা হিসেবে রাখা হলো; v1.1-এ
   dest-এর বাইরের absolute target সতর্কবার্তা/বাতিল বিবেচনা করতে হবে।
3. **Disk TOCTOU (P1):** disk বাছাই আর লেখা শুরুর মাঝে USB খুলে অন্য disk
   লাগালে index পুনঃব্যবহার হতে পারে — `is_safe_target` শুধু শুরুর মুহূর্তে
   যাচাই করে। লেখার ঠিক আগে re-validate করা বাকি।
4. **ভুল disk-এ লেখা (CRITICAL, আংশিক):** WARNING dialog + `is_safe_target`
   আছে; কিন্তু dialog-এর disk তথ্য (serial/size) ব্যবহারকারী না পড়লে
   সুরক্ষা শুধু dialog-এর উপর নির্ভরশীল। v1.0-এর আগে VM-এ end-to-end
   যাচাই বাকি।
5. **ক্ষতিকর ISO / hash bypass:** SHA-256 যাচাই আছে (`hash.rs`); তবে ISO
   download-এর resume/hash-enforcement কোড এখনো লেখা হয়নি (design পর্যায়ে)।

## যাচাই পদ্ধতি

- কোড পড়া + `cargo test -p kalaboot-core --lib` (৩৪১ পাস)।
- কোনো live আক্রমণ চালানো হয়নি, কোনো real disk লেখা হয়নি।
