EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**Stop shipping ugly, broken READMEs. Clustered `flow --from .` architecture diagrams across 48 brand vector icons, interactive HTML walkthroughs (`transform --html`), 6-archetype README rewriting, and 10-check `audit` + `AGENTS.md`/`AI.md`/`DESIGN.md`/`guides/index.json`/`server.json`/safety readiness in ~2 ms offline.**

![README transformation from 20/100 to 100/100 with clustered 48-icon SVGs and HTML walkthrough](docs/screenshots/hero.gif)

```bash
# Agent Skill (Claude Code, Codex, Cursor, OpenCode, Antigravity)
npx skills add sagox/readme-visual-skill
```

[Live Rust-WASM Studio](https://sagox.github.io/readme-visual-skill/) · [Visual Showcase Gallery](SHOWCASE.md) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [Benchmark Script](bench/run_bench.sh) · [Changelog](CHANGELOG.md)

### Live Browser WASM Studio (Zero Uploads)

![Live Rust-WASM Studio rendering 48-icon Full-Stack AI flow offline in browser](docs/screenshots/studio-live.png)

### Visual Output Gallery (Generated Offline by `readme-visual-skill`)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill adaptive dark/light hero SVG" src="docs/hero-dark.svg" width="100%" />
</picture>

| Clustered Auto-Flow (`readme-visual-skill flow --from .`) | Benchmark Card (`readme-visual-skill bench-card`) |
|---|---|
| ![Auto-Scanned Clustered Flow Preview](docs/flow-preview.svg) | ![Benchmark Card Preview](docs/bench-preview.svg) |

See **[SHOWCASE.md](SHOWCASE.md)** for Full-Stack AI SaaS, Local MCP Server, and Blood Toolchain clustered diagrams + [`docs/walkthrough.html`](docs/walkthrough.html).

### Measured Performance (`./bench/run_bench.sh`)

| Workload | `readme-visual-skill` (634.5 KB binary) | Throughput | Python3 Stdlib Baseline | External Deps |
|---|---:|---:|---:|---:|
| `audit` (414-line README + local link & readiness check) | **2.61 ms** | **383 ops/s** | 22.85 ms (**8.75x** faster) | **0 crates** |
| `hero` (`1200x400` dark + light SVG pair) | **1.81 ms** | **552 ops/s** | 22.30 ms (**12.31x** faster) | **0 crates** |
| `flow` (clustered DAG SVG + 48 brand marks) | **1.75 ms** | **573 ops/s** | 13.11 ms (**7.51x** faster) | **0 crates** |
| `bench-card` (auto-scaled SVG bar card) | **1.64 ms** | **609 ops/s** | — | **0 crates** |

*Methodology: Median of 15 runs on Linux x86_64 (`bench/run_bench.sh`). `readme-visual-skill` performs full 10-check auditing, `AGENTS.md`/`AI.md`/`DESIGN.md`/`guides/index.json`/`server.json`/`.vscode/tasks.json` readiness checks, XML-escaped typography sizing, and clustered DAG layout; the Python3 baseline only runs minimal regex/template emission.*

---

## Install

```bash
# 1. Agent Skill (Claude Code, Codex, Cursor, OpenCode, Antigravity)
npx skills add sagox/readme-visual-skill

# 2. Homebrew (macOS & Linux)
brew install sagox/tap/readme-visual-skill

# 3. Linux / macOS static release binary (verifies SHA-256)
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh

# 4. Build from source (0 external crates — compiles offline with Cargo)
cargo install --git https://github.com/sagox/readme-visual-skill
```

---

## CLI Usage

```bash
# Zero-DSL Auto-Architecture: scan any repo & synthesize a clustered brand-icon SVG automatically
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg

# Or pass an explicit clustered pipeline DSL with [tag] brand marks & [group:Label] containers (48 ecosystems)
readme-visual-skill flow \
  --spec "Next.js UI [nextjs][group:Client & Edge] -[edge]-> Vercel [vercel][group:Client & Edge], Clerk [clerk][group:Client & Edge]; Vercel [vercel][group:Client & Edge] -[query]-> Drizzle [drizzle][group:Data] -> Neon [neon][group:Data]" \
  --title "System Architecture" --theme obsidian --mode dark --out docs/flow.svg

# Transform any repo into an outcome-first README blueprint (preserving real commands) + interactive HTML walkthrough
readme-visual-skill transform . --theme swiss --out docs
readme-visual-skill transform . --html --theme obsidian --out docs
readme-visual-skill transform . --archetype mcp-server --theme obsidian --write

# Audit README (0-100 across 10 checks) + Agent, Design, Security & MCP Readiness; fail CI below 85
readme-visual-skill audit . --format text --strict --min-score 85

# Auto-inspect manifests & write 4-SVG visual kit
readme-visual-skill scaffold . --theme swiss --out docs --write

# Generate adaptive 1200x400 dark + light hero SVGs and print <picture> Markdown
readme-visual-skill hero \
  --title "my-project" \
  --subtitle "Fast offline developer CLI" \
  --metrics "634 KB binary,MIT License,MCP Ready" \
  --theme obsidian --mode both --out docs/hero.svg --picture

# Render reproducible benchmark comparison SVG card
readme-visual-skill bench-card \
  --title "Cold-Start Latency" --metric "Latency (ms)" \
  --rows "my-project:1.8:ms,Python Baseline:22.3:ms" \
  --theme terminal --mode dark --out docs/bench.svg

# Shell completions
readme-visual-skill completion bash
```

### Clustered Architecture (`[group:Label]`) & 48 Brand Vector Icons

Pass `--from <dir>` to `readme-visual-skill flow` (or `repo_path` to MCP `generate_flow_svg`) to scan `Cargo.toml`, `go.mod`, `package.json`, `pyproject.toml`, `Blood.toml`, `Dockerfile`, `docker-compose.yml`, `.github/workflows/`, `.mcp.json`, `server.json`, `SKILL.md`, `AGENTS.md`, `AI.md`, `DESIGN.md`, `guides/index.json`, `prisma/`, `drizzle.config.*`, `vercel.json`, `wrangler.toml`, `Chart.yaml`, and `*.tf` — automatically synthesizing a multi-cluster `Client & Interface -> Core Runtime -> Data & Output / Runtime & CI` SVG with zero hand-written DSL.

Explicit `[tag]` + `[group:Label]` syntax (`Next.js [nextjs][group:Client & Edge]`, `Drizzle [drizzle][group:Data]`) and automatic keyword/alias matching (`k8s` -> `kubernetes`, `cf` -> `cloudflare`, `pg` -> `postgres`, `tf` -> `terraform`) span **48 ecosystems** with distinct geometric brand vector marks: `rust`, `go`, `python`, `ts`/`typescript`, `js`, `react`, `nextjs`, `svelte`, `vue`, `tailwind`, `vite`, `bun`, `deno`, `docker`, `kubernetes`/`k8s`, `helm`, `argo`, `terraform`, `aws`, `gcp`, `vercel`, `cloudflare`/`cf`, `postgres`, `neon`, `supabase`, `sqlite`, `duckdb`, `redis`, `drizzle`, `prisma`, `clerk`, `stripe`, `airflow`, `spark`, `kafka`, `graphql`, `grpc`, `wasm`, `claude`, `anthropic`, `codex`, `openai`, `gemini`, `cursor`, `mcp`, `github`, `linux`, and `blood`.

### Project-Native README Transformation & Interactive HTML Walkthrough (`transform --html`)

`readme-visual-skill transform` inspects repository manifests and existing `README.md` commands, classifies the repository (or accepts `--archetype`) into **6 project-native archetypes** (`cli`, `agent-skill`, `mcp-server`, `library-sdk`, `web-app`, `research`), preserves real install/quickstart commands, and emits a self-contained, zero-egress 4-step interactive `docs/walkthrough.html` (`connect-src 'none'`, dark/light toggle, architecture SVG, and readiness audit).

By default, `transform` prints the blueprint without touching existing files; `--html` writes `docs/walkthrough.html`, `--write` emits `README.transformed.md` + `docs/walkthrough.html` + `docs/{hero-dark,hero-light,architecture,bench-card}.svg`, and `--in-place` updates `README.md` directly.

### 10 Audit Checks (10 pts each = 100 pts) + Agent, Design, Security & MCP Readiness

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

`audit` also reports an **Agent, Security & License Readiness** diagnostic summary detecting `AGENTS.md`, `CLAUDE.md`, `AI.md`, `DESIGN.md`, `guides/index.json`, `.claude-plugin/plugin.json`, `.mcp.json`, `server.json`, `.vscode/tasks.json` (`runOn: folderOpen`) / MCP shell-pipe warnings, `skills/*/SKILL.md`, and `LICENSE` type (`MIT`, `Apache-2.0`, `MITNC-1.0`, `LicenseRef-MITNC-1.0`, or `missing`) without breaking 0–100 score compatibility.

---

## Four Surfaces, One Pure-Rust `std` Core

1. **Native CLI (`readme-visual-skill`)**: 634.5 KB stripped binary compiled offline with zero third-party crates.
2. **Strict-CSP WASM Studio ([GitHub Pages](https://sagox.github.io/readme-visual-skill/))**: `< 300 KB` Rust-WASM bundle running in browser RAM (`connect-src 'self'`, zero uploads) with live theme switching, **Flow: Clustered Full-Stack (48 Icons)** preset, **Transform** archetype blueprint inspector with 1-click `walkthrough.html` download, `.svg` download, `<picture>` copy, and `#preset=` URL sharing.
3. **Dual-Framed MCP 2.x Server (`readme-visual-skill mcp`)**: Negotiates `2025-11-25` & `2024-11-05` and exposes 6 tools (`audit_readme`, `generate_hero_svg`, `generate_flow_svg` with `spec` or `repo_path`, `generate_bench_card`, `scaffold_visual_kit`, `transform_readme` with `walkthrough_html`) over `Content-Length` and newline-delimited JSON-RPC 2.0, packaged for Claude Code (`.claude-plugin/plugin.json`), Codex (`.codex-plugin/plugin.json`), Cursor (`.cursor-plugin/plugin.json`), and Antigravity (`mcp_config.json`, `.agents/skills/`).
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
   - uses: sagox/readme-visual-skill@v0.4.0
     with:
       path: "."
       min-score: "85"
       strict: "true"
   ```

---

## Limitations & Non-Goals

- **Heuristic text width estimation:** Pure-Rust `std` SVG layout estimates character widths deterministically without loading system TrueType fonts or headless Chromium; extreme CJK/monospace edge cases may wrap conservatively.
- **Static SVG & self-contained HTML output:** Generates clean vector SVGs (`hero`, `flow`, `bench-card`) and offline `walkthrough.html` pages; does not capture interactive screenshots of live GUIs or render arbitrary Graphviz/Mermaid grammars.
- **Offline link scope:** `audit` verifies local relative paths inside the repository tree and intentionally skips remote HTTP/HTTPS URL checks to stay 100% offline.

## License

MIT — see [LICENSE](LICENSE).

---

**Related Local-First Tools:** [devpad](https://github.com/sagox/devpad) (offline Rust/Go dev scratchpad & MCP/JWT inspector) · [thinkxray](https://github.com/sagox/thinkxray) (local coding-agent session & token-burn X-Ray) · [planpeek](https://github.com/sagox/planpeek) (offline Postgres `EXPLAIN` plan diff & MCP analyzer)
