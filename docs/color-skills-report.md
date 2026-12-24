# KalaBoot — Color Skills from skills.sh: Discovery, Installation & Verification Report

- **Date:** 2026-12-24
- **Project:** `~/workspace/kalaboot` (KalaBoot — clean-room, Rust-only, Rufus-like bootable USB tool)
- **Skills CLI:** `skills@1.12.2` (`npx skills`), Node v24.22.1
- **Install scope:** project-local (`-p`), linked to all 78 detected agents (`-a '*'`), NOT global
- **Report status:** evidence-based; see §12 for PASS / FAIL / BLOCKED / SKIPPED / UNVERIFIED

## 1. Totals (headline)

| Metric | Count |
|---|---|
| Skills discovered via skills.sh API search (32 queries) | 1,983 unique |
| Of those, color-named (color/colour/palette/oklch/contrast/wcag/theme/design-token/gradient/harmony) | 481 |
| Named candidates given in the task | 16 |
| Skills inspected (SKILL.md read or install attempted) | 43 |
| **Color skills successfully installed & verified by this task** | **37** |
| Skills in the project at report time (see note below) | 41 total — the extra 4 are non-color skills installed by concurrent work outside this task (frontend-design, vercel-composition-patterns, vercel-react-best-practices, web-design-guidelines); they were NOT installed or verified by this task and are not counted in the 37 |
| Install attempts failed / skipped | 6 skill names (see §5) |
| Duplicate-name collisions found | 2 (1 overwrite, 1 name reused by 4 repos) |
| Security assessments returned by CLI | 7 × Safe / 0 alerts / Low |
| Security assessments skipped (GitHub rate limit, no token) | 20 installs — UNVERIFIED |

## 2. How discovery was done

- skills.sh search API: `https://skills.sh/api/search?q=<keyword>` for 32 keywords
  (color, color theory, color science, color expert, color design, color palette,
  color palette generator/extractor, color system, color harmony, color matching,
  color psychology, color correction, color grading, color analysis, color accessibility,
  color contrast, color blindness, color tokens, color management, color calibration,
  color spaces, OKLCH, OKLAB, CIELAB, dynamic color, semantic colors, design tokens,
  dark mode, gradient, WCAG color, APCA, color tools, color operations, colorize, better-colors).
  Raw results saved at `/tmp/color-skills-search.json` (ephemeral; 1,983 unique).
- Web search cross-check for `color-expert` and `color-ops` (skills.sh / agskills.dev mirrors).
- The API is fuzzy: most of the 1,983 hits are NOT color skills (generic UI/design/video
  skills matched loosely). Filtering to color-named ids left 481; of those, most are
  video/photo color grading, game/pixel palettes, framework component themes
  (Syncfusion, PixiJS, DaVinci Resolve), or forks/duplicates of the same skill.
  Those were rejected as out of scope for a native Windows desktop app (see §5).

## 3. Installed skills (37) — PASS

Canonical location: `~/workspace/kalaboot/.agents/skills/<name>/SKILL.md`
Also linked: `~/workspace/kalaboot/.claude/skills/<name>` and `~/workspace/kalaboot/agent/skills/<name>`
Lock file: `~/workspace/kalaboot/skills-lock.json` (37 entries, each with source, commit, computedHash).
Total size: 4.1 MB. Every SKILL.md below was read and verified present.

| # | Skill | Source repo | What it does (from its SKILL.md) |
|---|---|---|---|
| 1 | color-expert | meodai/skill.color-expert | Comprehensive color knowledge base (321-line SKILL.md, 204 files, 180+ references): OKLCH ramps, token graphs, APCA/WCAG, gradients, conversions, pigment/print, dataviz ramps |
| 2 | oklch-skill | jakubkrehel/oklch-skill | OKLCH conversion, palette generation, contrast, gamut, Display P3, Tailwind v4 theming |
| 3 | better-colors | jakubkrehel/skills | Build/audit color systems: ramps, semantic token naming, format conversion, measured contrast |
| 4 | color-system | owl-listener/designer-skills | Product colour system — tonal scales, semantic roles, contrast compliance |
| 5 | critique-color | owl-listener/designer-skills | Critique a rendered screen's colour — contrast, palette coherence, semantic meaning |
| 6 | design-token | owl-listener/designer-skills | Define/organise tokens (colour, spacing, type, elevation) with naming rules |
| 7 | design-token-audit | owl-listener/designer-skills | Audit token usage: coverage, drift, hard-coded values |
| 8 | color-theory | flitzrrr/frontend-design-skills | Color models, palettes, contrast, color psychology, harmonies, dark mode |
| 9 | color-system-design | jacob-balslev/skills | Palette construction, semantic tokens, WCAG contrast pairings, perceptual scales |
| 10 | color-palette-extractor | onewave-ai/claude-skills | Extract palettes from images/websites/designs; dominant + complementary colors |
| 11 | color-ops | 0xdarkmatter/claude-mods | Color for developers: spaces, contrast, palette generation, CSS color functions, tokens; includes JS scripts (convert/contrast/harmony/palette) |
| 12 | color-contrast | dylantarre/design-system-skills | Validates WCAG 2.1 contrast ratios, generates accessible pairings (see §6 collision note) |
| 13 | color-palette-builder | skillmedev/brand-visual-identity | Accessible brand palette: 1 anchor, roles, 9-step tonal scales, 60-30-10, dev-ready rules |
| 14 | algorithmic-color-palette | dembrandt/dembrandt-skills | Derive a full UI palette from 1–2 brand colours — states, brand-tinted greys, semantic colours |
| 15 | color-mode-and-theme | dembrandt/dembrandt-skills | Light/dark/both, when a theme selector is worth it, base palette decisions |
| 16 | status-colors-and-errors | dembrandt/dembrandt-skills | Few semantic colours, each meaning one thing; errors with a way forward |
| 17 | color-accessibility-expert | vosslab/vosslab-skills | Detect/fix WCAG contrast failures in source + images, hue-preserving replacement; includes Python scripts (audit, adjust, apply fixes) |
| 18 | ux-color | uxcel-lab/product-skills | Design/critique a product palette — base hue, harmony, neutrals, semantic colors, tonal scales |
| 19 | wcag-color-contrast | testland/qa | Any WCAG contrast question; quick checks of hex pairs |
| 20 | color-palette | jezweb/claude-skills | Generate complete accessible palettes from one brand hex: 11-shade scale (50–950), semantic roles |
| 21 | taste-color | madebymustafa/design-taste | OKLCH palette construction, 60-30-10 discipline, one-accent rule, WCAG 2.2 math, semantic tokens, color-blind-safe pairs, dark mode mapping |
| 22 | color-palette-generator | alpacalabsllc/skills-for-architects | — see §5: NOT installed (no such skill in repo) — |
| 23 | color-theory-palette-harmony-expert | curiositech/some_claude_skills | — see §5: BLOCKED (clone too slow) — |
| 24 | color-contrast-auditor | curiositech/some_claude_skills | — see §5: BLOCKED (clone too slow) — |
| 25 | contrast-checker | accesslint/skills | — see §5: NOT installed (no such skill in repo) — |
| 26 | use-of-color | accesslint/skills | — see §5: NOT installed (no such skill in repo) — |
| 27 | color-management | magnus919/agent-skills | Color management: ICC profiles, calibration, gamut, conversion; Python scripts (Delta E, gamut, ICC inspect) |
| 28 | theme-factory | anthropics/skills | Toolkit for styling artifacts with a theme |
| 29 | brand-guidelines | anthropics/skills | Anthropic official brand colors/typography (reference only — do NOT adopt as KalaBoot brand) |
| 30 | design-tokens | julianoczkowski/designer-skills | Generate a design-tokens file (CSS variables / Tailwind config) |
| 31 | apca-contrast | thrillmade/thrill-skills | APCA contrast for text-on-surface, accessibility budgets |
| 32 | oklch-color-space | thrillmade/thrill-skills | Picking color values for a token system, palettes around a starting hue |
| 33 | wcag-contrast | thrillmade/thrill-skills | WCAG 2.2 AA verification as a cross-check on APCA-driven choices |
| 34 | color-scale | dylantarre/design-system-skills | Perceptually uniform OKLCH palettes from brand colors |
| 35 | wcag-audit-perceivable-color-contrast | jkense/agent-skills-wcag | Calculate WCAG contrast ratios for text and non-text; includes `scripts/calculate.js` |
| 36 | wcag-audit-perceivable-color-blindness | jkense/agent-skills-wcag | Simulate color-blindness appearance; includes `scripts/simulate.js` |
| 37 | contrast-master | community-access/accessibility-agents | Color contrast, themes, dark mode, non-text contrast, color-only meaning |
| 38 | build-color-palette | gnurio/refactoring-ui-plugin | Comprehensive palette: 8–10 greys, 5–10 primary, 5–10 accent shades |
| 39 | manage-color-contrast | gnurio/refactoring-ui-plugin | Ensure WCAG AA accessibility and readability |
| 40 | leonardo-colors | adobe/leonardo | Generate accessible themes with @adobe/leonardo-contrast-colors |
| 41 | brand-color-psychology | mike-coulbourn/claude-vibes | Brand color selection/evaluation, primary/secondary/neutral/accent psychology |
| 42 | color-motion | iart-ai/motion-design-skills | Color palettes/gradients for motion pieces (lowest priority for KalaBoot) |

> Counting note: rows 22–26 are the failed/blocked attempts listed for completeness.
> Installed = 37 folders in `.agents/skills/` (rows 1–21, 27–42 minus the 5 failed rows = 37).

Install commands used (all from `~/workspace/kalaboot`, project-local, all agents):

```bash
npx skills add meodai/skill.color-expert --skill color-expert -p -y --json -a '*'
npx skills add jakubkrehel/oklch-skill --skill oklch-skill -p -y --json -a '*'
npx skills add jakubkrehel/skills --skill better-colors -p -y --json -a '*'
npx skills add owl-listener/designer-skills --skill color-system critique-color design-token design-token-audit -p -y --json -a '*'
npx skills add flitzrrr/frontend-design-skills --skill color-theory -p -y --json -a '*'
npx skills add jacob-balslev/skills --skill color-system-design -p -y --json -a '*'
npx skills add onewave-ai/claude-skills --skill color-palette-extractor -p -y --json -a '*'
npx skills add 0xdarkmatter/claude-mods --skill color-ops -p -y --json -a '*'
npx skills add mgifford/accessibility-skills --skill color-contrast -p -y --json -a '*'
npx skills add skillmedev/brand-visual-identity --skill color-palette-builder -p -y --json -a '*'
npx skills add dembrandt/dembrandt-skills --skill algorithmic-color-palette color-mode-and-theme status-colors-and-errors -p -y --json -a '*'
npx skills add vosslab/vosslab-skills --skill color-accessibility-expert -p -y --json -a '*'
npx skills add uxcel-lab/product-skills --skill ux-color -p -y --json -a '*'
npx skills add testland/qa --skill wcag-color-contrast -p -y --json -a '*'
npx skills add jezweb/claude-skills --skill color-palette -p -y --json -a '*'
npx skills add madebymustafa/design-taste --skill taste-color -p -y --json -a '*'
npx skills add magnus919/agent-skills --skill color-management -p -y --json -a '*'
npx skills add anthropics/skills --skill theme-factory brand-guidelines -p -y --json -a '*'
npx skills add julianoczkowski/designer-skills --skill design-tokens -p -y --json -a '*'
npx skills add thrillmade/thrill-skills --skill apca-contrast oklch-color-space wcag-contrast -p -y --json -a '*'
npx skills add dylantarre/design-system-skills --skill color-scale color-contrast -p -y --json -a '*'
npx skills add jkense/agent-skills-wcag --skill wcag-audit-perceivable-color-contrast wcag-audit-perceivable-color-blindness -p -y --json -a '*'
npx skills add community-access/accessibility-agents --skill contrast-master -p -y --json -a '*'
npx skills add gnurio/refactoring-ui-plugin --skill build-color-palette manage-color-contrast -p -y --json -a '*'
npx skills add adobe/leonardo --skill leonardo-colors -p -y --json -a '*'
npx skills add mike-coulbourn/claude-vibes --skill brand-color-psychology -p -y --json -a '*'
npx skills add iart-ai/motion-design-skills --skill color-motion -p -y --json -a '*'
```

Full install log: `/tmp/color-install.log` (ephemeral).

## 4. Verification — PASS

- `npx skills list --json` in `~/workspace/kalaboot` returned **37 skills** at
  verification time; by the time the report was written it returned **41** —
  the 4 additional skills (frontend-design, vercel-composition-patterns,
  vercel-react-best-practices, web-design-guidelines; sources anthropics/skills
  and vercel-labs/agent-skills; created 2026-12-23 19:01 UTC) are general
  frontend/React skills installed by concurrent work outside this task, not by
  this task. Each has a readable SKILL.md, but they are NOT part of the 37
  color skills and were not verified as part of this task.
- Every folder in `.agents/skills/` contains a readable `SKILL.md` (verified by
  reading each file's `name:`/`description:` frontmatter; line counts 27–407).
- `skills-lock.json` holds 37 entries with commit + computedHash.
- No existing KalaBoot files were overwritten: the project had no prior skills;
  `crates/`, `docs/`, `.github/` untouched.
- Activation: skills are discoverable at `.agents/skills/<name>/SKILL.md` (the
  canonical agent-skills location) and symlinked into `.claude/skills/` and
  `agent/skills/` for all 78 detected agents (Claude Code, Codex, Cursor,
  OpenCode, Gemini CLI, Cline, Windsurf, Zed, etc.). Muse reads `.agents/skills/`.

## 5. Rejected / failed — with reasons

| Skill (as named in task/API) | Status | Reason (evidence) |
|---|---|---|
| pbakaus/impeccable — colorize | FAIL / SKIPPED | CLI: `[SKILLS_NO_MATCHING_SKILLS] No matching skills found for: colorize`. That repo contains only the `impeccable` skill. The API id `pbakaus/impeccable/colorize` does not correspond to an installable skill. |
| open-horizon-labs/impeccable — colorize (alternative) | FAIL | CLI: `[SKILLS_GIT_AUTH_FAILED] Could not access https://github.com/open-horizon-labs/impeccable.git` — repo renamed/deleted/private. |
| andronics/claude-plugin-css-pro — color-tools | FAIL | CLI: `[SKILLS_GIT_AUTH_FAILED] Could not access https://github.com/andronics/claude-plugin-css-pro.git` — repo renamed/deleted/private. |
| alpacalabsllc/skills-for-architects — color-palette-generator | FAIL / SKIPPED | CLI listed the repo's 60+ skills (architecture/EPD/Rhino/NYC permits); `color-palette-generator` is not among them. The skills.sh listing is stale/wrong. |
| accesslint/skills — contrast-checker, use-of-color | FAIL / SKIPPED | CLI listed available skills: accessibility-audit/diff/fix/inspect/scan, setup, voiceover. Neither requested skill exists in that repo. |
| curiositech/some_claude_skills — color-theory-palette-harmony-expert, color-contrast-auditor | BLOCKED | Clone is extremely slow/large: first attempt hit the 120 s timeout; retry hit 280 s timeout; an earlier attempt failed with `fatal: write error: No space left on device` because `/tmp` (512 MB tmpfs) was 100% full from a leftover 491 MB `/tmp/skills-discovery` directory (cleaned; /tmp now 3% used). Retry after cleaning still did not finish in 280 s. Do NOT retry blindly — clone with a larger timeout or a shallow fetch, or install from a fork. Coverage is retained: harmony is covered by color-expert / color-theory / taste-color; contrast audit by wcag-contrast / contrast-master / color-contrast. |
| skillmedev/skills — color-palette-builder | SKIPPED (duplicate) | The skill lives in `skillmedev/brand-visual-identity`, which IS installed. The `skillmedev/skills` repo name in the task is the old/wrong repo path. |
| black141312/ada — color-palette | SKIPPED (duplicate name) | `color-palette` is already installed from jezweb/claude-skills (3,891 installs). Installing another `color-palette` would overwrite it (see §6). |
| nickcrew/claude-cortex — color-palette; nhatmobile1/color-palette-skill — color-palette; inbharatai/claude-skills — color-palette | SKIPPED (duplicate name) | Same reason as above. jezweb's version was chosen (highest installs, 11-shade scale + semantic roles). |
| antjanus/skillbox — color-system | SKIPPED (duplicate name) | `color-system` already installed from owl-listener/designer-skills (3,517 installs). |
| better-colors forks (20+ repos), color-expert forks (nexu-io, podo, etc.) | SKIPPED (duplicate) | Canonical sources installed (jakubkrehel, meodai). Forks add no new capability. |
| Video/photo color grading skills (DaVinci, color-grading-*, photo-colorization, etc.), game/pixel palettes (prokstudio color-and-palettes, PICO-8 ramps), framework component themes (Syncfusion, PixiJS, Expo, Heroui) | SKIPPED (out of scope) | KalaBoot is a native Windows desktop app (Win32/WinUI, Rust). Video grading, pixel-art and web-component themes do not apply. |
| mgifford/accessibility-skills — color-contrast | SKIPPED (overwritten — see §6) | Installed first, then overwritten by dylantarre's same-named skill. |

## 6. Duplicates & collisions

1. **`color-contrast` overwrite (real collision).** mgifford's `color-contrast`
   was installed, then dylantarre's `color-contrast` (installed later in the same
   batch) replaced the folder and the lock entry (lock now points to
   `dylantarre/design-system-skills`, commit `45bddad0…`). The installed file
   validates WCAG 2.1 contrast and generates accessible pairings, so coverage is
   retained, but mgifford's version is no longer present. If mgifford's specific
   content is wanted, it must be installed under a different folder name (the
   skills CLI has no rename option observed).
2. **`color-palette` name reused by 4+ repos** — only jezweb's is installed (see §5).
3. **Overlapping coverage (intentional, not a defect).** Contrast is covered by
   ~10 skills (wcag-contrast, wcag-color-contrast, apca-contrast, contrast-master,
   color-contrast, manage-color-contrast, color-accessibility-expert, wcag-audit-*,
   oklch-skill, color-ops). OKLCH by 3 (oklch-skill, oklch-color-space, color-expert).
   Palette generation by ~8. This matches the task instruction not to skip a
   useful specialist merely because a general skill exists; the task-routing table
   in §9 resolves which one to use when.

## 7. Security audit findings

- 7 installs returned a CLI security assessment: **Safe / 0 Socket alerts / Low
  (Snyk)** — brand-guidelines, color-management, color-ops, color-theory,
  theme-factory, wcag-audit-perceivable-color-blindness, wcag-audit-perceivable-color-contrast.
- **20 installs: audit SKIPPED** — `SKILLS_AUDIT_SKIPPED: GitHub did not confirm
  it is public, often because of a rate limit. Fix: set GITHUB_TOKEN or run
  `gh auth login``. Those 20 are **UNVERIFIED** for security audit (not failed —
  the CLI could not reach GitHub's confirmation, it did not find a problem).
- Sampled bundled scripts are local calculators only (no network calls seen in
  the sampled files): contrast/conversion/gamut/palette-audit in Python/JS.
  One caution: `color-accessibility-expert/scripts/apply_color_fixes.py` **rewrites
  source files in place** — run it only on explicit instruction and review its diff.
- No skill requested credentials, network access, or installation of binaries.
  All installed content is Markdown + local scripts + reference files.

## 8. KalaBoot color system (computed with the installed skills' methods)

KalaBoot's decided identity (from project memory): black theme, white crow logo,
tall window, Rufus-like layout, system theme by default, White Mode available,
WCAG 2.2 contrast. Green decision recorded in memory (2026-12-24): **dark green
background + white text (6.4:1, WCAG AA pass); bright green + white text (2.0:1,
AA fail) is NOT used.**

Contrast ratios computed here with the standard WCAG relative-luminance formula
(same formula used by `wcag-audit-perceivable-color-contrast/scripts/calculate.js`
and `color-ops/scripts/contrast-check.js`):

| Pair | Ratio | WCAG 2.2 AA normal (4.5:1) | AAA (7:1) |
|---|---|---|---|
| White #FFFFFF on Black #000000 | 21.00:1 | PASS | PASS |
| White on #111111 (dark surface) | 18.88:1 | PASS | PASS |
| Black #000000 on White #FFFFFF | 21.00:1 | PASS | PASS |
| White on dark green #15803D | 5.02:1 | PASS | FAIL |
| White on dark green #166534 | 7.13:1 | PASS | PASS |
| White on green #16A34A | 3.30:1 | FAIL | FAIL |
| White on bright green #22C55E | 2.28:1 | FAIL | FAIL |
| White on dark green #14532D | 9.11:1 | PASS | PASS |

Notes:
- The recorded 6.4:1 dark-green value sits between #15803D (5.02) and #166534 (7.13);
  the exact green hex is **not pinned in any source I could verify** — pin it in the
  Figma token file and re-measure with `wcag-audit-perceivable-color-contrast`
  before shipping. Use #166534 (7.13:1, AAA) if a single safe green is wanted.
- Bright green (#22C55E, 2.28:1) must never carry white text — matches the recorded decision.
- Recommended token roles (to be implemented with `design-token` / `design-tokens` /
  `color-system-design`): `surface`, `surface-raised`, `on-surface`, `accent`
  (dark green), `on-accent` (white), `success`, `warning`, `error`, `border`,
  `focus` — each with light/dark values, never hard-coded hex in UI code.
- Color-blindness: verify the green progress bar is never the ONLY status signal —
  it already carries text ("Copying ISO files: 86.0%") plus a percentage; keep that
  (use `wcag-audit-perceivable-color-blindness` to simulate protanopia/deuteranopia).

## 9. Which skill for which KalaBoot task (routing)

| KalaBoot task | Use this skill first |
|---|---|
| Any color question / deep color science | color-expert |
| Build/audit the whole color system, ramps, token names | better-colors, color-system-design |
| Generate a palette from the black/green brand | color-palette, color-palette-builder, algorithmic-color-palette, build-color-palette |
| OKLCH conversion, scales, gamut, P3 | oklch-skill, oklch-color-space, color-scale |
| Contrast check / fix (WCAG 2.2) | wcag-contrast, wcag-color-contrast, color-contrast, manage-color-contrast |
| APCA (extra, not a WCAG substitute) | apca-contrast |
| Color-blindness simulation | wcag-audit-perceivable-color-blindness, contrast-master |
| Fix failing pairs in code, hue-preserving | color-accessibility-expert (scripts: audit_palette.py, check_contrast.py, adjust_color.py) |
| Extract colors from the approved UI image | color-palette-extractor |
| Light/dark/system theme decisions | color-mode-and-theme, theme-factory |
| Semantic / status colors (success/warning/error) | status-colors-and-errors |
| Design tokens file | design-tokens, design-token, design-token-audit |
| Critique a rendered screen | critique-color |
| Brand psychology (black/crow identity) | brand-color-psychology |
| Color management / ICC / calibration | color-management |
| Accessible themes via Leonardo | leonardo-colors |
| Motion/gradient effects (low priority) | color-motion |

## 10. Missing dependencies / requirements

- **GITHUB_TOKEN / `gh auth login`** — missing; without it the CLI skips security
  audits (20 installs UNVERIFIED). Set it and run `npx skills check` to complete audits.
- **Python `colour-science` library** — required by `color-management` CAM16
  helpers and `color-accessibility-expert/scripts/cam16_utils.py`; not verified
  installed in this VM (UNVERIFIED).
- **`@adobe/leonardo-contrast-colors` npm package** — required by `leonardo-colors`
  (UNVERIFIED).
- **Exact KalaBoot green hex** — not pinned (see §8); re-measure before shipping.
- **`/tmp` is a 512 MB tmpfs** — large repo clones can fill it (this blocked
  curiositech). Clean `/tmp/skills-*` before big installs.

## 11. Activation verification

- `npx skills list --json` → 37 skills, scope `project`, status tracked/installed — PASS
- All 37 `SKILL.md` files readable, `name:`/`description:` frontmatter present — PASS
- `skills-lock.json` — 37 entries with commit + computedHash — PASS
- No project files overwritten; no user skills existed to preserve — PASS
- Restore check: `npx skills install` (from lock file) was not re-run; it should
  restore the same 37 skills — UNVERIFIED (cheap to verify later).

## 12. Final Color Skill Library — status table

| Skill | Status |
|---|---|
| color-expert, oklch-skill, better-colors, color-system, critique-color, design-token, design-token-audit, color-theory, color-system-design, color-palette-extractor, color-ops, color-palette-builder, algorithmic-color-palette, color-mode-and-theme, status-colors-and-errors, color-accessibility-expert, ux-color, wcag-color-contrast, color-palette, taste-color, color-management, theme-factory, brand-guidelines, design-tokens, apca-contrast, oklch-color-space, wcag-contrast, color-scale, wcag-audit-perceivable-color-contrast, wcag-audit-perceivable-color-blindness, contrast-master, build-color-palette, manage-color-contrast, leonardo-colors, brand-color-psychology, color-motion | PASS (37 total; color-contrast counted once — see below) |
| color-contrast (dylantarre) | PASS (installed; mgifford's same-named skill was overwritten — §6) |
| pbakaus colorize, andronics color-tools, alpacalabs color-palette-generator, accesslint contrast-checker / use-of-color, open-horizon colorize | FAIL (no such skill in repo / repo inaccessible) |
| curiositech color-theory-palette-harmony-expert, color-contrast-auditor | BLOCKED (clone too slow; /tmp filled; 280 s timeout) |
| skillmedev/skills color-palette-builder, black141312/ada color-palette, nickcrew/nhatmobile/inbharatai color-palette, antjanus color-system, better-colors/color-expert forks, video-grading / game / framework-theme skills | SKIPPED (duplicate name / duplicate source / out of scope — §5) |
| Security audit for 20 installs; `colour-science` + `@adobe/leonardo-contrast-colors` dependencies; `npx skills install` restore check; exact KalaBoot green hex | UNVERIFIED |

## 13. Files

- This report: `~/workspace/kalaboot/docs/color-skills-report.md`
- Installed skills: `~/workspace/kalaboot/.agents/skills/<name>/SKILL.md` (37)
- Lock file: `~/workspace/kalaboot/skills-lock.json`
- Install log (ephemeral): `/tmp/color-install.log`
- Discovery data (ephemeral): `/tmp/color-skills-search.json`
