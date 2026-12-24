# KalaBoot — ২৫টি নতুন Agent (২০২৬-১২-২৪)

> **Superseded:** ব্যবহারকারী পরে ৬০টি নতুন Agent বলেছেন। পূর্ণ ও চূড়ান্ত রিপোর্ট: [60-new-agents.md](sandbox://workspace/kalaboot/docs/60-new-agents.md) — এই ফাইলের ২৫টি ওই ৬০টির প্রথম ২৫টি।

**সিদ্ধান্ত:** ব্যবহারকারী বলেছেন ২৫টি নতুন Agent যোগ করতে, তারপর full code শেষ করতে।
**নীতি:** Autonomous — সব auto, কোনো প্রশ্ন নয়। শুধু real-disk write / signing / release gate-এ থামতে হবে।

## সংখ্যার সংশোধন — গুরুত্বপূর্ণ

Task-এ বলা ছিল আগের সংখ্যা ৮৬টি (Rufus + ৮৫)। Source যাচাই করে দেখা গেছে আসল সংখ্যা আলাদা:

| Space | যাচাইয়ের পদ্ধতি | আগের মোট | বিশেষায়িত |
|---|---|---|---|
| KalaBoot AI Agent Ecosystem (`kalaboot-ai-agent-ecosystem`) | `#agentGrid`-এর `<article class="agent">` কার্ড গোনা | **৮৭** | ৮৬ |
| Plug-and-Play Software Builder (`plug-and-play-software-builder-any-ai-any-project`) | JS Agent array-এর entry গোনা | **৮৭** | ৮৬ |

তাই ২৫টি যোগ করার পর সঠিক মোট: **৮৭ + ২৫ = ১১২টি (Rufus + ১১১ জন বিশেষায়িত)**, Task-এ লেখা ১১১ নয়।
দুটো space-এর সব সংখ্যার রেফারেন্স (stat, registry, Master Prompt/AGENTS.md template, Activation Matrix সারসংক্ষেপ) ৮৬/৮৭ থেকে ১১১/১১২-তে হালনাগাদ করা হয়েছে।

## Duplicate যাচাই — কী বাদ দেওয়া হলো

Task-এর প্রার্থী তালিকা থেকে যেগুলো আগেই আছে বলে বাদ দেওয়া হয়েছে:
Release Notes Agent, Changelog Agent, Recovery Agent, Privacy Agent — আগেই আছে।
Telemetry Agent, Support Ticket Agent, Community Moderator Agent, Docs Translation Agent, Benchmark Comparison Agent, Dependency Bot Agent, Licence Compliance Agent, Accessibility Audit Agent, Performance Profiler Agent, Memory Leak Agent — আগের Agent-দের (Support & Telemetry, Community, Docs & i18n / Localization / Translation QA, Benchmark, Dependency Update, License / Compliance, Accessibility / Audit, Profiling / Performance, Memory) সঙ্গে overlap করে, তাই বাদ দেওয়া হয়েছে।

## ২৫টি নতুন Agent

| # | Agent | দল | ভূমিকা | Active Phase | যাচাই করে |
|---|---|---|---|---|---|
| ১ | Crash Analytics Agent | যাচাই | crash dump/minidump সংগ্রহ, গোষ্ঠীবদ্ধ করা, কোন crash বারবার হচ্ছে ও কোন release-এ শুরু হলো তা খোঁজা | 65–69, 92 | Reviewer + Test |
| ২ | Video Tutorial Agent | Release | বাংলা ও ইংরেজিতে tutorial ভিডিওর script ও screen recording নির্দেশনা | 84, 94–95 | UX Research + Docs & i18n |
| ৩ | Screenshot Agent | Release | ডক, website ও store listing-এর screenshot নেওয়া ও annotate করা | 51–57, 83–84 | UI/UX + Docs & i18n |
| ৪ | Disk Health Agent | তৈরি | SMART, bad sector, wear, fake capacity-র ইঙ্গিত; লেখার আগে অসুস্থ disk-এ সতর্কতা | 30, 40–43, 65 | Rust Core + QA/Test |
| ৫ | USB Speed Test Agent | তৈরি | USB stick-এর read/write গতি মাপা, ধীর/নকল stick চিহ্নিত করা | 40–43, 65–67 | Benchmark + Rust Core |
| ৬ | Firmware Agent | তৈরি | USB controller/firmware তথ্য পড়া ও গবেষণা; flash করা নয় — শুধু তথ্য ও সামঞ্জস্য যাচাই | 30, 85–88 | Windows API Research + Security |
| ৭ | Bootloader Agent | তৈরি | bootloader ফাইল ও boot chain যাচাই (UEFI boot, UEFI:NTFS ধাঁচ) | 44, 59 | Rust Core + UEFI |
| ৮ | Partition Agent | তৈরি | GPT/MBR partition table তৈরি, alignment ও যাচাই | 59 | Rust Core + Security |
| ৯ | File System Agent | তৈরি | FAT32/NTFS/exFAT format logic, cluster size, 4GB-র বেশি ফাইল (WIM split) | 58–59 | Rust Core + Test |
| ১০ | Uninstaller Agent | Release | আনইনস্টল: app, leftover ফাইল ও config পরিষ্কার, portable cleanup | 80–83, 99 | Windows + QA/Test |
| ১১ | ISO Download Agent | তৈরি | browser দিয়ে ISO download flow, mirror যাচাই, resume, SHA-256 মেলানো (v1.0-তে optional) | 53 | Security + Error Research |
| ১২ | Installer Agent | Release | installer/package বানানো: portable .exe ও installer, version ও signature যাচাই | 80–83 | Build + Signing |
| ১৩ | Store Listing Agent | Release | Microsoft Store / GitHub Releases listing: বিবরণ, screenshot, নীতি | 83–84 | Marketing + Legal |
| ১৪ | Website Agent | Release | GitHub Pages website: download পাতা, ডক লিংক, release খবর | 83 | Docs & i18n + Marketing |
| ১৫ | FAQ Agent | Release | FAQ ও help centre লেখা ও হালনাগাদ | 84, 94 | Support & Telemetry + UX Research |
| ১৬ | Issue Triage Agent | যাচাই | GitHub issue triage: label, duplicate, reproduce-এর অনুরোধ, অগ্রাধিকার | 76–78, 94 | QA/Test + Support & Telemetry |
| ১৭ | Regression Agent | যাচাই | regression suite-এর মালিক; পুরনো কাজ নতুন build-এ ভাঙলো কি না, bisect | 62–65, 90–91 | Test + E2E Test |
| ১৮ | Compatibility Agent | যাচাই | OS ও hardware সামঞ্জস্যের matrix (Windows build, UEFI/BIOS, Secure Boot) | 65, 89 | Platform + E2E Test |
| ১৯ | Hardware Agent | তৈরি | hardware শনাক্তকরণ: USB controller, chipset, test hardware-এর তালিকা | 30, 40–43 | Windows API Research + Rust Core |
| ২০ | User Feedback Agent | Release | অ্যাপের ভেতরে feedback সংগ্রহ: survey, rating, feature দাবি | 74–78, 94–96 | Analytics + UX Research |
| ২১ | Penetration Test Agent | যাচাই | আক্রমণের অনুকরণ করে দুর্বলতা খোঁজা | 66, 70 | Security + Threat Modeling |
| ২২ | Supply Chain Agent | যাচাই | dependency provenance, SLSA, attestation যাচাই | 70–73, 91 | SBOM + Security |
| ২৩ | UEFI Agent | তৈরি | UEFI spec, Secure Boot database, OVMF test | 30–32, 59, 65 | Windows API Research + E2E Test |
| ২৪ | Error Message Agent | যাচাই | ব্যবহারকারীর সামনে আসা error বার্তার ভাষা ও recovery ধাপ লেখা | 57, 68 | UX Research + Error Research |
| ২৫ | Log Agent | তৈরি/যাচাই | log সংগ্রহ, log viewer, log থেকে ব্যক্তিগত তথ্য ছাঁটা | 47, 92 | Privacy + Monitoring |

সব নতুন Agent Rufus Orchestrator-এর অধীনে, just-in-time activate হবে, নিজের কাজ নিজে approve করবে না।
নিয়ম: GPLv3 1:1 port (Rufus source থেকে Rust-এ port, GPLv3 open source), Rust-only, native GUI-only।

## যাচাই (Verification)

- [ ] KalaBoot space: Agent কার্ড গোনা — লক্ষ্য ১১২টি, duplicate ০, nav anchor ঠিক আছে
- [ ] Plug-and-Play space: Agent entry গোনা — লক্ষ্য ১১২টি, duplicate ০, nav anchor ঠিক আছে
- [ ] দুটো space same-to-same: একই ২৫টি Agent, একই সংখ্যা

## Full code build — এখনো যা বাকি

Full code build-এর coordinator সমান্তরালে চলছে — এই task-এ তার code কাজ duplicate করা হয়নি।
Coordinator-এর হাতে যা আছে: Phase 0–11, Phase 11–19 report, Phase 7/8/9 report, GPLv3 port plan (`rufus-to-rust-port-plan.md`), Rust workspace (`kalaboot-core`, `kalaboot-cli`, `kalaboot-windows` crate — `disk.rs`, `iso.rs`, `hash.rs`, `write.rs`, `format/`, GUI `app.rs`, `dialogs.rs`, `theme.rs`, `state.rs` লেখা হয়েছে), Figma UI order fix সম্পূর্ণ।
এখনো বাকি (coordinator-এর রিপোর্ট অনুযায়ী হালনাগাদ করতে হবে): VM-এ E2E যাচাই, NTFS spike-এর চূড়ান্ত সিদ্ধান্ত, signing/release gate (ব্যবহারকারীর অনুমোদন ছাড়া নয়), প্রথম real-disk write gate (শুধু VM/test disk), macOS/Linux shell, v1.0 release।
