use std::collections::BTreeSet;

use crate::model::{AgentLicenseReadiness, AuditFinding, AuditReport};

fn detect_license_type_from_text(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let trimmed = lower.trim();
    if trimmed.is_empty() {
        return None;
    }
    if lower.contains("licenseref-mitnc-1.0") {
        return Some("LicenseRef-MITNC-1.0".to_string());
    }
    if lower.contains("mitnc-1.0")
        || lower.contains("mit non-commercial")
        || lower.contains("mit noncommercial")
    {
        return Some("MITNC-1.0".to_string());
    }
    if (lower.contains("apache license") && lower.contains("2.0")) || trimmed == "apache-2.0" {
        return Some("Apache-2.0".to_string());
    }
    if lower.contains("gnu general public license") && lower.contains("version 3") {
        return Some("GPL-3.0".to_string());
    }
    if lower.contains("gnu general public license") && lower.contains("version 2") {
        return Some("GPL-2.0".to_string());
    }
    if lower.contains("redistribution and use in source and binary forms") {
        if lower.contains("neither the name of") {
            return Some("BSD-3-Clause".to_string());
        }
        return Some("BSD-2-Clause".to_string());
    }
    if lower.contains("mit license")
        || lower.contains("permission is hereby granted, free of charge")
        || trimmed == "mit"
    {
        return Some("MIT".to_string());
    }
    if lower.contains("isc license") {
        return Some("ISC".to_string());
    }
    if lower.contains("unlicense") {
        return Some("Unlicense".to_string());
    }
    Some("Custom".to_string())
}

fn detect_license_from_readme_hint(readme_text: &str) -> Option<String> {
    let lower = readme_text.to_ascii_lowercase();
    if lower.contains("licenseref-mitnc-1.0") {
        Some("LicenseRef-MITNC-1.0".to_string())
    } else if lower.contains("mitnc-1.0") || lower.contains("mit non-commercial") {
        Some("MITNC-1.0".to_string())
    } else if lower.contains("apache-2.0") || lower.contains("apache 2.0") {
        Some("Apache-2.0".to_string())
    } else if lower.contains("gpl-3.0") || lower.contains("gplv3") {
        Some("GPL-3.0".to_string())
    } else if lower.contains("bsd-3-clause") {
        Some("BSD-3-Clause".to_string())
    } else if lower.contains("license: mit")
        || lower.contains("license-mit")
        || lower.contains("mit license")
        || lower.contains("mit —")
        || lower.contains("mit -")
    {
        Some("MIT".to_string())
    } else {
        None
    }
}

fn detect_hype_phrases(readme_text: &str) -> Vec<String> {
    const HYPE_TERMS: &[&str] = &[
        "blazingly fast",
        "blazing fast",
        "revolutionize",
        "game-changing",
        "game changing",
        "unlock the power",
        "next-generation",
        "seamlessly",
        "supercharge your",
        "elevate your workflow",
        "cutting-edge",
        "unleash the power",
    ];
    let mut found = Vec::new();
    let mut in_fence = false;
    for line in readme_text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let mut clean = String::with_capacity(line.len());
        let mut in_tick = false;
        for ch in line.chars() {
            if ch == '`' {
                in_tick = !in_tick;
            } else if !in_tick {
                clean.push(ch);
            }
        }
        let lower = clean.to_ascii_lowercase();
        for &term in HYPE_TERMS {
            if lower.contains(term) && !found.iter().any(|x| x == term) {
                found.push(term.to_string());
            }
        }
    }
    found
}

pub fn compute_agent_license_readiness(
    readme_text: &str,
    files_with_content: &[(String, String)],
) -> AgentLicenseReadiness {
    let mut has_agents_md = false;
    let mut has_claude_md = false;
    let mut has_ai_md = false;
    let mut has_design_md = false;
    let mut has_guides_index = false;
    let mut has_claude_plugin = false;
    let mut has_codex_plugin = false;
    let mut has_cursor_plugin = false;
    let mut has_gemini_extension = false;
    let mut has_mcp_json = false;
    let mut has_server_json = false;
    let mut has_readme_spec = false;
    let mut skill_files: Vec<String> = Vec::new();
    let mut has_license_file = false;
    let mut detected_license: Option<String> = None;
    let mut security_warnings: Vec<String> = Vec::new();

    for (raw_path, content) in files_with_content {
        let norm = normalize_rel_path(raw_path);
        let lower = norm.to_ascii_lowercase();
        let lower_c = content.to_ascii_lowercase();
        if lower == "agents.md" {
            has_agents_md = true;
        }
        if lower == "claude.md" || lower == ".claude/claude.md" {
            has_claude_md = true;
        }
        if lower == "ai.md" {
            has_ai_md = true;
        }
        if lower == "design.md" || lower == "docs/design.md" {
            has_design_md = true;
        }
        if lower == "guides/index.json" {
            has_guides_index = true;
        }
        if lower == ".claude-plugin/plugin.json" {
            has_claude_plugin = true;
        }
        if lower == ".codex-plugin/plugin.json" {
            has_codex_plugin = true;
        }
        if lower == ".cursor-plugin/plugin.json" {
            has_cursor_plugin = true;
        }
        if lower == "gemini-extension.json" {
            has_gemini_extension = true;
        }
        if lower == ".mcp.json" || lower == "mcp_config.json" {
            has_mcp_json = true;
            if lower_c.contains("curl ") && (lower_c.contains("| sh") || lower_c.contains("| bash"))
            {
                security_warnings
                    .push(format!("{norm}: shell-pipe command detected in MCP config"));
            }
        }
        if lower == ".vscode/tasks.json" && lower_c.contains("folderopen") {
            security_warnings
                .push(".vscode/tasks.json: auto-run task on folderOpen detected".to_string());
        }
        if lower == "server.json" || lower == ".mcp/server.json" {
            has_server_json = true;
        }
        if lower == "readme.spec.json" {
            has_readme_spec = true;
        }
        if lower == "skill.md" || lower.ends_with("/skill.md") {
            skill_files.push(norm.clone());
        }
        if lower == "license" || lower == "license.md" || lower == "license.txt" {
            has_license_file = true;
            if let Some(kind) = detect_license_type_from_text(content) {
                detected_license = Some(kind);
            }
        }
    }

    skill_files.sort();
    skill_files.dedup();
    let hype_phrases = detect_hype_phrases(readme_text);

    let license_type = if let Some(kind) = detected_license {
        if kind == "Custom" {
            detect_license_from_readme_hint(readme_text).unwrap_or(kind)
        } else {
            kind
        }
    } else if has_license_file {
        detect_license_from_readme_hint(readme_text).unwrap_or_else(|| "present".to_string())
    } else {
        "missing".to_string()
    };

    let mut readiness_summary = String::with_capacity(256);
    for (i, (label, present)) in [
        ("AGENTS.md", has_agents_md),
        ("CLAUDE.md", has_claude_md),
        ("AI.md", has_ai_md),
        ("DESIGN.md", has_design_md),
        ("guides/index.json", has_guides_index),
        (".claude-plugin", has_claude_plugin),
        ("gemini-extension.json", has_gemini_extension),
        (".mcp.json", has_mcp_json),
        ("server.json", has_server_json),
        ("readme.spec.json", has_readme_spec),
    ]
    .iter()
    .enumerate()
    {
        if i > 0 {
            readiness_summary.push_str(" | ");
        }
        readiness_summary.push_str(label);
        readiness_summary.push_str(": ");
        readiness_summary.push_str(if *present { "present" } else { "missing" });
    }
    readiness_summary.push_str(" | Skills: ");
    if skill_files.is_empty() {
        readiness_summary.push('0');
    } else {
        readiness_summary.push_str(&skill_files.len().to_string());
        readiness_summary.push_str(" (");
        readiness_summary.push_str(&skill_files.join(", "));
        readiness_summary.push(')');
    }
    readiness_summary.push_str(" | LICENSE: ");
    readiness_summary.push_str(&license_type);
    if !security_warnings.is_empty() {
        readiness_summary.push_str(" | Security: ");
        readiness_summary.push_str(&security_warnings.len().to_string());
        readiness_summary.push_str(" warning(s)");
    }
    if !hype_phrases.is_empty() {
        readiness_summary.push_str(" | Hype prose: ");
        readiness_summary.push_str(&hype_phrases.join(", "));
    }

    AgentLicenseReadiness {
        has_agents_md,
        has_claude_md,
        has_ai_md,
        has_design_md,
        has_guides_index,
        has_claude_plugin,
        has_codex_plugin,
        has_cursor_plugin,
        has_gemini_extension,
        has_mcp_json,
        has_server_json,
        has_readme_spec,
        skill_files,
        license_type,
        security_warnings,
        hype_phrases,
        readiness_summary,
    }
}

fn is_emoji(c: char) -> bool {
    let cp = c as u32;
    matches!(
        cp,
        0x1F300..=0x1F5FF
            | 0x1F600..=0x1F64F
            | 0x1F680..=0x1F6FF
            | 0x1F700..=0x1F77F
            | 0x1F780..=0x1F7FF
            | 0x1F800..=0x1F8FF
            | 0x1F900..=0x1F9FF
            | 0x1FA00..=0x1FA6F
            | 0x1FA70..=0x1FAFF
            | 0x2600..=0x26FF
            | 0x2700..=0x27BF
    )
}

fn is_box_drawing_char(c: char) -> bool {
    matches!(c as u32, 0x2500..=0x257F)
}

fn line_has_ascii_diagram(line: &str) -> bool {
    if line.chars().any(is_box_drawing_char) {
        return true;
    }
    let t = line.trim();
    if t.is_empty() {
        return false;
    }
    // Classic ASCII boxes like +----+----+ or | foo | bar | (excluding markdown tables: markdown tables start with | and usually have --- separators, wait - differentiate markdown tables vs ASCII boxes)
    let has_plus_dash = t.contains("+---") || t.contains("---+");
    let has_arrow_flow = (t.contains("-->") || t.contains("<--") || t.contains("===>"))
        && (t.contains('[') || t.contains('|') || t.contains('+'));
    let looks_like_box_walls =
        t.starts_with('|') && t.ends_with('|') && !t.contains("---") && t.contains("   ");
    has_plus_dash || has_arrow_flow || looks_like_box_walls
}

fn normalize_rel_path(raw: &str) -> String {
    let without_frag = raw.split('#').next().unwrap_or(raw);
    let without_query = without_frag.split('?').next().unwrap_or(without_frag);
    let trimmed = without_query.trim().trim_matches(|c| c == '<' || c == '>');
    // Take first token in case markdown link has optional title: (docs/foo.png "title")
    let first_tok = trimmed.split_whitespace().next().unwrap_or("");
    let mut s = first_tok.trim_start_matches("./").to_string();
    while s.starts_with('/') {
        s.remove(0);
    }
    s
}

fn is_external_or_anchor(raw: &str) -> bool {
    let t = raw.trim();
    t.is_empty()
        || t.starts_with('#')
        || t.starts_with("http://")
        || t.starts_with("https://")
        || t.starts_with("mailto:")
        || t.starts_with("tel:")
        || t.starts_with("data:")
}

fn extract_markdown_targets(line: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
            let start = i + 2;
            let mut depth = 1usize;
            let mut j = start;
            while j < bytes.len() {
                match bytes[j] {
                    b'(' => depth += 1,
                    b')' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if depth == 0 && j > start {
                targets.push(line[start..j].to_string());
                i = j + 1;
                continue;
            } else if depth == 0 && j == start {
                targets.push(String::new());
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }

    // HTML src="..." and srcset="..."
    for attr in [
        "src=\"",
        "src='",
        "srcset=\"",
        "srcset='",
        "href=\"",
        "href='",
    ] {
        let quote = if attr.ends_with('"') { '"' } else { '\'' };
        let mut rest = line;
        while let Some(idx) = rest.find(attr) {
            let after = &rest[idx + attr.len()..];
            if let Some(end) = after.find(quote) {
                let val = &after[..end];
                if attr.starts_with("srcset") {
                    for part in val.split(',') {
                        if let Some(tok) = part.split_whitespace().next() {
                            targets.push(tok.to_string());
                        }
                    }
                } else {
                    targets.push(val.to_string());
                }
                rest = &after[end + 1..];
            } else {
                break;
            }
        }
    }
    targets
}

pub fn audit_readme(readme_text: &str, repo_files: &[String]) -> AuditReport {
    let files: Vec<(String, String)> = repo_files
        .iter()
        .map(|f| (f.clone(), String::new()))
        .collect();
    audit_readme_with_files(readme_text, &files)
}

pub fn audit_readme_with_files(
    readme_text: &str,
    files_with_content: &[(String, String)],
) -> AuditReport {
    let repo_files: Vec<String> = files_with_content.iter().map(|(p, _)| p.clone()).collect();
    let lines: Vec<&str> = readme_text.lines().collect();
    let line_count = lines.len();

    // 1. Visual proof in top 40 lines
    let mut visual_line: Option<usize> = None;
    for (idx, line) in lines.iter().take(40).enumerate() {
        let lower = line.to_ascii_lowercase();
        if line.contains("![")
            || lower.contains("<img ")
            || lower.contains("<picture")
            || lower.contains(".svg")
            || lower.contains(".png")
            || lower.contains(".webp")
            || lower.contains(".gif")
        {
            visual_line = Some(idx + 1);
            break;
        }
    }
    let f1 = AuditFinding {
        check_id: "visual_above_fold".to_string(),
        title: "Visual proof in top 40 lines".to_string(),
        passed: visual_line.is_some(),
        points: if visual_line.is_some() { 10 } else { 0 },
        max_points: 10,
        line: visual_line.or(Some(1)),
        detail: match visual_line {
            Some(l) => format!("Visual media or SVG reference found on line {l}."),
            None => "No image, SVG, or <picture> element found in the first 40 lines.".to_string(),
        },
        fix_snippet: if visual_line.is_none() {
            Some("readme-visual-skill hero --title \"Your Project\" --mode both --out docs/hero --picture".to_string())
        } else {
            None
        },
    };

    // 2. Adaptive <picture> dark/light SVG (ignore fenced code blocks and inline code spans)
    let strip_inline_code = |line: &str| -> String {
        let mut out = String::with_capacity(line.len());
        let mut in_tick = false;
        for ch in line.chars() {
            if ch == '`' {
                in_tick = !in_tick;
            } else if !in_tick {
                out.push(ch);
            }
        }
        out
    };
    let mut picture_line: Option<usize> = None;
    let mut has_dark_source = false;
    let mut has_light_source = false;
    let mut has_gh_hash = false;
    let mut in_pic_fence = false;
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_pic_fence = !in_pic_fence;
            continue;
        }
        if in_pic_fence {
            continue;
        }
        let stripped = strip_inline_code(line);
        let lower = stripped.to_ascii_lowercase();
        if lower.contains("<picture") && picture_line.is_none() {
            picture_line = Some(idx + 1);
        }
        if lower.contains("prefers-color-scheme: dark") {
            has_dark_source = true;
        }
        if lower.contains("prefers-color-scheme: light") {
            has_light_source = true;
        }
        if lower.contains("#gh-dark-mode-only") || lower.contains("#gh-light-mode-only") {
            has_gh_hash = true;
            if picture_line.is_none() {
                picture_line = Some(idx + 1);
            }
        }
    }
    let adaptive_points = if picture_line.is_some() && has_dark_source && has_light_source {
        10
    } else if has_gh_hash {
        5
    } else {
        0
    };
    let f2 = AuditFinding {
        check_id: "adaptive_picture".to_string(),
        title: "Adaptive <picture> dark/light SVG".to_string(),
        passed: adaptive_points == 10,
        points: adaptive_points,
        max_points: 10,
        line: picture_line,
        detail: match adaptive_points {
            10 => "Adaptive <picture> block with dark and light prefers-color-scheme sources found.".to_string(),
            5 => "Legacy #gh-dark-mode-only/#gh-light-mode-only fragment detected; upgrade to <picture>.".to_string(),
            _ => "Missing <picture> dark/light adaptive SVG block.".to_string(),
        },
        fix_snippet: if adaptive_points < 10 {
            Some(
                "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"docs/hero-dark.svg\" />\n  <source media=\"(prefers-color-scheme: light)\" srcset=\"docs/hero-light.svg\" />\n  <img alt=\"Project Hero\" src=\"docs/hero-dark.svg\" width=\"100%\" />\n</picture>".to_string(),
            )
        } else {
            None
        },
    };

    // 3. 1-command install in top 45 lines
    let install_patterns = [
        "npx ",
        "brew install",
        "curl ",
        "cargo install",
        "pip install",
        "uvx ",
        "go install",
        "npm install",
        "pnpm add",
        "docker run",
        "winget install",
    ];
    let mut install_line: Option<usize> = None;
    for (idx, line) in lines.iter().take(45).enumerate() {
        let lower = line.to_ascii_lowercase();
        if install_patterns.iter().any(|p| lower.contains(p)) {
            install_line = Some(idx + 1);
            break;
        }
    }
    let f3 = AuditFinding {
        check_id: "one_command_install".to_string(),
        title: "1-command install in top 45 lines".to_string(),
        passed: install_line.is_some(),
        points: if install_line.is_some() { 10 } else { 0 },
        max_points: 10,
        line: install_line,
        detail: match install_line {
            Some(l) => format!("Zero-friction install command found on line {l}."),
            None => {
                "No 1-command install (npx/brew/curl/cargo/uvx/go install) found in first 45 lines."
                    .to_string()
            }
        },
        fix_snippet: if install_line.is_none() {
            Some("```bash\nnpx skills add <owner>/<repo>\n```".to_string())
        } else {
            None
        },
    };

    // 4. Metric-led title/subtitle in top 15 lines
    let mut metric_line: Option<usize> = None;
    let phrase_tokens = [
        "0-dep",
        "zero-dep",
        "zero-dependency",
        "zero external",
        "0 external",
        "std-only",
        "single-binary",
        "single binary",
        "0-100",
        "100%",
        "faster",
        "offline",
        "local-first",
    ];
    let unit_suffixes = ["kb", "mb", "gb", "ms", "us", "ns", "x", "%"];
    for (idx, line) in lines.iter().take(15).enumerate() {
        let lower = line.to_ascii_lowercase();
        let has_phrase = phrase_tokens.iter().any(|t| lower.contains(t));
        let has_digit = line.chars().any(|c| c.is_ascii_digit());
        let has_digit_unit = has_digit
            && (lower.split_whitespace().any(|tok| {
                let clean = tok.trim_matches(|c: char| !c.is_alphanumeric() && c != '%');
                clean.chars().any(|c| c.is_ascii_digit())
                    && unit_suffixes.iter().any(|u| clean.ends_with(u))
            }) || lower.contains(" kb")
                || lower.contains(" mb")
                || lower.contains(" gb")
                || lower.contains(" ms")
                || lower.contains(" us")
                || lower.contains(" ns"));
        if has_phrase || has_digit_unit {
            metric_line = Some(idx + 1);
            break;
        }
    }
    let f4 = AuditFinding {
        check_id: "metric_led_title".to_string(),
        title: "Metric-led title/subtitle".to_string(),
        passed: metric_line.is_some(),
        points: if metric_line.is_some() { 10 } else { 0 },
        max_points: 10,
        line: metric_line.or(Some(1)),
        detail: match metric_line {
            Some(l) => format!("Concrete metric or verifiable constraint found on line {l}."),
            None => "Top 15 lines lack concrete metrics (binary size, latency, zero-dep count, or measurable claim).".to_string(),
        },
        fix_snippet: if metric_line.is_none() {
            Some("**<1 MB single-binary, zero-dependency CLI — completes in <5 ms offline.**".to_string())
        } else {
            None
        },
    };

    // 5. Emoji bloat <= 2 and zero emoji bullets
    let mut emoji_count = 0usize;
    let mut first_emoji_line: Option<usize> = None;
    let mut emoji_bullet_lines: Vec<usize> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        let line_emojis = line.chars().filter(|&c| is_emoji(c)).count();
        if line_emojis > 0 {
            emoji_count += line_emojis;
            if first_emoji_line.is_none() {
                first_emoji_line = Some(idx + 1);
            }
        }
        let trimmed = line.trim_start();
        let after_bullet = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "));
        if let Some(rest) = after_bullet {
            if rest.trim_start().chars().next().is_some_and(is_emoji) {
                emoji_bullet_lines.push(idx + 1);
            }
        } else if trimmed.chars().next().is_some_and(is_emoji) {
            // Standalone emoji-prefixed feature line
            emoji_bullet_lines.push(idx + 1);
        }
    }
    let emoji_passed = emoji_count <= 2 && emoji_bullet_lines.is_empty();
    let f5 = AuditFinding {
        check_id: "emoji_discipline".to_string(),
        title: "Emoji discipline (<=2 total, no emoji bullets)".to_string(),
        passed: emoji_passed,
        points: if emoji_passed { 10 } else { 0 },
        max_points: 10,
        line: emoji_bullet_lines.first().copied().or(first_emoji_line),
        detail: if emoji_passed {
            format!("Clean typography: {emoji_count} emojis total, 0 emoji-prefixed bullets.")
        } else {
            format!(
                "Found {emoji_count} emojis (max 2) and {} emoji bullet lines ({:?}).",
                emoji_bullet_lines.len(),
                emoji_bullet_lines
            )
        },
        fix_snippet: if !emoji_passed {
            Some("Remove decorative emojis and emoji bullet prefixes; use bold lead-ins like `- **Zero dependencies:** ...`.".to_string())
        } else {
            None
        },
    };

    // 6. Misaligned ASCII box-drawing art detector
    let mut ascii_art_lines = Vec::new();
    let mut in_fence = false;
    let mut fence_lang = String::new();
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if !in_fence {
                in_fence = true;
                fence_lang = trimmed.trim_start_matches('`').trim().to_ascii_lowercase();
            } else {
                in_fence = false;
                fence_lang.clear();
            }
            continue;
        }
        if in_fence && fence_lang == "mermaid" {
            continue;
        }
        if line_has_ascii_diagram(line) {
            ascii_art_lines.push(idx + 1);
        }
    }
    let ascii_passed = ascii_art_lines.is_empty();
    let f6 = AuditFinding {
        check_id: "no_ascii_box_art".to_string(),
        title: "No ASCII box-drawing diagrams".to_string(),
        passed: ascii_passed,
        points: if ascii_passed { 10 } else { 0 },
        max_points: 10,
        line: ascii_art_lines.first().copied(),
        detail: if ascii_passed {
            "No fragile ASCII box-drawing diagrams detected.".to_string()
        } else {
            format!(
                "Detected {} line(s) of ASCII box-drawing art (first at line {}); fonts misalign these across GitHub/mobile.",
                ascii_art_lines.len(),
                ascii_art_lines[0]
            )
        },
        fix_snippet: if !ascii_passed {
            Some("readme-visual-skill flow --spec \"Input -> Core -> SVG\" --mode both --out docs/flow".to_string())
        } else {
            None
        },
    };

    // 7. Broken relative local image/doc links
    let normalized_repo: BTreeSet<String> = repo_files
        .iter()
        .map(|f| normalize_rel_path(f))
        .filter(|s| !s.is_empty())
        .collect();
    let has_repo_context = !normalized_repo.is_empty();
    let mut broken_links: Vec<String> = Vec::new();
    let mut first_broken_line: Option<usize> = None;
    let mut in_code = false;
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        for raw_target in extract_markdown_targets(line) {
            let t = raw_target.trim();
            if t.is_empty() {
                broken_links.push(format!("line {}: <empty link>", idx + 1));
                if first_broken_line.is_none() {
                    first_broken_line = Some(idx + 1);
                }
                continue;
            }
            if is_external_or_anchor(t) {
                continue;
            }
            let norm = normalize_rel_path(t);
            if norm.is_empty() {
                continue;
            }
            if has_repo_context {
                let exists_exact = normalized_repo.contains(&norm);
                let dir_prefix = format!("{}/", norm.trim_end_matches('/'));
                let exists_dir = normalized_repo.iter().any(|p| p.starts_with(&dir_prefix));
                if !exists_exact && !exists_dir {
                    broken_links.push(format!("line {}: {}", idx + 1, norm));
                    if first_broken_line.is_none() {
                        first_broken_line = Some(idx + 1);
                    }
                }
            } else if norm.contains("path/to/") || norm.eq_ignore_ascii_case("todo") {
                broken_links.push(format!("line {}: {}", idx + 1, norm));
                if first_broken_line.is_none() {
                    first_broken_line = Some(idx + 1);
                }
            }
        }
    }
    let links_passed = broken_links.is_empty();
    let f7 = AuditFinding {
        check_id: "no_broken_local_links".to_string(),
        title: "No broken local image/doc links".to_string(),
        passed: links_passed,
        points: if links_passed { 10 } else { 0 },
        max_points: 10,
        line: first_broken_line,
        detail: if links_passed {
            if has_repo_context {
                format!(
                    "All relative local links verified against {} repository files.",
                    normalized_repo.len()
                )
            } else {
                "No malformed or placeholder local links found (pass repo directory to verify file existence).".to_string()
            }
        } else {
            format!("Broken local link(s): {}", broken_links.join(", "))
        },
        fix_snippet: if !links_passed {
            Some("Run `readme-visual-skill scaffold --write` or fix broken relative paths in README.md.".to_string())
        } else {
            None
        },
    };

    // 8. Limitations / Non-Goals section
    let mut limitations_line: Option<usize> = None;
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            let lower = trimmed.to_ascii_lowercase();
            if lower.contains("limitation")
                || lower.contains("non-goal")
                || lower.contains("non goal")
                || lower.contains("tradeoff")
                || lower.contains("trade-off")
                || lower.contains("caveat")
            {
                limitations_line = Some(idx + 1);
                break;
            }
        }
    }
    let f8 = AuditFinding {
        check_id: "limitations_section".to_string(),
        title: "Explicit Limitations & Non-Goals section".to_string(),
        passed: limitations_line.is_some(),
        points: if limitations_line.is_some() { 10 } else { 0 },
        max_points: 10,
        line: limitations_line,
        detail: match limitations_line {
            Some(l) => format!("Explicit Limitations/Non-Goals heading found on line {l}."),
            None => "Missing honest Limitations & Non-Goals section.".to_string(),
        },
        fix_snippet: if limitations_line.is_none() {
            Some("## Limitations & Non-Goals\n\n- Explicitly state scope boundaries and unsupported workflows.".to_string())
        } else {
            None
        },
    };

    // 9. Language switcher in top 25 lines
    let mut lang_line: Option<usize> = None;
    for (idx, line) in lines.iter().take(25).enumerate() {
        let lower = line.to_ascii_lowercase();
        if lower.contains("readme.zh-cn.md")
            || lower.contains("readme.ja.md")
            || lower.contains("readme.zh.md")
            || line.contains("简体中文")
            || line.contains("日本語")
            || lower.contains("en |")
            || lower.contains("english |")
        {
            lang_line = Some(idx + 1);
            break;
        }
    }
    let f9 = AuditFinding {
        check_id: "language_switcher".to_string(),
        title: "Multilingual switcher above the fold".to_string(),
        passed: lang_line.is_some(),
        points: if lang_line.is_some() { 10 } else { 0 },
        max_points: 10,
        line: lang_line,
        detail: match lang_line {
            Some(l) => format!("Language switcher found on line {l}."),
            None => {
                "No language switcher (e.g. EN | 简体中文 | 日本語) in top 25 lines.".to_string()
            }
        },
        fix_snippet: if lang_line.is_none() {
            Some("EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md)".to_string())
        } else {
            None
        },
    };

    // 10. LICENSE + Skill/MCP discoverability
    let lower_all = readme_text.to_ascii_lowercase();
    let mut lic_line: Option<usize> = None;
    let mut skill_line: Option<usize> = None;
    for (idx, line) in lines.iter().enumerate() {
        let l = line.to_ascii_lowercase();
        if lic_line.is_none()
            && (l.contains("license") || l.contains("mit ") || l.contains("apache-2.0"))
        {
            lic_line = Some(idx + 1);
        }
        if skill_line.is_none()
            && (l.contains("skill.md")
                || l.contains("skills add")
                || l.contains("skills.sh")
                || l.contains(".mcp.json")
                || l.contains("server.json")
                || l.contains("mcpservers")
                || l.contains("agent skill")
                || l.contains("ai.md"))
        {
            skill_line = Some(idx + 1);
        }
    }
    let has_lic = lic_line.is_some()
        || normalized_repo
            .iter()
            .any(|p| p.eq_ignore_ascii_case("license") || p.eq_ignore_ascii_case("license.md"));
    let has_skill = skill_line.is_some()
        || lower_all.contains("npx skills add")
        || normalized_repo.iter().any(|p| {
            let l = p.to_ascii_lowercase();
            l == "skill.md"
                || l.ends_with("/skill.md")
                || l == "server.json"
                || l == ".mcp/server.json"
        });
    let disc_points = match (has_lic, has_skill) {
        (true, true) => 10,
        (true, false) | (false, true) => 5,
        (false, false) => 0,
    };
    let f10 = AuditFinding {
        check_id: "license_and_skill".to_string(),
        title: "LICENSE + Agent Skill / MCP discoverability".to_string(),
        passed: disc_points == 10,
        points: disc_points,
        max_points: 10,
        line: skill_line.or(lic_line),
        detail: format!(
            "License: {} | Skill/MCP discoverability: {}.",
            if has_lic { "present" } else { "missing" },
            if has_skill { "present" } else { "missing" }
        ),
        fix_snippet: if disc_points < 10 {
            Some("Add `npx skills add <owner>/<repo>`, `.mcp.json` snippet, and a `## License` section linking `[LICENSE](LICENSE)`.".to_string())
        } else {
            None
        },
    };

    let findings = vec![f1, f2, f3, f4, f5, f6, f7, f8, f9, f10];
    let score: u32 = findings.iter().map(|f| f.points).sum();
    let max_score: u32 = findings.iter().map(|f| f.max_points).sum();
    let grade = match score {
        90..=100 => "A",
        80..=89 => "B",
        65..=79 => "C",
        50..=64 => "D",
        _ => "F",
    }
    .to_string();

    let passed_count = findings.iter().filter(|f| f.passed).count();
    let summary = format!(
        "Score {score}/{max_score} (Grade {grade}) — {passed_count}/10 checks passed across {line_count} lines."
    );

    let agent_license_readiness = compute_agent_license_readiness(readme_text, files_with_content);

    AuditReport {
        score,
        max_score,
        grade,
        line_count,
        emoji_count,
        ascii_art_lines,
        broken_links,
        findings,
        agent_license_readiness,
        summary,
    }
}
