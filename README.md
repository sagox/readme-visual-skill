EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**Turn any repo or git diff into 58-icon stack strips, interactive HTML/React TSX architectures, editable `.drawio` diagrams, and 100/100 anti-slop READMEs — 711 KB offline Rust binary (~3 ms).**

![readme-visual-skill live WASM Studio and dark/light visual generation demo](docs/screenshots/hero.gif)

```bash
# 1. Zero-install CLI (downloads & SHA-256 verifies release binary)
npx readme-visual-skill icons --list rust,hono,drizzle,typst --mode both --out docs/icons --picture

# 2. Agent Skill (Claude Code, Codex, Cursor, Gemini CLI, OpenCode, Antigravity)
npx skills add sagox/readme-visual-skill

# 3. Homebrew (macOS & Linux)
brew install sagox/tap/readme-visual-skill
```

[Live Rust-WASM Studio](https://sagox.github.io/readme-visual-skill/) · [Visual Showcase Gallery](SHOWCASE.md) · [Interactive Walkthrough Demo](docs/walkthrough.html) · [React TSX Output](docs/ArchitectureFlow.tsx) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [Changelog](CHANGELOG.md)

### 2×2 Visual Showcase (Generated 100% Offline)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill adaptive dark/light hero SVG" src="docs/hero-dark.svg" width="100%" />
</picture>

| Clustered Auto-Flow (`flow --from .` · 58 Icons) | 1-Line Tech Stack Strip (`icons` · Zero CDNs) |
|---|---|
| ![Auto-Scanned Clustered Flow Preview](docs/flow-preview.svg) | ![58-Icon Adaptive Stack Strip Preview](docs/showcase/icon-strip-dark.svg) |
| **Full-Stack Hono + Typst (`SHOWCASE.md`)** | **Before → After (`20/100 → 100/100`)** |
| ![Full-Stack Hono and Typst Clustered Architecture](docs/showcase/fullstack-hono.svg) | ![Before and after README transformation from 20/100 to 100/100](docs/before-after.svg) |

See **[SHOWCASE.md](SHOWCASE.md)** for AI SaaS, MCP Server, and Blood Toolchain diagrams, **[docs/bench-preview.svg](docs/bench-preview.svg)** for benchmark cards, and **[Live Browser WASM Studio](docs/screenshots/studio-live.png)**.

---

## Install

```bash
# 1. Zero-install npx CLI (SHA-256 verified against GitHub Releases)
npx readme-visual-skill --help

# 2. Agent Skill (Claude Code, Codex, Cursor, Gemini CLI, OpenCode, Antigravity)
npx skills add sagox/readme-visual-skill

# 3. Homebrew (macOS & Linux)
brew install sagox/tap/readme-visual-skill

# 4. Linux / macOS static release binary (verifies SHA-256)
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh

# 5. Build from source (0 external crates — compiles offline with Cargo)
cargo install --git https://github.com/sagox/readme-visual-skill
```

---

## CLI Usage

```bash
# 1-Line Adaptive Stack Icon Strip (58 vector brand marks, zero external SVGs/CDNs)
readme-visual-skill icons --list rust,hono,drizzle,neon,typst,aseprite,trino --mode both --out docs/icons --picture
readme-visual-skill icons --from . --theme obsidian --mode both --out docs/icons --picture

# Interactive Step-Through Architecture & Git-Diff Explainer (highlights [CHANGED] files)
readme-visual-skill explain . --diff HEAD~1 --theme obsidian --out docs/walkthrough.html
readme-visual-skill explain . --changed-files src/api.ts,db/schema.sql --format json

# Zero-DSL Auto-Architecture: emit dark/light SVG, editable .drawio, or interactive React TSX
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg
readme-visual-skill flow --from . --format drawio --out docs/flow.drawio
readme-visual-skill flow --from . --format react --out docs/ArchitectureFlow.tsx

# Or pass an explicit clustered pipeline DSL with [tag] brand marks & [group:Label] clusters
readme-visual-skill flow \
  --spec "Hono [hono][group:Edge] -[queue]-> Turborepo [turborepo][group:Core], Inngest [inngest][group:Core]; Turborepo [turborepo][group:Core] -[query]-> Drizzle [drizzle][group:Data] -> Neon [neon][group:Data]" \
  --title "Full-Stack Hono & Turborepo" --theme obsidian --mode dark --out docs/showcase/fullstack-hono.svg

# Transform any repo into an outcome-first README blueprint (6 archetypes) + walkthrough.html
readme-visual-skill transform . --theme swiss --out docs
readme-visual-skill transform . --html --theme obsidian --out docs
readme-visual-skill transform . --archetype mcp-server --theme obsidian --write

# Audit README (0-100 across 10 checks) + Anti-Slop Hype, Agent, Design, Security & MCP Readiness
readme-visual-skill audit . --format text --strict --min-score 100

# Auto-inspect manifests & write 4-SVG visual kit
readme-visual-skill scaffold . --theme swiss --out docs --write

# Generate adaptive 1200x400 dark + light hero SVGs and print <picture> Markdown
readme-visual-skill hero \
  --title "my-project" \
  --subtitle "Fast offline developer CLI" \
  --metrics "711 KB binary,MIT License,MCP Ready" \
  --theme obsidian --mode both --out docs/hero.svg --picture

# Render reproducible benchmark comparison SVG card
readme-visual-skill bench-card \
  --title "Cold-Start Latency" --metric "Latency (ms)" \
  --rows "my-project:3.3:ms,Python Baseline:25.0:ms" \
  --theme terminal --mode dark --out docs/bench.svg

# Shell completions
readme-visual-skill completion bash
```

---

## Measured Performance (`./bench/run_bench.sh`)

| Workload | `readme-visual-skill` (711 KB binary) | Throughput | Python3 Stdlib Baseline | External Deps |
|---|---:|---:|---:|---:|
| `audit` (414-line README + link & readiness check) | **6.80 ms** | **147 ops/s** | 46.30 ms (**6.81x** faster) | **0 crates** |
| `hero` (`1200x400` dark + light SVG pair) | **3.55 ms** | **282 ops/s** | 41.07 ms (**11.58x** faster) | **0 crates** |
| `flow` (clustered DAG SVG + 58 brand marks) | **3.31 ms** | **302 ops/s** | 25.02 ms (**7.56x** faster) | **0 crates** |
| `bench-card` (auto-scaled SVG bar card) | **3.15 ms** | **317 ops/s** | — | **0 crates** |

*Methodology: Median of 15 runs on Linux x86_64 ([bench/run_bench.sh](bench/run_bench.sh)). `readme-visual-skill` performs full 10-check auditing, anti-slop hype-prose scanning, `AGENTS.md`/`AI.md`/`DESIGN.md`/`gemini-extension.json`/`server.json`/`readme.spec.json`/`.vscode/tasks.json` readiness checks, XML-escaped typography sizing, and clustered DAG layout; the Python3 baseline only runs minimal regex/template emission.*

---

## Reference: 58 Brand Icons, 10 Audit Checks & 4 Surfaces

### 58 Vector Brand Icons & Zero-DSL Scanning

Pass `--from <dir>` to scan `Cargo.toml`, `go.mod`, `package.json`, `pyproject.toml`, `turbo.json`, `biome.json`, `typst.toml`, `Blood.toml`, `Dockerfile`, `docker-compose.yml`, `.github/workflows/`, `.mcp.json`, `server.json`, `gemini-extension.json`, `readme.spec.json`, `SKILL.md`, `AGENTS.md`, `AI.md`, `DESIGN.md`, `guides/index.json`, `prisma/`, `drizzle.config.*`, `vercel.json`, `wrangler.toml`, `Chart.yaml`, and `*.tf`.

Explicit `[tag]` + `[group:Label]` syntax and `icons --list` span **58 ecosystems** with crisp `currentColor` vector marks: `rust`, `go`, `python`, `ts`/`typescript`, `js`, `react`, `nextjs`, `svelte`, `vue`, `tailwind`, `vite`, `bun`, `deno`, `hono`, `turborepo`/`turbo`, `biome`, `inngest`, `herdr`, `alma`, `typst`, `aseprite`, `presto`, `trino`, `docker`, `kubernetes`/`k8s`, `helm`, `argo`, `terraform`, `aws`, `gcp`, `vercel`, `cloudflare`/`cf`, `postgres`, `neon`, `supabase`, `sqlite`, `duckdb`, `redis`, `drizzle`, `prisma`, `clerk`, `stripe`, `airflow`, `spark`, `kafka`, `graphql`, `grpc`, `wasm`, `claude`, `anthropic`, `codex`, `openai`, `gemini`, `cursor`, `mcp`, `github`, `linux`, and `blood`.

### 10 Audit Checks (10 pts each = 100 pts) + Anti-Slop & Agent Readiness

1. `visual_above_fold` — image, `<picture>`, or `.svg`/`.gif` reference in top 40 lines
2. `adaptive_picture` — `<picture>` with `(prefers-color-scheme: dark)` and `(prefers-color-scheme: light)` sources
3. `one_command_install` — 1-command install (`npx`, `brew`, `curl`, `cargo`, `uvx`, `go install`) in top 45 lines
4. `metric_led_title` — concrete size, latency, zero-dep, or measurable claim in top 15 lines
5. `emoji_discipline` — at most 2 emojis total and zero emoji-prefixed bullet lines
6. `no_ascii_box_art` — flags misaligned ASCII / Unicode box-drawing diagrams outside `mermaid` blocks
7. `no_broken_local_links` — verifies local relative image/doc paths against repository files
8. `limitations_section` — explicit `Limitations & Non-Goals` heading
9. `language_switcher` — multilingual switcher in top 25 lines
10. `license_and_skill` — `LICENSE` reference plus `SKILL.md` / `.mcp.json` / `server.json` / `npx skills add` discoverability

`audit` also reports an **Agent, Anti-Slop, Security & License Readiness** diagnostic detecting AI-slop hype phrases outside code blocks (`"blazingly fast"`, `"revolutionize"`, `"game-changing"`, `"seamlessly"`, etc.), `AGENTS.md`, `CLAUDE.md`, `AI.md`, `DESIGN.md`, `guides/index.json`, `.claude-plugin/plugin.json`, `gemini-extension.json`, `.mcp.json`, `server.json`, `readme.spec.json`, `.vscode/tasks.json` (`runOn: folderOpen`) / MCP shell-pipe warnings, `skills/*/SKILL.md`, and `LICENSE` type (`MIT`, `Apache-2.0`, `MITNC-1.0`, `LicenseRef-MITNC-1.0`, or `missing`).

### Four Surfaces, One Pure-Rust `std` Core

1. **Native CLI & `npx` (`readme-visual-skill`)**: 711 KB stripped binary compiled offline with zero third-party crates, or zero-install via `npx readme-visual-skill`.
2. **Strict-CSP WASM Studio ([GitHub Pages](https://sagox.github.io/readme-visual-skill/))**: `< 300 KB` Rust-WASM bundle running in browser RAM (`connect-src 'self'`, zero uploads) with **Icon Strip**, **System Flow** (`Download .svg` & `Download .tsx`), **Explain / Diff**, **Transform** (`walkthrough.html`), **Hero**, **Benchmark**, and **README Audit** tabs.
3. **Dual-Framed MCP 2.x Server (`readme-visual-skill mcp`)**: Negotiates `2025-11-25` & `2024-11-05` and exposes **8 tools** (`explain_repo`, `audit_readme`, `generate_hero_svg`, `generate_flow_svg` with `svg` | `drawio` | `react`, `generate_icon_strip_svg`, `generate_bench_card`, `scaffold_visual_kit`, `transform_readme`) packaged for Claude Code (`.claude-plugin/plugin.json`), Codex (`.codex-plugin/plugin.json`), Cursor (`.cursor-plugin/plugin.json`), Gemini CLI (`gemini-extension.json`), MCP Registry (`server.json`), and Antigravity (`mcp_config.json`, `.agents/skills/`).
   ```json
   {
     "mcpServers": {
       "readme-visual-skill": {
         "command": "readme-visual-skill",
         "args": ["mcp"]
       }
     }
   }
   ```
   Or run via unprivileged Docker (`USER nobody`):
   ```bash
   docker build -t readme-visual-skill .
   docker run --rm -i readme-visual-skill
   ```
4. **GitHub Actions Gate (`action.yml`)**:
   ```yaml
   - uses: sagox/readme-visual-skill@v0.6.0
     with:
       path: "."
       min-score: "100"
       strict: "true"
   ```

---

## Limitations & Non-Goals

- **Heuristic text width estimation:** Pure-Rust `std` SVG layout estimates character widths deterministically without loading system TrueType fonts or headless Chromium; extreme CJK/monospace edge cases may wrap conservatively.
- **Static SVG, `.drawio`, React TSX & self-contained HTML output:** Generates clean vector SVGs (`hero`, `flow`, `icons`, `bench-card`), `<mxfile>` draw.io XML, `ArchitectureFlow.tsx`, and offline `walkthrough.html` pages; does not capture interactive screenshots of live GUIs or render arbitrary Graphviz/Mermaid grammars.
- **Offline link scope:** `audit` verifies local relative paths inside the repository tree and intentionally skips remote HTTP/HTTPS URL checks to stay 100% offline.

## License

MIT — see [LICENSE](LICENSE).

---

**Related Local-First Tools:** [devpad](https://github.com/sagox/devpad) (offline Go/WASM dev scratchpad & secret redactor/MCP/JWT inspector) · [thinkxray](https://github.com/sagox/thinkxray) (local coding-agent MCP bloat doctor & token-burn X-Ray) · [planpeek](https://github.com/sagox/planpeek) (offline Postgres `EXPLAIN` plan diff & SQL migration auditor)
