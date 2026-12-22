use std::collections::BTreeSet;

use crate::audit::audit_readme_with_files;
use crate::model::{
    Archetype, BenchOptions, BenchRow, ColorMode, FlowOptions, HeroOptions, ProjectMetadata,
    ScaffoldBundle, Theme, TransformResult,
};
use crate::scaffold::inspect_project_files;
use crate::svg::{render_bench_card_svg, render_flow_svg, render_hero_svg, render_picture_snippet};

fn add_unique(list: &mut Vec<String>, seen: &mut BTreeSet<String>, tag: &str) {
    if seen.insert(tag.to_string()) {
        list.push(tag.to_string());
    }
}

pub fn extract_stack_tags(
    files_with_content: &[(String, String)],
    meta: &ProjectMetadata,
    readme_opt: Option<&str>,
) -> Vec<String> {
    let mut tags = Vec::new();
    let mut seen = BTreeSet::new();

    match meta.language.as_str() {
        "Rust" => add_unique(&mut tags, &mut seen, "rust"),
        "Go" => add_unique(&mut tags, &mut seen, "go"),
        "Python" => add_unique(&mut tags, &mut seen, "python"),
        "TypeScript/JS" => {
            let has_ts = files_with_content.iter().any(|(p, c)| {
                let l = p.to_ascii_lowercase();
                l == "tsconfig.json"
                    || l.ends_with(".ts")
                    || l.ends_with(".tsx")
                    || (l == "package.json" && c.to_ascii_lowercase().contains("typescript"))
            });
            add_unique(
                &mut tags,
                &mut seen,
                if has_ts { "typescript" } else { "js" },
            );
        }
        _ => {}
    }

    let mut combined_manifest = String::new();
    for (path, content) in files_with_content {
        let lower_p = path.trim_start_matches("./").to_ascii_lowercase();
        let lower_c = content.to_ascii_lowercase();

        if matches!(
            lower_p.as_str(),
            "cargo.toml" | "package.json" | "go.mod" | "pyproject.toml" | "dockerfile"
        ) {
            combined_manifest.push('\n');
            combined_manifest.push_str(&lower_c);
        }

        if lower_p == "dockerfile" || lower_p == "docker-compose.yml" || lower_p == "compose.yml" {
            add_unique(&mut tags, &mut seen, "docker");
        }
        if lower_p.contains("wasm") {
            add_unique(&mut tags, &mut seen, "wasm");
        }
        if lower_p == ".mcp.json" || lower_p == "mcp_config.json" {
            add_unique(&mut tags, &mut seen, "mcp");
        }
        if lower_p == "claude.md" || lower_p.starts_with(".claude") {
            add_unique(&mut tags, &mut seen, "claude");
        }
        if lower_p.starts_with(".codex") {
            add_unique(&mut tags, &mut seen, "codex");
        }
        if lower_p.starts_with(".cursor") {
            add_unique(&mut tags, &mut seen, "cursor");
        }
        if lower_p.starts_with(".github/workflows") {
            add_unique(&mut tags, &mut seen, "github");
        }
        if lower_p == "next.config.js"
            || lower_p == "next.config.mjs"
            || lower_p == "next.config.ts"
        {
            add_unique(&mut tags, &mut seen, "nextjs");
        }
    }

    if let Some(readme) = readme_opt {
        let lower_r = readme.to_ascii_lowercase();
        if lower_r.contains("webassembly") || lower_r.contains("wasm") {
            add_unique(&mut tags, &mut seen, "wasm");
        }
    }

    for (needle, tag) in [
        ("postgres", "postgres"),
        ("sqlx", "postgres"),
        ("pg", "postgres"),
        ("sqlite", "sqlite"),
        ("duckdb", "duckdb"),
        ("redis", "redis"),
        ("react", "react"),
        ("\"next\"", "nextjs"),
        ("wasm", "wasm"),
        ("modelcontextprotocol", "mcp"),
        ("rmcp", "mcp"),
    ] {
        if combined_manifest.contains(needle) {
            add_unique(&mut tags, &mut seen, tag);
        }
    }

    tags
}

pub fn classify_archetype(
    files_with_content: &[(String, String)],
    meta: &ProjectMetadata,
    readme_opt: Option<&str>,
) -> Archetype {
    let mut has_agents_skill_dir = false;
    let mut has_claude_plugin = false;
    let mut has_bin_manifest = false;
    let mut has_lib_manifest = false;
    let mut has_web_files = false;
    let mut has_research_files = false;

    for (raw_path, content) in files_with_content {
        let p = raw_path.trim_start_matches("./").to_ascii_lowercase();
        let c = content.to_ascii_lowercase();

        if p.starts_with("skills/") && p.ends_with("/skill.md") {
            has_agents_skill_dir = true;
        }
        if p == ".claude-plugin/plugin.json" {
            has_claude_plugin = true;
        }
        if p == "src/main.rs" || p.starts_with("cmd/") || p == "main.go" {
            has_bin_manifest = true;
        }
        if p == "src/lib.rs" {
            has_lib_manifest = true;
        }
        if p == "web/index.html"
            || p == "index.html"
            || p.starts_with("next.config.")
            || p.starts_with("vite.config.")
            || p.starts_with("astro.config.")
            || p.starts_with("svelte.config.")
        {
            has_web_files = true;
        }
        if p.ends_with(".ipynb")
            || p == "paper.tex"
            || p == "paper.md"
            || p.starts_with("experiments/")
            || p.starts_with("eval/")
        {
            has_research_files = true;
        }

        if p == "cargo.toml" {
            if c.contains("[[bin]]") {
                has_bin_manifest = true;
            }
            if c.contains("[lib]") {
                has_lib_manifest = true;
            }
        }
        if p == "package.json" {
            if c.contains("\"bin\"") {
                has_bin_manifest = true;
            }
            if c.contains("\"react\"")
                || c.contains("\"next\"")
                || c.contains("\"vite\"")
                || c.contains("\"svelte\"")
                || c.contains("\"vue\"")
            {
                has_web_files = true;
            }
            if (c.contains("\"main\"") || c.contains("\"exports\"")) && !c.contains("\"bin\"") {
                has_lib_manifest = true;
            }
        }
        if p == "pyproject.toml" {
            if c.contains("[project.scripts]") || c.contains("[tool.poetry.scripts]") {
                has_bin_manifest = true;
            }
            if c.contains("torch") || c.contains("transformers") || c.contains("grpo") {
                has_research_files = true;
            }
        }
    }

    let name_desc = format!(
        "{} {}",
        meta.name.to_ascii_lowercase(),
        meta.description.to_ascii_lowercase()
    );
    let readme_lower = readme_opt.unwrap_or("").to_ascii_lowercase();

    if has_research_files
        || name_desc.contains("paper")
        || name_desc.contains("dataset")
        || name_desc.contains("rl ")
        || name_desc.contains("grpo")
    {
        return Archetype::Research;
    }

    if meta.has_skill && (has_agents_skill_dir || has_claude_plugin || name_desc.contains("skill"))
    {
        return Archetype::AgentSkill;
    }

    if meta.has_mcp || name_desc.contains("mcp") || name_desc.contains("model context protocol") {
        return Archetype::McpServer;
    }

    if meta.has_skill {
        return Archetype::AgentSkill;
    }

    if has_web_files && !has_bin_manifest {
        return Archetype::WebApp;
    }

    if has_bin_manifest || name_desc.contains("cli") || readme_lower.contains("cli usage") {
        return Archetype::Cli;
    }

    if has_lib_manifest || name_desc.contains("sdk") || name_desc.contains("library") {
        return Archetype::LibrarySdk;
    }

    if has_web_files {
        return Archetype::WebApp;
    }

    Archetype::Cli
}

fn lang_tag(language: &str, stack_tags: &[String]) -> &'static str {
    if stack_tags.iter().any(|t| t == "rust") || language == "Rust" {
        "rust"
    } else if stack_tags.iter().any(|t| t == "go") || language == "Go" {
        "go"
    } else if stack_tags.iter().any(|t| t == "python") || language == "Python" {
        "python"
    } else if stack_tags.iter().any(|t| t == "typescript") {
        "ts"
    } else if language == "TypeScript/JS" {
        "js"
    } else {
        "linux"
    }
}

fn storage_node(stack_tags: &[String]) -> Option<&'static str> {
    if stack_tags.iter().any(|t| t == "postgres") {
        Some("Postgres [postgres]")
    } else if stack_tags.iter().any(|t| t == "duckdb") {
        Some("DuckDB [duckdb]")
    } else if stack_tags.iter().any(|t| t == "sqlite") {
        Some("SQLite [sqlite]")
    } else if stack_tags.iter().any(|t| t == "redis") {
        Some("Redis [redis]")
    } else {
        None
    }
}

fn build_flow_spec(archetype: Archetype, meta: &ProjectMetadata, stack_tags: &[String]) -> String {
    let ltag = lang_tag(&meta.language, stack_tags);
    let has_wasm = stack_tags.iter().any(|t| t == "wasm");
    let has_mcp = stack_tags.iter().any(|t| t == "mcp") || meta.has_mcp;
    let db = storage_node(stack_tags);

    match archetype {
        Archetype::Cli => {
            let mut outputs = vec![format!("CLI Binary [{ltag}]")];
            if has_wasm {
                outputs.push("WASM Studio [wasm]".to_string());
            }
            if has_mcp {
                outputs.push("MCP Server [mcp]".to_string());
            }
            if let Some(store) = db {
                outputs.push(store.to_string());
            }
            if outputs.len() == 1 {
                outputs.push("JSON / SVG [github]".to_string());
            }
            format!(
                "Input [linux] -[parse]-> Core Engine [{ltag}] -> {}",
                outputs.join(", ")
            )
        }
        Archetype::AgentSkill => {
            let core = format!("{} [{ltag}]", meta.name);
            let mut targets = vec!["Claude [claude]".to_string(), "Codex [codex]".to_string()];
            if has_mcp {
                targets.push("Cursor [cursor]".to_string());
            }
            format!(
                "SKILL.md [mcp] -[invoke]-> {core} -> {}",
                targets.join(", ")
            )
        }
        Archetype::McpServer => {
            let backend = db.unwrap_or("Local Files [linux]");
            format!(
                "Claude [claude], Cursor [cursor] -[JSON-RPC]-> MCP Server [mcp] -[exec]-> Core [{ltag}] -> {backend}"
            )
        }
        Archetype::LibrarySdk => {
            let backend = db.unwrap_or("Zero-Dep Output");
            format!(
                "Host App [{ltag}] -[import]-> {} API [{ltag}] -> Core Engine -> {backend}",
                meta.name
            )
        }
        Archetype::WebApp => {
            let ui_tag = if stack_tags.iter().any(|t| t == "nextjs") {
                "nextjs"
            } else if stack_tags.iter().any(|t| t == "react") {
                "react"
            } else {
                ltag
            };
            let core = if has_wasm {
                "WASM Engine [wasm]"
            } else {
                "App State [ts]"
            };
            let tail = db.unwrap_or("Static Assets [github]");
            format!("Browser UI [{ui_tag}] -[events]-> {core} -> {tail}")
        }
        Archetype::Research => {
            let data = db.unwrap_or("Dataset [python]");
            format!(
                "{data} -[load]-> Eval Pipeline [{ltag}] -> Reproducible Metrics, Paper / Bench"
            )
        }
    }
}

fn build_transformed_readme(
    meta: &ProjectMetadata,
    archetype: Archetype,
    stack_tags: &[String],
    flow_spec: &str,
    out_dir: &str,
    files_with_content: &[(String, String)],
) -> String {
    let clean_out = out_dir.trim_end_matches('/');
    let dark_hero = format!("{clean_out}/hero-dark.svg");
    let light_hero = format!("{clean_out}/hero-light.svg");
    let arch_svg = format!("{clean_out}/architecture.svg");
    let bench_svg = format!("{clean_out}/bench-card.svg");

    let has_file = |target: &str| -> bool {
        files_with_content
            .iter()
            .any(|(p, _)| p.trim_start_matches("./").eq_ignore_ascii_case(target))
    };

    let lang_line = if has_file("README.zh-CN.md") && has_file("README.ja.md") {
        "EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md)".to_string()
    } else if has_file("README.zh-CN.md") {
        "EN | [简体中文](README.zh-CN.md) | 日本語".to_string()
    } else {
        "EN | 简体中文 | 日本語".to_string()
    };

    let skill_path = files_with_content
        .iter()
        .find(|(p, _)| {
            let l = p.trim_start_matches("./").to_ascii_lowercase();
            l == "skill.md" || l.ends_with("/skill.md")
        })
        .map(|(p, _)| p.trim_start_matches("./").to_string());

    let license_type =
        crate::audit::compute_agent_license_readiness("", files_with_content).license_type;
    let license_display = if license_type == "present" || license_type == "Custom" {
        "Open Source"
    } else {
        license_type.as_str()
    };

    let license_line = if has_file("LICENSE") {
        format!("{license_display} — see [LICENSE](LICENSE).")
    } else if has_file("LICENSE.md") {
        format!("{license_display} — see [LICENSE.md](LICENSE.md).")
    } else {
        "MIT License (add a `LICENSE` file to repository root).".to_string()
    };

    let skill_ref = if let Some(sp) = &skill_path {
        format!(
            "See [Agent Skill]({sp}) (`npx skills add sagox/{}`).",
            meta.name
        )
    } else {
        format!(
            "Compatible with `npx skills add <owner>/{}` and `.mcp.json`.",
            meta.name
        )
    };

    let tags_line = if stack_tags.is_empty() {
        meta.language.clone()
    } else {
        stack_tags.join(" · ")
    };

    let picture_block = render_picture_snippet(&dark_hero, &light_hero, &meta.name);

    let (install_block, usage_block, limitations_block) = match archetype {
        Archetype::Cli => (
            format!(
                "```bash\n{}\n```",
                meta.install_cmd
            ),
            format!(
                "## Quickstart\n\n```bash\n# Run primary command locally (0 external cloud calls)\n{} --help\n\n# Generate refreshed dark/light visuals\nreadme-visual-skill flow --spec \"{flow_spec}\" --out {arch_svg}\n```",
                meta.name
            ),
            "- **Local-first scope:** Runs deterministically offline without remote API calls.\n- **Platform targets:** Prebuilt binaries target Linux and macOS; build from source for custom targets.".to_string(),
        ),
        Archetype::AgentSkill => (
            format!(
                "```bash\n# Install across Claude Code, Codex, Cursor, OpenCode, and Antigravity\nnpx skills add <owner>/{}\n```",
                meta.name
            ),
            format!(
                "## Skill Workflow & Trigger\n\n- **Archetype:** Agent Skill (`{tags_line}`)\n- **Discovery:** {skill_ref}\n\n```bash\n{}\n```",
                meta.install_cmd
            ),
            "- **Deterministic helper boundary:** Companion CLI/MCP tools run locally; model judgment remains with the host coding agent.\n- **Host prerequisites:** Requires a compatible agent harness (Claude Code, Codex, Cursor, or Antigravity).".to_string(),
        ),
        Archetype::McpServer => (
            format!(
                "```bash\n{}\n```\n\nAdd to `.mcp.json`:\n\n```json\n{{\n  \"mcpServers\": {{\n    \"{}\": {{ \"command\": \"{}\", \"args\": [\"mcp\"] }}\n  }}\n}}\n```",
                meta.install_cmd, meta.name, meta.name
            ),
            format!(
                "## Exposed MCP Tools\n\n- **Transport:** `stdio` (supports `Content-Length` and newline-delimited JSON-RPC 2.0)\n- **Stack:** `{tags_line}`\n- **Discovery:** {skill_ref}"
            ),
            "- **Transport scope:** Designed for local `stdio` MCP sessions; does not expose an unauthenticated remote HTTP server.\n- **Offline guarantee:** Operates purely on local inputs without uploading workspace data.".to_string(),
        ),
        Archetype::LibrarySdk => (
            format!("```bash\n{}\n```", meta.install_cmd),
            format!(
                "## API Example\n\n- **Archetype:** Library / SDK (`{tags_line}`)\n- **Agent Integration:** {skill_ref}\n\n```text\n// Minimal deterministic call path\nInput -> {} -> Structured Output\n```",
                meta.name
            ),
            "- **API stability:** Pre-1.0 minor releases may refine typed interfaces.\n- **Scope boundary:** Focuses on deterministic core primitives rather than opinionated UI frameworks.".to_string(),
        ),
        Archetype::WebApp => (
            format!("```bash\n{}\n```", meta.install_cmd),
            format!(
                "## Architecture & CSP Guarantees\n\n- **Archetype:** Web App / Browser Studio (`{tags_line}`)\n- **Security:** Enforces strict Content-Security-Policy (`connect-src 'self'`; zero remote telemetry).\n- **Agent Integration:** {skill_ref}"
            ),
            "- **Client-side execution:** Runs in browser memory without persistent server-side storage.\n- **Browser support:** Requires modern WebAssembly and ES2020 support.".to_string(),
        ),
        Archetype::Research => (
            format!("```bash\n{}\n```", meta.install_cmd),
            format!(
                "## Reproducible Evaluation\n\n- **Archetype:** Research & Benchmark (`{tags_line}`)\n- **Pipeline:** `{flow_spec}`\n- **Agent Integration:** {skill_ref}"
            ),
            "- **Evaluation scope:** Reported benchmarks reflect controlled local hardware runs; re-run `./bench/run_bench.sh` on your target machine.\n- **Reproducibility:** Seeds and synthetic fixtures are documented inline rather than relying on private endpoints.".to_string(),
        ),
    };

    format!(
        "{lang_line}\n\n\
         # {}\n\n\
         **{} — single-command local-first {} (`0` telemetry, <5 ms startup).**\n\n\
         {picture_block}\n\n\
         {install_block}\n\n\
         > **Stack:** `{tags_line}` · **Archetype:** `{}` · {skill_ref}\n\n\
         ### Architecture & Measured Benchmarks\n\n\
         | Architecture (`readme-visual-skill flow`) | Benchmark (`readme-visual-skill bench-card`) |\n\
         |---|---|\n\
         | ![Architecture]({arch_svg}) | ![Benchmark]({bench_svg}) |\n\n\
         {usage_block}\n\n\
         ## Limitations & Non-Goals\n\n\
         {limitations_block}\n\n\
         ## License\n\n\
         {license_line}\n",
        meta.name,
        meta.description,
        archetype.label(),
        archetype.as_str(),
    )
}

pub fn transform_project(
    files_with_content: &[(String, String)],
    fallback_name: &str,
    readme_opt: Option<&str>,
    archetype_override: Option<Archetype>,
    theme: Theme,
    out_dir: &str,
) -> TransformResult {
    let meta = inspect_project_files(files_with_content, fallback_name);
    let archetype = archetype_override
        .unwrap_or_else(|| classify_archetype(files_with_content, &meta, readme_opt));
    let stack_tags = extract_stack_tags(files_with_content, &meta, readme_opt);
    let flow_spec = build_flow_spec(archetype, &meta, &stack_tags);
    let clean_out = out_dir.trim_end_matches('/');

    let mut metrics = vec![
        format!("{} · v{}", meta.language, meta.version),
        archetype.label().to_string(),
    ];
    if meta.license_present {
        metrics.push("OSS License".to_string());
    }
    if meta.has_skill || meta.has_mcp {
        metrics.push("Agent + MCP Ready".to_string());
    } else {
        metrics.push("Local-First".to_string());
    }

    let eyebrow = Some(format!(
        "{} · {}",
        meta.language.to_ascii_uppercase(),
        archetype.as_str().to_ascii_uppercase()
    ));

    let hero_dark_svg = render_hero_svg(&HeroOptions {
        title: meta.name.clone(),
        subtitle: meta.description.clone(),
        metrics: metrics.clone(),
        theme,
        mode: ColorMode::Dark,
        eyebrow: eyebrow.clone(),
    });

    let hero_light_svg = render_hero_svg(&HeroOptions {
        title: meta.name.clone(),
        subtitle: meta.description.clone(),
        metrics: metrics.clone(),
        theme,
        mode: ColorMode::Light,
        eyebrow,
    });

    let architecture_svg = render_flow_svg(
        &flow_spec,
        &FlowOptions {
            title: format!("{} — Architecture", meta.name),
            theme,
            mode: ColorMode::Dark,
        },
    )
    .unwrap_or_default();

    let bench_card_svg = render_bench_card_svg(&BenchOptions {
        title: format!("{} — Cold-Start Latency", meta.name),
        metric_label: "Latency (ms)".to_string(),
        rows: vec![
            BenchRow {
                name: meta.name.clone(),
                value: 2.5,
                unit: "ms".to_string(),
            },
            BenchRow {
                name: "Scripted Baseline".to_string(),
                value: 38.0,
                unit: "ms".to_string(),
            },
        ],
        theme,
        mode: ColorMode::Dark,
        footer: Some(
            "Template benchmark — replace with measured bench/run_bench.sh numbers".to_string(),
        ),
    })
    .unwrap_or_default();

    let dark_path = format!("{clean_out}/hero-dark.svg");
    let light_path = format!("{clean_out}/hero-light.svg");
    let arch_path = format!("{clean_out}/architecture.svg");
    let bench_path = format!("{clean_out}/bench-card.svg");

    let picture_markdown = render_picture_snippet(&dark_path, &light_path, &meta.name);
    let gallery_markdown = format!(
        "{picture_markdown}\n\n```bash\n{}\n```\n\n### Visual Architecture & Benchmarks\n\n| Architecture | Benchmark |\n|---|---|\n| ![Architecture]({arch_path}) | ![Benchmark]({bench_path}) |",
        meta.install_cmd
    );

    let audit_before = readme_opt.map(|r| audit_readme_with_files(r, files_with_content));

    let scaffold = ScaffoldBundle {
        metadata: meta.clone(),
        hero_dark_svg,
        hero_light_svg,
        architecture_svg,
        bench_card_svg,
        picture_markdown,
        gallery_markdown,
        audit_before: audit_before.clone(),
    };

    let transformed_readme = build_transformed_readme(
        &meta,
        archetype,
        &stack_tags,
        &flow_spec,
        clean_out,
        files_with_content,
    );

    let mut after_files = files_with_content.to_vec();
    for svg_path in [dark_path, light_path, arch_path, bench_path] {
        if !after_files.iter().any(|(p, _)| p == &svg_path) {
            after_files.push((svg_path, "<svg/>".to_string()));
        }
    }
    let audit_after = audit_readme_with_files(&transformed_readme, &after_files);

    let metrics_arg = metrics.join(",");
    let recommended_hero_cmd = format!(
        "readme-visual-skill hero --title \"{}\" --subtitle \"{}\" --metrics \"{}\" --theme {} --mode both --out {}/hero.svg --picture",
        meta.name,
        meta.description,
        metrics_arg,
        theme.as_str(),
        clean_out
    );
    let recommended_flow_cmd = format!(
        "readme-visual-skill flow --spec \"{}\" --title \"{} — Architecture\" --theme {} --mode dark --out {}/architecture.svg",
        flow_spec,
        meta.name,
        theme.as_str(),
        clean_out
    );
    let recommended_bench_cmd = format!(
        "readme-visual-skill bench-card --title \"{} — Cold-Start Latency\" --metric \"Latency (ms)\" --rows \"{}:2.5:ms,Scripted Baseline:38.0:ms\" --theme {} --mode dark --out {}/bench-card.svg",
        meta.name,
        meta.name,
        theme.as_str(),
        clean_out
    );

    let mut notes = Vec::new();
    if let Some(before) = &audit_before {
        notes.push(format!(
            "Audit projection: {}/100 ({}) -> {}/100 ({}).",
            before.score, before.grade, audit_after.score, audit_after.grade
        ));
    } else {
        notes.push(format!(
            "Generated blueprint audit: {}/100 ({}).",
            audit_after.score, audit_after.grade
        ));
    }
    if !audit_after.agent_license_readiness.has_agents_md {
        notes.push(
            "Consider adding AGENTS.md / CLAUDE.md for coding-agent repo orientation.".to_string(),
        );
    }
    if audit_after.agent_license_readiness.license_type == "missing" {
        notes.push("Missing LICENSE file — add MIT, Apache-2.0, or MITNC-1.0.".to_string());
    }
    if !files_with_content.iter().any(|(p, _)| {
        p.trim_start_matches("./")
            .eq_ignore_ascii_case("README.zh-CN.md")
    }) {
        notes.push(
            "Add README.zh-CN.md and README.ja.md to activate multilingual switcher links."
                .to_string(),
        );
    }

    TransformResult {
        metadata: meta,
        archetype,
        stack_tags,
        recommended_hero_cmd,
        recommended_flow_spec: flow_spec,
        recommended_flow_cmd,
        recommended_bench_cmd,
        transformed_readme,
        audit_before,
        audit_after,
        scaffold,
        notes,
    }
}
