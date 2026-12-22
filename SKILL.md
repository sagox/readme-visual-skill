---
name: readme-visual-skill
description: Zero-dependency README transformer (6 project-native archetypes), visual auditor (0-100 across 10 checks + AGENTS.md/CLAUDE.md/MITNC-1.0 readiness), and deterministic dark/light SVG generator (hero banners, stack-icon architecture flows, benchmark cards) via CLI, MCP, or WASM.
---
# readme-visual-skill Agent Skill

Install across Claude Code, Codex, Cursor, OpenCode, and Antigravity:

```bash
npx skills add sagox/readme-visual-skill
```

## Core Commands

```bash
readme-visual-skill transform . --theme swiss --out docs --write
readme-visual-skill audit . --strict --min-score 90
readme-visual-skill scaffold . --theme swiss --out docs --write
readme-visual-skill hero --title "my-app" --subtitle "Fast offline CLI" --metrics "692 KB,MIT" --mode both --out docs/hero.svg --picture
readme-visual-skill flow --spec "Gateway [go] -[RPC]-> Engine [rust] -> Cache [redis], DB [postgres]" --out docs/flow.svg
readme-visual-skill bench-card --title "Latency" --metric "Latency (ms)" --rows "Rust:1.8:ms,Python:22.9:ms" --out docs/bench.svg
```

## MCP Tools (`readme-visual-skill mcp`)

- `transform_readme` — classify into 6 archetypes (`cli`, `agent-skill`, `mcp-server`, `library-sdk`, `web-app`, `research`), generate outcome-first README blueprint + stack-tagged SVGs + before/after score
- `audit_readme` — 10-check README score (0-100) + `AGENTS.md`/`CLAUDE.md`/plugin/`LICENSE` readiness diagnostics
- `generate_hero_svg` — `1200x400` adaptive dark/light hero SVG + `<picture>` Markdown
- `generate_flow_svg` — curved DAG/pipeline flow SVG with `[tag]` and keyword-matched tech-stack icon pills
- `generate_bench_card` — horizontal bar comparison SVG with speedup pills
- `scaffold_visual_kit` — auto-inspect repo manifests and generate a complete visual kit
