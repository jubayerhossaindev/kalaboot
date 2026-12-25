# W2 রিপোর্ট — pywinauto 12-screen automation

**Worker:** W2 (Wave 1) · **তারিখ:** 2026-12-25 · **Commit/push:** করা হয়নি (coordinator-এর নির্দেশ অনুযায়ী)

## যা বানানো হয়েছে

### 1. নতুন script: `scripts/ui-screenshot-test.py` (457 লাইন, Python + pywinauto)

kalaboot.exe launch করে 12টা screen ঘুরে `ui-screenshots/` dir-এ PNG screenshot নেয়। প্রতিটা screen-এর জন্য `RESULT: <screen>=OK|SKIP|ERROR` লাইন stdout-এ ছাপে, আর শেষে `ui-screenshots/summary.txt`-এ সারাংশ লেখে।

**চালানোর নিয়ম (CI):**

```powershell
python -m pip install pywinauto
python scripts/ui-screenshot-test.py --exe target/release/kalaboot.exe --out-dir ui-screenshots
```

**প্রতিটা screen কীভাবে খোলে** (উৎস: `crates/kalaboot-windows/src/app.rs`, `dialogs.rs`, `dialogs_ext.rs`, `i18n.rs` পড়ে বের করা):

| # | Screen / file | কীভাবে খোলে |
|---|---|---|
| 01 | main — `01-main.png` | exe launch; window title `KalaBoot — Bootable USB Creator` (60s পর্যন্ত অপেক্ষা) |
| 02 | Update Policy — `02-update-policy.png` | first-run dialog (`Check for updates`) — fresh runner-এ launch-এর পরেই আসে (`dialogs_ext.set_update_check`: registry-তে `UpdateInterval` না থাকলে দেখায়)। Screenshot নিয়ে **"Check now"** বোতাম চাপা হয় — এতে settings save হয় আর update check শুরু হয় |
| 03 | Checksum — `03-checksum.png` | header-এর info বোতাম (control_id 122, `ID_INFO_BTN`) — ISO না থাকলেও dialog খোলে (`show_checksums_for_current_iso` unconditional) |
| 04 | Settings — `04-settings.png` | gear বোতাম (control_id 123, `ID_SETTINGS_BTN`) |
| 05 | About — `05-about.png` | Settings dialog-এর ভেতরে **"About KalaBoot"** বোতাম (control_id 30, `ID_SETTINGS_ABOUT`) |
| 06 | Log — `06-log.png` | floppy/save-log বোতাম (control_id 131, `ID_SAVE_LOG_BTN`) — Log dialog খোলে (`show_log`) |
| 07 | New Version — `07-new-version.png` | Update check-এর ফল: নতুন version থাকলেই `New version — KalaBoot` dialog আসে; না আসলে **SKIP** |
| 08 | Download ISO — `08-download-iso.png` | SELECT বোতামের dropdown arrow (ডান প্রান্ত থেকে ~8 px ভেতরে click; `BCN_DROPDOWN` → `start_fido_download`)। FIDO PowerShell script-এর নিজের GUI window (`title_re .*FIDO.*`) ধরা হয়; download শুরু না করে Cancel/Close দিয়ে বন্ধ করা হয় |
| 09 | Windows User Experience | **SKIP** — শুধু write flow-এ আসে (USB + Windows ISO + START চাই) |
| 10 | Wrong-disk warning | **SKIP** — write flow ছাড়া খোলে না |
| 11 | ISO verify (SHA-256) | **SKIP** — ISO select ছাড়া verify হয় না; runner-এ কোনো ISO নেই |
| 12 | Warning dialog | **SKIP** — START চাপলে আসে; disk ছাড়া নয় |

**নিরাপত্তা / সতর্কতা (script-এর ভেতরে):**

- প্রতিটা screen-এর ধাপ `try/except`-এ মোড়া — একটা screen ব্যর্থ হলে script crash করে না, `ERROR`/`SKIP` record করে পরের screen-এ যায়।
- SKIP হলে exit code 0 থাকে। শুধু main window-ই না খুললে (বা exe launch ব্যর্থ হলে) exit code 1 — সেটাই আসল failure।
- FIDO ধাপে ভুল করে SELECT-এর মূল অংশ চাপলে file picker খুলে যাবে — script সেটা ধরে (title `Open`) Escape দিয়ে বন্ধ করে SKIP করে।
- শেষে `finally`-তে app বন্ধ করা হয় (`main.close()` + `app.kill()`), যাতে CI step ঝুলে না থাকে।
- কোনো disk write, কোনো download শুরু, কোনো real-disk অপারেশন নেই — শুধু window খোলা/বন্ধ আর screenshot।

### 2. Workflow-এ যোগ: `.github/workflows/windows-gui-test.yml`

শুধু ২টি step যোগ করা হয়েছে (আর কিছু বদলানো হয়নি):

1. **`UI screenshots via pywinauto (12 screens)`** — CLI smoke test-এর পরে, GUI launch smoke test-এর আগে:
   ```yaml
   python -m pip install pywinauto
   python scripts/ui-screenshot-test.py --exe target/release/kalaboot.exe --out-dir ui-screenshots
   ```
2. **`Upload pywinauto UI screenshots`** — `if: always()` সহ, আলাদা artifact name **`kalaboot-ui-screenshots-pywinauto`**, path `ui-screenshots/`, retention 7 দিন।

**Step-এর অবস্থান কেন এখানে (গুরুত্বপূর্ণ):** pywinauto step-কে GUI launch করা step-গুলোর মধ্যে **প্রথম** হতে হবে। First-run update-policy dialog এক job-এ একবারই আসে — dismiss-এর পর registry-তে `UpdateInterval` save হয়ে যায়। pywinauto পরে চললে dialog আর আসত না। এই order-এ PowerShell screenshot step (অক্ষত আছে, লাইন 142–186) পরে চলে — তার Enter-dismiss তখন harmless no-op।

**অক্ষত রাখা হয়েছে:** আগের PowerShell screenshot step (`GUI screenshot (main window)` — launch → 8s → `gui-screenshot-01.png`, dialog dismiss → `gui-screenshot-02.png`, `kalaboot-windows-binaries` artifact-এ upload) — এক লাইনও বদলানো/মোছা হয়নি।

## যাচাইয়ের ফল (এই Linux VM-এ)

| যাচাই | ফল |
|---|---|
| `python3 -m py_compile scripts/ui-screenshot-test.py` | ✅ OK |
| YAML valid (`python3 -c "yaml.safe_load(...)"`) | ✅ OK — 14টি step ঠিক order-এ আছে (pywinauto #9, upload #10) |
| PowerShell screenshot step অক্ষত | ✅ `gui-screenshot-01.png` / `gui-screenshot-02.png` লাইনগুলো আগের মতোই আছে |
| File ownership | ✅ শুধু ২টি file ছোঁয়া হয়েছে: `scripts/ui-screenshot-test.py` (নতুন) + `.github/workflows/windows-gui-test.yml` |
| Script-এর logic | ✅ পড়ে যাচাই করা — window title, control ID, dialog trigger সব `app.rs`/`dialogs.rs`/`dialogs_ext.rs`/`i18n.rs` থেকে নেওয়া |

## যা Windows ছাড়া যাচাই করা যায়নি (সৎ সীমা)

এই Linux VM-এ **pywinauto চলে না** (Windows-only library) — তাই নিচের কিছুই এখানে চালিয়ে দেখা যায়নি; আসল execution CI-র windows-latest runner-এ হবে (পরে W9 দেখবে):

- pywinauto আসলে window খুঁজে পায় কিনা, `control_id` দিয়ে button click কাজ করে কিনা (win32 backend-এ `control_id` criterion সমর্থিত বলে ধরা হয়েছে — code পড়ে, চালিয়ে নয়)।
- `capture_as_image()` দিয়ে screenshot ঠিকমতো save হয় কিনা (ব্যর্থ হলে full-screen `ImageGrab` fallback আছে)।
- Update Policy dialog-এ **"Check now"** click করলে dialog ঠিকমতো বন্ধ হয়ে update check শুরু হয় কিনা।
- **FIDO ধাপ সবচেয়ে অনিশ্চিত:** (ক) SELECT বোতাম আসলে কখন split-button হয় — code-এ `BS_SPLITBUTTON` style বদলের জায়গা খুঁজে পাওয়া যায়নি, শুধু `BCN_DROPDOWN` handler আছে; (খ) FIDO script-এর GUI window-এর title আসলে `FIDO` দিয়ে শুরু কিনা (pbatard Fido.ps1-এর form title ধরে নেওয়া হয়েছে); (গ) background FIDO check runner-এ script URL পায় কিনা। তিনটার যেকোনোটা না মিললে ধাপটা SKIP হবে — script crash করবে না, কিন্তু screenshot আসবে না। W9-কে এই ধাপটা CI log-এ বিশেষভাবে দেখতে হবে।
- New Version dialog runner-এ আসবে কিনা — v1.0.0-ই latest হলে আসবে না (SKIP-ই expected)।
- Info বোতাম (control_id 122) ISO ছাড়া Checksum dialog খোলে কিনা — code অনুযায়ী খোলার কথা (`show_checksums_for_current_iso` unconditional), চালিয়ে দেখা হয়নি।
- About বোতামের `control_id=30` দিয়ে click — ব্যর্থ হলে title দিয়ে fallback আছে।

## Coordinator-এর জন্য নোট

- `git status`-এ `crates/kalaboot-windows/src/app.rs`-ও modified দেখায় — সেটা আমার কাজ নয়, আগের uncommitted অবস্থা (আমি ছুঁইনি)।
- Workflow diff-এ 2টি deletion দেখায় — সেটাও আগের uncommitted কাজের header-comment বদল; আমার edit শুধু লাইন যোগ করেছে।
- Budget 0 মানা হয়েছে — কোনো paid tool/action নেই (`pip install pywinauto` free, runner free tier)।
