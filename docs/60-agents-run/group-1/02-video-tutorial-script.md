# Agent 2 — Video Tutorial Script (ভিডিও টিউটোরিয়াল স্ক্রিপ্ট)

**তারিখ:** 2026-12-24 · **Group 1** · বিষয়: KalaBoot দিয়ে Windows 11 bootable USB বানানো

> এই ফাইলটি শুধু স্ক্রিপ্ট/আউটলাইন। ভিডিও রেকর্ডিং, ভয়েসওভার বা এডিটিং
> এই run-এ করা হয়নি — সেটা মানুষের/পরের ধাপের কাজ। সময়: ~৭ মিনিট।
> ভাষা: বাংলা (মূল) + English (সাবটাইটেল/দ্বিতীয় সংস্করণ)।

## ভিডিও তথ্য

| | বাংলা সংস্করণ | English version |
|---|---|---|
| শিরোনাম | KalaBoot দিয়ে Windows 11 Bootable USB বানান — ৩ ক্লিকে | Make a Windows 11 Bootable USB with KalaBoot — in 3 Clicks |
| দৈর্ঘ্য | ~৭ মিনিট | ~7 minutes |
| দর্শক | প্রথমবার USB বানাচ্ছেন এমন ব্যবহারকারী | First-time users |
| যা লাগবে | ৮ GB+ USB (সব ডেটা মুছে যাবে), Windows 11 ISO, Windows PC, Admin অধিকার | 8 GB+ USB (all data will be erased), Windows 11 ISO, Windows PC, admin rights |

## অধ্যায় ১ — ভূমিকা (০:০০–০:৪৫)

**বাংলা (ভয়েসওভার):**
"আসসালামু আলাইকুম। আজ দেখাবো KalaBoot দিয়ে কীভাবে মাত্র তিন ক্লিকে
Windows 11-এর bootable USB বানাবেন। KalaBoot সম্পূর্ণ ফ্রি, ওপেন সোর্স,
আর কোনো ইনস্টল লাগে না — একটাই portable ফাইল। শুরু করার আগে মনে
রাখবেন: USB-র সব ডেটা মুছে যাবে, তাই দরকারি ফাইল আগেই সরিয়ে রাখুন।"

**English:**
"Hello. Today I'll show you how to make a Windows 11 bootable USB with
KalaBoot in just three clicks. KalaBoot is completely free, open source,
and needs no installation — a single portable file. Before we start:
everything on the USB will be erased, so back up any files you need."

**স্ক্রিন:** KalaBoot মূল উইন্ডো (কালো থিম, কাক লোগো), পাশে USB ও ISO আইকন।

## অধ্যায় ২ — যা যা লাগবে (০:৪৫–১:৩০)

**বাংলা:**
"এক — কমপক্ষে ৮ জিবির একটা USB পেনড্রাইভ। দুই — Windows 11-এর ISO
ফাইল, Microsoft-এর অফিসিয়াল সাইট থেকে ডাউনলোড করা। তিন — এই কম্পিউটারে
Administrator অধিকার, কারণ USB-তে সরাসরি লিখতে সেটা লাগে।"

**English:**
"One — a USB drive of at least 8 GB. Two — the Windows 11 ISO file,
downloaded from Microsoft's official site. Three — administrator rights
on this PC, because writing directly to the USB needs them."

**স্ক্রিন:** চেকলিস্ট গ্রাফিক; microsoft.com থেকে ISO ডাউনলোডের ঝলক।

## অধ্যায় ৩ — USB লাগানো ও ডিভাইস বাছাই (১:৩০–২:৩০) — ক্লিক ১

**বাংলা:**
"USB লাগান। KalaBoot খুললেই উপরে Device-এ আপনার USB দেখাবে — নাম আর
সাইজ মিলিয়ে নিন। ভুল ড্রাইভ বাছলে বিপদ, তাই KalaBoot শুধু removable
ডিস্কই দেখায়; আপনার সিস্টেম ডিস্ক এখানে আসবেই না।"

**English:**
"Plug in the USB. When you open KalaBoot, your USB appears under Device
at the top — check the name and size. Picking the wrong drive is
dangerous, so KalaBoot only lists removable disks; your system disk
will never appear here."

**স্ক্রিন:** Device ড্রপডাউন, সঠিক USB হাইলাইট; সতর্কবার্তা: "সাইজ মিলিয়ে নিন"।

## অধ্যায় ৪ — ISO বাছাই (২:৩০–৩:৩০) — ক্লিক ২

**বাংলা:**
"Boot selection-এ Disk or ISO image রেখে SELECT বোতামে ক্লিক করুন,
তারপর আপনার Windows 11 ISO ফাইলটি বাছুন। KalaBoot ISO-টা যাচাই করে
নেবে — ভেতরে install.wim আছে কিনা, UEFI বুট করা যায় কিনা। সব ঠিক
থাকলে Partition scheme নিজে থেকেই GPT আর Target system UEFI হয়ে যাবে।"

**English:**
"Under Boot selection, keep 'Disk or ISO image', click SELECT, and pick
your Windows 11 ISO. KalaBoot verifies the ISO — whether it contains
install.wim and can boot via UEFI. If all is well, Partition scheme
automatically becomes GPT and Target system becomes UEFI."

**স্ক্রিন:** ফাইল পিকার; ISO বিশ্লেষণের পর GPT/UEFI অটো-সিলেক্ট হওয়া।

## অধ্যায় ৫ — ফরম্যাট অপশন (৩:৩০–৪:৩০)

**বাংলা:**
"Volume label-এ চাইলে নাম দিন — যেমন WINDOWS11। File system NTFS-ই
থাকুক; install.wim ৪ জিবির বেশি হলে KalaBoot নিজে UEFI:NTFS পদ্ধতি
ব্যবহার করবে। Quick format টিক দেওয়া থাকুক। চাইলে 'Check device for
bad blocks' টিক দিন — পুরোনো USB হলে এটা কাজে লাগে, তবে সময় বেশি নেবে।"

**English:**
"Give the Volume label a name if you like — for example WINDOWS11.
Leave File system on NTFS; if install.wim is over 4 GB, KalaBoot
automatically uses the UEFI:NTFS method. Keep Quick format checked.
Optionally tick 'Check device for bad blocks' — useful for an old USB,
but it takes longer."

**স্ক্রিন:** Volume label, File system NTFS, Quick format টিক; bad-blocks অপশন।

## অধ্যায় ৬ — START ও সতর্কবার্তা (৪:৩০–৫:৩০) — ক্লিক ৩

**বাংলা:**
"এবার সবুজ START বোতামে ক্লিক করুন। একটা সতর্কবার্তা আসবে — USB-র সব
ডেটা মুছে যাবে। নিশ্চিত হলে OK চাপুন। লেখা শুরু হবে: প্রথমে পার্টিশন,
তারপর ফাইল কপি। প্রোগ্রেস বারে গতি আর বাকি সময় দেখতে পাবেন। শেষে
KalaBoot নিজে লেখাটা যাচাই করে নেবে — এটা বন্ধ করবেন না, USB খুলবেন না।"

**English:**
"Now click the green START button. A warning appears — all data on the
USB will be erased. Click OK if you're sure. Writing begins: first the
partitions, then the file copy. The progress bar shows speed and time
remaining. At the end KalaBoot verifies the write itself — don't cancel
it and don't unplug the USB."

**স্ক্রিন:** START ক্লিক, সতর্কতা ডায়ালগ, প্রোগ্রেস বার ৮৬% + MB/s।

## অধ্যায় ৭ — শেষ ও বুট করা (৫:৩০–৬:৩০)

**বাংলা:**
"'READY' দেখালেই শেষ। CLOSE চাপুন, USB নিরাপদে খুলুন। এবার যে
কম্পিউটারে Windows বসাবেন, সেটা বন্ধ করে USB লাগিয়ে চালু করুন, আর
Boot Menu কী — সাধারণত F12, F8, Esc বা Del — চেপে USB বেছে নিন।
Windows 11 সেটআপ শুরু হবে।"

**English:**
"When you see 'READY', you're done. Click CLOSE and safely eject the
USB. On the PC where you'll install Windows, shut it down, plug in the
USB, power on, and press the boot-menu key — usually F12, F8, Esc or
Del — then pick the USB. Windows 11 setup will start."

**স্ক্রিন:** READY স্ট্যাটাস; Boot Menu কী-র তালিকা।

## অধ্যায় ৮ — সমস্যা হলে (৬:৩০–৭:০০)

**বাংলা:**
"USB বুট না হলে: এক — BIOS/UEFI-তে Secure Boot আর Boot Mode দেখুন;
দুই — অন্য USB পোর্টে লাগান; তিন — KalaBoot-এর লগ ফাইলটি দেখুন, সেখানে
ঠিক কী ভুল হয়েছে লেখা থাকে। বিস্তারিত KalaBoot ডকুমেন্টেশনে পাবেন।"

**English:**
"If the USB doesn't boot: one — check Secure Boot and Boot Mode in
BIOS/UEFI; two — try another USB port; three — look at KalaBoot's log
file, which records exactly what went wrong. Details are in the
KalaBoot documentation."

**স্ক্রিন:** শেষ কার্ড: "ধন্যবাদ • KalaBoot — Free & Open Source (GPLv3)"।

## প্রোডাকশন নোট (রেকর্ডিংয়ের সময় মানতে হবে)

- স্ক্রিন রেকর্ডিং ১০৮০p, KalaBoot কালো থিম (ডিফল্ট) — ফাইনাল UI
  রেফারেন্স: `docs/ui/kalaboot-final-ui-approved.webp`।
- আসল ডিস্কে লেখার দৃশ্য শুধু টেস্ট USB-তে; সিস্টেম ডিস্ক কখনো নয়।
- সাবটাইটেল: বাংলা ভয়েসওভারে English সাবটাইটেল, English সংস্করণে
  বাংলা সাবটাইটেল।
- বাকি: রেকর্ডিং, ভয়েসওভার, এডিটিং — এই run-এ করা হয়নি।
