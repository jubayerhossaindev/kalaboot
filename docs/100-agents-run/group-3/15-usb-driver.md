# Agent 15 — USB Driver: অবস্থা পুনর্যাচাই (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/05-usb-driver.md`

## এই রানে যা যাচাই করা হয়েছে (কোড পড়ে)

| বিষয় | অবস্থা |
|---|---|
| নিজস্ব USB driver | **নেই — দরকারও নেই।** Rufus-এরও নিজস্ব driver নেই; Windows-এর USB mass-storage driver-ই ব্যবহার হয়। |
| Disk I/O পথ | `disk.rs` — IOCTL দিয়ে physical drive খোলা/পড়া/লেখা ✅ |
| `dev_ext.rs` — `cycle_device` / `cycle_port` / `get_usb_properties` | **এখনো stub — `NotSupported` ফেরায়।** কোড পড়ে নিশ্চিত করা হয়েছে (non-Windows target-এ `NotSupported`, Windows-এও setupapi পথ নেই)। |
| আটকে থাকার কারণ | `windows` 0.58 crate-এ `setupapi` feature নেই বলে (Group 6-এর ফল এখনো সত্যি)। |

## কী বাকি / কী করলে খুলবে

1. **খোলার পথ (পরের কাজ):** `windows` crate-এ `setupapi` feature চালু করা
   যায় কি না দেখা; না গেলে `windows-sys` দিয়ে সরাসরি SetupAPI
   (`SetupDiGetClassDevs` / `CM_Request_Device_Eject` ইত্যাদি) ডাকা।
   এটা core-র কাজ, কিন্তু এই agent-এর ফাইল-সীমার বাইরে।
2. **ব্যবহারকারীর উপর প্রভাব (এখন):** USB ডিভাইস cycle করা / USB property
   পড়া যায় না — অর্থাৎ লেখার পর "safely remove"-এর মতো সুবিধা ও
   বিস্তারিত USB তথ্য (VID/PID/serial — PII সতর্কতা সহ) দেখানো যায় না।
   মূল লেখার পথে এর প্রভাব নেই।
3. **Windows-এ যাচাই:** stub-গুলো Windows-এ আসলেই `NotSupported` দেয় কি না,
   live পরীক্ষা বাকি।

## বাকি

- [ ] SetupAPI পথের spike (windows crate feature বা windows-sys)।
- [ ] Windows live পরীক্ষা।
