# Skills — Background Timeline Note

Date: 2026-12-24
Status: যা আছে তাতেই চলবে — ৫২টা skill install আছে। বাকিগুলো পরে background-এ add করতে হবে, একটা একটা করে, কোনোটা বাদ দেওয়া যাবে না।

## Install আছে: ৫২টা
algorithmic-color-palette, apca-contrast, apple-design, better-colors, brand-color-psychology, brand-guidelines, build-color-palette, canvas-design, color-accessibility-expert, color-contrast, color-expert, color-management, color-mode-and-theme, color-motion, color-ops, color-palette, color-palette-builder, color-palette-extractor, color-scale, color-system, color-system-design, color-theory, contrast-master, critique-color, design-system, design-token, design-token-audit, design-tokens, emil-design-eng, frontend-design, frontend-ui-engineering, hallmark, impeccable, leonardo-colors, manage-color-contrast, oklch-color-space, oklch-skill, shadcn, status-colors-and-errors, taste-color, theme-factory, ui-ux-pro-max, ux-color, vercel-composition-patterns, vercel-react-best-practices, vercel-react-view-transitions, wcag-audit-perceivable-color-blindness, wcag-audit-perceivable-color-contrast, wcag-color-contrast, wcag-contrast, web-design-guidelines, webapp-testing

Location: ~/workspace/kalaboot/.agents/skills

## বাকি (পরে background-এ, একটা একটা করে)
- image-to-ui — uizze/uizze (anthropics-এ নেই, সঠিক repo uizze/uizze)
- design-taste-frontend — Leonxlnx/taste-skill, আগে fail: "No valid skills found"
- core-web-vitals — আগে try-তে count বাড়েনি, list-এ নেই
- figma — heygen-com/hyperframes, ৯০s timeout-এ fail
- accessibility — anthropics/skills
- tailwind-design-system
- নতুন ২০ candidate: frontend-design (bytedance/deer-flow), mitsuhiko/agent-stuff, 214140846/skills, makerjackie, louyunxi; design-system (oakoss — done), designing-a-design-system (thrillmade), design-systems (j4flmao); colorize (open-horizon-labs/impeccable), palette-relationships, colormason; ui-design, ui-design-patterns, ui-audit; micro-interaction, micro-interactions, motion-design, ui-animation; design-accessibility, accessibility (wundercorp)

## Notes
- hallmark: npx দিয়ে হয়নি (বড় repo, timeout) — /tmp sparse clone থেকে skills/hallmark folder সরাসরি copy করে install করা হয়েছে, 2026-12-24, 7.1 MB।
- Install পদ্ধতি: সরাসরি `npx skills add <repo> --skill <name> --yes` একটা একটা করে; batch-এ timeout হয়। বড় repo-তে sparse clone + copy কাজ করে।
- color-contrast overwrite সমস্যা: mgifford-এরটা পরে dylantarre-এরটা overwrite করেছে — mgifford সংস্করণ আর নেই।
- Security: ৭টিতে Safe / 0 alerts; ২০টিতে audit SKIPPED (GitHub rate limit, GITHUB_TOKEN নেই) — UNVERIFIED।
