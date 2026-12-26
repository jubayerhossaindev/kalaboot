#!/usr/bin/env python3
"""KalaBoot UI pixel-diff comparison script (Wave 1, worker W3).

CI screenshot (আসল app window) বনাম Figma reference PNG-এর pixel-by-pixel
তুলনা করে। শুধু Python standard library + Pillow ব্যবহার করে।

Usage:
    python3 scripts/ui-compare.py --screenshot shot.png --reference ref.png \
        [--spec regions.json] [--threshold 10] [--tolerance 1.0] \
        [--json-out out.json] [--md-out out.md] [--diff-out diff.png] \
        [--theme dark] [--reference-theme black] [--commit abc1234]

Same-theme তুলনা: screenshot আর reference একই theme-এর হতে হবে —
নইলে diff-এর বেশিরভাগটাই theme inversion হয় (W10: raw 97%+)।
`--theme` = screenshot-এর theme (light/dark/system),
`--reference-theme` = reference-এর theme; না দিলে reference PNG-এর
পাশের `spec.json`-এর `theme_captured` থেকে নেওয়া হয়
(docs/ui-reference/spec.json: black)। দুটো জানা থাকলে আর না মিললে
রিপোর্টে THEME MISMATCH warning লেখা হয় (exit code বদলায় না —
cross-theme diagnostic diff-ও মাঝে মাঝে দরকার হয়)।
প্রতিটা রিপোর্টে (JSON + Markdown) commit hash থাকে: `--commit`
না দিলে `git rev-parse --short HEAD` থেকে নেওয়া হয়।

Exit codes:
    0  MATCH  (diff% <= tolerance)
    1  DIFF   (diff% > tolerance — তুলনা সফল, কিন্তু গরমিল আছে)
    2  ERROR  (missing file, size mismatch, খালি/কালো screenshot, ইত্যাদি)
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

from PIL import Image

# Reference window size (Figma, 100% DPI): 422 x 719 px.
REF_WIDTH = 422
REF_HEIGHT = 719
REF_ASPECT = REF_WIDTH / REF_HEIGHT

DEFAULT_THRESHOLD = 10      # per-channel abs difference above this = differing pixel
DEFAULT_TOLERANCE = 1.0     # overall diff% at/below this = MATCH
MIN_WINDOW_FRACTION = 0.5   # detected window must cover >= 50% of reference size
ASPECT_TOLERANCE = 0.15     # detected window aspect must be within 15% of reference
BLACK_STDDEV_MAX = 2.0      # below this stddev a dark image counts as blank/black
BLACK_MEAN_MAX = 8          # mean channel value below this = (near-)black


class CompareError(Exception):
    """Clean, user-facing error (exit code 2)."""


def load_image(path: Path, label: str) -> Image.Image:
    if not path.exists():
        raise CompareError(f"{label} ফাইল পাওয়া যায়নি: {path}")
    try:
        img = Image.open(path)
        img.load()
    except Exception as exc:  # corrupt / unsupported file
        raise CompareError(f"{label} ফাইল খোলা যায়নি ({path}): {exc}") from exc
    if img.mode not in ("RGB", "RGBA", "L", "LA", "P"):
        raise CompareError(f"{label} অসমর্থিত image mode: {img.mode} ({path})")
    return img.convert("RGB")


def check_not_blank(img: Image.Image, label: str) -> None:
    """খালি/একরঙা/কালো screenshot ধরা — crash না করে স্পষ্ট error।"""
    small = img.resize((64, 64))
    px = list(small.getdata())
    n = len(px)
    means = [sum(c[i] for c in px) / n for i in range(3)]
    var = sum(
        sum((c[i] - means[i]) ** 2 for i in range(3)) for c in px
    ) / (n * 3)
    stddev = var ** 0.5
    if stddev <= BLACK_STDDEV_MAX:
        if max(means) <= BLACK_MEAN_MAX:
            raise CompareError(
                f"{label} প্রায় সম্পূর্ণ কালো/খালি মনে হচ্ছে "
                f"(mean RGB {[round(m, 1) for m in means]}, stddev {stddev:.2f}) — "
                "screenshot ঠিকমতো তোলা হয়নি।"
            )
        raise CompareError(
            f"{label} প্রায় সম্পূর্ণ একরঙা মনে হচ্ছে "
            f"(mean RGB {[round(m, 1) for m in means]}, stddev {stddev:.2f}) — "
            "screenshot-এ window দেখা যাচ্ছে না।"
        )


def find_window_rect(img: Image.Image) -> tuple[int, int, int, int] | None:
    """বড় screenshot থেকে app window-এর rect খোঁজা।

    Desktop background = চার কোণের সবচেয়ে common রং ধরে, সেই রং থেকে
    আলাদা pixel-গুলোর bounding box-ই window। Aspect/size যাচাই করে
    ভুল detection বাতিল করা হয়।
    """
    w, h = img.size
    corners = [
        img.getpixel((0, 0)),
        img.getpixel((w - 1, 0)),
        img.getpixel((0, h - 1)),
        img.getpixel((w - 1, h - 1)),
    ]
    bg = max(set(corners), key=corners.count)

    # Downscale for speed; work on a coarse mask, then refine on full res.
    scale = max(1, min(w, h) // 400)
    small = img.resize((w // scale, h // scale))
    spx = small.load()
    sw, sh = small.size
    min_x, min_y, max_x, max_y = sw, sh, -1, -1
    for y in range(sh):
        for x in range(sw):
            r, g, b = spx[x, y]
            if abs(r - bg[0]) > 10 or abs(g - bg[1]) > 10 or abs(b - bg[2]) > 10:
                if x < min_x:
                    min_x = x
                if x > max_x:
                    max_x = x
                if y < min_y:
                    min_y = y
                if y > max_y:
                    max_y = y
    if max_x < 0:
        return None  # background ছাড়া কিছুই নেই
    x0, y0 = min_x * scale, min_y * scale
    x1, y1 = min((max_x + 1) * scale, w), min((max_y + 1) * scale, h)

    # Coarse mask scale-এর rounding-এ rect ১-২ px বড়/ছোট হতে পারে —
    # চার edge full resolution-এ refine করা হয়, যাতে crop pixel-perfect হয়।
    px = img.load()

    def differs(p):
        return abs(p[0] - bg[0]) > 10 or abs(p[1] - bg[1]) > 10 or abs(p[2] - bg[2]) > 10

    def col_has_diff(x):
        return any(differs(px[x, y]) for y in range(y0, y1))

    def row_has_diff(y):
        return any(differs(px[x, y]) for x in range(x0, x1))

    pad = 2 * scale
    for x in range(max(0, x0 - pad), min(w, x0 + pad + 1)):
        if col_has_diff(x):
            x0 = x
            break
    for x in range(min(w - 1, x1 + pad - 1), max(0, x1 - pad - 1), -1):
        if col_has_diff(x):
            x1 = x + 1
            break
    for y in range(max(0, y0 - pad), min(h, y0 + pad + 1)):
        if row_has_diff(y):
            y0 = y
            break
    for y in range(min(h - 1, y1 + pad - 1), max(0, y1 - pad - 1), -1):
        if row_has_diff(y):
            y1 = y + 1
            break

    bw, bh = x1 - x0, y1 - y0
    if bw < REF_WIDTH * MIN_WINDOW_FRACTION or bh < REF_HEIGHT * MIN_WINDOW_FRACTION:
        return None
    if abs((bw / bh) / REF_ASPECT - 1.0) > ASPECT_TOLERANCE:
        return None
    return (x0, y0, x1, y1)


def align_screenshot(img: Image.Image, ref_size: tuple[int, int]) -> Image.Image:
    """Screenshot-কে reference size-এ align/scale করা।

    - Reference size-এর সমান হলে: যেমন আছে তেমন।
    - বড় হলে: window rect খুঁজে crop করে reference size-এ scale।
    - ছোট হলে: clean error (upscale করে ভুল diff দেখানো হবে না)।
    """
    rw, rh = ref_size
    w, h = img.size
    if (w, h) == (rw, rh):
        return img
    if w < rw or h < rh:
        raise CompareError(
            f"Size mismatch: screenshot {w}x{h} reference {rw}x{rh}-এর চেয়ে ছোট — "
            "window পুরো ধরা পড়েনি, ছোট screenshot upscale করা হয় না।"
        )
    rect = find_window_rect(img)
    if rect is None:
        raise CompareError(
            f"Size mismatch: screenshot {w}x{h} থেকে app window খুঁজে পাওয়া যায়নি "
            f"(reference {rw}x{rh}, aspect ~{REF_ASPECT:.2f}) — "
            "screenshot-এ window স্পষ্টভাবে দেখা যাচ্ছে কি না দেখুন।"
        )
    cropped = img.crop(rect)
    if cropped.size != (rw, rh):
        cropped = cropped.resize((rw, rh), Image.LANCZOS)
    return cropped


def pixel_diff(a: Image.Image, b: Image.Image, threshold: int):
    """Per-channel abs diff > threshold হলে pixel গরমিল।

    Returns: (diff_fraction, diff_mask_bytes) — mask-এ 1 = গরমিল pixel।
    """
    if a.size != b.size:
        raise CompareError(f"Internal size mismatch: {a.size} vs {b.size}")
    pa = a.tobytes()
    pb = b.tobytes()
    total = a.size[0] * a.size[1]
    mask = bytearray(total)
    diff_count = 0
    for i in range(total):
        o = i * 3
        if (
            abs(pa[o] - pb[o]) > threshold
            or abs(pa[o + 1] - pb[o + 1]) > threshold
            or abs(pa[o + 2] - pb[o + 2]) > threshold
        ):
            mask[i] = 1
            diff_count += 1
    return diff_count / total, bytes(mask)


def region_diff(
    mask: bytes, size: tuple[int, int], regions: list[dict]
) -> list[dict]:
    """প্রতিটি region-এর ভেতরে গরমিল pixel-এর %। Rect reference coordinate-এ।"""
    w, h = size
    out = []
    for reg in regions:
        name = reg.get("name", "unnamed")
        try:
            x, y, rw, rh = (int(v) for v in reg["rect"])
        except (KeyError, TypeError, ValueError):
            out.append({"name": name, "error": "rect ভুল format-এ আছে ([x, y, w, h] চাই)"})
            continue
        x0, y0 = max(0, x), max(0, y)
        x1, y1 = min(w, x + rw), min(h, y + rh)
        if x1 <= x0 or y1 <= y0:
            out.append({"name": name, "error": "rect reference-এর বাইরে"})
            continue
        total = (x1 - x0) * (y1 - y0)
        count = 0
        for yy in range(y0, y1):
            base = yy * w
            count += sum(mask[base + x0 : base + x1])
        out.append(
            {
                "name": name,
                "rect": [x, y, rw, rh],
                "pixels": total,
                "diff_pixels": count,
                "diff_pct": round(count / total * 100, 2),
            }
        )
    return out


def make_diff_image(shot: Image.Image, mask: bytes) -> Image.Image:
    """গরমিল pixel লাল (255,0,0) দিয়ে mark করা image।"""
    out = shot.copy()
    px = out.load()
    w, h = out.size
    for y in range(h):
        base = y * w
        for x in range(w):
            if mask[base + x]:
                px[x, y] = (255, 0, 0)
    return out


def load_spec(spec_path: Path | None) -> list[dict]:
    if spec_path is None:
        return []
    if not spec_path.exists():
        raise CompareError(f"Spec ফাইল পাওয়া যায়নি: {spec_path}")
    try:
        data = json.loads(spec_path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError) as exc:
        raise CompareError(f"Spec ফাইল পড়া যায়নি ({spec_path}): {exc}") from exc
    regions = data.get("regions", []) if isinstance(data, dict) else data
    if not isinstance(regions, list):
        raise CompareError("Spec-এ 'regions' list থাকতে হবে")
    return regions


def find_default_reference(screenshot: Path) -> Path:
    """--reference না দিলে docs/ui-reference/ থেকে screenshot নামে খোঁজা।"""
    repo_root = Path(__file__).resolve().parent.parent
    ref_dir = repo_root / "docs" / "ui-reference"
    candidates = [
        ref_dir / screenshot.name,
        ref_dir / (screenshot.stem + ".png"),
    ]
    for cand in candidates:
        if cand.exists():
            return cand
    available = sorted(p.name for p in ref_dir.glob("*.png")) if ref_dir.is_dir() else []
    hint = (
        f"docs/ui-reference/-এ আছে: {', '.join(available)}"
        if available
        else "docs/ui-reference/ ডিরেক্টরি খালি/নেই — Figma reference PNG এখনো যোগ হয়নি"
    )
    raise CompareError(
        f"--reference দেওয়া হয়নি, আর {screenshot.name}-এর মিল খুঁজে পাওয়া যায়নি। {hint}"
    )


def detect_commit(explicit: str | None) -> str:
    """রিপোর্টের commit hash: --commit না দিলে git থেকে (best-effort)।"""
    if explicit:
        return explicit
    try:
        out = subprocess.run(
            ["git", "rev-parse", "--short", "HEAD"],
            capture_output=True,
            text=True,
            timeout=10,
            check=False,
        )
        if out.returncode == 0 and out.stdout.strip():
            return out.stdout.strip()
    except Exception:  # noqa: BLE001 — git নেই / timeout: unknown-ই ঠিক
        pass
    return "unknown"


def detect_reference_theme(explicit: str | None, ref_path: Path) -> str:
    """Reference-এর theme: --reference-theme না দিলে reference PNG-এর
    পাশের spec.json-এর `theme_captured` থেকে (docs/ui-reference-এর
    ক্ষেত্রে `black`); না পেলে `unknown`।"""
    if explicit:
        return explicit
    spec_path = ref_path.parent / "spec.json"
    try:
        data = json.loads(spec_path.read_text(encoding="utf-8"))
        theme = data.get("theme_captured") if isinstance(data, dict) else None
        if isinstance(theme, str) and theme.strip():
            return theme.strip().lower()
    except (OSError, json.JSONDecodeError, ValueError):
        pass
    return "unknown"


def render_markdown(result: dict) -> str:
    lines = [
        "# UI Compare Report",
        "",
        f"- Commit: `{result['commit']}`",
        f"- Screenshot: `{result['screenshot']}` ({result['screenshot_size'][0]}x{result['screenshot_size'][1]})",
        f"- Reference: `{result['reference']}` ({result['reference_size'][0]}x{result['reference_size'][1]})",
        f"- Screenshot theme: {result['screenshot_theme']} | "
        f"Reference theme: {result['reference_theme']} | "
        f"Theme match: {result['theme_match']}",
        f"- Threshold (per-channel): {result['threshold']}",
        f"- Tolerance: {result['tolerance_pct']}%",
        "",
        f"## Verdict: {result['verdict']}",
        "",
        f"Overall diff: **{result['diff_pct']}%** "
        f"({result['diff_pixels']} / {result['total_pixels']} pixels)",
        "",
    ]
    if result["regions"]:
        lines += [
            "## Per-region diff",
            "",
            "| Region | Rect (x, y, w, h) | Pixels | Diff | Diff % |",
            "|---|---|---|---|---|",
        ]
        for r in result["regions"]:
            if "error" in r:
                lines.append(f"| {r['name']} | — | — | — | {r['error']} |")
            else:
                lines.append(
                    f"| {r['name']} | {r['rect']} | {r['pixels']} | "
                    f"{r['diff_pixels']} | {r['diff_pct']}% |"
                )
        lines.append("")
    if result.get("diff_image"):
        lines.append(f"Diff image: `{result['diff_image']}` (লাল = গরমিল pixel)")
        lines.append("")
    if result.get("notes"):
        lines.append("## Notes")
        lines += [f"- {n}" for n in result["notes"]]
        lines.append("")
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(
        description="CI screenshot বনাম Figma reference PNG pixel-diff তুলনা।"
    )
    ap.add_argument("--screenshot", required=True, help="CI screenshot PNG path")
    ap.add_argument(
        "--reference",
        help="Figma reference PNG path (না দিলে docs/ui-reference/ থেকে খোঁজা হয়)",
    )
    ap.add_argument(
        "--spec",
        help="Regions/spec JSON path: {\"regions\": [{\"name\": ..., \"rect\": [x,y,w,h]}]}",
    )
    ap.add_argument(
        "--threshold",
        type=int,
        default=DEFAULT_THRESHOLD,
        help=f"per-channel abs diff threshold (default {DEFAULT_THRESHOLD})",
    )
    ap.add_argument(
        "--tolerance",
        type=float,
        default=DEFAULT_TOLERANCE,
        help=f"MATCH হতে সর্বোচ্চ diff%% (default {DEFAULT_TOLERANCE})",
    )
    ap.add_argument("--json-out", help="JSON রিপোর্ট path")
    ap.add_argument("--md-out", help="Markdown রিপোর্ট path")
    ap.add_argument("--diff-out", help="Diff image (লাল mark) PNG path")
    ap.add_argument(
        "--theme",
        choices=["light", "dark", "black", "white", "system", "unknown"],
        default="unknown",
        help="screenshot-এর theme (CI-তে ui-screenshots-light=light, "
        "ui-screenshots-dark=dark; Figma black reference-এর সঙ্গে "
        "মেলাতে dark/black দিন)",
    )
    ap.add_argument(
        "--reference-theme",
        choices=["light", "dark", "black", "white", "system", "unknown"],
        default=None,
        help="reference PNG-এর theme (না দিলে reference-এর পাশের "
        "spec.json-এর theme_captured থেকে নেওয়া হয়)",
    )
    ap.add_argument(
        "--commit",
        default=None,
        help="রিপোর্টে লেখার commit hash (default: git rev-parse --short HEAD)",
    )
    args = ap.parse_args(argv)

    try:
        if args.threshold < 0 or args.threshold > 255:
            raise CompareError("--threshold 0–255 এর মধ্যে হতে হবে")
        if args.tolerance < 0 or args.tolerance > 100:
            raise CompareError("--tolerance 0–100 এর মধ্যে হতে হবে")

        shot_path = Path(args.screenshot)
        ref_path = (
            Path(args.reference)
            if args.reference
            else find_default_reference(shot_path)
        )
        regions = load_spec(Path(args.spec) if args.spec else None)

        shot_raw = load_image(shot_path, "Screenshot")
        check_not_blank(shot_raw, "Screenshot")
        ref = load_image(ref_path, "Reference")
        check_not_blank(ref, "Reference")

        # Theme pair: dark/black একই জিনিস (app-এর Black mode = Figma
        # black reference), light/white-ও তাই। `system` মানে runner-এর
        # OS theme — তুলনার সময় তা light/dark-এর কোনটা তা জানা যায় না,
        # তাই mismatch যাচাইয়ে `system` গোনা হয় না।
        theme_alias = {"black": "dark", "white": "light"}
        shot_theme = theme_alias.get(args.theme, args.theme)
        ref_theme_raw = detect_reference_theme(args.reference_theme, ref_path)
        ref_theme = theme_alias.get(ref_theme_raw, ref_theme_raw)
        theme_match: bool | None = None
        if shot_theme not in ("unknown", "system") and ref_theme != "unknown":
            theme_match = shot_theme == ref_theme

        notes: list[str] = []
        if theme_match is False:
            notes.append(
                f"THEME MISMATCH: screenshot theme '{args.theme}' বনাম "
                f"reference theme '{ref_theme_raw}' — diff-এর বেশিরভাগই "
                "theme inversion হতে পারে; matching-theme pair দিয়ে "
                "আবার তুলনা করুন (dark screenshot বনাম black reference, "
                "বা light screenshot বনাম white reference)。"
            )
        if ref.size != (REF_WIDTH, REF_HEIGHT):
            notes.append(
                f"Reference size {ref.size[0]}x{ref.size[1]} — "
                f"ধরা 422x719 নয়; reference-এর নিজের size-কেই target ধরা হয়েছে।"
            )
        shot = align_screenshot(shot_raw, ref.size)
        if shot_raw.size != ref.size:
            notes.append(
                f"Screenshot {shot_raw.size[0]}x{shot_raw.size[1]} থেকে "
                f"window align করে {ref.size[0]}x{ref.size[1]} করা হয়েছে।"
            )

        diff_frac, mask = pixel_diff(shot, ref, args.threshold)
        diff_pct = round(diff_frac * 100, 2)
        total = ref.size[0] * ref.size[1]
        diff_pixels = int(round(diff_frac * total))
        verdict = "MATCH" if diff_pct <= args.tolerance else "DIFF"
        region_results = region_diff(mask, ref.size, regions)

        result = {
            "verdict": verdict,
            "diff_pct": diff_pct,
            "diff_pixels": diff_pixels,
            "total_pixels": total,
            "threshold": args.threshold,
            "tolerance_pct": args.tolerance,
            "commit": detect_commit(args.commit),
            "screenshot": str(shot_path),
            "screenshot_size": list(shot_raw.size),
            "screenshot_theme": args.theme,
            "reference": str(ref_path),
            "reference_size": list(ref.size),
            "reference_theme": ref_theme_raw,
            "theme_match": theme_match,
            "regions": region_results,
            "notes": notes,
        }

        if args.diff_out:
            diff_img = make_diff_image(shot, mask)
            diff_img.save(args.diff_out)
            result["diff_image"] = str(args.diff_out)

        if args.json_out:
            Path(args.json_out).write_text(
                json.dumps(result, indent=2, ensure_ascii=False) + "\n",
                encoding="utf-8",
            )
        if args.md_out:
            Path(args.md_out).write_text(
                render_markdown(result), encoding="utf-8"
            )

        print(f"Verdict: {verdict} — diff {diff_pct}% "
              f"({diff_pixels}/{total} pixels, threshold {args.threshold})")
        print(f"Commit: {result['commit']} | screenshot theme: {args.theme} | "
              f"reference theme: {ref_theme_raw} | theme match: {theme_match}")
        for r in region_results:
            if "error" in r:
                print(f"  region {r['name']}: {r['error']}")
            else:
                print(f"  region {r['name']}: {r['diff_pct']}%")
        for n in notes:
            print(f"  note: {n}")
        return 0 if verdict == "MATCH" else 1

    except CompareError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
