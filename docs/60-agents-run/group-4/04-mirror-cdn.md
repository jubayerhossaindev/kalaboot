# Agent 4 — Mirror & CDN: free পদ্ধতির design (GitHub Releases)

**তারিখ:** 2026-12-24 · **Group 4** · **বাজেট: ০** (কোনো paid CDN/hosting নয়)

## সিদ্ধান্ত

**একমাত্র বিতরণ মাধ্যম: GitHub Releases + GitHub Pages (যদি লাগে)।** কোনো নিজস্ব সার্ভার, S3, CloudFront, বা paid CDN নয়। GitHub Releases-এর পেছনে GitHub-এর CDN থাকে, ডাউনলোড ব্যান্ডউইথ ফ্রি, এবং release asset-এ সরাসরি লিংক দেওয়া যায়।

## Design

```
KalaBoot release (tag vX.Y.Z, GitHub Releases)
  ├─ kalaboot-vX.Y.Z-windows-x64.exe        (installer / portable)
  ├─ kalaboot-vX.Y.Z-windows-x64.zip
  ├─ kalaboot-vX.Y.Z-windows-x64.exe.sha256 (checksum)
  ├─ kalaboot-vX.Y.Z-windows-arm64.exe      (পরে)
  └─ SBOM (CycloneDX) + release notes
        ↓  (GitHub CDN, https://github.com/<org>/KalaBoot/releases/download/…)
  kalaboot-core `net.rs` update-check
        ↓  (update file: GitHub Releases API / একটি ছোট JSON)
  ব্যবহারকারীর PC — checksum যাচাই করে তবে ইনস্টল
```

## নিয়ম

1. **Checksum বাধ্যতামূলক।** প্রতিটা binary-র পাশে `.sha256` থাকবে; `net.rs`-এর update-check ইতিমধ্যে checksum যাচাইয়ের কাঠামো রাখে — ডাউনলোডের পর hash না মিললে ফাইল বাতিল।
2. **একটাই সত্যের উৎস।** `update-check` URL হার্ডকোড নয় — release JSON (`https://api.github.com/repos/<org>/KalaBoot/releases/latest`) থেকে নেওয়া; mirror লিংক কখনো code-এ হার্ডকোড করা যাবে না।
3. **কোনো tracking / analytics CDN নয়।** ডাউনলোড সংখ্যা GitHub Releases-এর হিসাবেই যথেষ্ট।
4. **Rate limit:** GitHub API unauthenticated 60 req/hour — update-check দিনে সর্বোচ্চ ১ বার, এবং `If-None-Match`/ETag ব্যবহার; এটা `net.rs`-এর update-check-এ যোগ করতে হবে (বাকি কাজ)।
5. **Fallback:** GitHub down থাকলে "পরে চেষ্টা করুন" — কোনো দ্বিতীয় mirror রাখা হবে না (বাজেট ০; দ্বিতীয় mirror মানে দ্বিতীয় আক্রমণ-তল, checksum ছাড়া mirror বিপজ্জনক)।
6. **Release প্রক্রিয়া:** tag → GitHub Actions-এ reproducible build → asset আপলোড → checksum প্রকাশ। Signing/publish-এর জন্য user approval লাগবে (autonomous policy অনুযায়ী) — এই design-এ কোনো publish করা হয়নি।

## যা যাচাই করা হয়েছে

- `net.rs`-এ update-check কাঠামো আছে (`check_for_updates_with_transport`, version compare, fallback URL) — তবে এই রানের সময় অন্য এজেন্টের চলমান এডিটে `net.rs` কম্পাইল ভাঙা অবস্থায় ছিল (Group report দেখুন); এই design-এর সাথে তার সংযোগ যাচাই বাকি।
- Repo-র নাম/organization এখনো চূড়ান্ত নয় — `github.com/<org>/KalaBoot` placeholder; আসল org ঠিক হলে URL বদলাতে হবে।

## বাকি

1. আসল GitHub org/repo নাম ঠিক করা।
2. `net.rs`-এ ETag/দৈনিক-সীমা যোগ করা।
3. GitHub Actions release workflow (reproducible build-সহ) — Agent 10-এর চেকলিস্ট দেখুন।
