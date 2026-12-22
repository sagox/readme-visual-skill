[English](README.md) | 简体中文 | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-readme--visual--skill-blue)](https://skills.sh/sagox/readme-visual-skill/readme-visual-skill) [![CI](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/readme-visual-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-readme-visual-skill-5dbdd87f/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-readme-visual-skill-5dbdd87f)

# readme-visual-skill

**告别丑陋与断链的 README：零 DSL `flow --from .` 自动架构图（47 种技术栈图标）、6 类项目原型重构（`transform`）、10 项审计 + `AGENTS.md`/`AI.md`/`DESIGN.md`/`server.json`/`MITNC-1.0` 就绪度检测，本地运行仅 ~3 ms。**

![使用 readme-visual-skill 从 20/100 改造为 100/100 的动态演示](docs/screenshots/hero.gif)

```bash
# Agent Skill（支持 Claude Code、Codex、Cursor、OpenCode、Antigravity）
npx skills add sagox/readme-visual-skill
```

[在线 Rust-WASM 工作室](https://sagox.github.io/readme-visual-skill/) · [Agent Skill](skills/readme-visual-skill/SKILL.md) · [基准测试脚本](bench/run_bench.sh) · [更新日志](CHANGELOG.md)

### 在线浏览器 WASM 工作室（零上传）

![浏览器离线运行的 Rust-WASM 工作室与 47 种技术栈图标流程图](docs/screenshots/studio-live.png)

### 视觉输出示例（由 `readme-visual-skill` 离线生成）

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="readme-visual-skill 深浅自适应 Hero 横幅" src="docs/hero-dark.svg" width="100%" />
</picture>

| 零 DSL 自动架构图（`readme-visual-skill flow --from .`） | 基准对比卡（`readme-visual-skill bench-card`） |
|---|---|
| ![自动扫描架构流程预览](docs/flow-preview.svg) | ![基准对比卡预览](docs/bench-preview.svg) |

### 实测性能（`./bench/run_bench.sh`）

| 测试负载 | `readme-visual-skill`（720.7 KB） | 吞吐量 | Python3 标准库基线 | 外部依赖 |
|---|---:|---:|---:|---:|
| `audit`（414 行 README + 本地链接与就绪度校验） | **3.96 ms** | **252 ops/s** | 41.54 ms（快 **10.48x**） | **0 crates** |
| `hero`（`1200x400` 深浅双色 SVG） | **3.46 ms** | **289 ops/s** | 39.38 ms（快 **11.40x**） | **0 crates** |
| `flow`（多泳道 DAG + 技术栈图标胶囊） | **2.97 ms** | **337 ops/s** | 24.17 ms（快 **8.15x**） | **0 crates** |
| `bench-card`（自动缩放基准对比卡） | **3.17 ms** | **315 ops/s** | — | **0 crates** |

### 快速安装

```bash
npx skills add sagox/readme-visual-skill
brew install sagox/tap/readme-visual-skill
curl -fsSL https://raw.githubusercontent.com/sagox/readme-visual-skill/main/install.sh | sh
cargo install --git https://github.com/sagox/readme-visual-skill
```

### 常用命令（`flow --from` / `transform` / `audit`）

```bash
# 零 DSL 自动架构图：扫描任意仓库清单并自动生成带 47 种技术栈图标的架构图
readme-visual-skill flow --from . --theme obsidian --mode dark --out docs/flow.svg

# 或使用 [tag] 语法与别名自动匹配（Next.js/Drizzle/Neon/Vercel/Clerk/Stripe/K8s/Claude/MCP 等 47 种）
readme-visual-skill flow \
  --spec "Next.js UI [nextjs] -[edge]-> Vercel [vercel], Clerk [clerk]; Vercel [vercel] -[query]-> Drizzle [drizzle] -> Neon [neon]" \
  --out docs/flow.svg

# 自动识别 6 类项目原型（cli / agent-skill / mcp-server / library-sdk / web-app / research）并生成重构蓝图
readme-visual-skill transform . --theme swiss --out docs --write

# 审计当前仓库 README（0–100 分）并输出 AGENTS.md / AI.md / DESIGN.md / server.json / LICENSE 就绪度诊断
readme-visual-skill audit . --format text --strict --min-score 85

# 一键生成深浅自适应 Hero 与 4 张 SVG 套件
readme-visual-skill scaffold . --theme swiss --out docs --write
```

### 局限性与非目标（Limitations & Non-Goals）

- **启发式字符宽度估算**：纯 Rust `std` 实现不加载系统 TTF 字体或无头 Chromium，极端混合字体排版采用保守换行策略。
- **专注静态矢量 SVG**：仅生成 `hero`、`flow`、`bench-card` 矢量图，不负责网页截图或完整 Graphviz/Mermaid 语法渲染。
- **纯离线链接校验**：`audit` 仅校验仓库内部相对路径是否存在，不发起任何外部 HTTP/HTTPS 网络请求。

## 许可证

MIT — 详见 [LICENSE](LICENSE)。

---

**相关本地优先工具：** [devpad](https://github.com/sagox/devpad)（离线 Rust 开发便签与 MCP/JWT 检查器） · [thinkxray](https://github.com/sagox/thinkxray)（本地 Coding Agent 会话与 Token 消耗透视） · [planpeek](https://github.com/sagox/planpeek)（离线 Postgres `EXPLAIN` 计划对比与 MCP 分析器）
