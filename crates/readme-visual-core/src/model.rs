use crate::json::escape_json_str;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Swiss,
    Obsidian,
    Editorial,
    Terminal,
}

impl Theme {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "swiss" => Ok(Theme::Swiss),
            "obsidian" => Ok(Theme::Obsidian),
            "editorial" => Ok(Theme::Editorial),
            "terminal" => Ok(Theme::Terminal),
            other => Err(format!(
                "unknown theme '{other}' (expected swiss|obsidian|editorial|terminal)"
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Theme::Swiss => "swiss",
            Theme::Obsidian => "obsidian",
            Theme::Editorial => "editorial",
            Theme::Terminal => "terminal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorMode {
    #[default]
    Dark,
    Light,
}

impl ColorMode {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => Ok(ColorMode::Dark),
            "light" => Ok(ColorMode::Light),
            other => Err(format!("unknown mode '{other}' (expected dark|light)")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ColorMode::Dark => "dark",
            ColorMode::Light => "light",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_start: &'static str,
    pub bg_end: &'static str,
    pub surface: &'static str,
    pub surface_alt: &'static str,
    pub border: &'static str,
    pub grid: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
    pub accent2: &'static str,
    pub good: &'static str,
    pub warn: &'static str,
    pub badge_bg: &'static str,
    pub badge_text: &'static str,
    pub font_display: &'static str,
    pub font_mono: &'static str,
}

pub fn palette_for(theme: Theme, mode: ColorMode) -> Palette {
    let mono = "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace";
    let sans = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Inter, Roboto, sans-serif";
    let serif = "Georgia, 'Times New Roman', serif";

    match (theme, mode) {
        (Theme::Swiss, ColorMode::Dark) => Palette {
            bg_start: "#0b0f17",
            bg_end: "#111827",
            surface: "#151c28",
            surface_alt: "#1c2536",
            border: "#2b364a",
            grid: "#1d2636",
            text: "#f3f6fb",
            muted: "#94a3b8",
            accent: "#ef4444",
            accent2: "#38bdf8",
            good: "#22c55e",
            warn: "#f59e0b",
            badge_bg: "#1e293b",
            badge_text: "#e2e8f0",
            font_display: sans,
            font_mono: mono,
        },
        (Theme::Swiss, ColorMode::Light) => Palette {
            bg_start: "#ffffff",
            bg_end: "#f4f6f9",
            surface: "#ffffff",
            surface_alt: "#f1f5f9",
            border: "#cbd5e1",
            grid: "#e2e8f0",
            text: "#0f172a",
            muted: "#475569",
            accent: "#dc2626",
            accent2: "#0284c7",
            good: "#16a34a",
            warn: "#d97706",
            badge_bg: "#f8fafc",
            badge_text: "#1e293b",
            font_display: sans,
            font_mono: mono,
        },
        (Theme::Obsidian, ColorMode::Dark) => Palette {
            bg_start: "#090a10",
            bg_end: "#131625",
            surface: "#161a2b",
            surface_alt: "#1e243a",
            border: "#2f3756",
            grid: "#1c2238",
            text: "#eef2ff",
            muted: "#9ca3af",
            accent: "#60a5fa",
            accent2: "#a78bfa",
            good: "#34d399",
            warn: "#fbbf24",
            badge_bg: "#1b2136",
            badge_text: "#dbeafe",
            font_display: sans,
            font_mono: mono,
        },
        (Theme::Obsidian, ColorMode::Light) => Palette {
            bg_start: "#f8faff",
            bg_end: "#eef2ff",
            surface: "#ffffff",
            surface_alt: "#e0e7ff",
            border: "#c7d2fe",
            grid: "#e0e7ff",
            text: "#111827",
            muted: "#4b5563",
            accent: "#2563eb",
            accent2: "#7c3aed",
            good: "#059669",
            warn: "#d97706",
            badge_bg: "#eef2ff",
            badge_text: "#1e3a8a",
            font_display: sans,
            font_mono: mono,
        },
        (Theme::Editorial, ColorMode::Dark) => Palette {
            bg_start: "#141210",
            bg_end: "#1e1a16",
            surface: "#231e19",
            surface_alt: "#2c2620",
            border: "#443a30",
            grid: "#2c251e",
            text: "#faf6f0",
            muted: "#b8ab9c",
            accent: "#f59e0b",
            accent2: "#fb7185",
            good: "#4ade80",
            warn: "#facc15",
            badge_bg: "#2b241d",
            badge_text: "#fef3c7",
            font_display: serif,
            font_mono: mono,
        },
        (Theme::Editorial, ColorMode::Light) => Palette {
            bg_start: "#fcfaf6",
            bg_end: "#f3ede2",
            surface: "#ffffff",
            surface_alt: "#f7f1e7",
            border: "#d6cab8",
            grid: "#e9dfd0",
            text: "#1c1917",
            muted: "#57534e",
            accent: "#b45309",
            accent2: "#be123c",
            good: "#15803d",
            warn: "#b45309",
            badge_bg: "#faf5eb",
            badge_text: "#451a03",
            font_display: serif,
            font_mono: mono,
        },
        (Theme::Terminal, ColorMode::Dark) => Palette {
            bg_start: "#060b08",
            bg_end: "#0c1610",
            surface: "#0f1c14",
            surface_alt: "#14261b",
            border: "#1f422b",
            grid: "#12261a",
            text: "#dcfce7",
            muted: "#86efac",
            accent: "#22c55e",
            accent2: "#2dd4bf",
            good: "#4ade80",
            warn: "#eab308",
            badge_bg: "#0e2216",
            badge_text: "#bbf7d0",
            font_display: mono,
            font_mono: mono,
        },
        (Theme::Terminal, ColorMode::Light) => Palette {
            bg_start: "#f4fbf7",
            bg_end: "#e7f5ed",
            surface: "#ffffff",
            surface_alt: "#dcfce7",
            border: "#86efac",
            grid: "#d1fae5",
            text: "#052e16",
            muted: "#166534",
            accent: "#15803d",
            accent2: "#0f766e",
            good: "#16a34a",
            warn: "#ca8a04",
            badge_bg: "#ecfdf5",
            badge_text: "#14532d",
            font_display: mono,
            font_mono: mono,
        },
    }
}

#[derive(Debug, Clone)]
pub struct HeroOptions {
    pub title: String,
    pub subtitle: String,
    pub metrics: Vec<String>,
    pub theme: Theme,
    pub mode: ColorMode,
    pub eyebrow: Option<String>,
}

impl Default for HeroOptions {
    fn default() -> Self {
        Self {
            title: "Project Title".to_string(),
            subtitle: "Zero-dependency local developer tool".to_string(),
            metrics: vec!["< 1 MB binary".to_string(), "MIT License".to_string()],
            theme: Theme::Swiss,
            mode: ColorMode::Dark,
            eyebrow: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FlowOptions {
    pub title: String,
    pub theme: Theme,
    pub mode: ColorMode,
}

impl Default for FlowOptions {
    fn default() -> Self {
        Self {
            title: "System Architecture".to_string(),
            theme: Theme::Swiss,
            mode: ColorMode::Dark,
        }
    }
}

#[derive(Debug, Clone)]
pub struct IconsOptions {
    pub title: Option<String>,
    pub items: Vec<String>,
    pub theme: Theme,
    pub mode: ColorMode,
    pub per_row: usize,
}

impl Default for IconsOptions {
    fn default() -> Self {
        Self {
            title: None,
            items: Vec::new(),
            theme: Theme::Swiss,
            mode: ColorMode::Dark,
            per_row: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BenchRow {
    pub name: String,
    pub value: f64,
    pub unit: String,
}

#[derive(Debug, Clone)]
pub struct BenchOptions {
    pub title: String,
    pub metric_label: String,
    pub rows: Vec<BenchRow>,
    pub theme: Theme,
    pub mode: ColorMode,
    pub footer: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Archetype {
    Cli,
    AgentSkill,
    McpServer,
    LibrarySdk,
    WebApp,
    Research,
}

impl Archetype {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cli" => Ok(Archetype::Cli),
            "agent-skill" | "skill" | "agent" => Ok(Archetype::AgentSkill),
            "mcp-server" | "mcp" => Ok(Archetype::McpServer),
            "library-sdk" | "library" | "sdk" | "lib" => Ok(Archetype::LibrarySdk),
            "web-app" | "web" | "webapp" | "app" => Ok(Archetype::WebApp),
            "research" | "paper" | "ml" => Ok(Archetype::Research),
            other => Err(format!(
                "unknown archetype '{other}' (expected cli|agent-skill|mcp-server|library-sdk|web-app|research)"
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Archetype::Cli => "cli",
            Archetype::AgentSkill => "agent-skill",
            Archetype::McpServer => "mcp-server",
            Archetype::LibrarySdk => "library-sdk",
            Archetype::WebApp => "web-app",
            Archetype::Research => "research",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Archetype::Cli => "CLI Tool",
            Archetype::AgentSkill => "Agent Skill",
            Archetype::McpServer => "MCP Server",
            Archetype::LibrarySdk => "Library / SDK",
            Archetype::WebApp => "Web App / WASM",
            Archetype::Research => "Research / Benchmark",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentLicenseReadiness {
    pub has_agents_md: bool,
    pub has_claude_md: bool,
    pub has_ai_md: bool,
    pub has_design_md: bool,
    pub has_guides_index: bool,
    pub has_claude_plugin: bool,
    pub has_codex_plugin: bool,
    pub has_cursor_plugin: bool,
    pub has_gemini_extension: bool,
    pub has_mcp_json: bool,
    pub has_server_json: bool,
    pub has_readme_spec: bool,
    pub skill_files: Vec<String>,
    pub license_type: String,
    pub security_warnings: Vec<String>,
    pub hype_phrases: Vec<String>,
    pub readiness_summary: String,
}

fn push_json_array(out: &mut String, items: &[String]) {
    out.push('[');
    for (i, s) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&escape_json_str(s));
    }
    out.push(']');
}

impl AgentLicenseReadiness {
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(384);
        out.push('{');
        for (i, (k, v)) in [
            ("has_agents_md", self.has_agents_md),
            ("has_claude_md", self.has_claude_md),
            ("has_ai_md", self.has_ai_md),
            ("has_design_md", self.has_design_md),
            ("has_guides_index", self.has_guides_index),
            ("has_claude_plugin", self.has_claude_plugin),
            ("has_codex_plugin", self.has_codex_plugin),
            ("has_cursor_plugin", self.has_cursor_plugin),
            ("has_gemini_extension", self.has_gemini_extension),
            ("has_mcp_json", self.has_mcp_json),
            ("has_server_json", self.has_server_json),
            ("has_readme_spec", self.has_readme_spec),
        ]
        .iter()
        .enumerate()
        {
            if i > 0 {
                out.push(',');
            }
            out.push('"');
            out.push_str(k);
            out.push_str("\":");
            out.push_str(if *v { "true" } else { "false" });
        }
        out.push_str(",\"skill_files\":");
        push_json_array(&mut out, &self.skill_files);
        out.push_str(",\"license_type\":");
        out.push_str(&escape_json_str(&self.license_type));
        out.push_str(",\"security_warnings\":");
        push_json_array(&mut out, &self.security_warnings);
        out.push_str(",\"hype_phrases\":");
        push_json_array(&mut out, &self.hype_phrases);
        out.push_str(",\"readiness_summary\":");
        out.push_str(&escape_json_str(&self.readiness_summary));
        out.push('}');
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditFinding {
    pub check_id: String,
    pub title: String,
    pub passed: bool,
    pub points: u32,
    pub max_points: u32,
    pub line: Option<usize>,
    pub detail: String,
    pub fix_snippet: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditReport {
    pub score: u32,
    pub max_score: u32,
    pub grade: String,
    pub line_count: usize,
    pub emoji_count: usize,
    pub ascii_art_lines: Vec<usize>,
    pub broken_links: Vec<String>,
    pub findings: Vec<AuditFinding>,
    pub agent_license_readiness: AgentLicenseReadiness,
    pub summary: String,
}

impl AuditReport {
    pub fn to_json(&self) -> String {
        let ascii_json: Vec<String> = self.ascii_art_lines.iter().map(|l| l.to_string()).collect();
        let broken_json: Vec<String> = self
            .broken_links
            .iter()
            .map(|l| escape_json_str(l))
            .collect();
        let findings_json: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                let line_str = match f.line {
                    Some(l) => l.to_string(),
                    None => "null".to_string(),
                };
                let fix_str = match &f.fix_snippet {
                    Some(s) => escape_json_str(s),
                    None => "null".to_string(),
                };
                format!(
                    concat!(
                        "{{\"check_id\":{},\"title\":{},\"passed\":{},\"points\":{},\"max_points\":{},",
                        "\"line\":{},\"detail\":{},\"fix_snippet\":{}}}"
                    ),
                    escape_json_str(&f.check_id),
                    escape_json_str(&f.title),
                    f.passed,
                    f.points,
                    f.max_points,
                    line_str,
                    escape_json_str(&f.detail),
                    fix_str
                )
            })
            .collect();

        format!(
            concat!(
                "{{\"score\":{},\"max_score\":{},\"grade\":{},\"line_count\":{},",
                "\"emoji_count\":{},\"ascii_art_lines\":[{}],\"broken_links\":[{}],",
                "\"summary\":{},\"agent_license_readiness\":{},\"findings\":[{}]}}"
            ),
            self.score,
            self.max_score,
            escape_json_str(&self.grade),
            self.line_count,
            self.emoji_count,
            ascii_json.join(","),
            broken_json.join(","),
            escape_json_str(&self.summary),
            self.agent_license_readiness.to_json(),
            findings_json.join(",")
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMetadata {
    pub name: String,
    pub description: String,
    pub language: String,
    pub version: String,
    pub license_present: bool,
    pub has_skill: bool,
    pub has_mcp: bool,
    pub install_cmd: String,
    pub detected_files: Vec<String>,
}

impl ProjectMetadata {
    pub fn to_json(&self) -> String {
        let files: Vec<String> = self
            .detected_files
            .iter()
            .map(|f| escape_json_str(f))
            .collect();
        format!(
            concat!(
                "{{\"name\":{},\"description\":{},\"language\":{},\"version\":{},",
                "\"license_present\":{},\"has_skill\":{},\"has_mcp\":{},",
                "\"install_cmd\":{},\"detected_files\":[{}]}}"
            ),
            escape_json_str(&self.name),
            escape_json_str(&self.description),
            escape_json_str(&self.language),
            escape_json_str(&self.version),
            self.license_present,
            self.has_skill,
            self.has_mcp,
            escape_json_str(&self.install_cmd),
            files.join(",")
        )
    }
}

#[derive(Debug, Clone)]
pub struct ScaffoldBundle {
    pub metadata: ProjectMetadata,
    pub hero_dark_svg: String,
    pub hero_light_svg: String,
    pub architecture_svg: String,
    pub bench_card_svg: String,
    pub picture_markdown: String,
    pub gallery_markdown: String,
    pub audit_before: Option<AuditReport>,
}

impl ScaffoldBundle {
    pub fn to_json(&self) -> String {
        let audit_json = match &self.audit_before {
            Some(a) => a.to_json(),
            None => "null".to_string(),
        };
        format!(
            concat!(
                "{{\"metadata\":{},\"hero_dark_svg\":{},\"hero_light_svg\":{},",
                "\"architecture_svg\":{},\"bench_card_svg\":{},",
                "\"picture_markdown\":{},\"gallery_markdown\":{},\"audit_before\":{}}}"
            ),
            self.metadata.to_json(),
            escape_json_str(&self.hero_dark_svg),
            escape_json_str(&self.hero_light_svg),
            escape_json_str(&self.architecture_svg),
            escape_json_str(&self.bench_card_svg),
            escape_json_str(&self.picture_markdown),
            escape_json_str(&self.gallery_markdown),
            audit_json
        )
    }
}

#[derive(Debug, Clone)]
pub struct TransformResult {
    pub metadata: ProjectMetadata,
    pub archetype: Archetype,
    pub stack_tags: Vec<String>,
    pub recommended_hero_cmd: String,
    pub recommended_flow_spec: String,
    pub recommended_flow_cmd: String,
    pub recommended_bench_cmd: String,
    pub transformed_readme: String,
    pub walkthrough_html: String,
    pub audit_before: Option<AuditReport>,
    pub audit_after: AuditReport,
    pub scaffold: ScaffoldBundle,
    pub notes: Vec<String>,
}

impl TransformResult {
    pub fn to_json(&self) -> String {
        let tags_json: Vec<String> = self.stack_tags.iter().map(|t| escape_json_str(t)).collect();
        let notes_json: Vec<String> = self.notes.iter().map(|n| escape_json_str(n)).collect();
        let audit_before_json = match &self.audit_before {
            Some(a) => a.to_json(),
            None => "null".to_string(),
        };
        format!(
            concat!(
                "{{\"metadata\":{},\"archetype\":{},\"archetype_label\":{},\"stack_tags\":[{}],",
                "\"recommended_hero_cmd\":{},\"recommended_flow_spec\":{},",
                "\"recommended_flow_cmd\":{},\"recommended_bench_cmd\":{},",
                "\"transformed_readme\":{},\"walkthrough_html\":{},\"audit_before\":{},\"audit_after\":{},",
                "\"scaffold\":{},\"notes\":[{}]}}"
            ),
            self.metadata.to_json(),
            escape_json_str(self.archetype.as_str()),
            escape_json_str(self.archetype.label()),
            tags_json.join(","),
            escape_json_str(&self.recommended_hero_cmd),
            escape_json_str(&self.recommended_flow_spec),
            escape_json_str(&self.recommended_flow_cmd),
            escape_json_str(&self.recommended_bench_cmd),
            escape_json_str(&self.transformed_readme),
            escape_json_str(&self.walkthrough_html),
            audit_before_json,
            self.audit_after.to_json(),
            self.scaffold.to_json(),
            notes_json.join(","),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainStep {
    pub step_index: usize,
    pub title: String,
    pub cluster: String,
    pub role: String,
    pub nodes: Vec<String>,
    pub files: Vec<String>,
    pub changed_files: Vec<String>,
}

impl ExplainStep {
    pub fn to_json(&self) -> String {
        let nodes_j: Vec<String> = self.nodes.iter().map(|s| escape_json_str(s)).collect();
        let files_j: Vec<String> = self.files.iter().map(|s| escape_json_str(s)).collect();
        let ch_j: Vec<String> = self
            .changed_files
            .iter()
            .map(|s| escape_json_str(s))
            .collect();
        format!(
            concat!(
                "{{\"step_index\":{},\"title\":{},\"cluster\":{},\"role\":{},",
                "\"nodes\":[{}],\"files\":[{}],\"changed_files\":[{}]}}"
            ),
            self.step_index,
            escape_json_str(&self.title),
            escape_json_str(&self.cluster),
            escape_json_str(&self.role),
            nodes_j.join(","),
            files_j.join(","),
            ch_j.join(","),
        )
    }
}

#[derive(Debug, Clone)]
pub struct ExplainResult {
    pub metadata: ProjectMetadata,
    pub archetype: Archetype,
    pub stack_tags: Vec<String>,
    pub flow_spec: String,
    pub architecture_svg: String,
    pub changed_files: Vec<String>,
    pub impacted_steps: Vec<usize>,
    pub steps: Vec<ExplainStep>,
    pub walkthrough_html: String,
    pub summary: String,
}

impl ExplainResult {
    pub fn to_json(&self) -> String {
        let tags_j: Vec<String> = self.stack_tags.iter().map(|s| escape_json_str(s)).collect();
        let ch_j: Vec<String> = self
            .changed_files
            .iter()
            .map(|s| escape_json_str(s))
            .collect();
        let imp_j: Vec<String> = self.impacted_steps.iter().map(|i| i.to_string()).collect();
        let steps_j: Vec<String> = self.steps.iter().map(|s| s.to_json()).collect();
        format!(
            concat!(
                "{{\"metadata\":{},\"archetype\":{},\"archetype_label\":{},\"stack_tags\":[{}],",
                "\"flow_spec\":{},\"architecture_svg\":{},\"changed_files\":[{}],",
                "\"impacted_steps\":[{}],\"steps\":[{}],\"walkthrough_html\":{},\"summary\":{}}}"
            ),
            self.metadata.to_json(),
            escape_json_str(self.archetype.as_str()),
            escape_json_str(self.archetype.label()),
            tags_j.join(","),
            escape_json_str(&self.flow_spec),
            escape_json_str(&self.architecture_svg),
            ch_j.join(","),
            imp_j.join(","),
            steps_j.join(","),
            escape_json_str(&self.walkthrough_html),
            escape_json_str(&self.summary),
        )
    }
}
