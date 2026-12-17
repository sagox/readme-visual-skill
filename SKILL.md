---
name: readme-visual-skill
description: Zero-dependency README visual auditor (0-100 across 10 anti-slop checks) and deterministic dark/light SVG generator (1200x400 hero banners, architecture flows, benchmark cards, and adaptive <picture> kits) via CLI or MCP.
---
# readme-visual-skill Agent Skill

Install across Claude Code, Codex, Cursor, OpenCode, and Antigravity:

```bash
npx skills add sagox/readme-visual-skill
```

## Core Commands

```bash
readme-visual-skill audit . --strict --min-score 90
readme-visual-skill scaffold . --theme swiss --out docs --write
readme-visual-skill hero --title "my-app" --subtitle "Fast offline CLI" --metrics "500 KB,MIT" --mode both --out docs/hero.svg --picture
readme-visual-skill flow --spec "Input -> Core -> SVG, JSON" --out docs/flow.svg
readme-visual-skill bench-card --title "Latency" --metric "Latency (ms)" --rows "Rust:1.8:ms,Python:42.0:ms" --out docs/bench.svg
```

## MCP Tools (`readme-visual-skill mcp`)

- `audit_readme` — 10-check README score (0-100) with line-numbered findings and fix snippets
- `generate_hero_svg` — `1200x400` adaptive dark/light hero SVG + `<picture>` Markdown
- `generate_flow_svg` — curved DAG/pipeline flow SVG from compact `A -> B -> C` specs
- `generate_bench_card` — horizontal bar comparison SVG with speedup pills
- `scaffold_visual_kit` — auto-inspect repo manifests and generate a complete visual kit
