use std::io::{self, BufRead, Write};
use std::path::Path;

use readme_visual_core::json::{escape_json_str, parse_json, JsonValue};
use readme_visual_core::{
    audit_readme_with_files, explain_path, explain_project, flow_drawio_from_files,
    flow_drawio_from_path, flow_from_files, flow_from_path, flow_react_from_files,
    flow_react_from_path, icons_from_files, icons_from_path, parse_bench_rows,
    render_bench_card_svg, render_flow_drawio, render_flow_react, render_flow_svg, render_hero_svg,
    render_icon_strip_svg, render_picture_snippet, scaffold_project_from_files, transform_project,
    Archetype, BenchOptions, ColorMode, FlowOptions, HeroOptions, IconsOptions, Theme,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Framing {
    Newline,
    ContentLength,
}

pub fn run_mcp_stdio() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = io::BufReader::new(stdin.lock());
    let mut writer = io::BufWriter::new(stdout.lock());

    while let Some((msg, framing)) = read_message(&mut reader)? {
        if msg.trim().is_empty() {
            continue;
        }
        if let Some(resp) = handle_rpc_message(&msg) {
            write_message(&mut writer, &resp, framing)?;
        }
    }
    Ok(())
}

fn read_message<R: BufRead>(reader: &mut R) -> Result<Option<(String, Framing)>, String> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = strip_header_prefix(trimmed, "Content-Length:") {
            let len: usize = rest
                .trim()
                .parse()
                .map_err(|_| "invalid Content-Length header".to_string())?;
            loop {
                let mut h = String::new();
                let hn = reader.read_line(&mut h).map_err(|e| e.to_string())?;
                if hn == 0 || h.trim().is_empty() {
                    break;
                }
            }
            let mut buf = vec![0u8; len];
            reader.read_exact(&mut buf).map_err(|e| e.to_string())?;
            let body = String::from_utf8(buf).map_err(|e| e.to_string())?;
            return Ok(Some((body, Framing::ContentLength)));
        }
        return Ok(Some((trimmed.to_string(), Framing::Newline)));
    }
}

fn strip_header_prefix<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    if line.len() >= prefix.len() && line[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&line[prefix.len()..])
    } else {
        None
    }
}

fn write_message<W: Write>(writer: &mut W, body: &str, framing: Framing) -> Result<(), String> {
    match framing {
        Framing::ContentLength => {
            write!(writer, "Content-Length: {}\r\n\r\n{}", body.len(), body)
                .map_err(|e| e.to_string())?;
        }
        Framing::Newline => {
            writeln!(writer, "{body}").map_err(|e| e.to_string())?;
        }
    }
    writer.flush().map_err(|e| e.to_string())
}

pub fn handle_rpc_message(raw: &str) -> Option<String> {
    let val = match parse_json(raw) {
        Ok(v) => v,
        Err(e) => {
            return Some(rpc_error("null", -32700, &format!("Parse error: {e}")));
        }
    };

    let id_str = match val.get("id") {
        Some(JsonValue::Number(n)) => format!("{}", *n as i64),
        Some(JsonValue::String(s)) => escape_json_str(s),
        _ => "null".to_string(),
    };
    let is_notification = val.get("id").is_none() || matches!(val.get("id"), Some(JsonValue::Null));

    let method = val.get_str("method").unwrap_or("");
    if is_notification && method.starts_with("notifications/") {
        return None;
    }

    match method {
        "initialize" => {
            let client_ver = val
                .get("params")
                .and_then(|p| p.get_str("protocolVersion"))
                .unwrap_or("2024-11-05");
            let negotiated = match client_ver {
                "2025-11-25" | "2025-06-18" | "2025-03-26" | "2024-11-05" => client_ver,
                _ => "2025-11-25",
            };
            Some(format!(
                concat!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{",
                    "\"protocolVersion\":{},",
                    "\"capabilities\":{{\"tools\":{{}}}},",
                    "\"serverInfo\":{{\"name\":\"readme-visual-skill\",\"version\":\"{}\"}}",
                    "}}}}"
                ),
                id_str,
                escape_json_str(negotiated),
                env!("CARGO_PKG_VERSION")
            ))
        }
        "ping" => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{}}}}",
            id_str
        )),
        "tools/list" => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[{}]}}}}",
            id_str,
            tools_schema()
        )),
        "tools/call" => {
            let params = val.get("params");
            let tool_name = params.and_then(|p| p.get_str("name")).unwrap_or("");
            let args = params.and_then(|p| p.get("arguments"));
            Some(call_tool(&id_str, tool_name, args))
        }
        _ => {
            if is_notification {
                None
            } else {
                Some(rpc_error(&id_str, -32601, "Method not found"))
            }
        }
    }
}

fn tools_schema() -> &'static str {
    concat!(
        r#"{"name":"audit_readme","description":"Score a README.md (0-100) across 10 visual & anti-slop checks plus Agent, Design, Security & License Readiness diagnostics (AGENTS.md, CLAUDE.md, AI.md, DESIGN.md, guides/index.json, .claude-plugin, .mcp.json, server.json, .vscode/tasks.json safety, SKILL.md, MIT/Apache-2.0/MITNC-1.0).","inputSchema":{"type":"object","properties":{"readme":{"type":"string","description":"Raw README.md markdown content"},"repo_files":{"type":"array","items":{"type":"string"},"description":"Optional list of relative repository file paths for local link checking"},"files":{"type":"array","items":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]},"description":"Optional list of {path, content} repository files (e.g. LICENSE, AGENTS.md, AI.md, DESIGN.md, guides/index.json, server.json)"}},"required":["readme"]}},"#,
        r#"{"name":"generate_hero_svg","description":"Generate crisp 1200x400 dark/light hero banner SVGs and adaptive <picture> Markdown.","inputSchema":{"type":"object","properties":{"title":{"type":"string","description":"Project or feature title"},"subtitle":{"type":"string","description":"1-line metric-led subtitle"},"metrics":{"type":"array","items":{"type":"string"},"description":"Up to 4 metric pill labels"},"theme":{"type":"string","description":"swiss | obsidian | editorial | terminal"},"mode":{"type":"string","description":"dark | light | both"}},"required":["title"]}},"#,
        r#"{"name":"generate_flow_svg","description":"Generate balanced dark/light architecture flow SVGs, editable .drawio mxfile XML, or interactive React TSX (ArchitectureFlow.tsx) with 58 brand vector icons and [group:Label] cluster containers from a pipeline spec OR zero-DSL repo scan (repo_path / files).","inputSchema":{"type":"object","properties":{"spec":{"type":"string","description":"Optional pipeline spec (A -> B -> C, fan-out A -> B, C, labeled edges A -[parse]-> B, brand tags Node [rust], cluster groups [group:Edge])"},"repo_path":{"type":"string","description":"Optional local repository directory path to auto-scan and synthesize a clustered architecture diagram"},"files":{"type":"array","items":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]},"description":"Optional list of {path, content} manifests for zero-DSL synthesis"},"title":{"type":"string","description":"Diagram title"},"theme":{"type":"string","description":"swiss | obsidian | editorial | terminal"},"mode":{"type":"string","description":"dark | light"},"format":{"type":"string","description":"svg (default) | drawio | react"}}}},"#,
        r#"{"name":"generate_icon_strip_svg","description":"Generate an offline adaptive dark/light SVG tech-stack icon strip from a comma-separated list (e.g. rust,hono,drizzle,typst) or repo_path across 58 vector brand icons.","inputSchema":{"type":"object","properties":{"items":{"type":"array","items":{"type":"string"},"description":"Optional list of icon ecosystem tokens (e.g. rust, hono, drizzle, typst, aseprite, trino)"},"repo_path":{"type":"string","description":"Optional local repository path to auto-detect stack icons"},"files":{"type":"array","items":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]},"description":"Optional {path, content} files for auto-detecting stack icons"},"title":{"type":"string","description":"Optional header title"},"per_row":{"type":"integer","description":"Icons per row (default 8)"},"theme":{"type":"string","description":"swiss | obsidian | editorial | terminal"},"mode":{"type":"string","description":"dark | light | both"}}}}"#,
        r#"{"name":"generate_bench_card","description":"Generate horizontal bar comparison SVG card with auto-scaling, speedup pills, and methodology footer.","inputSchema":{"type":"object","properties":{"title":{"type":"string","description":"Benchmark card title"},"metric":{"type":"string","description":"Metric label (e.g. Latency (ms))"},"rows":{"type":"string","description":"Comma-separated rows formatted as name:value:unit"},"theme":{"type":"string","description":"swiss | obsidian | editorial | terminal"},"mode":{"type":"string","description":"dark | light"}},"required":["title","metric","rows"]}},"#,
        r#"{"name":"scaffold_visual_kit","description":"Auto-inspect project metadata files (Cargo.toml, package.json, go.mod, pyproject.toml, SKILL.md, LICENSE) and generate a complete visual kit (hero-dark.svg, hero-light.svg, architecture.svg, bench-card.svg, and copy-paste Markdown).","inputSchema":{"type":"object","properties":{"project_name":{"type":"string","description":"Fallback project name"},"files":{"type":"array","items":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]},"description":"List of {path, content} project manifest files"},"readme":{"type":"string","description":"Optional existing README.md to audit"},"theme":{"type":"string","description":"swiss | obsidian | editorial | terminal"},"out_dir":{"type":"string","description":"Output directory prefix (default docs)"}},"required":["project_name"]}},"#,
        r#"{"name":"transform_readme","description":"Inspect repo manifests (Cargo.toml, go.mod, package.json, pyproject.toml, SKILL.md, .mcp.json, server.json, AGENTS.md, CLAUDE.md, AI.md, DESIGN.md, guides/index.json, LICENSE), classify into 6 archetypes, extract real commands, and return an outcome-first README blueprint + walkthrough_html + clustered SVGs.","inputSchema":{"type":"object","properties":{"project_name":{"type":"string","description":"Fallback project name"},"files":{"type":"array","items":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]},"description":"List of {path, content} project files"},"readme":{"type":"string","description":"Optional existing README.md to audit and extract commands from"},"archetype":{"type":"string","description":"Optional override: auto | cli | agent-skill | mcp-server | library-sdk | web-app | research"},"theme":{"type":"string","description":"swiss | obsidian | editorial | terminal"},"out_dir":{"type":"string","description":"Output directory prefix (default docs)"}}}},"#,
        r#"{"name":"explain_repo","description":"Generate a step-by-step interactive architectural walkthrough and git-diff impact report (JSON steps, [CHANGED] file mapping, annotated SVG, and self-contained strict-CSP walkthrough_html).","inputSchema":{"type":"object","properties":{"project_name":{"type":"string","description":"Fallback project name"},"repo_path":{"type":"string","description":"Optional local repository directory path"},"files":{"type":"array","items":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]},"description":"Optional list of {path, content} project files"},"readme":{"type":"string","description":"Optional README.md content"},"changed_files":{"type":"array","items":{"type":"string"},"description":"Optional list of changed file paths (e.g. from git diff --name-only)"},"theme":{"type":"string","description":"swiss | obsidian | editorial | terminal"}}}}"#
    )
}

fn parse_theme_arg(args: Option<&JsonValue>) -> Result<Theme, String> {
    match args.and_then(|a| a.get_str("theme")) {
        Some(s) if !s.trim().is_empty() => Theme::parse(s),
        _ => Ok(Theme::Swiss),
    }
}

fn parse_mode_arg(args: Option<&JsonValue>) -> Result<ColorMode, String> {
    match args.and_then(|a| a.get_str("mode")) {
        Some(s) if !s.trim().is_empty() => ColorMode::parse(s),
        _ => Ok(ColorMode::Dark),
    }
}

fn parse_files_arg(args: Option<&JsonValue>) -> Vec<(String, String)> {
    args.and_then(|a| a.get("files"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let p = item.get_str("path")?.to_string();
                    let c = item.get_str("content").unwrap_or("").to_string();
                    Some((p, c))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn call_tool(id_str: &str, name: &str, args: Option<&JsonValue>) -> String {
    match name {
        "audit_readme" => {
            let readme = args.and_then(|a| a.get_str("readme")).unwrap_or("");
            let mut files_with_content = parse_files_arg(args);
            if files_with_content.is_empty() {
                files_with_content = args
                    .and_then(|a| a.get("repo_files"))
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|x| x.as_str().map(|s| (s.to_string(), String::new())))
                            .collect()
                    })
                    .unwrap_or_default();
            }
            let rep = audit_readme_with_files(readme, &files_with_content);
            tool_ok(id_str, &rep.to_json())
        }
        "generate_hero_svg" => {
            let title = args.and_then(|a| a.get_str("title")).unwrap_or("Project");
            let subtitle = args
                .and_then(|a| a.get_str("subtitle"))
                .unwrap_or("Zero-dependency local-first utility");
            let metrics: Vec<String> = args
                .and_then(|a| a.get("metrics"))
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_else(|| vec!["<1 MB binary".to_string(), "MIT License".to_string()]);
            let theme = match parse_theme_arg(args) {
                Ok(t) => t,
                Err(e) => return tool_err(id_str, &e),
            };
            let mode_str = args
                .and_then(|a| a.get_str("mode"))
                .unwrap_or("dark")
                .to_ascii_lowercase();
            if mode_str == "both" {
                let dark = render_hero_svg(&HeroOptions {
                    title: title.to_string(),
                    subtitle: subtitle.to_string(),
                    metrics: metrics.clone(),
                    theme,
                    mode: ColorMode::Dark,
                    eyebrow: None,
                });
                let light = render_hero_svg(&HeroOptions {
                    title: title.to_string(),
                    subtitle: subtitle.to_string(),
                    metrics,
                    theme,
                    mode: ColorMode::Light,
                    eyebrow: None,
                });
                let picture =
                    render_picture_snippet("docs/hero-dark.svg", "docs/hero-light.svg", title);
                let out = format!(
                    "{{\"dark_svg\":{},\"light_svg\":{},\"picture_markdown\":{}}}",
                    escape_json_str(&dark),
                    escape_json_str(&light),
                    escape_json_str(&picture)
                );
                tool_ok(id_str, &out)
            } else {
                let mode = match ColorMode::parse(&mode_str) {
                    Ok(m) => m,
                    Err(e) => return tool_err(id_str, &e),
                };
                let svg = render_hero_svg(&HeroOptions {
                    title: title.to_string(),
                    subtitle: subtitle.to_string(),
                    metrics,
                    theme,
                    mode,
                    eyebrow: None,
                });
                tool_ok(id_str, &svg)
            }
        }
        "generate_flow_svg" => {
            let spec = args.and_then(|a| a.get_str("spec")).unwrap_or("").trim();
            let repo_path = args
                .and_then(|a| a.get_str("repo_path"))
                .unwrap_or("")
                .trim();
            let files = parse_files_arg(args);
            let title = args
                .and_then(|a| a.get_str("title"))
                .unwrap_or("System Architecture");
            let theme = match parse_theme_arg(args) {
                Ok(t) => t,
                Err(e) => return tool_err(id_str, &e),
            };
            let mode = match parse_mode_arg(args) {
                Ok(m) => m,
                Err(e) => return tool_err(id_str, &e),
            };
            let format = args
                .and_then(|a| a.get_str("format"))
                .unwrap_or("svg")
                .trim()
                .to_ascii_lowercase();
            let opts = FlowOptions {
                title: title.to_string(),
                theme,
                mode,
            };
            let res = match format.as_str() {
                "svg" | "" => {
                    if !spec.is_empty() {
                        render_flow_svg(spec, &opts)
                    } else if !repo_path.is_empty() {
                        flow_from_path(Path::new(repo_path), &opts)
                    } else if !files.is_empty() {
                        flow_from_files(&files, "project", &opts)
                    } else {
                        Err("provide 'spec', 'repo_path', or 'files'".to_string())
                    }
                }
                "drawio" | "mxfile" => {
                    if !spec.is_empty() {
                        render_flow_drawio(spec, &opts)
                    } else if !repo_path.is_empty() {
                        flow_drawio_from_path(Path::new(repo_path), &opts)
                    } else if !files.is_empty() {
                        flow_drawio_from_files(&files, "project", &opts)
                    } else {
                        Err("provide 'spec', 'repo_path', or 'files'".to_string())
                    }
                }
                "react" | "tsx" => {
                    if !spec.is_empty() {
                        render_flow_react(spec, &opts)
                    } else if !repo_path.is_empty() {
                        flow_react_from_path(Path::new(repo_path), &opts)
                    } else if !files.is_empty() {
                        flow_react_from_files(&files, "project", &opts)
                    } else {
                        Err("provide 'spec', 'repo_path', or 'files'".to_string())
                    }
                }
                other => Err(format!(
                    "unsupported format '{other}' (expected svg|drawio|react)"
                )),
            };
            match res {
                Ok(out) => tool_ok(id_str, &out),
                Err(e) => tool_err(id_str, &e),
            }
        }
        "generate_icon_strip_svg" => {
            let repo_path = args
                .and_then(|a| a.get_str("repo_path"))
                .unwrap_or("")
                .trim();
            let files = parse_files_arg(args);
            let title = args
                .and_then(|a| a.get_str("title"))
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let theme = match parse_theme_arg(args) {
                Ok(t) => t,
                Err(e) => return tool_err(id_str, &e),
            };
            let per_row = args.and_then(|a| a.get_u64("per_row")).unwrap_or(8) as usize;
            let items: Vec<String> = match args.and_then(|a| a.get("items")) {
                Some(JsonValue::Array(arr)) => arr
                    .iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect(),
                Some(JsonValue::String(s)) => s
                    .split([',', '\n', ' '])
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect(),
                _ => Vec::new(),
            };
            let mode_str = args
                .and_then(|a| a.get_str("mode"))
                .unwrap_or("dark")
                .to_ascii_lowercase();
            let render_mode = |m: ColorMode| -> Result<String, String> {
                let opts = IconsOptions {
                    title: title.clone(),
                    items: items.clone(),
                    theme,
                    mode: m,
                    per_row,
                };
                if !items.is_empty() {
                    render_icon_strip_svg(&opts)
                } else if !repo_path.is_empty() {
                    icons_from_path(Path::new(repo_path), &opts)
                } else if !files.is_empty() {
                    icons_from_files(&files, "project", &opts)
                } else {
                    Err("provide 'items', 'repo_path', or 'files'".to_string())
                }
            };
            if mode_str == "both" {
                let dark = match render_mode(ColorMode::Dark) {
                    Ok(s) => s,
                    Err(e) => return tool_err(id_str, &e),
                };
                let light = match render_mode(ColorMode::Light) {
                    Ok(s) => s,
                    Err(e) => return tool_err(id_str, &e),
                };
                let pic = render_picture_snippet(
                    "docs/icons-dark.svg",
                    "docs/icons-light.svg",
                    title.as_deref().unwrap_or("Tech Stack Icons"),
                );
                let out = format!(
                    "{{\"dark_svg\":{},\"light_svg\":{},\"picture_markdown\":{}}}",
                    escape_json_str(&dark),
                    escape_json_str(&light),
                    escape_json_str(&pic)
                );
                tool_ok(id_str, &out)
            } else {
                let m = match ColorMode::parse(&mode_str) {
                    Ok(m) => m,
                    Err(e) => return tool_err(id_str, &e),
                };
                match render_mode(m) {
                    Ok(svg) => tool_ok(id_str, &svg),
                    Err(e) => tool_err(id_str, &e),
                }
            }
        }
        "generate_bench_card" => {
            let title = args
                .and_then(|a| a.get_str("title"))
                .unwrap_or("Benchmark Comparison");
            let metric = args
                .and_then(|a| a.get_str("metric"))
                .unwrap_or("Latency (ms)");
            let rows_raw = args.and_then(|a| a.get_str("rows")).unwrap_or("");
            let theme = match parse_theme_arg(args) {
                Ok(t) => t,
                Err(e) => return tool_err(id_str, &e),
            };
            let mode = match parse_mode_arg(args) {
                Ok(m) => m,
                Err(e) => return tool_err(id_str, &e),
            };
            let rows = match parse_bench_rows(rows_raw) {
                Ok(r) => r,
                Err(e) => return tool_err(id_str, &e),
            };
            match render_bench_card_svg(&BenchOptions {
                title: title.to_string(),
                metric_label: metric.to_string(),
                rows,
                theme,
                mode,
                footer: None,
            }) {
                Ok(svg) => tool_ok(id_str, &svg),
                Err(e) => tool_err(id_str, &e),
            }
        }
        "scaffold_visual_kit" => {
            let project_name = args
                .and_then(|a| a.get_str("project_name"))
                .unwrap_or("my-project");
            let theme = match parse_theme_arg(args) {
                Ok(t) => t,
                Err(e) => return tool_err(id_str, &e),
            };
            let out_dir = args.and_then(|a| a.get_str("out_dir")).unwrap_or("docs");
            let readme = args.and_then(|a| a.get_str("readme"));
            let files = parse_files_arg(args);
            let bundle = scaffold_project_from_files(&files, project_name, readme, theme, out_dir);
            tool_ok(id_str, &bundle.to_json())
        }
        "transform_readme" => {
            let project_name = args
                .and_then(|a| a.get_str("project_name"))
                .unwrap_or("my-project");
            let theme = match parse_theme_arg(args) {
                Ok(t) => t,
                Err(e) => return tool_err(id_str, &e),
            };
            let archetype = match args.and_then(|a| a.get_str("archetype")) {
                Some(s) if !s.trim().is_empty() && !s.eq_ignore_ascii_case("auto") => {
                    match Archetype::parse(s) {
                        Ok(a) => Some(a),
                        Err(e) => return tool_err(id_str, &e),
                    }
                }
                _ => None,
            };
            let out_dir = args.and_then(|a| a.get_str("out_dir")).unwrap_or("docs");
            let readme = args.and_then(|a| a.get_str("readme"));
            let files = parse_files_arg(args);
            let res = transform_project(&files, project_name, readme, archetype, theme, out_dir);
            tool_ok(id_str, &res.to_json())
        }
        "explain_repo" => {
            let project_name = args
                .and_then(|a| a.get_str("project_name"))
                .unwrap_or("my-project");
            let repo_path = args
                .and_then(|a| a.get_str("repo_path"))
                .unwrap_or("")
                .trim();
            let theme = match args.and_then(|a| a.get_str("theme")) {
                Some(s) if !s.trim().is_empty() => match Theme::parse(s) {
                    Ok(t) => t,
                    Err(e) => return tool_err(id_str, &e),
                },
                _ => Theme::Obsidian,
            };
            let changed_files: Vec<String> = match args.and_then(|a| a.get("changed_files")) {
                Some(JsonValue::Array(arr)) => arr
                    .iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect(),
                Some(JsonValue::String(s)) => s
                    .split([',', '\n'])
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect(),
                _ => Vec::new(),
            };
            let files = parse_files_arg(args);
            if !repo_path.is_empty() && files.is_empty() {
                match explain_path(Path::new(repo_path), &changed_files, theme) {
                    Ok(res) => tool_ok(id_str, &res.to_json()),
                    Err(e) => tool_err(id_str, &e),
                }
            } else {
                let readme = args.and_then(|a| a.get_str("readme"));
                let res = explain_project(&files, project_name, readme, &changed_files, theme);
                tool_ok(id_str, &res.to_json())
            }
        }
        _ => rpc_error(id_str, -32602, &format!("Unknown tool: {name}")),
    }
}

fn tool_ok(id_str: &str, text: &str) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":false}}}}",
        id_str,
        escape_json_str(text)
    )
}

fn tool_err(id_str: &str, err: &str) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":true}}}}",
        id_str,
        escape_json_str(err)
    )
}

fn rpc_error(id_str: &str, code: i32, msg: &str) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":{},\"message\":{}}}}}",
        id_str,
        code,
        escape_json_str(msg)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_list_and_all_7_tools_work() {
        let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        let resp = handle_rpc_message(init).unwrap();
        assert!(resp.contains("\"readme-visual-skill\""));

        let list = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
        let list_resp = handle_rpc_message(list).unwrap();
        for tool in [
            "audit_readme",
            "generate_hero_svg",
            "generate_flow_svg",
            "generate_icon_strip_svg",
            "generate_bench_card",
            "scaffold_visual_kit",
            "transform_readme",
            "explain_repo",
        ] {
            assert!(list_resp.contains(tool), "missing tool {tool}");
        }

        let call_audit = r##"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"audit_readme","arguments":{"readme":"# Demo\n","files":[{"path":"AGENTS.md","content":"# Agents"},{"path":"AI.md","content":"# AI"},{"path":"DESIGN.md","content":"# Design"},{"path":"server.json","content":"{}"},{"path":"gemini-extension.json","content":"{}"},{"path":"readme.spec.json","content":"{}"},{"path":"LICENSE","content":"MIT License"}]}}}"##;
        let audit_resp = handle_rpc_message(call_audit).unwrap();
        assert!(audit_resp.contains("\"isError\":false"));
        assert!(audit_resp.contains("score"));
        assert!(audit_resp.contains("agent_license_readiness"));
        assert!(audit_resp.contains("has_ai_md"));
        assert!(audit_resp.contains("has_design_md"));
        assert!(audit_resp.contains("has_server_json"));
        assert!(audit_resp.contains("has_gemini_extension"));
        assert!(audit_resp.contains("has_readme_spec"));

        let call_hero = r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"generate_hero_svg","arguments":{"title":"Demo","theme":"obsidian","mode":"dark"}}}"#;
        let hero_resp = handle_rpc_message(call_hero).unwrap();
        assert!(hero_resp.contains("<svg "));

        let call_flow_files = r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"generate_flow_svg","arguments":{"files":[{"path":"next.config.ts","content":""},{"path":"drizzle.config.ts","content":""},{"path":"package.json","content":"{\"name\":\"acme\",\"dependencies\":{\"next\":\"15.0.0\",\"drizzle-orm\":\"0.38.0\",\"@neondatabase/serverless\":\"0.10.0\",\"@clerk/nextjs\":\"6.0.0\"}}"},{"path":"vercel.json","content":"{}"}]}}}"#;
        let flow_resp = handle_rpc_message(call_flow_files).unwrap();
        assert!(flow_resp.contains("\"isError\":false"));
        assert!(flow_resp.contains(">NX</text>"));
        assert!(flow_resp.contains(">DZ</text>"));
        assert!(flow_resp.contains(">NE</text>"));

        let call_flow_drawio = r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"generate_flow_svg","arguments":{"spec":"API [hono] -> Jobs [inngest]","format":"drawio"}}}"#;
        let drawio_resp = handle_rpc_message(call_flow_drawio).unwrap();
        assert!(drawio_resp.contains("\"isError\":false"));
        assert!(drawio_resp.contains("<mxfile "));
        assert!(drawio_resp.contains("[HN] API"));

        let call_flow_react = r#"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"generate_flow_svg","arguments":{"spec":"Docs [typst] -> Query [trino]","format":"react"}}}"#;
        let react_resp = handle_rpc_message(call_flow_react).unwrap();
        assert!(react_resp.contains("\"isError\":false"));
        assert!(react_resp.contains("export function ArchitectureFlow()"));

        let call_icons = r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"generate_icon_strip_svg","arguments":{"items":["rust","typst","aseprite","trino"],"mode":"both"}}}"#;
        let icons_resp = handle_rpc_message(call_icons).unwrap();
        assert!(icons_resp.contains("\"isError\":false"));
        assert!(icons_resp.contains("picture_markdown"));
        assert!(icons_resp.contains("Typst"));

        let call_transform = r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"transform_readme","arguments":{"project_name":"demo-mcp","files":[{"path":"go.mod","content":"module github.com/sagox/demo-mcp\n"},{"path":".mcp.json","content":"{}"}]}}}"#;
        let tf_resp = handle_rpc_message(call_transform).unwrap();
        assert!(tf_resp.contains("\"isError\":false"));
        assert!(tf_resp.contains("mcp-server"));

        let call_explain = r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"explain_repo","arguments":{"project_name":"hono-kit","files":[{"path":"package.json","content":"{\"name\":\"hono-kit\",\"dependencies\":{\"hono\":\"4.7.0\",\"inngest\":\"3.25.0\"}}"},{"path":"db/schema.sql","content":"CREATE TABLE x(id int);"}],"changed_files":["db/schema.sql"]}}}"#;
        let ex_resp = handle_rpc_message(call_explain).unwrap();
        assert!(ex_resp.contains("\"isError\":false"));
        assert!(ex_resp.contains("walkthrough_html"));
        assert!(ex_resp.contains("db/schema.sql"));
    }

    #[test]
    fn mcp_dual_framing_supports_newline_and_content_length() {
        let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
        let framed = format!("Content-Length: {}\r\n\r\n{}\n{}", body.len(), body, body);
        let mut cursor = io::Cursor::new(framed.as_bytes());
        let (msg1, f1) = read_message(&mut cursor).unwrap().unwrap();
        assert_eq!(f1, Framing::ContentLength);
        assert_eq!(msg1, body);
        let (msg2, f2) = read_message(&mut cursor).unwrap().unwrap();
        assert_eq!(f2, Framing::Newline);
        assert_eq!(msg2, body);

        let mut out = Vec::new();
        write_message(&mut out, body, Framing::ContentLength).unwrap();
        let written = String::from_utf8(out).unwrap();
        assert!(written.starts_with("Content-Length:"));
    }
}
