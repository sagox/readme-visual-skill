pub mod audit;
pub mod json;
pub mod model;
pub mod scaffold;
pub mod svg;
pub mod transform;

pub use audit::{audit_readme, audit_readme_with_files};
pub use model::{
    AgentLicenseReadiness, Archetype, AuditFinding, AuditReport, BenchOptions, BenchRow, ColorMode,
    ExplainResult, ExplainStep, FlowOptions, HeroOptions, IconsOptions, ProjectMetadata,
    ScaffoldBundle, Theme, TransformResult,
};
#[cfg(not(target_arch = "wasm32"))]
pub use scaffold::{collect_repo_files, collect_repo_files_with_content};
pub use scaffold::{inspect_project_files, scaffold_project, scaffold_project_from_files};
pub use svg::{
    escape_xml, parse_bench_rows, render_bench_card_svg, render_flow_drawio, render_flow_react,
    render_flow_svg, render_hero_svg, render_icon_strip_svg, render_picture_snippet,
};
pub use transform::{
    classify_archetype, explain_project, extract_stack_tags, flow_drawio_from_files,
    flow_from_files, flow_react_from_files, flow_spec_from_files, icons_from_files,
    synthesize_flow_spec, transform_project,
};
#[cfg(not(target_arch = "wasm32"))]
pub use transform::{
    explain_path, flow_drawio_from_path, flow_from_path, flow_react_from_path, icons_from_path,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_gold_readme() -> &'static str {
        r#"EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md)

# sample-tool

**480 KB single-binary, zero-dependency CLI — completes in <2 ms offline.**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="sample-tool hero" src="docs/hero-dark.svg" width="100%" />
</picture>

```bash
npx skills add sagox/sample-tool
cargo install sample-tool
```

See [Agent Skill](SKILL.md) and [LICENSE](LICENSE).

## Limitations & Non-Goals

- Offline deterministic analysis only; does not call remote LLMs.
"#
    }

    fn sample_repo_files() -> Vec<String> {
        vec![
            "README.md".to_string(),
            "README.zh-CN.md".to_string(),
            "README.ja.md".to_string(),
            "docs/hero-dark.svg".to_string(),
            "docs/hero-light.svg".to_string(),
            "SKILL.md".to_string(),
            "LICENSE".to_string(),
        ]
    }

    #[test]
    fn audit_scores_100_on_compliant_readme() {
        let rep = audit_readme(sample_gold_readme(), &sample_repo_files());
        assert_eq!(rep.score, 100, "findings: {:?}", rep.findings);
        assert_eq!(rep.grade, "A");
        assert!(rep.broken_links.is_empty());
        assert!(rep.ascii_art_lines.is_empty());
    }

    #[test]
    fn audit_detects_missing_visual_and_install_and_limitations() {
        let bad = "# my-tool\n\nJust a simple wrapper around scripts.\n";
        let rep = audit_readme(bad, &[]);
        assert!(rep.score < 40);
        assert!(
            !rep.findings
                .iter()
                .find(|f| f.check_id == "visual_above_fold")
                .unwrap()
                .passed
        );
        assert!(
            !rep.findings
                .iter()
                .find(|f| f.check_id == "one_command_install")
                .unwrap()
                .passed
        );
        assert!(
            !rep.findings
                .iter()
                .find(|f| f.check_id == "limitations_section")
                .unwrap()
                .passed
        );
    }

    #[test]
    fn audit_detects_emoji_bloat_and_emoji_bullets() {
        let sloppy = "# fast-app\n\n- 🚀 Blazing fast\n- ✨ Seamless DX\n- ⚡ Zero config\n";
        let rep = audit_readme(sloppy, &[]);
        let emoji_finding = rep
            .findings
            .iter()
            .find(|f| f.check_id == "emoji_discipline")
            .unwrap();
        assert!(!emoji_finding.passed);
        assert_eq!(rep.emoji_count, 3);
        assert_eq!(emoji_finding.line, Some(3));
    }

    #[test]
    fn audit_detects_misaligned_ascii_box_art_with_line_numbers() {
        let ascii = "# arch\n\n```\n+--------+      +--------+\n| Client | ---> | Server |\n+--------+      +--------+\n```\n";
        let rep = audit_readme(ascii, &[]);
        let finding = rep
            .findings
            .iter()
            .find(|f| f.check_id == "no_ascii_box_art")
            .unwrap();
        assert!(!finding.passed);
        assert_eq!(rep.ascii_art_lines, vec![4, 5, 6]);
        assert_eq!(finding.line, Some(4));
    }

    #[test]
    fn audit_allows_mermaid_fences_without_flagging_ascii_art() {
        let mermaid = "# arch\n\n```mermaid\nflowchart LR\n  A[Client] --> B[Server]\n```\n";
        let rep = audit_readme(mermaid, &[]);
        let finding = rep
            .findings
            .iter()
            .find(|f| f.check_id == "no_ascii_box_art")
            .unwrap();
        assert!(finding.passed);
    }

    #[test]
    fn audit_detects_broken_local_links_against_repo_files() {
        let readme = "# app\n\n![hero](docs/missing-hero.svg)\nSee [Guide](docs/nonexistent.md) and [Live](https://example.com).\n";
        let rep = audit_readme(readme, &sample_repo_files());
        let finding = rep
            .findings
            .iter()
            .find(|f| f.check_id == "no_broken_local_links")
            .unwrap();
        assert!(!finding.passed);
        assert_eq!(rep.broken_links.len(), 2);
        assert!(rep.broken_links[0].contains("docs/missing-hero.svg"));
        assert!(rep.broken_links[1].contains("docs/nonexistent.md"));
    }

    #[test]
    fn audit_detects_unicode_box_drawing_art() {
        let box_art = "# flow\n\n┌───────┐\n│ Core  │\n└───────┘\n";
        let rep = audit_readme(box_art, &[]);
        assert_eq!(rep.ascii_art_lines, vec![3, 4, 5]);
    }

    #[test]
    fn hero_svg_escapes_xml_and_supports_all_themes_and_modes() {
        for theme in [
            Theme::Swiss,
            Theme::Obsidian,
            Theme::Editorial,
            Theme::Terminal,
        ] {
            for mode in [ColorMode::Dark, ColorMode::Light] {
                let svg = render_hero_svg(&HeroOptions {
                    title: "A & B <Tool> \"Pro\"".to_string(),
                    subtitle: "Zero-dep 'fast' CLI & WASM studio".to_string(),
                    metrics: vec![
                        "512 KB <binary>".to_string(),
                        "0.8 ms & offline".to_string(),
                        "MIT".to_string(),
                    ],
                    theme,
                    mode,
                    eyebrow: None,
                });
                assert!(svg.starts_with("<svg "));
                assert!(svg.ends_with("</svg>\n"));
                assert!(svg.contains("viewBox=\"0 0 1200 400\""));
                assert!(svg.contains("A &amp; B &lt;Tool&gt; &quot;Pro&quot;"));
                assert!(svg.contains("512 KB &lt;binary&gt;"));
                assert!(!svg.contains("<Tool>"));
            }
        }
    }

    #[test]
    fn picture_snippet_contains_dark_and_light_sources() {
        let snip = render_picture_snippet("docs/hero-dark.svg", "docs/hero-light.svg", "App & Kit");
        assert!(snip.contains("<picture>"));
        assert!(snip.contains("prefers-color-scheme: dark"));
        assert!(snip.contains("prefers-color-scheme: light"));
        assert!(snip.contains("App &amp; Kit"));
    }

    #[test]
    fn flow_svg_parses_fanout_and_labeled_edges() {
        let spec =
            "README.md -[audit]-> Rust Core\nRust Core -[render]-> Hero SVG, Flow SVG, Bench Card";
        let svg = render_flow_svg(
            spec,
            &FlowOptions {
                title: "Pipeline <v1>".to_string(),
                theme: Theme::Obsidian,
                mode: ColorMode::Dark,
            },
        )
        .unwrap();
        assert!(svg.contains("Pipeline &lt;v1&gt;"));
        assert!(svg.contains("README.md"));
        assert!(svg.contains("Rust Core"));
        assert!(svg.contains("Hero SVG"));
        assert!(svg.contains("Flow SVG"));
        assert!(svg.contains("Bench Card"));
        assert!(svg.contains("5 nodes · 4 edges"));
        assert!(svg.contains("audit"));
        assert!(svg.contains("render"));
    }

    #[test]
    fn flow_svg_rejects_empty_spec() {
        let err = render_flow_svg("   \n# comment only", &FlowOptions::default()).unwrap_err();
        assert!(err.contains("zero nodes"));
    }

    #[test]
    fn bench_card_computes_speedups_and_escapes_xml() {
        let rows = parse_bench_rows("readme-visual-skill:1.2:ms,Python Baseline:48.0:ms").unwrap();
        let svg = render_bench_card_svg(&BenchOptions {
            title: "Audit & Render Latency".to_string(),
            metric_label: "Latency (ms)".to_string(),
            rows,
            theme: Theme::Terminal,
            mode: ColorMode::Dark,
            footer: Some("Measured on Linux x86_64".to_string()),
        })
        .unwrap();
        assert!(svg.contains("Audit &amp; Render Latency"));
        assert!(svg.contains("40.0x faster"));
        assert!(svg.contains("1.2 ms"));
        assert!(svg.contains("48 ms"));
        assert!(svg.contains("Measured on Linux x86_64"));
    }

    #[test]
    fn bench_card_handles_higher_is_better_throughput() {
        let rows = parse_bench_rows("Rust CLI:50000:ops/s,Node Script:5000:ops/s").unwrap();
        let svg = render_bench_card_svg(&BenchOptions {
            title: "Throughput".to_string(),
            metric_label: "Throughput (ops/s)".to_string(),
            rows,
            theme: Theme::Swiss,
            mode: ColorMode::Light,
            footer: None,
        })
        .unwrap();
        assert!(svg.contains("10.0x"));
        assert!(!svg.contains("lower is better"));
    }

    #[test]
    fn json_parser_and_audit_report_roundtrip() {
        let rep = audit_readme(sample_gold_readme(), &sample_repo_files());
        let json_str = rep.to_json();
        let parsed = json::parse_json(&json_str).unwrap();
        assert_eq!(parsed.get_u64("score"), Some(100));
        assert_eq!(parsed.get_str("grade"), Some("A"));
        assert_eq!(
            parsed.get("findings").unwrap().as_array().unwrap().len(),
            10
        );
    }

    #[test]
    fn scaffold_inspects_cargo_toml_and_generates_bundle() {
        let files = vec![
            (
                "Cargo.toml".to_string(),
                "[package]\nname = \"demo-crate\"\nversion = \"0.2.0\"\ndescription = \"Fast <local> checker\"\n".to_string(),
            ),
            ("LICENSE".to_string(), "MIT".to_string()),
            ("SKILL.md".to_string(), "---\nname: demo-crate\n---".to_string()),
            (".mcp.json".to_string(), "{}".to_string()),
        ];
        let meta = inspect_project_files(&files, "fallback");
        assert_eq!(meta.name, "demo-crate");
        assert_eq!(meta.version, "0.2.0");
        assert_eq!(meta.language, "Rust");
        assert!(meta.license_present);
        assert!(meta.has_skill);
        assert!(meta.has_mcp);

        let bundle = scaffold_project(&meta, Some("# demo-crate\n"), Theme::Swiss, "docs");
        assert!(bundle.hero_dark_svg.contains("demo-crate"));
        assert!(bundle.hero_light_svg.contains("Fast &lt;local&gt; checker"));
        assert!(bundle.architecture_svg.contains("<svg "));
        assert!(bundle.bench_card_svg.contains("<svg "));
        assert!(bundle.picture_markdown.contains("docs/hero-dark.svg"));
        assert!(bundle.audit_before.is_some());
    }

    #[test]
    fn hero_eyebrow_pill_has_no_overflow() {
        let eyebrow = "ZERO-DEPENDENCY VISUAL KIT";
        let svg = render_hero_svg(&HeroOptions {
            eyebrow: Some(eyebrow.to_string()),
            title: "readme-visual-skill".to_string(),
            subtitle: "Audit READMEs (0-100) and generate adaptive dark/light SVGs offline."
                .to_string(),
            metrics: vec![
                "<1 MB Rust binary".to_string(),
                "10-check auditor".to_string(),
            ],
            theme: Theme::Swiss,
            mode: ColorMode::Dark,
        });
        let marker = r#"<rect x="64" y="48" width=""#;
        let start = svg.find(marker).expect("eyebrow rect missing") + marker.len();
        let end = start + svg[start..].find('"').unwrap();
        let width: f64 = svg[start..end].parse().unwrap();

        let tracking = (eyebrow.chars().count() - 1) as f64 * (12.0 * 0.06);
        let min_required = 26.0 + svg::approx_text_width(eyebrow, 12.0, true) + tracking + 16.0;
        assert!(
            width >= min_required,
            "eyebrow pill width {width:.1} < required {min_required:.1}"
        );
    }

    #[test]
    fn audit_ignores_inline_code_and_fences_for_adaptive_picture() {
        let prose_only = r#"# demo

- Uses `<picture>` with `(prefers-color-scheme: dark)` and `(prefers-color-scheme: light)`.

```html
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
</picture>
```
"#;
        let rep = audit_readme(prose_only, &[]);
        let finding = rep
            .findings
            .iter()
            .find(|f| f.check_id == "adaptive_picture")
            .unwrap();
        assert!(
            !finding.passed,
            "code fences / inline backticks should not satisfy adaptive_picture"
        );
        assert_eq!(finding.points, 0);
    }

    #[test]
    fn bench_card_wraps_long_title_before_metric_pill() {
        let rows = parse_bench_rows("fast:1.2:ms,slow:24.0:ms").unwrap();
        let long_title =
            "Extremely Long Benchmark Card Title That Would Otherwise Collide With Metric Pill";
        let svg = render_bench_card_svg(&BenchOptions {
            title: long_title.to_string(),
            metric_label: "Latency (ms)".to_string(),
            rows,
            theme: Theme::Terminal,
            mode: ColorMode::Dark,
            footer: None,
        })
        .unwrap();
        assert!(
            !svg.contains(&format!(">{long_title}</text>")),
            "long title should be clipped before colliding with metric pill"
        );
        assert!(svg.contains("...</text>"));
    }

    #[test]
    fn flow_svg_renders_explicit_and_auto_stack_badges_without_clipping() {
        let spec = "Gateway [go] -[RPC]-> Engine [rust] -> Cache [redis], DB [postgres]\nMCP Proxy -> Claude Code, Codex CLI, Cursor, WASM Studio";
        let svg = render_flow_svg(
            spec,
            &FlowOptions {
                title: "Stack & Agent Flow".to_string(),
                theme: Theme::Obsidian,
                mode: ColorMode::Dark,
            },
        )
        .unwrap();
        assert!(svg.starts_with("<svg "));
        assert!(svg.ends_with("</svg>\n"));
        for code in ["GO", "RS", "RD", "PG", "MC", "CL", "CX", "CR", "WA"] {
            assert!(
                svg.contains(&format!(">{code}</text>")),
                "missing stack badge code {code}"
            );
        }
        // Labels should be stripped of explicit [tag] and never clipped with '...'
        assert!(svg.contains(">Gateway</text>"));
        assert!(svg.contains(">Engine</text>"));
        assert!(svg.contains(">Cache</text>"));
        assert!(svg.contains(">DB</text>"));
        assert!(!svg.contains("[go]"));
        assert!(!svg.contains("...</text>"));
    }

    #[test]
    fn flow_svg_escapes_custom_stack_tag_and_matches_all_20_keywords() {
        let spec = "A [rust] -> B [python] -> C [typescript] -> D [js] -> E [react]\nF [nextjs] -> G [docker] -> H [sqlite] -> I [duckdb] -> J [github]\nK [linux] -> L [A&B]";
        let svg = render_flow_svg(spec, &FlowOptions::default()).unwrap();
        for code in [
            "RS", "PY", "TS", "JS", "RE", "NX", "DK", "SQ", "DD", "GH", "LX", "AB",
        ] {
            assert!(svg.contains(&format!(">{code}</text>")), "missing {code}");
        }
        assert!(!svg.contains("&B"));
    }

    #[test]
    fn audit_detects_agent_and_license_readiness_variants() {
        let files_mitnc = vec![
            ("AGENTS.md".to_string(), "# Agents".to_string()),
            ("CLAUDE.md".to_string(), "# Claude".to_string()),
            (".claude-plugin/plugin.json".to_string(), "{}".to_string()),
            (".mcp.json".to_string(), "{}".to_string()),
            (
                "skills/my-skill/SKILL.md".to_string(),
                "---\nname: my-skill\n---".to_string(),
            ),
            (
                "LICENSE".to_string(),
                "SPDX-License-Identifier: LicenseRef-MITNC-1.0\nMIT Non-Commercial License"
                    .to_string(),
            ),
        ];
        let rep = audit_readme_with_files(sample_gold_readme(), &files_mitnc);
        assert!(rep.agent_license_readiness.has_agents_md);
        assert!(rep.agent_license_readiness.has_claude_md);
        assert!(rep.agent_license_readiness.has_claude_plugin);
        assert!(rep.agent_license_readiness.has_mcp_json);
        assert_eq!(
            rep.agent_license_readiness.skill_files,
            vec!["skills/my-skill/SKILL.md"]
        );
        assert_eq!(
            rep.agent_license_readiness.license_type,
            "LicenseRef-MITNC-1.0"
        );

        let files_apache = vec![(
            "LICENSE".to_string(),
            "Apache License\nVersion 2.0, January 2004".to_string(),
        )];
        let rep_ap = audit_readme_with_files("# demo\n", &files_apache);
        assert_eq!(rep_ap.agent_license_readiness.license_type, "Apache-2.0");

        let rep_missing = audit_readme_with_files("# demo\n", &[]);
        assert_eq!(rep_missing.agent_license_readiness.license_type, "missing");
        assert!(!rep_missing.agent_license_readiness.has_agents_md);

        // JSON includes agent_license_readiness
        let parsed = json::parse_json(&rep.to_json()).unwrap();
        let readiness = parsed.get("agent_license_readiness").unwrap();
        assert_eq!(readiness.get_bool("has_agents_md"), Some(true));
        assert_eq!(
            readiness.get_str("license_type"),
            Some("LicenseRef-MITNC-1.0")
        );
    }

    #[test]
    fn transform_project_classifies_all_six_archetypes_and_boosts_score() {
        // 1. CLI
        let cli_files = vec![
            (
                "Cargo.toml".to_string(),
                "[package]\nname = \"fast-cli\"\nversion = \"0.2.0\"\ndescription = \"Fast Rust CLI\"\n[[bin]]\nname = \"fast-cli\"\n".to_string(),
            ),
            ("src/main.rs".to_string(), "fn main() {}".to_string()),
            ("LICENSE".to_string(), "MIT License".to_string()),
            ("README.zh-CN.md".to_string(), "# cn".to_string()),
            ("README.ja.md".to_string(), "# ja".to_string()),
        ];
        let res_cli = transform_project(
            &cli_files,
            "fast-cli",
            Some("# fast-cli\n\nJust a tool.\n"),
            None,
            Theme::Swiss,
            "docs",
        );
        assert_eq!(res_cli.archetype, Archetype::Cli);
        assert!(res_cli.audit_before.as_ref().unwrap().score < 40);
        assert_eq!(
            res_cli.audit_after.score, 100,
            "findings: {:?}",
            res_cli.audit_after.findings
        );
        assert!(res_cli.scaffold.architecture_svg.contains(">RS</text>"));

        // 2. Agent Skill
        let skill_files = vec![
            ("SKILL.md".to_string(), "---\nname: helper\n---".to_string()),
            (".claude-plugin/plugin.json".to_string(), "{}".to_string()),
            (
                "Cargo.toml".to_string(),
                "[package]\nname = \"helper-skill\"\nversion = \"0.1.0\"\n".to_string(),
            ),
        ];
        let res_skill = transform_project(
            &skill_files,
            "helper-skill",
            None,
            None,
            Theme::Obsidian,
            "docs",
        );
        assert_eq!(res_skill.archetype, Archetype::AgentSkill);

        // 3. MCP Server
        let mcp_files = vec![
            (".mcp.json".to_string(), "{}".to_string()),
            (
                "go.mod".to_string(),
                "module github.com/sagox/pg-mcp\n".to_string(),
            ),
        ];
        let res_mcp = transform_project(&mcp_files, "pg-mcp", None, None, Theme::Obsidian, "docs");
        assert_eq!(res_mcp.archetype, Archetype::McpServer);
        assert!(res_mcp.recommended_flow_spec.contains("[mcp]"));

        // 4. Library / SDK
        let lib_files = vec![
            (
                "Cargo.toml".to_string(),
                "[package]\nname = \"core-sdk\"\nversion = \"0.3.0\"\n[lib]\n".to_string(),
            ),
            ("src/lib.rs".to_string(), "pub fn run() {}".to_string()),
        ];
        let res_lib =
            transform_project(&lib_files, "core-sdk", None, None, Theme::Editorial, "docs");
        assert_eq!(res_lib.archetype, Archetype::LibrarySdk);

        // 5. Web App
        let web_files = vec![
            (
                "package.json".to_string(),
                r#"{"name":"ui-studio","version":"1.0.0","dependencies":{"react":"19.0.0"}}"#
                    .to_string(),
            ),
            ("web/index.html".to_string(), "<html></html>".to_string()),
        ];
        let res_web = transform_project(&web_files, "ui-studio", None, None, Theme::Swiss, "docs");
        assert_eq!(res_web.archetype, Archetype::WebApp);
        assert!(res_web.stack_tags.contains(&"react".to_string()));

        // 6. Research
        let res_files = vec![
            ("pyproject.toml".to_string(), "[project]\nname = \"eval-bench\"\nversion = \"0.1.0\"\ndependencies = [\"torch\"]\n".to_string()),
            ("eval/run.py".to_string(), "print('ok')".to_string()),
        ];
        let res_research = transform_project(
            &res_files,
            "eval-bench",
            None,
            None,
            Theme::Terminal,
            "docs",
        );
        assert_eq!(res_research.archetype, Archetype::Research);

        let parsed = json::parse_json(&res_cli.to_json()).unwrap();
        assert_eq!(parsed.get_str("archetype"), Some("cli"));
    }

    #[test]
    fn flow_svg_supports_45_plus_stack_icons_and_aliases() {
        let spec = concat!(
            "UI [nextjs] -> Edge [vercel], CDN [cf], Auth [clerk], Pay [stripe]\n",
            "ORM [drizzle], Prisma [prisma] -> DB [neon], Supa [supabase], Pg [pg]\n",
            "ETL [airflow] -> Engine [spark] -> Lake [duckdb], Local [sqlite]\n",
            "Infra [k8s] -> Pkg [helm], GitOps [argo], IaC [tf], Cloud [aws], Cloud2 [gcp]\n",
            "Web [tailwind], Build [vite], RT [bun], RT2 [deno], App [svelte], App2 [vue]\n",
            "API [graphql], Bus [kafka], RPC [grpc], AI1 [anthropic], AI2 [openai], AI3 [gemini]"
        );
        let svg = render_flow_svg(spec, &FlowOptions::default()).unwrap();
        for code in [
            "NX", "VC", "CF", "CK", "ST", "DZ", "PR", "NE", "SB", "PG", "AF", "SP", "DD", "SQ",
            "K8", "HM", "AR", "TF", "AW", "GC", "TW", "VT", "BN", "DN", "SV", "VU", "GQ", "KF",
            "GR", "AN", "OA", "GM",
        ] {
            assert!(
                svg.contains(&format!(">{code}</text>")),
                "missing stack badge code {code}"
            );
        }
    }

    #[test]
    fn audit_and_transform_detect_ai_md_design_md_and_server_json() {
        let files = vec![
            (
                "package.json".to_string(),
                r#"{"name":"open-ui-kit","version":"0.3.0","dependencies":{"next":"15.0.0","tailwindcss":"4.0.0"}}"#.to_string(),
            ),
            ("next.config.ts".to_string(), "".to_string()),
            ("AI.md".to_string(), "# AI Guide".to_string()),
            ("DESIGN.md".to_string(), "# Design Tokens".to_string()),
            ("server.json".to_string(), "{\"name\":\"open-ui-kit\"}".to_string()),
            ("LICENSE".to_string(), "MIT License".to_string()),
        ];
        let rep = audit_readme_with_files(sample_gold_readme(), &files);
        assert!(rep.agent_license_readiness.has_ai_md);
        assert!(rep.agent_license_readiness.has_design_md);
        assert!(rep.agent_license_readiness.has_server_json);
        assert!(rep
            .agent_license_readiness
            .readiness_summary
            .contains("AI.md: present"));
        assert!(rep
            .agent_license_readiness
            .readiness_summary
            .contains("DESIGN.md: present"));
        assert!(rep
            .agent_license_readiness
            .readiness_summary
            .contains("server.json: present"));

        let parsed = json::parse_json(&rep.to_json()).unwrap();
        let r = parsed.get("agent_license_readiness").unwrap();
        assert_eq!(r.get_bool("has_ai_md"), Some(true));
        assert_eq!(r.get_bool("has_design_md"), Some(true));
        assert_eq!(r.get_bool("has_server_json"), Some(true));

        let tf = transform_project(&files, "open-ui-kit", None, None, Theme::Obsidian, "docs");
        assert!(tf.transformed_readme.contains("`AI.md`"));
        assert!(tf.transformed_readme.contains("`DESIGN.md`"));
        assert!(tf.transformed_readme.contains("`server.json`"));
    }

    #[test]
    fn flow_from_files_synthesizes_multi_lane_repo_architecture() {
        let next_repo = vec![
            (
                "package.json".to_string(),
                r#"{"name":"saas-app","version":"1.0.0","dependencies":{"next":"15.0.0","drizzle-orm":"0.38.0","@neondatabase/serverless":"0.10.0","@clerk/nextjs":"6.0.0","stripe":"17.0.0"}}"#.to_string(),
            ),
            ("next.config.ts".to_string(), "".to_string()),
            ("drizzle.config.ts".to_string(), "".to_string()),
            ("vercel.json".to_string(), "{}".to_string()),
            (".github/workflows/ci.yml".to_string(), "".to_string()),
        ];
        let spec = flow_spec_from_files(&next_repo, "saas-app");
        assert!(spec.contains("[nextjs]"), "spec: {spec}");
        assert!(spec.contains("[drizzle]"), "spec: {spec}");
        assert!(spec.contains("[neon]"), "spec: {spec}");
        assert!(spec.contains("[vercel]"), "spec: {spec}");

        let svg = flow_from_files(&next_repo, "saas-app", &FlowOptions::default()).unwrap();
        assert!(svg.contains(">NX</text>"));
        assert!(svg.contains(">DZ</text>"));
        assert!(svg.contains(">NE</text>"));
        assert!(svg.contains(">VC</text>"));

        let bundle =
            scaffold_project_from_files(&next_repo, "saas-app", None, Theme::Swiss, "docs");
        assert!(bundle.architecture_svg.contains(">NX</text>"));
        assert!(bundle.architecture_svg.contains(">NE</text>"));
    }

    #[test]
    fn flow_svg_renders_clustered_group_containers_and_blood_mark() {
        let spec = concat!(
            "Next.js UI [nextjs][group:Client & Edge] -[edge]-> Vercel [vercel][group:Client & Edge]\n",
            "Vercel [vercel][group:Client & Edge] -[rpc]-> Engine [blood][group:Core Runtime] -> Neon [neon][group:Data & Storage]"
        );
        let svg = render_flow_svg(
            spec,
            &FlowOptions {
                title: "Clustered Architecture".to_string(),
                theme: Theme::Obsidian,
                mode: ColorMode::Dark,
            },
        )
        .unwrap();
        assert!(svg.contains("3 clusters"));
        assert!(svg.contains(">CLIENT &amp; EDGE</text>"));
        assert!(svg.contains(">CORE RUNTIME</text>"));
        assert!(svg.contains(">DATA &amp; STORAGE</text>"));
        assert!(svg.contains(">BL</text>"));
        assert!(!svg.contains("[group:"));
    }

    #[test]
    fn transform_extracts_existing_commands_and_generates_walkthrough_html() {
        let files = vec![
            (
                "Cargo.toml".to_string(),
                "[package]\nname = \"my-cli\"\nversion = \"0.4.0\"\ndescription = \"Deterministic offline auditor\"\n[[bin]]\nname = \"my-cli\"\n".to_string(),
            ),
            ("LICENSE".to_string(), "MIT License".to_string()),
            ("guides/index.json".to_string(), "{\"guides\":[]}".to_string()),
            (
                ".vscode/tasks.json".to_string(),
                "{\"tasks\":[{\"runOptions\":{\"runOn\":\"folderOpen\"}}]}".to_string(),
            ),
        ];
        let existing_readme = r#"# my-cli

Catch slow queries offline without database credentials.

```bash
brew install sagox/tap/my-cli
```

```bash
my-cli scan ./migrations --strict
```
"#;
        let res = transform_project(
            &files,
            "my-cli",
            Some(existing_readme),
            None,
            Theme::Swiss,
            "docs",
        );
        assert!(res
            .transformed_readme
            .contains("brew install sagox/tap/my-cli"));
        assert!(res
            .transformed_readme
            .contains("my-cli scan ./migrations --strict"));
        assert!(res
            .transformed_readme
            .contains("Catch slow queries offline"));
        assert!(res.walkthrough_html.contains("<!doctype html>"));
        assert!(res.walkthrough_html.contains("1. Overview"));
        assert!(res.walkthrough_html.contains("2. Interactive Walkthrough"));
        assert!(res.walkthrough_html.contains("walk-prev"));
        assert!(res.walkthrough_html.contains("walk-next"));
        assert!(res.walkthrough_html.contains("data-node="));
        assert!(res.walkthrough_html.contains("connect-src 'none'"));
        assert!(res.audit_after.agent_license_readiness.has_guides_index);
        assert_eq!(
            res.audit_after
                .agent_license_readiness
                .security_warnings
                .len(),
            1
        );
    }

    #[test]
    fn flow_svg_supports_54_brand_marks_and_drawio_export() {
        let spec = concat!(
            "API [hono][group:Edge] -[queue]-> Tasks [inngest][group:Core], Mono [turborepo][group:Core]\n",
            "Tasks [inngest][group:Core] -[lint]-> Lint [biome][group:CI], Herd [herdr][group:CI], Alma [alma][group:CI]"
        );
        let svg = render_flow_svg(spec, &FlowOptions::default()).unwrap();
        for code in ["HN", "IG", "TB", "BM", "HD", "AL"] {
            assert!(
                svg.contains(&format!(">{code}</text>")),
                "missing 54-icon badge {code}"
            );
        }
        assert!(svg.contains("data-node=\"API\""));
        assert!(svg.contains("data-cluster=\"Edge\""));
        assert!(svg.contains("data-step=\"0\""));
        assert!(svg.contains("data-edge=\"API-&gt;Tasks\""));

        let drawio = render_flow_drawio(
            spec,
            &FlowOptions {
                title: "Hono & Turborepo".to_string(),
                theme: Theme::Obsidian,
                mode: ColorMode::Dark,
            },
        )
        .unwrap();
        assert!(drawio.starts_with("<mxfile "));
        assert!(drawio.contains("<diagram "));
        assert!(drawio.contains("<mxGraphModel "));
        assert!(drawio.contains("[HN] API"));
        assert!(drawio.contains("[IG] Tasks"));
        assert!(drawio.contains("edge=\"1\""));
        assert!(drawio.contains("</mxfile>"));
    }

    #[test]
    fn explain_project_maps_changed_files_to_steps_and_html() {
        let files = vec![
            (
                "package.json".to_string(),
                r#"{"name":"hono-app","version":"0.5.0","dependencies":{"hono":"4.7.0","drizzle-orm":"0.40.0","@neondatabase/serverless":"0.10.0","inngest":"3.25.0"}}"#.to_string(),
            ),
            ("turbo.json".to_string(), "{}".to_string()),
            ("src/index.ts".to_string(), "export default {}".to_string()),
            ("db/schema.sql".to_string(), "CREATE TABLE t(id int);".to_string()),
            (".github/workflows/ci.yml".to_string(), "name: CI".to_string()),
            ("LICENSE".to_string(), "MIT License".to_string()),
        ];
        let changed = vec![
            "src/index.ts".to_string(),
            "db/schema.sql".to_string(),
            ".github/workflows/ci.yml".to_string(),
        ];
        let res = explain_project(&files, "hono-app", None, &changed, Theme::Obsidian);
        assert!(res.steps.len() >= 3);
        assert!(!res.impacted_steps.is_empty());
        assert_eq!(res.changed_files.len(), 3);
        assert!(res.walkthrough_html.contains("2. Interactive Walkthrough"));
        assert!(res.walkthrough_html.contains("db/schema.sql"));
        assert!(res.walkthrough_html.contains("data-walk-step=\"0\""));
        assert!(res.walkthrough_html.contains("connect-src 'none'"));

        let parsed = json::parse_json(&res.to_json()).unwrap();
        assert!(parsed.get_str("archetype").is_some());
        assert_eq!(
            parsed
                .get("changed_files")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn icons_strip_and_react_tsx_support_58_ecosystems() {
        let strip = render_icon_strip_svg(&IconsOptions {
            title: Some("Core Stack".to_string()),
            items: vec![
                "rust".to_string(),
                "typst".to_string(),
                "aseprite".to_string(),
                "presto".to_string(),
                "trino".to_string(),
            ],
            theme: Theme::Obsidian,
            mode: ColorMode::Dark,
            per_row: 4,
        })
        .unwrap();
        assert!(strip.starts_with("<svg "));
        assert!(strip.contains("Core Stack"));
        assert!(strip.contains("5 icons"));
        assert!(strip.contains(">Rust</text>"));
        assert!(strip.contains(">Typst</text>"));
        assert!(strip.contains(">Aseprite</text>"));
        assert!(strip.contains(">Presto</text>"));
        assert!(strip.contains(">Trino</text>"));

        let spec = "Docs [typst][group:Authoring] -[build]-> Query [trino][group:Analytics], Sprite [aseprite][group:Assets]";
        let tsx = render_flow_react(
            spec,
            &FlowOptions {
                title: "Pipeline TSX".to_string(),
                theme: Theme::Swiss,
                mode: ColorMode::Dark,
            },
        )
        .unwrap();
        assert!(tsx.contains("export function ArchitectureFlow()"));
        assert!(tsx.contains("useState"));
        assert!(tsx.contains("\"TY\""));
        assert!(tsx.contains("\"TR\""));
        assert!(tsx.contains("\"AS\""));
    }

    #[test]
    fn audit_detects_hype_prose_gemini_extension_and_readme_spec() {
        let mut files: Vec<(String, String)> = sample_repo_files()
            .into_iter()
            .map(|p| (p, "MIT License".to_string()))
            .collect();
        files.push(("gemini-extension.json".to_string(), "{}".to_string()));
        files.push(("readme.spec.json".to_string(), "{}".to_string()));
        let hype_md = "# Demo\n\nA blazingly fast tool that seamlessly revolutionizes DX.\n\n```bash\n# blazing fast in fence is ignored\n```\n";
        let rep = audit_readme_with_files(hype_md, &files);
        assert!(rep.agent_license_readiness.has_gemini_extension);
        assert!(rep.agent_license_readiness.has_readme_spec);
        assert!(rep
            .agent_license_readiness
            .hype_phrases
            .contains(&"blazingly fast".to_string()));
        assert!(rep
            .agent_license_readiness
            .hype_phrases
            .contains(&"seamlessly".to_string()));
        assert!(rep
            .agent_license_readiness
            .readiness_summary
            .contains("gemini-extension.json: present"));
        assert!(rep
            .agent_license_readiness
            .readiness_summary
            .contains("readme.spec.json: present"));

        let clean = audit_readme_with_files(sample_gold_readme(), &files);
        assert!(clean.agent_license_readiness.hype_phrases.is_empty());
        assert_eq!(clean.score, 100);
    }
}
