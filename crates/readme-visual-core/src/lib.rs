pub mod audit;
pub mod json;
pub mod model;
pub mod scaffold;
pub mod svg;

pub use audit::audit_readme;
pub use model::{
    AuditFinding, AuditReport, BenchOptions, BenchRow, ColorMode, FlowOptions, HeroOptions,
    ProjectMetadata, ScaffoldBundle, Theme,
};
pub use scaffold::{inspect_project_files, scaffold_project};
pub use svg::{
    escape_xml, parse_bench_rows, render_bench_card_svg, render_flow_svg, render_hero_svg,
    render_picture_snippet,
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
}
