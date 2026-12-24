# Agent 6 — GitHub Issue Template + Triage নিয়ম

> Group 2 · 2026-12-24 · KalaBoot

## ১. Issue template — Bug report (`.github/ISSUE_TEMPLATE/bug_report.md`)

```markdown
---
name: Bug report
about: KalaBoot-এ কিছু ঠিকমতো কাজ করছে না
labels: bug
---

## সমস্যা (বাংলা বা English)
<!-- কী হলো, কী হওয়ার কথা ছিল -->

## ধাপ (পুনরায় তৈরি করতে)
1.
2.

## KalaBoot version
<!-- যেমন: 1.0.0, portable -->

## Windows version
<!-- যেমন: Windows 11 24H2 -->

## USB ড্রাইভ
<!-- যেমন: SanDisk Ultra 32 GB, USB 3.0 -->

## ISO
<!-- যেমন: Windows 11 23H2 x64 -->

## Log
<!-- Help → Save log, অথবা log window থেকে copy করুন -->
```

## ২. Issue template — Feature request

```markdown
---
name: Feature request
about: নতুন সুবিধার প্রস্তাব
labels: enhancement
---

## কী চাই
## কেন দরকার
## বিকল্প (যদি থাকে)
```

## ৩. Issue template — Question

```markdown
---
name: Question
about: ব্যবহার নিয়ে প্রশ্ন (আগে FAQ দেখুন)
labels: question
---

## প্রশ্ন
## যা যা চেষ্টা করেছি
```

## ৪. Label তালিকা

| Label | অর্থ |
|---|---|
| `bug` | কিছু ভেঙেছে / ভুল কাজ করছে |
| `enhancement` | নতুন সুবিধা |
| `question` | ব্যবহার নিয়ে প্রশ্ন |
| `docs` | ডকুমেন্টেশনের সমস্যা |
| `ui` | UI / theme / WCAG সমস্যা |
| `windows` | Windows-নির্দিষ্ট |
| `iso-download` | ISO ডাউনলোড সংক্রান্ত |
| `hardware` | USB / ড্রাইভ সংক্রান্ত |
| `good first issue` | নতুন contributor-দের জন্য |
| `wontfix` | করা হবে না (কারণসহ বন্ধ) |
| `duplicate` | আগের issue-র পুনরাবৃত্তি |

## ৫. Priority

| Priority | অর্থ | উদাহরণ |
|---|---|---|
| **P0 — Critical** | ডেটা নষ্ট / ভুল ডিস্কে লেখা / নিরাপত্তা | ভুল ড্রাইভে write, সিস্টেম ডিস্ক select হওয়া |
| **P1 — High** | মূল কাজ (USB বানানো) ভেঙেছে | START-এ crash, ISO verify ব্যর্থ |
| **P2 — Medium** | সুবিধা ভেঙেছে, workaround আছে | ডাউনলোড resume কাজ করে না |
| **P3 — Low** | ছোটখাটো / cosmetic | typo, alignment |

## ৬. Triage নিয়ম

1. নতুন issue ৭ দিনের মধ্যে triage: label + priority + প্রয়োজনে
   তথ্য চাওয়া (version, log, ISO)।
2. তথ্য ছাড়া issue: তথ্য চেয়ে ১৪ দিন অপেক্ষা, তারপর `stale` —
   আরও ১৪ দিনে সাড়া না পেলে বন্ধ।
3. P0: অবিলম্বে জানানো (maintainer-কে) — release বন্ধ করার মতো হলে
   release স্থগিত।
4. Duplicate হলে মূল issue-তে link দিয়ে বন্ধ।
5. Feature request: scope-এর বাইরে হলে (যেমন macOS v1.0-তে) `wontfix`
   নয় — `enhancement` + milestone "future" দিয়ে খোলা রাখা।
6. বাংলা issue গ্রহণযোগ্য — উত্তর বাংলাতেই দেওয়ার চেষ্টা।
7. নিরাপত্তা সমস্যা (security) public issue-তে নয় — SECURITY.md-এর
   private reporting পথে পাঠাতে বলা।
