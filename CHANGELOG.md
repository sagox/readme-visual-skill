# Changelog

All notable changes to `readme-visual-skill` are documented in this file.

## [0.2.0] — 2026-12-22

### Added
- **Tech-Stack Icon Pills in `flow` SVGs:** Added optional `[tag]` syntax (`Gateway [go] -[RPC]-> Engine [rust] -> Cache [redis], DB [postgres]`) plus automatic keyword matching across 20 ecosystems (`rust`, `go`, `python`, `ts`/`typescript`, `js`, `react`, `nextjs`, `docker`, `postgres`, `sqlite`, `duckdb`, `redis`, `wasm`, `claude`, `codex`, `cursor`, `mcp`, `github`, `linux`) with inline vector micro-glyphs, color-coded monogram pills, and overlap-free width scaling.
- **Project-Native README Transformation (`transform`):** Added `transform_project` in `readme-visual-core`, `readme-visual-skill transform` CLI subcommand (`--archetype`, `--theme`, `--write`, `--in-place`, `--out`, `--format`), `transform_readme` MCP tool, and `transform_project_json` WASM export classifying repos into 6 archetypes (`cli`, `agent-skill`, `mcp-server`, `library-sdk`, `web-app`, `research`) with before/after score projections.
- **Agent & License Readiness Diagnostics:** Added `AgentLicenseReadiness` summary to `AuditReport` (text and JSON) detecting `AGENTS.md`, `CLAUDE.md`, `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`, `.cursor-plugin/plugin.json`, `.mcp.json`, `skills/*/SKILL.md`, and `LICENSE` types (`MIT`, `Apache-2.0`, `MITNC-1.0`, `LicenseRef-MITNC-1.0`, or `missing`) while preserving 100% backward-compatible 0–100 scoring.
- **WASM Studio & Animated Showcase:** Added `Flow: Stack Icons` preset, `Transform` archetype blueprint inspector, and `Agent & License Readiness` banner to `web/` under strict CSP (`connect-src 'self'`), plus `docs/screenshots/hero.gif`.

## [0.1.0] — 2026-12-20

- Initial pure-Rust `std`-only release (`0` external crates): 10-check `audit`, `hero`, `flow`, `bench-card`, `scaffold`, dual-framed MCP server, GitHub Action, and strict-CSP WASM Studio.
