const DEFAULT_TF_FILES = JSON.stringify(
  [
    {
      path: "Cargo.toml",
      content:
        "[package]\nname = \"edge-gateway\"\nversion = \"0.3.0\"\ndescription = \"Low-latency local MCP & HTTP gateway\"\n[[bin]]\nname = \"edge-gateway\"\n"
    },
    { path: ".mcp.json", content: "{}" },
    { path: "server.json", content: "{\"name\":\"edge-gateway\"}" },
    { path: "AGENTS.md", content: "# Agents\n" },
    { path: "AI.md", content: "# AI Guide\n" },
    { path: "LICENSE", content: "MIT License" }
  ],
  null,
  2
);

const DEFAULT_TF_README = [
  "# edge-gateway",
  "",
  "A fast gateway for local tools.",
  "",
  "```",
  "+--------+     +--------+",
  "| Client | --> | Server |",
  "+--------+     +--------+",
  "```"
].join("\n");

const DEFAULT_EX_FILES = JSON.stringify(
  [
    {
      path: "package.json",
      content:
        "{\"name\":\"hono-edge-kit\",\"version\":\"0.5.0\",\"dependencies\":{\"hono\":\"4.7.0\",\"drizzle-orm\":\"0.40.0\",\"@neondatabase/serverless\":\"0.10.0\",\"inngest\":\"3.25.0\"}}"
    },
    { path: "turbo.json", content: "{}" },
    { path: "biome.json", content: "{}" },
    { path: "src/api.ts", content: "export const app = {};" },
    { path: "db/schema.sql", content: "CREATE TABLE events(id int);" },
    { path: ".github/workflows/ci.yml", content: "name: CI" },
    { path: "LICENSE", content: "MIT License" }
  ],
  null,
  2
);

const DEFAULT_EX_CHANGED = "src/api.ts, db/schema.sql, .github/workflows/ci.yml";

const PRESETS = {
  "hero-studio": {
    tab: "hero",
    theme: "swiss",
    mode: "dark",
    title: "readme-visual-skill",
    eyebrow: "ZERO-DEPENDENCY VISUAL KIT v0.6",
    subtitle: "Explain --diff walkthroughs, 58-icon strips, flow --format react/drawio, and 100/100 README transform in ~2 ms.",
    metrics: "58 brand vector icons, 1-line icon strips, flow --format react, explain --diff"
  },
  "flow-stack": {
    tab: "flow",
    theme: "obsidian",
    mode: "dark",
    flowTitle: "Gateway & Agent Stack — Clustered Architecture",
    flowSpec:
      "Gateway [go][group:Edge] -[RPC]-> Engine [rust][group:Core]\nEngine [rust][group:Core] -[cache]-> Cache [redis][group:Data], DB [postgres][group:Data]\nEngine [rust][group:Core] -[MCP]-> Claude [claude][group:Agents], Codex [codex][group:Agents]"
  },
  "flow-fullstack": {
    tab: "flow",
    theme: "obsidian",
    mode: "dark",
    flowTitle: "Full-Stack Hono & Turborepo — 58 Brand Icons",
    flowSpec:
      "Hono API [hono][group:Client & Edge] -[queue]-> Inngest [inngest][group:Core Runtime], Turborepo [turborepo][group:Core Runtime]\nTurborepo [turborepo][group:Core Runtime] -[query]-> Drizzle ORM [drizzle][group:Data & Storage] -> Neon DB [neon][group:Data & Storage]\nTurborepo [turborepo][group:Core Runtime] -[checks]-> Biome [biome][group:Quality & CI], Typst [typst][group:Docs], Trino [trino][group:Data & Storage]"
  },
  "icons-strip": {
    tab: "icons",
    theme: "obsidian",
    mode: "dark",
    iconsTitle: "58-Icon Adaptive Stack Strip",
    iconsList: "rust, hono, drizzle, neon, turborepo, biome, typst, aseprite, presto, trino, claude, mcp, wasm, docker",
    iconsPerRow: "7"
  },
  "flow-agent": {
    tab: "flow",
    theme: "obsidian",
    mode: "dark",
    flowTitle: "Agent Skill & Visual Pipeline",
    flowSpec:
      "README.md [github] -[audit]-> Rust Core [rust]\nManifests [mcp] -[transform]-> Rust Core [rust]\nRust Core [rust] -[render]-> Hero + Clustered Flow [wasm], HTML Walkthrough [linux]\nRust Core [rust] -[serve]-> Claude [claude], Codex [codex], Cursor [cursor]"
  },
  "bench-rust": {
    tab: "bench",
    theme: "terminal",
    mode: "dark",
    benchTitle: "Cold-Start CLI Latency",
    benchMetric: "Latency (ms)",
    benchRows:
      "readme-visual-skill flow:3.02:ms\nreadme-visual-skill hero:3.07:ms\nreadme-visual-skill audit:5.60:ms\nPython3 flow baseline:21.70:ms\nPython3 audit baseline:41.73:ms",
    benchFooter: "Measured locally via bench/run_bench.sh (median of 15 runs, Linux x86_64)"
  },
  "audit-slop": {
    tab: "audit",
    auditText: [
      "# SuperAI Tool",
      "",
      "- 🚀 Blazing fast AI magic",
      "- ✨ Seamless next-gen DX",
      "- ⚡ Zero config needed",
      "",
      "```",
      "+--------+     +--------+",
      "| Client | --> | Server |",
      "+--------+     +--------+",
      "```",
      "",
      "Install it from [missing guide](docs/missing-guide.md)."
    ].join("\n")
  },
  "audit-gold": {
    tab: "audit",
    auditText: [
      "EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md)",
      "",
      "# readme-visual-skill",
      "",
      "**<1 MB single-binary, zero-dependency README transformer, 58-icon strip, explain --diff & SVG/draw.io/React generator — ~2 ms offline.**",
      "",
      "<picture>",
      "  <source media=\"(prefers-color-scheme: dark)\" srcset=\"docs/hero-dark.svg\" />",
      "  <source media=\"(prefers-color-scheme: light)\" srcset=\"docs/hero-light.svg\" />",
      "  <img alt=\"readme-visual-skill\" src=\"docs/hero-dark.svg\" width=\"100%\" />",
      "</picture>",
      "",
      "```bash",
      "npx skills add sagox/readme-visual-skill",
      "```",
      "",
      "See [Agent Skill](SKILL.md) and [LICENSE](LICENSE).",
      "",
      "## Limitations & Non-Goals",
      "",
      "- Deterministic local SVG & Markdown tooling only."
    ].join("\n")
  },
  "transform-rust": {
    tab: "transform",
    theme: "swiss",
    mode: "dark",
    tfName: "edge-gateway",
    tfArchetype: "auto",
    tfFiles: DEFAULT_TF_FILES,
    tfReadme: DEFAULT_TF_README
  },
  "explain-hono": {
    tab: "explain",
    theme: "obsidian",
    mode: "dark",
    exName: "hono-edge-kit",
    exChanged: DEFAULT_EX_CHANGED,
    exFiles: DEFAULT_EX_FILES,
    exReadme: "# hono-edge-kit\n\nEdge API with Hono, Turborepo, Drizzle, Neon & Inngest.\n"
  }
};

let wasmExports = null;
let currentTab = "hero";
let currentMode = "dark";
let lastSvg = "";
let lastWalkthroughHtml = "";
let explainState = { steps: [], curStep: 0, focusNode: null };

const encoder = new TextEncoder();
const decoder = new TextDecoder();

const elStatus = document.getElementById("wasm-status");
const elTheme = document.getElementById("select-theme");
const elBtnMode = document.getElementById("btn-mode");
const elBtnShare = document.getElementById("btn-share");
const elBtnCopyPic = document.getElementById("btn-copy-picture");
const elBtnDownloadSvg = document.getElementById("btn-download-svg");
const elBtnDownloadTsx = document.getElementById("btn-download-tsx");
const elBtnDownloadHtml = document.getElementById("btn-download-html");
const elBtnCopyTransform = document.getElementById("btn-copy-transform");

const elPreviewTitle = document.getElementById("preview-title");
const elSvgPreview = document.getElementById("svg-preview");
const elAuditResults = document.getElementById("audit-results");
const elAuditSummary = document.getElementById("audit-summary");
const elAuditReadiness = document.getElementById("audit-readiness");
const elAuditFindings = document.getElementById("audit-findings");

const elTransformResults = document.getElementById("transform-results");
const elTfSummary = document.getElementById("tf-summary");
const elTfTags = document.getElementById("tf-tags");
const elTfCommands = document.getElementById("tf-commands");
const elTfOutput = document.getElementById("tf-output");

const elExplainResults = document.getElementById("explain-results");
const elExSummary = document.getElementById("ex-summary");
const elExStepPills = document.getElementById("ex-step-pills");
const elExSvg = document.getElementById("ex-svg");
const elExStepCard = document.getElementById("ex-step-card");
const elExPrev = document.getElementById("ex-prev");
const elExNext = document.getElementById("ex-next");
const elExAll = document.getElementById("ex-all");

const panels = {
  hero: document.getElementById("panel-hero"),
  flow: document.getElementById("panel-flow"),
  icons: document.getElementById("panel-icons"),
  bench: document.getElementById("panel-bench"),
  audit: document.getElementById("panel-audit"),
  transform: document.getElementById("panel-transform"),
  explain: document.getElementById("panel-explain")
};

const elHeroTitle = document.getElementById("hero-title");
const elHeroEyebrow = document.getElementById("hero-eyebrow");
const elHeroSubtitle = document.getElementById("hero-subtitle");
const elHeroMetrics = document.getElementById("hero-metrics");

const elFlowTitle = document.getElementById("flow-title");
const elFlowSpec = document.getElementById("flow-spec");

const elIconsTitle = document.getElementById("icons-title");
const elIconsPerRow = document.getElementById("icons-per-row");
const elIconsList = document.getElementById("icons-list");

const elBenchTitle = document.getElementById("bench-title");
const elBenchMetric = document.getElementById("bench-metric");
const elBenchRows = document.getElementById("bench-rows");
const elBenchFooter = document.getElementById("bench-footer");

const elAuditInput = document.getElementById("audit-input");

const elTfName = document.getElementById("tf-name");
const elTfArchetype = document.getElementById("tf-archetype");
const elTfFiles = document.getElementById("tf-files");
const elTfReadme = document.getElementById("tf-readme");

const elExName = document.getElementById("ex-name");
const elExChanged = document.getElementById("ex-changed");
const elExFiles = document.getElementById("ex-files");
const elExReadme = document.getElementById("ex-readme");

function encodeBase64Url(text) {
  const bytes = encoder.encode(text);
  let bin = "";
  for (let i = 0; i < bytes.length; i += 1) {
    bin += String.fromCharCode(bytes[i]);
  }
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/g, "");
}

function decodeBase64Url(str) {
  const padLen = (4 - (str.length % 4)) % 4;
  const b64 = str.replace(/-/g, "+").replace(/_/g, "/") + "=".repeat(padLen);
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i += 1) {
    bytes[i] = bin.charCodeAt(i);
  }
  return decoder.decode(bytes);
}

function callWasm(fnName, payloadStr) {
  if (!wasmExports || typeof wasmExports[fnName] !== "function") {
    return { ok: false, text: `WASM export '${fnName}' unavailable` };
  }
  const bytes = encoder.encode(payloadStr);
  const ptr = wasmExports.alloc(bytes.length);
  new Uint8Array(wasmExports.memory.buffer, ptr, bytes.length).set(bytes);
  const rc = wasmExports[fnName](ptr, bytes.length);
  wasmExports.dealloc(ptr, bytes.length);
  const outPtr = wasmExports.result_ptr();
  const outLen = wasmExports.result_len();
  const outText = decoder.decode(new Uint8Array(wasmExports.memory.buffer, outPtr, outLen));
  return { ok: rc === 0, text: outText };
}

function renderSvgInto(svgText) {
  elSvgPreview.innerHTML = "";
  lastSvg = svgText;
  const parser = new DOMParser();
  const doc = parser.parseFromString(svgText, "image/svg+xml");
  if (doc.documentElement && doc.documentElement.tagName.toLowerCase() === "svg") {
    elSvgPreview.appendChild(document.importNode(doc.documentElement, true));
  }
}

function makeStat(label, value) {
  const box = document.createElement("div");
  box.className = "stat";
  const k = document.createElement("div");
  k.className = "k";
  k.textContent = label;
  const v = document.createElement("div");
  v.className = "v";
  v.textContent = value;
  box.appendChild(k);
  box.appendChild(v);
  return box;
}

function renderAuditView(rep) {
  elAuditSummary.innerHTML = "";
  elAuditFindings.innerHTML = "";
  elAuditSummary.appendChild(makeStat("Score", `${rep.score} / ${rep.max_score}`));
  elAuditSummary.appendChild(makeStat("Grade", rep.grade));
  elAuditSummary.appendChild(makeStat("Lines", String(rep.line_count)));
  elAuditSummary.appendChild(makeStat("Emojis", String(rep.emoji_count)));
  elAuditSummary.appendChild(makeStat("ASCII-Art Lines", String(rep.ascii_art_lines.length)));

  if (rep.agent_license_readiness) {
    elAuditReadiness.classList.remove("hidden");
    elAuditReadiness.textContent = `Agent & License Readiness — ${rep.agent_license_readiness.readiness_summary}`;
  } else {
    elAuditReadiness.classList.add("hidden");
  }

  for (const f of rep.findings) {
    const card = document.createElement("div");
    card.className = f.passed ? "card" : "card fail";
    const t = document.createElement("div");
    t.className = "card-title";
    const linePart = f.line ? ` (line ${f.line})` : "";
    t.textContent = `[${f.passed ? "PASS" : "FAIL"}] ${f.points}/${f.max_points} — ${f.title}${linePart}`;
    const b = document.createElement("div");
    b.className = "card-body";
    b.textContent = f.detail;
    card.appendChild(t);
    card.appendChild(b);
    if (!f.passed && f.fix_snippet) {
      const fix = document.createElement("div");
      fix.className = "card-fix";
      fix.textContent = f.fix_snippet;
      card.appendChild(fix);
    }
    elAuditFindings.appendChild(card);
  }
}

function renderTransformView(data) {
  elTfSummary.innerHTML = "";
  elTfTags.innerHTML = "";

  elTfSummary.appendChild(makeStat("Archetype", `${data.archetype} (${data.archetype_label})`));
  elTfSummary.appendChild(makeStat("Language", `${data.metadata.language} v${data.metadata.version}`));
  const beforeScore = data.audit_before ? `${data.audit_before.score}/100` : "n/a";
  elTfSummary.appendChild(makeStat("Before -> After", `${beforeScore} -> ${data.audit_after.score}/100`));
  if (data.audit_after.agent_license_readiness) {
    elTfSummary.appendChild(makeStat("License", data.audit_after.agent_license_readiness.license_type));
  }

  for (const tag of data.stack_tags || []) {
    const pill = document.createElement("span");
    pill.className = "tag-pill";
    pill.textContent = `[${tag}]`;
    elTfTags.appendChild(pill);
  }

  elTfCommands.textContent = [
    data.recommended_hero_cmd,
    data.recommended_flow_cmd,
    data.recommended_bench_cmd
  ].join("\n");
  elTfOutput.value = data.transformed_readme || "";
  lastWalkthroughHtml = data.walkthrough_html || "";
}

function renderExplainStep(stepIdx, nodeName) {
  const steps = explainState.steps || [];
  const nodes = elExSvg.querySelectorAll(".rv-node");
  const clusters = elExSvg.querySelectorAll(".rv-cluster");
  const edges = elExSvg.querySelectorAll(".rv-edge");
  const pills = elExStepPills.querySelectorAll("[data-walk-step]");

  if (stepIdx === null) {
    for (const el of [...nodes, ...clusters, ...edges]) {
      el.classList.remove("dimmed", "active-node");
      el.classList.add("highlighted");
    }
    for (const p of pills) p.classList.remove("active-step");
    elExStepCard.className = "step-card";
    elExStepCard.textContent = `Showing all ${steps.length} architectural layers. Click Next, a Step pill, or any SVG node to focus.`;
    return;
  }

  if (!steps.length) {
    elExStepCard.textContent = "No architectural steps generated.";
    return;
  }

  const cur = ((stepIdx % steps.length) + steps.length) % steps.length;
  explainState.curStep = cur;
  explainState.focusNode = nodeName || null;

  for (const p of pills) {
    p.classList.toggle("active-step", Number(p.getAttribute("data-walk-step")) === cur);
  }

  const activeNodes = new Set();
  for (const n of nodes) {
    const match = explainState.focusNode
      ? n.getAttribute("data-node") === explainState.focusNode
      : Number(n.getAttribute("data-step")) === cur;
    if (match) activeNodes.add(n.getAttribute("data-node"));
    n.classList.toggle("dimmed", !match);
    n.classList.toggle("highlighted", match);
    n.classList.toggle("active-node", match);
  }
  for (const c of clusters) {
    const match = Number(c.getAttribute("data-step")) === cur;
    c.classList.toggle("dimmed", !match);
    c.classList.toggle("highlighted", match);
  }
  for (const e of edges) {
    const match =
      activeNodes.has(e.getAttribute("data-from")) ||
      activeNodes.has(e.getAttribute("data-to"));
    e.classList.toggle("dimmed", !match);
    e.classList.toggle("highlighted", match);
  }

  const st = steps[cur];
  elExStepCard.innerHTML = "";
  elExStepCard.className =
    st.changed_files && st.changed_files.length ? "step-card has-changes" : "step-card";

  const head = document.createElement("div");
  head.className = "step-head";
  const titleEl = document.createElement("strong");
  const focusSuffix = explainState.focusNode ? ` (${explainState.focusNode})` : "";
  titleEl.textContent = `Step ${cur + 1}/${steps.length}: ${st.title}${focusSuffix}`;
  head.appendChild(titleEl);

  if (st.changed_files && st.changed_files.length) {
    const badge = document.createElement("span");
    badge.className = "badge-chg";
    badge.textContent = `[CHANGED] ${st.changed_files.length} file(s)`;
    head.appendChild(badge);
  }
  elExStepCard.appendChild(head);

  const roleEl = document.createElement("div");
  roleEl.className = "card-body";
  roleEl.textContent = st.role;
  elExStepCard.appendChild(roleEl);

  if (st.files && st.files.length) {
    const fl = document.createElement("div");
    fl.className = "file-list";
    const chSet = new Set(st.changed_files || []);
    for (const f of st.files) {
      const chip = document.createElement("span");
      const isCh = chSet.has(f);
      chip.className = isCh ? "file-chip chg" : "file-chip";
      chip.textContent = isCh ? `[CHANGED] ${f}` : f;
      fl.appendChild(chip);
    }
    elExStepCard.appendChild(fl);
  }
}

function renderExplainView(data) {
  elExSummary.innerHTML = "";
  elExStepPills.innerHTML = "";
  elExSvg.innerHTML = "";

  elExSummary.appendChild(makeStat("Archetype", `${data.archetype} (${data.archetype_label})`));
  elExSummary.appendChild(makeStat("Layers / Steps", String((data.steps || []).length)));
  elExSummary.appendChild(makeStat("Changed Files", String((data.changed_files || []).length)));
  elExSummary.appendChild(makeStat("Impacted Steps", String((data.impacted_steps || []).length)));

  explainState = { steps: data.steps || [], curStep: 0, focusNode: null };
  lastWalkthroughHtml = data.walkthrough_html || "";

  const parser = new DOMParser();
  const doc = parser.parseFromString(data.architecture_svg || "", "image/svg+xml");
  if (doc.documentElement && doc.documentElement.tagName.toLowerCase() === "svg") {
    elExSvg.appendChild(document.importNode(doc.documentElement, true));
  }

  for (let i = 0; i < explainState.steps.length; i += 1) {
    const s = explainState.steps[i];
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className =
      s.changed_files && s.changed_files.length ? "btn small changed-step" : "btn small";
    btn.setAttribute("data-walk-step", String(i));
    const ch = s.changed_files && s.changed_files.length ? ` (${s.changed_files.length})` : "";
    btn.textContent = `Step ${i + 1}: ${s.title}${ch}`;
    btn.addEventListener("click", () => renderExplainStep(i, null));
    elExStepPills.appendChild(btn);
  }

  for (const n of elExSvg.querySelectorAll(".rv-node")) {
    n.addEventListener("click", (ev) => {
      ev.stopPropagation();
      renderExplainStep(Number(n.getAttribute("data-step")), n.getAttribute("data-node"));
    });
  }
  for (const c of elExSvg.querySelectorAll(".rv-cluster")) {
    c.addEventListener("click", () => {
      renderExplainStep(Number(c.getAttribute("data-step")), null);
    });
  }

  renderExplainStep(0, null);
}

function runCurrent() {
  const theme = elTheme.value;
  const mode = currentMode;

  if (currentTab === "audit") {
    elPreviewTitle.textContent = "Audit Report (10 Checks + Agent & License Readiness)";
    elSvgPreview.classList.add("hidden");
    elAuditResults.classList.remove("hidden");
    elTransformResults.classList.add("hidden");
    elExplainResults.classList.add("hidden");
    elBtnCopyPic.classList.add("hidden");
    elBtnDownloadSvg.classList.add("hidden");
    elBtnDownloadTsx.classList.add("hidden");
    elBtnDownloadHtml.classList.add("hidden");
    elBtnCopyTransform.classList.add("hidden");

    const res = callWasm("audit_readme_json", elAuditInput.value);
    if (res.ok) {
      renderAuditView(JSON.parse(res.text));
    }
    return;
  }

  if (currentTab === "transform") {
    elPreviewTitle.textContent = `README Transformation Blueprint (${theme})`;
    elSvgPreview.classList.add("hidden");
    elAuditResults.classList.add("hidden");
    elTransformResults.classList.remove("hidden");
    elExplainResults.classList.add("hidden");
    elBtnCopyPic.classList.add("hidden");
    elBtnDownloadSvg.classList.add("hidden");
    elBtnDownloadTsx.classList.add("hidden");
    elBtnDownloadHtml.classList.remove("hidden");
    elBtnCopyTransform.classList.remove("hidden");

    let parsedFiles = [];
    try {
      const raw = elTfFiles.value.trim();
      if (raw) {
        const candidate = JSON.parse(raw);
        if (Array.isArray(candidate)) parsedFiles = candidate;
      }
    } catch (err) {
      elTfCommands.textContent = `Manifest JSON parse error: ${err.message}`;
      return;
    }

    const payload = JSON.stringify({
      project_name: elTfName.value || "my-project",
      archetype: elTfArchetype.value || "auto",
      files: parsedFiles,
      readme: elTfReadme.value,
      theme,
      out_dir: "docs"
    });
    const res = callWasm("transform_project_json", payload);
    if (res.ok) {
      renderTransformView(JSON.parse(res.text));
    } else {
      elTfCommands.textContent = `Transform error: ${res.text}`;
    }
    return;
  }

  if (currentTab === "explain") {
    elPreviewTitle.textContent = `Interactive Architecture Walkthrough & Diff (${theme})`;
    elSvgPreview.classList.add("hidden");
    elAuditResults.classList.add("hidden");
    elTransformResults.classList.add("hidden");
    elExplainResults.classList.remove("hidden");
    elBtnCopyPic.classList.add("hidden");
    elBtnDownloadSvg.classList.add("hidden");
    elBtnDownloadTsx.classList.add("hidden");
    elBtnDownloadHtml.classList.remove("hidden");
    elBtnCopyTransform.classList.add("hidden");

    let parsedFiles = [];
    try {
      const raw = elExFiles.value.trim();
      if (raw) {
        const candidate = JSON.parse(raw);
        if (Array.isArray(candidate)) parsedFiles = candidate;
      }
    } catch (err) {
      elExStepCard.textContent = `Manifest JSON parse error: ${err.message}`;
      return;
    }

    const changedFiles = elExChanged.value
      .split(/[,\n]/)
      .map((s) => s.trim())
      .filter(Boolean);
    const payload = JSON.stringify({
      project_name: elExName.value || "my-project",
      files: parsedFiles,
      readme: elExReadme.value,
      changed_files: changedFiles,
      theme
    });
    const res = callWasm("explain_repo_json", payload);
    if (res.ok) {
      renderExplainView(JSON.parse(res.text));
    } else {
      elExStepCard.textContent = `Explain error: ${res.text}`;
    }
    return;
  }

  elSvgPreview.classList.remove("hidden");
  elAuditResults.classList.add("hidden");
  elTransformResults.classList.add("hidden");
  elExplainResults.classList.add("hidden");
  elBtnCopyPic.classList.remove("hidden");
  elBtnDownloadSvg.classList.remove("hidden");
  elBtnDownloadTsx.classList.toggle("hidden", currentTab !== "flow");
  elBtnDownloadHtml.classList.add("hidden");
  elBtnCopyTransform.classList.add("hidden");
  if (!wasmExports) return;

  if (currentTab === "hero") {
    elPreviewTitle.textContent = `Live Hero SVG (${theme} · ${mode})`;
    const payload = JSON.stringify({
      title: elHeroTitle.value,
      subtitle: elHeroSubtitle.value,
      eyebrow: elHeroEyebrow.value,
      metrics: elHeroMetrics.value.split(",").map((s) => s.trim()).filter(Boolean),
      theme,
      mode
    });
    const res = callWasm("render_hero_svg", payload);
    if (res.ok) {
      renderSvgInto(res.text);
    }
  } else if (currentTab === "flow") {
    elPreviewTitle.textContent = `Live Flow SVG (${theme} · ${mode})`;
    const payload = JSON.stringify({
      title: elFlowTitle.value,
      spec: elFlowSpec.value,
      theme,
      mode
    });
    const res = callWasm("render_flow_svg", payload);
    if (res.ok) {
      renderSvgInto(res.text);
    } else {
      elSvgPreview.textContent = `Flow parse error: ${res.text}`;
    }
  } else if (currentTab === "icons") {
    elPreviewTitle.textContent = `Live Icon Strip SVG (${theme} · ${mode})`;
    const payload = JSON.stringify({
      title: elIconsTitle.value,
      items: elIconsList.value,
      per_row: Number(elIconsPerRow.value) || 8,
      theme,
      mode
    });
    const res = callWasm("render_icons_svg", payload);
    if (res.ok) {
      renderSvgInto(res.text);
    } else {
      elSvgPreview.textContent = `Icon strip error: ${res.text}`;
    }
  } else if (currentTab === "bench") {
    elPreviewTitle.textContent = `Live Benchmark SVG (${theme} · ${mode})`;
    const payload = JSON.stringify({
      title: elBenchTitle.value,
      metric: elBenchMetric.value,
      rows: elBenchRows.value,
      footer: elBenchFooter.value,
      theme,
      mode
    });
    const res = callWasm("render_bench_card_svg", payload);
    if (res.ok) {
      renderSvgInto(res.text);
    } else {
      elSvgPreview.textContent = `Benchmark error: ${res.text}`;
    }
  }
}

function setTab(nextTab) {
  currentTab = nextTab;
  for (const btn of document.querySelectorAll(".tab")) {
    btn.classList.toggle("active", btn.getAttribute("data-tab") === nextTab);
  }
  for (const [k, el] of Object.entries(panels)) {
    el.classList.toggle("hidden", k !== nextTab);
  }
  runCurrent();
}

function setMode(nextMode) {
  currentMode = nextMode;
  document.documentElement.setAttribute("data-theme", nextMode);
  elBtnMode.textContent = nextMode === "dark" ? "Preview: Dark" : "Preview: Light";
  runCurrent();
}

function applyState(state) {
  if (state.theme) elTheme.value = state.theme;
  if (state.mode) setMode(state.mode);
  if (state.title !== undefined) elHeroTitle.value = state.title;
  if (state.eyebrow !== undefined) elHeroEyebrow.value = state.eyebrow;
  if (state.subtitle !== undefined) elHeroSubtitle.value = state.subtitle;
  if (state.metrics !== undefined) elHeroMetrics.value = state.metrics;
  if (state.flowTitle !== undefined) elFlowTitle.value = state.flowTitle;
  if (state.flowSpec !== undefined) elFlowSpec.value = state.flowSpec;
  if (state.iconsTitle !== undefined) elIconsTitle.value = state.iconsTitle;
  if (state.iconsList !== undefined) elIconsList.value = state.iconsList;
  if (state.iconsPerRow !== undefined) elIconsPerRow.value = state.iconsPerRow;
  if (state.benchTitle !== undefined) elBenchTitle.value = state.benchTitle;
  if (state.benchMetric !== undefined) elBenchMetric.value = state.benchMetric;
  if (state.benchRows !== undefined) elBenchRows.value = state.benchRows;
  if (state.benchFooter !== undefined) elBenchFooter.value = state.benchFooter;
  if (state.auditText !== undefined) elAuditInput.value = state.auditText;
  if (state.tfName !== undefined) elTfName.value = state.tfName;
  if (state.tfArchetype !== undefined) elTfArchetype.value = state.tfArchetype;
  if (state.tfFiles !== undefined) elTfFiles.value = state.tfFiles;
  if (state.tfReadme !== undefined) elTfReadme.value = state.tfReadme;
  if (state.exName !== undefined) elExName.value = state.exName;
  if (state.exChanged !== undefined) elExChanged.value = state.exChanged;
  if (state.exFiles !== undefined) elExFiles.value = state.exFiles;
  if (state.exReadme !== undefined) elExReadme.value = state.exReadme;
  if (state.tab) setTab(state.tab);
}

function collectState() {
  return {
    tab: currentTab,
    theme: elTheme.value,
    mode: currentMode,
    title: elHeroTitle.value,
    eyebrow: elHeroEyebrow.value,
    subtitle: elHeroSubtitle.value,
    metrics: elHeroMetrics.value,
    flowTitle: elFlowTitle.value,
    flowSpec: elFlowSpec.value,
    iconsTitle: elIconsTitle.value,
    iconsList: elIconsList.value,
    iconsPerRow: elIconsPerRow.value,
    benchTitle: elBenchTitle.value,
    benchMetric: elBenchMetric.value,
    benchRows: elBenchRows.value,
    benchFooter: elBenchFooter.value,
    auditText: elAuditInput.value,
    tfName: elTfName.value,
    tfArchetype: elTfArchetype.value,
    tfFiles: elTfFiles.value,
    tfReadme: elTfReadme.value,
    exName: elExName.value,
    exChanged: elExChanged.value,
    exFiles: elExFiles.value,
    exReadme: elExReadme.value
  };
}

for (const btn of document.querySelectorAll(".tab")) {
  btn.addEventListener("click", () => setTab(btn.getAttribute("data-tab")));
}

for (const chip of document.querySelectorAll(".chip")) {
  chip.addEventListener("click", () => {
    const key = chip.getAttribute("data-preset");
    if (PRESETS[key]) {
      applyState(PRESETS[key]);
    }
  });
}

elTheme.addEventListener("change", runCurrent);
elTfArchetype.addEventListener("change", runCurrent);
elBtnMode.addEventListener("click", () => {
  setMode(currentMode === "dark" ? "light" : "dark");
});

elExPrev.addEventListener("click", () => renderExplainStep(explainState.curStep - 1, null));
elExNext.addEventListener("click", () => renderExplainStep(explainState.curStep + 1, null));
elExAll.addEventListener("click", () => renderExplainStep(null, null));

document.addEventListener("keydown", (ev) => {
  if (currentTab !== "explain") return;
  const tag = (ev.target && ev.target.tagName || "").toLowerCase();
  if (tag === "input" || tag === "textarea" || tag === "select") return;
  if (ev.key === "ArrowRight") renderExplainStep(explainState.curStep + 1, null);
  else if (ev.key === "ArrowLeft") renderExplainStep(explainState.curStep - 1, null);
});

for (const el of [
  elHeroTitle,
  elHeroEyebrow,
  elHeroSubtitle,
  elHeroMetrics,
  elFlowTitle,
  elFlowSpec,
  elIconsTitle,
  elIconsPerRow,
  elIconsList,
  elBenchTitle,
  elBenchMetric,
  elBenchRows,
  elBenchFooter,
  elAuditInput,
  elTfName,
  elTfFiles,
  elTfReadme,
  elExName,
  elExChanged,
  elExFiles,
  elExReadme
]) {
  el.addEventListener("input", runCurrent);
}

elBtnDownloadSvg.addEventListener("click", () => {
  if (!lastSvg) return;
  const blob = new Blob([lastSvg], { type: "image/svg+xml" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `${currentTab}-${currentMode}.svg`;
  a.click();
  URL.revokeObjectURL(url);
});

elBtnDownloadTsx.addEventListener("click", () => {
  const payload = JSON.stringify({
    title: elFlowTitle.value,
    spec: elFlowSpec.value,
    theme: elTheme.value,
    mode: currentMode
  });
  const res = callWasm("render_flow_react", payload);
  if (!res.ok) return;
  const blob = new Blob([res.text], { type: "text/plain" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = "ArchitectureFlow.tsx";
  a.click();
  URL.revokeObjectURL(url);
});

elBtnDownloadHtml.addEventListener("click", () => {
  if (!lastWalkthroughHtml) return;
  const blob = new Blob([lastWalkthroughHtml], { type: "text/html" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = "walkthrough.html";
  a.click();
  URL.revokeObjectURL(url);
});

elBtnCopyPic.addEventListener("click", async () => {
  const stem =
    currentTab === "hero"
      ? "hero"
      : currentTab === "flow"
        ? "flow"
        : currentTab === "icons"
          ? "icons"
          : "bench-card";
  const alt =
    currentTab === "hero"
      ? elHeroTitle.value
      : currentTab === "flow"
        ? elFlowTitle.value
        : currentTab === "icons"
          ? elIconsTitle.value || "Tech Stack Icons"
          : elBenchTitle.value;
  const snippet = `<picture>\n  <source media="(prefers-color-scheme: dark)" srcset="docs/${stem}-dark.svg" />\n  <source media="(prefers-color-scheme: light)" srcset="docs/${stem}-light.svg" />\n  <img alt="${alt}" src="docs/${stem}-dark.svg" width="100%" />\n</picture>`;
  try {
    await navigator.clipboard.writeText(snippet);
    elBtnCopyPic.textContent = "Copied <picture>";
    setTimeout(() => {
      elBtnCopyPic.textContent = "Copy <picture> Markdown";
    }, 1800);
  } catch {
    elBtnCopyPic.textContent = "Clipboard blocked";
  }
});

elBtnCopyTransform.addEventListener("click", async () => {
  if (!elTfOutput.value) return;
  try {
    await navigator.clipboard.writeText(elTfOutput.value);
    elBtnCopyTransform.textContent = "Copied Blueprint";
    setTimeout(() => {
      elBtnCopyTransform.textContent = "Copy Blueprint Markdown";
    }, 1800);
  } catch {
    elBtnCopyTransform.textContent = "Clipboard blocked";
  }
});

elBtnShare.addEventListener("click", async () => {
  const encoded = encodeBase64Url(JSON.stringify(collectState()));
  const hash = `#preset=${encoded}`;
  window.history.replaceState(null, "", hash);
  try {
    await navigator.clipboard.writeText(window.location.href);
    elBtnShare.textContent = "Copied #preset= URL";
    setTimeout(() => {
      elBtnShare.textContent = "Copy #preset= URL";
    }, 1800);
  } catch {
    elBtnShare.textContent = "URL Updated";
  }
});

async function init() {
  elAuditInput.value = PRESETS["audit-slop"].auditText;
  elTfFiles.value = DEFAULT_TF_FILES;
  elTfReadme.value = DEFAULT_TF_README;
  elExFiles.value = DEFAULT_EX_FILES;
  elExChanged.value = DEFAULT_EX_CHANGED;
  elExReadme.value = PRESETS["explain-hono"].exReadme;

  try {
    const resp = await fetch("readme_visual_wasm.wasm");
    if (!resp.ok) {
      throw new Error(`HTTP ${resp.status} loading readme_visual_wasm.wasm`);
    }
    const bytes = await resp.arrayBuffer();
    const inst = await WebAssembly.instantiate(bytes, {});
    wasmExports = inst.instance.exports;
    const kb = Math.round(bytes.byteLength / 1024);
    elStatus.textContent = `Rust-WASM ready (${kb} KB · offline)`;

    if (window.location.hash.startsWith("#preset=")) {
      const raw = decodeBase64Url(window.location.hash.slice("#preset=".length));
      applyState(JSON.parse(raw));
    } else {
      applyState(PRESETS["hero-studio"]);
    }
  } catch (err) {
    elStatus.textContent = "WASM unavailable (build in CI)";
    elSvgPreview.textContent = String(err);
  }
}

init();
