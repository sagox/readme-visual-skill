# Visual Showcase Gallery (`readme-visual-skill v0.6.0`)

Every diagram below was generated 100% offline in `~3 ms` by a single 711 KB pure-Rust binary (`0` external crates, `0` headless browser dependencies) using `[group:Cluster]` containers, **58 brand vector icons**, adaptive icon strips (`icons`), editable `.drawio` (`--format drawio`), and interactive React TSX (`--format react`).

---

## 1. Adaptive 1-Line Tech-Stack Icon Strip (`icons` · 58 Brand Marks)

```bash
readme-visual-skill icons \
  --list rust,hono,drizzle,neon,turborepo,biome,typst,aseprite,presto,trino,claude,mcp,wasm,docker \
  --title "58-Icon Adaptive Stack Strip (Zero CDNs)" --per-row 7 --theme obsidian --mode both \
  --out docs/showcase/icon-strip.svg --picture
```

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/showcase/icon-strip-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/showcase/icon-strip-light.svg" />
  <img alt="58-Icon Adaptive Stack Strip" src="docs/showcase/icon-strip-dark.svg" width="100%" />
</picture>

---

## 2. Full-Stack Hono + Turborepo + Typst — 58 Brand Icons (`Obsidian Dark`)

```bash
readme-visual-skill flow \
  --spec "Hono [hono][group:Edge API] -[dispatch]-> Turborepo [turborepo][group:Core Monorepo], Inngest [inngest][group:Core Monorepo]; Turborepo [turborepo][group:Core Monorepo] -[query]-> Drizzle [drizzle][group:Data & Storage] -> Neon [neon][group:Data & Storage]; Turborepo [turborepo][group:Core Monorepo] -[docs & lint]-> Biome [biome][group:Quality & Docs], Typst [typst][group:Quality & Docs]" \
  --title "Full-Stack Hono + Turborepo — 58 Brand Icons" \
  --theme obsidian --mode dark --out docs/showcase/fullstack-hono.svg
```

![Full-Stack Hono and Turborepo Clustered Architecture](docs/showcase/fullstack-hono.svg)

---

## 3. Full-Stack AI SaaS — Clustered Architecture (`Obsidian Dark`)

```bash
readme-visual-skill flow \
  --spec "Next.js UI [nextjs][group:Client & Edge] -[edge]-> Vercel [vercel][group:Client & Edge], Clerk [clerk][group:Client & Edge]; Vercel [vercel][group:Client & Edge] -[query]-> Drizzle ORM [drizzle][group:Data & Storage] -> Neon DB [neon][group:Data & Storage]; Vercel [vercel][group:Client & Edge] -[agents]-> Claude [anthropic][group:AI & Billing], Stripe [stripe][group:AI & Billing], MCP [mcp][group:AI & Billing]" \
  --title "Full-Stack AI SaaS — Clustered Architecture" \
  --theme obsidian --mode dark --out docs/showcase/fullstack-ai.svg
```

![Full-Stack AI SaaS Clustered Architecture](docs/showcase/fullstack-ai.svg)

---

## 4. Local MCP Server — Clustered Architecture (`Terminal Dark`)

```bash
readme-visual-skill flow \
  --spec "Claude Code [claude][group:Agent Hosts], Cursor [cursor][group:Agent Hosts], Codex [codex][group:Agent Hosts] -[JSON-RPC]-> MCP Server [mcp][group:Core Runtime] -> Rust Engine [rust][group:Core Runtime] -> Postgres [postgres][group:Data & Cache], Redis [redis][group:Data & Cache]" \
  --title "Local MCP Server — Clustered Architecture" \
  --theme terminal --mode dark --out docs/showcase/mcp-server.svg
```

![Local MCP Server Clustered Architecture](docs/showcase/mcp-server.svg)

---

## 5. Blood Toolchain — Clustered Architecture (`Swiss Light`)

```bash
readme-visual-skill flow \
  --spec "Blood CLI [blood][group:Toolchain] -[compile]-> Effect IR [rust][group:Compiler Core] -> WASM Target [wasm][group:Targets], Linux Binary [linux][group:Targets]" \
  --title "Blood Toolchain — Clustered Architecture" \
  --theme swiss --mode light --out docs/showcase/blood-cli-light.svg
```

![Blood Toolchain Clustered Architecture](docs/showcase/blood-cli-light.svg)

---

## 6. Interactive Step-Through Walkthrough & React TSX (`explain --diff` & `flow --format react`)

- Interactive offline HTML walkthrough: [`docs/walkthrough.html`](docs/walkthrough.html) (`readme-visual-skill explain . --diff HEAD~1 --out docs/walkthrough.html`)
- Self-contained React TSX component: [`docs/ArchitectureFlow.tsx`](docs/ArchitectureFlow.tsx) (`readme-visual-skill flow --from . --format react --out docs/ArchitectureFlow.tsx`)
- Before/After vector comparison: [`docs/before-after.svg`](docs/before-after.svg)
