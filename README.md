EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)


# readme-visual-skill

**Stop shipping ugly, broken READMEs. Audit 10 conversion checks (0–100) and generate adaptive dark/light SVG hero banners, architecture flows, and benchmark cards in ~3 ms offline.**

![README transformation before and after using readme-visual-skill](docs/screenshots/before-after.png)

```bash
# Agent Skill (Claude Code, Codex, Cursor, OpenCode, Antigravity)
npx skills add sagox/readme-visual-skill
```

[Live Rust-WASM Studio](https://sagox.github.io/readme-visual-skill/) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [Benchmark Script](bench/run_bench.sh)

### Live Browser WASM Studio (Zero Uploads)

![Live Rust-WASM Studio running offline in browser](docs/screenshots/studio-live.png)

### Visual Output Gallery (Generated Offline by `readme-visual-skill`)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill adaptive dark/light hero SVG" src="docs/hero-dark.svg" width="100%" />
</picture>

| Architecture Flow (`readme-visual-skill flow`) | Benchmark Card (`readme-visual-skill bench-card`) |
|---|---|
| ![Architecture Flow Preview](docs/flow-preview.svg) | ![Benchmark Card Preview](docs/bench-preview.svg) |

### Measured Performance (`./bench/run_bench.sh`)

| Workload | `readme-visual-skill` (602.7 KB binary) | Throughput | Python3 Stdlib Baseline | External Deps |
|---|---:|---:|---:|---:|
| `audit` (414-line README + local link check) | **3.12 ms** | **321 ops/s** | 39.24 ms (**12.60x** faster) | **0 crates** |
| `hero` (`1200x400` dark + light SVG pair) | **2.65 ms** | **377 ops/s** | 36.22 ms (**13.66x** faster) | **0 crates** |
| `flow` (multi-lane DAG SVG) | **2.60 ms** | **384 ops/s** | 21.87 ms (**8.40x** faster) | **0 crates** |
| `bench-card` (auto-scaled SVG bar card) | **2.50 ms** | **400 ops/s** | — | **0 crates** |

*Methodology: Median of 15 runs on Linux x86_64 (`bench/run_bench.sh`). Note that `readme-visual-skill` performs full 10-check auditing, XML-escaped typography sizing, and curved DAG layout; the Python3 baseline only runs minimal regex/template emission.*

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
# Audit current repository README (0-100 across 10 checks) and fail CI below 85
readme-visual-skill audit . --format text --strict --min-score 85

# Auto-inspect Cargo.toml / package.json / go.mod / pyproject.toml & write full visual kit
readme-visual-skill scaffold . --theme swiss --out docs --write

# Generate adaptive 1200x400 dark + light hero SVGs and print <picture> Markdown
readme-visual-skill hero \
  --title "my-project" \
  --subtitle "Fast offline developer CLI" \
  --metrics "500 KB binary,MIT License,MCP Ready" \
  --theme obsidian --mode both --out docs/hero.svg --picture

# Render curved architecture flow SVG from compact pipeline spec
readme-visual-skill flow \
  --spec "Input -[parse]-> Core -> CLI, WASM, MCP" \
  --title "System Architecture" --theme swiss --mode dark --out docs/flow.svg

# Render reproducible benchmark comparison SVG card
readme-visual-skill bench-card \
  --title "Cold-Start Latency" --metric "Latency (ms)" \
  --rows "my-project:2.1:ms,Python Baseline:38.0:ms" \
  --theme terminal --mode dark --out docs/bench.svg

# Shell completions
readme-visual-skill completion bash
```

### 10 Audit Checks (10 pts each = 100 pts)

1. `visual_above_fold` — image, `<picture>`, or `.svg` reference in top 40 lines
2. `adaptive_picture` — `<picture>` with `(prefers-color-scheme: dark)` and `(prefers-color-scheme: light)` sources
3. `one_command_install` — 1-command install (`npx`, `brew`, `curl`, `cargo`, `uvx`, `go install`) in top 45 lines
4. `metric_led_title` — concrete size, latency, zero-dep, or measurable claim in top 15 lines
5. `emoji_discipline` — at most 2 emojis total and zero emoji-prefixed bullet lines
6. `no_ascii_box_art` — flags misaligned ASCII / Unicode box-drawing diagrams outside `mermaid` blocks
7. `no_broken_local_links` — verifies local relative image/doc paths against repository files
8. `limitations_section` — explicit `Limitations & Non-Goals` heading
9. `language_switcher` — multilingual switcher in top 25 lines
10. `license_and_skill` — `LICENSE` reference plus `SKILL.md` / `.mcp.json` / `npx skills add` discoverability

---

## Four Surfaces, One Pure-Rust `std` Core

1. **Native CLI (`readme-visual-skill`)**: 603 KB stripped binary compiled offline with zero third-party crates.
2. **Strict-CSP WASM Studio ([GitHub Pages](https://sagox.github.io/readme-visual-skill/))**: Runs in browser RAM (`connect-src 'self'`, zero uploads) with live theme switching, 1-click `.svg` download, `<picture>` copy, and `#preset=` URL sharing.
3. **Dual-Framed MCP Server (`readme-visual-skill mcp`)**: Supports both `Content-Length` and newline-delimited JSON-RPC 2.0 over stdio, packaged for Claude Code (`.claude-plugin/plugin.json`), Codex (`.codex-plugin/plugin.json`), Cursor (`.cursor-plugin/plugin.json`), and Antigravity (`mcp_config.json`, `.agents/skills/`).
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
   - uses: sagox/readme-visual-skill@v0.1.0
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
