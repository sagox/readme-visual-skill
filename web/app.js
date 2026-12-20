const PRESETS = {
  "hero-studio": {
    tab: "hero",
    theme: "swiss",
    mode: "dark",
    title: "readme-visual-skill",
    eyebrow: "ZERO-DEPENDENCY VISUAL KIT",
    subtitle: "Audit READMEs (0-100) and generate adaptive dark/light SVGs in ~3 ms offline.",
    metrics: "603 KB Rust binary, 4 themes x dark/light, 10-check auditor, MCP + WASM"
  },
  "flow-agent": {
    tab: "flow",
    theme: "obsidian",
    mode: "dark",
    flowTitle: "Agent Skill & Visual Pipeline",
    flowSpec: "README.md -[audit]-> Rust Core\nCargo / package.json -[inspect]-> Rust Core\nRust Core -[render]-> Hero SVG, Flow SVG, Bench Card\nRust Core -[serve]-> CLI Binary, MCP Stdio, WASM Studio"
  },
  "bench-rust": {
    tab: "bench",
    theme: "terminal",
    mode: "dark",
    benchTitle: "Cold-Start CLI Latency",
    benchMetric: "Latency (ms)",
    benchRows: "readme-visual-skill hero:2.65:ms\nreadme-visual-skill audit:3.12:ms\nPython3 SVG baseline:36.22:ms\nPython3 audit baseline:39.24:ms",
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
      "**603 KB single-binary, zero-dependency README visual auditor & dark/light SVG generator — ~3 ms offline.**",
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
  }
};

let wasmExports = null;
let currentTab = "hero";
let currentMode = "dark";
let lastSvg = "";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

const elStatus = document.getElementById("wasm-status");
const elTheme = document.getElementById("select-theme");
const elBtnMode = document.getElementById("btn-mode");
const elBtnShare = document.getElementById("btn-share");
const elBtnCopyPic = document.getElementById("btn-copy-picture");
const elBtnDownloadSvg = document.getElementById("btn-download-svg");

const elPreviewTitle = document.getElementById("preview-title");
const elSvgPreview = document.getElementById("svg-preview");
const elAuditResults = document.getElementById("audit-results");
const elAuditSummary = document.getElementById("audit-summary");
const elAuditFindings = document.getElementById("audit-findings");

const panels = {
  hero: document.getElementById("panel-hero"),
  flow: document.getElementById("panel-flow"),
  bench: document.getElementById("panel-bench"),
  audit: document.getElementById("panel-audit")
};

const elHeroTitle = document.getElementById("hero-title");
const elHeroEyebrow = document.getElementById("hero-eyebrow");
const elHeroSubtitle = document.getElementById("hero-subtitle");
const elHeroMetrics = document.getElementById("hero-metrics");

const elFlowTitle = document.getElementById("flow-title");
const elFlowSpec = document.getElementById("flow-spec");

const elBenchTitle = document.getElementById("bench-title");
const elBenchMetric = document.getElementById("bench-metric");
const elBenchRows = document.getElementById("bench-rows");
const elBenchFooter = document.getElementById("bench-footer");

const elAuditInput = document.getElementById("audit-input");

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

function runCurrent() {
  if (!wasmExports) return;
  const theme = elTheme.value;
  const mode = currentMode;

  if (currentTab === "audit") {
    elPreviewTitle.textContent = "Audit Report (10 Checks)";
    elSvgPreview.classList.add("hidden");
    elAuditResults.classList.remove("hidden");
    elBtnCopyPic.classList.add("hidden");
    elBtnDownloadSvg.classList.add("hidden");

    const res = callWasm("audit_readme_json", elAuditInput.value);
    if (res.ok) {
      renderAuditView(JSON.parse(res.text));
    }
    return;
  }

  elSvgPreview.classList.remove("hidden");
  elAuditResults.classList.add("hidden");
  elBtnCopyPic.classList.remove("hidden");
  elBtnDownloadSvg.classList.remove("hidden");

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
  if (state.benchTitle !== undefined) elBenchTitle.value = state.benchTitle;
  if (state.benchMetric !== undefined) elBenchMetric.value = state.benchMetric;
  if (state.benchRows !== undefined) elBenchRows.value = state.benchRows;
  if (state.benchFooter !== undefined) elBenchFooter.value = state.benchFooter;
  if (state.auditText !== undefined) elAuditInput.value = state.auditText;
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
    benchTitle: elBenchTitle.value,
    benchMetric: elBenchMetric.value,
    benchRows: elBenchRows.value,
    benchFooter: elBenchFooter.value,
    auditText: elAuditInput.value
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
elBtnMode.addEventListener("click", () => {
  setMode(currentMode === "dark" ? "light" : "dark");
});

for (const el of [
  elHeroTitle,
  elHeroEyebrow,
  elHeroSubtitle,
  elHeroMetrics,
  elFlowTitle,
  elFlowSpec,
  elBenchTitle,
  elBenchMetric,
  elBenchRows,
  elBenchFooter,
  elAuditInput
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

elBtnCopyPic.addEventListener("click", async () => {
  const stem = currentTab === "hero" ? "hero" : currentTab === "flow" ? "flow" : "bench-card";
  const alt = currentTab === "hero" ? elHeroTitle.value : currentTab === "flow" ? elFlowTitle.value : elBenchTitle.value;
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
  try {
    const resp = await fetch("readme_visual_wasm.wasm");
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
    elStatus.textContent = "WASM load failed";
    elSvgPreview.textContent = String(err);
  }
}

init();
