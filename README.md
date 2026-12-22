EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**Stop shipping ugly, broken READMEs. Transform repos across 6 archetypes, audit 10 conversion checks + `AGENTS.md`/`CLAUDE.md`/`MITNC-1.0` readiness, and render stack-icon dark/light SVGs in ~2 ms offline.**

![README transformation from 20/100 to 100/100 with stack-icon dark/light SVGs](docs/screenshots/hero.gif)

```bash
# Agent Skill (Claude Code, Codex, Cursor, OpenCode, Antigravity)
npx skills add sagox/readme-visual-skill
```

[Live Rust-WASM Studio](https://sagox.github.io/readme-visual-skill/) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [Benchmark Script](bench/run_bench.sh) · [Changelog](CHANGELOG.md)

### Live Browser WASM Studio (Zero Uploads)

![Live Rust-WASM Studio rendering stack-icon flow offline in browser](docs/screenshots/studio-live.png)

### Visual Output Gallery (Generated Offline by `readme-visual-skill`)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill adaptive dark/light hero SVG" src="docs/hero-dark.svg" width="100%" />
</picture>

| Stack-Icon Flow (`readme-visual-skill flow`) | Benchmark Card (`readme-visual-skill bench-card`) |
|---|---|
| ![Stack-Icon Flow Preview](docs/flow-preview.svg) | ![Benchmark Card Preview](docs/bench-preview.svg) |

### Measured Performance (`./bench/run_bench.sh`)

| Workload | `readme-visual-skill` (691.9 KB binary) | Throughput | Python3 Stdlib Baseline | External Deps |
|---|---:|---:|---:|---:|
| `audit` (414-line README + local link & readiness check) | **2.12 ms** | **471 ops/s** | 22.90 ms (**10.80x** faster) | **0 crates** |
| `hero` (`1200x400` dark + light SVG pair) | **1.75 ms** | **571 ops/s** | 18.92 ms (**10.81x** faster) | **0 crates** |
| `flow` (multi-lane DAG SVG + stack pills) | **1.68 ms** | **597 ops/s** | 11.13 ms (**6.64x** faster) | **0 crates** |
| `bench-card` (auto-scaled SVG bar card) | **1.80 ms** | **555 ops/s** | — | **0 crates** |

*Methodology: Median of 15 runs on Linux x86_64 (`bench/run_bench.sh`). `readme-visual-skill` performs full 10-check auditing, `AGENTS.md`/`CLAUDE.md`/`LICENSE` readiness checks, XML-escaped typography sizing, and curved DAG layout; the Python3 baseline only runs minimal regex/template emission.*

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
# Transform any repo into an outcome-first README blueprint + docs/ SVG kit (dry-run by default)
readme-visual-skill transform . --theme swiss --out docs
readme-visual-skill transform . --archetype mcp-server --theme obsidian --write

# Audit README (0-100 across 10 checks) + Agent & License Readiness; fail CI below 85
readme-visual-skill audit . --format text --strict --min-score 85

# Render curved architecture flow SVG with [tag] & auto-matched tech-stack icon pills
readme-visual-skill flow \
  --spec "Gateway [go] -[RPC]-> Engine [rust] -> Cache [redis], DB [postgres]" \
  --title "System Architecture" --theme obsidian --mode dark --out docs/flow.svg

# Auto-inspect manifests & write 4-SVG visual kit
readme-visual-skill scaffold . --theme swiss --out docs --write

# Generate adaptive 1200x400 dark + light hero SVGs and print <picture> Markdown
readme-visual-skill hero \
  --title "my-project" \
  --subtitle "Fast offline developer CLI" \
  --metrics "692 KB binary,MIT License,MCP Ready" \
  --theme obsidian --mode both --out docs/hero.svg --picture

# Render reproducible benchmark comparison SVG card
readme-visual-skill bench-card \
  --title "Cold-Start Latency" --metric "Latency (ms)" \
  --rows "my-project:1.8:ms,Python Baseline:22.9:ms" \
  --theme terminal --mode dark --out docs/bench.svg

# Shell completions
readme-visual-skill completion bash
```

### Project-Native README Transformation (`transform`)

`readme-visual-skill transform` inspects `Cargo.toml`, `go.mod`, `package.json`, `pyproject.toml`, `SKILL.md`, `.mcp.json`, `AGENTS.md`, `CLAUDE.md`, and `LICENSE`, classifies the repository (or accepts `--archetype`) into **6 project-native archetypes**:

- `cli` — native/scripted command-line tools (`brew` / `cargo` / `curl` install, quickstart flags, bench card)
- `agent-skill` — portable skills (`npx skills add`, host compatibility, `SKILL.md` workflow)
- `mcp-server` — Model Context Protocol servers (`.mcp.json` snippet, stdio transport, exposed tools)
- `library-sdk` — typed crates/packages (`cargo add` / `npm` / `pip`, minimal API path, overhead)
- `web-app` — browser/WASM apps (`connect-src 'self'` CSP guarantees, bundle & render metrics)
- `research` — papers, evals, and benchmarks (reproducible pipeline, dataset/metric tables)

By default, `transform` prints the blueprint without touching existing files; `--write` emits `README.transformed.md` + `docs/{hero-dark,hero-light,architecture,bench-card}.svg`, and `--in-place` updates `README.md` directly.

### Stack-Icon Flow Syntax (`[tag]` + Auto-Matching)

Flow nodes support explicit `[tag]` syntax (`Gateway [go]`, `Engine [rust]`, `DB [postgres]`) plus automatic keyword matching across 20 ecosystems (`rust`, `go`, `python`, `ts`/`typescript`, `js`, `react`, `nextjs`, `docker`, `postgres`, `sqlite`, `duckdb`, `redis`, `wasm`, `claude`, `codex`, `cursor`, `mcp`, `github`, `linux`). Each matched node renders a color-coded inline vector glyph and monogram pill (`RS`, `GO`, `PY`, `TS`, `PG`, `RD`, `DK`, `MC`, `CL`, `WA`) with guaranteed label clearance.

### 10 Audit Checks (10 pts each = 100 pts) + Agent & License Readiness

1. `visual_above_fold` — image, `<picture>`, or `.svg`/`.gif` reference in top 40 lines
2. `adaptive_picture` — `<picture>` with `(prefers-color-scheme: dark)` and `(prefers-color-scheme: light)` sources
3. `one_command_install` — 1-command install (`npx`, `brew`, `curl`, `cargo`, `uvx`, `go install`) in top 45 lines
4. `metric_led_title` — concrete size, latency, zero-dep, or measurable claim in top 15 lines
5. `emoji_discipline` — at most 2 emojis total and zero emoji-prefixed bullet lines
6. `no_ascii_box_art` — flags misaligned ASCII / Unicode box-drawing diagrams outside `mermaid` blocks
7. `no_broken_local_links` — verifies local relative image/doc paths against repository files
8. `limitations_section` — explicit `Limitations & Non-Goals` heading
9. `language_switcher` — multilingual switcher in top 25 lines
10. `license_and_skill` — `LICENSE` reference plus `SKILL.md` / `.mcp.json` / `npx skills add` discoverability

`audit` also reports an **Agent & License Readiness** diagnostic summary detecting `AGENTS.md`, `CLAUDE.md`, `.claude-plugin/plugin.json`, `.mcp.json`, `skills/*/SKILL.md`, and `LICENSE` type (`MIT`, `Apache-2.0`, `MITNC-1.0`, `LicenseRef-MITNC-1.0`, or `missing`) without breaking 0–100 score compatibility.

---

## Four Surfaces, One Pure-Rust `std` Core

1. **Native CLI (`readme-visual-skill`)**: 691.9 KB stripped binary compiled offline with zero third-party crates.
2. **Strict-CSP WASM Studio ([GitHub Pages](https://sagox.github.io/readme-visual-skill/))**: Runs in browser RAM (`connect-src 'self'`, zero uploads) with live theme switching, **Flow: Stack Icons** preset, **Transform** archetype blueprint inspector, 1-click `.svg` download, `<picture>` copy, and `#preset=` URL sharing.
3. **Dual-Framed MCP Server (`readme-visual-skill mcp`)**: Exposes 6 tools (`audit_readme`, `generate_hero_svg`, `generate_flow_svg`, `generate_bench_card`, `scaffold_visual_kit`, `transform_readme`) over `Content-Length` and newline-delimited JSON-RPC 2.0, packaged for Claude Code (`.claude-plugin/plugin.json`), Codex (`.codex-plugin/plugin.json`), Cursor (`.cursor-plugin/plugin.json`), and Antigravity (`mcp_config.json`, `.agents/skills/`).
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
   - uses: sagox/readme-visual-skill@v0.2.0
     with:
       path: "."
       min-score: "85"
       strict: "true"
   ```

---

## Limitations & Non-Goals

- **Heuristic text width estimation:** Pure-Rust `std` SVG layout estimates character widths deterministically without loading system TrueType fonts or headless Chromium; extreme CJK/monospace edge cases may wrap conservatively.
- **Static SVG output only:** Generates clean vector SVGs (`hero`, `flow`, `bench-card`); does not capture interactive screenshots of live GUIs or render arbitrary Graphviz/Mermaid grammars.
- **Offline link scope:** `audit` verifies local relative paths inside the repository tree and intentionally skips remote HTTP/HTTPS URL checks to stay 100% offline.

## License

MIT — see [LICENSE](LICENSE).

---

**Related Local-First Tools:** [devpad](https://github.com/sagox/devpad) (offline Rust dev scratchpad & MCP/JWT inspector) · [thinkxray](https://github.com/sagox/thinkxray) (local coding-agent session & token-burn X-Ray) · [planpeek](https://github.com/sagox/planpeek) (offline Postgres `EXPLAIN` plan diff & MCP analyzer)
