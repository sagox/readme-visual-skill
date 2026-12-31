use std::fmt::Write;

use crate::model::{
    palette_for, BenchOptions, BenchRow, FlowOptions, HeroOptions, IconsOptions, Palette, Theme,
};

pub fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\n' && c != '\r' && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

pub fn approx_text_width(s: &str, font_size: f64, mono: bool) -> f64 {
    if mono {
        let mut units = 0.0;
        for ch in s.chars() {
            if ch as u32 > 0x2E7F {
                units += 1.05;
            } else {
                units += 0.62;
            }
        }
        return units * font_size;
    }
    let mut units = 0.0;
    for ch in s.chars() {
        let w = if ch as u32 > 0x2E7F {
            1.02
        } else if matches!(
            ch,
            'i' | 'l' | 'I' | '!' | '.' | ',' | ':' | ';' | '|' | '\'' | ' '
        ) {
            0.30
        } else if matches!(
            ch,
            'f' | 'j' | 'r' | 't' | '(' | ')' | '[' | ']' | '-' | '/'
        ) {
            0.40
        } else if matches!(ch, 'm' | 'w' | 'M' | 'W' | '@' | '%' | '&') {
            0.84
        } else if ch.is_ascii_uppercase() {
            0.68
        } else {
            0.55
        };
        units += w;
    }
    units * font_size
}

fn wrap_lines(
    text: &str,
    max_width: f64,
    font_size: f64,
    mono: bool,
    max_lines: usize,
) -> Vec<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }

    let mut lines = Vec::new();
    let mut current = String::new();
    for word in words {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if approx_text_width(&candidate, font_size, mono) <= max_width || current.is_empty() {
            current = candidate;
        } else {
            lines.push(current);
            current = word.to_string();
            if lines.len() >= max_lines {
                break;
            }
        }
    }
    if lines.len() < max_lines && !current.is_empty() {
        lines.push(current);
    } else if lines.len() == max_lines && !current.is_empty() {
        // Ensure last line fits within max_width with ellipsis if truncated
        if let Some(last) = lines.last_mut() {
            if !last.ends_with("...") && trimmed.len() > last.len() {
                while approx_text_width(&format!("{last}..."), font_size, mono) > max_width
                    && last.len() > 3
                {
                    last.pop();
                }
                if !last.ends_with("...") {
                    last.push_str("...");
                }
            }
        }
    }

    for line in &mut lines {
        if approx_text_width(line, font_size, mono) > max_width {
            let mut clipped = line.clone();
            while approx_text_width(&format!("{clipped}..."), font_size, mono) > max_width
                && clipped.chars().count() > 3
            {
                clipped.pop();
            }
            clipped.push_str("...");
            *line = clipped;
        }
    }

    lines
}

pub fn render_picture_snippet(dark_path: &str, light_path: &str, alt: &str) -> String {
    format!(
        "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"{}\" />\n  <source media=\"(prefers-color-scheme: light)\" srcset=\"{}\" />\n  <img alt=\"{}\" src=\"{}\" width=\"100%\" />\n</picture>",
        escape_xml(dark_path),
        escape_xml(light_path),
        escape_xml(alt),
        escape_xml(dark_path),
    )
}

pub fn render_hero_svg(opts: &HeroOptions) -> String {
    let p = palette_for(opts.theme, opts.mode);
    let eyebrow = opts
        .eyebrow
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(match opts.theme {
            Theme::Terminal => "$ readme-visual-skill --mode hero",
            Theme::Editorial => "SPECIFICATION & VISUAL KIT",
            Theme::Obsidian => "OPEN SOURCE UTILITY",
            Theme::Swiss => "DETERMINISTIC VISUAL KIT",
        });

    let left_x = 64.0_f64;
    let max_text_w = 700.0_f64;

    // Auto-scale title font size so it fits comfortably on 1 line, or wrap cleanly to 2 lines
    let mut title_size = 48.0_f64;
    let mono_title = opts.theme == Theme::Terminal;
    while title_size > 30.0 && approx_text_width(&opts.title, title_size, mono_title) > max_text_w {
        title_size -= 2.0;
    }
    let title_lines = wrap_lines(&opts.title, max_text_w, title_size, mono_title, 2);

    let sub_size = 20.0_f64;
    let sub_lines = wrap_lines(&opts.subtitle, max_text_w, sub_size, false, 2);

    let mut svg = String::with_capacity(6144);
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1200 400\" width=\"1200\" height=\"400\" role=\"img\" aria-label=\"{}\">",
        escape_xml(&opts.title)
    );
    svg.push_str("  <defs>\n");
    let _ = write!(
        svg,
        "    <linearGradient id=\"hero-bg\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\n      <stop offset=\"0%\" stop-color=\"{}\"/>\n      <stop offset=\"100%\" stop-color=\"{}\"/>\n    </linearGradient>\n",
        p.bg_start, p.bg_end
    );
    let _ = write!(
        svg,
        "    <linearGradient id=\"hero-accent\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\">\n      <stop offset=\"0%\" stop-color=\"{}\"/>\n      <stop offset=\"100%\" stop-color=\"{}\"/>\n    </linearGradient>\n",
        p.accent, p.accent2
    );
    svg.push_str("    <pattern id=\"hero-grid\" width=\"40\" height=\"40\" patternUnits=\"userSpaceOnUse\">\n");
    let _ = writeln!(
        svg,
        "      <path d=\"M 40 0 L 0 0 0 40\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\" opacity=\"0.55\"/>",
        p.grid
    );
    svg.push_str("    </pattern>\n");
    svg.push_str("  </defs>\n");

    // Background + grid
    svg.push_str("  <rect width=\"1200\" height=\"400\" rx=\"16\" fill=\"url(#hero-bg)\"/>\n");
    svg.push_str("  <rect x=\"1\" y=\"1\" width=\"1198\" height=\"398\" rx=\"15\" fill=\"url(#hero-grid)\"/>\n");
    let _ = writeln!(
        svg,
        "  <rect x=\"1\" y=\"1\" width=\"1198\" height=\"398\" rx=\"15\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.5\"/>",
        p.border
    );

    // Theme-specific accent decoration
    render_theme_decor(&mut svg, opts.theme, &p);

    // Eyebrow pill (text starts at left_x + 26px with letter-spacing: 0.06em)
    let ey_tracking = eyebrow.chars().count().saturating_sub(1) as f64 * (12.0 * 0.06);
    let ey_text_w = approx_text_width(eyebrow, 12.0, true) * 1.05 + ey_tracking;
    let ey_w = (26.0 + ey_text_w + 18.0).clamp(110.0, 720.0);
    let _ = writeln!(
        svg,
        "  <rect x=\"{left_x}\" y=\"48\" width=\"{ey_w:.1}\" height=\"28\" rx=\"14\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        p.badge_bg, p.border
    );
    let _ = writeln!(
        svg,
        "  <circle cx=\"{:.1}\" cy=\"62\" r=\"4\" fill=\"{}\"/>",
        left_x + 15.0,
        p.accent
    );
    let _ = writeln!(
        svg,
        "  <text x=\"{:.1}\" y=\"66\" fill=\"{}\" font-family=\"{}\" font-size=\"12\" font-weight=\"600\" letter-spacing=\"0.06em\">{}</text>",
        left_x + 26.0,
        p.muted,
        p.font_mono,
        escape_xml(eyebrow)
    );

    // Title
    let mut cursor_y = 128.0_f64;
    for (idx, line) in title_lines.iter().enumerate() {
        let y = cursor_y + (idx as f64) * (title_size + 6.0);
        let _ = writeln!(
            svg,
            "  <text x=\"{left_x}\" y=\"{y:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"{title_size:.0}\" font-weight=\"700\" letter-spacing=\"-0.02em\">{}</text>",
            p.text,
            p.font_display,
            escape_xml(line)
        );
    }
    cursor_y += (title_lines.len().saturating_sub(1) as f64) * (title_size + 6.0) + 38.0;

    // Subtitle
    for (idx, line) in sub_lines.iter().enumerate() {
        let y = cursor_y + (idx as f64) * 28.0;
        let _ = writeln!(
            svg,
            "  <text x=\"{left_x}\" y=\"{y:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"{sub_size:.0}\" font-weight=\"400\">{}</text>",
            p.muted,
            p.font_display,
            escape_xml(line)
        );
    }

    // Right preview emblem card (x=812..1140, y=46..268)
    render_hero_right_card(&mut svg, opts, &p);

    // Auto-sized metric pill badges (bottom row, zero overlap)
    let mut pill_x = left_x;
    let mut pill_y = 316.0_f64;
    let max_pill_x = 1140.0_f64;
    let gap = 12.0_f64;
    let pill_h = 34.0_f64;

    for (idx, metric) in opts.metrics.iter().enumerate() {
        let label = metric.trim();
        if label.is_empty() {
            continue;
        }
        let pw = (26.0 + approx_text_width(label, 13.0, true) + 18.0).min(480.0);
        if pill_x + pw > max_pill_x {
            if pill_y < 340.0 {
                pill_x = left_x;
                pill_y = 356.0;
            } else {
                break;
            }
        }
        let dot_color = match idx % 3 {
            0 => p.good,
            1 => p.accent2,
            _ => p.accent,
        };
        let _ = writeln!(
            svg,
            "  <rect x=\"{pill_x:.1}\" y=\"{pill_y:.1}\" width=\"{pw:.1}\" height=\"{pill_h:.1}\" rx=\"8\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            p.badge_bg, p.border
        );
        let _ = writeln!(
            svg,
            "  <circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{dot_color}\"/>",
            pill_x + 15.0,
            pill_y + pill_h / 2.0
        );
        let _ = writeln!(
            svg,
            "  <text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"13\" font-weight=\"600\">{}</text>",
            pill_x + 26.0,
            pill_y + 21.5,
            p.badge_text,
            p.font_mono,
            escape_xml(label)
        );
        pill_x += pw + gap;
    }

    svg.push_str("</svg>\n");
    svg
}

fn render_theme_decor(svg: &mut String, theme: Theme, p: &Palette) {
    match theme {
        Theme::Swiss => {
            svg.push_str(
                "  <rect x=\"24\" y=\"44\" width=\"6\" height=\"312\" rx=\"3\" fill=\"url(#hero-accent)\"/>\n",
            );
            let _ = writeln!(
                svg,
                "  <line x1=\"64\" y1=\"286\" x2=\"760\" y2=\"286\" stroke=\"{}\" stroke-width=\"1\" stroke-dasharray=\"4 4\"/>",
                p.border
            );
        }
        Theme::Obsidian => {
            let _ = writeln!(
                svg,
                "  <circle cx=\"980\" cy=\"110\" r=\"210\" fill=\"{}\" opacity=\"0.08\"/>",
                p.accent
            );
            let _ = writeln!(
                svg,
                "  <circle cx=\"1060\" cy=\"260\" r=\"160\" fill=\"{}\" opacity=\"0.08\"/>",
                p.accent2
            );
            svg.push_str(
                "  <rect x=\"0\" y=\"0\" width=\"1200\" height=\"4\" rx=\"2\" fill=\"url(#hero-accent)\"/>\n",
            );
        }
        Theme::Editorial => {
            let _ = writeln!(
                svg,
                "  <line x1=\"40\" y1=\"24\" x2=\"1160\" y2=\"24\" stroke=\"{}\" stroke-width=\"1\"/>",
                p.border
            );
            let _ = writeln!(
                svg,
                "  <line x1=\"40\" y1=\"376\" x2=\"1160\" y2=\"376\" stroke=\"{}\" stroke-width=\"1\"/>",
                p.border
            );
            let _ = writeln!(
                svg,
                "  <rect x=\"64\" y=\"284\" width=\"120\" height=\"3\" fill=\"{}\"/>",
                p.accent
            );
        }
        Theme::Terminal => {
            let _ = writeln!(
                svg,
                "  <rect x=\"1\" y=\"1\" width=\"1198\" height=\"30\" rx=\"15\" fill=\"{}\"/>",
                p.surface_alt
            );
            let _ = write!(
                svg,
                "  <circle cx=\"24\" cy=\"16\" r=\"5\" fill=\"{}\"/>\n  <circle cx=\"42\" cy=\"16\" r=\"5\" fill=\"{}\"/>\n  <circle cx=\"60\" cy=\"16\" r=\"5\" fill=\"{}\"/>\n",
                p.warn, p.accent2, p.good
            );
        }
    }
}

fn render_hero_right_card(svg: &mut String, opts: &HeroOptions, p: &Palette) {
    let x = 816.0_f64;
    let y = 48.0_f64;
    let w = 320.0_f64;
    let h = 232.0_f64;

    let _ = writeln!(
        svg,
        "  <rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"12\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.2\"/>",
        p.surface, p.border
    );

    // Top bar inside preview card
    let mode_tag = format!(
        "{} · {}",
        opts.theme.as_str().to_ascii_uppercase(),
        opts.mode.as_str().to_ascii_uppercase()
    );
    let _ = writeln!(
        svg,
        "  <text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"{}\" font-size=\"11\" font-weight=\"600\" letter-spacing=\"0.08em\">{}</text>",
        x + 18.0,
        y + 26.0,
        p.muted,
        p.font_mono,
        escape_xml(&mode_tag)
    );
    let _ = writeln!(
        svg,
        "  <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        x + 16.0,
        y + 38.0,
        x + w - 16.0,
        y + 38.0,
        p.border
    );

    // Mini pipeline nodes inside right card
    let ny = y + 60.0;
    for (idx, lbl) in ["INPUT", "CORE", "SVG"].iter().enumerate() {
        let nx = x + 18.0 + (idx as f64) * 98.0;
        let _ = writeln!(
            svg,
            "  <rect x=\"{nx}\" y=\"{ny}\" width=\"78\" height=\"32\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            p.surface_alt,
            if idx == 2 { p.accent } else { p.border }
        );
        let _ = writeln!(
            svg,
            "  <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"{}\" font-family=\"{}\" font-size=\"11\" font-weight=\"700\">{lbl}</text>",
            nx + 39.0,
            ny + 20.0,
            p.text,
            p.font_mono
        );
        if idx < 2 {
            let ax1 = nx + 78.0;
            let ax2 = nx + 98.0;
            let ay = ny + 16.0;
            let _ = writeln!(
                svg,
                "  <line x1=\"{ax1}\" y1=\"{ay}\" x2=\"{ax2}\" y2=\"{ay}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                p.accent2
            );
        }
    }

    // Mini horizontal bars inside right card
    let bars = [(0.92, p.good), (0.64, p.accent2), (0.36, p.accent)];
    for (i, (ratio, col)) in bars.iter().enumerate() {
        let by = y + 124.0 + (i as f64) * 28.0;
        let track_w = w - 36.0;
        let fill_w = track_w * ratio;
        let _ = writeln!(
            svg,
            "  <rect x=\"{}\" y=\"{by}\" width=\"{track_w}\" height=\"12\" rx=\"6\" fill=\"{}\"/>",
            x + 18.0,
            p.surface_alt
        );
        let _ = writeln!(
            svg,
            "  <rect x=\"{}\" y=\"{by}\" width=\"{fill_w:.1}\" height=\"12\" rx=\"6\" fill=\"{col}\"/>",
            x + 18.0
        );
    }

    let _ = writeln!(
        svg,
        "  <text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"{}\" font-size=\"11\">prefers-color-scheme: {}</text>",
        x + 18.0,
        y + h - 18.0,
        p.muted,
        p.font_mono,
        opts.mode.as_str()
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrandMark {
    RustGear,
    GoWave,
    PythonSnake,
    CodeSquare,
    ReactAtom,
    NextCircleN,
    SvelteRibbon,
    VueChevron,
    TailwindWind,
    LightningBolt,
    TerminalPrompt,
    DockerContainers,
    K8sHelm,
    TerraformCubes,
    CloudArch,
    PrismDelta,
    DbCylinder,
    RedisLayers,
    KeyRing,
    SignalBars,
    Pinwheel,
    GraphMesh,
    WasmBlock,
    ClaudeBurst,
    OpenAiKnot,
    GeminiAstroid,
    CursorPointer,
    McpBridge,
    GitBranch,
    BloodDrop,
    HonoFlame,
    TurboOrbit,
    BiomeBlock,
    InngestStep,
    HerdTriangle,
    AlmaPetal,
    TypstSerif,
    AsepritePixel,
    TrinoOrbit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StackBadge {
    code: String,
    bg: &'static str,
    fg: &'static str,
    mark: BrandMark,
}

const BADGE_TABLE: &[(&str, &str, &str, &str, BrandMark)] = &[
    (
        "rust|rs|cargo",
        "RS",
        "#ea580c",
        "#ffffff",
        BrandMark::RustGear,
    ),
    ("go|golang", "GO", "#0891b2", "#ffffff", BrandMark::GoWave),
    (
        "python|py|pyproject",
        "PY",
        "#eab308",
        "#0f172a",
        BrandMark::PythonSnake,
    ),
    (
        "ts|typescript",
        "TS",
        "#2563eb",
        "#ffffff",
        BrandMark::CodeSquare,
    ),
    (
        "js|javascript|node|nodejs|node.js",
        "JS",
        "#facc15",
        "#0f172a",
        BrandMark::CodeSquare,
    ),
    (
        "react|jsx|tsx",
        "RE",
        "#06b6d4",
        "#0f172a",
        BrandMark::ReactAtom,
    ),
    (
        "nextjs|next.js|next",
        "NX",
        "#18181b",
        "#ffffff",
        BrandMark::NextCircleN,
    ),
    (
        "svelte|sveltekit",
        "SV",
        "#ff3e00",
        "#ffffff",
        BrandMark::SvelteRibbon,
    ),
    (
        "vue|vuejs|nuxt",
        "VU",
        "#42b883",
        "#0f172a",
        BrandMark::VueChevron,
    ),
    (
        "tailwind|tailwindcss",
        "TW",
        "#06b6d4",
        "#0f172a",
        BrandMark::TailwindWind,
    ),
    (
        "vite|vitejs",
        "VT",
        "#646cff",
        "#ffffff",
        BrandMark::LightningBolt,
    ),
    ("bun", "BN", "#fbf0df", "#0f172a", BrandMark::TerminalPrompt),
    (
        "deno",
        "DN",
        "#111827",
        "#ffffff",
        BrandMark::TerminalPrompt,
    ),
    (
        "docker|container|dockerfile",
        "DK",
        "#0284c7",
        "#ffffff",
        BrandMark::DockerContainers,
    ),
    (
        "kubernetes|k8s",
        "K8",
        "#326ce5",
        "#ffffff",
        BrandMark::K8sHelm,
    ),
    ("helm", "HM", "#0f1689", "#ffffff", BrandMark::K8sHelm),
    (
        "argo|argocd",
        "AR",
        "#ef7b4d",
        "#ffffff",
        BrandMark::PrismDelta,
    ),
    (
        "terraform|tf|opentofu",
        "TF",
        "#7b42bc",
        "#ffffff",
        BrandMark::TerraformCubes,
    ),
    ("aws", "AW", "#ff9900", "#0f172a", BrandMark::CloudArch),
    ("gcp", "GC", "#4285f4", "#ffffff", BrandMark::CloudArch),
    ("vercel", "VC", "#18181b", "#ffffff", BrandMark::PrismDelta),
    (
        "cloudflare|cf|workers|wrangler",
        "CF",
        "#f38020",
        "#ffffff",
        BrandMark::CloudArch,
    ),
    (
        "postgres|postgresql|psql|pg",
        "PG",
        "#336791",
        "#ffffff",
        BrandMark::DbCylinder,
    ),
    ("neon", "NE", "#00e599", "#0f172a", BrandMark::LightningBolt),
    (
        "supabase|supa",
        "SB",
        "#16a34a",
        "#ffffff",
        BrandMark::LightningBolt,
    ),
    ("sqlite", "SQ", "#0f766e", "#ffffff", BrandMark::DbCylinder),
    ("duckdb", "DD", "#f59e0b", "#0f172a", BrandMark::DbCylinder),
    ("redis", "RD", "#dc2626", "#ffffff", BrandMark::RedisLayers),
    ("drizzle", "DZ", "#84cc16", "#0f172a", BrandMark::DbCylinder),
    ("prisma", "PR", "#0c344b", "#ffffff", BrandMark::PrismDelta),
    ("clerk", "CK", "#6c47ff", "#ffffff", BrandMark::KeyRing),
    ("stripe", "ST", "#635bff", "#ffffff", BrandMark::SignalBars),
    ("airflow", "AF", "#017cee", "#ffffff", BrandMark::Pinwheel),
    (
        "spark|pyspark",
        "SP",
        "#e25a1c",
        "#ffffff",
        BrandMark::ClaudeBurst,
    ),
    ("kafka", "KF", "#231f20", "#ffffff", BrandMark::GraphMesh),
    (
        "graphql|gql",
        "GQ",
        "#e10098",
        "#ffffff",
        BrandMark::GraphMesh,
    ),
    ("grpc", "GR", "#244c5a", "#ffffff", BrandMark::McpBridge),
    (
        "wasm|webassembly",
        "WA",
        "#7c3aed",
        "#ffffff",
        BrandMark::WasmBlock,
    ),
    (
        "claude|claude-code",
        "CL",
        "#d97706",
        "#ffffff",
        BrandMark::ClaudeBurst,
    ),
    (
        "anthropic",
        "AN",
        "#d97706",
        "#ffffff",
        BrandMark::ClaudeBurst,
    ),
    ("codex", "CX", "#10b981", "#0f172a", BrandMark::OpenAiKnot),
    ("openai", "OA", "#10a37f", "#ffffff", BrandMark::OpenAiKnot),
    (
        "gemini",
        "GM",
        "#4285f4",
        "#ffffff",
        BrandMark::GeminiAstroid,
    ),
    (
        "cursor",
        "CR",
        "#4f46e5",
        "#ffffff",
        BrandMark::CursorPointer,
    ),
    (
        "mcp|model-context-protocol",
        "MC",
        "#8b5cf6",
        "#ffffff",
        BrandMark::McpBridge,
    ),
    (
        "github|gh|actions",
        "GH",
        "#334155",
        "#ffffff",
        BrandMark::GitBranch,
    ),
    (
        "linux|ubuntu|debian|bash|shell",
        "LX",
        "#475569",
        "#ffffff",
        BrandMark::TerminalPrompt,
    ),
    (
        "blood|bloodlang",
        "BL",
        "#dc2626",
        "#ffffff",
        BrandMark::BloodDrop,
    ),
    (
        "hono|honojs",
        "HN",
        "#e36002",
        "#ffffff",
        BrandMark::HonoFlame,
    ),
    (
        "turborepo|turbo",
        "TB",
        "#ef4444",
        "#ffffff",
        BrandMark::TurboOrbit,
    ),
    (
        "biome|biomejs",
        "BM",
        "#60a5fa",
        "#0f172a",
        BrandMark::BiomeBlock,
    ),
    (
        "inngest",
        "IG",
        "#0f172a",
        "#ffffff",
        BrandMark::InngestStep,
    ),
    ("herdr", "HD", "#10b981", "#0f172a", BrandMark::HerdTriangle),
    (
        "alma|almalinux",
        "AL",
        "#0ea5e9",
        "#ffffff",
        BrandMark::AlmaPetal,
    ),
    ("typst", "TY", "#239dad", "#ffffff", BrandMark::TypstSerif),
    (
        "aseprite",
        "AS",
        "#7d929e",
        "#ffffff",
        BrandMark::AsepritePixel,
    ),
    (
        "presto|prestodb",
        "PS",
        "#5890ff",
        "#ffffff",
        BrandMark::TrinoOrbit,
    ),
    (
        "trino|trinodb",
        "TR",
        "#dd00a1",
        "#ffffff",
        BrandMark::TrinoOrbit,
    ),
];

fn lookup_builtin_badge(token: &str) -> Option<StackBadge> {
    for &(keys, code, bg, fg, mark) in BADGE_TABLE {
        if keys.split('|').any(|k| k == token) {
            return Some(StackBadge {
                code: code.to_string(),
                bg,
                fg,
                mark,
            });
        }
    }
    None
}

fn resolve_stack_badge(label: &str, explicit_tag: Option<&str>) -> Option<StackBadge> {
    if let Some(raw_tag) = explicit_tag {
        let norm = raw_tag.trim().to_ascii_lowercase();
        if norm.is_empty() {
            return None;
        }
        if let Some(badge) = lookup_builtin_badge(&norm) {
            return Some(badge);
        }
        let code: String = norm
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(4)
            .collect::<String>()
            .to_ascii_uppercase();
        if code.is_empty() {
            return None;
        }
        return Some(StackBadge {
            code,
            bg: "#475569",
            fg: "#ffffff",
            mark: BrandMark::CodeSquare,
        });
    }

    let lower = label.to_ascii_lowercase();
    for (phrase, key) in [
        ("next.js", "nextjs"),
        ("node.js", "nodejs"),
        ("claude code", "claude"),
        ("tailwind css", "tailwind"),
        ("argo cd", "argo"),
        ("apache spark", "spark"),
        ("apache airflow", "airflow"),
        ("google cloud", "gcp"),
    ] {
        if lower.contains(phrase) {
            return lookup_builtin_badge(key);
        }
    }
    for tok in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
        if tok.is_empty() {
            continue;
        }
        if let Some(badge) = lookup_builtin_badge(tok) {
            return Some(badge);
        }
    }
    None
}

fn parse_node_annotations(raw: &str) -> (String, Option<String>, Option<String>) {
    let mut clean_parts: Vec<&str> = Vec::new();
    let mut tag_opt: Option<String> = None;
    let mut group_opt: Option<String> = None;
    let mut rest = raw.trim();

    while let Some(open) = rest.find('[') {
        let before = rest[..open].trim();
        if !before.is_empty() {
            clean_parts.push(before);
        }
        if let Some(close_rel) = rest[open + 1..].find(']') {
            let close = open + 1 + close_rel;
            let inner = rest[open + 1..close].trim();
            if let Some(grp) = inner
                .strip_prefix("group:")
                .or_else(|| inner.strip_prefix("GROUP:"))
                .or_else(|| inner.strip_prefix("cluster:"))
            {
                let g = grp.trim();
                if !g.is_empty() {
                    group_opt = Some(g.to_string());
                }
            } else if !inner.is_empty() && tag_opt.is_none() {
                tag_opt = Some(inner.to_string());
            }
            rest = rest[close + 1..].trim();
        } else {
            clean_parts.push(rest[open..].trim());
            rest = "";
            break;
        }
    }
    if !rest.is_empty() {
        clean_parts.push(rest);
    }

    let label = if clean_parts.is_empty() {
        tag_opt.clone().unwrap_or_default()
    } else {
        clean_parts.join(" ")
    };
    (label, tag_opt, group_opt)
}

fn render_brand_mark_scaled(
    svg: &mut String,
    mark: BrandMark,
    cx: f64,
    cy: f64,
    fg: &str,
    scale: f64,
) {
    let shape = match mark {
        BrandMark::RustGear => concat!(
            "    <circle cx=\"0\" cy=\"0\" r=\"3.4\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-dasharray=\"1.8 1.2\" opacity=\"0.96\"/>\n",
            "    <circle cx=\"0\" cy=\"0\" r=\"1.4\" fill=\"currentColor\" opacity=\"0.96\"/>\n",
        ),
        BrandMark::GoWave => "    <path d=\"M -4.2 -2.0 L -1.4 -2.0 M -4.8 0 L -1.8 0 M 0.6 -2.2 A 2.6 2.6 0 1 1 0.6 2.2\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::PythonSnake => "    <path d=\"M -3.2 -3.4 h 3.2 v 2.6 h -3.2 z M -0.2 0.6 h 3.2 v 2.6 h -3.2 z\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" stroke-linejoin=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::CodeSquare => concat!(
            "    <rect x=\"-4.1\" y=\"-4.1\" width=\"8.2\" height=\"8.2\" rx=\"1.6\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" opacity=\"0.92\"/>\n",
            "    <path d=\"M -1.4 -1.7 L 1.4 0 L -1.4 1.7\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.2\" stroke-linecap=\"round\" opacity=\"0.92\"/>\n",
        ),
        BrandMark::ReactAtom => concat!(
            "    <ellipse cx=\"0\" cy=\"0\" rx=\"4.6\" ry=\"1.9\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.1\" opacity=\"0.92\"/>\n",
            "    <ellipse cx=\"0\" cy=\"0\" rx=\"4.6\" ry=\"1.9\" transform=\"rotate(60)\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.1\" opacity=\"0.92\"/>\n",
            "    <ellipse cx=\"0\" cy=\"0\" rx=\"4.6\" ry=\"1.9\" transform=\"rotate(120)\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.1\" opacity=\"0.92\"/>\n",
            "    <circle cx=\"0\" cy=\"0\" r=\"1.1\" fill=\"currentColor\"/>\n",
        ),
        BrandMark::NextCircleN => concat!(
            "    <circle cx=\"0\" cy=\"0\" r=\"4.3\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" opacity=\"0.95\"/>\n",
            "    <path d=\"M -1.8 2.0 L -1.8 -2.0 L 2.4 2.8 M 1.8 -2.0 L 1.8 0.5\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.25\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::SvelteRibbon => "    <path d=\"M 2.4 -3.2 C -3.2 -3.6, -3.0 -0.5, 0 0 C 3.0 0.5, 3.2 3.6, -2.4 3.2\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::VueChevron => "    <path d=\"M -4.0 -3.0 L 0 3.8 L 4.0 -3.0 M -2.0 -3.0 L 0 1.0 L 2.0 -3.0\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.35\" stroke-linecap=\"round\" stroke-linejoin=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::TailwindWind => "    <path d=\"M -4.2 -1.4 Q -2.1 -3.6 0 -1.4 T 4.2 -1.4 M -4.2 1.9 Q -2.1 -0.3 0 1.9 T 4.2 1.9\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.35\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::LightningBolt => "    <polygon points=\"0.6,-4.4 -3.2,0.4 -0.3,0.4 -0.9,4.4 3.2,-0.4 0.3,-0.4\" fill=\"currentColor\" opacity=\"0.96\"/>\n",
        BrandMark::TerminalPrompt => "    <path d=\"M -3.6 -2.4 L -1.0 0 L -3.6 2.4 M 0.2 2.4 L 3.6 2.4\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linecap=\"round\" stroke-linejoin=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::DockerContainers => concat!(
            "    <rect x=\"-3.8\" y=\"-2.8\" width=\"2.3\" height=\"2.0\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <rect x=\"-1.0\" y=\"-2.8\" width=\"2.3\" height=\"2.0\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <rect x=\"-1.0\" y=\"-0.3\" width=\"2.3\" height=\"2.0\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <rect x=\"1.8\" y=\"-0.3\" width=\"2.3\" height=\"2.0\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <path d=\"M -4.3 2.6 Q 0 4.2 4.3 2.6\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::K8sHelm => concat!(
            "    <polygon points=\"0,-4.1 3.2,-2.5 4.0,1.0 1.8,3.8 -1.8,3.8 -4.0,1.0 -3.2,-2.5\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.25\" opacity=\"0.95\"/>\n",
            "    <circle cx=\"0\" cy=\"0\" r=\"1.5\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.2\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::TerraformCubes => concat!(
            "    <polygon points=\"-3.8,-3.6 -1.2,-2.2 -1.2,0.6 -3.8,-0.8\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <polygon points=\"-0.5,-2.0 2.1,-0.6 2.1,2.2 -0.5,0.8\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <polygon points=\"-0.5,1.4 2.1,2.8 2.1,4.4 -0.5,3.0\" fill=\"currentColor\" opacity=\"0.78\"/>\n",
        ),
        BrandMark::CloudArch => "    <path d=\"M -3.6 2.4 A 2.2 2.2 0 0 1 -2.2 -1.6 A 2.6 2.6 0 0 1 2.4 -1.2 A 2.0 2.0 0 0 1 3.6 2.4 Z\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" stroke-linejoin=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::PrismDelta => "    <polygon points=\"0,-3.9 4.1,3.3 -4.1,3.3\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
        BrandMark::DbCylinder => concat!(
            "    <ellipse cx=\"0\" cy=\"-2.4\" rx=\"3.8\" ry=\"1.7\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" opacity=\"0.95\"/>\n",
            "    <path d=\"M -3.8 -2.4 L -3.8 2.4 A 3.8 1.7 0 0 0 3.8 2.4 L 3.8 -2.4\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::RedisLayers => concat!(
            "    <polygon points=\"0,-4.0 4.0,-2.3 0,-0.6 -4.0,-2.3\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <path d=\"M -3.8 0.6 L 0 2.4 L 3.8 0.6 M -3.8 2.4 L 0 4.2 L 3.8 2.4\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.2\" opacity=\"0.9\"/>\n",
        ),
        BrandMark::KeyRing => concat!(
            "    <circle cx=\"-1.5\" cy=\"0\" r=\"2.3\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.35\" opacity=\"0.95\"/>\n",
            "    <path d=\"M 0.8 0 L 4.0 0 L 4.0 1.8\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.35\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::SignalBars => "    <path d=\"M -3.0 -2.6 L 3.0 -3.6 M -3.0 0 L 3.0 -1.0 M -3.0 2.8 L 3.0 1.8\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::Pinwheel => "    <path d=\"M 0 0 L 0 -4.0 A 2.0 2.0 0 0 1 2.8 -2.0 Z M 0 0 L 4.0 0 A 2.0 2.0 0 0 1 2.0 2.8 Z M 0 0 L 0 4.0 A 2.0 2.0 0 0 1 -2.8 2.0 Z\" fill=\"currentColor\" opacity=\"0.92\"/>\n",
        BrandMark::GraphMesh => concat!(
            "    <polygon points=\"0,-3.8 3.4,-1.8 3.4,1.8 0,3.8 -3.4,1.8 -3.4,-1.8\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.2\" opacity=\"0.92\"/>\n",
            "    <circle cx=\"0\" cy=\"-3.8\" r=\"1.2\" fill=\"currentColor\"/><circle cx=\"3.4\" cy=\"1.8\" r=\"1.2\" fill=\"currentColor\"/><circle cx=\"-3.4\" cy=\"1.8\" r=\"1.2\" fill=\"currentColor\"/>\n",
        ),
        BrandMark::WasmBlock => "    <path d=\"M -3.8 -3.4 L -1.2 -3.4 A 1.3 1.3 0 0 0 1.2 -3.4 L 3.8 -3.4 L 3.8 3.6 L -3.8 3.6 Z\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.35\" stroke-linejoin=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::ClaudeBurst => "    <path d=\"M 0 -4.2 L 0 4.2 M -4.2 0 L 4.2 0 M -2.9 -2.9 L 2.9 2.9 M -2.9 2.9 L 2.9 -2.9\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::OpenAiKnot => concat!(
            "    <circle cx=\"0\" cy=\"0\" r=\"3.7\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" stroke-dasharray=\"2.6 1.3\" opacity=\"0.95\"/>\n",
            "    <polygon points=\"0,-1.8 1.7,1.2 -1.7,1.2\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.1\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::GeminiAstroid => "    <path d=\"M 0 -4.3 Q 0 0 4.3 0 Q 0 0 0 4.3 Q 0 0 -4.3 0 Q 0 0 0 -4.3 Z\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
        BrandMark::CursorPointer => "    <polygon points=\"-3.0,-3.6 3.6,0.2 -0.2,1.0 -2.0,3.8\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
        BrandMark::McpBridge => concat!(
            "    <circle cx=\"-2.5\" cy=\"0\" r=\"2.0\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <circle cx=\"2.5\" cy=\"0\" r=\"2.0\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
            "    <line x1=\"-1.2\" y1=\"0\" x2=\"1.2\" y2=\"0\" stroke=\"currentColor\" stroke-width=\"1.4\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::GitBranch => concat!(
            "    <circle cx=\"-2.2\" cy=\"-2.6\" r=\"1.3\" fill=\"currentColor\"/><circle cx=\"-2.2\" cy=\"2.6\" r=\"1.3\" fill=\"currentColor\"/><circle cx=\"2.4\" cy=\"-0.4\" r=\"1.3\" fill=\"currentColor\"/>\n",
            "    <path d=\"M -2.2 -2.0 L -2.2 2.0 M -2.2 1.0 Q 0 0 2.0 -0.2\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.25\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::BloodDrop => "    <path d=\"M 0 -4.1 C 3.6 0.5, 3.2 3.9, 0 3.9 C -3.2 3.9, -3.6 0.5, 0 -4.1 Z\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
        BrandMark::HonoFlame => "    <path d=\"M 0.4 -4.3 C 2.8 -1.8, 3.8 0.4, 2.8 2.6 C 1.8 4.2, -1.6 4.3, -2.8 2.4 C -3.7 0.8, -2.2 -1.2, -0.8 -2.0 C -1.0 -0.4, 0.4 -0.6, 0.4 -4.3 Z\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
        BrandMark::TurboOrbit => concat!(
            "    <circle cx=\"0\" cy=\"0\" r=\"3.9\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-dasharray=\"5.2 2.2\" opacity=\"0.95\"/>\n",
            "    <circle cx=\"0\" cy=\"0\" r=\"1.6\" fill=\"currentColor\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::BiomeBlock => concat!(
            "    <path d=\"M -3.4 3.4 L 0.2 -3.6 L 3.8 3.4 Z\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linejoin=\"round\" opacity=\"0.95\"/>\n",
            "    <line x1=\"-2.0\" y1=\"1.2\" x2=\"2.4\" y2=\"1.2\" stroke=\"currentColor\" stroke-width=\"1.3\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::InngestStep => concat!(
            "    <rect x=\"-3.9\" y=\"-3.9\" width=\"7.8\" height=\"7.8\" rx=\"1.8\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" opacity=\"0.95\"/>\n",
            "    <path d=\"M -1.8 1.5 L -0.3 1.5 L 0.4 -1.5 L 2.0 -1.5\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" opacity=\"0.95\"/>\n",
        ),
        BrandMark::HerdTriangle => concat!(
            "    <circle cx=\"0\" cy=\"-2.8\" r=\"1.4\" fill=\"currentColor\"/><circle cx=\"-2.6\" cy=\"2.2\" r=\"1.4\" fill=\"currentColor\"/><circle cx=\"2.6\" cy=\"2.2\" r=\"1.4\" fill=\"currentColor\"/>\n",
            "    <path d=\"M 0 -2.2 L -2.2 1.8 M 0 -2.2 L 2.2 1.8 M -2.0 2.2 L 2.0 2.2\" stroke=\"currentColor\" stroke-width=\"1.1\" opacity=\"0.9\"/>\n",
        ),
        BrandMark::AlmaPetal => "    <path d=\"M 0 -4.2 L 1.6 -1.2 L 4.2 0 L 1.6 1.2 L 0 4.2 L -1.6 1.2 L -4.2 0 L -1.6 -1.2 Z\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" stroke-linejoin=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::TypstSerif => "    <path d=\"M -3.2 -2.6 H 3.2 M 0 -2.6 V 2.8 Q 0 4.0 2.0 3.6\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.55\" stroke-linecap=\"round\" opacity=\"0.95\"/>\n",
        BrandMark::AsepritePixel => concat!(
            "    <rect x=\"-3.8\" y=\"-3.4\" width=\"7.6\" height=\"6.8\" rx=\"1.2\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" opacity=\"0.95\"/>\n",
            "    <line x1=\"-1.4\" y1=\"-1.2\" x2=\"-1.4\" y2=\"0.6\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\"/><line x1=\"1.4\" y1=\"-1.2\" x2=\"1.4\" y2=\"0.6\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\"/>\n",
        ),
        BrandMark::TrinoOrbit => concat!(
            "    <circle cx=\"0\" cy=\"0\" r=\"3.7\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.3\" opacity=\"0.95\"/>\n",
            "    <circle cx=\"-1.2\" cy=\"-0.8\" r=\"1.1\" fill=\"currentColor\"/><circle cx=\"1.4\" cy=\"1.1\" r=\"1.1\" fill=\"currentColor\"/>\n",
        ),
    };
    if (scale - 1.0).abs() < 0.01 {
        let _ = write!(
            svg,
            "  <g transform=\"translate({cx:.1},{cy:.1})\" color=\"{fg}\">\n{shape}  </g>\n"
        );
    } else {
        let _ = write!(
            svg,
            "  <g transform=\"translate({cx:.1},{cy:.1}) scale({scale:.2})\" color=\"{fg}\">\n{shape}  </g>\n"
        );
    }
}

fn render_brand_mark(svg: &mut String, mark: BrandMark, cx: f64, cy: f64, fg: &str) {
    render_brand_mark_scaled(svg, mark, cx, cy, fg, 1.0);
}

#[derive(Debug, Clone)]
pub(crate) struct FlowEdge {
    from: usize,
    to: usize,
    label: Option<String>,
}

struct ParsedFlow {
    nodes: Vec<String>,
    edges: Vec<FlowEdge>,
    badges: Vec<Option<StackBadge>>,
    node_group: Vec<Option<usize>>,
    group_order: Vec<String>,
}

fn parse_flow_spec(spec: &str) -> Result<ParsedFlow, String> {
    let mut nodes: Vec<String> = Vec::new();
    let mut explicit_tags: Vec<Option<String>> = Vec::new();
    let mut node_group: Vec<Option<usize>> = Vec::new();
    let mut group_order: Vec<String> = Vec::new();
    let mut edges: Vec<FlowEdge> = Vec::new();

    let mut add_node = |raw_name: &str| -> Option<usize> {
        let (label, tag_opt, group_opt) = parse_node_annotations(raw_name);
        if label.is_empty() {
            return None;
        }
        let idx = if let Some(pos) = nodes.iter().position(|n| n == &label) {
            pos
        } else {
            nodes.push(label);
            explicit_tags.push(None);
            node_group.push(None);
            nodes.len() - 1
        };
        if let Some(tag) = tag_opt {
            if explicit_tags[idx].is_none() {
                explicit_tags[idx] = Some(tag);
            }
        }
        if let Some(grp) = group_opt {
            let g_idx = if let Some(pos) = group_order.iter().position(|g| g == &grp) {
                pos
            } else {
                group_order.push(grp);
                group_order.len() - 1
            };
            if node_group[idx].is_none() {
                node_group[idx] = Some(g_idx);
            }
        }
        Some(idx)
    };

    for raw_stmt in spec.split(['\n', ';']) {
        let stmt = raw_stmt.trim();
        if stmt.is_empty() || stmt.starts_with('#') || stmt.starts_with("//") {
            continue;
        }
        let segments = split_flow_chain(stmt)?;
        if segments.len() == 1 {
            for item in segments[0].0.split(',') {
                if add_node(item).is_none() {
                    return Err("empty node name in flow spec".to_string());
                }
            }
            continue;
        }
        for pair in segments.windows(2) {
            let left_group = &pair[0].0;
            let edge_label = pair[0].1.clone();
            let right_group = &pair[1].0;
            let left_nodes: Vec<usize> = left_group.split(',').filter_map(&mut add_node).collect();
            let right_nodes: Vec<usize> =
                right_group.split(',').filter_map(&mut add_node).collect();
            if left_nodes.is_empty() || right_nodes.is_empty() {
                return Err(format!("invalid flow segment '{stmt}'"));
            }
            for &l in &left_nodes {
                for &r in &right_nodes {
                    edges.push(FlowEdge {
                        from: l,
                        to: r,
                        label: edge_label.clone(),
                    });
                }
            }
        }
    }

    if nodes.is_empty() {
        return Err("flow spec produced zero nodes".to_string());
    }

    let badges = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| resolve_stack_badge(n, explicit_tags[i].as_deref()))
        .collect();

    Ok(ParsedFlow {
        nodes,
        edges,
        badges,
        node_group,
        group_order,
    })
}

fn split_flow_chain(stmt: &str) -> Result<Vec<(String, Option<String>)>, String> {
    // Splits chain tokens like: `A -[label]-> B -> C` or `A -|label|-> B` or `A -> B`
    let mut result = Vec::new();
    let mut rest = stmt.trim();

    loop {
        if let Some((before, label, after)) = find_next_arrow(rest) {
            let node_part = before.trim().to_string();
            if node_part.is_empty() {
                return Err(format!("missing source node before arrow in '{stmt}'"));
            }
            result.push((node_part, label));
            rest = after.trim();
            if rest.is_empty() {
                return Err(format!("missing target node after arrow in '{stmt}'"));
            }
        } else {
            result.push((rest.to_string(), None));
            break;
        }
    }
    Ok(result)
}

fn find_next_arrow(s: &str) -> Option<(&str, Option<String>, &str)> {
    // Look for `-[label]->`, `-|label|->`, or `->`
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if s[i..].starts_with("-[") {
            if let Some(end_rel) = s[i + 2..].find("]->") {
                let label = s[i + 2..i + 2 + end_rel].trim().to_string();
                let after = &s[i + 2 + end_rel + 3..];
                return Some((
                    &s[..i],
                    if label.is_empty() { None } else { Some(label) },
                    after,
                ));
            }
        }
        if s[i..].starts_with("-|") {
            if let Some(end_rel) = s[i + 2..].find("|->") {
                let label = s[i + 2..i + 2 + end_rel].trim().to_string();
                let after = &s[i + 2 + end_rel + 3..];
                return Some((
                    &s[..i],
                    if label.is_empty() { None } else { Some(label) },
                    after,
                ));
            }
        }
        if s[i..].starts_with("->") {
            return Some((&s[..i], None, &s[i + 2..]));
        }
        i += 1;
    }
    None
}

fn badge_pill_width(badge: &StackBadge) -> f64 {
    (20.0 + approx_text_width(&badge.code, 10.5, true) + 9.0).max(42.0)
}

pub(crate) struct FlowLayout {
    pub(crate) nodes: Vec<String>,
    pub(crate) edges: Vec<FlowEdge>,
    badges: Vec<Option<StackBadge>>,
    pub(crate) node_group: Vec<Option<usize>>,
    pub(crate) group_order: Vec<String>,
    pub(crate) layer: Vec<usize>,
    pub(crate) node_steps: Vec<usize>,
    coords: Vec<(f64, f64, f64, f64)>,
    cluster_boxes: Vec<Option<(f64, f64, f64, f64)>>,
    width: f64,
    height: f64,
    top_y: f64,
    pad_x: f64,
    node_h: f64,
}

pub(crate) fn compute_flow_layout(spec: &str) -> Result<FlowLayout, String> {
    let ParsedFlow {
        nodes,
        edges,
        badges,
        node_group,
        group_order,
    } = parse_flow_spec(spec)?;
    let has_groups = !group_order.is_empty();

    // Assign topological layer (longest path from roots, cycle-safe capped at nodes.len())
    let mut layer: Vec<usize> = vec![0; nodes.len()];
    for _ in 0..nodes.len() {
        let mut changed = false;
        for e in &edges {
            let l_next = layer[e.from] + 1;
            if l_next > layer[e.to] && l_next < nodes.len() {
                layer[e.to] = l_next;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let max_layer = layer.iter().copied().max().unwrap_or(0);
    let mut columns: Vec<Vec<usize>> = vec![Vec::new(); max_layer + 1];
    for (ni, &col) in layer.iter().enumerate() {
        columns[col].push(ni);
    }

    // Keep nodes of the same group contiguous within each column so cluster boxes stay tight
    if has_groups {
        for col in &mut columns {
            let mut ordered = Vec::with_capacity(col.len());
            for gi in 0..group_order.len() {
                for &ni in col.iter() {
                    if node_group[ni] == Some(gi) {
                        ordered.push(ni);
                    }
                }
            }
            for &ni in col.iter() {
                if node_group[ni].is_none() {
                    ordered.push(ni);
                }
            }
            *col = ordered;
        }
    }

    // Compute per-column widths accounting for brand vector badge pills so labels never clip or overlap
    let col_widths: Vec<f64> = columns
        .iter()
        .map(|col| {
            col.iter()
                .map(|&ni| {
                    let text_w = approx_text_width(&nodes[ni], 13.5, true);
                    if let Some(b) = &badges[ni] {
                        12.0 + badge_pill_width(b) + 10.0 + text_w + 18.0
                    } else {
                        text_w + 44.0
                    }
                })
                .fold(168.0_f64, f64::max)
                .min(390.0)
        })
        .collect();

    let has_edge_labels = edges.iter().any(|e| e.label.is_some());
    let col_gap = if has_groups {
        if has_edge_labels {
            116.0_f64
        } else {
            88.0_f64
        }
    } else if has_edge_labels {
        96.0_f64
    } else {
        68.0_f64
    };
    let pad_x = if has_groups { 58.0_f64 } else { 52.0_f64 };
    let top_y = if has_groups { 108.0_f64 } else { 86.0_f64 };
    let bottom_pad = if has_groups { 54.0_f64 } else { 48.0_f64 };
    let node_h = 56.0_f64;
    let row_gap = 28.0_f64;
    let group_gap = 54.0_f64;

    let col_height = |col: &[usize]| -> f64 {
        if col.is_empty() {
            return 0.0;
        }
        let mut h = (col.len() as f64) * node_h;
        for pair in col.windows(2) {
            let same_grp = node_group[pair[0]] == node_group[pair[1]];
            h += if has_groups && !same_grp {
                group_gap
            } else {
                row_gap
            };
        }
        h
    };

    let max_col_h = columns.iter().map(|c| col_height(c)).fold(node_h, f64::max);
    let height = (top_y + max_col_h + bottom_pad).max(340.0);

    let content_w: f64 =
        col_widths.iter().sum::<f64>() + ((columns.len().saturating_sub(1)) as f64) * col_gap;
    let width = (pad_x * 2.0 + content_w).max(900.0);

    // Center columns horizontally if canvas > content_w
    let extra_x = ((width - pad_x * 2.0 - content_w) / 2.0).max(0.0);
    let mut col_x: Vec<f64> = Vec::with_capacity(columns.len());
    let mut cur_x = pad_x + extra_x;
    for cw in &col_widths {
        col_x.push(cur_x);
        cur_x += cw + col_gap;
    }

    // Node bounding boxes: (x, y, w, h)
    let mut coords: Vec<(f64, f64, f64, f64)> = vec![(0.0, 0.0, 0.0, 0.0); nodes.len()];
    let avail_h = height - top_y - bottom_pad;
    for (ci, col) in columns.iter().enumerate() {
        let ch = col_height(col);
        let mut ny = top_y + ((avail_h - ch) / 2.0).max(0.0);
        let nw = col_widths[ci];
        let nx = col_x[ci];
        for (ri, &ni) in col.iter().enumerate() {
            if ri > 0 {
                let same_grp = node_group[col[ri - 1]] == node_group[ni];
                ny += node_h
                    + if has_groups && !same_grp {
                        group_gap
                    } else {
                        row_gap
                    };
            }
            coords[ni] = (nx, ny, nw, node_h);
        }
    }

    let group_bounds = |gi: usize, coords: &[(f64, f64, f64, f64)]| {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for (ni, &grp) in node_group.iter().enumerate() {
            if grp == Some(gi) {
                let (nx, ny, nw, nh) = coords[ni];
                min_x = min_x.min(nx);
                min_y = min_y.min(ny);
                max_x = max_x.max(nx + nw);
                max_y = max_y.max(ny + nh);
            }
        }
        min_x.is_finite().then_some((
            min_x - 14.0,
            min_y - 30.0,
            (max_x - min_x) + 28.0,
            (max_y - min_y) + 44.0,
        ))
    };

    // Align single-node or group-sharing downstream nodes with their group's upstream y-center
    // and ensure no two distinct cluster boxes ever overlap in 2D.
    if has_groups {
        for ci in 1..columns.len() {
            if columns[ci].len() == 1 {
                let ni = columns[ci][0];
                if let Some(grp) = node_group[ni] {
                    let mut sum_y = 0.0;
                    let mut cnt = 0usize;
                    for prev_col in &columns[..ci] {
                        for &pni in prev_col {
                            if node_group[pni] == Some(grp) {
                                sum_y += coords[pni].1;
                                cnt += 1;
                            }
                        }
                    }
                    if cnt > 0 {
                        let avg_y = sum_y / (cnt as f64);
                        coords[ni].1 = avg_y.clamp(top_y, height - bottom_pad - node_h);
                    }
                }
            }
        }

        // Iteratively push down any lower group whose bounding box intersects an earlier group
        for _ in 0..group_order.len() {
            let boxes: Vec<(usize, f64, f64, f64, f64)> = (0..group_order.len())
                .filter_map(|gi| group_bounds(gi, &coords).map(|(x, y, w, h)| (gi, x, y, w, h)))
                .collect();
            let mut shifted = false;
            for i in 0..boxes.len() {
                for j in (i + 1)..boxes.len() {
                    let (_, ax, ay, aw, ah) = boxes[i];
                    let (b_gi, bx, by, bw, bh) = boxes[j];
                    let overlap_x = ax < bx + bw && ax + aw > bx;
                    let overlap_y = ay < by + bh + 12.0 && ay + ah + 12.0 > by;
                    if overlap_x && overlap_y {
                        let dy = (ay + ah + 20.0) - by;
                        if dy > 0.5 {
                            for (ni, &grp) in node_group.iter().enumerate() {
                                if grp == Some(b_gi) {
                                    coords[ni].1 += dy;
                                }
                            }
                            shifted = true;
                            break;
                        }
                    }
                }
                if shifted {
                    break;
                }
            }
            if !shifted {
                break;
            }
        }
    }

    let cluster_boxes: Vec<Option<(f64, f64, f64, f64)>> = (0..group_order.len())
        .map(|gi| group_bounds(gi, &coords))
        .collect();

    let max_node_bottom = coords
        .iter()
        .map(|&(_, ny, _, nh)| ny + nh)
        .fold(0.0_f64, f64::max);
    let height = height.max(max_node_bottom + bottom_pad);

    let node_steps: Vec<usize> = (0..nodes.len())
        .map(|ni| {
            if has_groups {
                node_group[ni].unwrap_or(group_order.len())
            } else {
                layer[ni]
            }
        })
        .collect();

    Ok(FlowLayout {
        nodes,
        edges,
        badges,
        node_group,
        group_order,
        layer,
        node_steps,
        coords,
        cluster_boxes,
        width,
        height,
        top_y,
        pad_x,
        node_h,
    })
}

pub fn render_flow_svg(spec: &str, opts: &FlowOptions) -> Result<String, String> {
    let layout = compute_flow_layout(spec)?;
    let p = palette_for(opts.theme, opts.mode);
    let has_groups = !layout.group_order.is_empty();
    let width = layout.width;
    let height = layout.height;
    let pad_x = layout.pad_x;
    let top_y = layout.top_y;
    let node_h = layout.node_h;

    let mut svg = String::with_capacity(8192);
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width:.0} {height:.0}\" width=\"{width:.0}\" height=\"{height:.0}\" role=\"img\" aria-label=\"{}\">",
        escape_xml(&opts.title)
    );
    svg.push_str("  <defs>\n");
    let _ = write!(
        svg,
        "    <linearGradient id=\"flow-bg\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\n      <stop offset=\"0%\" stop-color=\"{}\"/>\n      <stop offset=\"100%\" stop-color=\"{}\"/>\n    </linearGradient>\n",
        p.bg_start, p.bg_end
    );
    let _ = write!(
        svg,
        "    <marker id=\"rv-arrow\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\">\n      <path d=\"M 0 1 L 10 5 L 0 9 z\" fill=\"{}\"/>\n    </marker>\n",
        p.accent2
    );
    svg.push_str("  </defs>\n");

    let _ = writeln!(
        svg,
        "  <rect width=\"{width:.0}\" height=\"{height:.0}\" rx=\"14\" fill=\"url(#flow-bg)\" stroke=\"{}\" stroke-width=\"1.5\"/>",
        p.border
    );

    // Title header
    let _ = writeln!(
        svg,
        "  <text x=\"{pad_x:.0}\" y=\"42\" fill=\"{}\" font-family=\"{}\" font-size=\"20\" font-weight=\"700\">{}</text>",
        p.text,
        p.font_display,
        escape_xml(&opts.title)
    );
    let _ = write!(
        svg,
        "  <text x=\"{:.0}\" y=\"42\" text-anchor=\"end\" fill=\"{}\" font-family=\"{}\" font-size=\"12\">{} nodes · {} edges",
        width - pad_x,
        p.muted,
        p.font_mono,
        layout.nodes.len(),
        layout.edges.len(),
    );
    if has_groups {
        let _ = write!(svg, " · {} clusters", layout.group_order.len());
    }
    svg.push_str("</text>\n");
    let _ = writeln!(
        svg,
        "  <line x1=\"{pad_x:.0}\" y1=\"58\" x2=\"{:.0}\" y2=\"58\" stroke=\"{}\" stroke-width=\"1\"/>",
        width - pad_x,
        p.border
    );

    // Render clustered group containers behind edges and nodes
    for (gi, grp_name) in layout.group_order.iter().enumerate() {
        if let Some((gx, gy, gw, gh)) = layout.cluster_boxes[gi] {
            let accent = match gi % 3 {
                0 => p.accent,
                1 => p.accent2,
                _ => p.good,
            };
            let _ = writeln!(
                svg,
                "  <g class=\"rv-cluster\" data-cluster=\"{}\" data-step=\"{gi}\">",
                escape_xml(grp_name)
            );
            let _ = writeln!(
                svg,
                "    <rect x=\"{gx:.1}\" y=\"{gy:.1}\" width=\"{gw:.1}\" height=\"{gh:.1}\" rx=\"12\" fill=\"{}\" fill-opacity=\"0.38\" stroke=\"{}\" stroke-width=\"1.2\" stroke-dasharray=\"5 4\"/>",
                p.surface_alt, p.border
            );
            let label_upper = grp_name.to_ascii_uppercase();
            let lbl_w = (approx_text_width(&label_upper, 10.0, true) + 18.0).min(gw - 16.0);
            let _ = writeln!(
                svg,
                "    <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{lbl_w:.1}\" height=\"18\" rx=\"9\" fill=\"{}\" stroke=\"{accent}\" stroke-opacity=\"0.6\" stroke-width=\"1\"/>",
                gx + 10.0,
                gy - 9.0,
                p.badge_bg
            );
            let _ = writeln!(
                svg,
                "    <text x=\"{:.1}\" y=\"{:.1}\" fill=\"{accent}\" font-family=\"{}\" font-size=\"10\" font-weight=\"700\" letter-spacing=\"0.04em\">{}</text>",
                gx + 19.0,
                gy + 3.5,
                p.font_mono,
                escape_xml(&label_upper)
            );
            svg.push_str("  </g>\n");
        }
    }

    // Render edges (arc around intermediate nodes when spanning > 1 column)
    for (ei, e) in layout.edges.iter().enumerate() {
        let (x1, y1, w1, h1) = layout.coords[e.from];
        let (x2, y2, w2, h2) = layout.coords[e.to];
        let spans_multiple = layout.layer[e.to] > layout.layer[e.from] + 1;
        let from_name = &layout.nodes[e.from];
        let to_name = &layout.nodes[e.to];
        let edge_step = layout.node_steps[e.from];

        let _ = writeln!(
            svg,
            "  <g class=\"rv-edge\" data-edge=\"{}-&gt;{}\" data-from=\"{}\" data-to=\"{}\" data-step=\"{edge_step}\">",
            escape_xml(from_name),
            escape_xml(to_name),
            escape_xml(from_name),
            escape_xml(to_name),
        );

        let (sx, sy, tx, ty) = if x1 + w1 <= x2 {
            (x1 + w1, y1 + h1 / 2.0, x2 - 2.0, y2 + h2 / 2.0)
        } else if x2 + w2 <= x1 {
            (x1, y1 + h1 / 2.0, x2 + w2 + 2.0, y2 + h2 / 2.0)
        } else {
            (x1 + w1 / 2.0, y1 + h1, x2 + w2 / 2.0, y2 - 2.0)
        };

        let fanout = layout.edges.iter().filter(|x| x.from == e.from).count();
        let (mx, my) = if spans_multiple && (sy - ty).abs() < node_h * 0.6 {
            let arc_dir = if ei % 2 == 0 { -44.0 } else { 44.0 };
            let mid_x = (sx + tx) / 2.0;
            let mid_y = ((sy + ty) / 2.0 + arc_dir).clamp(top_y - 14.0, height - 24.0);
            let _ = writeln!(
                svg,
                "    <path d=\"M {sx:.1} {sy:.1} Q {mid_x:.1} {mid_y:.1}, {tx:.1} {ty:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\" marker-end=\"url(#rv-arrow)\"/>",
                p.accent2
            );
            (mid_x, (sy + ty) / 2.0 + arc_dir * 0.5)
        } else {
            let dx = (tx - sx) * 0.48;
            let cx1 = sx + dx;
            let cx2 = tx - dx;
            let t = if fanout >= 3 { 0.68 } else { 0.5 };
            let u = 1.0 - t;
            let bx =
                u * u * u * sx + 3.0 * u * u * t * cx1 + 3.0 * u * t * t * cx2 + t * t * t * tx;
            let by = u * u * u * sy + 3.0 * u * u * t * sy + 3.0 * u * t * t * ty + t * t * t * ty;
            let _ = writeln!(
                svg,
                "    <path d=\"M {sx:.1} {sy:.1} C {cx1:.1} {sy:.1}, {cx2:.1} {ty:.1}, {tx:.1} {ty:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\" marker-end=\"url(#rv-arrow)\"/>",
                p.accent2
            );
            (bx, by)
        };

        if let Some(lbl) = &e.label {
            let lw = (approx_text_width(lbl, 11.0, true) + 16.0).max(46.0);
            let _ = writeln!(
                svg,
                "    <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{lw:.1}\" height=\"20\" rx=\"10\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                mx - lw / 2.0,
                my - 10.0,
                p.badge_bg,
                p.border
            );
            let _ = writeln!(
                svg,
                "    <text x=\"{mx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{}\" font-family=\"{}\" font-size=\"11\" font-weight=\"600\">{}</text>",
                my + 4.0,
                p.badge_text,
                p.font_mono,
                escape_xml(lbl)
            );
        }
        svg.push_str("  </g>\n");
    }

    // Render nodes (with crisp brand vector icon tile + compact stack tag)
    for (ni, name) in layout.nodes.iter().enumerate() {
        let (nx, ny, nw, nh) = layout.coords[ni];
        let col = layout.layer[ni];
        let step = layout.node_steps[ni];
        let cluster_name = layout.node_group[ni]
            .and_then(|gi| layout.group_order.get(gi))
            .map(String::as_str)
            .unwrap_or("");
        let stripe = match col % 3 {
            0 => p.accent,
            1 => p.accent2,
            _ => p.good,
        };
        let _ = writeln!(
            svg,
            "  <g class=\"rv-node\" data-node=\"{}\" data-cluster=\"{}\" data-step=\"{step}\">",
            escape_xml(name),
            escape_xml(cluster_name)
        );
        let _ = writeln!(
            svg,
            "    <rect x=\"{nx:.1}\" y=\"{ny:.1}\" width=\"{nw:.1}\" height=\"{nh:.1}\" rx=\"10\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.4\"/>",
            p.surface, p.border
        );
        let _ = writeln!(
            svg,
            "    <rect x=\"{nx:.1}\" y=\"{ny:.1}\" width=\"{nw:.1}\" height=\"4\" rx=\"2\" fill=\"{stripe}\"/>"
        );

        let cy = ny + 30.0;
        if let Some(badge) = &layout.badges[ni] {
            let bw = badge_pill_width(badge);
            let bh = 24.0;
            let bx = nx + 12.0;
            let by = cy - bh / 2.0;
            let _ = writeln!(
                svg,
                "    <rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{bw:.1}\" height=\"{bh:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"0.25\" stroke-width=\"1\"/>",
                badge.bg, p.text
            );
            render_brand_mark(&mut svg, badge.mark, bx + 11.0, cy, badge.fg);
            let _ = writeln!(
                svg,
                "    <text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"10.5\" font-weight=\"700\">{}</text>",
                bx + 20.5,
                cy + 3.8,
                badge.fg,
                p.font_mono,
                escape_xml(&badge.code)
            );

            let lx = bx + bw + 10.0;
            let max_lbl_w = (nw - (12.0 + bw + 10.0 + 14.0)).max(40.0);
            let display_name = wrap_lines(name, max_lbl_w, 13.5, true, 1)
                .into_iter()
                .next()
                .unwrap_or_else(|| name.clone());
            let _ = writeln!(
                svg,
                "    <text x=\"{lx:.1}\" y=\"{:.1}\" text-anchor=\"start\" fill=\"{}\" font-family=\"{}\" font-size=\"13.5\" font-weight=\"600\">{}</text>",
                cy + 4.8,
                p.text,
                p.font_mono,
                escape_xml(&display_name)
            );
        } else {
            let display_name = wrap_lines(name, nw - 24.0, 13.5, true, 1)
                .into_iter()
                .next()
                .unwrap_or_else(|| name.clone());
            let _ = writeln!(
                svg,
                "    <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{}\" font-family=\"{}\" font-size=\"13.5\" font-weight=\"600\">{}</text>",
                nx + nw / 2.0,
                cy + 4.8,
                p.text,
                p.font_mono,
                escape_xml(&display_name)
            );
        }
        svg.push_str("  </g>\n");
    }

    svg.push_str("</svg>\n");
    Ok(svg)
}

pub fn render_flow_drawio(spec: &str, opts: &FlowOptions) -> Result<String, String> {
    let layout = compute_flow_layout(spec)?;
    let p = palette_for(opts.theme, opts.mode);
    let mut xml = String::with_capacity(4096);
    let _ = writeln!(
        xml,
        "<mxfile host=\"readme-visual-skill\" agent=\"readme-visual-skill\" version=\"{}\">",
        env!("CARGO_PKG_VERSION")
    );
    let _ = writeln!(
        xml,
        "  <diagram id=\"arch-1\" name=\"{}\">",
        escape_xml(&opts.title)
    );
    let _ = writeln!(
        xml,
        "    <mxGraphModel dx=\"{:.0}\" dy=\"{:.0}\" grid=\"1\" gridSize=\"10\" guides=\"1\" tooltips=\"1\" connect=\"1\" arrows=\"1\" fold=\"1\" page=\"1\" pageScale=\"1\" pageWidth=\"{:.0}\" pageHeight=\"{:.0}\" math=\"0\" shadow=\"0\" background=\"{}\">",
        layout.width, layout.height, layout.width, layout.height, p.bg_start
    );
    xml.push_str(
        "      <root>\n        <mxCell id=\"0\"/>\n        <mxCell id=\"1\" parent=\"0\"/>\n",
    );

    for (gi, grp_name) in layout.group_order.iter().enumerate() {
        if let Some((gx, gy, gw, gh)) = layout.cluster_boxes[gi] {
            let accent = match gi % 3 {
                0 => p.accent,
                1 => p.accent2,
                _ => p.good,
            };
            let _ = writeln!(
                xml,
                "        <mxCell id=\"c{gi}\" value=\"{}\" style=\"rounded=1;whiteSpace=wrap;html=1;dashed=1;dashPattern=5 4;fillColor={};fillOpacity=38;strokeColor={accent};fontColor={accent};verticalAlign=top;align=left;spacingLeft=10;spacingTop=6;fontStyle=1;fontSize=11;\" vertex=\"1\" parent=\"1\">",
                escape_xml(&grp_name.to_ascii_uppercase()),
                p.surface_alt
            );
            let _ = writeln!(
                xml,
                "          <mxGeometry x=\"{gx:.1}\" y=\"{gy:.1}\" width=\"{gw:.1}\" height=\"{gh:.1}\" as=\"geometry\"/>\n        </mxCell>"
            );
        }
    }

    for (ni, name) in layout.nodes.iter().enumerate() {
        let (nx, ny, nw, nh) = layout.coords[ni];
        let stripe = match layout.layer[ni] % 3 {
            0 => p.accent,
            1 => p.accent2,
            _ => p.good,
        };
        let label = if let Some(b) = &layout.badges[ni] {
            format!("[{}] {}", b.code, name)
        } else {
            name.clone()
        };
        let _ = writeln!(
            xml,
            "        <mxCell id=\"n{ni}\" value=\"{}\" style=\"rounded=1;whiteSpace=wrap;html=1;fillColor={};strokeColor={stripe};strokeWidth=2;fontColor={};fontSize=13;fontStyle=1;fontFamily=monospace;\" vertex=\"1\" parent=\"1\">",
            escape_xml(&label),
            p.surface,
            p.text
        );
        let _ = writeln!(
            xml,
            "          <mxGeometry x=\"{nx:.1}\" y=\"{ny:.1}\" width=\"{nw:.1}\" height=\"{nh:.1}\" as=\"geometry\"/>\n        </mxCell>"
        );
    }

    for (ei, e) in layout.edges.iter().enumerate() {
        let lbl = e.label.as_deref().unwrap_or("");
        let _ = writeln!(
            xml,
            "        <mxCell id=\"e{ei}\" value=\"{}\" style=\"edgeStyle=orthogonalEdgeStyle;rounded=1;orthogonalLoop=1;jettySize=auto;html=1;strokeColor={};strokeWidth=2;fontColor={};labelBackgroundColor={};fontSize=11;\" edge=\"1\" parent=\"1\" source=\"n{}\" target=\"n{}\">",
            escape_xml(lbl),
            p.accent2,
            p.badge_text,
            p.badge_bg,
            e.from,
            e.to
        );
        xml.push_str("          <mxGeometry relative=\"1\" as=\"geometry\"/>\n        </mxCell>\n");
    }

    xml.push_str("      </root>\n    </mxGraphModel>\n  </diagram>\n</mxfile>\n");
    Ok(xml)
}

pub fn render_flow_react(spec: &str, opts: &FlowOptions) -> Result<String, String> {
    let layout = compute_flow_layout(spec)?;
    let p = palette_for(opts.theme, opts.mode);
    let mut tsx = String::with_capacity(4096);
    tsx.push_str("import { useState } from \"react\";\n\n");
    let _ = writeln!(
        tsx,
        "const CLUSTERS = [{}];",
        layout
            .group_order
            .iter()
            .enumerate()
            .filter_map(|(gi, name)| {
                layout.cluster_boxes[gi].map(|(gx, gy, gw, gh)| {
                    let accent = match gi % 3 {
                        0 => p.accent,
                        1 => p.accent2,
                        _ => p.good,
                    };
                    format!(
                        "{{id:{gi},name:{},x:{gx:.1},y:{gy:.1},w:{gw:.1},h:{gh:.1},accent:{}}}",
                        crate::json::escape_json_str(&name.to_ascii_uppercase()),
                        crate::json::escape_json_str(accent)
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(",")
    );
    let _ = writeln!(
        tsx,
        "const NODES = [{}];",
        layout
            .nodes
            .iter()
            .enumerate()
            .map(|(ni, name)| {
                let (nx, ny, nw, nh) = layout.coords[ni];
                let stripe = match layout.layer[ni] % 3 {
                    0 => p.accent,
                    1 => p.accent2,
                    _ => p.good,
                };
                let code = layout.badges[ni]
                    .as_ref()
                    .map(|b| b.code.as_str())
                    .unwrap_or("");
                let bg = layout.badges[ni]
                    .as_ref()
                    .map(|b| b.bg)
                    .unwrap_or(p.badge_bg);
                let fg = layout.badges[ni]
                    .as_ref()
                    .map(|b| b.fg)
                    .unwrap_or(p.badge_text);
                format!(
                    "{{id:{ni},name:{},step:{},x:{nx:.1},y:{ny:.1},w:{nw:.1},h:{nh:.1},stripe:{},code:{},bg:{},fg:{}}}",
                    crate::json::escape_json_str(name),
                    layout.node_steps[ni],
                    crate::json::escape_json_str(stripe),
                    crate::json::escape_json_str(code),
                    crate::json::escape_json_str(bg),
                    crate::json::escape_json_str(fg)
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    );
    let _ = writeln!(
        tsx,
        "const EDGES = [{}];",
        layout
            .edges
            .iter()
            .enumerate()
            .map(|(ei, e)| {
                let (x1, y1, w1, h1) = layout.coords[e.from];
                let (x2, y2, w2, h2) = layout.coords[e.to];
                let (sx, sy, tx, ty) = if x1 + w1 <= x2 {
                    (x1 + w1, y1 + h1 / 2.0, x2 - 2.0, y2 + h2 / 2.0)
                } else if x2 + w2 <= x1 {
                    (x1, y1 + h1 / 2.0, x2 + w2 + 2.0, y2 + h2 / 2.0)
                } else {
                    (x1 + w1 / 2.0, y1 + h1, x2 + w2 / 2.0, y2 - 2.0)
                };
                let dx = (tx - sx) * 0.48;
                let d = format!(
                    "M {sx:.1} {sy:.1} C {:.1} {sy:.1}, {:.1} {ty:.1}, {tx:.1} {ty:.1}",
                    sx + dx,
                    tx - dx
                );
                format!(
                    "{{id:{ei},from:{},to:{},d:{},mx:{:.1},my:{:.1},label:{}}}",
                    e.from,
                    e.to,
                    crate::json::escape_json_str(&d),
                    (sx + tx) / 2.0,
                    (sy + ty) / 2.0,
                    crate::json::escape_json_str(e.label.as_deref().unwrap_or(""))
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    );
    let _ = write!(
        tsx,
        concat!(
            "\nexport function ArchitectureFlow() {{\n",
            "  const [focus, setFocus] = useState<number | null>(null);\n",
            "  const [step, setStep] = useState<number | null>(null);\n",
            "  const active = (n: {{id:number;step:number}}) =>\n",
            "    (focus === null && step === null) || focus === n.id || step === n.step ||\n",
            "    (focus !== null && EDGES.some((e) => (e.from === focus && e.to === n.id) || (e.to === focus && e.from === n.id)));\n",
            "  return (\n",
            "    <div style={{{{background:{},color:{},border:\"1px solid \"+{border},borderRadius:12,padding:16,fontFamily:\"ui-monospace,monospace\"}}}}>\n",
            "      <div style={{{{display:\"flex\",justifyContent:\"space-between\",alignItems:\"center\",marginBottom:10,gap:8,flexWrap:\"wrap\"}}}}>\n",
            "        <strong>{}</strong>\n",
            "        <div style={{{{display:\"flex\",gap:6}}}}>\n",
            "          <button type=\"button\" onClick={{() => {{setFocus(null);setStep(null);}}}}>All</button>\n",
            "          {{CLUSTERS.map((c) => <button key={{c.id}} type=\"button\" onClick={{() => {{setFocus(null);setStep(c.id);}}}}>{{c.name}}</button>)}}\n",
            "        </div>\n",
            "      </div>\n",
            "      <svg viewBox=\"0 0 {:.0} {:.0}\" style={{{{width:\"100%\",height:\"auto\",display:\"block\"}}}}>\n",
            "        <defs><marker id=\"rv-arr\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\"><path d=\"M 0 1 L 10 5 L 0 9 z\" fill={}/></marker></defs>\n",
            "        {{CLUSTERS.map((c) => <g key={{c.id}} opacity={{step === null || step === c.id ? 1 : 0.25}}><rect x={{c.x}} y={{c.y}} width={{c.w}} height={{c.h}} rx={{12}} fill={} fillOpacity={{0.35}} stroke={{c.accent}} strokeDasharray=\"5 4\"/><text x={{c.x+14}} y={{c.y+4}} fill={{c.accent}} fontSize={{10}} fontWeight={{700}}>{{c.name}}</text></g>)}}\n",
            "        {{EDGES.map((e) => <g key={{e.id}} opacity={{focus === null || e.from === focus || e.to === focus ? 1 : 0.2}}><path d={{e.d}} fill=\"none\" stroke={} strokeWidth={{2}} markerEnd=\"url(#rv-arr)\"/>{{e.label && <text x={{e.mx}} y={{e.my-6}} textAnchor=\"middle\" fill={} fontSize={{11}}>{{e.label}}</text>}}</g>)}}\n",
            "        {{NODES.map((n) => <g key={{n.id}} onClick={{() => setFocus(focus === n.id ? null : n.id)}} style={{{{cursor:\"pointer\"}}}} opacity={{active(n) ? 1 : 0.25}}><rect x={{n.x}} y={{n.y}} width={{n.w}} height={{n.h}} rx={{10}} fill={} stroke={{focus === n.id ? n.stripe : {border}}} strokeWidth={{1.5}}/><rect x={{n.x}} y={{n.y}} width={{n.w}} height={{4}} rx={{2}} fill={{n.stripe}}/>{{n.code && <><rect x={{n.x+12}} y={{n.y+18}} width={{32}} height={{22}} rx={{6}} fill={{n.bg}}/><text x={{n.x+28}} y={{n.y+33}} textAnchor=\"middle\" fill={{n.fg}} fontSize={{10}} fontWeight={{700}}>{{n.code}}</text></>}}<text x={{n.code ? n.x+54 : n.x+n.w/2}} y={{n.y+34}} textAnchor={{n.code ? \"start\" : \"middle\"}} fill={} fontSize={{13}} fontWeight={{600}}>{{n.name}}</text></g>)}}\n",
            "      </svg>\n",
            "    </div>\n",
            "  );\n",
            "}}\n"
        ),
        crate::json::escape_json_str(p.bg_start),
        crate::json::escape_json_str(p.text),
        escape_xml(&opts.title),
        layout.width,
        layout.height,
        crate::json::escape_json_str(p.accent2),
        crate::json::escape_json_str(p.surface_alt),
        crate::json::escape_json_str(p.accent2),
        crate::json::escape_json_str(p.badge_text),
        crate::json::escape_json_str(p.surface),
        crate::json::escape_json_str(p.text),
        border = crate::json::escape_json_str(p.border),
    );
    Ok(tsx)
}

fn format_icon_label(raw: &str) -> String {
    let t = raw.trim();
    if t.chars().any(|c| c.is_ascii_uppercase()) {
        return t.to_string();
    }
    match t.to_ascii_lowercase().as_str() {
        "nextjs" | "next" => "Next.js".to_string(),
        "nodejs" | "node" => "Node.js".to_string(),
        "typescript" | "ts" => "TypeScript".to_string(),
        "javascript" | "js" => "JavaScript".to_string(),
        "mcp" => "MCP".to_string(),
        "aws" => "AWS".to_string(),
        "gcp" => "GCP".to_string(),
        "wasm" => "WASM".to_string(),
        "grpc" => "gRPC".to_string(),
        "graphql" | "gql" => "GraphQL".to_string(),
        "k8s" => "Kubernetes".to_string(),
        "postgresql" | "psql" | "pg" => "Postgres".to_string(),
        "github" | "gh" => "GitHub".to_string(),
        "duckdb" => "DuckDB".to_string(),
        "sqlite" => "SQLite".to_string(),
        "openai" => "OpenAI".to_string(),
        "tailwindcss" => "Tailwind".to_string(),
        lower => {
            let mut chs = lower.chars();
            match chs.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chs.as_str()),
                None => String::new(),
            }
        }
    }
}

pub fn render_icon_strip_svg(opts: &IconsOptions) -> Result<String, String> {
    let mut items: Vec<(String, StackBadge)> = Vec::new();
    for raw in &opts.items {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(badge) = resolve_stack_badge(trimmed, Some(trimmed)) {
            items.push((format_icon_label(trimmed), badge));
        }
    }
    if items.is_empty() {
        return Err(
            "at least one icon token is required (e.g. rust,hono,drizzle,typst)".to_string(),
        );
    }

    let p = palette_for(opts.theme, opts.mode);
    let per_row = opts.per_row.clamp(1, 16);
    let pad_x = 18.0_f64;
    let pad_y = 16.0_f64;
    let gap_x = 10.0_f64;
    let gap_y = 10.0_f64;
    let tile_h = 40.0_f64;
    let header_h = if opts.title.as_deref().is_some_and(|s| !s.trim().is_empty()) {
        34.0_f64
    } else {
        0.0_f64
    };

    let widths: Vec<f64> = items
        .iter()
        .map(|(lbl, _)| (46.0 + approx_text_width(lbl, 12.5, true) + 14.0).max(96.0))
        .collect();

    let rows: Vec<&[f64]> = widths.chunks(per_row).collect();
    let max_row_w = rows
        .iter()
        .map(|r| r.iter().sum::<f64>() + (r.len().saturating_sub(1) as f64) * gap_x)
        .fold(280.0_f64, f64::max);
    let width = (max_row_w + pad_x * 2.0).max(320.0);
    let height = pad_y * 2.0
        + header_h
        + (rows.len() as f64) * tile_h
        + (rows.len().saturating_sub(1) as f64) * gap_y;

    let mut svg = String::with_capacity(4096);
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width:.0} {height:.0}\" width=\"{width:.0}\" height=\"{height:.0}\" role=\"img\" aria-label=\"{}\">",
        escape_xml(opts.title.as_deref().unwrap_or("Tech Stack Icons"))
    );
    let _ = writeln!(
        svg,
        "  <rect width=\"{width:.0}\" height=\"{height:.0}\" rx=\"12\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.2\"/>",
        p.bg_start, p.border
    );

    if let Some(t) = opts.title.as_deref().filter(|s| !s.trim().is_empty()) {
        let _ = writeln!(
            svg,
            "  <text x=\"{pad_x:.0}\" y=\"{:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"13\" font-weight=\"700\">{}</text>",
            pad_y + 14.0,
            p.text,
            p.font_display,
            escape_xml(t)
        );
        let _ = writeln!(
            svg,
            "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{}\" font-family=\"{}\" font-size=\"11\">{} icons</text>",
            width - pad_x,
            pad_y + 14.0,
            p.muted,
            p.font_mono,
            items.len()
        );
    }

    let mut idx = 0usize;
    for (ri, row_widths) in rows.iter().enumerate() {
        let y = pad_y + header_h + (ri as f64) * (tile_h + gap_y);
        let mut x = pad_x;
        for &w in *row_widths {
            let (lbl, badge) = &items[idx];
            idx += 1;
            let _ = writeln!(
                svg,
                "  <rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{tile_h:.1}\" rx=\"9\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                p.surface, p.border
            );
            let bx = x + 7.0;
            let by = y + 6.0;
            let _ = writeln!(
                svg,
                "  <rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"28\" height=\"28\" rx=\"7\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"0.2\" stroke-width=\"1\"/>",
                badge.bg, p.text
            );
            render_brand_mark_scaled(&mut svg, badge.mark, bx + 14.0, by + 14.0, badge.fg, 1.45);
            let _ = writeln!(
                svg,
                "  <text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"12.5\" font-weight=\"600\">{}</text>",
                bx + 36.0,
                y + 24.5,
                p.text,
                p.font_mono,
                escape_xml(lbl)
            );
            x += w + gap_x;
        }
    }

    svg.push_str("</svg>\n");
    Ok(svg)
}

pub fn parse_bench_rows(raw: &str) -> Result<Vec<BenchRow>, String> {
    let mut rows = Vec::new();
    for item in raw.split([',', '\n', ';']) {
        let part = item.trim();
        if part.is_empty() {
            continue;
        }
        let pieces: Vec<&str> = part.split(':').collect();
        if pieces.len() < 2 || pieces.len() > 3 {
            return Err(format!(
                "invalid bench row '{part}' (expected 'name:value' or 'name:value:unit')"
            ));
        }
        let name = pieces[0].trim();
        if name.is_empty() {
            return Err(format!("empty row name in '{part}'"));
        }
        let value: f64 = pieces[1]
            .trim()
            .parse()
            .map_err(|_| format!("invalid numeric value in '{part}'"))?;
        if !value.is_finite() || value < 0.0 {
            return Err(format!(
                "benchmark value must be non-negative finite in '{part}'"
            ));
        }
        let unit = pieces.get(2).map(|s| s.trim()).unwrap_or("").to_string();
        rows.push(BenchRow {
            name: name.to_string(),
            value,
            unit,
        });
    }
    if rows.is_empty() {
        return Err("at least one benchmark row is required".to_string());
    }
    Ok(rows)
}

fn format_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 && v.abs() < 1e9 {
        format!("{}", v.round() as i64)
    } else if v >= 100.0 {
        let s = format!("{v:.1}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn is_lower_better(metric_label: &str, rows: &[BenchRow]) -> bool {
    let m = metric_label.to_ascii_lowercase();
    if m.contains("throughput")
        || m.contains("ops/s")
        || m.contains("req/s")
        || m.contains("score")
        || m.contains("higher")
    {
        return false;
    }
    if m.contains("latency")
        || m.contains("time")
        || m.contains("size")
        || m.contains("ms")
        || m.contains("kb")
        || m.contains("mb")
        || m.contains("lower")
    {
        return true;
    }
    rows.iter().any(|r| {
        let u = r.unit.to_ascii_lowercase();
        matches!(
            u.as_str(),
            "ms" | "us" | "ns" | "s" | "kb" | "mb" | "gb" | "bytes"
        )
    })
}

pub fn render_bench_card_svg(opts: &BenchOptions) -> Result<String, String> {
    if opts.rows.is_empty() {
        return Err("at least one benchmark row is required".to_string());
    }
    let p = palette_for(opts.theme, opts.mode);
    let width = 960.0_f64;
    let pad_x = 40.0_f64;
    let header_h = 84.0_f64;
    let row_h = 54.0_f64;
    let footer_h = 50.0_f64;
    let height = header_h + (opts.rows.len() as f64) * row_h + footer_h;

    let max_val = opts
        .rows
        .iter()
        .map(|r| r.value)
        .fold(0.0_f64, f64::max)
        .max(1e-9);
    let min_pos = opts
        .rows
        .iter()
        .map(|r| r.value)
        .filter(|&v| v > 0.0)
        .fold(f64::INFINITY, f64::min);

    let lower_better = is_lower_better(&opts.metric_label, &opts.rows);
    let best_val = if lower_better { min_pos } else { max_val };

    let label_col_w = 240.0_f64;
    let bar_x = pad_x + label_col_w;
    let right_col_w = 220.0_f64;
    let bar_max_w = width - bar_x - right_col_w - pad_x;

    let mut svg = String::with_capacity(4096);
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width:.0} {height:.0}\" width=\"{width:.0}\" height=\"{height:.0}\" role=\"img\" aria-label=\"{}\">",
        escape_xml(&opts.title)
    );
    svg.push_str("  <defs>\n");
    let _ = write!(
        svg,
        "    <linearGradient id=\"bench-bg\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\n      <stop offset=\"0%\" stop-color=\"{}\"/>\n      <stop offset=\"100%\" stop-color=\"{}\"/>\n    </linearGradient>\n",
        p.bg_start, p.bg_end
    );
    svg.push_str("  </defs>\n");

    let _ = writeln!(
        svg,
        "  <rect width=\"{width:.0}\" height=\"{height:.0}\" rx=\"14\" fill=\"url(#bench-bg)\" stroke=\"{}\" stroke-width=\"1.5\"/>",
        p.border
    );

    // Header
    let metric_pill = if lower_better {
        format!("{} (lower is better)", opts.metric_label)
    } else {
        opts.metric_label.clone()
    };
    let mp_w = (approx_text_width(&metric_pill, 12.0, true) + 24.0).min(340.0);
    let max_title_w = ((width - pad_x * 2.0 - mp_w - 24.0) / 1.12).max(180.0);
    let mono_title = opts.theme == Theme::Terminal;
    let title_line = wrap_lines(&opts.title, max_title_w, 20.0, mono_title, 1)
        .into_iter()
        .next()
        .unwrap_or_else(|| opts.title.clone());
    let _ = writeln!(
        svg,
        "  <text x=\"{pad_x:.0}\" y=\"40\" fill=\"{}\" font-family=\"{}\" font-size=\"20\" font-weight=\"700\">{}</text>",
        p.text,
        p.font_display,
        escape_xml(&title_line)
    );
    let _ = writeln!(
        svg,
        "  <rect x=\"{:.1}\" y=\"20\" width=\"{mp_w:.1}\" height=\"26\" rx=\"13\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        width - pad_x - mp_w,
        p.badge_bg,
        p.border
    );
    let _ = writeln!(
        svg,
        "  <text x=\"{:.1}\" y=\"37\" text-anchor=\"middle\" fill=\"{}\" font-family=\"{}\" font-size=\"12\" font-weight=\"600\">{}</text>",
        width - pad_x - mp_w / 2.0,
        p.badge_text,
        p.font_mono,
        escape_xml(&metric_pill)
    );
    let _ = writeln!(
        svg,
        "  <line x1=\"{pad_x:.0}\" y1=\"64\" x2=\"{:.0}\" y2=\"64\" stroke=\"{}\" stroke-width=\"1\"/>",
        width - pad_x,
        p.border
    );

    // Subtle vertical gridlines across bar track
    for pct in [0.25, 0.5, 0.75, 1.0] {
        let gx = bar_x + bar_max_w * pct;
        let _ = writeln!(
            svg,
            "  <line x1=\"{gx:.1}\" y1=\"{:.1}\" x2=\"{gx:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\" stroke-dasharray=\"3 4\"/>",
            header_h - 6.0,
            height - footer_h - 6.0,
            p.grid
        );
    }

    for (idx, row) in opts.rows.iter().enumerate() {
        let ry = header_h + (idx as f64) * row_h;
        let cy = ry + row_h / 2.0;
        let is_best = (row.value - best_val).abs() < 1e-9 && best_val.is_finite();
        let fill_color = if is_best {
            p.good
        } else if idx == 1 {
            p.accent2
        } else {
            p.muted
        };

        let name_line = wrap_lines(&row.name, label_col_w - 18.0, 14.0, false, 1)
            .into_iter()
            .next()
            .unwrap_or_else(|| row.name.clone());
        let _ = writeln!(
            svg,
            "  <text x=\"{pad_x:.0}\" y=\"{:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"14\" font-weight=\"{}\">{}</text>",
            cy + 5.0,
            p.text,
            p.font_display,
            if is_best { "700" } else { "500" },
            escape_xml(&name_line)
        );

        let bar_h = 22.0_f64;
        let bar_y = cy - bar_h / 2.0;
        let _ = writeln!(
            svg,
            "  <rect x=\"{bar_x:.1}\" y=\"{bar_y:.1}\" width=\"{bar_max_w:.1}\" height=\"{bar_h:.1}\" rx=\"6\" fill=\"{}\"/>",
            p.surface_alt
        );
        let ratio = (row.value / max_val).clamp(0.0, 1.0);
        let fill_w = (bar_max_w * ratio).max(if row.value > 0.0 { 6.0 } else { 0.0 });
        let _ = writeln!(
            svg,
            "  <rect x=\"{bar_x:.1}\" y=\"{bar_y:.1}\" width=\"{fill_w:.1}\" height=\"{bar_h:.1}\" rx=\"6\" fill=\"{fill_color}\"/>"
        );

        let val_text = if row.unit.is_empty() {
            format_num(row.value)
        } else {
            format!("{} {}", format_num(row.value), row.unit)
        };
        let val_x = bar_x + bar_max_w + 14.0;
        let _ = writeln!(
            svg,
            "  <text x=\"{val_x:.1}\" y=\"{:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"13.5\" font-weight=\"700\">{}</text>",
            cy + 5.0,
            p.text,
            p.font_mono,
            escape_xml(&val_text)
        );

        // Comparison / speedup pill
        let badge_txt = if lower_better {
            if row.value > 0.0 && max_val > row.value {
                format!("{:.1}x faster", max_val / row.value)
            } else if is_best {
                "best".to_string()
            } else {
                "baseline".to_string()
            }
        } else if min_pos.is_finite() && min_pos > 0.0 && row.value > min_pos {
            format!("{:.1}x", row.value / min_pos)
        } else if is_best {
            "best".to_string()
        } else {
            "baseline".to_string()
        };

        let bw = (approx_text_width(&badge_txt, 11.5, true) + 18.0).min(110.0);
        let bx = width - pad_x - bw;
        let by = cy - 11.0;
        let _ = writeln!(
            svg,
            "  <rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{bw:.1}\" height=\"22\" rx=\"11\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            p.badge_bg,
            if is_best { p.good } else { p.border }
        );
        let _ = writeln!(
            svg,
            "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{}\" font-family=\"{}\" font-size=\"11.5\" font-weight=\"600\">{}</text>",
            bx + bw / 2.0,
            cy + 4.0,
            if is_best { p.good } else { p.muted },
            p.font_mono,
            escape_xml(&badge_txt)
        );
    }

    // Methodology footer
    let footer_text = opts
        .footer
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Reproducible local benchmark · bench/run_bench.sh");
    let _ = writeln!(
        svg,
        "  <line x1=\"{pad_x:.0}\" y1=\"{:.1}\" x2=\"{:.0}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\"/>",
        height - footer_h + 8.0,
        width - pad_x,
        height - footer_h + 8.0,
        p.border
    );
    let _ = writeln!(
        svg,
        "  <text x=\"{pad_x:.0}\" y=\"{:.1}\" fill=\"{}\" font-family=\"{}\" font-size=\"12\">{}</text>",
        height - 16.0,
        p.muted,
        p.font_mono,
        escape_xml(footer_text)
    );

    svg.push_str("</svg>\n");
    Ok(svg)
}
