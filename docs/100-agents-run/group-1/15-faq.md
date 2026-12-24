# Agent 15 — FAQ (প্রশ্নোত্তর)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · ভিত্তি: `docs/60-agents-run/group-2/05-faq.md`

## ১. যাচাই — আগের ২৪টি প্রশ্ন ঠিক আছে

আগের ফাইল গুনে দেখা হয়েছে: **বাংলা ১২টি + English ১২টি = ২৪টি** — সব প্রশ্নের উত্তর এখনো সঠিক (৩ ক্লিক, ফ্রি/GPLv3, ৮ GB USB, Windows 8+, TPM bypass-এর সীমা, SmartScreen, ISO/DD mode)। দুটি উত্তরে ছোট আপডেট দরকার (নিচে ২ নম্বরে)।

## ২. পুরোনো উত্তরে সংশোধন

- **প্রশ্ন ৮ (ISO ডাউনলোড):** "FIDO-সমতুল্য পদ্ধতি" — ঠিক আছে, কিন্তু resume এখনো নেই: বড় ISO ডাউনলোড মাঝপথে ছিঁড়ে গেলে আবার শুরু থেকে নামাতে হয় (Agent 11 দেখুন)। FAQ-তে এটা যোগ করা উচিত।
- **প্রশ্ন ১০ (SmartScreen):** signing এখনো নেই (বাজেট ০) — অপরিবর্তিত, ঠিক আছে।

## ৩. নতুন প্রশ্ন — ৬টি বাংলা + ৬টি ইংরেজি (মোট ৩৬টি)

### বাংলা

**১৩. USB স্টিকটি ধীর নাকি নষ্ট — কীভাবে বুঝবো?**
মূল উইন্ডোতে "Test speed" বোতাম চাপুন। লেখা/পড়ার গতি দেখাবে — ১০০ MiB/s-এর উপরে Fast, ৩৫–১০০ Normal, ৫–৩৫ USB 2.0-এর গতি, ১–৫ Slow, ১-এর নিচে Failing। Failing হলে স্টিকটি বদলে ফেলুন; Slow হলে bad-block check চালান।

**১৪. Bad-block check কী, আর কখন চালাবো?**
এটা পুরো USB-তে প্যাটার্ন লিখে পড়ে মিলিয়ে দেখে কোনো জায়গা খারাপ আছে কিনা। স্টিক সন্দেহজনক ধীর হলে, বা আগের লেখা ব্যর্থ হলে চালান। খারাপ রেঞ্জ পাওয়া গেলে ওই স্টিকে লিখবেন না। মনে রাখবেন: এটা ডেটা মুছে ফেলে — লেখার আগেই চালাতে হয়।

**১৫. exFAT বাছলে কী হয়?**
exFAT Windows-এর OS ফরম্যাট পথে (FormatEx) ফরম্যাট হয় — NTFS-এর মতোই। ৪ GiB-এর বড় ফাইল রাখতে পারবেন, আর UEFI-তেও বুট করা যায়। KalaBoot নিজে হাতে exFAT লেখে না — OS-ই লেখে, তাই নিরাপদ।

**১৬. `install.wim` ৪ GiB-এর বড় হলে কী হবে?**
FAT32-এ ৪ GiB-এর বড় একটা ফাইল রাখা যায় না। KalaBoot তখন UEFI:NTFS পথ ব্যবহার করে — ছোট FAT32 ESP + NTFS ডেটা পার্টিশন। তবে মনে রাখবেন: এই পথের bootloader (`uefi-ntfs.img`) এখনো বান্ডল হয়নি, তাই v1.0-এর আগে এটা পুরোপুরি কাজ নাও করতে পারে।

**১৭. KalaBoot আনইনস্টল করবো কীভাবে?**
Portable exe হলে ফাইলটি মুছে ফেললেই হয়। Installer দিয়ে ইনস্টল করলে Start Menu-তে "Uninstall KalaBoot" আছে — সেটা প্রোগ্রাম, shortcut আর সেটিংস মুছে দেবে। আপনার ISO বা ডাউনলোড ফাইল কখনো মোছা হবে না।

**১৮. KalaBoot কি আমার তথ্য সংগ্রহ করে?**
না। কোনো telemetry নেই, কোনো অ্যাকাউন্ট নেই, কোনো tracking নেই। সমস্যা জানাতে চাইলে GitHub Issues/Discussions ব্যবহার করুন — সেটাও আপনার ইচ্ছা।

### English

**13. How do I know if my USB stick is slow or failing?**
Press "Test speed" in the main window. It shows write/read speed — above 100 MiB/s is Fast, 35–100 Normal, 5–35 USB 2.0 speed, 1–5 Slow, below 1 Failing. Replace a Failing stick; run the bad-block check on a Slow one.

**14. What is the bad-block check, and when should I run it?**
It writes a pattern across the whole stick and reads it back to find bad areas. Run it when a stick seems slow or a previous write failed. If bad ranges are found, do not write to that stick. It erases data, so run it before writing.

**15. What happens if I pick exFAT?**
exFAT is formatted through the Windows OS format path (FormatEx), just like NTFS. You can store files over 4 GiB, and it still boots under UEFI. KalaBoot never hand-writes exFAT — the OS does, so it is safe.

**16. What if `install.wim` is bigger than 4 GiB?**
FAT32 cannot hold a single file of 4 GiB or more. KalaBoot then uses the UEFI:NTFS layout — a small FAT32 ESP plus an NTFS data partition. Note: that path's bootloader (`uefi-ntfs.img`) is not bundled yet, so it may not fully work before v1.0.

**17. How do I uninstall KalaBoot?**
If you use the portable exe, just delete the file. If you installed it, use "Uninstall KalaBoot" in the Start Menu — it removes the program, shortcuts and settings. Your ISO files and downloads are never deleted.

**18. Does KalaBoot collect my data?**
No. No telemetry, no account, no tracking. If you want to report a problem, use GitHub Issues/Discussions — entirely your choice.

## ৪. বাকি

- [ ] এই ৩৬টি প্রশ্ন ওয়েবসাইটের `/faq/` পাতায় তোলা (Agent 14)।
- [ ] ISO ডাউনলোডে resume এলে প্রশ্ন ৮-এর উত্তর আপডেট করা।
- [ ] `uefi-ntfs.img` বান্ডল হলে প্রশ্ন ১৬-এর সতর্কতা তুলে দেওয়া।
