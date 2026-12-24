# Agent 10 — User Feedback সংগ্রহের পদ্ধতি + Form Draft

> Group 2 · 2026-12-24 · KalaBoot · বাজেট ০ · কোনো tracking নয়

## ১. নীতি

- **কোনো telemetry নয়, কোনো tracking নয়।** KalaBoot ব্যবহারকারীর
  কাছ থেকে কিছুই স্বয়ংক্রিয়ভাবে পাঠায় না — সব feedback ব্যবহারকারী
  নিজে ইচ্ছায় দেয়।
- **কোনো অ্যাকাউন্ট নয়।** Feedback দিতে login লাগবে না।
- **বাংলা গ্রহণযোগ্য।** বাংলা feedback-এর উত্তর বাংলাতেই দেওয়ার চেষ্টা।

## ২. Feedback-এর পথ (৩টি, সব free)

| পথ | কীসের জন্য | কোথায় |
|---|---|---|
| GitHub Issues | Bug, feature request, প্রশ্ন | Repo → Issues (Agent 6-এর template) |
| GitHub Discussions | সাধারণ আলোচনা, "এটা কি সম্ভব?", অভিজ্ঞতা | Repo → Discussions (Q&A, Ideas, Show & Tell) |
| In-app link | অ্যাপ থেকেই feedback পেজে যাওয়া | Help মেনু → "Send feedback" → GitHub Discussions-এ খোলে |

কোনো Google Form নয় (Google account + tracking এড়াতে), কোনো paid
survey টুল নয়।

## ৩. Feedback form draft (GitHub Discussion — "Feedback" category)

```markdown
## KalaBoot কেমন লাগলো?
<!-- ⭐ ১–৫, আর এক লাইনে কেন -->

## কী কাজে ব্যবহার করলেন?
<!-- যেমন: Windows 11 ইনস্টল, Ubuntu live USB -->

## সবচেয়ে ভালো লেগেছে কী?

## সবচেয়ে বিরক্তিকর কী ছিল?

## কী যোগ করলে আরও ভালো হতো?

## আপনার setup (ঐচ্ছিক)
- KalaBoot version:
- Windows version:
- USB ড্রাইভ:
- ISO:
```

## ৪. Feedback প্রক্রিয়া (maintainer-দের জন্য)

1. সপ্তাহে একবার নতুন feedback পড়া; bug হলে issue-তে রূপান্তর
   (Agent 6-এর triage নিয়ম অনুযায়ী label + priority)।
2. Feature request হলে: scope-এর ভেতরে হলে milestone-এ যোগ; বাইরে
   হলে সৎভাবে জানানো ("v1.0-তে নয়, পরে")।
3. একই অনুরোধ বারবার এলে: FAQ (Agent 5) বা docs-এ যোগ করা।
4. Release notes-এ community feedback-এর কৃতিত্ব দেওয়া।
5. কোনো feedback-এর জবাবে ব্যবহারকারীর ব্যক্তিগত তথ্য (ইমেইল,
   serial) চাওয়া নয় — প্রয়োজনে log-এর সংবেদনশীল অংশ মুছতে বলা।

## ৫. সাফল্যের মাপ (Agent-দের জন্য, সংখ্যা নয় — গুণগত)

- "৩ ক্লিকে হয়েছে" — এমন রিপোর্ট বাড়ছে কি না
- একই bug বারবার আসছে কি না (আসলে regression ধরতে হবে)
- বাংলা feedback আসছে কি না (বাংলা ব্যবহারকারীদের কাছে পৌঁছাচ্ছে কি না)

## ৬. বাকি কাজ

- [ ] GitHub repo-তে Discussions enable + "Feedback" category
- [ ] Help মেনুতে "Send feedback" link (GUI)
- [ ] Website-এ feedback পেজের link (Agent 4)
