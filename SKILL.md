---
name: readme-visual-skill
description: Zero-dependency README transformer (6 project-native archetypes), visual auditor (0-100 across 10 checks + AGENTS.md/AI.md/DESIGN.md/server.json/MITNC-1.0 readiness), and zero-DSL dark/light SVG generator (hero banners, 47-icon flow --from ., benchmark cards) via CLI, MCP, or WASM.
---
# readme-visual-skill Agent Skill

Install across Claude Code, Codex, Cursor, OpenCode, and Antigravity:

```bash
npx skills add sagox/readme-visual-skill
```

## Core Commands

```bash
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg
readme-visual-skill flow --spec "Next.js [nextjs] -[edge]-> Vercel [vercel], Clerk [clerk]; Vercel [vercel] -> Drizzle [drizzle] -> Neon [neon]" --out docs/flow.svg
readme-visual-skill transform . --theme swiss --out docs --write
readme-visual-skill audit . --strict --min-score 90
readme-visual-skill scaffold . --theme swiss --out docs --write
readme-visual-skill hero --title "my-app" --subtitle "Fast offline CLI" --metrics "630 KB,MIT" --mode both --out docs/hero.svg --picture
readme-visual-skill bench-card --title "Latency" --metric "Latency (ms)" --rows "Rust:3.1:ms,Python:45.4:ms" --out docs/bench.svg
```

## MCP Tools (`readme-visual-skill mcp`)

- `transform_readme` — classify into 6 archetypes (`cli`, `agent-skill`, `mcp-server`, `library-sdk`, `web-app`, `research`), generate outcome-first README blueprint + repo-synthesized SVGs + before/after score
- `audit_readme` — 10-check README score (0-100) + `AGENTS.md`/`CLAUDE.md`/`AI.md`/`DESIGN.md`/`server.json`/plugin/`LICENSE` readiness diagnostics
- `generate_hero_svg` — `1200x400` adaptive dark/light hero SVG + `<picture>` Markdown
- `generate_flow_svg` — curved DAG/pipeline flow SVG with 47 `[tag]` stack-icon pills from `spec` OR zero-DSL `repo_path` / `files` scan
- `generate_bench_card` — horizontal bar comparison SVG with speedup pills
- `scaffold_visual_kit` — auto-inspect repo manifests and generate a complete visual kit
