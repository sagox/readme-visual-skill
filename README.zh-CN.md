[English](README.md) | 简体中文 | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)


# readme-visual-skill

**603 KB 单二进制、零外部依赖的 README 视觉审计器（10 项防 AI 敷衍检查 0–100 分）与深浅色自适应 SVG 生成套件 — 离线运行比 Python 快 12.6 倍。**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill hero banner" src="docs/hero-dark.svg" width="100%" />
</picture>

```bash
# Agent Skill（支持 Claude Code、Codex、Cursor、OpenCode、Antigravity）
npx skills add sagox/readme-visual-skill
```

[在线 Rust-WASM 工作室](https://sagox.github.io/readme-visual-skill/) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [基准测试脚本](bench/run_bench.sh)

### 实测性能（`./bench/run_bench.sh`）

| 测试负载 | `readme-visual-skill`（602.7 KB） | 吞吐量 | Python3 标准库基线 | 外部依赖 |
|---|---:|---:|---:|---:|
| `audit`（414 行 README + 本地链接校验） | **3.12 ms** | **321 ops/s** | 39.24 ms（快 **12.60x**） | **0 crates** |
| `hero`（`1200x400` 深浅双色 SVG） | **2.65 ms** | **377 ops/s** | 36.22 ms（快 **13.66x**） | **0 crates** |
| `flow`（多泳道 DAG 架构图 SVG） | **2.60 ms** | **384 ops/s** | 21.87 ms（快 **8.40x**） | **0 crates** |
| `bench-card`（自动缩放基准对比卡） | **2.50 ms** | **400 ops/s** | — | **0 crates** |

### 快速安装

```bash
npx skills add sagox/readme-visual-skill
brew install sagox/tap/readme-visual-skill
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh
cargo install --git https://github.com/sagox/readme-visual-skill
```

### 常用命令

```bash
# 审计当前仓库 README（0–100 分），低于 85 分返回退出码 2
readme-visual-skill audit . --format text --strict --min-score 85

# 自动识别 Cargo.toml / package.json / go.mod / pyproject.toml 并生成全套 SVG
readme-visual-skill scaffold . --theme swiss --out docs --write

# 生成深浅自适应 1200x400 Hero 横幅与 <picture> 代码块
readme-visual-skill hero --title "my-project" --subtitle "零依赖本地 CLI" --metrics "500 KB,MIT" --mode both --out docs/hero.svg --picture

# 从精简管道语法生成架构流向图 SVG
readme-visual-skill flow --spec "Input -[parse]-> Core -> CLI, WASM, MCP" --out docs/flow.svg
```

### 局限性与非目标（Limitations & Non-Goals）

- **启发式字符宽度估算**：纯 Rust `std` 实现不加载系统 TTF 字体或无头 Chromium，极端混合字体排版采用保守换行策略。
- **专注静态矢量 SVG**：仅生成 `hero`、`flow`、`bench-card` 矢量图，不负责网页截图或完整 Graphviz/Mermaid 语法渲染。
- **纯离线链接校验**：`audit` 仅校验仓库内部相对路径是否存在，不发起任何外部 HTTP/HTTPS 网络请求。

## 许可证

MIT — 详见 [LICENSE](LICENSE)。
