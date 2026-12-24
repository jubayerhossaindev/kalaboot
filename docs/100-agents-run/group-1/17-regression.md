# Agent 17 — Regression (রিগ্রেশন পরীক্ষা)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · আসলেই চালানো হয়েছে (এই VM, Linux)

## ১. এই run-এর পরীক্ষার ফলাফল

```text
cargo test -p kalaboot-core --lib
331 passed; 0 failed (চূড়ান্ত full run)

cargo test -p kalaboot-core --test crash_safety --test partition --test filesystem
22 passed; 0 failed (crash_safety 7, partition 8, filesystem 7)

cargo check -p kalaboot-core
পাস (প্রতিটা code edit-এর পর চালানো হয়েছে)
```

## ২. আগের snapshot-এর সঙ্গে তুলনা

| সময় | ফলাফল |
|---|---|
| ৬০-agent run-এর মাঝখানে (`cargo test --workspace`) | ২৯৭ passed, ০ failed — কিন্তু পরে গাছ ভেঙে গিয়েছিল (`pki.rs`, `net.rs`, `locfile.rs` compile error) |
| ৬০-agent run-এর শেষে | `cargo test --workspace` কম্পাইল হয়নি; `kalaboot-core --lib` কম্পাইল হয়নি |
| **এই run-এ (core --lib)** | **৩৩১ passed, ০ failed** — গাছ আবার স্থিতিশীল (core lib-এর জন্য) |

**সংখ্যার অমিল (সৎ নোট):** একই সেশনে `cargo test -p kalaboot-core --lib` একবার ৩২৭ passed, আরেকবার ৩৩১ passed দেখিয়েছে; `--list` বলে ৩৪০টি টেস্ট এন্ট্রি আছে। দুবারই ০ failed — কিন্তু গোনা সংখ্যা কেন বদলায়, আর ৯টি এন্ট্রি run-এর ফলে কোথায় যায়, তা এই run-এ নিশ্চিত করা হয়নি। পরের regression রাউন্ডে খতিয়ে দেখতে হবে (সম্ভাব্য কারণ: সময়/থ্রেড-নির্ভর টেস্ট, বা `--list`-এর গণনায় ভিন্নতা)। এই অমিলের কারণে ৩৩১-কে "চূড়ান্ত" বলে দাবি করা হলেও, সংখ্যাটিকে আনুমানিক হিসেবে ধরতে হবে।

**সতর্কতা:** ৩২৭ শুধু `kalaboot-core --lib` — পুরো workspace (`cargo test --workspace`) এই run-এ চালানো হয়নি, তাই অন্য crate-এর অবস্থা (বিশেষ করে `kalaboot-windows` test-এর ৪টি error) এখনো অজানা। এই সংখ্যাকে workspace-এর সংখ্যা বলে চালানো যাবে না।

## ৩. এই run-এ যোগ হওয়া regression pin

- cregex ফাজ কর্পাস (৩১টি প্যাটার্ন) — ভবিষ্যতে parser বদলালে panic ধরা পড়বে।
- GPT GUID deterministic — ভবিষ্যতে GUID নীতি বদলালে টেস্ট ফেল করবে।
- exFAT backend routing (Native) + ৪ GiB নিয়ম — ভবিষ্যতে ফরম্যাট পথ বদলালে টেস্ট ফেল করবে।
- Speed test progress monotonic + temp ফাইল cleanup — GUI wiring বদলালে ধরা পড়বে।

## ৪. বাকি

- [ ] `cargo test --workspace` চালিয়ে পুরো গাছের অবস্থা জানা (Group 4-এর P0 ফাঁকগুলো সহ)।
- [ ] `cregex` repeat cap-এর regression টেস্ট — cap যোগ হলে `a{999999999999}` টেস্টে ফেরত আনা (Agent 1)।
- [ ] CI-তে প্রথম run (Group 3-এর VM Lab-এর সঙ্গে মিলিয়ে)।
