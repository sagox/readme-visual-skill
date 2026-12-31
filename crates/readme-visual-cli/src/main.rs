mod mcp;

use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process;

use readme_visual_core::{
    audit_readme_with_files, collect_repo_files_with_content, explain_path, flow_drawio_from_path,
    flow_from_path, flow_react_from_path, icons_from_path, inspect_project_files, parse_bench_rows,
    render_bench_card_svg, render_flow_drawio, render_flow_react, render_flow_svg, render_hero_svg,
    render_icon_strip_svg, render_picture_snippet, scaffold_project_from_files, transform_project,
    Archetype, AuditReport, BenchOptions, ColorMode, FlowOptions, HeroOptions, IconsOptions, Theme,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FlowFormat {
    Svg,
    Drawio,
    React,
}

impl FlowFormat {
    fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "svg" => Ok(FlowFormat::Svg),
            "drawio" | "mxfile" => Ok(FlowFormat::Drawio),
            "react" | "tsx" => Ok(FlowFormat::React),
            other => Err(format!(
                "unsupported flow format '{other}' (expected svg|drawio|react)"
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModeArg {
    Dark,
    Light,
    Both,
}

impl ModeArg {
    fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => Ok(ModeArg::Dark),
            "light" => Ok(ModeArg::Light),
            "both" => Ok(ModeArg::Both),
            other => Err(format!("unknown mode '{other}' (expected dark|light|both)")),
        }
    }
}

fn print_help() {
    println!(
        "readme-visual-skill {} — Zero-dependency README visual auditor & dark/light SVG kit\n\n\
         USAGE:\n  \
           readme-visual-skill audit [PATH|-] [--format text|json] [--min-score N] [--strict]\n  \
           readme-visual-skill hero --title STR [--subtitle STR] [--metrics A,B,C] [--theme swiss|obsidian|editorial|terminal] [--mode dark|light|both] [--out PATH] [--picture]\n  \
           readme-visual-skill flow [--spec STR | --from DIR | --file PATH | -] [--title STR] [--theme ...] [--mode dark|light|both] [--format svg|drawio|react] [--out PATH]\n  \
           readme-visual-skill icons [--list A,B,C | --from DIR] [--title STR] [--per-row N] [--theme ...] [--mode dark|light|both] [--out PATH] [--picture]\n  \
           readme-visual-skill bench-card --title STR --metric STR --rows \"name:val:unit,...\" [--theme ...] [--mode dark|light|both] [--out PATH] [--footer STR]\n  \
           readme-visual-skill scaffold [PATH] [--theme ...] [--out docs] [--write] [--format text|json]\n  \
           readme-visual-skill transform [PATH] [--archetype cli|agent-skill|mcp-server|library-sdk|web-app|research] [--theme ...] [--write] [--in-place] [--html] [--out docs] [--format text|json]\n  \
           readme-visual-skill explain [PATH] [--diff REF] [--changed-files A,B,C] [--theme ...] [--out PATH] [--format text|json]\n  \
           readme-visual-skill mcp\n  \
           readme-visual-skill completion <bash|zsh|fish>\n\n\
         EXIT CODES:\n  \
           0  Success / audit threshold met\n  \
           1  Invalid arguments or I/O error\n  \
           2  Audit score below --min-score / --strict gate",
        env!("CARGO_PKG_VERSION")
    );
}

fn parse_format(s: &str) -> Result<OutputFormat, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "text" | "txt" => Ok(OutputFormat::Text),
        "json" => Ok(OutputFormat::Json),
        other => Err(format!("unsupported format '{other}' (expected text|json)")),
    }
}

fn render_audit_text(rep: &AuditReport) -> String {
    let mut out = String::new();
    out.push_str(&format!("{}\n", rep.summary));
    out.push_str(&format!(
        "Lines: {} | Emojis: {} | ASCII-art lines: {} | Broken local links: {}\n",
        rep.line_count,
        rep.emoji_count,
        rep.ascii_art_lines.len(),
        rep.broken_links.len()
    ));
    out.push_str(&format!(
        "Agent & License Readiness: {}\n\n",
        rep.agent_license_readiness.readiness_summary
    ));
    for f in &rep.findings {
        let status = if f.passed { "PASS" } else { "FAIL" };
        let line_info = f.line.map(|l| format!(" (line {l})")).unwrap_or_default();
        out.push_str(&format!(
            "  [{status}] {}/{} {} [{}]{line_info}: {}\n",
            f.points, f.max_points, f.title, f.check_id, f.detail
        ));
        if !f.passed {
            if let Some(fix) = &f.fix_snippet {
                let first_line = fix.lines().next().unwrap_or("");
                out.push_str(&format!("         fix: {first_line}\n"));
            }
        }
    }
    out
}

fn run_audit(args: &[String]) -> Result<i32, String> {
    let mut path: Option<String> = None;
    let mut format = OutputFormat::Text;
    let mut min_score: Option<u32> = None;
    let mut strict = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" | "-f" => {
                i += 1;
                let v = args.get(i).ok_or("--format requires a value")?;
                format = parse_format(v)?;
            }
            "--min-score" => {
                i += 1;
                let v = args.get(i).ok_or("--min-score requires a number")?;
                min_score = Some(
                    v.parse()
                        .map_err(|_| format!("invalid --min-score '{v}'"))?,
                );
            }
            "--strict" => strict = true,
            "--help" | "-h" => {
                print_help();
                return Ok(0);
            }
            arg if arg.starts_with('-') && arg != "-" => {
                return Err(format!("unknown flag '{arg}'"))
            }
            arg => {
                if path.is_some() {
                    return Err(format!("unexpected positional argument '{arg}'"));
                }
                path = Some(arg.to_string());
            }
        }
        i += 1;
    }

    let (readme_text, files_with_content) = match path.as_deref() {
        Some("-") => {
            let mut buf = String::new();
            io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("failed to read stdin: {e}"))?;
            (buf, Vec::new())
        }
        Some(p) => {
            let pb = Path::new(p);
            if pb.is_dir() {
                let readme_path = pb.join("README.md");
                let text = fs::read_to_string(&readme_path)
                    .map_err(|e| format!("failed to read '{}': {e}", readme_path.display()))?;
                (text, collect_repo_files_with_content(pb))
            } else {
                let text =
                    fs::read_to_string(pb).map_err(|e| format!("failed to read '{p}': {e}"))?;
                let parent = pb
                    .parent()
                    .filter(|d| !d.as_os_str().is_empty())
                    .unwrap_or_else(|| Path::new("."));
                (text, collect_repo_files_with_content(parent))
            }
        }
        None => {
            if !io::stdin().is_terminal() && !Path::new("README.md").exists() {
                let mut buf = String::new();
                io::stdin()
                    .read_to_string(&mut buf)
                    .map_err(|e| format!("failed to read stdin: {e}"))?;
                (buf, Vec::new())
            } else {
                let pb = Path::new("README.md");
                let text = fs::read_to_string(pb)
                    .map_err(|e| format!("failed to read 'README.md': {e}"))?;
                (text, collect_repo_files_with_content(Path::new(".")))
            }
        }
    };

    let rep = audit_readme_with_files(&readme_text, &files_with_content);
    match format {
        OutputFormat::Text => print!("{}", render_audit_text(&rep)),
        OutputFormat::Json => println!("{}", rep.to_json()),
    }

    let threshold = if strict {
        min_score.unwrap_or(80)
    } else {
        min_score.unwrap_or(0)
    };
    if (strict || min_score.is_some()) && rep.score < threshold {
        Ok(2)
    } else {
        Ok(0)
    }
}

fn write_svg_output(
    out_arg: Option<&str>,
    default_stem: &str,
    mode: ModeArg,
    dark_svg: Option<&str>,
    light_svg: Option<&str>,
    alt: &str,
    print_picture: bool,
) -> Result<(), String> {
    match out_arg {
        Some(raw_out) => {
            let out_path = Path::new(raw_out);
            match mode {
                ModeArg::Dark => {
                    let target =
                        resolve_single_svg_path(out_path, &format!("{default_stem}-dark.svg"));
                    ensure_parent(&target)?;
                    fs::write(&target, dark_svg.unwrap_or(""))
                        .map_err(|e| format!("failed to write '{}': {e}", target.display()))?;
                    if print_picture {
                        println!(
                            "{}",
                            render_picture_snippet(
                                &target.to_string_lossy(),
                                &target.to_string_lossy(),
                                alt
                            )
                        );
                    } else {
                        println!("wrote {}", target.display());
                    }
                }
                ModeArg::Light => {
                    let target =
                        resolve_single_svg_path(out_path, &format!("{default_stem}-light.svg"));
                    ensure_parent(&target)?;
                    fs::write(&target, light_svg.unwrap_or(""))
                        .map_err(|e| format!("failed to write '{}': {e}", target.display()))?;
                    if print_picture {
                        println!(
                            "{}",
                            render_picture_snippet(
                                &target.to_string_lossy(),
                                &target.to_string_lossy(),
                                alt
                            )
                        );
                    } else {
                        println!("wrote {}", target.display());
                    }
                }
                ModeArg::Both => {
                    let (dark_path, light_path) = resolve_pair_svg_paths(out_path, default_stem);
                    ensure_parent(&dark_path)?;
                    fs::write(&dark_path, dark_svg.unwrap_or(""))
                        .map_err(|e| format!("failed to write '{}': {e}", dark_path.display()))?;
                    fs::write(&light_path, light_svg.unwrap_or(""))
                        .map_err(|e| format!("failed to write '{}': {e}", light_path.display()))?;
                    if print_picture {
                        println!(
                            "{}",
                            render_picture_snippet(
                                &dark_path.to_string_lossy(),
                                &light_path.to_string_lossy(),
                                alt
                            )
                        );
                    } else {
                        println!("wrote {} and {}", dark_path.display(), light_path.display());
                    }
                }
            }
        }
        None => {
            if print_picture && mode == ModeArg::Both {
                println!(
                    "{}",
                    render_picture_snippet(
                        &format!("docs/{default_stem}-dark.svg"),
                        &format!("docs/{default_stem}-light.svg"),
                        alt
                    )
                );
            } else {
                if let Some(d) = dark_svg {
                    print!("{d}");
                }
                if let Some(l) = light_svg {
                    if dark_svg.is_some() {
                        println!();
                    }
                    print!("{l}");
                }
            }
        }
    }
    Ok(())
}

fn ensure_parent(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create '{}': {e}", parent.display()))?;
        }
    }
    Ok(())
}

fn resolve_single_svg_path(out: &Path, default_file: &str) -> PathBuf {
    if out.extension().and_then(|s| s.to_str()) == Some("svg") {
        out.to_path_buf()
    } else {
        out.join(default_file)
    }
}

fn resolve_pair_svg_paths(out: &Path, default_stem: &str) -> (PathBuf, PathBuf) {
    if out.extension().and_then(|s| s.to_str()) == Some("svg") {
        let parent = out.parent().unwrap_or_else(|| Path::new("."));
        let stem = out
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(default_stem);
        (
            parent.join(format!("{stem}-dark.svg")),
            parent.join(format!("{stem}-light.svg")),
        )
    } else {
        (
            out.join(format!("{default_stem}-dark.svg")),
            out.join(format!("{default_stem}-light.svg")),
        )
    }
}

fn run_hero(args: &[String]) -> Result<i32, String> {
    let mut title = "My Project".to_string();
    let mut subtitle = "Zero-dependency local-first developer utility".to_string();
    let mut metrics: Vec<String> = vec!["<1 MB binary".to_string(), "MIT License".to_string()];
    let mut theme = Theme::Swiss;
    let mut mode = ModeArg::Dark;
    let mut out: Option<String> = None;
    let mut picture = false;
    let mut eyebrow: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--title" => {
                i += 1;
                title = args.get(i).ok_or("--title requires a value")?.clone();
            }
            "--subtitle" => {
                i += 1;
                subtitle = args.get(i).ok_or("--subtitle requires a value")?.clone();
            }
            "--metrics" => {
                i += 1;
                let v = args
                    .get(i)
                    .ok_or("--metrics requires comma-separated values")?;
                metrics = v
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
            "--theme" => {
                i += 1;
                let v = args.get(i).ok_or("--theme requires a value")?;
                theme = Theme::parse(v)?;
            }
            "--mode" => {
                i += 1;
                let v = args.get(i).ok_or("--mode requires a value")?;
                mode = ModeArg::parse(v)?;
            }
            "--out" | "-o" => {
                i += 1;
                out = Some(args.get(i).ok_or("--out requires a path")?.clone());
            }
            "--eyebrow" => {
                i += 1;
                eyebrow = Some(args.get(i).ok_or("--eyebrow requires a value")?.clone());
            }
            "--picture" => picture = true,
            "--help" | "-h" => {
                print_help();
                return Ok(0);
            }
            arg => return Err(format!("unknown flag '{arg}'")),
        }
        i += 1;
    }

    let dark_svg = if matches!(mode, ModeArg::Dark | ModeArg::Both) {
        Some(render_hero_svg(&HeroOptions {
            title: title.clone(),
            subtitle: subtitle.clone(),
            metrics: metrics.clone(),
            theme,
            mode: ColorMode::Dark,
            eyebrow: eyebrow.clone(),
        }))
    } else {
        None
    };

    let light_svg = if matches!(mode, ModeArg::Light | ModeArg::Both) {
        Some(render_hero_svg(&HeroOptions {
            title: title.clone(),
            subtitle,
            metrics,
            theme,
            mode: ColorMode::Light,
            eyebrow,
        }))
    } else {
        None
    };

    write_svg_output(
        out.as_deref(),
        "hero",
        mode,
        dark_svg.as_deref(),
        light_svg.as_deref(),
        &title,
        picture,
    )?;
    Ok(0)
}

fn write_drawio_output(out_arg: Option<&str>, xml: &str) -> Result<(), String> {
    match out_arg {
        Some(raw_out) => {
            let out_path = Path::new(raw_out);
            let target = if out_path.extension().and_then(|s| s.to_str()) == Some("drawio") {
                out_path.to_path_buf()
            } else {
                out_path.join("flow.drawio")
            };
            ensure_parent(&target)?;
            fs::write(&target, xml)
                .map_err(|e| format!("failed to write '{}': {e}", target.display()))?;
            println!("wrote {}", target.display());
        }
        None => print!("{xml}"),
    }
    Ok(())
}

fn write_react_output(out_arg: Option<&str>, tsx: &str) -> Result<(), String> {
    match out_arg {
        Some(raw_out) => {
            let out_path = Path::new(raw_out);
            let target = if matches!(
                out_path.extension().and_then(|s| s.to_str()),
                Some("tsx" | "jsx")
            ) {
                out_path.to_path_buf()
            } else {
                out_path.join("ArchitectureFlow.tsx")
            };
            ensure_parent(&target)?;
            fs::write(&target, tsx)
                .map_err(|e| format!("failed to write '{}': {e}", target.display()))?;
            println!("wrote {}", target.display());
        }
        None => print!("{tsx}"),
    }
    Ok(())
}

fn run_flow(args: &[String]) -> Result<i32, String> {
    let mut spec: Option<String> = None;
    let mut from_dir: Option<String> = None;
    let mut file: Option<String> = None;
    let mut title = "System Architecture".to_string();
    let mut title_set = false;
    let mut theme = Theme::Swiss;
    let mut mode = ModeArg::Dark;
    let mut format = FlowFormat::Svg;
    let mut out: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--spec" => {
                i += 1;
                spec = Some(args.get(i).ok_or("--spec requires a value")?.clone());
            }
            "--from" => {
                i += 1;
                from_dir = Some(args.get(i).ok_or("--from requires a directory")?.clone());
            }
            "--file" => {
                i += 1;
                file = Some(args.get(i).ok_or("--file requires a path")?.clone());
            }
            "--title" => {
                i += 1;
                title = args.get(i).ok_or("--title requires a value")?.clone();
                title_set = true;
            }
            "--theme" => {
                i += 1;
                let v = args.get(i).ok_or("--theme requires a value")?;
                theme = Theme::parse(v)?;
            }
            "--mode" => {
                i += 1;
                let v = args.get(i).ok_or("--mode requires a value")?;
                mode = ModeArg::parse(v)?;
            }
            "--format" | "-f" => {
                i += 1;
                let v = args.get(i).ok_or("--format requires a value")?;
                format = FlowFormat::parse(v)?;
            }
            "--out" | "-o" => {
                i += 1;
                out = Some(args.get(i).ok_or("--out requires a path")?.clone());
            }
            "--help" | "-h" => {
                print_help();
                return Ok(0);
            }
            "-" => file = Some("-".to_string()),
            arg if arg.starts_with('-') => return Err(format!("unknown flag '{arg}'")),
            arg => {
                if spec.is_none() {
                    spec = Some(arg.to_string());
                } else {
                    return Err(format!("unexpected argument '{arg}'"));
                }
            }
        }
        i += 1;
    }

    if let Some(dir_str) = from_dir {
        let root = Path::new(&dir_str);
        if !root.exists() {
            return Err(format!("path '{}' does not exist", root.display()));
        }
        if !title_set {
            let fallback_name = root
                .canonicalize()
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
                .unwrap_or_else(|| "project".to_string());
            let files = collect_repo_files_with_content(root);
            let meta = inspect_project_files(&files, &fallback_name);
            title = format!("{} — Architecture", meta.name);
        }

        if format == FlowFormat::Drawio {
            let drawio_mode = if mode == ModeArg::Light {
                ColorMode::Light
            } else {
                ColorMode::Dark
            };
            let xml = flow_drawio_from_path(
                root,
                &FlowOptions {
                    title,
                    theme,
                    mode: drawio_mode,
                },
            )?;
            write_drawio_output(out.as_deref(), &xml)?;
            return Ok(0);
        }

        if format == FlowFormat::React {
            let react_mode = if mode == ModeArg::Light {
                ColorMode::Light
            } else {
                ColorMode::Dark
            };
            let tsx = flow_react_from_path(
                root,
                &FlowOptions {
                    title,
                    theme,
                    mode: react_mode,
                },
            )?;
            write_react_output(out.as_deref(), &tsx)?;
            return Ok(0);
        }

        let dark_svg = if matches!(mode, ModeArg::Dark | ModeArg::Both) {
            Some(flow_from_path(
                root,
                &FlowOptions {
                    title: title.clone(),
                    theme,
                    mode: ColorMode::Dark,
                },
            )?)
        } else {
            None
        };
        let light_svg = if matches!(mode, ModeArg::Light | ModeArg::Both) {
            Some(flow_from_path(
                root,
                &FlowOptions {
                    title: title.clone(),
                    theme,
                    mode: ColorMode::Light,
                },
            )?)
        } else {
            None
        };

        write_svg_output(
            out.as_deref(),
            "flow",
            mode,
            dark_svg.as_deref(),
            light_svg.as_deref(),
            &title,
            false,
        )?;
        return Ok(0);
    }

    let final_spec = match (spec, file) {
        (Some(s), _) => s,
        (None, Some(f)) if f != "-" => {
            fs::read_to_string(&f).map_err(|e| format!("failed to read '{f}': {e}"))?
        }
        _ => {
            if io::stdin().is_terminal() {
                return Err(
                    "provide --spec \"A -> B -> C\", --from DIR, --file PATH, or pipe spec via stdin"
                        .to_string(),
                );
            }
            let mut buf = String::new();
            io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("failed to read stdin: {e}"))?;
            buf
        }
    };

    if format == FlowFormat::Drawio {
        let drawio_mode = if mode == ModeArg::Light {
            ColorMode::Light
        } else {
            ColorMode::Dark
        };
        let xml = render_flow_drawio(
            &final_spec,
            &FlowOptions {
                title,
                theme,
                mode: drawio_mode,
            },
        )?;
        write_drawio_output(out.as_deref(), &xml)?;
        return Ok(0);
    }

    if format == FlowFormat::React {
        let react_mode = if mode == ModeArg::Light {
            ColorMode::Light
        } else {
            ColorMode::Dark
        };
        let tsx = render_flow_react(
            &final_spec,
            &FlowOptions {
                title,
                theme,
                mode: react_mode,
            },
        )?;
        write_react_output(out.as_deref(), &tsx)?;
        return Ok(0);
    }

    let dark_svg = if matches!(mode, ModeArg::Dark | ModeArg::Both) {
        Some(render_flow_svg(
            &final_spec,
            &FlowOptions {
                title: title.clone(),
                theme,
                mode: ColorMode::Dark,
            },
        )?)
    } else {
        None
    };
    let light_svg = if matches!(mode, ModeArg::Light | ModeArg::Both) {
        Some(render_flow_svg(
            &final_spec,
            &FlowOptions {
                title: title.clone(),
                theme,
                mode: ColorMode::Light,
            },
        )?)
    } else {
        None
    };

    write_svg_output(
        out.as_deref(),
        "flow",
        mode,
        dark_svg.as_deref(),
        light_svg.as_deref(),
        &title,
        false,
    )?;
    Ok(0)
}

fn run_icons(args: &[String]) -> Result<i32, String> {
    let mut list_raw: Option<String> = None;
    let mut from_dir: Option<String> = None;
    let mut title: Option<String> = None;
    let mut theme = Theme::Obsidian;
    let mut mode = ModeArg::Dark;
    let mut per_row: usize = 8;
    let mut out: Option<String> = None;
    let mut picture = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--list" | "-l" => {
                i += 1;
                list_raw = Some(
                    args.get(i)
                        .ok_or("--list requires comma-separated icons")?
                        .clone(),
                );
            }
            "--from" => {
                i += 1;
                from_dir = Some(args.get(i).ok_or("--from requires a directory")?.clone());
            }
            "--title" => {
                i += 1;
                title = Some(args.get(i).ok_or("--title requires a value")?.clone());
            }
            "--per-row" => {
                i += 1;
                let v = args.get(i).ok_or("--per-row requires a number")?;
                per_row = v.parse().map_err(|_| format!("invalid --per-row '{v}'"))?;
            }
            "--theme" => {
                i += 1;
                let v = args.get(i).ok_or("--theme requires a value")?;
                theme = Theme::parse(v)?;
            }
            "--mode" => {
                i += 1;
                let v = args.get(i).ok_or("--mode requires a value")?;
                mode = ModeArg::parse(v)?;
            }
            "--out" | "-o" => {
                i += 1;
                out = Some(args.get(i).ok_or("--out requires a path")?.clone());
            }
            "--picture" => picture = true,
            "--help" | "-h" => {
                print_help();
                return Ok(0);
            }
            arg if arg.starts_with('-') => return Err(format!("unknown flag '{arg}'")),
            arg => {
                if list_raw.is_none() {
                    list_raw = Some(arg.to_string());
                } else {
                    return Err(format!("unexpected argument '{arg}'"));
                }
            }
        }
        i += 1;
    }

    let alt = title.as_deref().unwrap_or("Tech Stack Icons").to_string();
    if let Some(dir_str) = from_dir {
        let root = Path::new(&dir_str);
        let dark_svg = if matches!(mode, ModeArg::Dark | ModeArg::Both) {
            Some(icons_from_path(
                root,
                &IconsOptions {
                    title: title.clone(),
                    items: Vec::new(),
                    theme,
                    mode: ColorMode::Dark,
                    per_row,
                },
            )?)
        } else {
            None
        };
        let light_svg = if matches!(mode, ModeArg::Light | ModeArg::Both) {
            Some(icons_from_path(
                root,
                &IconsOptions {
                    title,
                    items: Vec::new(),
                    theme,
                    mode: ColorMode::Light,
                    per_row,
                },
            )?)
        } else {
            None
        };
        write_svg_output(
            out.as_deref(),
            "icons",
            mode,
            dark_svg.as_deref(),
            light_svg.as_deref(),
            &alt,
            picture,
        )?;
        return Ok(0);
    }

    let raw = list_raw.ok_or("provide --list rust,hono,drizzle,typst or --from DIR")?;
    let items: Vec<String> = raw
        .split([',', '\n', ' '])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let dark_svg = if matches!(mode, ModeArg::Dark | ModeArg::Both) {
        Some(render_icon_strip_svg(&IconsOptions {
            title: title.clone(),
            items: items.clone(),
            theme,
            mode: ColorMode::Dark,
            per_row,
        })?)
    } else {
        None
    };
    let light_svg = if matches!(mode, ModeArg::Light | ModeArg::Both) {
        Some(render_icon_strip_svg(&IconsOptions {
            title,
            items,
            theme,
            mode: ColorMode::Light,
            per_row,
        })?)
    } else {
        None
    };

    write_svg_output(
        out.as_deref(),
        "icons",
        mode,
        dark_svg.as_deref(),
        light_svg.as_deref(),
        &alt,
        picture,
    )?;
    Ok(0)
}

fn run_bench_card(args: &[String]) -> Result<i32, String> {
    let mut title = "Benchmark Comparison".to_string();
    let mut metric = "Latency (ms)".to_string();
    let mut rows_raw: Option<String> = None;
    let mut theme = Theme::Swiss;
    let mut mode = ModeArg::Dark;
    let mut out: Option<String> = None;
    let mut footer: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--title" => {
                i += 1;
                title = args.get(i).ok_or("--title requires a value")?.clone();
            }
            "--metric" => {
                i += 1;
                metric = args.get(i).ok_or("--metric requires a value")?.clone();
            }
            "--rows" => {
                i += 1;
                rows_raw = Some(args.get(i).ok_or("--rows requires a value")?.clone());
            }
            "--theme" => {
                i += 1;
                let v = args.get(i).ok_or("--theme requires a value")?;
                theme = Theme::parse(v)?;
            }
            "--mode" => {
                i += 1;
                let v = args.get(i).ok_or("--mode requires a value")?;
                mode = ModeArg::parse(v)?;
            }
            "--out" | "-o" => {
                i += 1;
                out = Some(args.get(i).ok_or("--out requires a path")?.clone());
            }
            "--footer" => {
                i += 1;
                footer = Some(args.get(i).ok_or("--footer requires a value")?.clone());
            }
            "--help" | "-h" => {
                print_help();
                return Ok(0);
            }
            arg => return Err(format!("unknown flag '{arg}'")),
        }
        i += 1;
    }

    let raw = rows_raw.ok_or("--rows \"name:val:unit,...\" is required")?;
    let rows = parse_bench_rows(&raw)?;

    let dark_svg = if matches!(mode, ModeArg::Dark | ModeArg::Both) {
        Some(render_bench_card_svg(&BenchOptions {
            title: title.clone(),
            metric_label: metric.clone(),
            rows: rows.clone(),
            theme,
            mode: ColorMode::Dark,
            footer: footer.clone(),
        })?)
    } else {
        None
    };

    let light_svg = if matches!(mode, ModeArg::Light | ModeArg::Both) {
        Some(render_bench_card_svg(&BenchOptions {
            title: title.clone(),
            metric_label: metric,
            rows,
            theme,
            mode: ColorMode::Light,
            footer,
        })?)
    } else {
        None
    };

    write_svg_output(
        out.as_deref(),
        "bench-card",
        mode,
        dark_svg.as_deref(),
        light_svg.as_deref(),
        &title,
        false,
    )?;
    Ok(0)
}

fn run_scaffold(args: &[String]) -> Result<i32, String> {
    let mut path = ".".to_string();
    let mut theme = Theme::Swiss;
    let mut out_dir = "docs".to_string();
    let mut write = false;
    let mut format = OutputFormat::Text;
    let mut saw_path = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" => {
                i += 1;
                let v = args.get(i).ok_or("--theme requires a value")?;
                theme = Theme::parse(v)?;
            }
            "--out" | "-o" => {
                i += 1;
                out_dir = args.get(i).ok_or("--out requires a directory")?.clone();
            }
            "--write" => write = true,
            "--format" | "-f" => {
                i += 1;
                let v = args.get(i).ok_or("--format requires a value")?;
                format = parse_format(v)?;
            }
            "--help" | "-h" => {
                print_help();
                return Ok(0);
            }
            arg if arg.starts_with('-') => return Err(format!("unknown flag '{arg}'")),
            arg => {
                if saw_path {
                    return Err(format!("unexpected positional argument '{arg}'"));
                }
                path = arg.to_string();
                saw_path = true;
            }
        }
        i += 1;
    }

    let root = Path::new(&path);
    if !root.exists() {
        return Err(format!("path '{}' does not exist", root.display()));
    }
    let files_with_content = collect_repo_files_with_content(root);

    let fallback_name = root
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "project".to_string());

    let readme_opt = fs::read_to_string(root.join("README.md")).ok();
    let bundle = scaffold_project_from_files(
        &files_with_content,
        &fallback_name,
        readme_opt.as_deref(),
        theme,
        &out_dir,
    );

    if write {
        let dest = root.join(&out_dir);
        fs::create_dir_all(&dest)
            .map_err(|e| format!("failed to create '{}': {e}", dest.display()))?;
        fs::write(dest.join("hero-dark.svg"), &bundle.hero_dark_svg)
            .map_err(|e| format!("failed to write hero-dark.svg: {e}"))?;
        fs::write(dest.join("hero-light.svg"), &bundle.hero_light_svg)
            .map_err(|e| format!("failed to write hero-light.svg: {e}"))?;
        fs::write(dest.join("architecture.svg"), &bundle.architecture_svg)
            .map_err(|e| format!("failed to write architecture.svg: {e}"))?;
        fs::write(dest.join("bench-card.svg"), &bundle.bench_card_svg)
            .map_err(|e| format!("failed to write bench-card.svg: {e}"))?;
    }

    match format {
        OutputFormat::Json => println!("{}", bundle.to_json()),
        OutputFormat::Text => {
            println!(
                "Project: {} ({} v{})",
                bundle.metadata.name, bundle.metadata.language, bundle.metadata.version
            );
            if let Some(audit) = &bundle.audit_before {
                println!("Current README audit: {}", audit.summary);
            }
            if write {
                println!(
                    "Wrote 4 SVGs to {}/{{hero-dark,hero-light,architecture,bench-card}}.svg",
                    out_dir.trim_end_matches('/')
                );
            } else {
                println!(
                    "Dry-run (pass --write to write SVGs to {}/)",
                    out_dir.trim_end_matches('/')
                );
            }
            println!(
                "\nCopy-paste README Markdown:\n\n{}",
                bundle.gallery_markdown
            );
        }
    }

    Ok(0)
}

fn run_transform(args: &[String]) -> Result<i32, String> {
    let mut path = ".".to_string();
    let mut archetype: Option<Archetype> = None;
    let mut theme = Theme::Swiss;
    let mut out_dir = "docs".to_string();
    let mut write = false;
    let mut in_place = false;
    let mut write_html = false;
    let mut format = OutputFormat::Text;
    let mut saw_path = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--archetype" | "-a" => {
                i += 1;
                let v = args.get(i).ok_or("--archetype requires a value")?;
                if !v.eq_ignore_ascii_case("auto") {
                    archetype = Some(Archetype::parse(v)?);
                }
            }
            "--theme" => {
                i += 1;
                let v = args.get(i).ok_or("--theme requires a value")?;
                theme = Theme::parse(v)?;
            }
            "--out" | "-o" => {
                i += 1;
                out_dir = args.get(i).ok_or("--out requires a directory")?.clone();
            }
            "--write" => write = true,
            "--in-place" => in_place = true,
            "--html" => write_html = true,
            "--format" | "-f" => {
                i += 1;
                let v = args.get(i).ok_or("--format requires a value")?;
                format = parse_format(v)?;
            }
            "--help" | "-h" => {
                print_help();
                return Ok(0);
            }
            arg if arg.starts_with('-') => return Err(format!("unknown flag '{arg}'")),
            arg => {
                if saw_path {
                    return Err(format!("unexpected positional argument '{arg}'"));
                }
                path = arg.to_string();
                saw_path = true;
            }
        }
        i += 1;
    }

    let root = Path::new(&path);
    if !root.exists() {
        return Err(format!("path '{}' does not exist", root.display()));
    }
    let files_with_content = collect_repo_files_with_content(root);
    let fallback_name = root
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "project".to_string());
    let readme_opt = fs::read_to_string(root.join("README.md")).ok();

    let res = transform_project(
        &files_with_content,
        &fallback_name,
        readme_opt.as_deref(),
        archetype,
        theme,
        &out_dir,
    );

    let should_write = write || in_place;
    let readme_target = if in_place {
        root.join("README.md")
    } else {
        root.join("README.transformed.md")
    };

    if should_write || write_html {
        let dest = root.join(&out_dir);
        fs::create_dir_all(&dest)
            .map_err(|e| format!("failed to create '{}': {e}", dest.display()))?;
        if write_html || should_write {
            fs::write(dest.join("walkthrough.html"), &res.walkthrough_html)
                .map_err(|e| format!("failed to write walkthrough.html: {e}"))?;
        }
        if should_write {
            fs::write(dest.join("hero-dark.svg"), &res.scaffold.hero_dark_svg)
                .map_err(|e| format!("failed to write hero-dark.svg: {e}"))?;
            fs::write(dest.join("hero-light.svg"), &res.scaffold.hero_light_svg)
                .map_err(|e| format!("failed to write hero-light.svg: {e}"))?;
            fs::write(
                dest.join("architecture.svg"),
                &res.scaffold.architecture_svg,
            )
            .map_err(|e| format!("failed to write architecture.svg: {e}"))?;
            fs::write(dest.join("bench-card.svg"), &res.scaffold.bench_card_svg)
                .map_err(|e| format!("failed to write bench-card.svg: {e}"))?;
            fs::write(&readme_target, &res.transformed_readme)
                .map_err(|e| format!("failed to write '{}': {e}", readme_target.display()))?;
        }
    }

    match format {
        OutputFormat::Json => println!("{}", res.to_json()),
        OutputFormat::Text => {
            println!(
                "Project: {} ({} v{}) | Archetype: {} ({})",
                res.metadata.name,
                res.metadata.language,
                res.metadata.version,
                res.archetype.label(),
                res.archetype.as_str()
            );
            println!(
                "Stack tags: {}",
                if res.stack_tags.is_empty() {
                    "none".to_string()
                } else {
                    res.stack_tags.join(", ")
                }
            );
            if let Some(before) = &res.audit_before {
                println!(
                    "Audit projection: {}/100 ({}) -> {}/100 ({})",
                    before.score, before.grade, res.audit_after.score, res.audit_after.grade
                );
            } else {
                println!(
                    "Blueprint audit: {}/100 ({})",
                    res.audit_after.score, res.audit_after.grade
                );
            }
            println!(
                "Agent & License Readiness: {}",
                res.audit_after.agent_license_readiness.readiness_summary
            );
            if should_write {
                println!(
                    "Wrote {}, 4 SVGs, and walkthrough.html in {}/",
                    readme_target.display(),
                    out_dir.trim_end_matches('/')
                );
            } else if write_html {
                println!(
                    "Wrote {}/walkthrough.html (dry-run README; pass --write for SVGs + README.transformed.md)",
                    out_dir.trim_end_matches('/')
                );
            } else {
                println!(
                    "Dry-run (pass --write to create README.transformed.md + {}/ SVGs + walkthrough.html, --html for HTML only, or --in-place to update README.md)",
                    out_dir.trim_end_matches('/')
                );
            }
            println!("\nRecommended Visual Commands:");
            println!("  {}", res.recommended_hero_cmd);
            println!("  {}", res.recommended_flow_cmd);
            println!("  {}", res.recommended_bench_cmd);
            if !res.notes.is_empty() {
                println!("\nNotes:");
                for n in &res.notes {
                    println!("  - {n}");
                }
            }
            println!(
                "\n--- Transformed README Blueprint ---\n{}",
                res.transformed_readme
            );
        }
    }

    Ok(0)
}

fn run_explain(args: &[String]) -> Result<i32, String> {
    let mut path = ".".to_string();
    let mut diff_ref: Option<String> = None;
    let mut changed_files: Vec<String> = Vec::new();
    let mut theme = Theme::Obsidian;
    let mut out: Option<String> = None;
    let mut format = OutputFormat::Text;
    let mut saw_path = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--diff" => {
                i += 1;
                diff_ref = Some(args.get(i).ok_or("--diff requires a git ref")?.clone());
            }
            "--changed-files" => {
                i += 1;
                let v = args
                    .get(i)
                    .ok_or("--changed-files requires comma-separated paths")?;
                for part in v.split(',') {
                    let t = part.trim();
                    if !t.is_empty() {
                        changed_files.push(t.to_string());
                    }
                }
            }
            "--theme" => {
                i += 1;
                let v = args.get(i).ok_or("--theme requires a value")?;
                theme = Theme::parse(v)?;
            }
            "--out" | "-o" => {
                i += 1;
                out = Some(args.get(i).ok_or("--out requires a path")?.clone());
            }
            "--format" | "-f" => {
                i += 1;
                let v = args.get(i).ok_or("--format requires a value")?;
                format = parse_format(v)?;
            }
            "--help" | "-h" => {
                print_help();
                return Ok(0);
            }
            arg if arg.starts_with('-') => return Err(format!("unknown flag '{arg}'")),
            arg => {
                if saw_path {
                    return Err(format!("unexpected positional argument '{arg}'"));
                }
                path = arg.to_string();
                saw_path = true;
            }
        }
        i += 1;
    }

    let root = Path::new(&path);
    if !root.exists() {
        return Err(format!("path '{}' does not exist", root.display()));
    }

    if let Some(ref git_ref) = diff_ref {
        let output = process::Command::new("git")
            .args(["-C", &path, "diff", "--name-only", git_ref])
            .output()
            .map_err(|e| format!("failed to run git diff: {e}"))?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "git diff --name-only {git_ref} failed: {}",
                err.trim()
            ));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let t = line.trim();
            if !t.is_empty() {
                changed_files.push(t.to_string());
            }
        }
    }

    let res = explain_path(root, &changed_files, theme)?;

    let mut wrote_path: Option<PathBuf> = None;
    if let Some(raw_out) = out {
        let out_p = Path::new(&raw_out);
        let target = if out_p.extension().and_then(|s| s.to_str()) == Some("html") {
            out_p.to_path_buf()
        } else {
            out_p.join("walkthrough.html")
        };
        ensure_parent(&target)?;
        fs::write(&target, &res.walkthrough_html)
            .map_err(|e| format!("failed to write '{}': {e}", target.display()))?;
        wrote_path = Some(target);
    }

    match format {
        OutputFormat::Json => println!("{}", res.to_json()),
        OutputFormat::Text => {
            println!("{}", res.summary);
            if let Some(p) = wrote_path {
                println!("Wrote interactive walkthrough: {}", p.display());
            }
            for s in &res.steps {
                let tag = if s.changed_files.is_empty() {
                    String::new()
                } else {
                    format!(" [CHANGED: {}]", s.changed_files.len())
                };
                println!(
                    "\n  Step {}/{}: {}{tag}",
                    s.step_index + 1,
                    res.steps.len(),
                    s.title
                );
                println!("    Role:  {}", s.role);
                println!("    Nodes: {}", s.nodes.join(", "));
                for f in &s.changed_files {
                    println!("    [CHANGED] {f}");
                }
            }
        }
    }

    Ok(0)
}

fn run_completion(args: &[String]) -> Result<i32, String> {
    let shell = args.first().map(|s| s.as_str()).unwrap_or("");
    match shell {
        "bash" => println!(
            "complete -W \"audit hero flow icons bench-card scaffold transform explain mcp completion\" readme-visual-skill"
        ),
        "zsh" => println!(
            "#compdef readme-visual-skill\n_arguments '1:command:(audit hero flow icons bench-card scaffold transform explain mcp completion)'"
        ),
        "fish" => println!(
            "complete -c readme-visual-skill -f -a \"audit hero flow icons bench-card scaffold transform explain mcp completion\""
        ),
        _ => return Err("usage: readme-visual-skill completion <bash|zsh|fish>".to_string()),
    }
    Ok(0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let res = match args.first().map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") | Some("help") => {
            print_help();
            Ok(0)
        }
        Some("--version") | Some("-V") => {
            println!("readme-visual-skill {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        Some("audit") => run_audit(&args[1..]),
        Some("hero") => run_hero(&args[1..]),
        Some("flow") => run_flow(&args[1..]),
        Some("icons") => run_icons(&args[1..]),
        Some("bench-card") => run_bench_card(&args[1..]),
        Some("scaffold") => run_scaffold(&args[1..]),
        Some("transform") => run_transform(&args[1..]),
        Some("explain") => run_explain(&args[1..]),
        Some("mcp") => mcp::run_mcp_stdio().map(|()| 0),
        Some("completion") => run_completion(&args[1..]),
        Some(other) => Err(format!(
            "unknown subcommand '{other}' (run --help for usage)"
        )),
    };

    match res {
        Ok(code) => process::exit(code),
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}
