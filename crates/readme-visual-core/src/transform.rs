use std::collections::BTreeSet;

use crate::audit::{audit_readme_with_files, compute_agent_license_readiness};
use crate::model::{
    Archetype, BenchOptions, BenchRow, ColorMode, ExplainResult, ExplainStep, FlowOptions,
    HeroOptions, IconsOptions, ProjectMetadata, ScaffoldBundle, Theme, TransformResult,
};
use crate::scaffold::inspect_project_files;
use crate::svg::{
    compute_flow_layout, render_bench_card_svg, render_flow_drawio, render_flow_react,
    render_flow_svg, render_hero_svg, render_icon_strip_svg, render_picture_snippet,
};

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

        if lower_p == "cargo.toml"
            || lower_p.ends_with("/cargo.toml")
            || lower_p == "package.json"
            || lower_p.ends_with("/package.json")
            || lower_p == "go.mod"
            || lower_p == "pyproject.toml"
            || lower_p == "requirements.txt"
            || lower_p == "dockerfile"
            || lower_p == "docker-compose.yml"
            || lower_p == "docker-compose.yaml"
            || lower_p == "compose.yml"
            || lower_p == "compose.yaml"
            || lower_p.ends_with(".prisma")
        {
            combined_manifest.push('\n');
            combined_manifest.push_str(&lower_c);
        }

        if lower_p == "dockerfile"
            || lower_p == "docker-compose.yml"
            || lower_p == "docker-compose.yaml"
            || lower_p == "compose.yml"
            || lower_p == "compose.yaml"
        {
            add_unique(&mut tags, &mut seen, "docker");
        }
        if lower_p.contains("wasm") {
            add_unique(&mut tags, &mut seen, "wasm");
        }
        if lower_p == ".mcp.json"
            || lower_p == "mcp_config.json"
            || lower_p == "server.json"
            || lower_p == ".mcp/server.json"
        {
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
        if lower_p.starts_with("next.config.") {
            add_unique(&mut tags, &mut seen, "nextjs");
        }
        if lower_p.starts_with("vite.config.") {
            add_unique(&mut tags, &mut seen, "vite");
        }
        if lower_p.starts_with("tailwind.config.") {
            add_unique(&mut tags, &mut seen, "tailwind");
        }
        if lower_p.starts_with("drizzle.config.") || lower_p.contains("/drizzle") {
            add_unique(&mut tags, &mut seen, "drizzle");
        }
        if lower_p.starts_with("prisma/") || lower_p.ends_with(".prisma") {
            add_unique(&mut tags, &mut seen, "prisma");
        }
        if lower_p == "vercel.json" {
            add_unique(&mut tags, &mut seen, "vercel");
        }
        if lower_p == "wrangler.toml" || lower_p == "wrangler.jsonc" {
            add_unique(&mut tags, &mut seen, "cloudflare");
        }
        if lower_p == "bun.lockb" || lower_p == "bun.lock" || lower_p == "bunfig.toml" {
            add_unique(&mut tags, &mut seen, "bun");
        }
        if lower_p == "deno.json" || lower_p == "deno.jsonc" || lower_p == "deno.lock" {
            add_unique(&mut tags, &mut seen, "deno");
        }
        if lower_p == "chart.yaml"
            || lower_p.ends_with("/chart.yaml")
            || lower_p == "helmfile.yaml"
            || lower_p.starts_with("helm/")
        {
            add_unique(&mut tags, &mut seen, "helm");
        }
        if lower_p.starts_with("k8s/")
            || lower_p.starts_with("kubernetes/")
            || lower_p.contains("kustomization.")
        {
            add_unique(&mut tags, &mut seen, "kubernetes");
        }
        if lower_p.contains("argocd") || lower_p.starts_with("argo/") {
            add_unique(&mut tags, &mut seen, "argo");
        }
        if lower_p.ends_with(".tf") || lower_p.starts_with("terraform/") {
            add_unique(&mut tags, &mut seen, "terraform");
        }
        if lower_p.starts_with("dags/") && lower_p.ends_with(".py") {
            add_unique(&mut tags, &mut seen, "airflow");
        }
        if lower_p == "blood.toml" || lower_p.ends_with(".blood") {
            add_unique(&mut tags, &mut seen, "blood");
        }
        if lower_p == "turbo.json" {
            add_unique(&mut tags, &mut seen, "turborepo");
        }
        if lower_p == "biome.json" || lower_p == "biome.jsonc" {
            add_unique(&mut tags, &mut seen, "biome");
        }
        if lower_p == "gemini-extension.json" {
            add_unique(&mut tags, &mut seen, "gemini");
        }
        if lower_p == "typst.toml" || lower_p.ends_with(".typ") {
            add_unique(&mut tags, &mut seen, "typst");
        }
        if lower_p.ends_with(".aseprite") || lower_p.ends_with(".ase") {
            add_unique(&mut tags, &mut seen, "aseprite");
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
        ("\"pg\"", "postgres"),
        ("neondatabase", "neon"),
        ("supabase", "supabase"),
        ("sqlite", "sqlite"),
        ("duckdb", "duckdb"),
        ("redis", "redis"),
        ("drizzle-orm", "drizzle"),
        ("prisma", "prisma"),
        ("@clerk/", "clerk"),
        ("stripe", "stripe"),
        ("react", "react"),
        ("\"next\"", "nextjs"),
        ("svelte", "svelte"),
        ("\"vue\"", "vue"),
        ("tailwindcss", "tailwind"),
        ("\"vite\"", "vite"),
        ("\"hono\"", "hono"),
        ("hono/", "hono"),
        ("turborepo", "turborepo"),
        ("\"turbo\"", "turborepo"),
        ("@biomejs/biome", "biome"),
        ("inngest", "inngest"),
        ("herdr", "herdr"),
        ("almalinux", "alma"),
        ("typst", "typst"),
        ("aseprite", "aseprite"),
        ("trino", "trino"),
        ("prestodb", "presto"),
        ("cloudflare", "cloudflare"),
        ("vercel", "vercel"),
        ("apache-airflow", "airflow"),
        ("pyspark", "spark"),
        ("aws-sdk", "aws"),
        ("boto3", "aws"),
        ("google-cloud", "gcp"),
        ("anthropic", "anthropic"),
        ("openai", "openai"),
        ("google-genai", "gemini"),
        ("@google/genai", "gemini"),
        ("graphql", "graphql"),
        ("kafka", "kafka"),
        ("tonic", "grpc"),
        ("grpc", "grpc"),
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
        if p == "src/main.rs"
            || p.ends_with("/src/main.rs")
            || p.starts_with("cmd/")
            || p == "main.go"
        {
            has_bin_manifest = true;
        }
        if p == "src/lib.rs" || p.ends_with("/src/lib.rs") {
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

        if p == "cargo.toml" || p.ends_with("/cargo.toml") {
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
    } else if stack_tags.iter().any(|t| t == "bun") {
        "bun"
    } else if stack_tags.iter().any(|t| t == "deno") {
        "deno"
    } else if stack_tags.iter().any(|t| t == "typescript") {
        "ts"
    } else if language == "TypeScript/JS" {
        "js"
    } else {
        "linux"
    }
}

fn has_tag(stack_tags: &[String], needle: &str) -> bool {
    stack_tags.iter().any(|t| t == needle)
}

fn storage_nodes(stack_tags: &[String]) -> Vec<&'static str> {
    let mut out = Vec::new();
    for (tag, label) in [
        ("prisma", "Prisma ORM [prisma]"),
        ("drizzle", "Drizzle ORM [drizzle]"),
        ("neon", "Neon DB [neon]"),
        ("supabase", "Supabase [supabase]"),
        ("postgres", "Postgres [postgres]"),
        ("duckdb", "DuckDB [duckdb]"),
        ("sqlite", "SQLite [sqlite]"),
        ("redis", "Redis [redis]"),
        ("kafka", "Kafka [kafka]"),
    ] {
        if has_tag(stack_tags, tag) {
            out.push(label);
        }
    }
    out
}

fn push_cap(list: &mut Vec<String>, item: String, max: usize) {
    if list.len() < max && !list.iter().any(|existing| existing == &item) {
        list.push(item);
    }
}

pub fn synthesize_flow_spec(
    files_with_content: &[(String, String)],
    meta: &ProjectMetadata,
    archetype: Archetype,
    stack_tags: &[String],
) -> String {
    let ltag = lang_tag(&meta.language, stack_tags);
    let has_wasm = has_tag(stack_tags, "wasm");
    let has_mcp = has_tag(stack_tags, "mcp") || meta.has_mcp;
    let has_web_dir = files_with_content.iter().any(|(p, _)| {
        let l = p.trim_start_matches("./").to_ascii_lowercase();
        l == "web/index.html" || l.starts_with("web/") || l.starts_with("app/")
    });
    let has_cli = archetype == Archetype::Cli
        || files_with_content.iter().any(|(p, c)| {
            let l = p.trim_start_matches("./").to_ascii_lowercase();
            l == "src/main.rs"
                || l.ends_with("/src/main.rs")
                || l.starts_with("cmd/")
                || l == "main.go"
                || c.to_ascii_lowercase().contains("[[bin]]")
        });

    let mut interfaces: Vec<String> = Vec::new();
    if has_tag(stack_tags, "nextjs") {
        push_cap(&mut interfaces, "Next.js UI [nextjs]".to_string(), 3);
    } else if has_tag(stack_tags, "vite") {
        push_cap(&mut interfaces, "Vite UI [vite]".to_string(), 3);
    } else if has_tag(stack_tags, "svelte") {
        push_cap(&mut interfaces, "Svelte UI [svelte]".to_string(), 3);
    } else if has_tag(stack_tags, "vue") {
        push_cap(&mut interfaces, "Vue UI [vue]".to_string(), 3);
    } else if has_tag(stack_tags, "react") {
        push_cap(&mut interfaces, "React UI [react]".to_string(), 3);
    } else if has_tag(stack_tags, "tailwind") {
        push_cap(&mut interfaces, "Tailwind UI [tailwind]".to_string(), 3);
    } else if has_tag(stack_tags, "hono") {
        push_cap(&mut interfaces, "Hono API [hono]".to_string(), 3);
    } else if has_web_dir && archetype == Archetype::WebApp {
        if has_wasm {
            push_cap(&mut interfaces, "Web Studio [wasm]".to_string(), 3);
        } else {
            push_cap(&mut interfaces, format!("Web UI [{ltag}]"), 3);
        }
    }

    if has_tag(stack_tags, "hono") && !interfaces.iter().any(|n| n.contains("[hono]")) {
        push_cap(&mut interfaces, "Hono API [hono]".to_string(), 3);
    }
    if has_cli && archetype != Archetype::WebApp {
        push_cap(&mut interfaces, format!("CLI [{ltag}]"), 3);
    }
    if meta.has_skill {
        push_cap(&mut interfaces, "SKILL.md [claude]".to_string(), 3);
    }
    if has_mcp && archetype != Archetype::McpServer {
        push_cap(&mut interfaces, "MCP Server [mcp]".to_string(), 3);
    }
    if interfaces.is_empty() {
        if archetype == Archetype::McpServer {
            interfaces.push("Claude [claude]".to_string());
            interfaces.push("Cursor [cursor]".to_string());
        } else if has_web_dir {
            interfaces.push(if has_wasm {
                "Web Studio [wasm]".to_string()
            } else {
                format!("Web UI [{ltag}]")
            });
        } else {
            interfaces.push("Input [linux]".to_string());
        }
    }

    let core_node = if archetype == Archetype::McpServer {
        format!("{} [mcp]", meta.name)
    } else if has_tag(stack_tags, "airflow") {
        "Airflow DAGs [airflow]".to_string()
    } else if has_tag(stack_tags, "turborepo") && ltag == "ts" {
        format!("{} [turborepo]", meta.name)
    } else {
        format!("{} Core [{ltag}]", meta.name)
    };

    let mut services: Vec<String> = Vec::new();
    for (tag, label) in [
        ("clerk", "Auth [clerk]"),
        ("stripe", "Stripe [stripe]"),
        ("inngest", "Inngest [inngest]"),
        ("anthropic", "Anthropic [anthropic]"),
        ("openai", "OpenAI [openai]"),
        ("gemini", "Gemini [gemini]"),
        ("spark", "Spark [spark]"),
        ("graphql", "GraphQL [graphql]"),
        ("grpc", "gRPC [grpc]"),
    ] {
        if has_tag(stack_tags, tag) {
            push_cap(&mut services, label.to_string(), 3);
        }
    }

    let stores = storage_nodes(stack_tags);
    let mut outputs: Vec<String> = Vec::new();
    for s in &stores {
        push_cap(&mut outputs, (*s).to_string(), 3);
    }
    if outputs.is_empty() {
        for sv in &services {
            push_cap(&mut outputs, sv.clone(), 3);
        }
    }

    let mut runtime: Vec<String> = Vec::new();
    if has_wasm && !interfaces.iter().any(|n| n.contains("[wasm]")) {
        push_cap(&mut runtime, "WASM [wasm]".to_string(), 3);
    }
    for (tag, label) in [
        ("vercel", "Vercel [vercel]"),
        ("cloudflare", "Cloudflare [cloudflare]"),
        ("turborepo", "Turborepo [turborepo]"),
        ("biome", "Biome [biome]"),
        ("docker", "Docker [docker]"),
        ("kubernetes", "Kubernetes [kubernetes]"),
        ("helm", "Helm [helm]"),
        ("argo", "Argo CD [argo]"),
        ("terraform", "Terraform [terraform]"),
        ("aws", "AWS [aws]"),
        ("gcp", "GCP [gcp]"),
        ("github", "GitHub CI [github]"),
    ] {
        if has_tag(stack_tags, tag) {
            push_cap(&mut runtime, label.to_string(), 3);
        }
    }

    if outputs.is_empty() && runtime.is_empty() {
        match archetype {
            Archetype::AgentSkill => {
                outputs.push("Claude [claude]".to_string());
                outputs.push("Codex [codex]".to_string());
            }
            Archetype::McpServer => {
                outputs.push("Local Files [linux]".to_string());
            }
            Archetype::Research => {
                outputs.push("Eval Metrics [python]".to_string());
            }
            _ => {
                outputs.push("JSON / SVG [github]".to_string());
            }
        }
    }

    let in_edge = match archetype {
        Archetype::McpServer => "JSON-RPC",
        Archetype::AgentSkill => "invoke",
        Archetype::WebApp => "events",
        Archetype::Research => "load",
        _ => "dispatch",
    };

    let with_group = |node: &str, grp: &str| -> String { format!("{node}[group:{grp}]") };
    let grouped_interfaces: Vec<String> = interfaces
        .iter()
        .map(|n| with_group(n, "Client & Interface"))
        .collect();
    let grouped_core = with_group(&core_node, "Core Runtime");

    let mut lines = Vec::new();
    lines.push(format!(
        "{} -[{in_edge}]-> {grouped_core}",
        grouped_interfaces.join(", ")
    ));

    if !outputs.is_empty() && !runtime.is_empty() {
        let grouped_out: Vec<String> = outputs
            .iter()
            .map(|n| with_group(n, "Data & Output"))
            .collect();
        let grouped_rt: Vec<String> = runtime
            .iter()
            .map(|n| with_group(n, "Runtime & CI"))
            .collect();
        lines.push(format!(
            "{grouped_core} -[data]-> {}",
            grouped_out.join(", ")
        ));
        lines.push(format!(
            "{grouped_core} -[runtime]-> {}",
            grouped_rt.join(", ")
        ));
    } else if !outputs.is_empty() {
        let grouped_out: Vec<String> = outputs
            .iter()
            .map(|n| with_group(n, "Data & Output"))
            .collect();
        lines.push(format!(
            "{grouped_core} -[emit]-> {}",
            grouped_out.join(", ")
        ));
    } else {
        let grouped_rt: Vec<String> = runtime
            .iter()
            .map(|n| with_group(n, "Runtime & CI"))
            .collect();
        lines.push(format!(
            "{grouped_core} -[deploy]-> {}",
            grouped_rt.join(", ")
        ));
    }

    lines.join("\n")
}

pub fn flow_spec_from_files(
    files_with_content: &[(String, String)],
    fallback_name: &str,
) -> String {
    let meta = inspect_project_files(files_with_content, fallback_name);
    let readme_opt = files_with_content
        .iter()
        .find(|(p, _)| p.trim_start_matches("./").eq_ignore_ascii_case("readme.md"))
        .map(|(_, c)| c.as_str());
    let archetype = classify_archetype(files_with_content, &meta, readme_opt);
    let stack_tags = extract_stack_tags(files_with_content, &meta, readme_opt);
    synthesize_flow_spec(files_with_content, &meta, archetype, &stack_tags)
}

pub fn flow_from_files(
    files_with_content: &[(String, String)],
    fallback_name: &str,
    opts: &FlowOptions,
) -> Result<String, String> {
    let spec = flow_spec_from_files(files_with_content, fallback_name);
    render_flow_svg(&spec, opts)
}

pub fn flow_drawio_from_files(
    files_with_content: &[(String, String)],
    fallback_name: &str,
    opts: &FlowOptions,
) -> Result<String, String> {
    let spec = flow_spec_from_files(files_with_content, fallback_name);
    render_flow_drawio(&spec, opts)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn flow_from_path(root: &std::path::Path, opts: &FlowOptions) -> Result<String, String> {
    if !root.exists() {
        return Err(format!("path '{}' does not exist", root.display()));
    }
    let files = crate::scaffold::collect_repo_files_with_content(root);
    let fallback_name = root
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "project".to_string());
    flow_from_files(&files, &fallback_name, opts)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn flow_drawio_from_path(root: &std::path::Path, opts: &FlowOptions) -> Result<String, String> {
    if !root.exists() {
        return Err(format!("path '{}' does not exist", root.display()));
    }
    let files = crate::scaffold::collect_repo_files_with_content(root);
    let fallback_name = root
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "project".to_string());
    flow_drawio_from_files(&files, &fallback_name, opts)
}

pub fn flow_react_from_files(
    files_with_content: &[(String, String)],
    fallback_name: &str,
    opts: &FlowOptions,
) -> Result<String, String> {
    let spec = flow_spec_from_files(files_with_content, fallback_name);
    render_flow_react(&spec, opts)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn flow_react_from_path(root: &std::path::Path, opts: &FlowOptions) -> Result<String, String> {
    if !root.exists() {
        return Err(format!("path '{}' does not exist", root.display()));
    }
    let files = crate::scaffold::collect_repo_files_with_content(root);
    let fallback_name = root
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "project".to_string());
    flow_react_from_files(&files, &fallback_name, opts)
}

pub fn icons_from_files(
    files_with_content: &[(String, String)],
    fallback_name: &str,
    opts: &IconsOptions,
) -> Result<String, String> {
    let meta = inspect_project_files(files_with_content, fallback_name);
    let readme_opt = files_with_content
        .iter()
        .find(|(p, _)| p.trim_start_matches("./").eq_ignore_ascii_case("readme.md"))
        .map(|(_, c)| c.as_str());
    let tags = extract_stack_tags(files_with_content, &meta, readme_opt);
    let mut final_opts = opts.clone();
    if !tags.is_empty() {
        final_opts.items = tags;
    } else if final_opts.items.is_empty() {
        final_opts.items = vec!["rust".to_string(), "github".to_string()];
    }
    render_icon_strip_svg(&final_opts)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn icons_from_path(root: &std::path::Path, opts: &IconsOptions) -> Result<String, String> {
    if !root.exists() {
        return Err(format!("path '{}' does not exist", root.display()));
    }
    let files = crate::scaffold::collect_repo_files_with_content(root);
    let fallback_name = root
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "project".to_string());
    icons_from_files(&files, &fallback_name, opts)
}

struct ReadmeHighlights {
    tagline: Option<String>,
    install_lines: Vec<String>,
    usage_lines: Vec<String>,
}

fn extract_readme_highlights(readme_opt: Option<&str>) -> ReadmeHighlights {
    let mut out = ReadmeHighlights {
        tagline: None,
        install_lines: Vec::new(),
        usage_lines: Vec::new(),
    };
    let Some(raw) = readme_opt else {
        return out;
    };

    let mut in_fence = false;
    let mut fence_lang = String::new();
    let mut pending_cmd = String::new();
    for line in raw.lines() {
        let t = line.trim();
        if t.starts_with("```") {
            if in_fence && !pending_cmd.is_empty() {
                let cmd = pending_cmd.trim().to_string();
                if out.usage_lines.len() < 4 && !out.usage_lines.iter().any(|x| x == &cmd) {
                    out.usage_lines.push(cmd);
                }
                pending_cmd.clear();
            }
            if !in_fence {
                in_fence = true;
                fence_lang = t.trim_start_matches('`').trim().to_ascii_lowercase();
            } else {
                in_fence = false;
                fence_lang.clear();
            }
            continue;
        }
        if !in_fence {
            if out.tagline.is_none()
                && !t.is_empty()
                && !t.starts_with('#')
                && !t.starts_with("![")
                && !t.starts_with("[![")
                && !t.starts_with('[')
                && !t.starts_with('<')
                && !t.starts_with('>')
                && !t.starts_with("EN |")
                && t.len() >= 18
                && t.len() <= 320
            {
                let clean = t.trim_matches('*').trim();
                if !clean.is_empty() {
                    out.tagline = Some(clean.to_string());
                }
            }
            continue;
        }
        if matches!(fence_lang.as_str(), "" | "bash" | "sh" | "console" | "zsh")
            && !t.is_empty()
            && !t.starts_with('#')
            && !t.contains("+---")
            && !t.contains("---")
        {
            if let Some(stripped) = t.strip_suffix('\\') {
                if !pending_cmd.is_empty() {
                    pending_cmd.push(' ');
                }
                pending_cmd.push_str(stripped.trim());
                continue;
            }
            let full_cmd = if pending_cmd.is_empty() {
                t.to_string()
            } else {
                let combined = format!("{} {}", pending_cmd.trim(), t);
                pending_cmd.clear();
                combined
            };
            let lower = full_cmd.to_ascii_lowercase();
            if lower.starts_with("npx ")
                || lower.starts_with("brew install ")
                || lower.starts_with("cargo install ")
                || lower.starts_with("go install ")
                || lower.starts_with("pip install ")
                || lower.starts_with("uvx ")
                || lower.starts_with("curl ")
            {
                if out.install_lines.len() < 3 && !out.install_lines.iter().any(|x| x == &full_cmd)
                {
                    out.install_lines.push(full_cmd);
                }
            } else if out.usage_lines.len() < 4 && !out.usage_lines.iter().any(|x| x == &full_cmd) {
                out.usage_lines.push(full_cmd);
            }
        }
    }
    out
}

fn escape_html(s: &str) -> String {
    crate::svg::escape_xml(s)
}

fn classify_file_bucket(path: &str) -> usize {
    let p = path.trim_start_matches("./").to_ascii_lowercase();
    if p.starts_with(".github/")
        || p == "dockerfile"
        || p.starts_with("docker-compose")
        || p.starts_with("compose.")
        || p == "vercel.json"
        || p.starts_with("wrangler.")
        || p.starts_with("helm/")
        || p.starts_with("k8s/")
        || p.starts_with("kubernetes/")
        || p.ends_with(".tf")
        || p.starts_with("terraform/")
        || p == "turbo.json"
        || p == "biome.json"
        || p == "biome.jsonc"
        || p == "install.sh"
        || p == "action.yml"
        || p.starts_with("npm/")
        || p.contains("wasm")
    {
        return 3; // Runtime & CI
    }
    if p.ends_with(".sql")
        || p.ends_with(".prisma")
        || p.starts_with("drizzle")
        || p.starts_with("prisma/")
        || p.starts_with("migrations/")
        || p.starts_with("schema/")
        || p.starts_with("docs/")
        || p.starts_with("data/")
        || p.starts_with("db/")
        || p.ends_with(".svg")
        || p.ends_with(".drawio")
    {
        return 2; // Data & Output
    }
    if p.starts_with("web/")
        || p.starts_with("app/")
        || p.starts_with("pages/")
        || p.starts_with("components/")
        || p == "src/main.rs"
        || p.ends_with("/src/main.rs")
        || p.contains("cli/")
        || p.contains("mcp")
        || p.starts_with("cmd/")
        || p == "main.go"
        || p == "skill.md"
        || p.ends_with("/skill.md")
        || p == "agents.md"
        || p == "claude.md"
        || p == "ai.md"
        || p == "design.md"
        || p == "server.json"
        || p.starts_with(".claude")
        || p.starts_with(".codex")
        || p.starts_with(".cursor")
        || p.starts_with("readme")
    {
        return 0; // Client & Interface
    }
    1 // Core Runtime
}

fn step_role_description(cluster: &str, nodes: &[String], archetype: Archetype) -> String {
    let lower = cluster.to_ascii_lowercase();
    if lower.contains("client") || lower.contains("interface") || lower.contains("edge") {
        format!(
            "Entry surfaces for {} ({}): accepts CLI flags, UI events, or agent/MCP requests via {}.",
            archetype.label(),
            archetype.as_str(),
            nodes.join(", ")
        )
    } else if lower.contains("core") || (lower.contains("runtime") && !lower.contains("ci")) {
        format!(
            "Core execution layer ({}): parses inputs, runs deterministic transforms, and coordinates downstream steps.",
            nodes.join(", ")
        )
    } else if lower.contains("data") || lower.contains("output") || lower.contains("storage") {
        format!(
            "Data & output layer ({}): persists state, executes queries, or emits artifacts.",
            nodes.join(", ")
        )
    } else if lower.contains("ci") || lower.contains("deploy") || lower.contains("runtime") {
        format!(
            "Packaging, verification & deployment targets ({}): ships binaries, WASM, or CI gates.",
            nodes.join(", ")
        )
    } else {
        format!(
            "Architectural stage {} containing {}.",
            cluster,
            nodes.join(", ")
        )
    }
}

fn match_step_index(path: &str, steps: &[ExplainStep]) -> usize {
    let bucket = classify_file_bucket(path);
    let lower_path = path.to_ascii_lowercase();

    // Direct keyword match against node names first if unambiguous
    for (idx, s) in steps.iter().enumerate() {
        let cl = s.cluster.to_ascii_lowercase();
        let matches_bucket = match bucket {
            0 => cl.contains("client") || cl.contains("interface") || cl.contains("edge"),
            2 => cl.contains("data") || cl.contains("output") || cl.contains("storage"),
            3 => cl.contains("ci") || cl.contains("deploy") || cl.contains("runtime &"),
            _ => cl.contains("core"),
        };
        if matches_bucket {
            return idx;
        }
    }

    if lower_path.contains("svg") || lower_path.contains("docs/") {
        return steps.len().saturating_sub(1);
    }
    bucket.min(steps.len().saturating_sub(1))
}

pub(crate) fn build_explain_steps(
    flow_spec: &str,
    files_with_content: &[(String, String)],
    changed_files: &[String],
    archetype: Archetype,
) -> Vec<ExplainStep> {
    let Ok(layout) = compute_flow_layout(flow_spec) else {
        return Vec::new();
    };
    let has_groups = !layout.group_order.is_empty();
    let step_count = if has_groups {
        let has_ungrouped = layout.node_group.iter().any(|g| g.is_none());
        layout.group_order.len() + usize::from(has_ungrouped)
    } else {
        layout.layer.iter().copied().max().unwrap_or(0) + 1
    };

    let mut steps: Vec<ExplainStep> = (0..step_count)
        .map(|si| {
            let cluster = if has_groups {
                layout
                    .group_order
                    .get(si)
                    .cloned()
                    .unwrap_or_else(|| "Additional Nodes".to_string())
            } else {
                format!("Stage {}", si + 1)
            };
            let nodes: Vec<String> = layout
                .nodes
                .iter()
                .enumerate()
                .filter(|&(ni, _)| layout.node_steps[ni] == si)
                .map(|(_, n)| n.clone())
                .collect();
            let role = step_role_description(&cluster, &nodes, archetype);
            ExplainStep {
                step_index: si,
                title: cluster.clone(),
                cluster,
                role,
                nodes,
                files: Vec::new(),
                changed_files: Vec::new(),
            }
        })
        .collect();

    if steps.is_empty() {
        return steps;
    }

    for (raw_path, _) in files_with_content {
        let norm = raw_path.trim_start_matches("./").to_string();
        if norm.is_empty() {
            continue;
        }
        let idx = match_step_index(&norm, &steps);
        if steps[idx].files.len() < 14 && !steps[idx].files.iter().any(|f| f == &norm) {
            steps[idx].files.push(norm);
        }
    }

    for raw_ch in changed_files {
        let norm = raw_ch.trim_start_matches("./").trim().to_string();
        if norm.is_empty() {
            continue;
        }
        let idx = match_step_index(&norm, &steps);
        if !steps[idx].changed_files.iter().any(|f| f == &norm) {
            steps[idx].changed_files.push(norm.clone());
        }
        if !steps[idx].files.iter().any(|f| f == &norm) {
            steps[idx].files.push(norm);
        }
    }

    steps
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_walkthrough_html(
    meta: &ProjectMetadata,
    archetype: Archetype,
    stack_tags: &[String],
    hero_dark_svg: &str,
    arch_svg: &str,
    bench_svg: &str,
    install_block: &str,
    readiness: &crate::model::AgentLicenseReadiness,
    notes: &[String],
    steps: &[ExplainStep],
    changed_files: &[String],
    default_tab: usize,
) -> String {
    use std::fmt::Write;
    let mut tags_html = String::new();
    for t in stack_tags {
        let _ = write!(tags_html, "<span class=\"tag\">{}</span>", escape_html(t));
    }
    let mut notes_html = String::new();
    for n in notes {
        let _ = write!(notes_html, "<li>{}</li>", escape_html(n));
    }
    let clean_install = install_block
        .replace("```bash\n", "")
        .replace("```json\n", "")
        .replace("\n```", "");

    let mut step_pills_html = String::new();
    for (idx, s) in steps.iter().enumerate() {
        let ch_cls = if s.changed_files.is_empty() {
            ""
        } else {
            " changed"
        };
        let active_cls = if idx == 0 { " active" } else { "" };
        let ch_suffix = if s.changed_files.is_empty() {
            String::new()
        } else {
            format!(" ({} changed)", s.changed_files.len())
        };
        let _ = write!(
            step_pills_html,
            "<button class=\"btn step-pill{active_cls}{ch_cls}\" data-walk-step=\"{idx}\" type=\"button\">Step {}: {}{}</button>",
            idx + 1,
            escape_html(&s.title),
            escape_html(&ch_suffix)
        );
    }

    let steps_json: Vec<String> = steps.iter().map(|s| s.to_json()).collect();
    let safe_steps_json = format!("[{}]", steps_json.join(",")).replace("</", "<\\/");

    let diff_banner = if changed_files.is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"diff-banner\"><strong>Git-Diff Scope:</strong> {} changed file(s) mapped across architectural layers.</div>",
            changed_files.len()
        )
    };

    let tab_cls = |i: usize| {
        if default_tab == i {
            "btn active"
        } else {
            "btn"
        }
    };
    let panel_cls = |i: usize| {
        if default_tab == i {
            "panel"
        } else {
            "panel hidden"
        }
    };
    let walk_tab_label = if changed_files.is_empty() {
        "2. Interactive Walkthrough".to_string()
    } else {
        format!(
            "2. Interactive Walkthrough ({} changed)",
            changed_files.len()
        )
    };

    format!(
        concat!(
            "<!doctype html>\n<html lang=\"en\" data-theme=\"dark\">\n<head>\n",
            "<meta charset=\"utf-8\"/><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/>\n",
            "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; object-src 'none'; connect-src 'none';\"/>\n",
            "<title>{title} — Interactive Architecture Walkthrough</title>\n",
            "<style>",
            ":root{{--bg:#0b0f17;--card:#131a26;--card2:#192232;--fg:#eef2ff;--muted:#94a3b8;--bd:#283246;--acc:#38bdf8;--warn:#f59e0b;--good:#22c55e}}",
            "html[data-theme='light']{{--bg:#f8fafc;--card:#ffffff;--card2:#f1f5f9;--fg:#0f172a;--muted:#475569;--bd:#cbd5e1;--acc:#0284c7;--warn:#d97706;--good:#16a34a}}",
            "*{{box-sizing:border-box}}body{{margin:0;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Inter,sans-serif;background:var(--bg);color:var(--fg);line-height:1.5}}",
            ".wrap{{max-width:1120px;margin:0 auto;padding:24px}}.top{{display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap;margin-bottom:16px}}",
            ".tabs,.walk-nav,.step-pills{{display:flex;gap:8px;flex-wrap:wrap;align-items:center}}.tabs{{margin-bottom:16px}}",
            ".btn{{border:1px solid var(--bd);background:var(--card);color:var(--fg);padding:7px 13px;border-radius:8px;cursor:pointer;font-weight:600;font-size:13px}}",
            ".btn:hover{{border-color:var(--acc)}}.btn.active{{border-color:var(--acc);color:var(--acc);background:var(--card2)}}",
            ".step-pill.changed{{border-color:var(--warn)}}.panel{{background:var(--card);border:1px solid var(--bd);border-radius:12px;padding:18px}}",
            ".panel.hidden{{display:none}}.svg-box svg{{width:100%;height:auto;display:block;border-radius:8px}}.tag{{display:inline-block;padding:3px 9px;margin:3px;border-radius:999px;border:1px solid var(--bd);font-size:12px}}",
            ".walk-bar{{display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;margin-bottom:12px}}",
            ".walk-hint{{font-size:12px;color:var(--muted)}}.step-card{{margin-top:14px;background:var(--card2);border:1px solid var(--bd);border-left:4px solid var(--acc);border-radius:10px;padding:14px}}",
            ".step-card.has-changes{{border-left-color:var(--warn)}}.step-head{{display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:6px}}",
            ".badge{{display:inline-block;padding:2px 8px;border-radius:999px;font-size:11px;font-weight:700;font-family:ui-monospace,SFMono-Regular,monospace}}",
            ".badge-chg{{background:rgba(245,158,11,.18);color:var(--warn);border:1px solid var(--warn)}}.badge-step{{background:rgba(56,189,248,.15);color:var(--acc);border:1px solid var(--acc)}}",
            ".file-list{{display:flex;flex-wrap:wrap;gap:6px;margin-top:8px}}.file-chip{{font-family:ui-monospace,SFMono-Regular,monospace;font-size:12px;padding:3px 8px;border-radius:6px;border:1px solid var(--bd);background:var(--card)}}",
            ".file-chip.chg{{border-color:var(--warn);color:var(--warn);font-weight:600}}.diff-banner{{padding:10px 12px;margin-bottom:12px;border-radius:8px;border:1px solid var(--warn);background:rgba(245,158,11,.1);font-size:13px}}",
            "pre{{background:rgba(0,0,0,.22);padding:12px;border-radius:8px;overflow:auto;font-family:ui-monospace,SFMono-Regular,monospace;font-size:13px}}",
            ".rv-node,.rv-cluster{{cursor:pointer}}.dimmed{{opacity:.22;transition:opacity .15s ease}}.highlighted{{opacity:1;transition:opacity .15s ease}}.active-node>rect:first-child{{stroke:var(--acc);stroke-width:2.5px}}",
            "</style>\n</head>\n<body>\n<div class=\"wrap\">\n",
            "<div class=\"top\"><div><h1 style=\"margin:0\">{title}</h1><div style=\"color:var(--muted)\">{lang} v{ver} · {arch} · {lic}</div></div>",
            "<button class=\"btn\" id=\"mode-btn\" type=\"button\">Toggle Light/Dark</button></div>\n",
            "<div class=\"tabs\" role=\"tablist\">",
            "<button class=\"{t0}\" data-tab=\"0\" type=\"button\">1. Overview</button>",
            "<button class=\"{t1}\" data-tab=\"1\" type=\"button\">{walk_lbl}</button>",
            "<button class=\"{t2}\" data-tab=\"2\" type=\"button\">3. Quickstart &amp; Bench</button>",
            "<button class=\"{t3}\" data-tab=\"3\" type=\"button\">4. Readiness</button>",
            "</div>\n",
            "<section class=\"{p0}\" data-panel=\"0\">{diff_banner}<div class=\"svg-box\">{hero}</div><p>{desc}</p><div>{tags}</div></section>\n",
            "<section class=\"{p1}\" data-panel=\"1\">",
            "<div class=\"walk-bar\"><div class=\"walk-nav\">",
            "<button class=\"btn\" id=\"walk-prev\" type=\"button\">&larr; Prev</button>",
            "<button class=\"btn\" id=\"walk-next\" type=\"button\">Next &rarr;</button>",
            "<button class=\"btn\" id=\"walk-all\" type=\"button\">Show All</button>",
            "</div><span class=\"walk-hint\">Use &larr; / &rarr; keys or click any SVG node/cluster</span></div>",
            "<div class=\"step-pills\" id=\"walk-pills\">{step_pills}</div>",
            "<div class=\"svg-box\" id=\"walk-svg\" style=\"margin-top:12px\">{arch_svg}</div>",
            "<div class=\"step-card\" id=\"walk-card\"></div>",
            "</section>\n",
            "<section class=\"{p2}\" data-panel=\"2\"><pre>{install}</pre><div class=\"svg-box\">{bench}</div></section>\n",
            "<section class=\"{p3}\" data-panel=\"3\"><p><strong>Readiness:</strong> {readiness}</p><ul>{notes}</ul></section>\n",
            "</div>\n",
            "<script id=\"walk-data\" type=\"application/json\">{steps_json}</script>\n",
            "<script>",
            "const bs=document.querySelectorAll('[data-tab]'),ps=document.querySelectorAll('[data-panel]');",
            "const steps=JSON.parse(document.getElementById('walk-data').textContent||'[]');",
            "let curTab={default_tab},curStep=0,focusNode=null;",
            "function setTab(s){{curTab=Number(s);bs.forEach(x=>x.classList.toggle('active',x.dataset.tab===String(s)));ps.forEach(p=>p.classList.toggle('hidden',p.dataset.panel!==String(s)));}}",
            "bs.forEach(b=>b.addEventListener('click',()=>setTab(b.dataset.tab)));",
            "document.getElementById('mode-btn').addEventListener('click',()=>{{const h=document.documentElement;h.dataset.theme=h.dataset.theme==='dark'?'light':'dark';}});",
            "function renderStep(stepIdx,nodeName){{",
            "  const svg=document.getElementById('walk-svg');",
            "  const nodes=svg.querySelectorAll('.rv-node'),clusters=svg.querySelectorAll('.rv-cluster'),edges=svg.querySelectorAll('.rv-edge');",
            "  const pills=document.querySelectorAll('[data-walk-step]');",
            "  const card=document.getElementById('walk-card');",
            "  if(stepIdx===null){{",
            "    [...nodes,...clusters,...edges].forEach(el=>{{el.classList.remove('dimmed','active-node');el.classList.add('highlighted');}});",
            "    pills.forEach(p=>p.classList.remove('active'));",
            "    card.className='step-card';",
            "    card.textContent='Showing all '+steps.length+' layers. Click Next, a Step pill, or any SVG node to step through.';",
            "    return;",
            "  }}",
            "  if(!steps.length)return;",
            "  curStep=(stepIdx+steps.length)%steps.length;focusNode=nodeName||null;",
            "  pills.forEach(p=>p.classList.toggle('active',Number(p.dataset.walkStep)===curStep));",
            "  const activeNodes=new Set();",
            "  nodes.forEach(n=>{{const match=focusNode?n.dataset.node===focusNode:Number(n.dataset.step)===curStep;if(match)activeNodes.add(n.dataset.node);n.classList.toggle('dimmed',!match);n.classList.toggle('highlighted',match);n.classList.toggle('active-node',match);}});",
            "  clusters.forEach(c=>{{const match=Number(c.dataset.step)===curStep;c.classList.toggle('dimmed',!match);c.classList.toggle('highlighted',match);}});",
            "  edges.forEach(e=>{{const match=activeNodes.has(e.dataset.from)||activeNodes.has(e.dataset.to);e.classList.toggle('dimmed',!match);e.classList.toggle('highlighted',match);}});",
            "  const st=steps[curStep];card.innerHTML='';",
            "  card.className=st.changed_files.length?'step-card has-changes':'step-card';",
            "  const hd=document.createElement('div');hd.className='step-head';",
            "  const h3=document.createElement('strong');h3.textContent='Step '+(curStep+1)+'/'+steps.length+': '+st.title+(focusNode?' ('+focusNode+')':'');hd.appendChild(h3);",
            "  if(st.changed_files.length){{const b=document.createElement('span');b.className='badge badge-chg';b.textContent='[CHANGED] '+st.changed_files.length+' file(s)';hd.appendChild(b);}}",
            "  else{{const b=document.createElement('span');b.className='badge badge-step';b.textContent=st.nodes.length+' node(s)';hd.appendChild(b);}}",
            "  card.appendChild(hd);",
            "  const role=document.createElement('div');role.style.fontSize='13px';role.textContent=st.role;card.appendChild(role);",
            "  if(st.files.length){{const fl=document.createElement('div');fl.className='file-list';const chSet=new Set(st.changed_files);st.files.forEach(f=>{{const sp=document.createElement('span');const isCh=chSet.has(f);sp.className=isCh?'file-chip chg':'file-chip';sp.textContent=(isCh?'[CHANGED] ':'')+f;fl.appendChild(sp);}});card.appendChild(fl);}}",
            "}}",
            "document.getElementById('walk-prev').addEventListener('click',()=>renderStep(curStep-1,null));",
            "document.getElementById('walk-next').addEventListener('click',()=>renderStep(curStep+1,null));",
            "document.getElementById('walk-all').addEventListener('click',()=>renderStep(null,null));",
            "document.querySelectorAll('[data-walk-step]').forEach(p=>p.addEventListener('click',()=>renderStep(Number(p.dataset.walkStep),null)));",
            "document.querySelectorAll('#walk-svg .rv-node').forEach(n=>n.addEventListener('click',ev=>{{ev.stopPropagation();renderStep(Number(n.dataset.step),n.dataset.node);}}));",
            "document.querySelectorAll('#walk-svg .rv-cluster').forEach(c=>c.addEventListener('click',()=>renderStep(Number(c.dataset.step),null)));",
            "document.addEventListener('keydown',ev=>{{if(curTab!==1)return;if(ev.key==='ArrowRight')renderStep(curStep+1,null);else if(ev.key==='ArrowLeft')renderStep(curStep-1,null);}});",
            "if(steps.length)renderStep(0,null);",
            "</script>\n</body>\n</html>\n"
        ),
        title = escape_html(&meta.name),
        lang = escape_html(&meta.language),
        ver = escape_html(&meta.version),
        arch = escape_html(archetype.label()),
        lic = escape_html(&readiness.license_type),
        t0 = tab_cls(0),
        t1 = tab_cls(1),
        t2 = tab_cls(2),
        t3 = tab_cls(3),
        p0 = panel_cls(0),
        p1 = panel_cls(1),
        p2 = panel_cls(2),
        p3 = panel_cls(3),
        walk_lbl = escape_html(&walk_tab_label),
        diff_banner = diff_banner,
        hero = hero_dark_svg,
        desc = escape_html(&meta.description),
        tags = tags_html,
        step_pills = step_pills_html,
        arch_svg = arch_svg,
        install = escape_html(&clean_install),
        bench = bench_svg,
        readiness = escape_html(&readiness.readiness_summary),
        notes = notes_html,
        steps_json = safe_steps_json,
        default_tab = default_tab,
    )
}

fn build_transformed_readme(
    meta: &ProjectMetadata,
    archetype: Archetype,
    stack_tags: &[String],
    flow_spec: &str,
    out_dir: &str,
    files_with_content: &[(String, String)],
    highlights: &ReadmeHighlights,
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

    let readiness = compute_agent_license_readiness("", files_with_content);
    let license_display =
        if readiness.license_type == "present" || readiness.license_type == "Custom" {
            "Open Source"
        } else {
            readiness.license_type.as_str()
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
    } else if readiness.has_server_json {
        format!(
            "Discovered via [server.json](server.json) and `npx skills add <owner>/{}`.",
            meta.name
        )
    } else {
        format!(
            "Compatible with `npx skills add <owner>/{}` and `.mcp.json`.",
            meta.name
        )
    };

    let mut readiness_badges = Vec::new();
    if readiness.has_agents_md {
        readiness_badges.push("`AGENTS.md`");
    }
    if readiness.has_claude_md {
        readiness_badges.push("`CLAUDE.md`");
    }
    if readiness.has_ai_md {
        readiness_badges.push("`AI.md`");
    }
    if readiness.has_design_md {
        readiness_badges.push("`DESIGN.md`");
    }
    if readiness.has_guides_index {
        readiness_badges.push("`guides/index.json`");
    }
    if readiness.has_server_json {
        readiness_badges.push("`server.json`");
    }
    if readiness.has_mcp_json {
        readiness_badges.push("`.mcp.json`");
    }
    let readiness_note = if readiness_badges.is_empty() {
        "none detected (consider `AGENTS.md`, `AI.md`, `DESIGN.md`, or `server.json`)".to_string()
    } else {
        readiness_badges.join(" · ")
    };

    let tags_line = if stack_tags.is_empty() {
        meta.language.clone()
    } else {
        stack_tags.join(" · ")
    };

    let lead_summary = highlights
        .tagline
        .as_deref()
        .filter(|s| s.len() > meta.description.len().min(20))
        .unwrap_or(&meta.description);

    let extracted_install = if highlights.install_lines.is_empty() {
        meta.install_cmd.clone()
    } else {
        highlights.install_lines.join("\n")
    };

    let extracted_usage = if highlights.usage_lines.is_empty() {
        format!("{} --help", meta.name)
    } else {
        highlights.usage_lines.join("\n")
    };

    let picture_block = render_picture_snippet(&dark_hero, &light_hero, &meta.name);

    let (install_block, usage_block, limitations_block) = match archetype {
        Archetype::Cli => (
            format!("```bash\n{extracted_install}\n```"),
            format!(
                "## Quickstart\n\n```bash\n# Extracted project commands (0 external cloud calls)\n{extracted_usage}\n\n# Auto-generate architecture diagram from repo\nreadme-visual-skill flow --from . --out {arch_svg}\n```"
            ),
            "- **Local-first scope:** Runs deterministically offline without remote API calls.\n- **Platform targets:** Prebuilt binaries target Linux and macOS; build from source for custom targets.".to_string(),
        ),
        Archetype::AgentSkill => (
            format!(
                "```bash\n# Install across Claude Code, Codex, Cursor, OpenCode, and Antigravity\n{}\n```",
                if highlights.install_lines.is_empty() {
                    format!("npx skills add <owner>/{}", meta.name)
                } else {
                    extracted_install.clone()
                }
            ),
            format!(
                "## Skill Workflow & Trigger\n\n- **Archetype:** Agent Skill (`{tags_line}`)\n- **Agent & Spec Readiness:** {readiness_note}\n- **Discovery:** {skill_ref}\n\n```bash\n{extracted_usage}\n```"
            ),
            "- **Deterministic helper boundary:** Companion CLI/MCP tools run locally; model judgment remains with the host coding agent.\n- **Host prerequisites:** Requires a compatible agent harness (Claude Code, Codex, Cursor, or Antigravity).".to_string(),
        ),
        Archetype::McpServer => (
            format!(
                "```bash\n{extracted_install}\n```\n\nAdd to `.mcp.json`:\n\n```json\n{{\n  \"mcpServers\": {{\n    \"{}\": {{ \"command\": \"{}\", \"args\": [\"mcp\"] }}\n  }}\n}}\n```",
                meta.name, meta.name
            ),
            format!(
                "## Exposed MCP Tools\n\n- **Transport:** `stdio` (supports `Content-Length` and newline-delimited JSON-RPC 2.0)\n- **Registry & Agent Readiness:** {readiness_note}\n- **Stack:** `{tags_line}`\n- **Discovery:** {skill_ref}"
            ),
            "- **Transport scope:** Designed for local `stdio` MCP sessions; does not expose an unauthenticated remote HTTP server.\n- **Offline guarantee:** Operates purely on local inputs without uploading workspace data.".to_string(),
        ),
        Archetype::LibrarySdk => (
            format!("```bash\n{extracted_install}\n```"),
            format!(
                "## API Example\n\n- **Archetype:** Library / SDK (`{tags_line}`)\n- **Agent Integration:** {skill_ref}\n\n```text\n// Minimal deterministic call path\nInput -> {} -> Structured Output\n```",
                meta.name
            ),
            "- **API stability:** Pre-1.0 minor releases may refine typed interfaces.\n- **Scope boundary:** Focuses on deterministic core primitives rather than opinionated UI frameworks.".to_string(),
        ),
        Archetype::WebApp => (
            format!("```bash\n{extracted_install}\n```"),
            format!(
                "## Architecture & CSP Guarantees\n\n- **Archetype:** Web App / Browser Studio (`{tags_line}`)\n- **Design & Agent Spec Readiness:** {readiness_note}\n- **Security:** Enforces strict Content-Security-Policy (`connect-src 'self'`; zero remote telemetry).\n- **Agent Integration:** {skill_ref}"
            ),
            "- **Client-side execution:** Runs in browser memory without persistent server-side storage.\n- **Browser support:** Requires modern WebAssembly and ES2020 support.".to_string(),
        ),
        Archetype::Research => (
            format!("```bash\n{extracted_install}\n```"),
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
        lead_summary,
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
    let flow_spec = synthesize_flow_spec(files_with_content, &meta, archetype, &stack_tags);
    let clean_out = out_dir.trim_end_matches('/');
    let highlights = extract_readme_highlights(readme_opt);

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
        hero_dark_svg: hero_dark_svg.clone(),
        hero_light_svg,
        architecture_svg: architecture_svg.clone(),
        bench_card_svg: bench_card_svg.clone(),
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
        &highlights,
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
    let single_line_flow = flow_spec.replace('\n', "; ");
    let recommended_flow_cmd = format!(
        "readme-visual-skill flow --spec \"{}\" --title \"{} — Architecture\" --theme {} --mode dark --out {}/architecture.svg",
        single_line_flow,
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
    if !highlights.install_lines.is_empty() || !highlights.usage_lines.is_empty() {
        notes.push(format!(
            "Preserved {} install and {} usage command(s) from existing README.md.",
            highlights.install_lines.len(),
            highlights.usage_lines.len()
        ));
    }
    if !audit_after.agent_license_readiness.has_agents_md
        && !audit_after.agent_license_readiness.has_ai_md
    {
        notes.push(
            "Consider adding AGENTS.md / AI.md / CLAUDE.md for coding-agent repo orientation."
                .to_string(),
        );
    }
    if archetype == Archetype::WebApp && !audit_after.agent_license_readiness.has_design_md {
        notes.push(
            "Consider adding DESIGN.md for UI design-token & component spec readiness.".to_string(),
        );
    }
    if archetype == Archetype::McpServer && !audit_after.agent_license_readiness.has_server_json {
        notes.push("Consider adding server.json for MCP registry discoverability.".to_string());
    }
    for warn in &audit_after.agent_license_readiness.security_warnings {
        notes.push(format!("Security readiness warning: {warn}"));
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

    let install_snippet = if highlights.install_lines.is_empty() {
        meta.install_cmd.clone()
    } else {
        highlights.install_lines.join("\n")
    };
    let steps = build_explain_steps(&flow_spec, files_with_content, &[], archetype);
    let walkthrough_html = render_walkthrough_html(
        &meta,
        archetype,
        &stack_tags,
        &hero_dark_svg,
        &architecture_svg,
        &bench_card_svg,
        &install_snippet,
        &audit_after.agent_license_readiness,
        &notes,
        &steps,
        &[],
        0,
    );

    TransformResult {
        metadata: meta,
        archetype,
        stack_tags,
        recommended_hero_cmd,
        recommended_flow_spec: flow_spec,
        recommended_flow_cmd,
        recommended_bench_cmd,
        transformed_readme,
        walkthrough_html,
        audit_before,
        audit_after,
        scaffold,
        notes,
    }
}

pub fn explain_project(
    files_with_content: &[(String, String)],
    fallback_name: &str,
    readme_opt: Option<&str>,
    changed_files: &[String],
    theme: Theme,
) -> ExplainResult {
    let mut norm_changed = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in changed_files {
        let clean = raw.trim().trim_start_matches("./").to_string();
        if !clean.is_empty() && seen.insert(clean.clone()) {
            norm_changed.push(clean);
        }
    }

    let meta = inspect_project_files(files_with_content, fallback_name);
    let archetype = classify_archetype(files_with_content, &meta, readme_opt);
    let stack_tags = extract_stack_tags(files_with_content, &meta, readme_opt);
    let flow_spec = synthesize_flow_spec(files_with_content, &meta, archetype, &stack_tags);
    let highlights = extract_readme_highlights(readme_opt);

    let mut metrics = vec![
        format!("{} · v{}", meta.language, meta.version),
        archetype.label().to_string(),
    ];
    if !norm_changed.is_empty() {
        metrics.push(format!("{} changed file(s)", norm_changed.len()));
    } else if meta.license_present {
        metrics.push("OSS License".to_string());
    }
    let eyebrow = Some(format!("{} · EXPLAIN", meta.language.to_ascii_uppercase()));

    let hero_dark_svg = render_hero_svg(&HeroOptions {
        title: meta.name.clone(),
        subtitle: meta.description.clone(),
        metrics,
        theme,
        mode: ColorMode::Dark,
        eyebrow,
    });
    let architecture_svg = render_flow_svg(
        &flow_spec,
        &FlowOptions {
            title: format!("{} — Interactive Architecture", meta.name),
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
        footer: Some("Local-first architectural walkthrough".to_string()),
    })
    .unwrap_or_default();

    let steps = build_explain_steps(&flow_spec, files_with_content, &norm_changed, archetype);
    let impacted_steps: Vec<usize> = steps
        .iter()
        .filter(|s| !s.changed_files.is_empty())
        .map(|s| s.step_index)
        .collect();

    let readiness = compute_agent_license_readiness(readme_opt.unwrap_or(""), files_with_content);
    let install_snippet = if highlights.install_lines.is_empty() {
        meta.install_cmd.clone()
    } else {
        highlights.install_lines.join("\n")
    };
    let summary = if norm_changed.is_empty() {
        format!(
            "Explained {} ({}) across {} architectural step(s).",
            meta.name,
            archetype.as_str(),
            steps.len()
        )
    } else {
        format!(
            "Explained {} ({}): {} architectural step(s), {} changed file(s) impacting {} step(s).",
            meta.name,
            archetype.as_str(),
            steps.len(),
            norm_changed.len(),
            impacted_steps.len()
        )
    };
    let notes = vec![
        summary.clone(),
        format!(
            "Stack tags: {}",
            if stack_tags.is_empty() {
                meta.language.clone()
            } else {
                stack_tags.join(", ")
            }
        ),
    ];

    let walkthrough_html = render_walkthrough_html(
        &meta,
        archetype,
        &stack_tags,
        &hero_dark_svg,
        &architecture_svg,
        &bench_card_svg,
        &install_snippet,
        &readiness,
        &notes,
        &steps,
        &norm_changed,
        1,
    );

    ExplainResult {
        metadata: meta,
        archetype,
        stack_tags,
        flow_spec,
        architecture_svg,
        changed_files: norm_changed,
        impacted_steps,
        steps,
        walkthrough_html,
        summary,
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn explain_path(
    root: &std::path::Path,
    changed_files: &[String],
    theme: Theme,
) -> Result<ExplainResult, String> {
    if !root.exists() {
        return Err(format!("path '{}' does not exist", root.display()));
    }
    let files = crate::scaffold::collect_repo_files_with_content(root);
    let fallback_name = root
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "project".to_string());
    let readme_opt = std::fs::read_to_string(root.join("README.md")).ok();
    Ok(explain_project(
        &files,
        &fallback_name,
        readme_opt.as_deref(),
        changed_files,
        theme,
    ))
}
