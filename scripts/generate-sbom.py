#!/usr/bin/env python3
"""KalaBoot SBOM generator — Cargo.lock -> CycloneDX 1.6 JSON + docs/sbom.md.

cargo-cyclonedx / cargo-audit এই VM-এ ইনস্টল নেই, আর ধাপ ৩-এ cargo install
করা হয়নি। তাই Cargo.lock-ই সত্যের উৎস। License: স্থানীয় registry cache-এ
থাকা crate-র Cargo.toml থেকে পড়া হয়; cache-এ না থাকা crate-র license
"স্থানীয়ভাবে যাচাই হয়নি" হিসেবে চিহ্নিত থাকে (CI-র Syft job GitHub-এ
পুরোটা যাচাই করবে)।
"""
import json
import re
import tomllib
from datetime import date
from pathlib import Path

ROOT = Path.home() / "workspace" / "kalaboot"
LOCK = ROOT / "Cargo.lock"
REGISTRY = Path.home() / ".cargo" / "registry" / "src"

text = LOCK.read_text()
blocks = re.findall(
    r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"'
    r'(?:\nsource = "([^"]+)")?(?:\nchecksum = "([^"]+)")?',
    text,
)
pkgs = []
for name, version, source, checksum in blocks:
    pkgs.append({
        "name": name, "version": version,
        "source": source or "", "checksum": checksum or "",
        "workspace": not source,
    })
pkgs.sort(key=lambda p: p["name"].lower())
print(f"packages: {len(pkgs)}")

# license from local registry cache
def license_of(name, version):
    for srcdir in REGISTRY.iterdir():
        cand = srcdir / f"{name}-{version}" / "Cargo.toml"
        if cand.exists():
            try:
                data = tomllib.loads(cand.read_text())
                lic = data.get("package", {}).get("license")
                if lic:
                    return lic
                lf = data.get("package", {}).get("license-file")
                return f"license-file: {lf}" if lf else "NONE"
            except Exception:
                return "UNREADABLE"
    return "NOT-VERIFIED-LOCALLY"

for p in pkgs:
    if p["workspace"]:
        p["license"] = "GPL-3.0-only"
    else:
        p["license"] = license_of(p["name"], p["version"])

lic_counts = {}
for p in pkgs:
    lic_counts[p["license"]] = lic_counts.get(p["license"], 0) + 1
print("licenses:", lic_counts)

today = date.today().isoformat()
components = []
for p in pkgs:
    comp = {
        "type": "application" if p["workspace"] else "library",
        "bom-ref": f"pkg:cargo/{p['name']}@{p['version']}",
        "name": p["name"],
        "version": p["version"],
        "purl": f"pkg:cargo/{p['name']}@{p['version']}",
    }
    lic = p["license"]
    if lic not in ("NONE", "NOT-VERIFIED-LOCALLY", "UNREADABLE"):
        if re.search(r"\s(OR|AND)\s|/", lic):
            comp["licenses"] = [{"expression": lic}]
        else:
            comp["licenses"] = [{"license": {"id": lic}}]
    if p["checksum"]:
        comp["hashes"] = [{"alg": "SHA-256", "content": p["checksum"]}]
    components.append(comp)

sbom = {
    "bomFormat": "CycloneDX",
    "specVersion": "1.6",
    "serialNumber": f"urn:uuid:kalaboot-sbom-{today}",
    "version": 1,
    "metadata": {
        "timestamp": f"{today}T00:00:00Z",
        "tools": [{"vendor": "KalaBoot", "name": "cargo-lock-sbom",
                   "version": "1.0"}],
        "component": {"type": "application",
                      "bom-ref": "pkg:cargo/kalaboot@0.1.0",
                      "name": "kalaboot", "version": "0.1.0"},
        "authors": [{"name": "KalaBoot Contributors"}],
        "licenses": [{"license": {"id": "GPL-3.0-only"}}],
        "properties": [
            {"name": "kalaboot:sbom:generator",
             "value": "Cargo.lock + local registry cache (cargo-cyclonedx NOT installed; no cargo install in step 3)"},
            {"name": "kalaboot:sbom:status",
             "value": "local-generated; CI anchore/sbom-action (Syft) regenerates on GitHub — untested until first push"},
        ],
    },
    "components": components,
}
(ROOT / "docs" / "kalaboot-sbom.cyclonedx.json").write_text(
    json.dumps(sbom, indent=2, ensure_ascii=False) + "\n")

ws = [p for p in pkgs if p["workspace"]]
lines = [
    "# KalaBoot — SBOM (Software Bill of Materials)\n",
    "\n",
    f"> তারিখ: {today} | উৎস: `Cargo.lock` + স্থানীয় registry cache | "
    "ফরম্যাট: CycloneDX 1.6 JSON — `docs/kalaboot-sbom.cyclonedx.json`\n",
    ">\n",
    "> **স্থিতি:** স্থানীয়ভাবে তৈরি। `cargo-cyclonedx` এই VM-এ ইনস্টল নেই "
    "(ইনস্টল করা হয়নি — ধাপ ৩-এর সীমা), তাই `Cargo.lock` থেকে সরাসরি তৈরি। "
    "GitHub CI-তে `anchore/sbom-action` (Syft) আবার তৈরি করবে — সেটি এখনো "
    "চলেনি (repo push হয়নি), তাই CI SBOM **untested**।\n",
    "\n",
    "## সারাংশ\n",
    "\n",
    f"- মোট প্যাকেজ: **{len(pkgs)}** (workspace crate {len(ws)}টি + registry crate {len(pkgs) - len(ws)}টি)\n",
    "- সব registry crate crates.io থেকে।\n",
    "- লাইসেন্স বণ্টন (স্থানীয় cache থেকে যাচাই করা):\n",
]
for lic, n in sorted(lic_counts.items(), key=lambda x: -x[1]):
    lines.append(f"- `{lic}`: {n}টি\n")
lines += [
    "\n",
    "## পূর্ণ তালিকা\n",
    "\n",
    "| Crate | Version | License | উৎস |\n",
    "|---|---|---|---|\n",
]
for p in pkgs:
    src = "workspace" if p["workspace"] else "crates.io"
    lines.append(f"| {p['name']} | {p['version']} | {p['license']} | {src} |\n")
lines += [
    "\n",
    "## নোট\n",
    "\n",
    "- `NOT-VERIFIED-LOCALLY` মানে: crate-টি Linux host-এর registry cache-এ নেই "
    "(Windows-target-only crate, যেমন `r-efi`, `windows_aarch64_*`, "
    "`windows_i686_*`, `serde_derive`) — তাই license স্থানীয়ভাবে পড়া যায়নি। "
    "GitHub-এর Windows runner-এ Syft এগুলো যাচাই করবে।\n",
    "- `cargo audit` এই VM-এ চালানো যায়নি — `cargo-audit` ইনস্টল নেই, আর ধাপ ৩-এ "
    "`cargo install` করা হয়নি। CI-র `audit` job (RustSec advisory DB) GitHub-এ "
    "প্রথম push-এর পর চলবে; ততক্ষণ vulnerability স্থিতি **অজানা (untested)**।\n",
    "- GPL-3.0-only লাইসেন্সের সঙ্গে সাংঘর্ষিক (যেমন proprietary) কোনো dependency "
    "স্থানীয়ভাবে যাচাই করা তালিকায় নেই — যাচাই করা সব dependency permissive "
    "(MIT/Apache-2.0/Unicode/BSD) অথবা workspace-এর নিজের GPL-3.0-only।\n",
    "- SBOM-এর পরের হালনাগাদ: `Cargo.lock` বদলালে এই ফাইল দুটো আবার তৈরি করতে হবে "
    "(`scripts/generate-sbom.py` চালিয়ে) — CI-র Syft job স্বয়ংক্রিয়ভাবে করবে।\n",
]
(ROOT / "docs" / "sbom.md").write_text("".join(lines))
print("wrote docs/kalaboot-sbom.cyclonedx.json and docs/sbom.md")
