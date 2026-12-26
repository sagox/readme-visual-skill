---
name: readme-visual-skill
description: Zero-dependency README transformer (6 archetypes + interactive HTML walkthroughs), visual auditor (0-100 across 10 checks + AGENTS.md/AI.md/DESIGN.md/guides/index.json/server.json/safety/MITNC-1.0 readiness), and clustered dark/light SVG generator (hero banners, 48-icon [group:Cluster] flow --from ., benchmark cards) via CLI, MCP, or WASM.
---
# readme-visual-skill Agent Skill

Install across Claude Code, Codex, Cursor, OpenCode, and Antigravity:

```bash
npx skills add sagox/readme-visual-skill
```

## Core Commands

```bash
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg
readme-visual-skill flow --spec "Next.js [nextjs][group:Edge] -[edge]-> Vercel [vercel][group:Edge] -> Neon [neon][group:Data]" --out docs/flow.svg
readme-visual-skill transform . --theme swiss --out docs --write
readme-visual-skill transform . --html --theme obsidian --out docs
readme-visual-skill audit . --strict --min-score 90
readme-visual-skill scaffold . --theme swiss --out docs --write
```

## MCP Server (`readme-visual-skill mcp`)

6 deterministic tools over `stdio` (`2025-11-25` & `2024-11-05` JSON-RPC 2.0):
`transform_readme`, `audit_readme`, `generate_hero_svg`, `generate_flow_svg`, `generate_bench_card`, `scaffold_visual_kit`.
