# Agent 9 — Threat Intelligence (Group 5)

## উদ্দেশ্য

ভুয়া KalaBoot download (malware-বসানো নকল exe), ভুয়া ওয়েবসাইট ও
নকল social পোস্ট শনাক্ত করে ব্যবহারকারীকে সতর্ক করা।

## নজরদারি পদ্ধতি (মাসে ১ বার, বিনামূল্যে)

| উৎস | কী খুঁজতে হবে | পদ্ধতি |
|---|---|---|
| Web search | `"KalaBoot" download`, `"KalaBoot" exe`, `kalaboot download` | browser search; official ছাড়া অন্য download link থাকলে তালিকা করো |
| GitHub | `kalaboot` নামে repo | github search; official repo ছাড়া fork/নকল দেখলে যাচাই করো |
| Domain | `kalaboot.com/.org/.net/.io` | কে চালায় দেখো; official domain ঘোষণার আগে কোনো domain-ই official নয় |
| VirusTotal | সন্দেহজনক exe-র hash | বিনামূল্যে hash lookup; malware ধরা পড়লে রিপোর্ট |
| Social | X/Facebook/YouTube-এ "KalaBoot download" | ভুয়া লিংক থাকলে platform-এ রিপোর্ট |

## 2026-12-24-এর প্রথম স্ক্যানের ফল

- `"KalaBoot bootable USB tool"` ও `"kalaboot" download` search-এ
  **KalaBoot নামে কোনো আসল পণ্য/download পাওয়া যায়নি** — অর্থাৎ এখনো
  কোনো ভুয়া KalaBoot ছড়ায়নি (পণ্যটি এখনো প্রকাশিতই হয়নি)।
- লক্ষণীয় বিভ্রান্তি: "Kala" নামে একটি আলাদা অ্যাপ আছে
  (robispider.github.io — `KalaSetup-v0.15.0-alpha.1.exe`, Windows installer)।
  এটি KalaBoot নয়, কিন্তু নামের মিলে ব্যবহারকারী গুলিয়ে ফেলতে পারে —
  official release-এর সময় "KalaBoot ≠ Kala" স্পষ্ট করে জানাতে হবে।
- অন্যান্য ফলাফল (Kalot গেম, kaala bhoot, kalagor/kalodata betting অ্যাপ)
  KalaBoot-এর সঙ্গে সম্পর্কহীন।

## ব্যবহারকারীকে রক্ষার নিয়ম (release-এর সময়)

- একমাত্র official উৎস GitHub release page; SHA-256 checksum প্রকাশ করা হবে।
- exe স্বাক্ষরিত হবে (signing-এর সিদ্ধান্ত হলে) — unsigned exe-তে
  SmartScreen সতর্কতা আসবে, সেটা release notes-এ লেখা থাকবে।
- "KalaBoot" নামে অন্য কোনো সাইট থেকে download করতে নিষেধ করা হবে।

## বাকি

- Official domain ও GitHub org এখনো ঠিক হয়নি — ঠিক হলে এই ফাইলে
  লিখতে হবে; তার আগে কোনো domain-কে official বলা যাবে না।
- নিয়মিত (মাসিক) স্ক্যানের দায়িত্ব/সময়সূচি — এখনো ঠিক হয়নি।
