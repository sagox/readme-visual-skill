[English](README.md) | 简体中文 | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)


# readme-visual-skill

**告别 Agent 生成的丑陋 README 与断链：10 项工程化审计（0–100 分）与深浅色自适应 SVG 生成，本地运行仅 ~3 ms。**

![使用 readme-visual-skill 前后对比](docs/screenshots/before-after.png)

```bash
# Agent Skill（支持 Claude Code、Codex、Cursor、OpenCode、Antigravity）
npx skills add sagox/readme-visual-skill
```

[在线 Rust-WASM 工作室](https://sagox.github.io/readme-visual-skill/) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [基准测试脚本](bench/run_bench.sh)

### 在线浏览器 WASM 工作室（零上传）

![浏览器离线运行的 Rust-WASM 工作室](docs/screenshots/studio-live.png)

### 视觉输出示例（由 `readme-visual-skill` 离线生成）

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill 深浅自适应 Hero 横幅" src="docs/hero-dark.svg" width="100%" />
</picture>

| 架构流程图（`readme-visual-skill flow`） | 基准对比卡（`readme-visual-skill bench-card`） |
|---|---|
| ![架构流程预览](docs/flow-preview.svg) | ![基准对比卡预览](docs/bench-preview.svg) |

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
