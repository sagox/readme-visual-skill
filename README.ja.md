[English](README.md) | [简体中文](README.zh-CN.md) | 日本語 · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)


# readme-visual-skill

**エージェントが作る崩れた README やリンク切れを撲滅：10項目の品質監査（0–100点）＆ダーク/ライト自動切替 SVG 生成をローカル ~3 ms で実行。**

![readme-visual-skill 適用前後の比較](docs/screenshots/before-after.png)

```bash
# Agent Skill（Claude Code / Codex / Cursor / OpenCode / Antigravity 対応）
npx skills add sagox/readme-visual-skill
```

[Rust-WASM スタジオ](https://sagox.github.io/readme-visual-skill/) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [ベンチマーク](bench/run_bench.sh)

### ブラウザ完結 Rust-WASM スタジオ（アップロード不要）

![ブラウザでローカル実行中の Rust-WASM スタジオ](docs/screenshots/studio-live.png)

### 生成ビジュアル例（`readme-visual-skill` でオフライン生成）

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill ダーク/ライト自動切替 Hero SVG" src="docs/hero-dark.svg" width="100%" />
</picture>

| アーキテクチャ図（`readme-visual-skill flow`） | ベンチマークカード（`readme-visual-skill bench-card`） |
|---|---|
| ![アーキテクチャ図プレビュー](docs/flow-preview.svg) | ![ベンチマークカードプレビュー](docs/bench-preview.svg) |

### 実測ベンチマーク（`./bench/run_bench.sh`）

| ワークロード | `readme-visual-skill`（602.7 KB） | スループット | Python3 標準ライブラリ | 外部クレート |
|---|---:|---:|---:|---:|
| `audit`（414行 README + ローカルリンク検証） | **3.12 ms** | **321 ops/s** | 39.24 ms（**12.60x** 高速） | **0 crates** |
| `hero`（`1200x400` ダーク/ライト SVG ペア） | **2.65 ms** | **377 ops/s** | 36.22 ms（**13.66x** 高速） | **0 crates** |
| `flow`（マルチレーン DAG フロー SVG） | **2.60 ms** | **384 ops/s** | 21.87 ms（**8.40x** 高速） | **0 crates** |
| `bench-card`（ベンチマーク比較カード SVG） | **2.50 ms** | **400 ops/s** | — | **0 crates** |

### インストール & 基本コマンド

```bash
npx skills add sagox/readme-visual-skill
brew install sagox/tap/readme-visual-skill
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh

# README 監査（85点未満で終了コード 2）
readme-visual-skill audit . --format text --strict --min-score 85

# プロジェクト自動検出と SVG 一括生成
readme-visual-skill scaffold . --theme swiss --out docs --write
```

### 制限事項と非目標（Limitations & Non-Goals）

- **決定論的な文字幅推定**：純粋な Rust `std` のみで動作し、システムフォントやヘッドレス Chromium に依存しないため、文字幅はヒューリスティックに算出します。
- **静的 SVG 専用**：`hero` / `flow` / `bench-card` のベクター SVG 生成に特化しており、GUI スクリーンショット撮影や Graphviz 全文法の描画は対象外です。
- **完全オフライン検証**：`audit` はリポジトリ内の相対リンクのみを検証し、外部 HTTP/HTTPS 通信は行いません。

## ライセンス

MIT — [LICENSE](LICENSE) を参照してください。
