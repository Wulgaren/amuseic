use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::path::{Component, Path, PathBuf};

unsafe extern "C" {
    fn amuseic_clear_qml_component_cache();
    fn amuseic_register_font_file(path_utf8: *const std::ffi::c_char) -> i32;
}

const DEFAULT_THEME_CSS: &str = r#"/*
 * @name Default
 * @author AMuseic
 * @version 1.0.0
 * @description Native AMuseic appearance with floating glass player bar and translucent sidebar.
 */
:root {
  --preview-bg: #17171a;
  --preview-surface: #1d1d21;
  --preview-accent: #0a84ff;
}
"#;

const RETRO_THEME_CSS: &str = r#"/*
 * @name Retro
 * @author AMuseic
 * @version 1.1.0
 * @description Classic desktop player layout with a top-docked transport bar, crisp metallic surfaces, and configurable presets.
 */

@config style {
  label: "Color Palette";
  description: "Choose a classic metallic surface preset.";
  type: select;
  default: classic-metal;
  options: classic-metal "Classic Metal", aqua-blue "Aqua Blue", dark-graphite "Dark Graphite";
}

@config player-dock {
  label: "Player Bar Position";
  description: "Dock the transport bar to the top, bottom, or keep it floating.";
  type: select;
  default: top-docked;
  options: top-docked "Top Bar", bottom-docked "Bottom Docked", bottom-floating "Floating Pill";
}

@config sidebar-side {
  label: "Sidebar Position";
  description: "Place the navigation sidebar on the left or right edge.";
  type: select;
  default: left;
  options: left "Left", right "Right";
}

@config compact-radius {
  label: "Crisp Classic Corners";
  description: "Use tighter desktop corner radii across cards and controls.";
  type: bool;
  default: true;
}

@config glass-opacity {
  label: "Surface Opacity";
  description: "Adjust translucency of the sidebar and transport bar.";
  type: range;
  min: 0.50;
  max: 0.96;
  step: 0.02;
  default: 0.88;
}

:root {
  --preview-bg: #d4d7dc;
  --preview-surface: #bfc4cc;
  --preview-accent: #2c6be0;
  --glass-tint-opacity: var(--cfg-glass-opacity);
  --glass-blur-strength: 0.45;
  --glass-saturation: 1.15;
  --radius-sm: 4px;
  --radius-md: 6px;
  --radius-lg: 8px;
  --artwork-radius: 4px;
  --nav-item-height: 30px;
}

:root[config="compact-radius:false"] {
  --radius-sm: 6px;
  --radius-md: 10px;
  --radius-lg: 14px;
  --artwork-radius: 8px;
}

:root[mode="light"] {
  --page-bg: #e7e9ed;
  --shelf-bg: rgba(0, 0, 0, 0.05);
  --sidebar-surface: #d6dae2;
  --nav-sidebar-selected: rgba(44, 107, 224, 0.18);
  --navigation-border: rgba(0, 0, 0, 0.18);
  --player-background: #cfd4dd;
  --glass-background: #d8dce3;
  --glass-stroke: rgba(0, 0, 0, 0.22);
  --accent: #2c6be0;
  --text-primary: #181a1f;
  --text-secondary: #4a505c;
}

:root[mode="dark"] {
  --page-bg: #1e2024;
  --shelf-bg: rgba(255, 255, 255, 0.05);
  --sidebar-surface: #262930;
  --nav-sidebar-selected: rgba(94, 155, 255, 0.22);
  --navigation-border: rgba(255, 255, 255, 0.14);
  --player-background: #2b2f37;
  --glass-background: #252830;
  --glass-stroke: rgba(255, 255, 255, 0.18);
  --accent: #5e9bff;
  --text-primary: #f0f2f6;
  --text-secondary: #adb4c2;
}

:root[config="style:aqua-blue"] {
  --preview-bg: #d9e4f2;
  --preview-surface: #c5d6eb;
  --preview-accent: #1c78f2;
}

:root[mode="light"][config="style:aqua-blue"] {
  --page-bg: #eef3fa;
  --sidebar-surface: #d7e3f4;
  --player-background: #cfe0f5;
  --accent: #1c78f2;
}

:root[mode="dark"][config="style:aqua-blue"] {
  --page-bg: #141c29;
  --sidebar-surface: #1b273a;
  --player-background: #1f2e45;
  --accent: #4aa3ff;
}

:root[config="style:dark-graphite"] {
  --preview-bg: #18191c;
  --preview-surface: #25272d;
  --preview-accent: #8e96a8;
}

:root[mode="light"][config="style:dark-graphite"] {
  --page-bg: #dfe1e5;
  --sidebar-surface: #c9ccd2;
  --player-background: #c1c5cc;
  --accent: #5a6270;
}

:root[mode="dark"][config="style:dark-graphite"] {
  --page-bg: #17181b;
  --sidebar-surface: #202227;
  --player-background: #262930;
  --accent: #9aa3b5;
}

PlayerBar {
  dock: var(--cfg-player-dock);
  height: 58px;
  max-width: 960px;
  margin: 12px;
}

NavigationSidebar {
  dock: var(--cfg-sidebar-side);
  width: 236px;
}

SidePanel {
  dock: right;
  width: 310px;
}

SidePanel[config="sidebar-side:right"] {
  dock: left;
}
"#;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfigOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfigItem {
    pub key: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub default: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<ThemeConfigOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeSummary {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub source: String,
    pub builtin: bool,
    pub preview_bg: String,
    pub preview_surface: String,
    pub preview_accent: String,
    pub has_qml_slots: bool,
    pub slots: Vec<String>,
    pub config_schema: Vec<ThemeConfigItem>,
}

#[derive(Debug, Clone)]
struct CssDecl {
    prop: String,
    value: String,
    important: bool,
}

#[derive(Debug, Clone)]
struct CssBlock {
    selector: String,
    forced_mode: Option<String>,
    declarations: Vec<CssDecl>,
    order: usize,
}

#[derive(Debug, Clone, Default)]
struct ThemeMeta {
    name: String,
    author: String,
    version: String,
    description: String,
    source: String,
}

#[derive(Debug, Clone)]
enum ConfigMatcher {
    Eq(String, String),
    Neq(String, String),
}

pub fn themes_dir_path() -> Option<PathBuf> {
    crate::bridge::settings_dir_path().map(|dir| dir.join("themes"))
}

pub fn ensure_themes_dir() -> Option<PathBuf> {
    let dir = themes_dir_path()?;
    let _ = std::fs::create_dir_all(&dir);
    Some(dir)
}

pub fn clear_qml_cache() {
    unsafe {
        amuseic_clear_qml_component_cache();
    }
}

pub fn open_themes_folder() {
    let Some(dir) = ensure_themes_dir() else {
        return;
    };
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&dir).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(&dir).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
    }
}

fn path_to_file_url(path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    url::Url::from_file_path(&abs)
        .map(|u| u.to_string())
        .unwrap_or_else(|_| format!("file://{}", abs.display()))
}

fn strip_css_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut in_str: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = in_str {
            out.push(b as char);
            if b == b'\\' && i + 1 < bytes.len() {
                i += 1;
                out.push(bytes[i] as char);
            } else if b == q {
                in_str = None;
            }
            i += 1;
            continue;
        }
        if b == b'"' || b == b'\'' {
            in_str = Some(b);
            out.push(b as char);
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        out.push(b as char);
        i += 1;
    }
    out
}

fn expand_css_imports(
    css: &str,
    theme_dir: Option<&Path>,
    visited: &mut HashSet<PathBuf>,
    depth: usize,
) -> String {
    let Some(dir) = theme_dir else {
        return css.to_owned();
    };
    if depth >= 4 {
        return css.to_owned();
    }
    let mut out = String::with_capacity(css.len());
    for line in css.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("@import") {
            let target = rest.trim().trim_end_matches(';').trim();
            let rel = target
                .strip_prefix("url(")
                .and_then(|v| v.strip_suffix(')'))
                .map(unquote)
                .unwrap_or_else(|| unquote(target));
            if is_safe_relative_path(&rel) {
                let candidate = dir.join(&rel);
                if candidate.is_file() && visited.insert(candidate.clone()) {
                    if let Ok(imported) = std::fs::read_to_string(&candidate) {
                        out.push_str(&expand_css_imports(&imported, Some(dir), visited, depth + 1));
                        out.push('\n');
                        continue;
                    }
                }
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn parse_header_metadata(css: &str) -> ThemeMeta {
    let mut meta = ThemeMeta::default();
    let bytes = css.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'/' && bytes[i + 1] == b'*' {
            let start = i + 2;
            let mut end = start;
            while end + 1 < bytes.len() && !(bytes[end] == b'*' && bytes[end + 1] == b'/') {
                end += 1;
            }
            let block = &css[start..end];
            for line in block.lines() {
                let cleaned = line.trim().trim_start_matches('*').trim();
                if let Some(rest) = cleaned.strip_prefix('@') {
                    let mut parts = rest.splitn(2, char::is_whitespace);
                    let key = parts.next().unwrap_or("").trim().to_ascii_lowercase();
                    let val = parts.next().unwrap_or("").trim().to_owned();
                    if val.is_empty() {
                        continue;
                    }
                    match key.as_str() {
                        "name" if meta.name.is_empty() => meta.name = val,
                        "author" if meta.author.is_empty() => meta.author = val,
                        "version" if meta.version.is_empty() => meta.version = val,
                        "description" if meta.description.is_empty() => meta.description = val,
                        "source" if meta.source.is_empty() => meta.source = val,
                        _ => {}
                    }
                }
            }
            i = (end + 2).min(bytes.len());
        } else {
            i += 1;
        }
    }
    meta
}

fn unquote(s: &str) -> String {
    let t = s.trim();
    if (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
        || (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
    {
        t[1..t.len() - 1].to_owned()
    } else {
        t.to_owned()
    }
}

fn combine_nested_selector(parent: &str, child: &str) -> String {
    let mut out = Vec::new();
    for p in split_selectors(parent) {
        for c in split_selectors(child) {
            if c.contains('&') {
                out.push(c.replace('&', &p));
            } else if c.starts_with(':') || c.starts_with('[') {
                out.push(format!("{p}{c}"));
            } else {
                out.push(format!("{p} {c}"));
            }
        }
    }
    out.join(", ")
}

fn parse_block_body_with_nesting(
    body: &str,
    parent_selector: &str,
    forced_mode: Option<&str>,
    blocks: &mut Vec<CssBlock>,
    order_counter: &mut usize,
) -> Vec<CssDecl> {
    let mut decls = Vec::new();
    let mut cur = String::new();
    let mut in_str: Option<char> = None;
    let mut paren_depth = 0i32;
    let mut chars = body.char_indices().peekable();

    let push_decl = |raw: &str, out: &mut Vec<CssDecl>| {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        if let Some(colon) = trimmed.find(':') {
            let k = trimmed[..colon].trim().to_owned();
            let mut v = trimmed[colon + 1..].trim().to_owned();
            let mut important = false;
            if v.to_ascii_lowercase().ends_with("!important") {
                important = true;
                let cut = v.len() - "!important".len();
                v = v[..cut].trim().to_owned();
            }
            if !k.is_empty() && !v.is_empty() {
                out.push(CssDecl {
                    prop: k,
                    value: v,
                    important,
                });
            }
        }
    };

    while let Some((idx, ch)) = chars.next() {
        if let Some(q) = in_str {
            cur.push(ch);
            if ch == '\\' {
                if let Some((_, next_ch)) = chars.next() {
                    cur.push(next_ch);
                }
            } else if ch == q {
                in_str = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                in_str = Some(ch);
                cur.push(ch);
            }
            '(' => {
                paren_depth += 1;
                cur.push(ch);
            }
            ')' => {
                paren_depth = (paren_depth - 1).max(0);
                cur.push(ch);
            }
            ';' if paren_depth == 0 => {
                push_decl(&cur, &mut decls);
                cur.clear();
            }
            '{' if paren_depth == 0 => {
                let nested_sel = cur.trim().to_owned();
                cur.clear();
                let nested_start = idx + 1;
                let mut depth = 1i32;
                let mut nested_end = body.len();
                let mut sub_str: Option<char> = None;
                while let Some((bidx, bch)) = chars.next() {
                    if let Some(q) = sub_str {
                        if bch == '\\' {
                            let _ = chars.next();
                        } else if bch == q {
                            sub_str = None;
                        }
                        continue;
                    }
                    if bch == '"' || bch == '\'' {
                        sub_str = Some(bch);
                    } else if bch == '{' {
                        depth += 1;
                    } else if bch == '}' {
                        depth -= 1;
                        if depth == 0 {
                            nested_end = bidx;
                            break;
                        }
                    }
                }
                let nested_body = &body[nested_start..nested_end];
                if nested_sel.to_ascii_lowercase().starts_with("@media") {
                    let lower_sel = nested_sel.to_ascii_lowercase();
                    let media_mode = if lower_sel.contains("prefers-color-scheme")
                        && lower_sel.contains("dark")
                    {
                        Some("dark")
                    } else if lower_sel.contains("prefers-color-scheme")
                        && lower_sel.contains("light")
                    {
                        Some("light")
                    } else {
                        forced_mode
                    };
                    let inner_decls = parse_block_body_with_nesting(
                        nested_body,
                        parent_selector,
                        media_mode,
                        blocks,
                        order_counter,
                    );
                    if !inner_decls.is_empty() {
                        *order_counter += 1;
                        blocks.push(CssBlock {
                            selector: parent_selector.to_owned(),
                            forced_mode: media_mode.map(str::to_owned),
                            declarations: inner_decls,
                            order: *order_counter,
                        });
                    }
                } else if !nested_sel.is_empty() {
                    let combined = combine_nested_selector(parent_selector, &nested_sel);
                    let inner_decls = parse_block_body_with_nesting(
                        nested_body,
                        &combined,
                        forced_mode,
                        blocks,
                        order_counter,
                    );
                    if !inner_decls.is_empty() {
                        *order_counter += 1;
                        blocks.push(CssBlock {
                            selector: combined,
                            forced_mode: forced_mode.map(str::to_owned),
                            declarations: inner_decls,
                            order: *order_counter,
                        });
                    }
                }
            }
            _ => cur.push(ch),
        }
    }
    push_decl(&cur, &mut decls);
    decls
}

fn parse_css_blocks_with_mode(
    clean: &str,
    forced_mode: Option<&str>,
    blocks: &mut Vec<CssBlock>,
    order_counter: &mut usize,
) {
    let mut chars = clean.char_indices().peekable();
    let mut sel_start = 0usize;

    while let Some((idx, ch)) = chars.next() {
        if ch == '{' {
            let selector = clean[sel_start..idx].trim().to_owned();
            let body_start = idx + 1;
            let mut depth = 1i32;
            let mut body_end = clean.len();
            let mut in_str: Option<char> = None;
            while let Some((bidx, bch)) = chars.next() {
                if let Some(q) = in_str {
                    if bch == '\\' {
                        let _ = chars.next();
                    } else if bch == q {
                        in_str = None;
                    }
                    continue;
                }
                if bch == '"' || bch == '\'' {
                    in_str = Some(bch);
                } else if bch == '{' {
                    depth += 1;
                } else if bch == '}' {
                    depth -= 1;
                    if depth == 0 {
                        body_end = bidx;
                        break;
                    }
                }
            }
            let body = &clean[body_start..body_end];
            if selector.to_ascii_lowercase().starts_with("@media") {
                let lower_sel = selector.to_ascii_lowercase();
                let media_mode = if lower_sel.contains("prefers-color-scheme")
                    && lower_sel.contains("dark")
                {
                    Some("dark")
                } else if lower_sel.contains("prefers-color-scheme")
                    && lower_sel.contains("light")
                {
                    Some("light")
                } else {
                    forced_mode
                };
                parse_css_blocks_with_mode(body, media_mode, blocks, order_counter);
            } else if !selector.is_empty() {
                let my_order = {
                    *order_counter += 1;
                    *order_counter
                };
                let mut nested_blocks = Vec::new();
                let declarations = parse_block_body_with_nesting(
                    body,
                    &selector,
                    forced_mode,
                    &mut nested_blocks,
                    order_counter,
                );
                if !declarations.is_empty() {
                    blocks.push(CssBlock {
                        selector,
                        forced_mode: forced_mode.map(str::to_owned),
                        declarations,
                        order: my_order,
                    });
                }
                blocks.extend(nested_blocks);
            }
            sel_start = (body_end + 1).min(clean.len());
        }
    }
}

fn parse_css_blocks(css: &str) -> Vec<CssBlock> {
    let clean = strip_css_comments(css);
    let mut blocks = Vec::new();
    let mut order_counter = 0usize;
    parse_css_blocks_with_mode(&clean, None, &mut blocks, &mut order_counter);
    blocks
}

fn parse_config_options(raw: &str) -> Vec<ThemeConfigOption> {
    let mut items = Vec::new();
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_str: Option<char> = None;
    for ch in raw.chars() {
        if let Some(q) = in_str {
            cur.push(ch);
            if ch == q {
                in_str = None;
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            in_str = Some(ch);
            cur.push(ch);
        } else if ch == ',' {
            parts.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    if !cur.trim().is_empty() {
        parts.push(cur.trim().to_owned());
    }

    for part in parts {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some(q_idx) = p.find(['"', '\'']) {
            let val = p[..q_idx].trim().to_owned();
            let label = unquote(&p[q_idx..]);
            if !val.is_empty() {
                items.push(ThemeConfigOption {
                    value: val.clone(),
                    label: if label.is_empty() { val } else { label },
                });
            }
        } else {
            let mut ws = p.splitn(2, char::is_whitespace);
            let val = ws.next().unwrap_or("").trim().to_owned();
            let lbl = ws.next().unwrap_or(&val).trim().to_owned();
            if !val.is_empty() {
                items.push(ThemeConfigOption {
                    value: val.clone(),
                    label: if lbl.is_empty() { val } else { lbl },
                });
            }
        }
    }
    items
}

fn extract_config_schema(blocks: &[CssBlock]) -> Vec<ThemeConfigItem> {
    let mut out = Vec::new();
    for block in blocks {
        let sel = block.selector.trim();
        let Some(rest) = sel.strip_prefix("@config") else {
            continue;
        };
        let key = rest.trim().to_owned();
        if key.is_empty() {
            continue;
        }
        let mut label = key.clone();
        let mut description = String::new();
        let mut kind = "text".to_owned();
        let mut default_raw = String::new();
        let mut min = None;
        let mut max = None;
        let mut step = None;
        let mut options = Vec::new();

        for decl in &block.declarations {
            let k = &decl.prop;
            let v = &decl.value;
            match k.to_ascii_lowercase().as_str() {
                "label" => label = unquote(v),
                "description" | "subtitle" => description = unquote(v),
                "type" => kind = unquote(v).to_ascii_lowercase(),
                "default" => default_raw = unquote(v),
                "min" => min = v.trim().parse::<f64>().ok(),
                "max" => max = v.trim().parse::<f64>().ok(),
                "step" => step = v.trim().parse::<f64>().ok(),
                "options" => options = parse_config_options(v),
                _ => {}
            }
        }

        let default = match kind.as_str() {
            "bool" | "boolean" => {
                kind = "bool".to_owned();
                Value::Bool(matches!(
                    default_raw.to_ascii_lowercase().as_str(),
                    "true" | "1" | "yes" | "on"
                ))
            }
            "range" | "number" => {
                kind = "range".to_owned();
                let n = default_raw.parse::<f64>().unwrap_or(min.unwrap_or(0.0));
                json!(n)
            }
            "color" => Value::String(normalize_css_color(&default_raw).unwrap_or(default_raw)),
            "select" => {
                let d = if default_raw.is_empty() {
                    options.first().map(|o| o.value.clone()).unwrap_or_default()
                } else {
                    default_raw
                };
                Value::String(d)
            }
            _ => {
                kind = "text".to_owned();
                Value::String(default_raw)
            }
        };

        out.push(ThemeConfigItem {
            key,
            label,
            description,
            kind,
            default,
            min,
            max,
            step,
            options,
        });
    }
    out
}

fn hsl_to_rgb(h_deg: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let h = ((h_deg % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        ((r1 + m) * 255.0).clamp(0.0, 255.0).round() as u8,
        ((g1 + m) * 255.0).clamp(0.0, 255.0).round() as u8,
        ((b1 + m) * 255.0).clamp(0.0, 255.0).round() as u8,
    )
}

fn hwb_to_rgb(h_deg: f64, w: f64, b: f64) -> (u8, u8, u8) {
    let sum = w + b;
    let (w, b) = if sum > 1.0 {
        (w / sum, b / sum)
    } else {
        (w, b)
    };
    let (r0, g0, b0) = hsl_to_rgb(h_deg, 1.0, 0.5);
    let scale = 1.0 - w - b;
    let ch = |v: u8| (((v as f64 / 255.0) * scale + w) * 255.0).clamp(0.0, 255.0).round() as u8;
    (ch(r0), ch(g0), ch(b0))
}

fn oklab_to_rgb(l: f64, a: f64, b: f64) -> (u8, u8, u8) {
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.2914855480 * b;
    let l3 = l_ * l_ * l_;
    let m3 = m_ * m_ * m_;
    let s3 = s_ * s_ * s_;
    let rl = 4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3;
    let gl = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3;
    let bl = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3;
    let to_srgb = |c: f64| -> u8 {
        let clamped = c.clamp(0.0, 1.0);
        let s = if clamped <= 0.0031308 {
            12.92 * clamped
        } else {
            1.055 * clamped.powf(1.0 / 2.4) - 0.055
        };
        (s * 255.0).clamp(0.0, 255.0).round() as u8
    };
    (to_srgb(rl), to_srgb(gl), to_srgb(bl))
}

fn format_qt_color(r: u8, g: u8, b: u8, a: u8) -> String {
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{a:02x}{r:02x}{g:02x}{b:02x}")
    }
}

fn parse_qt_color_rgba(qt_hex: &str) -> Option<(u8, u8, u8, u8)> {
    let h = qt_hex.strip_prefix('#')?;
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        Some((r, g, b, 255))
    } else if h.len() == 8 {
        let a = u8::from_str_radix(&h[0..2], 16).ok()?;
        let r = u8::from_str_radix(&h[2..4], 16).ok()?;
        let g = u8::from_str_radix(&h[4..6], 16).ok()?;
        let b = u8::from_str_radix(&h[6..8], 16).ok()?;
        Some((r, g, b, a))
    } else {
        None
    }
}

fn parse_angle_deg(raw: &str) -> Option<f64> {
    let s = raw.trim().to_ascii_lowercase();
    if let Some(v) = s.strip_suffix("deg") {
        v.trim().parse::<f64>().ok()
    } else if let Some(v) = s.strip_suffix("turn") {
        v.trim().parse::<f64>().ok().map(|t| t * 360.0)
    } else if let Some(v) = s.strip_suffix("rad") {
        v.trim().parse::<f64>().ok().map(|r| r.to_degrees())
    } else if let Some(v) = s.strip_suffix("grad") {
        v.trim().parse::<f64>().ok().map(|g| g * 0.9)
    } else {
        s.parse::<f64>().ok()
    }
}

fn split_top_level_args(raw: &str, delim: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut in_str: Option<char> = None;
    for ch in raw.chars() {
        if let Some(q) = in_str {
            cur.push(ch);
            if ch == q {
                in_str = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                in_str = Some(ch);
                cur.push(ch);
            }
            '(' => {
                depth += 1;
                cur.push(ch);
            }
            ')' => {
                depth = (depth - 1).max(0);
                cur.push(ch);
            }
            c if c == delim && depth == 0 => {
                let t = cur.trim().to_owned();
                if !t.is_empty() {
                    parts.push(t);
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    let t = cur.trim().to_owned();
    if !t.is_empty() {
        parts.push(t);
    }
    parts
}

fn parse_color_mix(inner: &str) -> Option<String> {
    let args = split_top_level_args(inner, ',');
    if args.len() < 3 {
        return None;
    }
    let parse_side = |s: &str| -> Option<(String, Option<f64>)> {
        let tokens = split_top_level_args(s, ' ');
        if tokens.is_empty() {
            return None;
        }
        let mut color = None;
        let mut pct = None;
        for t in tokens {
            if let Some(p) = t.strip_suffix('%') {
                if let Ok(v) = p.trim().parse::<f64>() {
                    pct = Some((v / 100.0).clamp(0.0, 1.0));
                    continue;
                }
            }
            if color.is_none() {
                if let Some(c) = normalize_css_color(&t) {
                    color = Some(c);
                }
            }
        }
        Some((color?, pct))
    };
    let (c1_hex, p1) = parse_side(&args[1])?;
    let (c2_hex, p2) = parse_side(&args[2])?;
    let (r1, g1, b1, a1) = parse_qt_color_rgba(&c1_hex)?;
    let (r2, g2, b2, a2) = parse_qt_color_rgba(&c2_hex)?;
    let (w1, w2) = match (p1, p2) {
        (Some(a), Some(b)) => {
            let sum = (a + b).max(0.0001);
            (a / sum, b / sum)
        }
        (Some(a), None) => (a, 1.0 - a),
        (None, Some(b)) => (1.0 - b, b),
        (None, None) => (0.5, 0.5),
    };
    let mix = |u: u8, v: u8| ((u as f64) * w1 + (v as f64) * w2).clamp(0.0, 255.0).round() as u8;
    Some(format_qt_color(mix(r1, r2), mix(g1, g2), mix(b1, b2), mix(a1, a2)))
}

fn named_css_color(lower: &str) -> Option<&'static str> {
    Some(match lower {
        "transparent" => "#00000000",
        "aliceblue" => "#f0f8ff",
        "antiquewhite" => "#faebd7",
        "aqua" | "cyan" => "#00ffff",
        "aquamarine" => "#7fffd4",
        "azure" => "#f0ffff",
        "beige" => "#f5f5dc",
        "bisque" => "#ffe4c4",
        "black" => "#000000",
        "blanchedalmond" => "#ffebcd",
        "blue" => "#0000ff",
        "blueviolet" => "#8a2be2",
        "brown" => "#a52a2a",
        "burlywood" => "#deb887",
        "cadetblue" => "#5f9ea0",
        "chartreuse" => "#7fff00",
        "chocolate" => "#d2691e",
        "coral" => "#ff7f50",
        "cornflowerblue" => "#6495ed",
        "cornsilk" => "#fff8dc",
        "crimson" => "#dc143c",
        "darkblue" => "#00008b",
        "darkcyan" => "#008b8b",
        "darkgoldenrod" => "#b8860b",
        "darkgray" | "darkgrey" => "#a9a9a9",
        "darkgreen" => "#006400",
        "darkkhaki" => "#bdb76b",
        "darkmagenta" => "#8b008b",
        "darkolivegreen" => "#556b2f",
        "darkorange" => "#ff8c00",
        "darkorchid" => "#9932cc",
        "darkred" => "#8b0000",
        "darksalmon" => "#e9967a",
        "darkseagreen" => "#8fbc8f",
        "darkslateblue" => "#483d8b",
        "darkslategray" | "darkslategrey" => "#2f4f4f",
        "darkturquoise" => "#00ced1",
        "darkviolet" => "#9400d3",
        "deeppink" => "#ff1493",
        "deepskyblue" => "#00bfff",
        "dimgray" | "dimgrey" => "#696969",
        "dodgerblue" => "#1e90ff",
        "firebrick" => "#b22222",
        "floralwhite" => "#fffaf0",
        "forestgreen" => "#228b22",
        "fuchsia" | "magenta" => "#ff00ff",
        "gainsboro" => "#dcdcdc",
        "ghostwhite" => "#f8f8ff",
        "gold" => "#ffd700",
        "goldenrod" => "#daa520",
        "gray" | "grey" => "#808080",
        "green" => "#008000",
        "greenyellow" => "#adff2f",
        "honeydew" => "#f0fff0",
        "hotpink" => "#ff69b4",
        "indianred" => "#cd5c5c",
        "indigo" => "#4b0082",
        "ivory" => "#fffff0",
        "khaki" => "#f0e68c",
        "lavender" => "#e6e6fa",
        "lavenderblush" => "#fff0f5",
        "lawngreen" => "#7cfc00",
        "lemonchiffon" => "#fffacd",
        "lightblue" => "#add8e6",
        "lightcoral" => "#f08080",
        "lightcyan" => "#e0ffff",
        "lightgoldenrodyellow" => "#fafad2",
        "lightgray" | "lightgrey" => "#d3d3d3",
        "lightgreen" => "#90ee90",
        "lightpink" => "#ffb6c1",
        "lightsalmon" => "#ffa07a",
        "lightseagreen" => "#20b2aa",
        "lightskyblue" => "#87cefa",
        "lightslategray" | "lightslategrey" => "#778899",
        "lightsteelblue" => "#b0c4de",
        "lightyellow" => "#ffffe0",
        "lime" => "#00ff00",
        "limegreen" => "#32cd32",
        "linen" => "#faf0e6",
        "maroon" => "#800000",
        "mediumaquamarine" => "#66cdaa",
        "mediumblue" => "#0000cd",
        "mediumorchid" => "#ba55d3",
        "mediumpurple" => "#9370db",
        "mediumseagreen" => "#3cb371",
        "mediumslateblue" => "#7b68ee",
        "mediumspringgreen" => "#00fa9a",
        "mediumturquoise" => "#48d1cc",
        "mediumvioletred" => "#c71585",
        "midnightblue" => "#191970",
        "mintcream" => "#f5fffa",
        "mistyrose" => "#ffe4e1",
        "moccasin" => "#ffe4b5",
        "navajowhite" => "#ffdead",
        "navy" => "#000080",
        "oldlace" => "#fdf5e6",
        "olive" => "#808000",
        "olivedrab" => "#6b8e23",
        "orange" => "#ffa500",
        "orangered" => "#ff4500",
        "orchid" => "#da70d6",
        "palegoldenrod" => "#eee8aa",
        "palegreen" => "#98fb98",
        "paleturquoise" => "#afeeee",
        "palevioletred" => "#db7093",
        "papayawhip" => "#ffefd5",
        "peachpuff" => "#ffdab9",
        "peru" => "#cd853f",
        "pink" => "#ffc0cb",
        "plum" => "#dda0dd",
        "powderblue" => "#b0e0e6",
        "purple" => "#800080",
        "rebeccapurple" => "#663399",
        "red" => "#ff0000",
        "rosybrown" => "#bc8f8f",
        "royalblue" => "#4169e1",
        "saddlebrown" => "#8b4513",
        "salmon" => "#fa8072",
        "sandybrown" => "#f4a460",
        "seagreen" => "#2e8b57",
        "seashell" => "#fff5ee",
        "sienna" => "#a0522d",
        "silver" => "#c0c0c0",
        "skyblue" => "#87ceeb",
        "slateblue" => "#6a5acd",
        "slategray" | "slategrey" => "#708090",
        "snow" => "#fffafa",
        "springgreen" => "#00ff7f",
        "steelblue" => "#4682b4",
        "tan" => "#d2b48c",
        "teal" => "#008080",
        "thistle" => "#d8bfd8",
        "tomato" => "#ff6347",
        "turquoise" => "#40e0d0",
        "violet" => "#ee82ee",
        "wheat" => "#f5deb3",
        "white" => "#ffffff",
        "whitesmoke" => "#f5f5f5",
        "yellow" => "#ffff00",
        "yellowgreen" => "#9acd32",
        _ => return None,
    })
}

fn parse_alpha_component(raw: &str) -> Option<u8> {
    let a_f = if let Some(pct) = raw.strip_suffix('%') {
        (pct.trim().parse::<f64>().ok()? / 100.0).clamp(0.0, 1.0)
    } else {
        raw.parse::<f64>().ok()?.clamp(0.0, 1.0)
    };
    Some((a_f * 255.0).round() as u8)
}

fn normalize_css_color(raw: &str) -> Option<String> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let h = hex.trim();
        if h.len() == 3 && h.chars().all(|c| c.is_ascii_hexdigit()) {
            let mut chars = h.chars();
            let r = chars.next()?;
            let g = chars.next()?;
            let b = chars.next()?;
            return Some(format!("#{r}{r}{g}{g}{b}{b}").to_ascii_lowercase());
        }
        if h.len() == 4 && h.chars().all(|c| c.is_ascii_hexdigit()) {
            let mut chars = h.chars();
            let r = chars.next()?;
            let g = chars.next()?;
            let b = chars.next()?;
            let a = chars.next()?;
            return Some(format!("#{a}{a}{r}{r}{g}{g}{b}{b}").to_ascii_lowercase());
        }
        if h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(format!("#{}", h.to_ascii_lowercase()));
        }
        if h.len() == 8 && h.chars().all(|c| c.is_ascii_hexdigit()) {
            let rrggbb = &h[0..6];
            let aa = &h[6..8];
            return Some(format!("#{aa}{rrggbb}").to_ascii_lowercase());
        }
        return None;
    }

    let lower = s.to_ascii_lowercase();
    if let Some(inner) = lower
        .strip_prefix("color-mix(")
        .and_then(|v| v.strip_suffix(')'))
    {
        return parse_color_mix(inner);
    }

    if let Some(inner) = lower
        .strip_prefix("rgba(")
        .and_then(|v| v.strip_suffix(')'))
        .or_else(|| lower.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')))
    {
        let parts: Vec<&str> = inner
            .split(|c| c == ',' || c == '/' || c == ' ')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() == 3 || parts.len() == 4 {
            let parse_ch = |p: &str| -> Option<u8> {
                if let Some(pct) = p.strip_suffix('%') {
                    Some(((pct.trim().parse::<f64>().ok()? / 100.0) * 255.0).clamp(0.0, 255.0).round() as u8)
                } else {
                    Some(p.parse::<f64>().ok()?.clamp(0.0, 255.0).round() as u8)
                }
            };
            let r = parse_ch(parts[0])?;
            let g = parse_ch(parts[1])?;
            let b = parse_ch(parts[2])?;
            let a = if parts.len() == 4 {
                parse_alpha_component(parts[3])?
            } else {
                255
            };
            return Some(format_qt_color(r, g, b, a));
        }
    }

    if let Some(inner) = lower
        .strip_prefix("hsla(")
        .and_then(|v| v.strip_suffix(')'))
        .or_else(|| lower.strip_prefix("hsl(").and_then(|v| v.strip_suffix(')')))
    {
        let parts: Vec<&str> = inner
            .split(|c| c == ',' || c == '/' || c == ' ')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() == 3 || parts.len() == 4 {
            let h = parse_angle_deg(parts[0])?;
            let sat = (parts[1].strip_suffix('%').unwrap_or(parts[1]).trim().parse::<f64>().ok()? / 100.0).clamp(0.0, 1.0);
            let light = (parts[2].strip_suffix('%').unwrap_or(parts[2]).trim().parse::<f64>().ok()? / 100.0).clamp(0.0, 1.0);
            let (r, g, b) = hsl_to_rgb(h, sat, light);
            let a = if parts.len() == 4 {
                parse_alpha_component(parts[3])?
            } else {
                255
            };
            return Some(format_qt_color(r, g, b, a));
        }
    }

    if let Some(inner) = lower
        .strip_prefix("hwb(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner
            .split(|c| c == ',' || c == '/' || c == ' ')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() == 3 || parts.len() == 4 {
            let h = parse_angle_deg(parts[0])?;
            let w = (parts[1].strip_suffix('%').unwrap_or(parts[1]).trim().parse::<f64>().ok()? / 100.0).clamp(0.0, 1.0);
            let bk = (parts[2].strip_suffix('%').unwrap_or(parts[2]).trim().parse::<f64>().ok()? / 100.0).clamp(0.0, 1.0);
            let (r, g, b) = hwb_to_rgb(h, w, bk);
            let a = if parts.len() == 4 {
                parse_alpha_component(parts[3])?
            } else {
                255
            };
            return Some(format_qt_color(r, g, b, a));
        }
    }

    if let Some(inner) = lower
        .strip_prefix("oklch(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner
            .split(|c| c == ',' || c == '/' || c == ' ')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() == 3 || parts.len() == 4 {
            let l = if let Some(p) = parts[0].strip_suffix('%') {
                p.trim().parse::<f64>().ok()? / 100.0
            } else {
                parts[0].parse::<f64>().ok()?
            };
            let c = parts[1].parse::<f64>().ok()?;
            let h_rad = parse_angle_deg(parts[2])?.to_radians();
            let (r, g, b) = oklab_to_rgb(l, c * h_rad.cos(), c * h_rad.sin());
            let a = if parts.len() == 4 {
                parse_alpha_component(parts[3])?
            } else {
                255
            };
            return Some(format_qt_color(r, g, b, a));
        }
    }

    if let Some(inner) = lower
        .strip_prefix("oklab(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner
            .split(|c| c == ',' || c == '/' || c == ' ')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() == 3 || parts.len() == 4 {
            let l = if let Some(p) = parts[0].strip_suffix('%') {
                p.trim().parse::<f64>().ok()? / 100.0
            } else {
                parts[0].parse::<f64>().ok()?
            };
            let a_v = parts[1].parse::<f64>().ok()?;
            let b_v = parts[2].parse::<f64>().ok()?;
            let (r, g, b) = oklab_to_rgb(l, a_v, b_v);
            let a = if parts.len() == 4 {
                parse_alpha_component(parts[3])?
            } else {
                255
            };
            return Some(format_qt_color(r, g, b, a));
        }
    }

    named_css_color(&lower).map(str::to_owned)
}

fn resolve_var_expr(raw: &str, vars: &HashMap<String, String>) -> String {
    let mut current = raw.trim().to_owned();
    for _ in 0..10 {
        let Some(start) = current.find("var(") else {
            break;
        };
        let rest = &current[start + 4..];
        let mut depth = 1i32;
        let mut end_rel = None;
        for (idx, ch) in rest.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end_rel = Some(idx);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end_idx) = end_rel else {
            break;
        };
        let inner = &rest[..end_idx];
        let (var_name, fallback) = if let Some(comma) = inner.find(',') {
            (inner[..comma].trim(), Some(inner[comma + 1..].trim()))
        } else {
            (inner.trim(), None)
        };
        let replacement = vars
            .get(var_name)
            .map(String::as_str)
            .or(fallback)
            .unwrap_or("");
        let mut next = String::with_capacity(current.len());
        next.push_str(&current[..start]);
        next.push_str(replacement);
        next.push_str(&rest[end_idx + 1..]);
        current = next;
    }
    current.trim().to_owned()
}

fn eval_calc_expr(expr: &str) -> Option<f64> {
    let tokens: Vec<String> = {
        let mut list = Vec::new();
        let mut num = String::new();
        let mut unit = String::new();
        let flush_num = |num: &mut String, unit: &mut String, list: &mut Vec<String>| {
            if !num.is_empty() {
                if let Ok(mut n) = num.parse::<f64>() {
                    match unit.to_ascii_lowercase().as_str() {
                        "rem" | "em" => n *= 16.0,
                        "pt" => n *= 1.333333,
                        _ => {}
                    }
                    list.push(n.to_string());
                }
                num.clear();
                unit.clear();
            }
        };
        for ch in expr.chars() {
            if ch.is_ascii_digit() || ch == '.' {
                if !unit.is_empty() {
                    flush_num(&mut num, &mut unit, &mut list);
                }
                num.push(ch);
            } else if ch.is_ascii_alphabetic() || ch == '%' {
                if !num.is_empty() {
                    unit.push(ch);
                }
            } else {
                flush_num(&mut num, &mut unit, &mut list);
                if matches!(ch, '+' | '-' | '*' | '/' | '(' | ')') {
                    list.push(ch.to_string());
                }
            }
        }
        flush_num(&mut num, &mut unit, &mut list);
        list
    };
    let mut pos = 0usize;
    fn parse_add_sub(tokens: &[String], pos: &mut usize) -> Option<f64> {
        let mut left = parse_mul_div(tokens, pos)?;
        while *pos < tokens.len() {
            match tokens[*pos].as_str() {
                "+" => {
                    *pos += 1;
                    left += parse_mul_div(tokens, pos)?;
                }
                "-" => {
                    *pos += 1;
                    left -= parse_mul_div(tokens, pos)?;
                }
                _ => break,
            }
        }
        Some(left)
    }
    fn parse_mul_div(tokens: &[String], pos: &mut usize) -> Option<f64> {
        let mut left = parse_primary(tokens, pos)?;
        while *pos < tokens.len() {
            match tokens[*pos].as_str() {
                "*" => {
                    *pos += 1;
                    left *= parse_primary(tokens, pos)?;
                }
                "/" => {
                    *pos += 1;
                    let r = parse_primary(tokens, pos)?;
                    if r.abs() < f64::EPSILON {
                        return None;
                    }
                    left /= r;
                }
                _ => break,
            }
        }
        Some(left)
    }
    fn parse_primary(tokens: &[String], pos: &mut usize) -> Option<f64> {
        if *pos >= tokens.len() {
            return None;
        }
        if tokens[*pos] == "(" {
            *pos += 1;
            let v = parse_add_sub(tokens, pos)?;
            if *pos < tokens.len() && tokens[*pos] == ")" {
                *pos += 1;
            }
            return Some(v);
        }
        if tokens[*pos] == "-" {
            *pos += 1;
            return Some(-parse_primary(tokens, pos)?);
        }
        let v = tokens[*pos].parse::<f64>().ok()?;
        *pos += 1;
        Some(v)
    }
    let val = parse_add_sub(&tokens, &mut pos)?;
    if val.is_finite() { Some(val) } else { None }
}

fn parse_px_or_number(raw: &str) -> Option<f64> {
    let s = raw.trim();
    let lower = s.to_ascii_lowercase();
    if let Some(inner) = lower.strip_prefix("calc(").and_then(|v| v.strip_suffix(')')) {
        return eval_calc_expr(inner);
    }
    if let Some(inner) = lower.strip_prefix("min(").and_then(|v| v.strip_suffix(')')) {
        let args = split_top_level_args(inner, ',');
        return args
            .iter()
            .filter_map(|a| parse_px_or_number(a))
            .reduce(f64::min);
    }
    if let Some(inner) = lower.strip_prefix("max(").and_then(|v| v.strip_suffix(')')) {
        let args = split_top_level_args(inner, ',');
        return args
            .iter()
            .filter_map(|a| parse_px_or_number(a))
            .reduce(f64::max);
    }
    if let Some(inner) = lower
        .strip_prefix("clamp(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let args = split_top_level_args(inner, ',');
        if args.len() == 3 {
            let lo = parse_px_or_number(&args[0])?;
            let mid = parse_px_or_number(&args[1])?;
            let hi = parse_px_or_number(&args[2])?;
            return Some(mid.clamp(lo, hi));
        }
    }
    if let Some(v) = lower.strip_suffix("rem") {
        return v.trim().parse::<f64>().ok().map(|n| n * 16.0);
    }
    if let Some(v) = lower.strip_suffix("em") {
        return v.trim().parse::<f64>().ok().map(|n| n * 16.0);
    }
    if let Some(v) = lower.strip_suffix("pt") {
        return v.trim().parse::<f64>().ok().map(|n| n * 1.333333);
    }
    let stripped = lower
        .strip_suffix("px")
        .or_else(|| lower.strip_suffix('%'))
        .unwrap_or(&lower)
        .trim();
    stripped.parse::<f64>().ok()
}

fn parse_duration_ms(raw: &str) -> Option<i64> {
    let lower = raw.trim().to_ascii_lowercase();
    if let Some(ms) = lower.strip_suffix("ms") {
        ms.trim().parse::<f64>().ok().map(|n| n.max(0.0).round() as i64)
    } else if let Some(s) = lower.strip_suffix('s') {
        s.trim()
            .parse::<f64>()
            .ok()
            .map(|n| (n * 1000.0).max(0.0).round() as i64)
    } else {
        lower.parse::<f64>().ok().map(|n| n.max(0.0).round() as i64)
    }
}

fn parse_box_shorthand(raw: &str) -> Option<(f64, f64, f64, f64)> {
    let parts: Vec<f64> = split_top_level_args(raw, ' ')
        .iter()
        .filter_map(|t| parse_px_or_number(t))
        .collect();
    match parts.len() {
        1 => Some((parts[0], parts[0], parts[0], parts[0])),
        2 => Some((parts[0], parts[1], parts[0], parts[1])),
        3 => Some((parts[0], parts[1], parts[2], parts[1])),
        4 => Some((parts[0], parts[1], parts[2], parts[3])),
        _ => None,
    }
}

fn parse_linear_gradient(raw: &str) -> Option<Value> {
    let lower = raw.to_ascii_lowercase();
    let start_idx = lower.find("linear-gradient(")?;
    let rest = &raw[start_idx + "linear-gradient(".len()..];
    let mut depth = 1i32;
    let mut end_idx = None;
    for (i, ch) in rest.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end_idx = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let inner = &rest[..end_idx?];
    let args = split_top_level_args(inner, ',');
    if args.len() < 2 {
        return None;
    }

    let mut angle = 180.0f64;
    let mut stop_start = 0usize;
    let first_lower = args[0].trim().to_ascii_lowercase();
    if first_lower.starts_with("to ") {
        stop_start = 1;
        angle = match first_lower.as_str() {
            "to top" => 0.0,
            "to top right" | "to right top" => 45.0,
            "to right" => 90.0,
            "to bottom right" | "to right bottom" => 135.0,
            "to bottom" => 180.0,
            "to bottom left" | "to left bottom" => 225.0,
            "to left" => 270.0,
            "to top left" | "to left top" => 315.0,
            _ => 180.0,
        };
    } else if first_lower.ends_with("deg")
        || first_lower.ends_with("rad")
        || first_lower.ends_with("turn")
        || first_lower.ends_with("grad")
    {
        if let Some(a) = parse_angle_deg(&first_lower) {
            angle = ((a % 360.0) + 360.0) % 360.0;
            stop_start = 1;
        }
    }

    let stop_args = &args[stop_start..];
    if stop_args.len() < 2 {
        return None;
    }

    let mut parsed_stops: Vec<(String, Option<f64>)> = Vec::new();
    for s in stop_args {
        let toks = split_top_level_args(s, ' ');
        if toks.is_empty() {
            continue;
        }
        let mut color = None;
        let mut pos = None;
        for t in toks {
            if let Some(pct) = t.strip_suffix('%') {
                if let Ok(v) = pct.trim().parse::<f64>() {
                    pos = Some((v / 100.0).clamp(0.0, 1.0));
                    continue;
                }
            }
            if color.is_none() {
                if let Some(c) = normalize_css_color(&t) {
                    color = Some(c);
                }
            }
        }
        if let Some(c) = color {
            parsed_stops.push((c, pos));
        }
    }
    if parsed_stops.len() < 2 {
        return None;
    }
    let last_idx = (parsed_stops.len() - 1) as f64;
    let stops_json: Vec<Value> = parsed_stops
        .into_iter()
        .enumerate()
        .map(|(i, (color, pos))| {
            let p = pos.unwrap_or_else(|| (i as f64) / last_idx);
            json!({ "color": color, "pos": p })
        })
        .collect();

    Some(json!({
        "type": "linear",
        "angle": angle,
        "stops": stops_json,
    }))
}

fn parse_box_shadow(raw: &str, out: &mut Map<String, Value>) {
    let lower = raw.trim().to_ascii_lowercase();
    if matches!(lower.as_str(), "none" | "false" | "0") {
        out.insert("shadow".to_owned(), Value::Bool(false));
        return;
    }
    out.insert("shadow".to_owned(), Value::Bool(true));
    let tokens = split_top_level_args(raw, ' ');
    let mut nums = Vec::new();
    for tok in tokens {
        if tok.eq_ignore_ascii_case("inset") {
            continue;
        }
        if let Some(c) = normalize_css_color(&tok) {
            out.insert("shadowColor".to_owned(), Value::String(c));
        } else if let Some(n) = parse_px_or_number(&tok) {
            nums.push(n);
        }
    }
    if let Some(&x) = nums.first() {
        out.insert("shadowX".to_owned(), json!(x));
    }
    if let Some(&y) = nums.get(1) {
        out.insert("shadowY".to_owned(), json!(y));
    }
    if let Some(&blur) = nums.get(2) {
        out.insert("shadowBlur".to_owned(), json!(blur.max(0.0)));
    }
    if let Some(&spread) = nums.get(3) {
        out.insert("shadowSpread".to_owned(), json!(spread));
    }
}

fn parse_transform(raw: &str, out: &mut Map<String, Value>) {
    let lower = raw.to_ascii_lowercase();
    if lower.trim() == "none" {
        out.insert("scale".to_owned(), json!(1.0));
        out.insert("rotate".to_owned(), json!(0.0));
        out.insert("translateX".to_owned(), json!(0.0));
        out.insert("translateY".to_owned(), json!(0.0));
        return;
    }
    for tok in split_top_level_args(raw, ' ') {
        let t = tok.to_ascii_lowercase();
        if let Some(inner) = t.strip_prefix("scale(").and_then(|v| v.strip_suffix(')')) {
            let args = split_top_level_args(inner, ',');
            if let Some(s) = args.first().and_then(|a| parse_px_or_number(a)) {
                out.insert("scale".to_owned(), json!(s));
            }
        } else if let Some(inner) = t.strip_prefix("rotate(").and_then(|v| v.strip_suffix(')')) {
            if let Some(deg) = parse_angle_deg(inner) {
                out.insert("rotate".to_owned(), json!(deg));
            }
        } else if let Some(inner) = t
            .strip_prefix("translatex(")
            .and_then(|v| v.strip_suffix(')'))
        {
            if let Some(x) = parse_px_or_number(inner) {
                out.insert("translateX".to_owned(), json!(x));
            }
        } else if let Some(inner) = t
            .strip_prefix("translatey(")
            .and_then(|v| v.strip_suffix(')'))
        {
            if let Some(y) = parse_px_or_number(inner) {
                out.insert("translateY".to_owned(), json!(y));
            }
        } else if let Some(inner) = t
            .strip_prefix("translate(")
            .and_then(|v| v.strip_suffix(')'))
        {
            let args = split_top_level_args(inner, ',');
            if let Some(x) = args.first().and_then(|a| parse_px_or_number(a)) {
                out.insert("translateX".to_owned(), json!(x));
            }
            if let Some(y) = args.get(1).and_then(|a| parse_px_or_number(a)) {
                out.insert("translateY".to_owned(), json!(y));
            }
        }
    }
}

fn parse_font_weight(raw: &str) -> Option<i64> {
    let lower = raw.trim().to_ascii_lowercase();
    match lower.as_str() {
        "thin" => Some(100),
        "extralight" | "ultralight" => Some(200),
        "light" => Some(300),
        "normal" | "regular" => Some(400),
        "medium" => Some(500),
        "semibold" | "demibold" => Some(600),
        "bold" => Some(700),
        "extrabold" | "ultrabold" => Some(800),
        "black" | "heavy" => Some(900),
        _ => lower.parse::<i64>().ok().map(|w| w.clamp(100, 900)),
    }
}

fn split_selectors(raw: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut bracket_depth = 0i32;
    let mut in_str: Option<char> = None;
    for ch in raw.chars() {
        if let Some(q) = in_str {
            cur.push(ch);
            if ch == q {
                in_str = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                in_str = Some(ch);
                cur.push(ch);
            }
            '[' => {
                bracket_depth += 1;
                cur.push(ch);
            }
            ']' => {
                bracket_depth = (bracket_depth - 1).max(0);
                cur.push(ch);
            }
            ',' if bracket_depth == 0 => {
                let t = cur.trim().to_owned();
                if !t.is_empty() {
                    parts.push(t);
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    let t = cur.trim().to_owned();
    if !t.is_empty() {
        parts.push(t);
    }
    parts
}

#[derive(Debug, Clone)]
struct ParsedSelector {
    base: String,
    pseudo: Option<String>,
    mode: Option<String>,
    configs: Vec<ConfigMatcher>,
    specificity: usize,
}

fn parse_selector_parts(selector: &str, forced_mode: Option<&str>) -> ParsedSelector {
    let trimmed = selector.trim();
    let mut head = String::new();
    let mut mode: Option<String> = forced_mode.map(str::to_owned);
    let mut configs = Vec::new();
    let mut specificity = 0usize;

    let mut i = 0;
    let bytes = trimmed.as_bytes();
    while i < bytes.len() && bytes[i] != b'[' {
        head.push(bytes[i] as char);
        i += 1;
    }
    let mut trailing_pseudo = String::new();
    while i < bytes.len() {
        if bytes[i] == b'[' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end] != b']' {
                end += 1;
            }
            let attr = trimmed[start..end].trim();
            if let Some((k, v)) = attr.split_once("!=") {
                let key = k.trim().to_ascii_lowercase();
                let val = unquote(v);
                if key == "config" {
                    if let Some((ck, cv)) = val.split_once(':') {
                        configs.push(ConfigMatcher::Neq(
                            ck.trim().to_owned(),
                            cv.trim().to_ascii_lowercase(),
                        ));
                        specificity += 10;
                    }
                }
            } else if let Some((k, v)) = attr.split_once('=') {
                let key = k.trim().to_ascii_lowercase();
                let val = unquote(v);
                if key == "mode" {
                    mode = Some(val.to_ascii_lowercase());
                    specificity += 10;
                } else if key == "config" {
                    if let Some((ck, cv)) = val.split_once(':') {
                        configs.push(ConfigMatcher::Eq(
                            ck.trim().to_owned(),
                            cv.trim().to_ascii_lowercase(),
                        ));
                        specificity += 10;
                    }
                }
            }
            i = (end + 1).min(bytes.len());
        } else {
            trailing_pseudo.push(bytes[i] as char);
            i += 1;
        }
    }

    let head_trim = head.trim();
    let (base, mut pseudo) = if head_trim.starts_with(":root") {
        (":root".to_owned(), None)
    } else if let Some((b, p)) = head_trim.split_once(':') {
        (b.trim().to_owned(), Some(p.trim().to_ascii_lowercase()))
    } else {
        (head_trim.to_owned(), None)
    };
    let tp = trailing_pseudo.trim();
    if pseudo.is_none() && tp.starts_with(':') {
        pseudo = Some(tp.trim_start_matches(':').trim().to_ascii_lowercase());
    }
    if base != "*" && !base.is_empty() {
        specificity += 1;
    }
    if pseudo.is_some() {
        specificity += 10;
    }
    if forced_mode.is_some() {
        specificity += 5;
    }

    ParsedSelector {
        base,
        pseudo,
        mode,
        configs,
        specificity,
    }
}

fn configs_match(required: &[ConfigMatcher], active_cfg: &HashMap<String, String>) -> bool {
    for matcher in required {
        match matcher {
            ConfigMatcher::Eq(k, expected) => {
                let actual = active_cfg
                    .get(k)
                    .map(|v| v.to_ascii_lowercase())
                    .unwrap_or_default();
                if actual != *expected {
                    return false;
                }
            }
            ConfigMatcher::Neq(k, forbidden) => {
                let actual = active_cfg
                    .get(k)
                    .map(|v| v.to_ascii_lowercase())
                    .unwrap_or_default();
                if actual == *forbidden {
                    return false;
                }
            }
        }
    }
    true
}

fn css_token_to_qml_key(css_var: &str) -> Option<&'static str> {
    match css_var {
        "--page-bg" => Some("pageBg"),
        "--shelf-bg" => Some("shelfBg"),
        "--sidebar-surface" | "--sidebar-bg" => Some("sidebarSurface"),
        "--nav-sidebar-selected" => Some("navSidebarSelectedState"),
        "--navigation-border" | "--border-color" => Some("navigationBorderColor"),
        "--mobile-nav-bg" => Some("mobileNavigationBg"),
        "--player-background" | "--player-bg" => Some("playerBackground"),
        "--glass-background" | "--glass-bg" => Some("glassMaterialBackground"),
        "--glass-stroke" => Some("glassMaterialInnerStroke"),
        "--glass-shadow" => Some("glassMaterialShadowColor"),
        "--text-primary" | "--system-primary" => Some("systemPrimary"),
        "--text-secondary" | "--system-secondary" => Some("systemSecondary"),
        "--text-tertiary" | "--system-tertiary" => Some("systemTertiary"),
        "--system-quaternary" => Some("systemQuaternary"),
        "--system-quinary" => Some("systemQuinary"),
        "--accent" | "--accent-color" => Some("accentColor"),
        "--favorite-color" => Some("favoriteColor"),
        "--destructive-color" => Some("destructiveColor"),
        "--tracklist-hover" => Some("tracklistHoverColor"),
        "--missing-artwork-bg" => Some("playerMissingArtworkBg"),
        "--missing-artwork-icon" => Some("playerMissingArtworkIcon"),
        "--modal-scrim" => Some("modalScrimColor"),
        "--glass-tint-opacity" => Some("glassTintOpacity"),
        "--glass-blur-strength" => Some("glassBlurStrength"),
        "--glass-saturation" => Some("glassSaturation"),
        "--radius-sm" => Some("radiusSm"),
        "--radius-md" => Some("radiusMd"),
        "--radius-lg" => Some("radiusLg"),
        "--artwork-radius" => Some("artworkRadius"),
        "--nav-item-height" => Some("navItemHeight"),
        "--player-bar-height" => Some("playerBarHeight"),
        "--player-bar-max-width" => Some("chromePlayerMaxWidth"),
        "--font-family" => Some("fontFamily"),
        "--font-scale" => Some("fontScale"),
        _ => None,
    }
}

fn canonical_component_name(raw_base: &str) -> Option<&'static str> {
    match raw_base.to_ascii_lowercase().as_str() {
        "playerbar" | "player-bar" => Some("PlayerBar"),
        "navigationsidebar" | "sidebar" => Some("NavigationSidebar"),
        "navigationsidebaritem" | "sidebar-item" | "nav-item" | "navrow" => {
            Some("NavigationSidebarItem")
        }
        "sidepanel" | "side-panel" => Some("SidePanel"),
        "upnextdrawer" | "up-next" | "queue" => Some("UpNextDrawer"),
        "lyricsdrawer" | "lyrics-drawer" => Some("LyricsDrawer"),
        "modal" | "settings" | "settingsmodal" => Some("Modal"),
        "card" | "artwork" => Some("Card"),
        "trackrow" | "track-row" => Some("TrackRow"),
        "button" => Some("Button"),
        "slider" => Some("Slider"),
        "input" => Some("Input"),
        "scrollbar" | "scroll-bar" => Some("ScrollBar"),
        "typography" => Some("Typography"),
        "window" | "page" => Some("Window"),
        "*" => Some("*"),
        _ => None,
    }
}

fn resolve_url_value(raw: &str, theme_dir: Option<&Path>) -> String {
    let trimmed = raw.trim();
    let inner = trimmed
        .strip_prefix("url(")
        .and_then(|v| v.strip_suffix(')'))
        .map(unquote)
        .unwrap_or_else(|| unquote(trimmed));
    if inner.is_empty()
        || inner.starts_with("http://")
        || inner.starts_with("https://")
        || inner.starts_with("file://")
        || inner.starts_with("qrc:/")
    {
        return inner;
    }
    if let Some(dir) = theme_dir {
        let candidate = dir.join(&inner);
        if candidate.exists() {
            return path_to_file_url(&candidate);
        }
    }
    inner
}

fn merge_config_values(
    schema: &[ThemeConfigItem],
    overrides: &Map<String, Value>,
) -> HashMap<String, String> {
    let mut cfg = HashMap::new();
    for item in schema {
        let chosen = overrides.get(&item.key).unwrap_or(&item.default);
        let as_str = match chosen {
            Value::String(s) => s.clone(),
            Value::Bool(b) => if *b { "true" } else { "false" }.to_owned(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        if !as_str.is_empty() {
            cfg.insert(item.key.clone(), as_str);
        }
    }
    for (k, v) in overrides {
        if !cfg.contains_key(k) {
            let as_str = match v {
                Value::String(s) => s.clone(),
                Value::Bool(b) => if *b { "true" } else { "false" }.to_owned(),
                Value::Number(n) => n.to_string(),
                _ => String::new(),
            };
            if !as_str.is_empty() {
                cfg.insert(k.clone(), as_str);
            }
        }
    }
    cfg
}

fn collect_mode_tokens(
    blocks: &[CssBlock],
    mode_filter: Option<&str>,
    active_cfg: &HashMap<String, String>,
    seed_vars: &HashMap<String, String>,
) -> (HashMap<String, String>, Map<String, Value>) {
    let mut vars = seed_vars.clone();
    let mut matched: Vec<(usize, usize, &CssBlock)> = Vec::new();
    for block in blocks {
        for sub_sel in split_selectors(&block.selector) {
            let ps = parse_selector_parts(&sub_sel, block.forced_mode.as_deref());
            if ps.base != ":root" {
                continue;
            }
            let mode_ok = match (mode_filter, ps.mode.as_deref()) {
                (None, None) => true,
                (Some(want), Some(have)) => want == have,
                _ => false,
            };
            if !mode_ok || !configs_match(&ps.configs, active_cfg) {
                continue;
            }
            matched.push((ps.specificity, block.order, block));
        }
    }
    matched.sort_by_key(|(spec, ord, _)| (*spec, *ord));

    for (_, _, block) in &matched {
        for decl in &block.declarations {
            if !decl.important && decl.prop.starts_with("--") {
                let resolved = resolve_var_expr(&decl.value, &vars);
                vars.insert(decl.prop.clone(), resolved);
            }
        }
    }
    for (_, _, block) in &matched {
        for decl in &block.declarations {
            if decl.important && decl.prop.starts_with("--") {
                let resolved = resolve_var_expr(&decl.value, &vars);
                vars.insert(decl.prop.clone(), resolved);
            }
        }
    }

    let mut qml_tokens = Map::new();
    for (css_k, raw_v) in &vars {
        let Some(qml_k) = css_token_to_qml_key(css_k) else {
            continue;
        };
        let resolved = resolve_var_expr(raw_v, &vars);
        if matches!(
            qml_k,
            "glassTintOpacity"
                | "glassBlurStrength"
                | "glassSaturation"
                | "radiusSm"
                | "radiusMd"
                | "radiusLg"
                | "artworkRadius"
                | "navItemHeight"
                | "playerBarHeight"
                | "chromePlayerMaxWidth"
                | "fontScale"
        ) {
            if let Some(n) = parse_px_or_number(&resolved) {
                qml_tokens.insert(qml_k.to_owned(), json!(n));
            }
        } else if qml_k == "fontFamily" {
            qml_tokens.insert(qml_k.to_owned(), Value::String(unquote(&resolved)));
        } else if let Some(color) = normalize_css_color(&resolved) {
            qml_tokens.insert(qml_k.to_owned(), Value::String(color));
        }
    }
    (vars, qml_tokens)
}

fn parse_filter_list(raw: &str, prefix: &str, out: &mut Map<String, Value>) {
    let lower = raw.to_ascii_lowercase();
    if lower.trim() == "none" {
        out.insert(format!("{prefix}Blur"), json!(0.0));
        out.insert(format!("{prefix}Saturation"), json!(1.0));
        out.insert(format!("{prefix}Brightness"), json!(1.0));
        out.insert(format!("{prefix}Contrast"), json!(1.0));
        return;
    }
    if let Some(idx) = lower.find("blur(") {
        if let Some(end) = lower[idx + 5..].find(')') {
            let arg = lower[idx + 5..idx + 5 + end].trim();
            if let Some(val) = parse_px_or_number(arg) {
                let norm = if arg.ends_with("px") {
                    (val / 24.0).clamp(0.0, 1.0)
                } else {
                    val.clamp(0.0, 1.0)
                };
                out.insert(format!("{prefix}Blur"), json!(norm));
            }
        }
    }
    for (fn_name, key_suffix) in [
        ("saturate(", "Saturation"),
        ("brightness(", "Brightness"),
        ("contrast(", "Contrast"),
        ("grayscale(", "Grayscale"),
        ("opacity(", "Opacity"),
    ] {
        if let Some(idx) = lower.find(fn_name) {
            let start = idx + fn_name.len();
            if let Some(end) = lower[start..].find(')') {
                let arg = lower[start..start + end].trim();
                if let Some(val) = parse_px_or_number(arg) {
                    let norm = if arg.ends_with('%') {
                        (val / 100.0).clamp(0.0, 3.0)
                    } else {
                        val.clamp(0.0, 3.0)
                    };
                    out.insert(format!("{prefix}{key_suffix}"), json!(norm));
                }
            }
        }
    }
}

fn apply_component_declaration(
    comp_map: &mut Map<String, Value>,
    prop: &str,
    v: &str,
    theme_dir: Option<&Path>,
) {
    match prop {
        "background" => {
            if let Some(grad) = parse_linear_gradient(v) {
                comp_map.insert("backgroundGradient".to_owned(), grad);
            } else if v.to_ascii_lowercase().contains("url(") {
                comp_map.insert(
                    "backgroundImage".to_owned(),
                    Value::String(resolve_url_value(v, theme_dir)),
                );
            } else if let Some(c) = normalize_css_color(v) {
                comp_map.insert("background".to_owned(), Value::String(c));
                comp_map.remove("backgroundGradient");
            }
        }
        "background-color" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("background".to_owned(), Value::String(c));
            }
        }
        "background-image" => {
            if v.trim().eq_ignore_ascii_case("none") {
                comp_map.remove("backgroundGradient");
                comp_map.insert("backgroundImage".to_owned(), Value::String(String::new()));
            } else if let Some(grad) = parse_linear_gradient(v) {
                comp_map.insert("backgroundGradient".to_owned(), grad);
            } else {
                let resolved_url = resolve_url_value(v, theme_dir);
                comp_map.insert("backgroundImage".to_owned(), Value::String(resolved_url));
            }
        }
        "background-opacity" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("backgroundOpacity".to_owned(), json!(n.clamp(0.0, 1.0)));
            }
        }
        "sidebar-background" | "rail-background" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("sidebarBackground".to_owned(), Value::String(c));
            }
        }
        "group-background" | "card-background" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("groupBackground".to_owned(), Value::String(c));
            }
        }
        "selected-background" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("selectedBackground".to_owned(), Value::String(c));
            }
        }
        "hover-background" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("hoverBackground".to_owned(), Value::String(c));
            }
        }
        "scrim-color" | "scrim" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("scrimColor".to_owned(), Value::String(c));
            }
        }
        "color" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("color".to_owned(), Value::String(c));
            }
        }
        "secondary-color" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("secondaryColor".to_owned(), Value::String(c));
            }
        }
        "hover-color" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("hoverColor".to_owned(), Value::String(c));
            }
        }
        "accent-color" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("accentColor".to_owned(), Value::String(c));
            }
        }
        "border-color" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("borderColor".to_owned(), Value::String(c));
            }
        }
        "border" | "border-top" | "border-right" | "border-bottom" | "border-left" => {
            let trimmed = v.trim();
            if trimmed.eq_ignore_ascii_case("none") || trimmed == "0" {
                comp_map.insert("borderWidth".to_owned(), json!(0));
            } else {
                for tok in split_top_level_args(trimmed, ' ') {
                    if let Some(c) = normalize_css_color(&tok) {
                        comp_map.insert("borderColor".to_owned(), Value::String(c));
                    } else if let Some(w) = parse_px_or_number(&tok) {
                        comp_map.insert("borderWidth".to_owned(), json!(w.round().max(0.0) as i64));
                    }
                }
            }
        }
        "border-width" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("borderWidth".to_owned(), json!(n.round().max(0.0) as i64));
            }
        }
        "outline" => {
            let trimmed = v.trim();
            if trimmed.eq_ignore_ascii_case("none") || trimmed == "0" {
                comp_map.insert("outlineWidth".to_owned(), json!(0));
            } else {
                for tok in split_top_level_args(trimmed, ' ') {
                    if let Some(c) = normalize_css_color(&tok) {
                        comp_map.insert("outlineColor".to_owned(), Value::String(c));
                    } else if let Some(w) = parse_px_or_number(&tok) {
                        comp_map.insert("outlineWidth".to_owned(), json!(w.round().max(0.0) as i64));
                    }
                }
            }
        }
        "outline-width" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("outlineWidth".to_owned(), json!(n.round().max(0.0) as i64));
            }
        }
        "outline-color" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("outlineColor".to_owned(), Value::String(c));
            }
        }
        "outline-offset" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("outlineOffset".to_owned(), json!(n.round() as i64));
            }
        }
        "radius" | "border-radius" => {
            if let Some((tl, tr, br, bl)) = parse_box_shorthand(v) {
                comp_map.insert("borderRadius".to_owned(), json!(tl.round().max(0.0) as i64));
                comp_map.insert("borderTopLeftRadius".to_owned(), json!(tl.round().max(0.0) as i64));
                comp_map.insert("borderTopRightRadius".to_owned(), json!(tr.round().max(0.0) as i64));
                comp_map.insert("borderBottomRightRadius".to_owned(), json!(br.round().max(0.0) as i64));
                comp_map.insert("borderBottomLeftRadius".to_owned(), json!(bl.round().max(0.0) as i64));
            }
        }
        "border-top-left-radius" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("borderTopLeftRadius".to_owned(), json!(n.round().max(0.0) as i64));
            }
        }
        "border-top-right-radius" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("borderTopRightRadius".to_owned(), json!(n.round().max(0.0) as i64));
            }
        }
        "border-bottom-right-radius" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("borderBottomRightRadius".to_owned(), json!(n.round().max(0.0) as i64));
            }
        }
        "border-bottom-left-radius" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("borderBottomLeftRadius".to_owned(), json!(n.round().max(0.0) as i64));
            }
        }
        "dock" | "position" => {
            comp_map.insert("dock".to_owned(), Value::String(unquote(v)));
        }
        "width" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("width".to_owned(), json!(n.round() as i64));
            }
        }
        "min-width" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("minWidth".to_owned(), json!(n.round() as i64));
            }
        }
        "max-width" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("maxWidth".to_owned(), json!(n.round() as i64));
            }
        }
        "height" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("height".to_owned(), json!(n.round() as i64));
            }
        }
        "min-height" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("minHeight".to_owned(), json!(n.round() as i64));
            }
        }
        "max-height" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("maxHeight".to_owned(), json!(n.round() as i64));
            }
        }
        "margin" => {
            if let Some((t, r, b, l)) = parse_box_shorthand(v) {
                comp_map.insert("margin".to_owned(), json!(t.round() as i64));
                comp_map.insert("marginTop".to_owned(), json!(t.round() as i64));
                comp_map.insert("marginRight".to_owned(), json!(r.round() as i64));
                comp_map.insert("marginBottom".to_owned(), json!(b.round() as i64));
                comp_map.insert("marginLeft".to_owned(), json!(l.round() as i64));
            }
        }
        "margin-top" | "margin-block-start" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("marginTop".to_owned(), json!(n.round() as i64));
            }
        }
        "margin-right" | "margin-inline-end" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("marginRight".to_owned(), json!(n.round() as i64));
            }
        }
        "margin-bottom" | "margin-block-end" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("marginBottom".to_owned(), json!(n.round() as i64));
            }
        }
        "margin-left" | "margin-inline-start" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("marginLeft".to_owned(), json!(n.round() as i64));
            }
        }
        "margin-inline" => {
            if let Some((s, e, _, _)) = parse_box_shorthand(v) {
                comp_map.insert("marginLeft".to_owned(), json!(s.round() as i64));
                comp_map.insert("marginRight".to_owned(), json!(e.round() as i64));
            }
        }
        "margin-block" => {
            if let Some((s, e, _, _)) = parse_box_shorthand(v) {
                comp_map.insert("marginTop".to_owned(), json!(s.round() as i64));
                comp_map.insert("marginBottom".to_owned(), json!(e.round() as i64));
            }
        }
        "padding" | "gutter" => {
            if let Some((t, r, b, l)) = parse_box_shorthand(v) {
                comp_map.insert("padding".to_owned(), json!(t.round() as i64));
                comp_map.insert("paddingTop".to_owned(), json!(t.round() as i64));
                comp_map.insert("paddingRight".to_owned(), json!(r.round() as i64));
                comp_map.insert("paddingBottom".to_owned(), json!(b.round() as i64));
                comp_map.insert("paddingLeft".to_owned(), json!(l.round() as i64));
            }
        }
        "padding-top" | "padding-block-start" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("paddingTop".to_owned(), json!(n.round() as i64));
            }
        }
        "padding-right" | "padding-inline-end" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("paddingRight".to_owned(), json!(n.round() as i64));
            }
        }
        "padding-bottom" | "padding-block-end" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("paddingBottom".to_owned(), json!(n.round() as i64));
            }
        }
        "padding-left" | "padding-inline-start" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("paddingLeft".to_owned(), json!(n.round() as i64));
            }
        }
        "padding-inline" => {
            if let Some((s, e, _, _)) = parse_box_shorthand(v) {
                comp_map.insert("paddingLeft".to_owned(), json!(s.round() as i64));
                comp_map.insert("paddingRight".to_owned(), json!(e.round() as i64));
            }
        }
        "padding-block" => {
            if let Some((s, e, _, _)) = parse_box_shorthand(v) {
                comp_map.insert("paddingTop".to_owned(), json!(s.round() as i64));
                comp_map.insert("paddingBottom".to_owned(), json!(e.round() as i64));
            }
        }
        "gap" | "row-gap" | "column-gap" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("gap".to_owned(), json!(n.round().max(0.0) as i64));
            }
        }
        "item-height" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("itemHeight".to_owned(), json!(n.round() as i64));
            }
        }
        "opacity" => {
            if let Some(n) = parse_px_or_number(v) {
                let norm = if v.trim().ends_with('%') {
                    (n / 100.0).clamp(0.0, 1.0)
                } else {
                    n.clamp(0.0, 1.0)
                };
                comp_map.insert("opacity".to_owned(), json!(norm));
            }
        }
        "z-index" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("zIndex".to_owned(), json!(n.round() as i64));
            }
        }
        "overflow" | "overflow-x" | "overflow-y" => {
            let clip = matches!(v.trim().to_ascii_lowercase().as_str(), "hidden" | "clip");
            comp_map.insert("clip".to_owned(), Value::Bool(clip));
        }
        "floating" => {
            let b = matches!(v.to_ascii_lowercase().as_str(), "true" | "1" | "yes");
            comp_map.insert("floating".to_owned(), Value::Bool(b));
        }
        "display" => {
            let vis = !v.trim().eq_ignore_ascii_case("none");
            comp_map.insert("visible".to_owned(), Value::Bool(vis));
        }
        "visibility" => {
            let vis = !matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "hidden" | "collapse" | "none"
            );
            comp_map.insert("visible".to_owned(), Value::Bool(vis));
        }
        "visible" => {
            let vis = !matches!(v.to_ascii_lowercase().as_str(), "false" | "0" | "no" | "none");
            comp_map.insert("visible".to_owned(), Value::Bool(vis));
        }
        "box-shadow" | "shadow" => {
            parse_box_shadow(v, comp_map);
        }
        "shadow-color" => {
            if let Some(c) = normalize_css_color(v) {
                comp_map.insert("shadowColor".to_owned(), Value::String(c));
            }
        }
        "backdrop-filter" => {
            parse_filter_list(v, "backdrop", comp_map);
        }
        "filter" => {
            parse_filter_list(v, "filter", comp_map);
        }
        "backdrop-blur" => {
            if let Some(n) = parse_px_or_number(v) {
                let norm = if v.trim().ends_with("px") {
                    (n / 24.0).clamp(0.0, 1.0)
                } else {
                    n.clamp(0.0, 1.0)
                };
                comp_map.insert("backdropBlur".to_owned(), json!(norm));
            }
        }
        "backdrop-saturation" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("backdropSaturation".to_owned(), json!(n.clamp(0.0, 3.0)));
            }
        }
        "transform" => {
            parse_transform(v, comp_map);
        }
        "scale" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("scale".to_owned(), json!(n));
            }
        }
        "rotate" => {
            if let Some(deg) = parse_angle_deg(v) {
                comp_map.insert("rotate".to_owned(), json!(deg));
            }
        }
        "translate" => {
            let toks = split_top_level_args(v, ' ');
            if let Some(x) = toks.first().and_then(|t| parse_px_or_number(t)) {
                comp_map.insert("translateX".to_owned(), json!(x));
            }
            if let Some(y) = toks.get(1).and_then(|t| parse_px_or_number(t)) {
                comp_map.insert("translateY".to_owned(), json!(y));
            }
        }
        "font-family" => {
            comp_map.insert("fontFamily".to_owned(), Value::String(unquote(v)));
        }
        "font-scale" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("fontScale".to_owned(), json!(n));
            }
        }
        "font-size" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("fontSize".to_owned(), json!(n.round().max(8.0) as i64));
            }
        }
        "font-weight" => {
            if let Some(w) = parse_font_weight(v) {
                comp_map.insert("fontWeight".to_owned(), json!(w));
            }
        }
        "font-style" => {
            let italic = matches!(v.trim().to_ascii_lowercase().as_str(), "italic" | "oblique");
            comp_map.insert("fontItalic".to_owned(), Value::Bool(italic));
        }
        "letter-spacing" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("letterSpacing".to_owned(), json!(n));
            }
        }
        "word-spacing" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("wordSpacing".to_owned(), json!(n));
            }
        }
        "line-height" => {
            if let Some(n) = parse_px_or_number(v) {
                comp_map.insert("lineHeight".to_owned(), json!(n));
            }
        }
        "text-transform" => {
            comp_map.insert(
                "textTransform".to_owned(),
                Value::String(v.trim().to_ascii_lowercase()),
            );
        }
        "text-decoration" | "text-decoration-line" => {
            comp_map.insert(
                "textDecoration".to_owned(),
                Value::String(v.trim().to_ascii_lowercase()),
            );
        }
        "text-align" => {
            comp_map.insert(
                "textAlign".to_owned(),
                Value::String(v.trim().to_ascii_lowercase()),
            );
        }
        "transition" => {
            for tok in split_top_level_args(v, ' ') {
                if tok.ends_with("ms") || tok.ends_with('s') {
                    if let Some(ms) = parse_duration_ms(&tok) {
                        comp_map.insert("transitionDuration".to_owned(), json!(ms));
                        break;
                    }
                }
            }
        }
        "transition-duration" | "animation-duration" => {
            if let Some(ms) = parse_duration_ms(v) {
                comp_map.insert("transitionDuration".to_owned(), json!(ms));
            }
        }
        "cursor" => {
            comp_map.insert(
                "cursor".to_owned(),
                Value::String(v.trim().to_ascii_lowercase()),
            );
        }
        _ => {}
    }
}

fn collect_component_styles(
    blocks: &[CssBlock],
    mode_name: &str,
    active_cfg: &HashMap<String, String>,
    vars: &HashMap<String, String>,
    theme_dir: Option<&Path>,
) -> Map<String, Value> {
    let mut matched: Vec<(usize, usize, String, &CssBlock)> = Vec::new();
    for block in blocks {
        for sub_sel in split_selectors(&block.selector) {
            let ps = parse_selector_parts(&sub_sel, block.forced_mode.as_deref());
            if let Some(m) = ps.mode.as_deref() {
                if m != mode_name {
                    continue;
                }
            }
            if !configs_match(&ps.configs, active_cfg) {
                continue;
            }
            let Some(comp_name) = canonical_component_name(&ps.base) else {
                continue;
            };
            let target_key = match ps.pseudo.as_deref() {
                Some(p) if !p.is_empty() => format!("{comp_name}:{p}"),
                _ => comp_name.to_owned(),
            };
            matched.push((ps.specificity, block.order, target_key, block));
        }
    }
    matched.sort_by_key(|(spec, ord, _, _)| (*spec, *ord));

    let mut comps: HashMap<String, Map<String, Value>> = HashMap::new();
    for (_, _, target_key, block) in &matched {
        let entry = comps.entry(target_key.clone()).or_default();
        for decl in &block.declarations {
            if !decl.important {
                let prop = decl.prop.to_ascii_lowercase();
                let v = resolve_var_expr(&decl.value, vars);
                apply_component_declaration(entry, &prop, &v, theme_dir);
            }
        }
    }
    for (_, _, target_key, block) in &matched {
        let entry = comps.entry(target_key.clone()).or_default();
        for decl in &block.declarations {
            if decl.important {
                let prop = decl.prop.to_ascii_lowercase();
                let v = resolve_var_expr(&decl.value, vars);
                apply_component_declaration(entry, &prop, &v, theme_dir);
            }
        }
    }

    let mut out = Map::new();
    for (k, v) in comps {
        out.insert(k, Value::Object(v));
    }
    out
}

fn build_layout_from_styles(styles_for_layout: &Map<String, Value>) -> Map<String, Value> {
    let mut layout = Map::new();
    if let Some(pb) = styles_for_layout.get("PlayerBar").and_then(|v| v.as_object()) {
        if let Some(v) = pb.get("dock") {
            layout.insert("playerBarDock".to_owned(), v.clone());
        }
        if let Some(v) = pb.get("height") {
            layout.insert("playerBarHeight".to_owned(), v.clone());
        }
        if let Some(v) = pb.get("maxWidth") {
            layout.insert("playerBarMaxWidth".to_owned(), v.clone());
        }
        if let Some(v) = pb.get("borderRadius") {
            layout.insert("playerBarRadius".to_owned(), v.clone());
        }
        if let Some(v) = pb.get("margin") {
            layout.insert("playerBarMargin".to_owned(), v.clone());
        }
    }
    if let Some(sb) = styles_for_layout
        .get("NavigationSidebar")
        .and_then(|v| v.as_object())
    {
        if let Some(v) = sb.get("dock") {
            layout.insert("sidebarDock".to_owned(), v.clone());
        }
        if let Some(v) = sb.get("width") {
            layout.insert("sidebarWidth".to_owned(), v.clone());
        }
        if let Some(v) = sb.get("floating") {
            layout.insert("sidebarFloating".to_owned(), v.clone());
        }
        if let Some(v) = sb.get("borderRadius") {
            layout.insert("sidebarRadius".to_owned(), v.clone());
        }
    }
    for sp_key in ["SidePanel", "UpNextDrawer", "LyricsDrawer"] {
        if let Some(sp) = styles_for_layout.get(sp_key).and_then(|v| v.as_object()) {
            if let Some(v) = sp.get("dock") {
                layout.insert("sidePanelDock".to_owned(), v.clone());
            }
            if let Some(v) = sp.get("width") {
                layout.insert("sidePanelWidth".to_owned(), v.clone());
            }
        }
    }
    if let Some(ty) = styles_for_layout
        .get("Typography")
        .and_then(|v| v.as_object())
    {
        if let Some(v) = ty.get("fontFamily") {
            layout.insert("fontFamily".to_owned(), v.clone());
        }
        if let Some(v) = ty.get("fontScale") {
            layout.insert("fontScale".to_owned(), v.clone());
        }
    }
    if let Some(win) = styles_for_layout.get("Window").and_then(|v| v.as_object()) {
        if let Some(v) = win.get("backgroundImage") {
            layout.insert("windowBgImage".to_owned(), v.clone());
        }
        if let Some(v) = win.get("backgroundOpacity") {
            layout.insert("windowBgOpacity".to_owned(), v.clone());
        }
        if let Some(v) = win.get("padding") {
            layout.insert("windowPadding".to_owned(), v.clone());
        }
    }
    layout
}

fn scan_theme_slots(theme_dir: &Path) -> Map<String, Value> {
    let mut slots = Map::new();
    let slots_dir = theme_dir.join("slots");
    let supported = [
        ("PlayerBar", "PlayerBar.qml"),
        ("NavigationSidebar", "NavigationSidebar.qml"),
        ("LyricsDrawer", "LyricsDrawer.qml"),
        ("UpNextDrawer", "UpNextDrawer.qml"),
        ("FullscreenPlayer", "FullscreenPlayer.qml"),
    ];
    for (slot_key, filename) in supported {
        let p = slots_dir.join(filename);
        if p.is_file() {
            slots.insert(slot_key.to_owned(), Value::String(path_to_file_url(&p)));
        }
    }
    slots
}

fn register_theme_fonts(theme_dir: &Path) -> Vec<String> {
    let mut loaded = Vec::new();
    let fonts_dir = theme_dir.join("fonts");
    let Ok(entries) = std::fs::read_dir(&fonts_dir) else {
        return loaded;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !matches!(ext.as_str(), "ttf" | "otf" | "ttc") {
            continue;
        }
        if let Some(path_str) = path.to_str() {
            if let Ok(cstr) = CString::new(path_str) {
                let res = unsafe { amuseic_register_font_file(cstr.as_ptr()) };
                if res >= 0 {
                    loaded.push(path_str.to_owned());
                }
            }
        }
    }
    loaded
}

fn read_manifest_meta(theme_dir: &Path) -> ThemeMeta {
    let mut meta = ThemeMeta::default();
    let p = theme_dir.join("manifest.json");
    let Ok(raw) = std::fs::read_to_string(&p) else {
        return meta;
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return meta;
    };
    if let Some(s) = val.get("name").and_then(|v| v.as_str()) {
        meta.name = s.trim().to_owned();
    }
    if let Some(s) = val.get("author").and_then(|v| v.as_str()) {
        meta.author = s.trim().to_owned();
    }
    if let Some(s) = val.get("version").and_then(|v| v.as_str()) {
        meta.version = s.trim().to_owned();
    }
    if let Some(s) = val.get("description").and_then(|v| v.as_str()) {
        meta.description = s.trim().to_owned();
    }
    if let Some(s) = val.get("source").and_then(|v| v.as_str()) {
        meta.source = s.trim().to_owned();
    }
    meta
}

fn build_summary_from_css(
    id: &str,
    css: &str,
    builtin: bool,
    theme_dir: Option<&Path>,
) -> ThemeSummary {
    let mut meta = parse_header_metadata(css);
    if let Some(dir) = theme_dir {
        let m = read_manifest_meta(dir);
        if meta.name.is_empty() {
            meta.name = m.name;
        }
        if meta.author.is_empty() {
            meta.author = m.author;
        }
        if meta.version.is_empty() {
            meta.version = m.version;
        }
        if meta.description.is_empty() {
            meta.description = m.description;
        }
        if meta.source.is_empty() {
            meta.source = m.source;
        }
    }
    let mut visited = HashSet::new();
    let expanded_css = expand_css_imports(css, theme_dir, &mut visited, 0);
    let blocks = parse_css_blocks(&expanded_css);
    let schema = extract_config_schema(&blocks);
    let empty_overrides = Map::new();
    let cfg = merge_config_values(&schema, &empty_overrides);
    let mut seed = HashMap::new();
    for (k, v) in &cfg {
        seed.insert(format!("--cfg-{k}"), v.clone());
    }
    let (common_vars, _) = collect_mode_tokens(&blocks, None, &cfg, &seed);
    let (dark_vars, _) = collect_mode_tokens(&blocks, Some("dark"), &cfg, &common_vars);

    let pick_preview = |key: &str, fallback_key: &str, default: &str| -> String {
        common_vars
            .get(key)
            .or_else(|| dark_vars.get(key))
            .or_else(|| dark_vars.get(fallback_key))
            .or_else(|| common_vars.get(fallback_key))
            .and_then(|v| normalize_css_color(v))
            .unwrap_or_else(|| default.to_owned())
    };

    let slots_map = theme_dir.map(scan_theme_slots).unwrap_or_default();
    let slots: Vec<String> = slots_map.keys().cloned().collect();

    ThemeSummary {
        id: id.to_owned(),
        name: if meta.name.is_empty() {
            id.to_owned()
        } else {
            meta.name
        },
        author: if meta.author.is_empty() {
            "Community".to_owned()
        } else {
            meta.author
        },
        version: if meta.version.is_empty() {
            "1.0.0".to_owned()
        } else {
            meta.version
        },
        description: meta.description,
        source: meta.source,
        builtin,
        preview_bg: pick_preview("--preview-bg", "--page-bg", "#17171a"),
        preview_surface: pick_preview("--preview-surface", "--sidebar-surface", "#1d1d21"),
        preview_accent: pick_preview("--preview-accent", "--accent", "#0a84ff"),
        has_qml_slots: !slots.is_empty(),
        slots,
        config_schema: schema,
    }
}

pub fn list_themes_json() -> String {
    let mut summaries = vec![
        build_summary_from_css("default", DEFAULT_THEME_CSS, true, None),
        build_summary_from_css("retro", RETRO_THEME_CSS, true, None),
    ];

    if let Some(dir) = themes_dir_path() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut user_dirs: Vec<(String, PathBuf)> = entries
                .flatten()
                .filter_map(|e| {
                    let p = e.path();
                    if !p.is_dir() {
                        return None;
                    }
                    let id = e.file_name().to_string_lossy().to_string();
                    if id.is_empty() || id.starts_with('.') || id == "default" || id == "retro" {
                        return None;
                    }
                    if p.join("theme.css").is_file() || p.join("slots").is_dir() {
                        Some((id, p))
                    } else {
                        None
                    }
                })
                .collect();
            user_dirs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
            for (id, p) in user_dirs {
                let css = std::fs::read_to_string(p.join("theme.css")).unwrap_or_default();
                summaries.push(build_summary_from_css(&id, &css, false, Some(&p)));
            }
        }
    }

    serde_json::to_string(&summaries).unwrap_or_else(|_| "[]".to_owned())
}

pub fn load_theme_json(theme_id: &str, config_overrides_json: &str) -> String {
    let id = theme_id.trim();
    let (css, theme_dir): (String, Option<PathBuf>) = match id {
        "" | "default" => (DEFAULT_THEME_CSS.to_owned(), None),
        "retro" => (RETRO_THEME_CSS.to_owned(), None),
        other => {
            if let Some(base) = themes_dir_path() {
                let candidate = base.join(other);
                if candidate.is_dir()
                    && !other.contains("..")
                    && !other.contains('/')
                    && !other.contains('\\')
                {
                    let css_text =
                        std::fs::read_to_string(candidate.join("theme.css")).unwrap_or_default();
                    (css_text, Some(candidate))
                } else {
                    (DEFAULT_THEME_CSS.to_owned(), None)
                }
            } else {
                (DEFAULT_THEME_CSS.to_owned(), None)
            }
        }
    };

    let overrides: Map<String, Value> = serde_json::from_str::<Value>(config_overrides_json)
        .ok()
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();

    let mut visited = HashSet::new();
    let expanded_css = expand_css_imports(&css, theme_dir.as_deref(), &mut visited, 0);
    let blocks = parse_css_blocks(&expanded_css);
    let schema = extract_config_schema(&blocks);
    let active_cfg = merge_config_values(&schema, &overrides);
    let mut seed_vars = HashMap::new();
    for (k, v) in &active_cfg {
        seed_vars.insert(format!("--cfg-{k}"), v.clone());
    }

    let (common_vars, common_tokens) = collect_mode_tokens(&blocks, None, &active_cfg, &seed_vars);
    let (dark_vars, dark_tokens) =
        collect_mode_tokens(&blocks, Some("dark"), &active_cfg, &common_vars);
    let (light_vars, light_tokens) =
        collect_mode_tokens(&blocks, Some("light"), &active_cfg, &common_vars);

    let dark_styles = collect_component_styles(
        &blocks,
        "dark",
        &active_cfg,
        &dark_vars,
        theme_dir.as_deref(),
    );
    let light_styles = collect_component_styles(
        &blocks,
        "light",
        &active_cfg,
        &light_vars,
        theme_dir.as_deref(),
    );
    let layout = build_layout_from_styles(&dark_styles);

    let fonts = theme_dir
        .as_deref()
        .map(register_theme_fonts)
        .unwrap_or_default();
    let slots = theme_dir
        .as_deref()
        .map(scan_theme_slots)
        .unwrap_or_default();

    let resolved_id = if theme_dir.is_none() && id != "retro" {
        "default"
    } else {
        id
    };

    let payload = json!({
        "id": resolved_id,
        "common": common_tokens,
        "dark": dark_tokens,
        "light": light_tokens,
        "layout": layout,
        "styles": {
            "dark": dark_styles,
            "light": light_styles,
        },
        "slots": slots,
        "fonts": fonts,
        "configSchema": schema,
        "activeConfig": active_cfg,
    });
    serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_owned())
}

pub fn delete_user_theme(theme_id: &str) -> bool {
    let id = theme_id.trim();
    if id.is_empty()
        || id == "default"
        || id == "retro"
        || id.contains("..")
        || id.contains('/')
        || id.contains('\\')
    {
        return false;
    }
    let Some(base) = themes_dir_path() else {
        return false;
    };
    let target = base.join(id);
    if !target.is_dir() {
        return false;
    }
    std::fs::remove_dir_all(&target).is_ok()
}

#[derive(Debug, Clone)]
struct GitHubSpec {
    owner: String,
    repo: String,
    branch: Option<String>,
    subpath: String,
}

fn parse_github_spec(raw: &str) -> Result<GitHubSpec, String> {
    let mut s = raw.trim().trim_end_matches('/').to_owned();
    if s.is_empty() {
        return Err("Enter a GitHub repository (e.g. owner/repo)".to_owned());
    }
    if let Some(rest) = s
        .strip_prefix("https://github.com/")
        .or_else(|| s.strip_prefix("http://github.com/"))
        .or_else(|| s.strip_prefix("github.com/"))
    {
        s = rest.to_owned();
    }
    if let Some(stripped) = s.strip_suffix(".git") {
        s = stripped.to_owned();
    }

    let mut branch = None;
    let mut subpath = String::new();
    let segs: Vec<&str> = s.split('/').filter(|p| !p.is_empty()).collect();
    if segs.len() < 2 {
        return Err("Use owner/repo or a full https://github.com/owner/repo URL".to_owned());
    }
    let owner = segs[0].to_owned();
    let mut repo = segs[1].to_owned();
    if let Some((r, b)) = repo.split_once('@') {
        let r_owned = r.to_owned();
        let b_trimmed = b.trim().to_owned();
        repo = r_owned;
        if !b_trimmed.is_empty() {
            branch = Some(b_trimmed);
        }
    }
    if segs.len() >= 4 && segs[2] == "tree" {
        branch = Some(segs[3].to_owned());
        if segs.len() > 4 {
            subpath = segs[4..].join("/");
        }
    } else if segs.len() > 2 {
        subpath = segs[2..].join("/");
    }

    let valid_ident = |v: &str| {
        !v.is_empty()
            && v.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    };
    if !valid_ident(&owner) || !valid_ident(&repo) {
        return Err("Invalid GitHub owner or repository name".to_owned());
    }

    Ok(GitHubSpec {
        owner,
        repo,
        branch,
        subpath,
    })
}

fn sanitize_theme_slug(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch.to_ascii_lowercase());
        } else if ch == ' ' || ch == '.' || ch == '/' {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-').to_owned();
    if trimmed.is_empty() || trimmed == "default" || trimmed == "retro" {
        format!("gh-{trimmed}")
    } else {
        trimmed
    }
}

fn is_safe_relative_path(rel: &str) -> bool {
    let p = Path::new(rel);
    if p.is_absolute() {
        return false;
    }
    for comp in p.components() {
        match comp {
            Component::Normal(_) => {}
            _ => return false,
        }
    }
    true
}

fn should_download_theme_file(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    if lower == "theme.css" || lower == "manifest.json" || lower.ends_with(".css") {
        return true;
    }
    if lower.starts_with("fonts/")
        || lower.starts_with("assets/")
        || lower.starts_with("slots/")
    {
        return true;
    }
    false
}

pub async fn search_github_themes(query: &str, sort: &str) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("AMuseic-ThemeManager/1.2")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let q_clean = query.trim();
    let search_q = if q_clean.is_empty() {
        "topic:amuseictheme".to_owned()
    } else {
        format!("topic:amuseictheme {q_clean}")
    };
    let sort_param = match sort.trim().to_ascii_lowercase().as_str() {
        "updated" => "updated",
        _ => "stars",
    };

    let mut api_url = url::Url::parse("https://api.github.com/search/repositories")
        .map_err(|e| format!("URL error: {e}"))?;
    api_url
        .query_pairs_mut()
        .append_pair("q", &search_q)
        .append_pair("sort", sort_param)
        .append_pair("order", "desc")
        .append_pair("per_page", "24");

    let resp = client
        .get(api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if resp.status().as_u16() == 403 {
        return Err("GitHub API rate limit reached. Try again in a minute or paste a repo URL directly.".to_owned());
    }
    if !resp.status().is_success() {
        return Err(format!("GitHub returned HTTP {}", resp.status().as_u16()));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid GitHub response: {e}"))?;
    let items = body
        .get("items")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut results = Vec::with_capacity(items.len());
    for item in items {
        let full_name = item
            .get("full_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        if full_name.is_empty() || name.is_empty() {
            continue;
        }
        let owner = item
            .get("owner")
            .and_then(|o| o.get("login"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let avatar_url = item
            .get("owner")
            .and_then(|o| o.get("avatar_url"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let description = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let stars = item
            .get("stargazers_count")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let updated_at = item
            .get("updated_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let html_url = item
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let default_branch = item
            .get("default_branch")
            .and_then(|v| v.as_str())
            .unwrap_or("main")
            .to_owned();
        let slug = sanitize_theme_slug(&name);

        results.push(json!({
            "full_name": full_name,
            "name": name,
            "owner": owner,
            "avatar_url": avatar_url,
            "description": description,
            "stars": stars,
            "updated_at": updated_at,
            "html_url": html_url,
            "default_branch": default_branch,
            "slug": slug,
        }));
    }

    serde_json::to_string(&results).map_err(|e| format!("Serialize error: {e}"))
}

pub async fn install_github_theme(repo_spec: &str) -> Result<String, String> {
    let spec = parse_github_spec(repo_spec)?;
    let themes_root = ensure_themes_dir().ok_or("Unable to locate themes directory")?;

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("AMuseic-ThemeManager/1.2")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let branches_to_try: Vec<String> = match &spec.branch {
        Some(b) => vec![b.clone()],
        None => vec!["main".to_owned(), "master".to_owned()],
    };

    let mut resolved_branch = None;
    let mut root_entries: Vec<Value> = Vec::new();
    let mut last_err = String::new();

    for br in &branches_to_try {
        let api_url = if spec.subpath.is_empty() {
            format!(
                "https://api.github.com/repos/{}/{}/contents?ref={}",
                spec.owner, spec.repo, br
            )
        } else {
            format!(
                "https://api.github.com/repos/{}/{}/contents/{}?ref={}",
                spec.owner, spec.repo, spec.subpath, br
            )
        };
        let resp = client
            .get(&api_url)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| format!("Network error: {e}"))?;
        if resp.status().is_success() {
            let val: Value = resp
                .json()
                .await
                .map_err(|e| format!("Invalid GitHub response: {e}"))?;
            if let Some(arr) = val.as_array() {
                root_entries = arr.clone();
                resolved_branch = Some(br.clone());
                break;
            }
        } else {
            last_err = format!("GitHub returned HTTP {}", resp.status().as_u16());
        }
    }

    let branch = resolved_branch.ok_or_else(|| {
        if last_err.is_empty() {
            "Repository or branch not found on GitHub".to_owned()
        } else {
            last_err
        }
    })?;

    let mut files_to_fetch: Vec<(String, String)> = Vec::new();
    let mut dirs_queue: Vec<(String, Vec<Value>)> = vec![(String::new(), root_entries)];
    let mut visited_dirs: HashSet<String> = HashSet::new();

    while let Some((prefix, entries)) = dirs_queue.pop() {
        for item in entries {
            let kind = item.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
            if name.is_empty() || name.starts_with('.') {
                continue;
            }
            let rel = if prefix.is_empty() {
                name.to_owned()
            } else {
                format!("{prefix}/{name}")
            };
            if !is_safe_relative_path(&rel) {
                continue;
            }
            if kind == "file" {
                let size = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                if size > 10 * 1024 * 1024 || !should_download_theme_file(&rel) {
                    continue;
                }
                if let Some(dl) = item.get("download_url").and_then(|v| v.as_str()) {
                    files_to_fetch.push((rel, dl.to_owned()));
                }
            } else if kind == "dir"
                && matches!(
                    rel.to_ascii_lowercase().as_str(),
                    "fonts" | "assets" | "slots" | "styles"
                )
                && visited_dirs.insert(rel.clone())
            {
                let sub_path = if spec.subpath.is_empty() {
                    rel.clone()
                } else {
                    format!("{}/{}", spec.subpath, rel)
                };
                let sub_url = format!(
                    "https://api.github.com/repos/{}/{}/contents/{}?ref={}",
                    spec.owner, spec.repo, sub_path, branch
                );
                if let Ok(r) = client
                    .get(&sub_url)
                    .header("Accept", "application/vnd.github+json")
                    .send()
                    .await
                {
                    if r.status().is_success() {
                        if let Ok(Value::Array(arr)) = r.json::<Value>().await {
                            dirs_queue.push((rel, arr));
                        }
                    }
                }
            }
        }
    }

    let has_theme_css = files_to_fetch
        .iter()
        .any(|(rel, _)| rel.eq_ignore_ascii_case("theme.css"));
    if !has_theme_css {
        return Err("No theme.css found in that GitHub repository".to_owned());
    }
    if files_to_fetch.len() > 40 {
        return Err("Theme repository exceeds the 40-file safety limit".to_owned());
    }

    let slug_source = if spec.subpath.is_empty() {
        spec.repo.clone()
    } else {
        spec.subpath
            .rsplit('/')
            .next()
            .unwrap_or(&spec.repo)
            .to_owned()
    };
    let theme_id = sanitize_theme_slug(&slug_source);
    let target_dir = themes_root.join(&theme_id);
    if target_dir.exists() {
        let _ = std::fs::remove_dir_all(&target_dir);
    }
    std::fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Failed to create theme directory: {e}"))?;

    for (rel, dl_url) in &files_to_fetch {
        let resp = client
            .get(dl_url)
            .send()
            .await
            .map_err(|e| format!("Failed downloading {rel}: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!(
                "Failed downloading {rel} (HTTP {})",
                resp.status().as_u16()
            ));
        }
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| format!("Failed reading {rel}: {e}"))?;
        let dest = target_dir.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&dest, &bytes).map_err(|e| format!("Failed writing {rel}: {e}"))?;
    }

    let source_label = if spec.subpath.is_empty() {
        format!("https://github.com/{}/{}", spec.owner, spec.repo)
    } else {
        format!(
            "https://github.com/{}/{}/tree/{}/{}",
            spec.owner, spec.repo, branch, spec.subpath
        )
    };
    let manifest_path = target_dir.join("manifest.json");
    let mut manifest_obj = std::fs::read_to_string(&manifest_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    if !manifest_obj.contains_key("source") {
        manifest_obj.insert("source".to_owned(), Value::String(source_label));
    }
    if let Ok(serialized) = serde_json::to_string_pretty(&Value::Object(manifest_obj)) {
        let _ = std::fs::write(&manifest_path, serialized);
    }

    Ok(theme_id)
}
