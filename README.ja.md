[English](README.md) | [简体中文](README.zh-CN.md) | 日本語 · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**崩れた README やリンク切れを根絶：対話式 `explain --diff` 構成解説、編集可能な `flow --format drawio`＋54種のブランドベクターアイコン構成図、6類型変換、10項目監査＋`AGENTS.md`/`AI.md`/`DESIGN.md`/`guides/index.json`/`server.json`/安全性診断を 681 KB のゼロ依存 Rust バイナリで ~2 ms オフライン実行。**

![readme-visual-skill による 20/100 から 100/100（54アイコン構成図・対話式解説）への変換ビフォーアフター](docs/before-after.svg)

```bash
# ゼロインストール npx 実行（GitHub Releases から SHA-256 検証済み取得）
npx readme-visual-skill explain . --diff HEAD~1 --out docs/walkthrough.html

# Agent Skill（Claude Code / Codex / Cursor / OpenCode / Antigravity 対応）
npx skills add sagox/readme-visual-skill

# Homebrew（macOS & Linux）
brew install sagox/tap/readme-visual-skill
```

[Rust-WASM スタジオ](https://sagox.github.io/readme-visual-skill/) · [ビジュアルギャラリー](SHOWCASE.md) · [対話式ウォークスルー例](docs/walkthrough.html) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [ベンチマーク](bench/run_bench.sh) · [変更履歴](CHANGELOG.md)

### 生成ビジュアル例（`readme-visual-skill` でオフライン生成）

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill ダーク/ライト自動切替 Hero SVG" src="docs/hero-dark.svg" width="100%" />
</picture>

| クラスタ自動構成図（`flow --from .` · 54アイコン） | ベンチマークカード（`bench-card`） |
|---|---|
| ![自動スキャン構成図プレビュー](docs/flow-preview.svg) | ![ベンチマークカードプレビュー](docs/bench-preview.svg) |

**[SHOWCASE.md](SHOWCASE.md)** で Hono + Turborepo + Drizzle + Neon + Inngest（`docs/showcase/fullstack-hono.svg`）、Full-Stack AI SaaS、ローカル MCP、Blood ツールチェーン構成図と **[ブラウザ完結 WASM スタジオ](docs/screenshots/studio-live.png)** を確認できます。

### 実測ベンチマーク（`./bench/run_bench.sh`）

| ワークロード | `readme-visual-skill`（681 KB） | スループット | Python3 標準ライブラリ | 外部クレート |
|---|---:|---:|---:|---:|
| `audit`（414行 README + リンク＆準備状況検証） | **2.61 ms** | **383 ops/s** | 22.85 ms（**8.75x** 高速） | **0 crates** |
| `hero`（`1200x400` ダーク/ライト SVG ペア） | **1.81 ms** | **552 ops/s** | 22.30 ms（**12.31x** 高速） | **0 crates** |
| `flow`（クラスタ DAG + 54種ブランドアイコン） | **1.75 ms** | **573 ops/s** | 13.11 ms（**7.51x** 高速） | **0 crates** |
| `bench-card`（ベンチマーク比較カード SVG） | **1.64 ms** | **609 ops/s** | — | **0 crates** |

### インストール & 基本コマンド

```bash
npx readme-visual-skill --help
npx skills add sagox/readme-visual-skill
brew install sagox/tap/readme-visual-skill
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh

# ステップ再生・Git-Diff 影響解説（[CHANGED] ファイル表示・厳格 CSP connect-src 'none'）
readme-visual-skill explain . --diff HEAD~1 --theme obsidian --out docs/walkthrough.html
readme-visual-skill explain . --changed-files src/api.ts,db/schema.sql --format json

# DSL不要：リポジトリを自動スキャンし SVG または編集可能な .drawio を生成
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg
readme-visual-skill flow --from . --format drawio --out docs/flow.drawio

# [tag] と [group:Label] クラスタ記法（hono/turborepo/biome/inngest/herdr/alma 等 54種）
readme-visual-skill flow \
  --spec "Hono [hono][group:Edge] -[queue]-> Turborepo [turborepo][group:Core], Inngest [inngest][group:Core]; Turborepo [turborepo][group:Core] -[query]-> Drizzle [drizzle][group:Data] -> Neon [neon][group:Data]" \
  --out docs/showcase/fullstack-hono.svg

# 既存コマンド抽出・6類型変換＋オフライン対話式 HTML ウォークスルー生成
readme-visual-skill transform . --html --theme obsidian --out docs
readme-visual-skill transform . --theme swiss --out docs --write

# README 監査 + AGENTS.md / AI.md / DESIGN.md / guides/index.json / server.json / 安全性診断
readme-visual-skill audit . --format text --strict --min-score 100
```

### 制限事項と非目標（Limitations & Non-Goals）

- **決定論的な文字幅推定**：純粋な Rust `std` のみで動作し、システムフォントやヘッドレス Chromium に依存しないため、文字幅はヒューリスティックに算出します。
- **静的 SVG・`.drawio`・単一 HTML 専用**：`hero` / `flow` / `bench-card` のベクター SVG、`<mxfile>` draw.io XML、自己完結 `walkthrough.html` の生成に特化しており、GUI スクリーンショット撮影や Graphviz 全文法の描画は対象外です。
- **完全オフライン検証**：`audit` はリポジトリ内の相対リンクのみを検証し、外部 HTTP/HTTPS 通信は行いません。

## ライセンス

MIT — [LICENSE](LICENSE) を参照してください。

---

**関連ローカルファーストツール:** [devpad](https://github.com/sagox/devpad)（オフライン開発スクラッチパッド＆MCP/JWT インスペクタ） · [thinkxray](https://github.com/sagox/thinkxray)（ローカル Coding Agent セッション＆トークン消費解析） · [planpeek](https://github.com/sagox/planpeek)（オフライン Postgres `EXPLAIN` プラン比較＆MCP）
