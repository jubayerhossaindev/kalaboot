#!/usr/bin/env python3
"""KalaBoot UI screenshot automation (Windows-only, pywinauto).

KalaBoot-এর 12টা screen ঘুরে প্রতিটার screenshot নেয় — CI-র
windows-latest runner-এ চালানোর জন্য (`.github/workflows/
windows-gui-test.yml`-এর pywinauto step থেকে ডাকা হয়)।

12 screen (task-এর তালিকা + Settings — About খুলতে Settings
দিয়ে যেতে হয় বলে Settings-ও একটা screen হিসেবে ধরা হয়েছে):

    01-main.png             main window (launch-এর পর)
    02-update-policy.png    first-run "Check for updates" dialog
    03-checksum.png         Checksum dialog (header-এর info বোতাম)
    04-settings.png         Settings dialog (gear বোতাম)
    05-about.png            About dialog (Settings -> About KalaBoot)
    06-log.png              Log dialog (floppy/save-log বোতাম)
    07-new-version.png      New Version dialog (update check-এ নতুন
                            version পেলে; না পেলে SKIP)
    08-download-iso.png     FIDO download dialog (SELECT split-button-এর
                            dropdown arrow; FIDO না থাকলে SKIP)
    09-wue                 Windows User Experience — SKIP (শুধু write
                            flow-এ আসে: USB + Windows ISO + START চাই)
    10-wrong-disk-warning   SKIP (write flow ছাড়া খোলে না)
    11-iso-verify           SKIP (ISO ছাড়া SHA-256 verify হয় না;
                            runner-এ কোনো ISO নেই)
    12-warning-dialog       SKIP (START চাপলে আসে; disk ছাড়া নয়)

যে screen খোলা যায় না সেটা SKIP + log করা হয় — script crash
করে না, exit code 0 থাকে। শুধু main window-ই না খুললে (বা exe
launch-ই ব্যর্থ হলে) exit code 1 হয় — সেটাই আসল failure।

Windows-only: pywinauto Linux-এ চলে না। Linux-এ শুধু
`python3 -m py_compile` দিয়ে syntax যাচাই করা যায়; আসল run
CI-তে হয়।

Usage (CI):
    python scripts/ui-screenshot-test.py ^
        --exe target/release/kalaboot.exe --out-dir ui-screenshots

Screenshot: <out-dir>/<name>.png ; সারাংশ: <out-dir>/summary.txt
(আর stdout-এ `RESULT:` লাইন — CI log থেকে পড়া যায়)।
Theme: `--theme light|dark|system` — কোন theme-এ screenshot নেওয়া
হচ্ছে, summary.txt-এর header-এ লেখা হয় (provenance: light run-এর
screenshot-এর সঙ্গে black Figma reference মেলানো যাবে না)।
CI-তে dark run-এর আগে workflow registry-তে AppsUseLightTheme=0 সেট
করে (`.github/workflows/windows-gui-test.yml` দেখুন); script নিজে
theme বদলায় না, শুধু launch-এর সময় registry-র মানটা log করে।
"""

import argparse
import os
import sys
import time
from pathlib import Path

# pywinauto Windows-only — Linux-এ import ব্যর্থ হবে, সেটাই expected।
from pywinauto import Application, Desktop, mouse

# ---------------------------------------------------------------------------
# Window titles (English locale — CI runner-এ default English)।
# উৎস: crates/kalaboot-windows/src/i18n.rs (`t(lang, "<key>")`) আর
# app.rs-এর main window title "KalaBoot — Bootable USB Creator"।
# ---------------------------------------------------------------------------
MAIN_TITLE = "KalaBoot — Bootable USB Creator"
UPDATE_POLICY_TITLE = "Check for updates"
CHECKSUM_TITLE = "Checksum — KalaBoot"
SETTINGS_TITLE = "Settings — KalaBoot"
ABOUT_TITLE = "About KalaBoot"
LOG_TITLE = "Log — KalaBoot"
NEW_VERSION_TITLE = "New version — KalaBoot"
FIDO_TITLE_RE = r".*FIDO.*"

# Main window control IDs — উৎস: crates/kalaboot-windows/src/app.rs
# (ID_SELECT / ID_INFO_BTN / ID_SETTINGS_BTN / ID_SAVE_LOG_BTN)।
IDC_SELECT = 102
IDC_INFO_BTN = 122
IDC_SETTINGS_BTN = 123
IDC_SAVE_LOG_BTN = 131
# Settings dialog-এর About বোতাম — উৎস: dialogs.rs (ID_SETTINGS_ABOUT)।
IDC_SETTINGS_ABOUT = 30


class Recorder:
    """প্রতিটা screen-এর ফলাফল (OK / SKIP / ERROR) জমা রাখে।"""

    def __init__(self, out_dir: Path, theme: str = "system"):
        self.out_dir = out_dir
        self.theme = theme
        self.results = []  # (screen, status, detail)

    def record(self, screen: str, status: str, detail: str = "") -> None:
        self.results.append((screen, status, detail))
        line = f"RESULT: {screen}={status}" + (f" ({detail})" if detail else "")
        print(line, flush=True)

    def write_summary(self) -> Path:
        summary = self.out_dir / "summary.txt"
        lines = [
            "KalaBoot UI screenshot run — summary",
            f"Theme: {self.theme}",
            "",
        ]
        for screen, status, detail in self.results:
            lines.append(f"{status:5} {screen}" + (f" — {detail}" if detail else ""))
        ok = sum(1 for _, s, _ in self.results if s == "OK")
        skipped = sum(1 for _, s, _ in self.results if s == "SKIP")
        failed = sum(1 for _, s, _ in self.results if s == "ERROR")
        lines += ["", f"OK={ok} SKIP={skipped} ERROR={failed}"]
        summary.write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"Summary written: {summary}", flush=True)
        return summary


def log(msg: str) -> None:
    print(f"[{time.strftime('%H:%M:%S')}] {msg}", flush=True)


def log_os_theme() -> None:
    """Launch-এর সময় OS theme registry-র মান log করা (provenance)।

    App (`app.rs::os_is_dark`) প্রতিবার launch-এ
    `HKCU\\...\\Themes\\Personalize\\AppsUseLightTheme` সরাসরি পড়ে —
    তাই এই মানটাই ঠিক করে app light না dark-এ খুলবে। Windows-এ না
    চললে (Linux-এ py_compile) কিছুই করা হয় না।
    """
    try:
        import winreg

        with winreg.OpenKey(
            winreg.HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        ) as key:
            apps, _ = winreg.QueryValueEx(key, "AppsUseLightTheme")
            try:
                system, _ = winreg.QueryValueEx(key, "SystemUsesLightTheme")
            except OSError:
                system = "?"
            log(
                f"OS theme registry: AppsUseLightTheme={apps} "
                f"(0=dark, 1=light), SystemUsesLightTheme={system}"
            )
    except Exception as exc:  # noqa: BLE001 — non-Windows / key missing
        log(f"OS theme registry read skipped ({exc})")


def find_window(title=None, title_re=None, timeout=10):
    """Top-level window খোঁজে; না পেলে None (exception নয়)।"""
    desktop = Desktop(backend="win32")
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            if title is not None:
                win = desktop.window(title=title)
            else:
                win = desktop.window(title_re=title_re)
            if win.exists(timeout=1):
                return win
        except Exception:
            pass
        time.sleep(1)
    return None


def window_gone(win, timeout=10) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            if not win.exists(timeout=1):
                return True
        except Exception:
            return True
        time.sleep(0.5)
    return False


def screenshot(win, path: Path) -> bool:
    """Window-এর screenshot PNG হিসেবে save করে; ব্যর্থ হলে পুরো
    screen grab করে (Pillow ImageGrab) — খালি হাতে ফেরে না।"""
    try:
        win.set_focus()
        time.sleep(0.5)
        img = win.capture_as_image()
        img.save(path, "PNG")
        log(f"Screenshot saved: {path} ({path.stat().st_size} bytes)")
        return True
    except Exception as exc:  # noqa: BLE001 — fallback-এ যাওয়া
        log(f"Window capture failed ({exc}); trying full-screen grab")
    try:
        from PIL import ImageGrab

        img = ImageGrab.grab()
        img.save(path, "PNG")
        log(f"Full-screen screenshot saved: {path}")
        return True
    except Exception as exc:  # noqa: BLE001
        log(f"ERROR: screenshot failed for {path}: {exc}")
        return False


def close_dialog(win, name: str) -> bool:
    """Dialog বন্ধ করে: প্রথমে Escape, তারপর .close(), শেষে Alt+F4।
    কোনোভাবেই exception ছোড়ে না।"""
    try:
        win.set_focus()
        win.type_keys("{ESC}")
    except Exception as exc:  # noqa: BLE001
        log(f"{name}: ESC failed ({exc})")
    if window_gone(win, timeout=5):
        return True
    try:
        win.close()
    except Exception as exc:  # noqa: BLE001
        log(f"{name}: close() failed ({exc})")
    if window_gone(win, timeout=5):
        return True
    try:
        win.set_focus()
        win.type_keys("%{F4}")
    except Exception as exc:  # noqa: BLE001
        log(f"{name}: Alt+F4 failed ({exc})")
    return window_gone(win, timeout=5)


def click_control(main, control_id: int, name: str, timeout=15) -> bool:
    """Main window-এর control (control_id দিয়ে) click করে।"""
    try:
        ctl = main.child_window(control_id=control_id)
        ctl.wait("enabled visible ready", timeout=timeout)
        ctl.click_input()
        log(f"Clicked {name} (control_id={control_id})")
        return True
    except Exception as exc:  # noqa: BLE001
        log(f"ERROR: could not click {name} (control_id={control_id}): {exc}")
        return False


def click_button_by_title(parent, title: str, name: str, timeout=10) -> bool:
    """Dialog-এর ভেতরে title দিয়ে Button খুঁজে click করে।"""
    try:
        btn = parent.child_window(title=title, class_name="Button")
        btn.wait("enabled visible ready", timeout=timeout)
        btn.click_input()
        log(f"Clicked {name} button ('{title}')")
        return True
    except Exception as exc:  # noqa: BLE001
        log(f"ERROR: could not click {name} ('{title}'): {exc}")
        return False


def capture_dialog(rec: Recorder, title, filename: str, screen: str,
                   main, opener, timeout=15) -> bool:
    """opener() চালিয়ে title-এর dialog-এর জন্য অপেক্ষা করে, screenshot
    নিয়ে বন্ধ করে। dialog না খুললে SKIP record করে, False ফেরায়।"""
    opener()
    dlg = find_window(title=title, timeout=timeout)
    if dlg is None:
        rec.record(screen, "SKIP", "dialog did not appear")
        return False
    ok = screenshot(dlg, rec.out_dir / filename)
    closed = close_dialog(dlg, screen)
    if not closed:
        log(f"WARNING: {screen} dialog did not close; continuing anyway")
    if ok:
        rec.record(screen, "OK", filename)
    else:
        rec.record(screen, "ERROR", f"screenshot failed ({filename})")
    # Main window এখনো বেঁচে আছে কিনা দেখা।
    try:
        if not main.exists(timeout=2):
            log("WARNING: main window is gone after closing dialog")
    except Exception:
        pass
    time.sleep(1)
    return ok


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", default=os.environ.get(
        "KALABOOT_EXE", "target/release/kalaboot.exe"),
        help="kalaboot.exe-এর path (default: target/release/kalaboot.exe)")
    parser.add_argument("--out-dir", default="ui-screenshots",
                        help="screenshot dir (default: ui-screenshots)")
    parser.add_argument("--theme", default="system",
                        choices=["light", "dark", "system"],
                        help="কোন theme-এ screenshot নেওয়া হচ্ছে — শুধু "
                        "summary.txt-এ লেখা হয়, theme বদলায় না "
                        "(default: system)")
    args = parser.parse_args()

    exe = Path(args.exe)
    if not exe.is_file():
        print(f"ERROR: exe not found: {exe}", file=sys.stderr)
        return 2
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    rec = Recorder(out_dir, theme=args.theme)
    log(f"Screenshot theme (label): {args.theme}")
    log_os_theme()

    app = Application(backend="win32")
    try:
        log(f"Starting {exe} ...")
        app.start(str(exe.resolve()), timeout=30)
    except Exception as exc:  # noqa: BLE001
        print(f"ERROR: failed to launch {exe}: {exc}", file=sys.stderr)
        return 1

    # -- 01-main: main window-এর জন্য অপেক্ষা -------------------------
    main = find_window(title=MAIN_TITLE, timeout=60)
    if main is None:
        print("ERROR: main window did not appear within 60s",
              file=sys.stderr)
        try:
            app.kill()
        except Exception:
            pass
        rec.record("01-main", "ERROR", "main window never appeared")
        rec.write_summary()
        return 1

    try:
        # -- 02-update-policy: first-run dialog ---------------------
        # Fresh runner-এ (registry-তে UpdateInterval save হয়নি) launch-এর
        # পরেই "Check for updates" dialog আসে (dialogs_ext.set_update_check)।
        # Screenshot নিয়ে "Check now" চাপা হয় — এতে update check শুরু
        # হয়, আর নতুন version থাকলে New Version dialog আসার সুযোগ পায়।
        policy = find_window(title=UPDATE_POLICY_TITLE, timeout=20)
        if policy is not None:
            if screenshot(policy, out_dir / "02-update-policy.png"):
                rec.record("02-update-policy", "OK", "02-update-policy.png")
            else:
                rec.record("02-update-policy", "ERROR", "screenshot failed")
            if not click_button_by_title(policy, "Check now",
                                         "update-policy Check now"):
                # "Check now" না পেলে Escape দিয়ে বন্ধ (settings save
                # হবে না, কিন্তু app চলবে)।
                close_dialog(policy, "02-update-policy")
            window_gone(policy, timeout=10)
            # -- 07-new-version: update check-এর ফল ----------------
            # Check শেষে নতুন version থাকলেই dialog আসে; v1.0.0-ই latest
            # হলে কিছুই আসবে না — সেটা SKIP, failure নয়।
            newver = find_window(title=NEW_VERSION_TITLE, timeout=60)
            if newver is not None:
                if screenshot(newver, out_dir / "07-new-version.png"):
                    rec.record("07-new-version", "OK", "07-new-version.png")
                else:
                    rec.record("07-new-version", "ERROR", "screenshot failed")
                close_dialog(newver, "07-new-version")
            else:
                rec.record("07-new-version", "SKIP",
                           "no newer version (update check: up to date)")
        else:
            rec.record("02-update-policy", "SKIP",
                       "not first run (update settings already saved)")
            rec.record("07-new-version", "SKIP",
                       "update check not triggered (no first-run dialog)")

        # Main window সামনে এনে screenshot।
        try:
            main.set_focus()
        except Exception:
            pass
        time.sleep(1)
        if screenshot(main, out_dir / "01-main.png"):
            rec.record("01-main", "OK", "01-main.png")
        else:
            rec.record("01-main", "ERROR", "screenshot failed")

        # -- 03-checksum: header-এর info বোতাম ----------------------
        # ID_INFO_BTN চাপলে show_checksums_for_current_iso() চলে — ISO
        # না থাকলেও Checksum dialog খোলে (খালি hash-সহ)।
        capture_dialog(
            rec, CHECKSUM_TITLE, "03-checksum.png", "03-checksum", main,
            lambda: click_control(main, IDC_INFO_BTN, "info button"))

        # -- 04-settings + 05-about ---------------------------------
        # Settings gear -> Settings dialog; তার ভেতরের "About KalaBoot"
        # বোতাম -> About dialog।
        settings = None
        if click_control(main, IDC_SETTINGS_BTN, "settings button"):
            settings = find_window(title=SETTINGS_TITLE, timeout=15)
        if settings is not None:
            if screenshot(settings, out_dir / "04-settings.png"):
                rec.record("04-settings", "OK", "04-settings.png")
            else:
                rec.record("04-settings", "ERROR", "screenshot failed")
            about_opened = False
            try:
                btn = settings.child_window(control_id=IDC_SETTINGS_ABOUT)
                btn.wait("enabled visible ready", timeout=10)
                btn.click_input()
                about_opened = True
            except Exception as exc:  # noqa: BLE001
                log(f"About via control_id failed ({exc}); trying title")
                about_opened = click_button_by_title(
                    settings, ABOUT_TITLE, "About KalaBoot")
            if about_opened:
                about = find_window(title=ABOUT_TITLE, timeout=15)
                if about is not None:
                    if screenshot(about, out_dir / "05-about.png"):
                        rec.record("05-about", "OK", "05-about.png")
                    else:
                        rec.record("05-about", "ERROR", "screenshot failed")
                    close_dialog(about, "05-about")
                else:
                    rec.record("05-about", "SKIP",
                               "About dialog did not appear")
            else:
                rec.record("05-about", "SKIP",
                           "About button not clickable")
            close_dialog(settings, "04-settings")
        else:
            rec.record("04-settings", "SKIP", "Settings dialog did not open")
            rec.record("05-about", "SKIP",
                       "Settings dialog did not open (About lives inside it)")

        # -- 06-log: save-log (floppy) বোতাম ------------------------
        # ID_SAVE_LOG_BTN চাপলে Log dialog খোলে (dialogs.rs show_log)।
        capture_dialog(
            rec, LOG_TITLE, "06-log.png", "06-log", main,
            lambda: click_control(main, IDC_SAVE_LOG_BTN, "save-log button"))

        # -- 08-download-iso: FIDO ----------------------------------
        # SELECT split-button-এর dropdown arrow (BCN_DROPDOWN) FIDO
        # download শুরু করে — কিন্তু শুধু যখন background FIDO check
        # script URL পেয়েছে (fido_url set)। Arrow-এর জায়গা: SELECT
        # বোতামের ডান প্রান্ত থেকে ~8 px ভেতরে।
        # সতর্কতা: বোতাম split না হলে ওই click file picker খুলে দেবে —
        # সেক্ষেত্রে Escape দিয়ে বন্ধ করে SKIP করা হয়।
        try:
            select = main.child_window(control_id=IDC_SELECT)
            select.wait("enabled visible ready", timeout=15)
            rect = select.rectangle()
            arrow_x = rect.right - 8
            arrow_y = rect.top + (rect.height() // 2)
            log(f"Clicking SELECT dropdown arrow at ({arrow_x}, {arrow_y})")
            mouse.click(coords=(arrow_x, arrow_y))
            time.sleep(3)
            # ভুল করে file picker খুললো কিনা দেখা।
            picker = find_window(title_re=r"^(Open|Select a file)",
                                 timeout=3)
            if picker is not None:
                log("File picker opened instead of FIDO — closing it")
                close_dialog(picker, "file-picker")
                rec.record("08-download-iso", "SKIP",
                           "SELECT is not a split button yet / "
                           "FIDO URL not found")
            else:
                # FIDO PowerShell script download + run হতে সময় লাগে।
                fido = find_window(title_re=FIDO_TITLE_RE, timeout=90)
                if fido is not None:
                    if screenshot(fido, out_dir / "08-download-iso.png"):
                        rec.record("08-download-iso", "OK",
                                   "08-download-iso.png")
                    else:
                        rec.record("08-download-iso", "ERROR",
                                   "screenshot failed")
                    # Download শুরু না করে বন্ধ করা হয় (Cancel/Close)।
                    if not close_dialog(fido, "08-download-iso"):
                        log("WARNING: FIDO window did not close")
                else:
                    rec.record("08-download-iso", "SKIP",
                               "FIDO window did not appear "
                               "(no script URL / check still running)")
        except Exception as exc:  # noqa: BLE001
            rec.record("08-download-iso", "ERROR", f"exception: {exc}")

        # -- SKIP (design-অনুযায়ী খোলা যায় না) --------------------
        # এগুলো শুধু write flow-তে আসে — runner-এ USB disk / ISO নেই,
        # আর real-disk write CI-তে নিষিদ্ধ। তাই screenshot অসম্ভব;
        # SKIP-ই সঠিক ফল।
        rec.record("09-wue", "SKIP",
                   "only in write flow (needs USB + Windows ISO + START)")
        rec.record("10-wrong-disk-warning", "SKIP",
                   "only in write flow (needs a disk selected)")
        rec.record("11-iso-verify", "SKIP",
                   "needs an ISO selected (no ISO on the runner)")
        rec.record("12-warning-dialog", "SKIP",
                   "shown on START click (needs a disk selected)")
    finally:
        # App বন্ধ করা — CI step ঝুলে না থাকে।
        try:
            if main is not None and main.exists(timeout=2):
                main.close()
                time.sleep(2)
        except Exception:
            pass
        try:
            app.kill()
        except Exception:
            pass
        log("kalaboot.exe stopped.")

    rec.write_summary()
    failed = sum(1 for _, s, _ in rec.results if s == "ERROR")
    if failed:
        print(f"ERROR: {failed} screen(s) failed", file=sys.stderr)
        return 1
    print("UI screenshot run finished (some screens may be SKIP).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
