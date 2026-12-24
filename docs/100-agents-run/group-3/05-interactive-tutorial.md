# Agent 5 — Interactive Tutorial: ৫ ধাপের চূড়ান্ত Content (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 5-এর `60-agents-run/group-5/05-interactive-tutorial.md`

## এই রানে যা করা হয়েছে

- Group 5-এর ৫ ধাপের লেখা চূড়ান্ত করা হয়েছে — প্রতিটি ধাপে highlight
  target, "Skip" নিয়ম, শেষ ধাপের "Don't show again" আচরণ স্পষ্ট করা হয়েছে।
- **নতুন শর্ত যোগ (Agent 19-এর ফাঁক থেকে):** ধাপ ৩-এ MBR/BIOS বেছে নেওয়ার
  কথা আছে — কিন্তু ISO mode-এ MBR+BIOS USB এখন boot code ছাড়া লেখা হয়।
  `mbr.rs` না আসা পর্যন্ত ধাপ ৩-এর MBR/BIOS লাইনে সতর্কবার্তা থাকবে (নিচে ★)।
- Trigger নিয়ম চূড়ান্ত: প্রথমবার চালালে দেখাবে যদি `show_tutorial == true`
  (Settings) **এবং** `tutorial_v2` flag OFF না থাকে; Help → Tutorial দিয়ে
  যেকোনো সময় খোলা যাবে।

## ধাপসমূহ (চূড়ান্ত লেখা)

### ধাপ ১ — USB লাগান / Plug in your USB drive
- **বাংলা:** "প্রথমে আপনার USB ড্রাইভটি কম্পিউটারে লাগান। Device তালিকায় সেটি দেখা যাবে। সতর্কতা: এই ড্রাইভের সব তথ্য মুছে যাবে, তাই আগেই ব্যাকআপ নিন।"
- **English:** "First, plug in your USB drive. It will appear in the Device list. Warning: everything on this drive will be erased — back it up first."
- Highlight: Device dropdown। [Skip] সবসময়।

### ধাপ ২ — ISO বেছে নিন / Choose your ISO
- **বাংলা:** "SELECT চাপ দিয়ে ISO ফাইলটি বেছে নিন (যেমন Windows বা Linux-এর ISO)। KalaBoot নিজে থেকে SHA-256 যাচাই করবে — সবুজ ✓ না আসা পর্যন্ত START চাপা যাবে না।"
- **English:** "Click SELECT and pick your ISO file (e.g. a Windows or Linux ISO). KalaBoot verifies its SHA-256 automatically — START stays disabled until you see the green ✓."
- Highlight: Boot selection।

### ধাপ ৩ — Partition ও File system / Partition scheme & file system
- **বাংলা:** "সাধারণত কিছু বদলাতে হয় না — KalaBoot নিজে GPT/UEFI বেছে নেয়। পুরোনো কম্পিউটার হলে MBR/BIOS বেছে নিন। ★ MBR/BIOS পথটি এখনো তৈরি হচ্ছে — আপাতত GPT/UEFI ব্যবহার করুন।"
- **English:** "Usually you change nothing — KalaBoot picks GPT/UEFI for you. For an older PC, choose MBR/BIOS. ★ The MBR/BIOS path is still being built — please use GPT/UEFI for now."
- Highlight: Partition scheme + Target system।

### ধাপ ৪ — START চাপুন / Press START
- **বাংলা:** "সব ঠিক থাকলে সবুজ START চাপুন। একবার নিশ্চিত করুন — সঠিক ড্রাইভ তো? লেখা শেষ না হওয়া পর্যন্ত USB খুলবেন না।"
- **English:** "When everything looks right, press the green START button. Double-check — is it the right drive? Don't unplug the USB until writing finishes."
- Highlight: START বোতাম।

### ধাপ ৫ — তৈরি! / Done!
- **বাংলা:** "READY দেখলেই আপনার bootable USB তৈরি। কম্পিউটার restart করে boot menu থেকে USB বেছে নিন।"
- **English:** "When you see READY, your bootable USB is done. Restart your PC and pick the USB from the boot menu."
- Highlight: progress bar + status লাইন। [Finish] + "Don't show again" চেকবক্স।

## নিয়ম (অপরিবর্তিত)

- Tutorial কখনো real-disk write করবে না; শুধু UI দেখাবে।
- "Don't show again" টিক দিলে `show_tutorial = false` save হবে (Settings::save)।
- Feature flag `tutorial_v2` দিয়ে চালু/বন্ধ করা যাবে (Agent 6)।
- ভাষা: Settings-এর `language` অনুযায়ী বাংলা/English; না থাকলে OS ভাষা।

## বাকি

- GUI-তে overlay/highlight বাস্তবায়ন — এখনো code লেখা হয়নি (Group 5 থেকেই বাকি)।
- ধাপ ৩-এর ★ সতর্কবার্তা `mbr.rs` এলে তুলে ফেলতে হবে (Agent 19-এর কাজের সঙ্গে বাঁধা)।
