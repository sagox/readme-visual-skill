[English](README.md) | [简体中文](README.zh-CN.md) | 日本語 · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**1コマンドでリポジトリや Git Diff を 58 アイコンの技術スタック帯、対話式 HTML / React TSX 構成図、編集可能な `.drawio`、100/100 README 監査レポートへ変換 — 711 KB オフライン Rust バイナリ（~3 ms）。**

![readme-visual-skill WASM スタジオとダーク/ライト自動ビジュアル生成デモ](docs/screenshots/hero.gif)

```bash
# 1. ゼロインストール npx 実行（GitHub Releases から SHA-256 検証済み取得）
npx readme-visual-skill icons --list rust,hono,drizzle,typst --mode both --out docs/icons --picture

# 2. Agent Skill（Claude Code / Codex / Cursor / Gemini CLI / OpenCode / Antigravity 対応）
npx skills add sagox/readme-visual-skill

# 3. Homebrew（macOS & Linux）
brew install sagox/tap/readme-visual-skill
```

[Rust-WASM スタジオ](https://sagox.github.io/readme-visual-skill/) · [ビジュアルギャラリー](SHOWCASE.md) · [対話式ウォークスルー例](docs/walkthrough.html) · [React TSX 出力](docs/ArchitectureFlow.tsx) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [変更履歴](CHANGELOG.md)

### 2×2 ビジュアル出力ギャラリー（100% オフライン生成）

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill ダーク/ライト自動切替 Hero SVG" src="docs/hero-dark.svg" width="100%" />
</picture>

| クラスタ自動構成図（`flow --from .` · 58アイコン） | 1行技術スタック帯（`icons` · CDN不要） |
|---|---|
| ![自動スキャン構成図プレビュー](docs/flow-preview.svg) | ![58アイコン技術スタック帯プレビュー](docs/showcase/icon-strip-dark.svg) |
| **Full-Stack Hono + Typst（`SHOWCASE.md`）** | **変換ビフォーアフター（`20/100 → 100/100`）** |
| ![Full-Stack Hono と Typst 構成図](docs/showcase/fullstack-hono.svg) | ![20/100 から 100/100 への変換ビフォーアフター](docs/before-after.svg) |

**[SHOWCASE.md](SHOWCASE.md)** で AI SaaS、ローカル MCP、Blood ツールチェーン構成図、**[docs/bench-preview.svg](docs/bench-preview.svg)** でベンチマークカード、**[ブラウザ完結 WASM スタジオ](docs/screenshots/studio-live.png)** を確認できます。

### 実測ベンチマーク（`./bench/run_bench.sh`）

| ワークロード | `readme-visual-skill`（711 KB） | スループット | Python3 標準ライブラリ | 外部クレート |
|---|---:|---:|---:|---:|
| `audit`（414行 README + リンク＆準備状況検証） | **6.80 ms** | **147 ops/s** | 46.30 ms（**6.81x** 高速） | **0 crates** |
| `hero`（`1200x400` ダーク/ライト SVG ペア） | **3.55 ms** | **282 ops/s** | 41.07 ms（**11.58x** 高速） | **0 crates** |
| `flow`（クラスタ DAG + 58種ブランドアイコン） | **3.31 ms** | **302 ops/s** | 25.02 ms（**7.56x** 高速） | **0 crates** |
| `bench-card`（ベンチマーク比較カード SVG） | **3.15 ms** | **317 ops/s** | — | **0 crates** |

### インストール & 基本コマンド

```bash
npx readme-visual-skill --help
npx skills add sagox/readme-visual-skill
brew install sagox/tap/readme-visual-skill
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh

# ダーク/ライト対応 58アイコン技術スタック帯を生成（rust/hono/drizzle/typst/aseprite/presto/trino）
readme-visual-skill icons --list rust,hono,drizzle,neon,typst,aseprite,trino --mode both --out docs/icons --picture
readme-visual-skill icons --from . --theme obsidian --mode both --out docs/icons --picture

# ステップ再生・Git-Diff 影響解説（[CHANGED] ファイル表示・厳格 CSP connect-src 'none'）
readme-visual-skill explain . --diff HEAD~1 --theme obsidian --out docs/walkthrough.html
readme-visual-skill explain . --changed-files src/api.ts,db/schema.sql --format json

# DSL不要：リポジトリを自動スキャンし SVG / .drawio / React TSX を生成
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg
readme-visual-skill flow --from . --format drawio --out docs/flow.drawio
readme-visual-skill flow --from . --format react --out docs/ArchitectureFlow.tsx

# 既存コマンド抽出・6類型変換＋オフライン対話式 HTML ウォークスルー生成
readme-visual-skill transform . --html --theme obsidian --out docs
readme-visual-skill transform . --theme swiss --out docs --write

# README 監査 + 誇張表現チェック + AGENTS.md / gemini-extension.json / server.json / readme.spec.json 診断
readme-visual-skill audit . --format text --strict --min-score 100
```

### 制限事項と非目標（Limitations & Non-Goals）

- **決定論的な文字幅推定**：純粋な Rust `std` のみで動作し、システムフォントやヘッドレス Chromium に依存しないため、文字幅はヒューリスティックに算出します。
- **静的 SVG・`.drawio`・React TSX・単一 HTML 専用**：`hero` / `flow` / `icons` / `bench-card` のベクター SVG、`<mxfile>` draw.io XML、`ArchitectureFlow.tsx`、自己完結 `walkthrough.html` の生成に特化しており、GUI スクリーンショット撮影や Graphviz 全文法の描画は対象外です。
- **完全オフライン検証**：`audit` はリポジトリ内の相対リンクのみを検証し、外部 HTTP/HTTPS 通信は行いません。

## ライセンス

MIT — [LICENSE](LICENSE) を参照してください。

---

**関連ローカルファーストツール:** [devpad](https://github.com/sagox/devpad)（オフライン開発スクラッチパッド＆秘密情報マスク/MCP/JWT インスペクタ） · [thinkxray](https://github.com/sagox/thinkxray)（ローカル Coding Agent MCP 肥大診断＆トークン解析） · [planpeek](https://github.com/sagox/planpeek)（オフライン Postgres `EXPLAIN` プラン比較＆SQL マイグレーション監査）
