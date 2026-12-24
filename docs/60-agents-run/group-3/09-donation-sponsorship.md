# Agent 9 — Donation & Sponsorship (Draft)

> তারিখ: 2026-12-24 | Group 3, Agent 9 | অবস্থা: **Draft মাত্র —
> কোনো অ্যাকাউন্ট খোলা হয়নি, কোনো লিংক চালু করা হয়নি**। বাজেট ০ —
> কোনো paid সার্ভিস নয়। GitHub Sponsors সেটআপে ব্যবহারকারীর
> নিজের GitHub অ্যাকাউন্ট + অনুমোদন লাগবে।

## ১. নীতি
- KalaBoot **বিনামূল্যে থাকবে, চিরদিন** — donation কখনো ফিচার বা
  ডাউনলোডের শর্ত নয়।
- কোনো বিজ্ঞাপন, কোনো টেলিমেট্রি বিক্রি, কোনো "pro" সংস্করণ নয়।
- Donation সম্পূর্ণ ঐচ্ছিক; টাকা না দিলেও সবকিছু একইভাবে পাওয়া যাবে।
- টাকা কোথায় যায়, তা প্রকাশ্যে লেখা থাকবে (transparency)।

## ২. পদ্ধতি (বিনামূল্যে)

### GitHub Sponsors (প্রধান পথ — free)
- GitHub Sponsors-এ প্রোফাইল চালু করা (GitHub অ্যাকাউন্ট লাগবে;
  কোনো ফি নেই)।
- Repo-তে `.github/FUNDING.yml` যোগ করা:
  ```yaml
  github: [Jubayer-এর-GitHub-username]   # push-এর সময় বসাতে হবে
  ```
- Sponsor tier (উদাহরণ — চূড়ান্ত নয়):
  | Tier | কী পাবেন |
  |---|---|
  | Supporter (যেকোনো অঙ্ক) | README-তে নাম (চাইলে) |
  | Backer | + release নোটে ধন্যবাদ |
  | Sponsor | + ওয়েবসাইট/ডকুমেন্টে লোগো (চাইলে) |
- **কী দেওয়া হবে না:** কোনো tier-এই বিশেষ ফিচার, অগ্রাধিকার
  সাপোর্ট, বা closed সোর্স নয় — GPLv3 সবার জন্য সমান।

### অন্যান্য বিনামূল্যের পথ (ঐচ্ছিক, পরে)
- **Ko-fi / Buy Me a Coffee** — এককালীন donation; অ্যাকাউন্ট খুলতে
  টাকা লাগে না (তবে payout-এর জন্য bank/PayPal তথ্য লাগে — ব্যবহারকারীর
  সিদ্ধান্ত)।
- **Open Collective** — স্বচ্ছ হিসাবের জন্য; পরে বিবেচনা করা যায়।
- **ক্রিপ্টো নয়** — আপাতত নয় (জটিলতা ও ঝুঁকি)।

## ৩. টাকা কোথায় যাবে (প্রকাশ্য প্রতিশ্রুতি)
1. Code signing certificate (যদি ভবিষ্যতে প্রয়োজন হয় — তবে বাজেট ০
   নীতির মধ্যে শুধু free/সস্তা বিকল্প বিবেচনা করা হবে; paid সিদ্ধান্ত
   ব্যবহারকারীর)।
2. ডোমেইন/হোস্টিং (যদি কখনো প্রয়োজন হয়)।
3. Test হার্ডওয়্যার (পুরনো USB, test PC)।
4. বাকি থাকলে — পরের release-এর কাজে।
- প্রতিটি খরচ repo-তে প্রকাশ্যে লেখা থাকবে।

## ৪. Sponsor-দের জন্য বার্তার draft
- **বাংলা:** "KalaBoot বিনামূল্যের open source সফটওয়্যার। আপনি চাইলে
  GitHub Sponsors-এর মাধ্যমে এই প্রকল্পকে সাহায্য করতে পারেন — আপনার
  সাহায্য code signing আর test হার্ডওয়্যারের মতো খরচে যাবে। ধন্যবাদ!"
- **English:** "KalaBoot is free open-source software. If you'd like,
  you can support the project via GitHub Sponsors — your support goes
  towards costs like code signing and test hardware. Thank you!"

## ৫. বাকি কাজ
- [ ] Repo GitHub-এ push (আগে)
- [ ] ব্যবহারকারীর GitHub username দিয়ে `FUNDING.yml` বানানো
- [ ] GitHub Sponsors চালু করা (ব্যবহারকারী নিজে করবেন)
- [ ] README-তে "Sponsor" অংশ যোগ করা
- [ ] কোনো paid সার্ভিসে সাইন আপ করা হয়নি — করা হবেও না অনুমোদন ছাড়া
