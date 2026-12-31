# Changelog

All notable changes to `readme-visual-skill` are documented in this file.

## [0.6.0] — 2026-12-31

### Added
- **Adaptive 1-Line Tech-Stack Icon Strips (`icons`) + 58 Brand Vector Marks (`+4`):** Added `readme-visual-skill icons [--list A,B,C | --from DIR] [--per-row N] [--picture]`, `render_icon_strip_svg` in `readme-visual-core`, MCP 8th tool `generate_icon_strip_svg`, WASM `render_icons_svg`, and the **Icon Strip** tab in `web/` Studio. Expanded `BrandMark` and `BADGE_TABLE` from 54 to **58** ecosystems (`typst`, `aseprite`, `presto`, `trino`), with automatic manifest detection (`typst.toml`, `*.typ`, `*.aseprite`, `gemini-extension.json`).
- **Interactive React TSX Export (`flow --format react`):** Added `render_flow_react` (`ArchitectureFlow.tsx` zero-dep TypeScript component with click-to-focus node/edge highlighting and cluster step filters) across CLI (`--format react|tsx`), MCP `generate_flow_svg`, and WASM `render_flow_react` (`Download .tsx` in Studio).
- **Anti-Slop Hype-Prose Audit & Multi-Registry Parity (`gemini-extension.json`, `server.json`, `readme.spec.json`):** Extended `AgentLicenseReadiness` in `audit.rs` to flag AI-slop hype phrases (`"blazingly fast"`, `"revolutionize"`, `"game-changing"`, `"seamlessly"`, etc.) outside code blocks and detect `gemini-extension.json` & `readme.spec.json`; shipped `gemini-extension.json` and MCP Registry `server.json` (`2025-12-11` schema) in repo root.
- **Mode D Above-the-Fold Upgrade:** Reworked `README.md`, `README.zh-CN.md`, and `README.ja.md` top screens around `docs/screenshots/hero.gif` and a 2x2 visual showcase grid (`flow-preview.svg`, `icon-strip-dark.svg`, `fullstack-hono.svg`, `before-after.svg`) while keeping `100/100` strict audit scores.

## [0.5.0] — 2026-12-29

### Added
- **Interactive Step-Through Architecture & Git-Diff Explainer (`explain`):** Added `readme-visual-skill explain [PATH] [--diff REF] [--changed-files A,B,C] [--theme ...] [--out PATH] [--format text|json]`, MCP tool `explain_repo`, WASM export `explain_repo_json`, and the `Explain / Diff` tab in `web/` Studio. Flow SVGs now annotate clusters, edges, and nodes with lightweight `data-cluster`, `data-node`, `data-step`, and `data-edge` attributes (`0` visual change in static READMEs), powering step-by-step playback (`Prev` / `Next`, `Step 1..N` pills, `←` / `→` keys, click-to-highlight SVG nodes/clusters) and `[CHANGED]` file impact cards inside strict-CSP (`connect-src 'none'`) `walkthrough.html`.
- **Editable `.drawio` Export (`flow --format drawio`):** Added `render_flow_drawio` (`<mxfile><diagram><mxGraphModel>`) to `readme-visual-core`, CLI `flow --format svg|drawio`, and MCP `generate_flow_svg` (`format: "drawio"`), compatible with draw.io / diagrams.net / VS Code.
- **54 Vector Brand Marks (`+6` Ecosystems):** Expanded `BrandMark` and `BADGE_TABLE` in `svg.rs` from 48 to **54** ecosystems by adding `hono`, `turborepo` (`turbo`), `biome`, `inngest`, `herdr`, and `alma`, plus automatic manifest detection (`turbo.json`, `biome.json`, `package.json`).
- **Zero-Install `npx readme-visual-skill` (`npm/`):** Added `npm/package.json` and `npm/bin/readme-visual-skill.js` with SHA-256 verification against GitHub Releases `sha256sums.txt`.
- **Mode D Conversion Proof:** Added `docs/before-after.svg` above the fold and `docs/showcase/fullstack-hono.svg` in `SHOWCASE.md`, keeping all 3 READMEs (`README.md`, `README.zh-CN.md`, `README.ja.md`) at `100/100` under `--strict --min-score 100`.

## [0.4.0] — 2026-12-26

### Added
- **Brand Vector Icons (48 Ecosystems, incl. `blood`):** Replaced generic geometric badge glyphs in `svg.rs` with 29 distinct brand-authentic vector marks (`RustGear`, `ReactAtom`, `NextCircleN`, `DockerContainers`, `K8sHelm`, `DbCylinder`, `ClaudeBurst`, `OpenAiKnot`, `GeminiAstroid`, `McpBridge`, `WasmBlock`, `BloodDrop`, etc.) alongside compact stack codes.
- **Clustered Architectural Containers (`[group:Label]`):** Added `[group:Label]` / `[cluster:Label]` node syntax (`Next.js UI [nextjs][group:Client & Edge]`) and automatic cluster tagging in `flow --from .` (`Client & Interface`, `Core Runtime`, `Data & Output`, `Runtime & CI`) with 2D cluster-box overlap prevention and staggered multi-fanout edge pills.
- **Interactive Offline HTML Walkthroughs (`transform --html`):** Added `render_walkthrough_html` (`walkthrough.html`, `connect-src 'none'`, 4 interactive steps, light/dark toggle) to `transform_project`, CLI `transform --html`, MCP `transform_readme`, and WASM `transform_project_json` + Studio download button.
- **Real-Repo Command Extraction & `SHOWCASE.md`:** `transform` now preserves real install/usage commands and lead descriptions from existing `README.md` files (handling multi-line backslash continuations), and `SHOWCASE.md` showcases 3 rendered clustered architectures.
- **`TREND-INJECT` Readiness & MCP 2.x:** Added `guides/index.json` detection and `.vscode/tasks.json` (`runOn: folderOpen`) / `.mcp.json` shell-pipe safety warnings in `audit`, plus `2025-11-25` MCP protocol negotiation.

## [0.3.0] — 2026-12-22

### Added
- **Zero-DSL Auto-Architecture Generator (`flow --from <dir>`):** Scans `Cargo.toml` (including workspaces), `go.mod`, `package.json`, `pyproject.toml`, `requirements.txt`, `Dockerfile`, `docker-compose.yml`, `.github/workflows/`, `.mcp.json`, `server.json`, `SKILL.md`, `AGENTS.md`, `AI.md`, `DESIGN.md`, `web/`, `prisma/`, `drizzle.config.*`, `vercel.json`, `wrangler.toml`, `Chart.yaml`, and `*.tf` to synthesize balanced multi-lane architecture specs (`Interface -> Core -> Storage / Runtime / CI`) with zero hand-written DSL. Exposed via `readme-visual-skill flow --from <dir>`, `flow_from_path` / `flow_from_files` in `readme-visual-core`, `scaffold_project_from_files`, `transform_project`, and MCP `generate_flow_svg` (`repo_path` / `files`).
- **47 Tech-Stack Icons & Aliases (`20 → 47`):** Expanded `svg.rs` stack-badge registry with `nextjs`, `vercel`, `neon`, `supabase`, `clerk`, `stripe`, `drizzle`, `prisma`, `airflow`, `spark`, `helm`, `argo`, `aws`, `gcp`, `cloudflare` (`cf`), `tailwind`, `vite`, `bun`, `deno`, `sqlite`, `duckdb`, `kubernetes` (`k8s`), `terraform` (`tf`), `anthropic`, `openai`, `gemini`, `graphql`, `kafka`, `grpc`, `svelte`, and `vue`, with multi-word and short alias matching.
- **`AI.md`, `DESIGN.md` & MCP `server.json` Readiness:** Extended `AgentLicenseReadiness` (`audit` text/JSON) and `transform` blueprints (`agent-skill`, `mcp-server`, `web-app`) to detect and surface `AI.md`, `DESIGN.md`, and `server.json` alongside `AGENTS.md`, `CLAUDE.md`, `.mcp.json`, `SKILL.md`, and `LICENSE`.
- **WASM Studio & CI Budget Enforcement:** Added `Flow: Full-Stack AI (47 Icons)` preset and `flow --from .` guidance to `web/`, refreshed `docs/` SVGs and `studio-live.png`, and enforced `< 1 MB` native binary and `< 300 KB` WASM budgets in CI.

## [0.2.0] — 2026-12-22

### Added
- **Tech-Stack Icon Pills in `flow` SVGs:** Added optional `[tag]` syntax (`Gateway [go] -[RPC]-> Engine [rust] -> Cache [redis], DB [postgres]`) plus automatic keyword matching across 20 ecosystems (`rust`, `go`, `python`, `ts`/`typescript`, `js`, `react`, `nextjs`, `docker`, `postgres`, `sqlite`, `duckdb`, `redis`, `wasm`, `claude`, `codex`, `cursor`, `mcp`, `github`, `linux`) with inline vector micro-glyphs, color-coded monogram pills, and overlap-free width scaling.
- **Project-Native README Transformation (`transform`):** Added `transform_project` in `readme-visual-core`, `readme-visual-skill transform` CLI subcommand (`--archetype`, `--theme`, `--write`, `--in-place`, `--out`, `--format`), `transform_readme` MCP tool, and `transform_project_json` WASM export classifying repos into 6 archetypes (`cli`, `agent-skill`, `mcp-server`, `library-sdk`, `web-app`, `research`) with before/after score projections.
- **Agent & License Readiness Diagnostics:** Added `AgentLicenseReadiness` summary to `AuditReport` (text and JSON) detecting `AGENTS.md`, `CLAUDE.md`, `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`, `.cursor-plugin/plugin.json`, `.mcp.json`, `skills/*/SKILL.md`, and `LICENSE` types (`MIT`, `Apache-2.0`, `MITNC-1.0`, `LicenseRef-MITNC-1.0`, or `missing`) while preserving 100% backward-compatible 0–100 scoring.
- **WASM Studio & Animated Showcase:** Added `Flow: Stack Icons` preset, `Transform` archetype blueprint inspector, and `Agent & License Readiness` banner to `web/` under strict CSP (`connect-src 'self'`), plus `docs/screenshots/hero.gif`.

## [0.1.0] — 2026-12-20

- Initial pure-Rust `std`-only release (`0` external crates): 10-check `audit`, `hero`, `flow`, `bench-card`, `scaffold`, dual-framed MCP server, GitHub Action, and strict-CSP WASM Studio.
