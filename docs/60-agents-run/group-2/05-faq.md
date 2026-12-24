# Agent 5 — FAQ (বাংলা + English, ২৪টি প্রশ্ন)

> Group 2 · 2026-12-24 · KalaBoot

## বাংলা

**১. KalaBoot কী?**
KalaBoot একটি ফ্রি, ওপেন সোর্স (GPLv3) টুল, যা দিয়ে ISO ফাইল থেকে
bootable USB ড্রাইভ বানানো যায় — যেমন Windows বা Linux ইনস্টল করার জন্য।

**২. KalaBoot কি সত্যিই ফ্রি?**
হ্যাঁ, সম্পূর্ণ ফ্রি — কোনো paid version নেই, কোনো বিজ্ঞাপন নেই, কোনো
অ্যাকাউন্ট লাগে না। সোর্স কোড GitHub-এ GPLv3 লাইসেন্সে প্রকাশিত।

**৩. ব্যবহার করতে কী কী লাগবে?**
একটি USB ড্রাইভ (কমপক্ষে ৮ GB, Windows 11-এর জন্য ৮ GB+), একটি ISO
ফাইল, আর Windows 8 বা নতুন Windows।

**৪. কীভাবে bootable USB বানাবো?**
৩ ক্লিক: ① USB ড্রাইভ বাছুন ② ISO ফাইল বাছুন ③ START চাপুন। GPT/MBR
আর UEFI/BIOS স্বয়ংক্রিয়ভাবে ঠিক হয়ে যাবে।

**৫. আমার USB-র সব ডেটা কি মুছে যাবে?**
হ্যাঁ। START চাপার আগেই সতর্কবার্তা দেখানো হয়। দরকারি ফাইল আগেই
অন্য কোথাও সরিয়ে রাখুন।

**৬. ভুল ড্রাইভে লিখে ফেলার ভয় আছে কি?**
KalaBoot সিস্টেম ডিস্ক (যেখানে Windows ইনস্টল আছে) কখনোই বাছতে দেয়
না, আর লেখার আগে দুইবার নিশ্চিতকরণ চায়।

**৭. Windows 11-এর জন্য TPM/Secure Boot লাগবে?**
KalaBoot-এ ঐচ্ছিক bypass আছে (TPM, Secure Boot, RAM, Microsoft
অ্যাকাউন্ট)। তবে Windows 11 24H2+ এর CPU শর্ত (POPCNT/SSE4.2) কোনোভাবেই
bypass করা যায় না।

**৮. ISO ডাউনলোড করতে পারবো কি?**
হ্যাঁ — Download বোতামে Windows 10/11 ISO সরাসরি Microsoft থেকে
ডাউনলোড করা যায় (FIDO-সমতুল্য পদ্ধতি)। Linux ISO অফিসিয়াল mirror
থেকে নিতে হয়।

**৯. ISO mode আর DD mode-এর পার্থক্য কী?**
ISO mode ফাইল কপি করে — Windows-এর bypass অপশন শুধু এখানেই কাজ করে।
DD mode পুরো image হুবহু কপি করে — বেশিরভাগ Linux ISO-র জন্য এটাই
ঠিক। KalaBoot নিজেই সঠিক mode সুপারিশ করে।

**১০. Windows SmartScreen সতর্কবার্তা দেখাচ্ছে কেন?**
KalaBoot এখনো code signing করেনি (signing-এর certificate paid, আর
প্রজেক্টের বাজেট ০)। "More info → Run anyway" চাপলে চলবে। ফাইলটি
শুধু অফিসিয়াল GitHub Releases থেকে ডাউনলোড করুন আর SHA-256 মিলিয়ে নিন।

**১১. USB boot হচ্ছে না কেন?**
BIOS/UEFI-তে boot order-এ USB প্রথমে আছে কি না দেখুন; Secure Boot
on থাকলে কিছু ISO boot নাও হতে পারে; আরেকটি USB পোর্ট (USB 2.0)
চেষ্টা করুন।

**১২. KalaBoot কি macOS/Linux-এ চলবে?**
এখনো নয় — v1.0 শুধু Windows। macOS/Linux পরে আসবে।

## English

**13. What is KalaBoot?**
A free, open-source (GPLv3) tool that creates bootable USB drives
from ISO images — for installing Windows, Linux and more.

**14. Is KalaBoot really free?**
Yes — completely free. No paid version, no ads, no account. Source
code is published on GitHub under GPLv3.

**15. What do I need?**
A USB drive (at least 8 GB), an ISO file, and Windows 8 or newer.

**16. How do I create a bootable USB?**
Three clicks: ① pick your USB drive ② pick your ISO ③ press START.
GPT/MBR and UEFI/BIOS are detected automatically.

**17. Will my USB data be erased?**
Yes. You are warned before START. Back up important files first.

**18. Can I accidentally wipe the wrong drive?**
No — KalaBoot never lets you select the system disk, and it asks
for confirmation twice before writing.

**19. Does Windows 11 need TPM / Secure Boot?**
KalaBoot offers opt-in bypasses (TPM, Secure Boot, RAM, Microsoft
account). But Windows 11 24H2+ CPU requirements (POPCNT / SSE4.2)
cannot be bypassed by anything.

**20. Can I download an ISO inside KalaBoot?**
Yes — the Download button fetches Windows 10/11 ISOs directly from
Microsoft (FIDO-equivalent method). Linux ISOs come from official
mirrors.

**21. ISO mode vs DD mode?**
ISO mode copies files — Windows bypass options only work here. DD
mode copies the whole image raw — right for most Linux ISOs.
KalaBoot recommends the correct mode for you.

**22. Why does Windows SmartScreen warn me?**
KalaBoot is not code-signed yet (certificates cost money; this
project's budget is zero). Click "More info → Run anyway". Only
download from the official GitHub Releases and verify the SHA-256.

**23. My USB won't boot — what now?**
Check the boot order in BIOS/UEFI (USB first); try another port
(USB 2.0); disable Secure Boot for some ISOs; re-create the drive.

**24. Does KalaBoot run on macOS / Linux?**
Not yet — v1.0 is Windows only. macOS/Linux support comes later.
