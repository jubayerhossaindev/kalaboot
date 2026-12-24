# Agent 16 — Issue Triage (ইস্যু বাছাই)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · ভিত্তি: `docs/60-agents-run/group-2/06-issue-triage.md` (৩টি template, ১১টি label, P0–P3, ৭টি নিয়ম)

## ১. এই run-এ যা হলো

আগের triage কাঠামো যাচাই করা হয়েছে — template/label/priority এখনো প্রযোজ্য। এই run-এ যোগ হলো: **এই run-এর আসল ফলাফল থেকে ৫টি নমুনা ইস্যু** (যাতে triage নিয়ম শুধু তত্ত্ব না থাকে), আর নতুন label-এর প্রস্তাব ২টি।

## ২. নমুনা ইস্যু (এই run-এর ফলাফল থেকে, অগ্রাধিকারসহ)

| # | শিরোনাম | Priority | Label প্রস্তাব | কারণ |
|---|---|---|---|---|
| 1 | `compile("a{999999999999}")` ১৬০ GiB অ্যালোকেট করে প্রসেস abort করে | **P0** | `crash`, `security` | ব্যবহারকারী-নিয়ন্ত্রিত ইনপুটে DoS; repeat cap লাগবে (Agent 1) |
| 2 | `write_gpt_partitions` overlapping পার্টিশন লিখে ফেলে | **P1** | `correctness`, `partition` | নীরবে ভুল লেআউট; overlap যাচাই লাগবে (Agent 8) |
| 3 | `Fat32Writer::write_dir`-এ খালি চেইনে `unwrap()` panic | **P1** | `crash`, `filesystem` | `Result`-এ বদলাতে হবে (Agent 1) |
| 4 | `uefi-ntfs.img` blob নেই — UEFI:NTFS পথ বুট করে না | **P1** | `boot`, `uefi-ntfs` | v1.0-এর আগে সিদ্ধান্ত লাগবে (Agent 7) |
| 5 | ISO ডাউনলোডে resume (Range/206) নেই | **P2** | `enhancement`, `iso-download` | বড় ISO-তে ব্যবহারকারীর ভোগান্তি (Agent 11) |

## ৩. নতুন label প্রস্তাব

- `repro-needs-windows` — শুধু Windows-এ পুনরুৎপাদন করা যায় (VM/Windows ছাড়া যাচাই অসম্ভব)।
- `docs-only` — কোড নয়, শুধু ডক/FAQ/ওয়েবসাইটের কাজ।

## ৪. Triage নিয়মে যোগ (১টি)

- **নিয়ম ৮ — "আগে পুনরুৎপাদন, তারপর অগ্রাধিকার":** crash-জাতীয় ইস্যুতে প্রথমে ন্যূনতম পুনরুৎপাদন ধাপ (কমান্ড/ইনপুট) চাইতে হবে; পুনরুৎপাদন ছাড়া P0 দেওয়া যাবে না। এই run-এর ইস্যু ১-এর পুনরুৎপাদন (`compile("a{999999999999}")`) এই নিয়মের উদাহরণ।

## ৫. বাকি

- [ ] GitHub-এ আসল template/label বসানো (repo প্রকাশ হলে)।
- [ ] প্রথম triage রাউন্ড — এই ৫টি ইস্যু দিয়ে শুরু করা।
