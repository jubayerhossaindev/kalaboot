# G72 — Signing: Self-Sign + GitHub Artifact Attestations পদ্ধতি

> **⛔ STOP — কিছু sign করা হয়নি**
>
> এই নথি শুধু **পদ্ধতি**। Signing করতে হলে ব্যবহারকারীর অনুমোদন লাগবে
> (**gate G72**) — অনুমোদন ছাড়া এক ধাপও এগোনো যাবে না। এই ধাপে
> (ধাপ ৩, 2026-12-24) কোনো certificate বানানো হয়নি, কোনো binary sign
> করা হয়নি, কোনো টাকা খরচ করা হয়নি।
>
> তারিখ: 2026-12-24 | অবস্থা: **প্রস্তুতি মাত্র — অনুমোদনের অপেক্ষায়**
>
> বাজেট: **০** — paid code-signing certificate কেনা হবে না।

---

## ১. সত্যিটা আগে (ব্যবহারকারীকে জানাতে হবে)

- **Self-signed certificate Windows SmartScreen সতর্কতা সরায় না।**
  Self-sign শুধু প্রমাণ করে binary-টি বদলানো হয়নি (integrity) — Microsoft
  self-signed publisher-কে চেনে না, তাই প্রথমবার চালালে SmartScreen
  "Unknown publisher" সতর্কতা দেখাতেই পারে।
- **GitHub Artifact Attestations** প্রমাণ করে binary-টি GitHub Actions-এ
  এই repo-র এই commit থেকে build হয়েছে (provenance) — এটাও SmartScreen
  সরায় না, কিন্তু ব্যবহারকারী `gh attestation verify` দিয়ে যাচাই করতে পারেন।
- Paid (OV/EV) certificate ছাড়া SmartScreen reputation তৈরি হতে সময় লাগে —
  এটা v1.0-র release notes-এ আগেই লিখে রাখতে হবে, যাতে ব্যবহারকারী অবাক না হন।
- SignPath (open-source project-এর জন্য free বলে এক সূত্রে) — **যাচাই করা
  হয়নি**। G72-এর আগে যোগ্যতা ও শর্ত যাচাই করে তবেই বিবেচনা; এখন কোনো
  প্রতিশ্রুতি নয়।

---

## ২. পদ্ধতি A — Self-sign (Windows, signtool)

Windows SDK-র `signtool.exe` দিয়ে, G72 অনুমোদনের পর:

```powershell
# 1. Self-signed code-signing certificate বানানো (CurrentUser store-এ)
$cert = New-SelfSignedCertificate `
  -Type CodeSigningCert `
  -Subject "CN=KalaBoot" `
  -KeyAlgorithm RSA -KeyLength 3072 -HashAlgorithm SHA256 `
  -CertStoreLocation "Cert:\CurrentUser\My" `
  -NotAfter (Get-Date).AddYears(3)

# 2. Binary sign করা (SHA-256, RFC 3161 timestamp — free timestamp server)
signtool sign /fd SHA256 /sha1 $cert.Thumbprint `
  /tr http://timestamp.digicert.com /td SHA256 `
  .\target\release\kalaboot.exe

# 3. যাচাই
signtool verify /pa /v .\target\release\kalaboot.exe
```

- Private key CurrentUser store-এ থাকে — কখনো repo-তে commit করা যাবে না।
- Timestamp server free (DigiCert-এর public server); এতে কোনো টাকা লাগে না।
- `kalaboot-cli.exe`-তেও একইভাবে sign করতে হবে।

## ৩. পদ্ধতি B — Self-sign (Linux, osslsigncode)

এই Linux VM-এ `osslsigncode` **ইনস্টল নেই** (যাচাই করা হয়েছে 2026-12-24)।
`/usr/bin/signtool` নামে যা আছে, তা Windows signtool নয় — Java jar-এর
signing tool। তাই Linux-এ sign করতে হলে G72-র পর:

```sh
# 1. ইনস্টল (free, apt)
sudo apt install osslsigncode

# 2. Self-signed cert + key বানানো (openssl, free)
openssl req -x509 -newkey rsa:3072 -keyout kalaboot-sign.key \
  -out kalaboot-sign.crt -days 1095 -nodes -subj "/CN=KalaBoot"

# 3. Sign করা (Windows exe-তে, PE Authenticode)
osslsigncode sign -certs kalaboot-sign.crt -key kalaboot-sign.key \
  -h sha256 -t http://timestamp.digicert.com \
  -in kalaboot.exe -out kalaboot-signed.exe

# 4. যাচাই
osslsigncode verify -in kalaboot-signed.exe
```

- `.key` ফাইল কখনো repo-তে commit করা যাবে না — `.gitignore`-এ রাখতে হবে।
- Linux-এ sign করা exe Windows-এ `signtool verify /pa`-তেও যাচাই করা যায়।

---

## ৪. পদ্ধতি C — GitHub Artifact Attestations (provenance, free)

Public repo-তে free। Release workflow-এ (`.github/workflows/release.yml`,
G82-র সময় বানাতে হবে) build job-এ যোগ করতে হবে:

```yaml
permissions:
  contents: write        # release তৈরি করতে
  id-token: write        # attestation-এর জন্য (OIDC)
  attestations: write    # attestation লিখতে

steps:
  # ... build steps (cargo build --release) ...

  - name: Attest build provenance
    uses: actions/attest-build-provenance@v2
    with:
      subject-path: |
        target/release/kalaboot.exe
        target/release/kalaboot-cli.exe
```

যাচাই (ব্যবহারকারী/যেকেউ করতে পারেন):

```sh
gh attestation verify kalaboot.exe --repo <owner>/kalaboot
```

- এতে প্রমাণ হয়: এই binary GitHub Actions-এ এই repo থেকে build হয়েছে।
- Attestation release asset-এর সঙ্গে থাকে; কোনো secret লাগে না।

---

## ৫. G72 gate — অনুমোদনের আগে যা লাগবে

- [ ] ব্যবহারকারীর অনুমোদন (G72) — তারপরেই প্রথম sign
- [ ] পদ্ধতি বাছা: A (Windows signtool) না B (osslsigncode) — যেখানে build হবে সেখানে
- [ ] Self-signed cert-এর subject/মেয়াদ ঠিক করা (`CN=KalaBoot`, ৩ বছর — উপরের মতো)
- [ ] Release workflow-এ attestations ধাপ যোগ করা (G82-র সঙ্গে)
- [ ] Release notes-এ SmartScreen সতর্কতার ব্যাখ্যা লেখা (আগেই draft-এ আছে)
- [ ] Private key/cert কখনো repo-তে যাবে না — `.gitignore` যাচাই

---

## ৬. যা করা হয়নি (ধাপ ৩-এ)

- কোনো certificate বানানো হয়নি, কোনো binary sign করা হয়নি।
- `osslsigncode` ইনস্টল করা হয়নি (G72-র পর, যেখানে দরকার সেখানে)।
- Release workflow (`.github/workflows/release.yml`) বানানো হয়নি — G82-র সময়।
