use std::cell::RefCell;

use readme_visual_core::json::parse_json;
use readme_visual_core::{
    audit_readme_with_files, explain_project, parse_bench_rows,
    render_bench_card_svg as core_render_bench, render_flow_react as core_render_react,
    render_flow_svg as core_render_flow, render_hero_svg as core_render_hero,
    render_icon_strip_svg as core_render_icons, transform_project, Archetype, BenchOptions,
    ColorMode, FlowOptions, HeroOptions, IconsOptions, Theme,
};

thread_local! {
    static RESULT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn set_result(bytes: Vec<u8>) {
    RESULT_BUF.with(|buf| {
        *buf.borrow_mut() = bytes;
    });
}

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// # Safety
/// `ptr` must have been allocated by `alloc(len)`.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    RESULT_BUF.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn result_len() -> usize {
    RESULT_BUF.with(|buf| buf.borrow().len())
}

/// Accepts either raw README markdown OR a JSON object `{"readme":"...","repo_files":[...],"files":[{"path":"...","content":"..."}]}`.
/// Returns 0 on success (AuditReport JSON in result buffer), 1 on error.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn audit_readme_json(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };

    let (readme_text, files_with_content) = if input.trim_start().starts_with('{') {
        if let Ok(json) = parse_json(input) {
            if let Some(r) = json.get_str("readme") {
                let mut files: Vec<(String, String)> = json
                    .get("files")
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
                    .unwrap_or_default();
                if files.is_empty() {
                    files = json
                        .get("repo_files")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|x| x.as_str().map(|s| (s.to_string(), String::new())))
                                .collect()
                        })
                        .unwrap_or_default();
                }
                (r.to_string(), files)
            } else {
                (input.to_string(), Vec::new())
            }
        } else {
            (input.to_string(), Vec::new())
        }
    } else {
        (input.to_string(), Vec::new())
    };

    let rep = audit_readme_with_files(&readme_text, &files_with_content);
    set_result(rep.to_json().into_bytes());
    0
}

/// Expects JSON `{"title":"...","subtitle":"...","metrics":[...],"theme":"swiss","mode":"dark","eyebrow":null}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn render_hero_svg(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };
    let title = json.get_str("title").unwrap_or("Project").to_string();
    let subtitle = json
        .get_str("subtitle")
        .unwrap_or("Zero-dependency local utility")
        .to_string();
    let metrics = match json.get("metrics") {
        Some(v) if v.as_array().is_some() => v
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect(),
        Some(v) if v.as_str().is_some() => v
            .as_str()
            .unwrap()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        _ => vec!["<1 MB binary".to_string(), "MIT License".to_string()],
    };
    let theme = match Theme::parse(json.get_str("theme").unwrap_or("swiss")) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let mode = match ColorMode::parse(json.get_str("mode").unwrap_or("dark")) {
        Ok(m) => m,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let eyebrow = json.get_str("eyebrow").map(|s| s.to_string());

    let svg = core_render_hero(&HeroOptions {
        title,
        subtitle,
        metrics,
        theme,
        mode,
        eyebrow,
    });
    set_result(svg.into_bytes());
    0
}

/// Expects JSON `{"spec":"A -> B -> C","title":"Architecture","theme":"swiss","mode":"dark"}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn render_flow_svg(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };
    let spec = json.get_str("spec").unwrap_or("");
    let title = json
        .get_str("title")
        .unwrap_or("System Architecture")
        .to_string();
    let theme = match Theme::parse(json.get_str("theme").unwrap_or("swiss")) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let mode = match ColorMode::parse(json.get_str("mode").unwrap_or("dark")) {
        Ok(m) => m,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };

    match core_render_flow(spec, &FlowOptions { title, theme, mode }) {
        Ok(svg) => {
            set_result(svg.into_bytes());
            0
        }
        Err(e) => {
            set_result(e.into_bytes());
            1
        }
    }
}

/// Expects JSON `{"title":"...","metric":"Latency (ms)","rows":"A:1.2:ms,B:40:ms","theme":"swiss","mode":"dark","footer":"..."}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn render_bench_card_svg(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };
    let title = json
        .get_str("title")
        .unwrap_or("Benchmark Comparison")
        .to_string();
    let metric_label = json.get_str("metric").unwrap_or("Latency (ms)").to_string();
    let rows_raw = json.get_str("rows").unwrap_or("");
    let rows = match parse_bench_rows(rows_raw) {
        Ok(r) => r,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let theme = match Theme::parse(json.get_str("theme").unwrap_or("swiss")) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let mode = match ColorMode::parse(json.get_str("mode").unwrap_or("dark")) {
        Ok(m) => m,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let footer = json.get_str("footer").map(|s| s.to_string());

    match core_render_bench(&BenchOptions {
        title,
        metric_label,
        rows,
        theme,
        mode,
        footer,
    }) {
        Ok(svg) => {
            set_result(svg.into_bytes());
            0
        }
        Err(e) => {
            set_result(e.into_bytes());
            1
        }
    }
}

/// Expects JSON `{"project_name":"...","files":[{"path":"...","content":"..."}],"readme":"...","archetype":"auto","theme":"swiss","out_dir":"docs"}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn transform_project_json(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };

    let project_name = json.get_str("project_name").unwrap_or("my-project");
    let theme = match Theme::parse(json.get_str("theme").unwrap_or("swiss")) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let archetype = match json.get_str("archetype") {
        Some(s) if !s.trim().is_empty() && !s.eq_ignore_ascii_case("auto") => {
            match Archetype::parse(s) {
                Ok(a) => Some(a),
                Err(e) => {
                    set_result(e.into_bytes());
                    return 1;
                }
            }
        }
        _ => None,
    };
    let out_dir = json.get_str("out_dir").unwrap_or("docs");
    let readme = json.get_str("readme");
    let files: Vec<(String, String)> = json
        .get("files")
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
        .unwrap_or_default();

    let res = transform_project(&files, project_name, readme, archetype, theme, out_dir);
    set_result(res.to_json().into_bytes());
    0
}

/// Expects JSON `{"project_name":"...","files":[{"path":"...","content":"..."}],"readme":"...","changed_files":[...],"theme":"obsidian"}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn explain_repo_json(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };

    let project_name = json.get_str("project_name").unwrap_or("my-project");
    let theme = match Theme::parse(json.get_str("theme").unwrap_or("obsidian")) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let readme = json.get_str("readme");
    let files: Vec<(String, String)> = json
        .get("files")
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
        .unwrap_or_default();
    let changed_files: Vec<String> = match json.get("changed_files") {
        Some(v) if v.as_array().is_some() => v
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect(),
        Some(v) if v.as_str().is_some() => v
            .as_str()
            .unwrap()
            .split([',', '\n'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        _ => Vec::new(),
    };

    let res = explain_project(&files, project_name, readme, &changed_files, theme);
    set_result(res.to_json().into_bytes());
    0
}

/// Expects JSON `{"items":"rust,hono,drizzle,typst","title":"Tech Stack","theme":"obsidian","mode":"dark","per_row":8}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn render_icons_svg(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };
    let items: Vec<String> = match json.get("items") {
        Some(v) if v.as_array().is_some() => v
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect(),
        Some(v) if v.as_str().is_some() => v
            .as_str()
            .unwrap()
            .split([',', '\n', ' '])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    let title = json
        .get_str("title")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let theme = match Theme::parse(json.get_str("theme").unwrap_or("obsidian")) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let mode = match ColorMode::parse(json.get_str("mode").unwrap_or("dark")) {
        Ok(m) => m,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let per_row = json.get_u64("per_row").unwrap_or(8) as usize;
    match core_render_icons(&IconsOptions {
        title,
        items,
        theme,
        mode,
        per_row,
    }) {
        Ok(svg) => {
            set_result(svg.into_bytes());
            0
        }
        Err(e) => {
            set_result(e.into_bytes());
            1
        }
    }
}

/// Expects JSON `{"spec":"A -> B","title":"Architecture","theme":"obsidian","mode":"dark"}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn render_flow_react(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };
    let spec = json.get_str("spec").unwrap_or("");
    let title = json
        .get_str("title")
        .unwrap_or("System Architecture")
        .to_string();
    let theme = match Theme::parse(json.get_str("theme").unwrap_or("obsidian")) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let mode = match ColorMode::parse(json.get_str("mode").unwrap_or("dark")) {
        Ok(m) => m,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    match core_render_react(spec, &FlowOptions { title, theme, mode }) {
        Ok(tsx) => {
            set_result(tsx.into_bytes());
            0
        }
        Err(e) => {
            set_result(e.into_bytes());
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call_fn(f: unsafe extern "C" fn(*const u8, usize) -> u32, input: &str) -> (u32, String) {
        let ptr = alloc(input.len());
        unsafe {
            std::ptr::copy_nonoverlapping(input.as_ptr(), ptr, input.len());
            let rc = f(ptr, input.len());
            dealloc(ptr, input.len());
            let out_slice = std::slice::from_raw_parts(result_ptr(), result_len());
            (rc, std::str::from_utf8(out_slice).unwrap().to_string())
        }
    }

    #[test]
    fn wasm_abi_roundtrip_all_functions() {
        let (rc_audit, audit_json) = call_fn(audit_readme_json, "# Demo\n\nSimple text.\n");
        assert_eq!(rc_audit, 0);
        assert!(audit_json.contains("\"score\":"));
        assert!(audit_json.contains("\"agent_license_readiness\":"));

        let (rc_hero, hero_svg) = call_fn(
            render_hero_svg,
            r#"{"title":"Demo","subtitle":"Fast CLI","metrics":["500 KB"],"theme":"obsidian","mode":"dark"}"#,
        );
        assert_eq!(rc_hero, 0);
        assert!(hero_svg.starts_with("<svg "));

        let (rc_flow, flow_svg) = call_fn(
            render_flow_svg,
            r#"{"spec":"Gateway [go] -> Engine [rust] -> DB [postgres]","title":"Flow","theme":"swiss","mode":"light"}"#,
        );
        assert_eq!(rc_flow, 0);
        assert!(flow_svg.contains("Gateway"));
        assert!(flow_svg.contains(">RS</text>"));
        assert!(flow_svg.contains(">PG</text>"));

        let (rc_icons, icons_svg) = call_fn(
            render_icons_svg,
            r#"{"items":"rust,typst,aseprite,trino","title":"Stack","theme":"obsidian","mode":"dark","per_row":4}"#,
        );
        assert_eq!(rc_icons, 0);
        assert!(icons_svg.contains(">Typst</text>"));
        assert!(icons_svg.contains(">Aseprite</text>"));

        let (rc_react, react_tsx) = call_fn(
            render_flow_react,
            r#"{"spec":"Gateway [go] -> Engine [rust]","title":"Flow","theme":"obsidian","mode":"dark"}"#,
        );
        assert_eq!(rc_react, 0);
        assert!(react_tsx.contains("export function ArchitectureFlow()"));

        let (rc_bench, bench_svg) = call_fn(
            render_bench_card_svg,
            r#"{"title":"Speed","metric":"Latency (ms)","rows":"Rust:1.0:ms,Python:20.0:ms","theme":"terminal","mode":"dark"}"#,
        );
        assert_eq!(rc_bench, 0);
        assert!(bench_svg.contains("20.0x faster"));

        let (rc_tf, tf_json) = call_fn(
            transform_project_json,
            r##"{"project_name":"demo-cli","files":[{"path":"Cargo.toml","content":"[package]\nname=\"demo-cli\"\nversion=\"0.2.0\"\n[[bin]]\nname=\"demo-cli\"\n"},{"path":"LICENSE","content":"MIT License"}],"readme":"# demo-cli\n","theme":"swiss"}"##,
        );
        assert_eq!(rc_tf, 0);
        assert!(tf_json.contains("\"archetype\":\"cli\""));
        assert!(tf_json.contains("\"transformed_readme\":"));

        let (rc_ex, ex_json) = call_fn(
            explain_repo_json,
            r#"{"project_name":"hono-app","files":[{"path":"package.json","content":"{\"name\":\"hono-app\",\"dependencies\":{\"hono\":\"4.7.0\",\"inngest\":\"3.25.0\"}}"},{"path":"db/schema.sql","content":"SELECT 1;"}],"changed_files":["db/schema.sql"],"theme":"obsidian"}"#,
        );
        assert_eq!(rc_ex, 0);
        assert!(ex_json.contains("\"steps\":["));
        assert!(ex_json.contains("db/schema.sql"));
        assert!(ex_json.contains("\"walkthrough_html\":"));
    }
}
