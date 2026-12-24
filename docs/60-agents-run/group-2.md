# Group 2 — ১০টি Agent Run রিপোর্ট

> 2026-12-24 · KalaBoot · বাজেট ০ · real-disk write / signing / publish / push করা হয়নি

## সারসংক্ষেপ

১০টির মধ্যে **১০টিই run হয়েছে** — প্রতিটা agent তার ফলাফল (design/doc/
test ফলাফল) তৈরি করেছে। কোনো agent বাদ পড়েনি, কোনো agent শুধু তালিকা
দিয়ে শেষ করেনি।

## প্রতিটা agent কী করলো

| # | Agent | ফলাফল | ফাইল |
|---|---|---|---|
| 1 | ISO Download | `net.rs` যাচাই (Rufus `net.c` port, কোনো network I/O নেই — শুধু request spec); FIDO-সমতুল্য Microsoft ISO ডাউনলোডের design, free source তালিকা, resume/SHA-256/cancel নকশা | [01-iso-download-design.md](group-2/01-iso-download-design.md) |
| 2 | Installer | Portable EXE প্রধান + NSIS (free) installer design; install/uninstall আচরণ; signing এখন নয় (বাজেট ০) | [02-installer-design.md](group-2/02-installer-design.md) |
| 3 | Store Listing | Short/long description (EN+BN), ৮টি screenshot তালিকা, metadata/keywords draft; Store প্রকাশ v1.0-তে নয় (account+signing লাগে) | [03-store-listing-draft.md](group-2/03-store-listing-draft.md) |
| 4 | Website | GitHub Pages (free) সিদ্ধান্ত, site map, home/download পেজের content draft, black theme + WCAG নিয়ম | [04-website-draft.md](group-2/04-website-draft.md) |
| 5 | FAQ | **২৪টি প্রশ্ন** — ১২টি বাংলা + ১২টি ইংরেজি (লক্ষ্য ছিল কমপক্ষে ২০ — পূরণ হয়েছে) | [05-faq.md](group-2/05-faq.md) |
| 6 | Issue Triage | ৩টি GitHub issue template (bug/feature/question), ১১টি label, P0–P3 priority, ৭টি triage নিয়ম | [06-issue-triage.md](group-2/06-issue-triage.md) |
| 7 | Regression | `cargo test --workspace` চালানো হয়েছে: **২৯৭ passed, ০ failed** (core 230, windows 59, cli 5, integration 3); regression plan + ফাঁক তালিকা | [07-regression-test-plan.md](group-2/07-regression-test-plan.md) |
| 8 | Compatibility | Windows 8/10/11 host matrix, UEFI/BIOS target matrix, ISO সামঞ্জস্য, জানা সীমা (24H2+ CPU bypass অসম্ভব) | [08-compatibility-matrix.md](group-2/08-compatibility-matrix.md) |
| 9 | Hardware | ন্যূনতম প্রয়োজন, সুপারিশকৃত USB ধরণ, সতর্কতা, bad-blocks যাচাই পদ্ধতি | [09-hardware-support.md](group-2/09-hardware-support.md) |
| 10 | User Feedback | No-telemetry নীতি, ৩টি free পথ (Issues/Discussions/in-app link), feedback form draft, প্রক্রিয়া | [10-user-feedback.md](group-2/10-user-feedback.md) |

## যাচাই করা ফলাফল (আসল, অনুমান নয়)

- `cargo test --workspace` (cargo 1.100.1 / rustc 1.100.1): **297 passed,
  0 failed**। একটাই warning: `unused dependency 'libc'`।
- `net.rs` আসলেই পড়ে যাচাই করা হয়েছে — Rufus `net.c`-এর port, network
  I/O করে না।
- `wue.rs` পড়ে যাচাই করা হয়েছে — ৬টি WUE bypass অপশন, 24H2+ CPU সীমা
  উল্লেখ আছে।

## কী বাকি (সৎভাবে)

1. **কোড লেখা হয়নি** — Agent 1-এর `IsoDownloadRequest`, Agent 2-এর NSIS
   স্ক্রিপ্ট, Agent 6-এর `.github/ISSUE_TEMPLATE` ফাইল, Agent 4-এর
   website HTML — সবই এখনো design/draft পর্যায়ে; implementation বাকি।
2. **Windows-এ test চালানো হয়নি** — এই run Linux host-এ; Windows
   target-এর test CI-তে চালাতে হবে।
3. **Real hardware/VM boot test হয়নি** — Agent 8-এর matrix আর Agent 9-এর
   hardware তালিকা এখনো design/নির্দেশিকা; VM-এ boot test ও community
   রিপোর্ট দিয়ে যাচাই করতে হবে।
4. **`libc` unused dependency warning** — পরিষ্কার করা বাকি।
5. **Store প্রকাশ, website deploy, Discussions enable** — এগুলো
   publish-সংক্রান্ত, এই run-এর সীমার বাইরে; ব্যবহারকারীর অনুমোদন
   সাপেক্ষে পরে।
6. **Screenshot** — Agent 3-এর ৮টি screenshot এখনো তোলা হয়নি (আসল UI
   থেকে তুলতে হবে, mock নয়)।
