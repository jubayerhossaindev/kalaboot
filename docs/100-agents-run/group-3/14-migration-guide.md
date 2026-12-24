# Agent 14 — Migration Guide: Rufus → KalaBoot (পর্যালোচনা + সংশোধন তালিকা, Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/04-migration-guide.md`
(বাংলা + ইংরেজি গাইড — মূল ফাইল এই agent-এর সীমার বাইরে বলে এখানে
শুধু পর্যালোচনা ও সুনির্দিষ্ট সংশোধন তালিকা দেওয়া হলো; মূল গাইডে হাত দেওয়া হয়নি)

## গাইডটি এখনো সঠিক (পর্যালোচনায় পাওয়া)

- Rufus ব্যবহারকারীর জন্য ধাপে ধাপে মিল (drive → ISO → GPT/UEFI → START),
  একই layout/flow, একই ৩-ক্লিকের কাজ — এগুলো অপরিবর্তিত।
- পার্থক্যের তালিকা (portable, no-install, black/white theme, বাংলা UI-র
  পরিকল্পনা) এখনো সঠিক।

## এই রানের ফল থেকে গাইডে যে সংশোধন লাগবে (সুনির্দিষ্ট patch তালিকা)

### ১. MBR/BIOS সতর্কতা — জরুরি (Agent 19)
গাইডে যোগ করতে হবে (বাংলা + English):
> "MBR + BIOS (পুরোনো PC) পথটি v1.0-এ ISO mode-এ এখনো সম্পূর্ণ নয় — MBR boot
> code লেখার কাজ বাকি আছে। GPT/UEFI ব্যবহার করুন, অথবা DD mode ব্যবহার করুন
> (DD mode-এ ISO-র নিজের MBR কপি হয়)।"
`mbr.rs` এলে এই লাইন তুলে ফেলতে হবে। এটা না লিখলে Rufus থেকে আসা
ব্যবহারকারী MBR USB বানিয়ে boot করতে না পেরে ভাববে KalaBoot ভাঙা।

### ২. ARM64 — অবস্থা আপডেট (Agent 20)
গাইডে যোগ করতে হবে:
> "ARM64 Windows-এর জন্য KalaBoot core/CLI/GUI `cargo check` পাস করে
> (`aarch64-pc-windows-msvc`), কিন্তু ARM64 ডিভাইসে এখনো পরীক্ষা হয়নি —
> v1.0 শুধু x86_64 Windows।"
v1.0-এ ARM64 না থাকলে README-তেও একই লাইন লাগবে।

### ৩. Settings ফাইল (Agent 4)
গাইডে যোগ করতে হবে: settings `kalaboot.ini`-তে থাকে (portable হলে exe-র
পাশে, নইলে `%APPDATA%\KalaBoot\`); Rufus-এর registry/`rufus.ini`-এর
সমতুল্য — হাতে সম্পাদনযোগ্য `key=value` ফাইল।

### ৪. "KalaBoot is not Kala" (Agent 9)
গাইডের শুরুতে এক লাইন: KalaBoot (bootable USB) আর Kala (বাংলা কিবোর্ড অ্যাপ)
আলাদা সফটওয়্যার।

## বাকি

- [ ] উপরের ৪টি সংশোধন মূল migration guide ফাইলে লাগানো (এই agent-এর
  ফাইল-সীমার বাইরে — পরের রানের কাজ)।
- [ ] v1.0 প্রকাশের আগে গাইডটি নতুন করে পড়ে "এখনো সত্যি কি না" যাচাই করা।
