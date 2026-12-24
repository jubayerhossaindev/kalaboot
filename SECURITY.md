# Security Policy — KalaBoot

KalaBoot is a bootable-USB creator (a GPLv3 1:1 port of Rufus to Rust).
It writes raw bytes to physical disks, so security — above all writing
to the wrong disk — is treated as a safety issue, not just a bug.

## Supported versions

| Version | Supported |
| ------- | --------- |
| v1.0.x (current development line) | ✅ |
| older / pre-release builds | ❌ (please upgrade to the latest release) |

## Reporting a vulnerability

**Do not open a public issue for a security vulnerability.**
Instead, open a GitHub issue and mark it clearly as a security report,
or use GitHub's private vulnerability reporting ("Report a vulnerability"
on the Security tab) if it is enabled for this repository.

> Note: this project has no dedicated security email address and no
> paid security programme. GitHub Issues / private vulnerability
> reporting is the only reporting channel. Do not send secrets,
> passwords, or personal data in a report.

What to include in a report:

1. What the vulnerability is, and which component it is in
   (disk detection, ISO parser, format/write path, GUI, update path).
2. Steps to reproduce, ideally without a real disk (VM / test disk).
3. Impact — especially: can it cause a write to the wrong disk, data
   loss, privilege escalation, or code execution from a crafted ISO?
4. KalaBoot version / commit, OS and version.

## What happens after a report

1. The report is triaged (critical first — see `docs/phase-70-79-hardening.md`).
2. A fix is prepared; for a wrong-disk or data-loss issue, a fix is
   prioritised over any feature work.
3. The fix is released and the reporter is credited (unless they ask not to be).
4. If the issue is already public or actively exploited, a workaround
   is published first while the fix is prepared.

## Scope — what counts as a vulnerability here

- **In scope (highest priority):** writing to the wrong disk / system
  disk, bypassing the system-disk blocklist, elevation bypass, a
  crafted ISO causing a crash, out-of-bounds read/write, or code
  execution, supply-chain compromise (malicious dependency, tampered
  release artefact).
- **In scope:** update-path tampering (a fake update being accepted),
  telemetry collecting personal data without opt-in.
- **Out of scope:** SmartScreen / "unknown publisher" warnings on an
  unsigned or self-signed build (expected — see Phase 72 signing plan,
  no paid certificate is used), social-engineering the user into
  picking the wrong disk themselves, or issues in Rufus upstream
  that do not affect the KalaBoot port.

## Known limitations (accepted, documented)

- Beta builds are **self-signed or unsigned** — Windows SmartScreen
  will warn. This is expected and documented; verify the download
  with the published SHA-256 and the GitHub Artifact Attestation.
- KalaBoot is GPLv3 open source; the source is public, so the
  security model is transparency + review, not obscurity.

## Coordinated disclosure

Please give the maintainers a reasonable time to fix a critical issue
before disclosing it publicly. For a wrong-disk / data-loss issue,
that means: do not publish a working exploit until a fixed release
exists.
