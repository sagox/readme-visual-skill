[English](README.md) | 简体中文 | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**告别丑陋与断链的 README：分组容器 `flow --from .` 自动架构图（48 种品牌矢量图标）、交互式离线 HTML 导览（`transform --html`）、6 类项目原型重构与 10 项审计 + `AGENTS.md`/`AI.md`/`DESIGN.md`/`guides/index.json`/`server.json`/安全就绪度检测，本地运行仅 ~2 ms。**

![使用 readme-visual-skill 从 20/100 改造为 48 图标分组架构与 HTML 导览的动态演示](docs/screenshots/hero.gif)

```bash
# Agent Skill（支持 Claude Code、Codex、Cursor、OpenCode、Antigravity）
npx skills add sagox/readme-visual-skill
```

[在线 Rust-WASM 工作室](https://sagox.github.io/readme-visual-skill/) · [视觉输出画廊](SHOWCASE.md) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [基准测试脚本](bench/run_bench.sh) · [更新日志](CHANGELOG.md)

### 在线浏览器 WASM 工作室（零上传）

![浏览器离线运行的 Rust-WASM 工作室与 48 种品牌图标流程图](docs/screenshots/studio-live.png)

### 视觉输出示例（由 `readme-visual-skill` 离线生成）

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill 深浅自适应 Hero 横幅" src="docs/hero-dark.svg" width="100%" />
</picture>

| 分组自动架构图（`readme-visual-skill flow --from .`） | 基准对比卡（`readme-visual-skill bench-card`） |
|---|---|
| ![自动扫描分组架构预览](docs/flow-preview.svg) | ![基准对比卡预览](docs/bench-preview.svg) |

查看 **[SHOWCASE.md](SHOWCASE.md)** 获取 Full-Stack AI SaaS、本地 MCP 服务器与 Blood 工具链分组架构图及 [`docs/walkthrough.html`](docs/walkthrough.html)。

### 实测性能（`./bench/run_bench.sh`）

| 测试负载 | `readme-visual-skill`（634.5 KB） | 吞吐量 | Python3 标准库基线 | 外部依赖 |
|---|---:|---:|---:|---:|
| `audit`（414 行 README + 本地链接与就绪度校验） | **2.61 ms** | **383 ops/s** | 22.85 ms（快 **8.75x**） | **0 crates** |
| `hero`（`1200x400` 深浅双色 SVG） | **1.81 ms** | **552 ops/s** | 22.30 ms（快 **12.31x**） | **0 crates** |
| `flow`（分组集群 DAG + 48 种品牌矢量图标） | **1.75 ms** | **573 ops/s** | 13.11 ms（快 **7.51x**） | **0 crates** |
| `bench-card`（自动缩放基准对比卡） | **1.64 ms** | **609 ops/s** | — | **0 crates** |

### 快速安装

```bash
npx skills add sagox/readme-visual-skill
brew install sagox/tap/readme-visual-skill
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh
cargo install --git https://github.com/sagox/readme-visual-skill
```

### 常用命令（`flow --from` / `[group:Label]` / `transform --html` / `audit`）

```bash
# 零 DSL 自动分组架构图：扫描任意仓库清单并生成带 48 种品牌矢量图标的分组架构图
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg

# 或使用 [tag] + [group:Label] 分组容器语法（支持 Next.js/Drizzle/Neon/Vercel/Clerk/Stripe/K8s/Claude/MCP/Blood 等 48 种）
readme-visual-skill flow \
  --spec "Next.js UI [nextjs][group:Client & Edge] -[edge]-> Vercel [vercel][group:Client & Edge], Clerk [clerk][group:Client & Edge]; Vercel [vercel][group:Client & Edge] -[query]-> Drizzle [drizzle][group:Data] -> Neon [neon][group:Data]" \
  --out docs/flow.svg

# 自动提取现有命令、识别 6 类原型并生成重构蓝图与零外联交互式 HTML 导览
readme-visual-skill transform . --html --theme obsidian --out docs
readme-visual-skill transform . --theme swiss --out docs --write

# 审计当前仓库 README（0–100 分）并输出 AGENTS.md / AI.md / DESIGN.md / guides/index.json / server.json / 安全警告诊断
readme-visual-skill audit . --format text --strict --min-score 85

# 一键生成深浅自适应 Hero 与 4 张 SVG 套件
readme-visual-skill scaffold . --theme swiss --out docs --write
```

### 局限性与非目标（Limitations & Non-Goals）

- **启发式字符宽度估算**：纯 Rust `std` 实现不加载系统 TTF 字体或无头 Chromium，极端混合字体排版采用保守换行策略。
- **专注静态矢量 SVG 与自包含 HTML**：仅生成 `hero`、`flow`、`bench-card` 矢量图及零外联 `walkthrough.html`，不负责网页截图或完整 Graphviz/Mermaid 语法渲染。
- **纯离线链接校验**：`audit` 仅校验仓库内部相对路径是否存在，不发起任何外部 HTTP/HTTPS 网络请求。

## 许可证

MIT — 详见 [LICENSE](LICENSE)。

---

**相关本地优先工具：** [devpad](https://github.com/sagox/devpad)（离线开发便签与 MCP/JWT 检查器） · [thinkxray](https://github.com/sagox/thinkxray)（本地 Coding Agent 会话与 Token 消耗透视） · [planpeek](https://github.com/sagox/planpeek)（离线 Postgres `EXPLAIN` 计划对比与 MCP 分析器）
