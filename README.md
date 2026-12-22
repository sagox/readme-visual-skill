EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**Stop shipping ugly, broken READMEs. Zero-DSL `flow --from .` architecture diagrams across 47 stack icons, 6-archetype `transform`, 10-check `audit` + `AGENTS.md`/`AI.md`/`DESIGN.md`/`server.json`/`MITNC-1.0` readiness in ~3 ms offline.**

![README transformation from 20/100 to 100/100 with stack-icon dark/light SVGs](docs/screenshots/hero.gif)

```bash
# Agent Skill (Claude Code, Codex, Cursor, OpenCode, Antigravity)
npx skills add sagox/readme-visual-skill
```

[Live Rust-WASM Studio](https://sagox.github.io/readme-visual-skill/) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [Benchmark Script](bench/run_bench.sh) · [Changelog](CHANGELOG.md)

### Live Browser WASM Studio (Zero Uploads)

![Live Rust-WASM Studio rendering 47-icon Full-Stack AI flow offline in browser](docs/screenshots/studio-live.png)

### Visual Output Gallery (Generated Offline by `readme-visual-skill`)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill adaptive dark/light hero SVG" src="docs/hero-dark.svg" width="100%" />
</picture>

| Zero-DSL Auto-Flow (`readme-visual-skill flow --from .`) | Benchmark Card (`readme-visual-skill bench-card`) |
|---|---|
| ![Auto-Scanned Flow Preview](docs/flow-preview.svg) | ![Benchmark Card Preview](docs/bench-preview.svg) |

### Measured Performance (`./bench/run_bench.sh`)

| Workload | `readme-visual-skill` (593.4 KB binary) | Throughput | Python3 Stdlib Baseline | External Deps |
|---|---:|---:|---:|---:|
| `audit` (414-line README + local link & readiness check) | **5.60 ms** | **178 ops/s** | 41.73 ms (**7.45x** faster) | **0 crates** |
| `hero` (`1200x400` dark + light SVG pair) | **3.07 ms** | **325 ops/s** | 36.70 ms (**11.94x** faster) | **0 crates** |
| `flow` (multi-lane DAG SVG + stack pills) | **3.02 ms** | **332 ops/s** | 21.70 ms (**7.19x** faster) | **0 crates** |
| `bench-card` (auto-scaled SVG bar card) | **2.82 ms** | **354 ops/s** | — | **0 crates** |

*Methodology: Median of 15 runs on Linux x86_64 (`bench/run_bench.sh`). `readme-visual-skill` performs full 10-check auditing, `AGENTS.md`/`AI.md`/`DESIGN.md`/`server.json`/`LICENSE` readiness checks, XML-escaped typography sizing, and curved DAG layout; the Python3 baseline only runs minimal regex/template emission.*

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
# Zero-DSL Auto-Architecture: scan any repo & synthesize a stack-tagged SVG automatically
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg

# Or pass an explicit pipeline DSL with [tag] & auto-matched tech-stack icon pills (47 ecosystems)
readme-visual-skill flow \
  --spec "Next.js UI [nextjs] -[edge]-> Vercel [vercel], Clerk [clerk]; Vercel [vercel] -[query]-> Drizzle [drizzle] -> Neon [neon]" \
  --title "System Architecture" --theme obsidian --mode dark --out docs/flow.svg

# Transform any repo into an outcome-first README blueprint + docs/ SVG kit (dry-run by default)
readme-visual-skill transform . --theme swiss --out docs
readme-visual-skill transform . --archetype mcp-server --theme obsidian --write

# Audit README (0-100 across 10 checks) + Agent, Design & MCP Readiness; fail CI below 85
readme-visual-skill audit . --format text --strict --min-score 85

# Auto-inspect manifests & write 4-SVG visual kit
readme-visual-skill scaffold . --theme swiss --out docs --write

# Generate adaptive 1200x400 dark + light hero SVGs and print <picture> Markdown
readme-visual-skill hero \
  --title "my-project" \
  --subtitle "Fast offline developer CLI" \
  --metrics "593 KB binary,MIT License,MCP Ready" \
  --theme obsidian --mode both --out docs/hero.svg --picture

# Render reproducible benchmark comparison SVG card
readme-visual-skill bench-card \
  --title "Cold-Start Latency" --metric "Latency (ms)" \
  --rows "my-project:3.1:ms,Python Baseline:36.7:ms" \
  --theme terminal --mode dark --out docs/bench.svg

# Shell completions
readme-visual-skill completion bash
```

### Zero-DSL Repo Architecture (`flow --from <dir>`) & 47 Stack Icons

Pass `--from <dir>` to `readme-visual-skill flow` (or `repo_path` to MCP `generate_flow_svg`) to scan `Cargo.toml`, `go.mod`, `package.json`, `pyproject.toml`, `Dockerfile`, `docker-compose.yml`, `.github/workflows/`, `.mcp.json`, `server.json`, `SKILL.md`, `AGENTS.md`, `AI.md`, `DESIGN.md`, `prisma/`, `drizzle.config.*`, `vercel.json`, `wrangler.toml`, `Chart.yaml`, and `*.tf` — automatically synthesizing a multi-lane `Interface -> Core -> Storage / Runtime / CI` SVG with zero hand-written DSL.

Explicit `[tag]` syntax (`Next.js [nextjs]`, `Drizzle [drizzle]`, `Neon [neon]`) and automatic keyword/alias matching (`k8s` -> `kubernetes`, `cf` -> `cloudflare`, `pg` -> `postgres`, `tf` -> `terraform`) span **47 ecosystems**: `rust`, `go`, `python`, `ts`/`typescript`, `js`, `react`, `nextjs`, `svelte`, `vue`, `tailwind`, `vite`, `bun`, `deno`, `docker`, `kubernetes`/`k8s`, `helm`, `argo`, `terraform`, `aws`, `gcp`, `vercel`, `cloudflare`/`cf`, `postgres`, `neon`, `supabase`, `sqlite`, `duckdb`, `redis`, `drizzle`, `prisma`, `clerk`, `stripe`, `airflow`, `spark`, `kafka`, `graphql`, `grpc`, `wasm`, `claude`, `anthropic`, `codex`, `openai`, `gemini`, `cursor`, `mcp`, `github`, `linux`.

### Project-Native README Transformation (`transform`)

`readme-visual-skill transform` inspects `Cargo.toml`, `go.mod`, `package.json`, `pyproject.toml`, `SKILL.md`, `.mcp.json`, `server.json`, `AGENTS.md`, `CLAUDE.md`, `AI.md`, `DESIGN.md`, and `LICENSE`, classifies the repository (or accepts `--archetype`) into **6 project-native archetypes**:

- `cli` — native/scripted command-line tools (`brew` / `cargo` / `curl` install, quickstart flags, bench card)
- `agent-skill` — portable skills (`npx skills add`, host compatibility, `AI.md`/`AGENTS.md` readiness, `SKILL.md` workflow)
- `mcp-server` — Model Context Protocol servers (`.mcp.json` snippet, `server.json` registry readiness, stdio transport, exposed tools)
- `library-sdk` — typed crates/packages (`cargo add` / `npm` / `pip`, minimal API path, overhead)
- `web-app` — browser/WASM apps (`DESIGN.md` spec readiness, `connect-src 'self'` CSP guarantees, bundle & render metrics)
- `research` — papers, evals, and benchmarks (reproducible pipeline, dataset/metric tables)

By default, `transform` prints the blueprint without touching existing files; `--write` emits `README.transformed.md` + `docs/{hero-dark,hero-light,architecture,bench-card}.svg`, and `--in-place` updates `README.md` directly.

### 10 Audit Checks (10 pts each = 100 pts) + Agent, Design & MCP Readiness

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

`audit` also reports an **Agent & License Readiness** diagnostic summary detecting `AGENTS.md`, `CLAUDE.md`, `AI.md`, `DESIGN.md`, `.claude-plugin/plugin.json`, `.mcp.json`, `server.json`, `skills/*/SKILL.md`, and `LICENSE` type (`MIT`, `Apache-2.0`, `MITNC-1.0`, `LicenseRef-MITNC-1.0`, or `missing`) without breaking 0–100 score compatibility.

---

## Four Surfaces, One Pure-Rust `std` Core

1. **Native CLI (`readme-visual-skill`)**: 593.4 KB stripped binary compiled offline with zero third-party crates.
2. **Strict-CSP WASM Studio ([GitHub Pages](https://sagox.github.io/readme-visual-skill/))**: 273.5 KB Rust-WASM bundle running in browser RAM (`connect-src 'self'`, zero uploads) with live theme switching, **Flow: Full-Stack AI (47 Icons)** preset, **Transform** archetype blueprint inspector, 1-click `.svg` download, `<picture>` copy, and `#preset=` URL sharing.
3. **Dual-Framed MCP Server (`readme-visual-skill mcp`)**: Exposes 6 tools (`audit_readme`, `generate_hero_svg`, `generate_flow_svg` with `spec` or `repo_path`, `generate_bench_card`, `scaffold_visual_kit`, `transform_readme`) over `Content-Length` and newline-delimited JSON-RPC 2.0, packaged for Claude Code (`.claude-plugin/plugin.json`), Codex (`.codex-plugin/plugin.json`), Cursor (`.cursor-plugin/plugin.json`), and Antigravity (`mcp_config.json`, `.agents/skills/`).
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
   - uses: sagox/readme-visual-skill@v0.3.0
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
