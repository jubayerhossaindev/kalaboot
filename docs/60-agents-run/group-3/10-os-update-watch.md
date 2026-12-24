# Agent 10 — OS Update Watch (Windows 11 / ISO Release নজরদারি)

> তারিখ: 2026-12-24 | Group 3, Agent 10 | অবস্থা: পদ্ধতি + চেকলিস্ট
> লেখা হয়েছে। কোনো স্বয়ংক্রিয় নজরদারি চালু করা হয়নি (কোনো cron/
> webhook বসানো হয়নি — এই agent-এর কাজ শুধু পদ্ধতি লেখা)।

## ১. কেন নজরদারি দরকার
- নতুন Windows 11 ISO (যেমন 24H2 → 25H2) এলে: নতুন `install.wim`
  আকার, নতুন bootloader, নতুন SBAT/DBX revocation আসতে পারে।
- KalaBoot-কে যাচাই করতে হয়: নতুন ISO শনাক্ত হয় কিনা, UEFI boot হয়
  কিনা, revoked bootloader ধরা পড়ে কিনা (Agent 3)।
- Rufus upstream-এ নতুন release এলে: 1:1 port হিসেবে কী বদলেছে, তা
  দেখতে হয়।

## ২. নজর রাখার জায়গা (বিনামূল্যে, হাতে চেক)

| উৎস | কী দেখতে হবে | কত ঘন ঘন |
|---|---|---|
| Microsoft Windows 11 download পাতা | নতুন সংস্করণ (24H2/25H2), নতুন ISO | মাসে ১ বার + বড় update-এর খবরে |
| Microsoft Update Catalog / release health | নতুন build, পরিচিত সমস্যা | মাসে ১ বার |
| Rufus GitHub releases | নতুন Rufus সংস্করণ, changelog | প্রতি release-এ |
| Rufus GitHub commits (port-এর জন্য) | `secureboot`/`dbx` সংক্রান্ত বদল | মাসে ১ বার |
| UEFI Forum / Microsoft DBX update | নতুন DBX / SBAT level | ত্রৈমাসিকে ১ বার |
| Ubuntu / Fedora release (Linux ISO) | নতুন ISO-র El Torito পরিবর্তন | প্রতি LTS release-এ |

## ৩. নতুন Windows ISO এলে চেকলিস্ট

- [ ] ISO-র অফিসিয়াল SHA-256 সংগ্রহ (Microsoft-এর পাতা থেকে)
- [ ] `kalaboot-cli verify` দিয়ে hash + Windows/UEFI শনাক্তকরণ যাচাই
- [ ] `efi/boot/bootx64.efi`-র hash — revoked তালিকায় (DBX/SBAT) আছে কিনা
      (`secureboot.rs::is_bootloader_revoked`)
- [ ] `install.wim` > 4 GiB কিনা — হলে UEFI:NTFS split পথ যাচাই
- [ ] VM-এ (Agent 6-এর পদ্ধতি) লেখা + OVMF boot পরীক্ষা — G46 অনুমোদনের পর
- [ ] সমস্যা পেলে: issue খোলা + `docs/`-এ নোট; সমস্যা না পেলে: এই
      চেকলিস্টে "OK, তারিখ" লেখা
- [ ] Embedded DBX পুরনো হলে: DBX আপডেটের প্রয়োজনীয়তা নোট করা

## ৪. Rufus upstream বদল এলে চেকলিস্ট
- [ ] Rufus changelog পড়া — KalaBoot-কে প্রভাবিত করে কিনা
- [ ] প্রভাবিত ফাইল: `src/` (Rufus) ↔ `crates/kalaboot-core/src/` মেলানো
- [ ] Port করা হলে: test চালানো + port-fidelity নোট আপডেট
      (`docs/port-fidelity-audit.md`)
- [ ] Port না করলে: কারণ লেখা (যেমন Windows-শুধু ফিচার যা v1.0-এর
      বাইরে)

## ৫. রেকর্ড রাখার নিয়ম
- প্রতিটি চেকের ফলাফল এই ফাইলের নিচে "Watch log" অংশে তারিখসহ লেখা হবে।
- স্বয়ংক্রিয় নজরদারি (cron/webhook) এখনো বসানো হয়নি — ভবিষ্যতে
  ব্যবহারকারী চাইলে GitHub Actions-এর scheduled workflow (free)
  দিয়ে Rufus release চেক করা যেতে পারে।

## ৬. Watch log
| তারিখ | উৎস | ফলাফল |
|---|---|---|
| 2026-12-24 | — | পদ্ধতি লেখা হয়েছে; এখনো কোনো চেক করা হয়নি |
