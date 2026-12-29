# Visual Showcase Gallery (`readme-visual-skill v0.5.0`)

Every diagram below was generated 100% offline in `< 2 ms` by a single 681 KB pure-Rust binary (`0` external crates, `0` headless browser dependencies) using `[group:Cluster]` containers and **54 brand vector icons** (plus editable `.drawio` export via `--format drawio`).

---

## 1. Full-Stack Hono + Turborepo + Inngest — 54 Brand Icons (`Obsidian Dark`)

```bash
readme-visual-skill flow \
  --spec "Hono [hono][group:Edge API] -[dispatch]-> Turborepo [turborepo][group:Core Monorepo], Inngest [inngest][group:Core Monorepo]; Turborepo [turborepo][group:Core Monorepo] -[query]-> Drizzle [drizzle][group:Data & Storage] -> Neon [neon][group:Data & Storage]; Turborepo [turborepo][group:Core Monorepo] -[lint]-> Biome [biome][group:Quality]" \
  --title "Full-Stack Hono + Turborepo — 54 Brand Icons" \
  --theme obsidian --mode dark --out docs/showcase/fullstack-hono.svg
```

![Full-Stack Hono and Turborepo Clustered Architecture](docs/showcase/fullstack-hono.svg)

---

## 2. Full-Stack AI SaaS — Clustered Architecture (`Obsidian Dark`)

```bash
readme-visual-skill flow \
  --spec "Next.js UI [nextjs][group:Client & Edge] -[edge]-> Vercel [vercel][group:Client & Edge], Clerk [clerk][group:Client & Edge]; Vercel [vercel][group:Client & Edge] -[query]-> Drizzle ORM [drizzle][group:Data & Storage] -> Neon DB [neon][group:Data & Storage]; Vercel [vercel][group:Client & Edge] -[agents]-> Claude [anthropic][group:AI & Billing], Stripe [stripe][group:AI & Billing], MCP [mcp][group:AI & Billing]" \
  --title "Full-Stack AI SaaS — Clustered Architecture" \
  --theme obsidian --mode dark --out docs/showcase/fullstack-ai.svg
```

![Full-Stack AI SaaS Clustered Architecture](docs/showcase/fullstack-ai.svg)

---

## 3. Local MCP Server — Clustered Architecture (`Terminal Dark`)

```bash
readme-visual-skill flow \
  --spec "Claude Code [claude][group:Agent Hosts], Cursor [cursor][group:Agent Hosts], Codex [codex][group:Agent Hosts] -[JSON-RPC]-> MCP Server [mcp][group:Core Runtime] -> Rust Engine [rust][group:Core Runtime] -> Postgres [postgres][group:Data & Cache], Redis [redis][group:Data & Cache]" \
  --title "Local MCP Server — Clustered Architecture" \
  --theme terminal --mode dark --out docs/showcase/mcp-server.svg
```

![Local MCP Server Clustered Architecture](docs/showcase/mcp-server.svg)

---

## 4. Blood Toolchain — Clustered Architecture (`Swiss Light`)

```bash
readme-visual-skill flow \
  --spec "Blood CLI [blood][group:Toolchain] -[compile]-> Effect IR [rust][group:Compiler Core] -> WASM Target [wasm][group:Targets], Linux Binary [linux][group:Targets]" \
  --title "Blood Toolchain — Clustered Architecture" \
  --theme swiss --mode light --out docs/showcase/blood-cli-light.svg
```

![Blood Toolchain Clustered Architecture](docs/showcase/blood-cli-light.svg)

---

## 5. Interactive Step-Through & Git-Diff Walkthrough (`explain --diff` / `transform --html`)

Run `readme-visual-skill explain . --diff HEAD~1 --theme obsidian --out docs/walkthrough.html` to emit a self-contained single-file `docs/walkthrough.html` (`connect-src 'none'`, `Prev` / `Next` / `Step 1..N` playback, `←` / `→` keys, clickable SVG nodes/clusters, and `[CHANGED]` file cards).

- Example artifact: [`docs/walkthrough.html`](docs/walkthrough.html)
- Before/After vector comparison: [`docs/before-after.svg`](docs/before-after.svg)
