---
name: readme-visual-skill
description: Zero-dependency README transformer (6 archetypes + interactive step-through & git-diff explain walkthroughs), visual auditor (0-100 across 10 checks + AGENTS.md/AI.md/DESIGN.md/guides/index.json/server.json/safety/MITNC-1.0 readiness), and clustered dark/light SVG + draw.io generator (hero banners, 54-icon [group:Cluster] flow --from ., benchmark cards) via CLI, npx, MCP, or WASM.
---
# readme-visual-skill Agent Skill

Install across Claude Code, Codex, Cursor, OpenCode, and Antigravity, or run zero-install via `npx`:

```bash
npx skills add sagox/readme-visual-skill
npx readme-visual-skill audit . --strict --min-score 100
```

## Core Commands

```bash
readme-visual-skill explain . --diff HEAD~1 --out docs/walkthrough.html
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg
readme-visual-skill flow --from . --format drawio --out docs/flow.drawio
readme-visual-skill flow --spec "Hono [hono][group:Edge] -[queue]-> Inngest [inngest][group:Core] -> Neon [neon][group:Data]" --out docs/flow.svg
readme-visual-skill transform . --theme swiss --out docs --write
readme-visual-skill transform . --html --theme obsidian --out docs
readme-visual-skill audit . --strict --min-score 100
readme-visual-skill scaffold . --theme swiss --out docs --write
```

## MCP Server (`readme-visual-skill mcp`)

7 deterministic tools over `stdio` (`2025-11-25` & `2024-11-05` JSON-RPC 2.0):
`explain_repo`, `transform_readme`, `audit_readme`, `generate_hero_svg`, `generate_flow_svg` (SVG or `format: "drawio"`), `generate_bench_card`, `scaffold_visual_kit`.
