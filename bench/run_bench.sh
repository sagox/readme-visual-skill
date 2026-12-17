#!/usr/bin/env sh
set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${ROOT}/target/release/readme-visual-skill"

if [ ! -x "$BIN" ]; then
  cargo build --manifest-path "${ROOT}/Cargo.toml" --release --bin readme-visual-skill >/dev/null
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

python3 - "$TMP_DIR" <<'PY'
import os, sys

out_dir = sys.argv[1]
lines = [
    "EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md)\n",
    "# demo-project\n\n",
    "**500 KB single-binary CLI — runs in <2 ms offline.**\n\n",
    "<picture>\n",
    "  <source media=\"(prefers-color-scheme: dark)\" srcset=\"docs/hero-dark.svg\" />\n",
    "  <source media=\"(prefers-color-scheme: light)\" srcset=\"docs/hero-light.svg\" />\n",
    "  <img alt=\"demo\" src=\"docs/hero-dark.svg\" width=\"100%\" />\n",
    "</picture>\n\n",
    "```bash\nnpx skills add sagox/demo-project\n```\n\n",
]
for i in range(400):
    lines.append(f"- Feature {i}: deterministic offline check across local paths [doc_{i}](docs/hero-dark.svg).\n")
lines.append("\n## Limitations & Non-Goals\n\n- Offline only. See [LICENSE](LICENSE).\n")

with open(os.path.join(out_dir, "README.md"), "w") as f:
    f.writelines(lines)
os.makedirs(os.path.join(out_dir, "docs"), exist_ok=True)
open(os.path.join(out_dir, "docs", "hero-dark.svg"), "w").write("<svg/>")
open(os.path.join(out_dir, "docs", "hero-light.svg"), "w").write("<svg/>")
open(os.path.join(out_dir, "LICENSE"), "w").write("MIT")
open(os.path.join(out_dir, "README.zh-CN.md"), "w").write("# cn")
open(os.path.join(out_dir, "README.ja.md"), "w").write("# ja")
PY

python3 - "$BIN" "$TMP_DIR" <<'PY'
import os, statistics, subprocess, sys, time

bin_path, tmp_dir = sys.argv[1], sys.argv[2]
readme_path = os.path.join(tmp_dir, "README.md")
bin_kb = os.path.getsize(bin_path) / 1024.0
print(f"Binary size: {os.path.getsize(bin_path)} bytes ({bin_kb:.1f} KB)")

def bench_cmd(cmd, runs=15):
    times = []
    for _ in range(runs):
        t0 = time.perf_counter()
        subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
        times.append((time.perf_counter() - t0) * 1000.0)
    return statistics.median(times)

# 1. Audit 400+ line README with local link verification
rust_audit_ms = bench_cmd([bin_path, "audit", tmp_dir, "--format", "json"])
py_audit_script = (
    "import json, re, os, sys; "
    "txt=open(sys.argv[1]).read(); lines=txt.splitlines(); "
    "links=re.findall(r'\\]\\(([^)]+)\\)', txt); "
    "root=os.path.dirname(sys.argv[1]); "
    "missing=[l for l in links if not l.startswith('http') and not os.path.exists(os.path.join(root,l))]; "
    "print(json.dumps({'lines':len(lines),'missing':len(missing)}))"
)
py_audit_ms = bench_cmd(["python3", "-c", py_audit_script, readme_path])

# 2. Hero SVG generation (dark + light pair)
rust_hero_ms = bench_cmd([
    bin_path, "hero",
    "--title", "demo-project",
    "--subtitle", "Zero-dependency local CLI",
    "--metrics", "500 KB,MIT,MCP",
    "--theme", "swiss",
    "--mode", "both",
    "--out", os.path.join(tmp_dir, "hero_out"),
])
py_hero_script = (
    "import html, os, sys; d=sys.argv[1]; "
    "svg=lambda m: f'<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1200 400\"><text>{html.escape(\"demo-project\")}</text></svg>'; "
    "open(os.path.join(d,'py-dark.svg'),'w').write(svg('dark')); "
    "open(os.path.join(d,'py-light.svg'),'w').write(svg('light'))"
)
py_hero_ms = bench_cmd(["python3", "-c", py_hero_script, tmp_dir])

# 3. Flow SVG generation (multi-lane DAG)
rust_flow_ms = bench_cmd([
    bin_path, "flow",
    "--spec", "Input -> Parser -> Graph, Layout -> SVG, JSON",
    "--theme", "obsidian",
    "--out", os.path.join(tmp_dir, "flow.svg"),
])
py_flow_ms = bench_cmd([
    "python3", "-c",
    "import sys; open(sys.argv[1],'w').write('<svg xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"100\" height=\"50\"/></svg>')",
    os.path.join(tmp_dir, "py-flow.svg"),
])

# 4. Bench card SVG generation
rust_bench_ms = bench_cmd([
    bin_path, "bench-card",
    "--title", "Latency",
    "--metric", "Latency (ms)",
    "--rows", "Rust:2.1:ms,Python:24.5:ms",
    "--out", os.path.join(tmp_dir, "bench.svg"),
])

for name, r_ms, p_ms in [
    ("audit (414-line README + link check)", rust_audit_ms, py_audit_ms),
    ("hero (1200x400 dark+light SVG pair)", rust_hero_ms, py_hero_ms),
    ("flow (multi-lane DAG SVG)", rust_flow_ms, py_flow_ms),
]:
    speedup = p_ms / r_ms
    rate = 1000.0 / r_ms
    print(f"{name:38s} | Rust CLI: {r_ms:6.2f} ms ({rate:6.0f} ops/s) | Python3 baseline: {p_ms:6.2f} ms | speedup: {speedup:.2f}x")

print(f"{'bench-card (SVG bar card)':38s} | Rust CLI: {rust_bench_ms:6.2f} ms ({1000.0/rust_bench_ms:6.0f} ops/s)")
PY
