# Visual Showcase Gallery (`readme-visual-skill v0.4.0`)

Every diagram below was generated 100% offline in `< 2 ms` by a single 634 KB pure-Rust binary (`0` external crates, `0` headless browser dependencies) using `[group:Cluster]` containers and **48 brand vector icons**.

---

## 1. Full-Stack AI SaaS — Clustered Architecture (`Obsidian Dark`)

```bash
readme-visual-skill flow \
  --spec "Next.js UI [nextjs][group:Client & Edge] -[edge]-> Vercel [vercel][group:Client & Edge], Clerk [clerk][group:Client & Edge]; Vercel [vercel][group:Client & Edge] -[query]-> Drizzle ORM [drizzle][group:Data & Storage] -> Neon DB [neon][group:Data & Storage]; Vercel [vercel][group:Client & Edge] -[agents]-> Claude [anthropic][group:AI & Billing], Stripe [stripe][group:AI & Billing], MCP [mcp][group:AI & Billing]" \
  --title "Full-Stack AI SaaS — Clustered Architecture" \
  --theme obsidian --mode dark --out docs/showcase/fullstack-ai.svg
```

![Full-Stack AI SaaS Clustered Architecture](docs/showcase/fullstack-ai.svg)

---

## 2. Local MCP Server — Clustered Architecture (`Terminal Dark`)

```bash
readme-visual-skill flow \
  --spec "Claude Code [claude][group:Agent Hosts], Cursor [cursor][group:Agent Hosts], Codex [codex][group:Agent Hosts] -[JSON-RPC]-> MCP Server [mcp][group:Core Runtime] -> Rust Engine [rust][group:Core Runtime] -> Postgres [postgres][group:Data & Cache], Redis [redis][group:Data & Cache]" \
  --title "Local MCP Server — Clustered Architecture" \
  --theme terminal --mode dark --out docs/showcase/mcp-server.svg
```

![Local MCP Server Clustered Architecture](docs/showcase/mcp-server.svg)

---

## 3. Blood Toolchain — Clustered Architecture (`Swiss Light`)

```bash
readme-visual-skill flow \
  --spec "Blood CLI [blood][group:Toolchain] -[compile]-> Effect IR [rust][group:Compiler Core] -> WASM Target [wasm][group:Targets], Linux Binary [linux][group:Targets]" \
  --title "Blood Toolchain — Clustered Architecture" \
  --theme swiss --mode light --out docs/showcase/blood-cli-light.svg
```

![Blood Toolchain Clustered Architecture](docs/showcase/blood-cli-light.svg)

---

## 4. Zero-Egress Interactive HTML Walkthrough (`transform --html`)

Run `readme-visual-skill transform . --html --theme obsidian --out docs` to emit a self-contained single-file `docs/walkthrough.html` (`connect-src 'none'`, interactive 4-step tabs, light/dark toggle, readiness summary).

- Example artifact: [`docs/walkthrough.html`](docs/walkthrough.html)
