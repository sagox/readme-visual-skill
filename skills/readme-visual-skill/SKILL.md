---
name: readme-visual-skill
description: Zero-dependency README transformer (6 archetypes + interactive HTML walkthroughs), visual auditor (0-100 across 10 checks + AGENTS.md/AI.md/DESIGN.md/guides/index.json/server.json/safety/MITNC-1.0 readiness), and clustered dark/light SVG generator (hero banners, 48-icon [group:Cluster] flow --from ., benchmark cards) via CLI, MCP, or WASM.
---
# readme-visual-skill Agent Skill

Use `readme-visual-skill` whenever creating, transforming, auditing, or upgrading a repository `README.md` so it converts skeptical engineers on first screen without ASCII box-drawing slop, emoji bloat, or broken dark/light contrast.

## Quick Install

```bash
npx skills add sagox/readme-visual-skill
```

Or install the single `< 1 MB` native CLI binary:

```bash
brew install sagox/tap/readme-visual-skill
# or
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh
```

## Mandatory Workflow

1. **Audit existing README (0-100 across 10 checks) + Agent, Design, Security & MCP Readiness:**
   ```bash
   readme-visual-skill audit . --format text
   readme-visual-skill audit . --strict --min-score 90
   ```
   Checks enforced: above-the-fold visual proof (top 40 lines), adaptive `<picture>` dark/light SVG, 1-command install (top 45 lines), metric-led title/subtitle, emoji cap (`<= 2`, zero emoji bullets), ASCII box-drawing art detection, local link verification, `Limitations & Non-Goals` section, multilingual switcher, and `LICENSE` + Skill/MCP discoverability. Also surfaces `AGENTS.md`, `CLAUDE.md`, `AI.md`, `DESIGN.md`, `guides/index.json`, `.claude-plugin/plugin.json`, `.mcp.json`, `server.json`, `.vscode/tasks.json` / MCP shell safety warnings, `skills/*/SKILL.md`, and `LICENSE` classification (`MIT`, `Apache-2.0`, `MITNC-1.0`, `LicenseRef-MITNC-1.0`, or `missing`).

2. **Transform repo into an outcome-first README blueprint + SVGs + interactive HTML walkthrough:**
   ```bash
   # Dry-run blueprint (extracts existing commands, detects archetype & stack tags)
   readme-visual-skill transform . --theme swiss --out docs

   # Emit interactive zero-egress docs/walkthrough.html only
   readme-visual-skill transform . --html --theme obsidian --out docs

   # Write README.transformed.md + docs/*.svg + docs/walkthrough.html (or pass --in-place)
   readme-visual-skill transform . --theme obsidian --out docs --write
   ```
   Supports 6 archetypes (`cli`, `agent-skill`, `mcp-server`, `library-sdk`, `web-app`, `research`).

3. **Generate clustered dark/light SVGs with 48 brand vector icons or zero-DSL `--from`:**
   ```bash
   # Zero-DSL auto-architecture scan directly from any repository directory (auto-clustered)
   readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg

   # 1200x400 adaptive dark/light hero banner + <picture> Markdown
   readme-visual-skill hero \
     --title "your-project" \
     --subtitle "Zero-dependency local tool — <3 ms offline" \
     --metrics "634 KB binary,MIT License,MCP Ready" \
     --theme obsidian --mode both --out docs/hero.svg --picture

   # Explicit clustered architecture flow SVG with [tag] brand marks & [group:Label] containers
   readme-visual-skill flow \
     --spec "Next.js UI [nextjs][group:Client & Edge] -[edge]-> Vercel [vercel][group:Client & Edge], Clerk [clerk][group:Client & Edge]; Vercel [vercel][group:Client & Edge] -[query]-> Drizzle [drizzle][group:Data] -> Neon [neon][group:Data]" \
     --title "System Architecture" --theme obsidian --mode dark --out docs/flow.svg

   # Reproducible benchmark comparison card
   readme-visual-skill bench-card \
     --title "Latency Comparison" --metric "Latency (ms)" \
     --rows "your-tool:1.8:ms,Python Baseline:22.3:ms" \
     --theme terminal --mode dark --out docs/bench.svg
   ```

## Offline MCP Server (`readme-visual-skill mcp`)

Exposes 6 deterministic tools over stdio (`2025-11-25` & `2024-11-05`, `Content-Length` and newline-delimited JSON-RPC 2.0):
- `transform_readme` (returns `transformed_readme`, `walkthrough_html`, and SVGs)
- `audit_readme`
- `generate_hero_svg`
- `generate_flow_svg` (accepts `spec` OR zero-DSL `repo_path` / `files`)
- `generate_bench_card`
- `scaffold_visual_kit`
