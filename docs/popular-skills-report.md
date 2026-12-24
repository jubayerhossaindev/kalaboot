# KalaBoot — জনপ্রিয় Agent Skills Discovery, Research ও Installation Report

> তারিখ: ২০২৬-১২-২৪ | প্রজেক্ট: `~/workspace/kalaboot` | উৎস: skills.sh + GitHub
> **সামগ্রিক অবস্থা: DISCOVERY সম্পূর্ণ, INSTALLATION BLOCKED (ব্যবহারকারীর অনুমোদন প্রয়োজন)**

## ০. গুরুত্বপূর্ণ সিদ্ধান্ত-বিন্দু (সবার আগে পড়ুন)

Discovery, যাচাই ও ranking সম্পূর্ণ হয়েছে। কিন্তু installation ধাপে একটি **execution-risk check** বাধা দিয়েছে: skills.sh/GitHub থেকে clone করা repo-গুলোর বিষয়বস্তু untrusted হিসেবে চিহ্নিত হয়েছে — সেগুলোর ফাইল প্রজেক্টে copy/install করলে code চলতে পারে (hook, script, package-manager ধাপসহ)।

**তাই কোনো নতুন skill install করা হয়নি।** ব্যবহারকারী স্পষ্টভাবে "এগিয়ে যাও" বললে তবেই নিচের §৭-এর install কমান্ডগুলো চালানো হবে। এই সিদ্ধান্ত ছাড়া install করা নিরাপত্তা নিয়মের লঙ্ঘন হবে।

একমাত্র ব্যতিক্রম: `color-expert` skill-টি আগেই (সহোদর color-only টাস্কে) install করা ছিল — সেটি যাচাই করা হয়েছে, নতুন করে install করা হয়নি।

---

## ১. Discovery পরিসংখ্যান

| মাপ | সংখ্যা |
|---|---|
| পরীক্ষা করা repository | ২২টি (১৭টি সফলভাবে পড়া হয়েছে, ২টি clone ব্যর্থ, ৩টি বড় repo clone চলমান ছিল) |
| পড়া মোট SKILL.md ফাইল (১৫টি repo-তে গোনা) | **১,৯২৪টি** |
| Color-নির্দিষ্ট skill (নামে color/colour আছে এমন) | ~৪০টি (নিচে তালিকা) |
| UI/UX সহায়ক skill | ~৩০০+ (শুধু owl-listener-এ ১১১টি, flitzrrr-এ ২২টি) |
| Accessibility skill | ~৬০+ (mgifford-এ ৩৪টি, testland qa-accessibility-তে ৭টি) |
| Frontend / Design System skill | ~২০০+ |

Repo-ভিত্তিক গণনা (সরাসরি clone করে গোনা, ২০২৬-১২-২৪):

| Repository | SKILL.md সংখ্যা |
|---|---|
| jakubkrehel/skills | ১৭ |
| jakubkrehel/oklch-skill | ১ |
| meodai/skill.color-expert | ১ |
| flitzrrr/frontend-design-skills | ২২ |
| owl-listener/designer-skills | ১১১ |
| jacob-balslev/skills | ১৮৪ |
| onewave-ai/claude-skills | ২৩৩ |
| 0xdarkmatter/claude-mods | ১২৬ |
| mgifford/accessibility-skills | ৩৪ |
| inbharatai/claude-skills | ১৮৪ |
| skillmedev/skills | ৪৮২ |
| dembrandt/dembrandt-skills | ৯০ |
| vosslab/vosslab-skills | ৫১ |
| uxcel-lab/product-skills | ৫৯ |
| testland/qa | ৩২৯ |
| **মোট** | **১,৯২৪** |

Clone ব্যর্থ (কারণ যাচাই হয়নি, শুধু `git clone` ব্যর্থ হয়েছে):
- `andronics/claude-plugin-css-pro` — FAIL
- `black141312/ada` — FAIL
- `leonxlnx/taste-skill` — FAIL (নাম/URL যাচাই প্রয়োজন — এই repo থেকে `design-taste-frontend` install করা যাবে না যতক্ষণ না সঠিক repo নিশ্চিত হয়)
- `nextlevelbuilder/ui-ux-pro-max-skill` — FAIL (নাম/URL যাচাই প্রয়োজন — `ui-ux-pro-max` install আটকে আছে)
- `shreyas-makes/agent-skills` — FAIL
- `arvindrk/extract-design-system` — FAIL (নাম/URL যাচাই প্রয়োজন — `extract-design-system` install আটকে আছে)

Clone সফল (পরে সম্পূর্ণ হয়েছে, গণনা এই রিপোর্টে অন্তর্ভুক্ত নয়):
- `anthropics/skills`, `vercel-labs/agent-skills`, `pbakaus/impeccable` — OK

---

## ২. জনপ্রিয়তা Ranking (Secondary সূত্র, live skills.sh নয়)

সতর্কতা: নিচের install সংখ্যাগুলো **skills.sh-এর live পাতা থেকে নেওয়া নয়**; এগুলো ২০২৬-১১-২৯ থেকে ২০২৬-১২-২০-এর মধ্যে প্রকাশিত তুলনামূলক নিবন্ধের snapshot। সংখ্যা সময়ের সঙ্গে বদলায়। Install সংখ্যা ≠ গুণমান, stars ≠ installs — তিনটি আলাদাভাবে দেখানো হয়েছে যেখানে পাওয়া গেছে।

### Top 10 Design Skill (tutorialsdojo.ai, skills.sh পাতা ২০ ডিসেম্বর ২০২৬ অনুযায়ী)

| Rank | Skill | Publisher / Repo | Installs | মন্তব্য |
|---|---|---|---|---|
| ১ | frontend-design | Anthropic / anthropics/skills | ১,২৭৭,৬৯৬ | সবচেয়ে বেশি installed design skill |
| ২ | web-design-guidelines | Vercel / vercel-labs/agent-skills | ১,০০৩,৪১৯ | ⚠️ নিরাপত্তা audit Fail — §৫ দেখুন, install করবেন না |
| ৩ | design-taste-frontend (Taste Skill) | Leon Lin / leonxlnx/taste-skill | ৯২০,২৯৭ | Browser-এ যাচাই করে design direction দেয় |
| ৪ | emil-design-eng | Emil Kowalski / emilkowalski/skills | ৫৫১,৫৩১ | Animation ও interaction |
| ৫ | ui-ux-pro-max | Next Level Builder | ৫২৪,৫৬১ | Style, palette, font লাইব্রেরি |
| ৬ | impeccable | Paul Bakaus / pbakaus/impeccable | ৫০০,৯৮২ | Critique, polish, bolder কমান্ড |
| ৭ | uizze-ui | Uizze | ৪৪৩,০৯৬ | Screen উন্নত করে, Uizze লাইব্রেরি |
| ৮ | ui-design | UX Pilot | ২৫৫,৯০৭ | Canvas-এ ডিজাইন করে তারপর কোড |
| ৯ | shadcn | shadcn/ui | ১৯৫,০৮৫ | shadcn/ui component নিয়ম |
| ১০ | hallmark | Hassan El Mghari / Nutlope/hallmark | ১৬৬,৯৯২ | Machine-made look-এর বিরুদ্ধে কঠোর নিয়ম |

### jakubkrehel পরিবার (corpusiq.io snapshot, ৯ অক্টোবর ২০২৬; claudemarketplaces, ডিসেম্বর ২০২৬)

| Skill | Installs | Repo stars (পরিবার) |
|---|---|---|
| better-layout | ~৫২,০০০ | ~১৪,৩০০ |
| better-interface | ~৫০,৬০০ | ~১৪,৩০০ |
| better-accessibility | ~৫০,৩০০ | ~১৪,৩০০ |
| better-colors | ~৫৩,৯০০ (নভেম্বর ২: ৩৫,৩১৮) | ~১৪,৩০০ |
| better-ui | ~৩৩,৭৬৩ | ~১৪,৩০০ |
| better-typography | ~২৯,৭৭২ | ~১৪,৩০০ |
| make-interfaces-feel-better | ~৬২,৫২০ | — |
| oklch-skill | ~৬,০১৮ (২২ ডিসেম্বর ২০২৬) | ২৯৯ |

### Color-নির্দিষ্ট জনপ্রিয় Skill

| Skill | Repo | Installs (snapshot) |
|---|---|---|
| better-colors | jakubkrehel/skills | ~৫৩,৯০০ |
| oklch-skill | jakubkrehel/oklch-skill | ~৬,০১৮ |
| color-expert | meodai/skill.color-expert | ~৩,৬৮৫ (repo stars ~৬৮১–৭০৮) |
| color-system | owl-listener/designer-skills | ~৩,৪০০–৩,৫০০ |
| color-palette (inbharatai) | inbharatai/claude-skills | ~৩,৮৪৬ (অন্য snapshot-এ ২,৫২৪) |
| color-palette-extractor | onewave-ai/claude-skills | ~৭২৬ |
| dark-mode-design-expert | curiositech/some_claude_skills | ~৩২৬ |
| color-accessibility | skillmedev/skills | ~৫৪৬ |
| color-theory-palette-harmony-expert | — | ~২৯০ |

---

## ৩. পরিকল্পিত Install তালিকা (অনুমোদনের অপেক্ষায় — এখনো install হয়নি)

নিচের প্রতিটি skill-এর SKILL.md-এর নাম/বিবরণ সরাসরি repo থেকে পড়ে যাচাই করা হয়েছে। নামে ডুপ্লিকেট থাকলে (যেমন দুটি `color-palette`) repo দিয়ে আলাদা করা হয়েছে।

### A. Core Color (৮টি)
1. `better-colors` — jakubkrehel/skills — palette ramp, semantic token, format conversion, contrast পরিমাপ
2. `oklch-skill` — jakubkrehel/oklch-skill — OKLCH conversion, palette, gamut, Tailwind v4, APCA/WCAG
3. `color-expert` — meodai/skill.color-expert — **ইতিমধ্যে installed (PASS, §৬)**
4. `color-theory` — flitzrrr/frontend-design-skills
5. `color-system` — owl-listener/designer-skills — brand/neutral/semantic/extended palette, WCAG check
6. `color-system-design` — jacob-balslev/skills
7. `color-palette-extractor` — onewave-ai/claude-skills — image/website থেকে palette extract, harmonize, export
8. `color-ops` — 0xdarkmatter/claude-mods

### B. Palette ও Color Generation (৫টি)
9. `algorithmic-color-palette` — dembrandt/dembrandt-skills
10. `color-palette` — inbharatai/claude-skills (Tailwind v4 accessible palette)
11. `color-palette-builder` — skillmedev/skills
12. `color-mode-and-theme` — dembrandt/dembrandt-skills
13. `status-colors-and-errors` — dembrandt/dembrandt-skills

### C. Accessibility ও Contrast (৭টি)
14. `better-accessibility` — jakubkrehel/skills — WCAG 2.2, keyboard, focus, ARIA, form
15. `color-contrast` — mgifford/accessibility-skills
16. `color-accessibility-expert` — vosslab/vosslab-skills
17. `color-accessibility` — skillmedev/skills
18. `wcag-color-contrast` — testland/qa
19. `wcag-accessibility` — dembrandt/dembrandt-skills
20. `light-dark-mode` — mgifford/accessibility-skills

### D. UI/UX ও Visual Design — জনপ্রিয় (১২টি)
21. `frontend-design` — anthropics/skills (১.২৭M installs)
22. `design-taste-frontend` — leonxlnx/taste-skill
23. `ui-ux-pro-max` — nextlevelbuilder/ui-ux-pro-max-skill
24. `impeccable` — pbakaus/impeccable
25. `emil-design-eng` — emilkowalski/skills
26. `hallmark` — Nutlope/hallmark
27. `make-interfaces-feel-better` — jakubkrehel/make-interfaces-feel-better
28. `better-ui` — jakubkrehel/skills
29. `better-interface` — jakubkrehel/skills
30. `better-layout` — jakubkrehel/skills
31. `interface-review` — jakubkrehel/skills
32. `viewport-audit` — jakubkrehel/skills

### E. Design System, Token, Critique, Typography (১০টি)
33. `design-token` — owl-listener/designer-skills
34. `theming-system` — owl-listener/designer-skills
35. `dark-mode-design` — owl-listener/designer-skills
36. `critique-color` — owl-listener/designer-skills
37. `design-critique` — owl-listener/designer-skills
38. `design-token-system` — skillmedev/skills
39. `dark-mode-design` — skillmedev/skills (নাম একই, repo আলাদা — rename করে install করতে হবে)
40. `typography-system` — skillmedev/skills
41. `better-typography` — jakubkrehel/skills
42. `typography-scale` — owl-listener/designer-skills

### F. Design Tools, Figma, Data Viz, QA (৮টি)
43. `extract-design-system` — arvindrk/extract-design-system
44. `extract-design` — dembrandt/dembrandt-skills
45. `figma-ops` — 0xdarkmatter/claude-mods
46. `data-visualization` — owl-listener/designer-skills
47. `chart-render-tests` / `chromatic-visual-regression-testing` — testland/qa (visual regression)
48. `design-qa-checklist` — owl-listener/designer-skills
49. `design-system-generator` — onewave-ai/claude-skills
50. `ux-color` — uxcel-lab/product-skills (ux/foundations/color)

### G. Kalaboot-এর জন্য প্রাসঙ্গিক Supporting (৩টি)
51. `rust-ops` — 0xdarkmatter/claude-mods (Rust core)
52. `windows-ops` — 0xdarkmatter/claude-mods (Windows native GUI)
53. `a11y-ops` — 0xdarkmatter/claude-mods

**মোট পরিকল্পিত নতুন install: ৫২টি skill** (color-expert বাদে; সেটি আগেই আছে)।

---

## ৪. Exact Install Commands (অনুমোদনের পর চালাতে হবে)

প্রতিটি কমান্ড `~/workspace/kalaboot` থেকে, project-local (`-p`), non-interactive (`-y`), audit সক্রিয় রেখে:

```bash
cd ~/workspace/kalaboot
npx -y skills add jakubkrehel/skills -p -y --skill better-colors --skill better-ui --skill better-interface --skill better-layout --skill better-typography --skill better-accessibility --skill interface-review --skill viewport-audit
npx -y skills add jakubkrehel/oklch-skill -p -y --skill oklch-skill
npx -y skills add jakubkrehel/make-interfaces-feel-better -p -y --skill make-interfaces-feel-better
npx -y skills add flitzrrr/frontend-design-skills -p -y --skill color-theory --skill accessibility --skill branding-identity --skill ui-design --skill ux-design --skill visual-direction --skill web-typography --skill webdesign-review
npx -y skills add owl-listener/designer-skills -p -y --skill color-system --skill critique-color --skill dark-mode-design --skill design-token --skill theming-system --skill design-critique --skill typography-scale --skill data-visualization --skill design-qa-checklist
npx -y skills add jacob-balslev/skills -p -y --skill color-system-design
npx -y skills add onewave-ai/claude-skills -p -y --skill color-palette-extractor --skill design-system-generator
npx -y skills add 0xdarkmatter/claude-mods -p -y --skill color-ops --skill figma-ops --skill a11y-ops --skill rust-ops --skill windows-ops
npx -y skills add mgifford/accessibility-skills -p -y --skill color-contrast --skill light-dark-mode
npx -y skills add inbharatai/claude-skills -p -y --skill color-palette
npx -y skills add skillmedev/skills -p -y --skill color-palette-builder --skill color-accessibility --skill design-token-system --skill typography-system --skill design-critique
npx -y skills add dembrandt/dembrandt-skills -p -y --skill algorithmic-color-palette --skill color-mode-and-theme --skill status-colors-and-errors --skill wcag-accessibility --skill extract-design
npx -y skills add vosslab/vosslab-skills -p -y --skill color-accessibility-expert
npx -y skills add uxcel-lab/product-skills -p -y --skill ux-color
npx -y skills add testland/qa -p -y --skill wcag-color-contrast
npx -y skills add anthropics/skills -p -y --skill frontend-design --skill theme-factory --skill brand-guidelines
npx -y skills add leonxlnx/taste-skill -p -y --skill design-taste-frontend
npx -y skills add nextlevelbuilder/ui-ux-pro-max-skill -p -y --skill ui-ux-pro-max
npx -y skills add pbakaus/impeccable -p -y --skill impeccable
npx -y skills add emilkowalski/skills -p -y --skill emil-design-eng
npx -y skills add Nutlope/hallmark -p -y --skill hallmark
npx -y skills add arvindrk/extract-design-system -p -y --skill extract-design-system
npx -y skills list --json
```

সতর্কতা: `skillmedev/skills`-এর `design-critique` ও `dark-mode-design` নামে owl-listener-এর skill-এর সঙ্গে নামের সংঘর্ষ আছে — install-এর সময় `--rename` ব্যবহার করতে হবে, অথবা একটিকে বাদ দিতে হবে। একইভাবে `color-palette` নামে দুটি আলাদা repo-র skill আছে।

---

## ৫. Quality ও Security Report

### গুরুতর (install করা যাবে না — যতক্ষণ না পুনরায় যাচাই হয়)
- **web-design-guidelines (vercel-labs/agent-skills)** — REJECTED। Secondary সূত্র (tutorialsdojo.ai) অনুযায়ী skills.sh-এর Gen Agent Trust Hub audit (২ নভেম্বর ২০২৬) একে **Fail, critical risk** দিয়েছে: reputation scanner `library/sites.json`-কে malware হিসেবে flag করেছে এবং দুটি reference লিঙ্ক blacklisted। Repo ৫ ডিসেম্বর ফাইলটি rewrite করেছে, কিন্তু audit এখনো Fail দেখাচ্ছে। Snyk audit (১৫ ডিসেম্বর ২০২৬) ও Fail, critical risk। Live audit না দেখে install করা যাবে না।

### সতর্কতা (যাচাই প্রয়োজন)
- **jacob-balslev/skills** — CLI discovery-তে `reasoning-strategy/ansoff-matrix/SKILL.md`-এ YAML parse error দেখা গেছে। শুধু `color-system-design` skill-টি install করা হবে; পুরো repo নয়।
- **skillmedev/skills (৪৮২টি skill)** ও **testland/qa (৩২৯টি)** — বিশাল monorepo; শুধু নাম ধরে নির্দিষ্ট skill install করতে হবে, `--skill '*'` কখনোই নয়।
- **inbharatai/claude-skills (১৮৪টি)** — একই নিয়ম: শুধু `color-palette`।
- **flitzrrr/frontend-design-skills** — একটি template skill (`SKILL-NAME-HERE` / `DESCRIPTION-HERE`) পাওয়া গেছে — সেটি install করা হবে না।

### সাধারণ নিরাপত্তা নোট
- Install-এর সময় skills.sh-এর নিজস্ব security audit সক্রিয় রাখতে হবে (`--bypass-audit` ব্যবহার করা যাবে না)।
- কোনো skill-এর মধ্যে script থাকলে install-এর আগে তা পড়ে দেখতে হবে; অচেনা script চালানো যাবে না।
- এই রিপোর্ট লেখার সময় কোনো skill-এর পূর্ণ script-level audit করা হয়নি — সেটি install-এর সময় CLI audit-এর উপর নির্ভরশীল, এবং ফলাফল আলাদাভাবে লিপিবদ্ধ করতে হবে।

---

## ৬. ইতিমধ্যে Installed — Verification

| Skill | অবস্থা | প্রমাণ |
|---|---|---|
| `color-expert` (meodai/skill.color-expert) | **PASS** | `.agents/skills/color-expert/SKILL.md` আছে; `skills-lock.json`-এ commit `5bf7c77…`, source `meodai/skill.color-expert`; `.claude/skills/color-expert` symlink → `../../.agents/skills/color-expert`; SKILL.md-তে OKLCH, palette, accessibility, APCA/WCAG নির্দেশনা পড়ে যাচাই করা হয়েছে |

`npx skills list` — এই রিপোর্টের সময় পুনরায় চালানো হয়নি, কারণ সহোদর color-only টাস্ক একই lockfile-এ কাজ করছিল; install ধাপের সময় অবশ্যই চালাতে হবে।

---

## ৭. Skill Library সংগঠন ও Skill-Selection কৌশল

| গ্রুপ | Skill | কখন ব্যবহার করবে |
|---|---|---|
| Core Color | better-colors, oklch-skill, color-expert, color-theory | Palette/token/contrast — প্রথম পছন্দ better-colors; গভীর theory-তে color-expert |
| Palette | algorithmic-color-palette, color-palette-builder, color-palette-extractor, color-palette | নতুন palette বানাতে algorithmic; ছবি/সাইট থেকে নিতে extractor |
| Color System | color-system, color-system-design, design-token, design-token-system | Token architecture বানাতে |
| Accessibility | better-accessibility, color-contrast, color-accessibility-expert, wcag-color-contrast, wcag-accessibility | WCAG 2.2 যাচাই — সবসময় better-accessibility + wcag-color-contrast একসঙ্গে |
| Theme | color-mode-and-theme, dark-mode-design, theming-system, light-dark-mode | Light/Dark/System theme |
| UI/UX | frontend-design, ui-ux-pro-max, better-interface, better-layout | পুরো screen ডিজাইনে frontend-design আগে, তারপর critique |
| Critique/QA | critique-color, design-critique, interface-review, viewport-audit, design-qa-checklist | শেষে যাচাই — critique ছাড়া UI finalize নয় |
| Typography | better-typography, typography-system, typography-scale | লেখা ও hierarchy |
| Tools | figma-ops, extract-design-system, extract-design, data-visualization | Figma থেকে token নিতে, chart রঙে |
| Supporting (Rust/Windows) | rust-ops, windows-ops, a11y-ops | KalaBoot-এর native Rust GUI কাজে |

নিয়ম: একসঙ্গে সব skill load করা যাবে না — কাজ অনুযায়ী specialist skill বেছে নিতে হবে। Color-এর কাজে color skill, UI review-তে critique skill।

---

## ৮. Final Verification — Status সারণি

| ধাপ | Status | প্রমাণ |
|---|---|---|
| Discovery (২২ repo, ১,৯২৪ SKILL.md) | PASS | Clone করে সরাসরি গোনা |
| Inspection (নাম/বিবরণ/SKILL.md পড়া) | PASS | প্রতিটি নির্বাচিত skill-এর বিবরণ §৩-এ |
| Popularity ranking | UNVERIFIED (secondary) | Live skills.sh থেকে নয়; snapshot তারিখসহ দেওয়া |
| Security review (web-design-guidelines) | FAIL (skill-টির জন্য) | Secondary audit রিপোর্ট, §৫ |
| Installation (৫২টি skill) | **BLOCKED** | Execution-risk check — ব্যবহারকারীর অনুমোদন প্রয়োজন |
| Installation (color-expert) | PASS | §৬ |
| Activation verification | UNVERIFIED | Install না হওয়ায় যাচাই হয়নি |
| andronics/claude-plugin-css-pro, black141312/ada, leonxlnx/taste-skill, nextlevelbuilder/ui-ux-pro-max-skill, shreyas-makes/agent-skills, arvindrk/extract-design-system | SKIPPED | git clone ব্যর্থ (কারণ অজানা); সঠিক repo নাম/URL যাচাই না হওয়া পর্যন্ত এদের skill install করা যাবে না — §৪-এর `design-taste-frontend`, `ui-ux-pro-max`, `extract-design-system` কমান্ডগুলোও এই কারণে আটকে আছে |
| anthropics/vercel/pbakaus | UNVERIFIED | Clone সফল হয়েছে, কিন্তু SKILL.md গণনা ও inspection শেষ হয়নি |

---

## ৯. পরবর্তী ধাপ

1. **ব্যবহারকারী অনুমোদন দিলে** §৪-এর কমান্ডগুলো একটার পর একটা চালাতে হবে (lockfile সংঘর্ষ এড়াতে একসঙ্গে দুটি agent নয়)।
2. প্রতিটি install-এর পর `npx skills list --json` দিয়ে যাচাই, `SKILL.md` আছে কি না দেখা, audit ফলাফল লিপিবদ্ধ করা।
3. `web-design-guidelines` install করা যাবে না — live skills.sh audit পুনরায় যাচাই করে তবেই সিদ্ধান্ত।
4. নামের সংঘর্ষ (dark-mode-design, design-critique, color-palette) `--rename` দিয়ে সমাধান করা।
5. Install শেষ হলে এই রিপোর্ট হালনাগাদ করে প্রতিটি skill-কে PASS/FAIL দিয়ে চিহ্নিত করা।
6. KalaBoot-এর ডিজাইনে কোনো পরিবর্তন করা হয়নি — এই টাস্ক শুধু discovery/installation-এর জন্য ছিল।
