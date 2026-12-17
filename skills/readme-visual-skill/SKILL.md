---
name: readme-visual-skill
description: Zero-dependency README visual auditor (0-100 across 10 anti-slop checks) and deterministic dark/light SVG generator (1200x400 hero banners, architecture flows, benchmark cards, and adaptive <picture> kits) via CLI or MCP.
---
# readme-visual-skill Agent Skill

Use `readme-visual-skill` whenever creating, auditing, or upgrading a repository `README.md` so it converts skeptical engineers on first screen without ASCII box-drawing slop, emoji bloat, or broken dark/light contrast.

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

1. **Audit existing README (0-100 score across 10 checks):**
   ```bash
   readme-visual-skill audit . --format text
   readme-visual-skill audit . --strict --min-score 90
   ```
   Checks enforced: above-the-fold visual proof (top 40 lines), adaptive `<picture>` dark/light SVG, 1-command install (top 45 lines), metric-led title/subtitle, emoji cap (`<= 2`, zero emoji bullets), ASCII box-drawing art detection, local link verification, `Limitations & Non-Goals` section, multilingual switcher, and `LICENSE` + Skill/MCP discoverability.

2. **Scaffold full visual kit from project manifests (`Cargo.toml`, `package.json`, `go.mod`, `pyproject.toml`):**
   ```bash
   readme-visual-skill scaffold . --theme swiss --out docs --write
   ```

3. **Generate individual dark/light SVGs:**
   ```bash
   # 1200x400 adaptive dark/light hero banner + <picture> Markdown
   readme-visual-skill hero \
     --title "your-project" \
     --subtitle "Zero-dependency local tool — <3 ms offline" \
     --metrics "580 KB binary,MIT License,MCP Ready" \
     --theme obsidian --mode both --out docs/hero.svg --picture

   # Architecture pipeline flow SVG (replaces misaligned ASCII boxes)
   readme-visual-skill flow \
     --spec "Input -[parse]-> Core -> CLI, WASM, MCP" \
     --title "System Architecture" --theme swiss --mode dark --out docs/flow.svg

   # Reproducible benchmark comparison card
   readme-visual-skill bench-card \
     --title "Latency Comparison" --metric "Latency (ms)" \
     --rows "your-tool:2.1:ms,Python Baseline:48.0:ms" \
     --theme terminal --mode dark --out docs/bench.svg
   ```

## Offline MCP Server (`readme-visual-skill mcp`)

Exposes 5 deterministic tools over stdio (`Content-Length` and newline-delimited JSON-RPC 2.0):
- `audit_readme`
- `generate_hero_svg`
- `generate_flow_svg`
- `generate_bench_card`
- `scaffold_visual_kit`
