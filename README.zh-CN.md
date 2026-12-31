[English](README.md) | 简体中文 | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**一行命令把仓库或 Git Diff 变成 58 图标技术栈条、交互式 HTML / React TSX 架构图、可编辑 `.drawio` 与 100/100 反套话审计报告——711 KB 离线纯 Rust 二进制（~3 ms）。**

![readme-visual-skill 在线 WASM 工作室与深浅双色视觉生成演示](docs/screenshots/hero.gif)

```bash
# 1. 零安装运行（自动下载并校验 SHA-256）
npx readme-visual-skill icons --list rust,hono,drizzle,typst --mode both --out docs/icons --picture

# 2. Agent Skill（支持 Claude Code、Codex、Cursor、Gemini CLI、OpenCode、Antigravity）
npx skills add sagox/readme-visual-skill

# 3. Homebrew（macOS & Linux）
brew install sagox/tap/readme-visual-skill
```

[在线 Rust-WASM 工作室](https://sagox.github.io/readme-visual-skill/) · [视觉输出画廊](SHOWCASE.md) · [交互式导览示例](docs/walkthrough.html) · [React TSX 导出](docs/ArchitectureFlow.tsx) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [更新日志](CHANGELOG.md)

### 2×2 视觉输出展示（100% 离线生成）

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill 深浅自适应 Hero 横幅" src="docs/hero-dark.svg" width="100%" />
</picture>

| 分组自动架构图（`flow --from .` · 58 图标） | 单行技术栈图标条（`icons` · 零 CDN） |
|---|---|
| ![自动扫描分组架构预览](docs/flow-preview.svg) | ![58 图标自适应技术栈条预览](docs/showcase/icon-strip-dark.svg) |
| **Full-Stack Hono + Typst（`SHOWCASE.md`）** | **改造前后对比（`20/100 → 100/100`）** |
| ![Full-Stack Hono 与 Typst 分组架构图](docs/showcase/fullstack-hono.svg) | ![使用 readme-visual-skill 从 20/100 改造为 100/100 的对比图](docs/before-after.svg) |

查看 **[SHOWCASE.md](SHOWCASE.md)** 获取 AI SaaS、本地 MCP 与 Blood 工具链架构图，**[docs/bench-preview.svg](docs/bench-preview.svg)** 获取基准对比卡，以及 **[浏览器离线 WASM 工作室](docs/screenshots/studio-live.png)**。

### 实测性能（`./bench/run_bench.sh`）

| 测试负载 | `readme-visual-skill`（711 KB） | 吞吐量 | Python3 标准库基线 | 外部依赖 |
|---|---:|---:|---:|---:|
| `audit`（414 行 README + 本地链接与就绪度校验） | **6.80 ms** | **147 ops/s** | 46.30 ms（快 **6.81x**） | **0 crates** |
| `hero`（`1200x400` 深浅双色 SVG） | **3.55 ms** | **282 ops/s** | 41.07 ms（快 **11.58x**） | **0 crates** |
| `flow`（分组集群 DAG + 58 种品牌矢量图标） | **3.31 ms** | **302 ops/s** | 25.02 ms（快 **7.56x**） | **0 crates** |
| `bench-card`（自动缩放基准对比卡） | **3.15 ms** | **317 ops/s** | — | **0 crates** |

### 快速安装与常用命令

```bash
npx readme-visual-skill --help
npx skills add sagox/readme-visual-skill
brew install sagox/tap/readme-visual-skill
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh

# 生成深浅自适应 58 图标技术栈条（支持 rust/hono/drizzle/typst/aseprite/presto/trino 等）
readme-visual-skill icons --list rust,hono,drizzle,neon,typst,aseprite,trino --mode both --out docs/icons --picture
readme-visual-skill icons --from . --theme obsidian --mode both --out docs/icons --picture

# 交互式架构步进回放与 Git-Diff 影响分析（自动高亮 [CHANGED] 文件，严格 CSP connect-src 'none'）
readme-visual-skill explain . --diff HEAD~1 --theme obsidian --out docs/walkthrough.html
readme-visual-skill explain . --changed-files src/api.ts,db/schema.sql --format json

# 零 DSL 自动分组架构图（支持 SVG、可编辑 draw.io XML 或交互式 React TSX）
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg
readme-visual-skill flow --from . --format drawio --out docs/flow.drawio
readme-visual-skill flow --from . --format react --out docs/ArchitectureFlow.tsx

# 自动提取现有命令、识别 6 类原型并生成重构蓝图与零外联交互式 HTML 导览
readme-visual-skill transform . --html --theme obsidian --out docs
readme-visual-skill transform . --theme swiss --out docs --write

# 审计当前仓库 README（0–100 分）并输出反套话词检测与 AGENTS.md / gemini-extension.json / server.json / readme.spec.json 诊断
readme-visual-skill audit . --format text --strict --min-score 100
```

### 局限性与非目标（Limitations & Non-Goals）

- **启发式字符宽度估算**：纯 Rust `std` 实现不加载系统 TTF 字体或无头 Chromium，极端混合字体排版采用保守换行策略。
- **专注静态矢量 SVG、`.drawio`、React TSX 与自包含 HTML**：仅生成 `hero`、`flow`、`icons`、`bench-card` 矢量图、`<mxfile>` draw.io XML、`ArchitectureFlow.tsx` 及零外联 `walkthrough.html`，不负责网页截图或完整 Graphviz/Mermaid 语法渲染。
- **纯离线链接校验**：`audit` 仅校验仓库内部相对路径是否存在，不发起任何外部 HTTP/HTTPS 网络请求。

## 许可证

MIT — 详见 [LICENSE](LICENSE)。

---

**相关本地优先工具：** [devpad](https://github.com/sagox/devpad)（离线开发便签与密钥脱敏/MCP/JWT 检查器） · [thinkxray](https://github.com/sagox/thinkxray)（本地 Coding Agent MCP 膨胀诊断与 Token 消耗透视） · [planpeek](https://github.com/sagox/planpeek)（离线 Postgres `EXPLAIN` 计划对比与 SQL 迁移审计）
