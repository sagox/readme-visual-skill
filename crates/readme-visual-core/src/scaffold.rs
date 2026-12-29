use std::collections::BTreeSet;

use crate::audit::audit_readme;
use crate::json::parse_json;
use crate::model::{
    BenchOptions, BenchRow, ColorMode, FlowOptions, HeroOptions, ProjectMetadata, ScaffoldBundle,
    Theme,
};
use crate::svg::{render_bench_card_svg, render_flow_svg, render_hero_svg, render_picture_snippet};
use crate::transform::{classify_archetype, extract_stack_tags, synthesize_flow_spec};

fn extract_toml_field(toml_text: &str, key: &str) -> Option<String> {
    let mut in_pkg = true;
    for raw_line in toml_text.lines() {
        let line = raw_line.trim();
        if line.starts_with('[') {
            in_pkg = line == "[package]" || line == "[project]" || line == "[workspace.package]";
            continue;
        }
        if !in_pkg || line.starts_with('#') {
            continue;
        }
        if let Some((lhs, rhs)) = line.split_once('=') {
            if lhs.trim() == key {
                let val = rhs.trim();
                if val.starts_with('"') && val.ends_with('"') && val.len() >= 2 {
                    return Some(val[1..val.len() - 1].to_string());
                }
                if val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2 {
                    return Some(val[1..val.len() - 1].to_string());
                }
            }
        }
    }
    None
}

pub fn inspect_project_files(files: &[(String, String)], fallback_name: &str) -> ProjectMetadata {
    let mut name = fallback_name.to_string();
    let mut description = String::new();
    let mut version = "0.1.0".to_string();
    let mut language = "Polyglot".to_string();
    let mut install_cmd = format!("git clone <repo> && cd {}", fallback_name);

    let mut license_present = false;
    let mut has_skill = false;
    let mut has_mcp = false;
    let mut detected_files = Vec::new();
    let mut subcrate_desc: Option<String> = None;

    for (path, content) in files {
        let norm = path.trim_start_matches("./");
        let lower = norm.to_ascii_lowercase();
        detected_files.push(norm.to_string());

        if lower == "license" || lower == "license.md" || lower == "license.txt" {
            license_present = true;
        }
        if lower == "skill.md" || lower.ends_with("/skill.md") {
            has_skill = true;
        }
        if lower == ".mcp.json"
            || lower == "mcp_config.json"
            || lower == "server.json"
            || lower == ".mcp/server.json"
        {
            has_mcp = true;
        }

        if lower == "cargo.toml" {
            language = "Rust".to_string();
            if let Some(n) = extract_toml_field(content, "name") {
                name = n;
            }
            if let Some(v) = extract_toml_field(content, "version") {
                version = v;
            }
            if let Some(d) = extract_toml_field(content, "description") {
                description = d;
            }
            install_cmd = format!("cargo install {}", name);
        } else if lower.ends_with("/cargo.toml") && subcrate_desc.is_none() {
            if let Some(d) = extract_toml_field(content, "description") {
                subcrate_desc = Some(d);
            }
        } else if lower == "package.json" && language == "Polyglot" {
            language = "TypeScript/JS".to_string();
            if let Ok(json) = parse_json(content) {
                if let Some(n) = json.get_str("name") {
                    name = n.to_string();
                }
                if let Some(v) = json.get_str("version") {
                    version = v.to_string();
                }
                if let Some(d) = json.get_str("description") {
                    description = d.to_string();
                }
            }
            install_cmd = format!("npx {}", name);
        } else if lower == "go.mod" && language == "Polyglot" {
            language = "Go".to_string();
            for line in content.lines() {
                if let Some(rest) = line.trim().strip_prefix("module ") {
                    let mod_path = rest.trim();
                    name = mod_path.rsplit('/').next().unwrap_or(mod_path).to_string();
                    install_cmd = format!("go install {mod_path}@latest");
                    break;
                }
            }
        } else if lower == "pyproject.toml" && language == "Polyglot" {
            language = "Python".to_string();
            if let Some(n) = extract_toml_field(content, "name") {
                name = n;
            }
            if let Some(v) = extract_toml_field(content, "version") {
                version = v;
            }
            if let Some(d) = extract_toml_field(content, "description") {
                description = d;
            }
            install_cmd = format!("uvx {}", name);
        } else if lower == "requirements.txt" && language == "Polyglot" {
            language = "Python".to_string();
            install_cmd = "pip install -r requirements.txt".to_string();
        } else if (lower == "deno.json" || lower == "deno.jsonc") && language == "Polyglot" {
            language = "TypeScript/JS".to_string();
            install_cmd = format!("deno run -A {}", fallback_name);
        }
    }

    if description.is_empty() {
        if let Some(d) = subcrate_desc {
            description = d;
        }
    }
    if description.is_empty() {
        description = format!("Deterministic {language} developer utility & local workflow kit");
    }

    ProjectMetadata {
        name,
        description,
        language,
        version,
        license_present,
        has_skill,
        has_mcp,
        install_cmd,
        detected_files,
    }
}

pub fn scaffold_project_from_files(
    files_with_content: &[(String, String)],
    fallback_name: &str,
    readme_opt: Option<&str>,
    theme: Theme,
    out_dir: &str,
) -> ScaffoldBundle {
    let metadata = inspect_project_files(files_with_content, fallback_name);
    scaffold_project_inner(&metadata, files_with_content, readme_opt, theme, out_dir)
}

pub fn scaffold_project(
    metadata: &ProjectMetadata,
    readme_opt: Option<&str>,
    theme: Theme,
    out_dir: &str,
) -> ScaffoldBundle {
    let files: Vec<(String, String)> = metadata
        .detected_files
        .iter()
        .map(|p| (p.clone(), String::new()))
        .collect();
    scaffold_project_inner(metadata, &files, readme_opt, theme, out_dir)
}

fn scaffold_project_inner(
    metadata: &ProjectMetadata,
    files_with_content: &[(String, String)],
    readme_opt: Option<&str>,
    theme: Theme,
    out_dir: &str,
) -> ScaffoldBundle {
    let clean_out = out_dir.trim_end_matches('/');
    let mut metrics = vec![
        format!("{} · v{}", metadata.language, metadata.version),
        if metadata.license_present {
            "MIT / Open Source".to_string()
        } else {
            "Local-First CLI".to_string()
        },
    ];
    if metadata.has_skill {
        metrics.push("Agent Skill Ready".to_string());
    }
    if metadata.has_mcp {
        metrics.push("MCP Stdio Server".to_string());
    }
    if metrics.len() < 3 {
        metrics.push("Zero Telemetry".to_string());
    }

    let hero_dark_svg = render_hero_svg(&HeroOptions {
        title: metadata.name.clone(),
        subtitle: metadata.description.clone(),
        metrics: metrics.clone(),
        theme,
        mode: ColorMode::Dark,
        eyebrow: Some(format!(
            "{} PROJECT KIT",
            metadata.language.to_ascii_uppercase()
        )),
    });

    let hero_light_svg = render_hero_svg(&HeroOptions {
        title: metadata.name.clone(),
        subtitle: metadata.description.clone(),
        metrics,
        theme,
        mode: ColorMode::Light,
        eyebrow: Some(format!(
            "{} PROJECT KIT",
            metadata.language.to_ascii_uppercase()
        )),
    });

    let flow_spec = if files_with_content.is_empty() {
        match metadata.language.as_str() {
            "Rust" => "Input -> Core Engine [rust] -> CLI Binary [rust], WASM Playground [wasm], MCP Server [mcp]".to_string(),
            "Go" => "Input -> Go Core [go] -> Static Binary [go], HTTP/MCP [mcp]".to_string(),
            "Python" => "Input -> Typed Core [python] -> CLI, Agent Skill [claude]".to_string(),
            _ => "Input -> Core -> CLI, Browser Preview".to_string(),
        }
    } else {
        let archetype = classify_archetype(files_with_content, metadata, readme_opt);
        let stack_tags = extract_stack_tags(files_with_content, metadata, readme_opt);
        synthesize_flow_spec(files_with_content, metadata, archetype, &stack_tags)
    };

    let architecture_svg = render_flow_svg(
        &flow_spec,
        &FlowOptions {
            title: format!("{} — Architecture", metadata.name),
            theme,
            mode: ColorMode::Dark,
        },
    )
    .unwrap_or_default();

    let bench_card_svg = render_bench_card_svg(&BenchOptions {
        title: format!("{} — Cold-Start Comparison", metadata.name),
        metric_label: "Latency (ms)".to_string(),
        rows: vec![
            BenchRow {
                name: metadata.name.clone(),
                value: 2.4,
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

    let picture_markdown = render_picture_snippet(&dark_path, &light_path, &metadata.name);
    let gallery_markdown = format!(
        "{picture_markdown}\n\n```bash\n{}\n```\n\n### Visual Architecture & Benchmarks\n\n| Architecture | Benchmark |\n|---|---|\n| ![Architecture]({arch_path}) | ![Benchmark]({bench_path}) |",
        metadata.install_cmd
    );

    let audit_before = readme_opt.map(|text| audit_readme(text, &metadata.detected_files));

    ScaffoldBundle {
        metadata: metadata.clone(),
        hero_dark_svg,
        hero_light_svg,
        architecture_svg,
        bench_card_svg,
        picture_markdown,
        gallery_markdown,
        audit_before,
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn collect_repo_files(root: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    collect_recursive(root, root, &mut out, 0);
    out.sort();
    out
}

#[cfg(not(target_arch = "wasm32"))]
fn collect_recursive(
    base: &std::path::Path,
    dir: &std::path::Path,
    out: &mut Vec<String>,
    depth: usize,
) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str == ".git"
            || name_str == "target"
            || name_str == "node_modules"
            || name_str == "_site"
            || name_str == ".next"
            || name_str == "dist"
        {
            continue;
        }
        if path.is_dir() {
            collect_recursive(base, &path, out, depth + 1);
        } else if path.is_file() {
            if let Ok(rel) = path.strip_prefix(base) {
                let s = rel.to_string_lossy().replace('\\', "/");
                out.push(s);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn is_manifest_file(lower_rel: &str) -> bool {
    matches!(
        lower_rel,
        "cargo.toml"
            | "package.json"
            | "go.mod"
            | "pyproject.toml"
            | "requirements.txt"
            | "skill.md"
            | "agents.md"
            | "claude.md"
            | ".claude/claude.md"
            | "ai.md"
            | "design.md"
            | "docs/design.md"
            | "license"
            | "license.md"
            | "license.txt"
            | ".mcp.json"
            | "mcp_config.json"
            | "server.json"
            | ".mcp/server.json"
            | ".claude-plugin/plugin.json"
            | ".codex-plugin/plugin.json"
            | ".cursor-plugin/plugin.json"
            | "dockerfile"
            | "docker-compose.yml"
            | "docker-compose.yaml"
            | "compose.yml"
            | "compose.yaml"
            | "vercel.json"
            | "wrangler.toml"
            | "wrangler.jsonc"
            | "deno.json"
            | "deno.jsonc"
            | "bunfig.toml"
            | "chart.yaml"
            | "helmfile.yaml"
            | "turbo.json"
            | "biome.json"
            | "biome.jsonc"
    ) || lower_rel.ends_with("/skill.md")
        || lower_rel.ends_with("/cargo.toml")
        || lower_rel.ends_with("/package.json")
        || lower_rel.ends_with("/chart.yaml")
        || lower_rel.starts_with("drizzle.config.")
        || lower_rel.ends_with(".prisma")
        || lower_rel.ends_with(".tf")
        || lower_rel.starts_with(".github/workflows/")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn collect_repo_files_with_content(root: &std::path::Path) -> Vec<(String, String)> {
    let rel_files = collect_repo_files(root);
    let mut out = Vec::with_capacity(rel_files.len());
    let mut seen = BTreeSet::new();
    for rel in rel_files {
        if !seen.insert(rel.clone()) {
            continue;
        }
        let lower = rel.to_ascii_lowercase();
        if is_manifest_file(&lower) {
            let full = root.join(&rel);
            let under_limit = std::fs::metadata(&full)
                .map(|m| m.len() <= 256 * 1024)
                .unwrap_or(false);
            let content = if under_limit {
                std::fs::read_to_string(full).unwrap_or_default()
            } else {
                String::new()
            };
            out.push((rel, content));
        } else {
            out.push((rel, String::new()));
        }
    }
    out
}
