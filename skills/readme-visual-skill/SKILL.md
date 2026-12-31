---
name: readme-visual-skill
description: Zero-dependency README transformer (6 archetypes + interactive step-through & git-diff explain walkthroughs), anti-slop visual auditor (0-100 across 10 checks + AGENTS.md/AI.md/DESIGN.md/gemini-extension.json/server.json/readme.spec.json/safety/MITNC-1.0 readiness), 58-icon strip generator, and clustered dark/light SVG + draw.io + React TSX exporter via CLI, npx, MCP, or WASM.
---
# readme-visual-skill Agent Skill

Use `readme-visual-skill` whenever creating, transforming, auditing, explaining, or upgrading a repository `README.md` so it converts skeptical engineers on first screen without ASCII box-drawing slop, hype prose, emoji bloat, or broken dark/light contrast.

## Quick Install

```bash
npx skills add sagox/readme-visual-skill
npx readme-visual-skill audit . --strict --min-score 100
```

Or install the single `< 1 MB` native CLI binary:

```bash
brew install sagox/tap/readme-visual-skill
# or
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh
```

## Mandatory Workflow

1. **Audit existing README (0-100 across 10 checks) + Agent, Design, Security & Anti-Slop Readiness:**
   ```bash
   readme-visual-skill audit . --format text
   readme-visual-skill audit . --strict --min-score 100
   ```
   Checks enforced: above-the-fold visual proof (top 40 lines), adaptive `<picture>` dark/light SVG, 1-command install (top 45 lines), metric-led title/subtitle, emoji cap (`<= 2`, zero emoji bullets), ASCII box-drawing art detection, local link verification, `Limitations & Non-Goals` section, multilingual switcher, and `LICENSE` + Skill/MCP discoverability. Also surfaces `AGENTS.md`, `CLAUDE.md`, `AI.md`, `DESIGN.md`, `guides/index.json`, `.claude-plugin/plugin.json`, `gemini-extension.json`, `.mcp.json`, `server.json`, `readme.spec.json`, `.vscode/tasks.json` / MCP shell safety warnings, AI-slop hype phrases, `skills/*/SKILL.md`, and `LICENSE` classification (`MIT`, `Apache-2.0`, `MITNC-1.0`, `LicenseRef-MITNC-1.0`, or `missing`).

2. **Explain Architecture & Git-Diff Impact (`explain --diff`):**
   ```bash
   readme-visual-skill explain . --diff HEAD~1 --theme obsidian --out docs/walkthrough.html
   readme-visual-skill explain . --changed-files src/api.ts,db/schema.sql --format json
   ```
   Emits a self-contained, strict-CSP (`connect-src 'none'`) interactive `walkthrough.html` with `Prev`/`Next`, `Step 1..N` pills, `←`/`→` keyboard navigation, click-to-highlight SVG nodes/clusters/incident edges, and `[CHANGED]` file cards.

3. **Generate Adaptive Tech-Stack Icon Strips (`icons` · 58 Vector Brand Marks):**
   ```bash
   readme-visual-skill icons --list rust,hono,drizzle,neon,typst,aseprite,trino --mode both --out docs/icons --picture
   readme-visual-skill icons --from . --theme obsidian --mode both --out docs/icons --picture
   ```

4. **Transform repo into an outcome-first README blueprint + SVGs + interactive HTML walkthrough:**
   ```bash
   readme-visual-skill transform . --theme swiss --out docs
   readme-visual-skill transform . --html --theme obsidian --out docs
   readme-visual-skill transform . --theme obsidian --out docs --write
   ```
   Supports 6 archetypes (`cli`, `agent-skill`, `mcp-server`, `library-sdk`, `web-app`, `research`).

5. **Generate clustered dark/light SVGs, `.drawio`, or interactive React TSX (`--format react`) with 58 brand vector icons:**
   ```bash
   # Zero-DSL auto-architecture scan (SVG, editable draw.io XML, or interactive ArchitectureFlow.tsx)
   readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg
   readme-visual-skill flow --from . --format drawio --out docs/flow.drawio
   readme-visual-skill flow --from . --format react --out docs/ArchitectureFlow.tsx

   # 1200x400 adaptive dark/light hero banner + <picture> Markdown
   readme-visual-skill hero \
     --title "your-project" \
     --subtitle "Zero-dependency local tool — <3 ms offline" \
     --metrics "698 KB binary,MIT License,MCP Ready" \
     --theme obsidian --mode both --out docs/hero.svg --picture

   # Explicit clustered architecture flow SVG with 58 [tag] brand marks & [group:Label] containers
   readme-visual-skill flow \
     --spec "Hono [hono][group:Edge] -[queue]-> Turborepo [turborepo][group:Core], Drizzle [drizzle][group:Data] -> Neon [neon][group:Data], Inngest [inngest][group:Core]" \
     --title "System Architecture" --theme obsidian --mode dark --out docs/flow.svg

   # Reproducible benchmark comparison card
   readme-visual-skill bench-card \
     --title "Latency Comparison" --metric "Latency (ms)" \
     --rows "your-tool:1.8:ms,Python Baseline:22.3:ms" \
     --theme terminal --mode dark --out docs/bench.svg
   ```

## Offline MCP Server (`readme-visual-skill mcp`)

Exposes 8 deterministic tools over stdio (`2025-11-25` & `2024-11-05`, `Content-Length` and newline-delimited JSON-RPC 2.0):
- `explain_repo` (step-by-step architectural walkthrough + `[CHANGED]` file mapping + `walkthrough_html`)
- `transform_readme` (returns `transformed_readme`, `walkthrough_html`, and SVGs)
- `audit_readme`
- `generate_hero_svg`
- `generate_flow_svg` (accepts `spec` OR zero-DSL `repo_path` / `files`, plus `format: "svg" | "drawio" | "react"`)
- `generate_icon_strip_svg` (renders adaptive dark/light SVG icon strips from `items`, `repo_path`, or `files`)
- `generate_bench_card`
- `scaffold_visual_kit`
