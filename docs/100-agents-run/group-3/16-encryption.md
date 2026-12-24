# Agent 16 — Encryption: সিদ্ধান্ত পুনর্যাচাই (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/06-encryption.md`

## সিদ্ধান্ত (পর্যালোচনা করে অপরিবর্তিত — v1.0-এ encryption নয়)

- **ISO/USB encryption v1.0-এ যোগ করা হবে না।** কারণ:
  - Bootable USB-র সঙ্গে encryption সাংঘর্ষিক — BIOS/UEFI এনক্রিপ্ট করা
    পার্টিশন থেকে boot করতে পারে না (decrypt করার আগেই bootloader লাগে)।
  - Rufus-এও ISO/USB encryption নেই — 1:1 port-এর scope-এর বাইরে।
  - আসল নিরাপত্তা চাহিদা (ISO-টা আসল কি না) মেটে **SHA-256 যাচাই** দিয়ে —
    সেটা আছে (verify_iso ON by default)।
- **এই রানে কোনো encryption কোড লেখা হয়নি** — সিদ্ধান্ত অনুযায়ী।

## যাচাই করা সীমা (কোড/নিয়ম পড়ে)

- Audit trail-এ ISO-র SHA-256 hash-এর **মান** কখনো লেখা হয় না — শুধু
  pass/fail (Agent 8-এর redaction নিয়ম, `audit.rs` module doc)।
- Settings ফাইলে কোনো key/password থাকে না — `kalaboot.ini` plain text,
  হাতে সম্পাদনযোগ্য; সেখানে গোপন কিছু রাখা যাবে না।

## ভবিষ্যতের design (v1.0-এর পরে, শুধু নির্দেশনা)

- **Persistence পার্টিশনের encryption** (Linux persistence flag চালু হলে):
  LUKS-ধরনের ভলিউম শুধু data পার্টিশনে, boot পার্টিশন খোলা থাকবে — তবেই
  boot করা যাবে। এটা persistence বাস্তবায়নের সঙ্গেই ভাবতে হবে, আলাদা নয়।
- **ISO download-এর TLS:** ISO download design-এ (Group 2) HTTPS বাধ্যতামূলক
  + SHA-256 যাচাই — transport encryption, at-rest encryption নয়।
- **BitLocker-সহ USB:** KalaBoot BitLocker ড্রাইভে লিখবে না (safety gate-এর
  আওতায় ভাবতে হবে — `is_safe_target`-এর সঙ্গে সম্পর্ক, এখনো সিদ্ধান্ত হয়নি)।

## বাকি

- [ ] v1.0-এর পরে persistence encryption-এর design (persistence flag-এর সঙ্গে)।
- [ ] BitLocker ড্রাইভে লেখা নিয়ে সিদ্ধান্ত।
