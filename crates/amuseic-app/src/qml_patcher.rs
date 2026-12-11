use std::collections::HashSet;
use std::ffi::CString;
use std::path::{Path, PathBuf};

unsafe extern "C" {
    fn amuseic_set_theme_qml_overrides(
        compiled_root_utf8: *const std::ffi::c_char,
        rel_paths_newline_utf8: *const std::ffi::c_char,
    );
    fn amuseic_validate_theme_qml_overrides() -> i32;
}

pub fn clear_qml_overrides() {
    let empty = CString::new("").unwrap();
    unsafe {
        amuseic_set_theme_qml_overrides(empty.as_ptr(), empty.as_ptr());
    }
    crate::theme_manager::clear_qml_cache();
}

fn activate_qml_overrides(compiled_root: &Path, rel_paths: &[String]) -> bool {
    let root_str = compiled_root.to_string_lossy();
    let joined = rel_paths.join("\n");
    if let (Ok(c_root), Ok(c_rels)) = (CString::new(root_str.as_ref()), CString::new(joined)) {
        unsafe {
            amuseic_set_theme_qml_overrides(c_root.as_ptr(), c_rels.as_ptr());
        }
        crate::theme_manager::clear_qml_cache();
        let valid = unsafe { amuseic_validate_theme_qml_overrides() } != 0;
        if !valid {
            clear_qml_overrides();
            return false;
        }
        return true;
    }
    clear_qml_overrides();
    false
}

fn collect_direct_overrides(base: &Path, cur: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(cur) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_direct_overrides(base, &p, out);
        } else if p.is_file() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();
            if !matches!(ext.as_str(), "qml" | "js") {
                continue;
            }
            if let Ok(rel) = p.strip_prefix(base) {
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                if rel_str != "Main.qml" && rel_str != "singletons/Theme.qml" {
                    out.push((rel_str, p));
                }
            }
        }
    }
}

const QRC_QML_BASE: &str = "qrc:/qt/qml/com/amuseic/app/qml";

fn resolve_qrc_rel_path(base_dir: &str, rel_import: &str) -> String {
    let mut parts: Vec<&str> = base_dir
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    for seg in rel_import.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            parts.pop();
        } else {
            parts.push(seg);
        }
    }
    if parts.is_empty() {
        QRC_QML_BASE.to_owned()
    } else {
        format!("{QRC_QML_BASE}/{}", parts.join("/"))
    }
}

fn rewrite_qml_imports_for_override(rel: &str, src: &str) -> String {
    if !rel.to_ascii_lowercase().ends_with(".qml") {
        return src.to_owned();
    }
    let self_dir = rel.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let self_import_url = if self_dir.is_empty() {
        QRC_QML_BASE.to_owned()
    } else {
        format!("{QRC_QML_BASE}/{self_dir}")
    };
    let self_import_line = format!("import \"{self_import_url}\"");

    let mut lines: Vec<String> = Vec::new();
    let mut last_import_idx: Option<usize> = None;
    let mut last_pragma_idx: Option<usize> = None;
    let mut has_self_import = false;

    for raw_line in src.lines() {
        let trimmed = raw_line.trim_start();
        if trimmed.starts_with("pragma ") {
            last_pragma_idx = Some(lines.len());
            lines.push(raw_line.to_owned());
            continue;
        }
        if let Some(after_kw) = trimmed.strip_prefix("import ") {
            last_import_idx = Some(lines.len());
            let after_ws = after_kw.trim_start();
            let quote = after_ws.chars().next();
            if matches!(quote, Some('"') | Some('\'')) {
                let q = quote.unwrap();
                let rest = &after_ws[1..];
                if let Some(end_q) = rest.find(q) {
                    let target = &rest[..end_q];
                    let suffix = &rest[end_q + 1..];
                    if !target.contains("://")
                        && !target.starts_with("qrc:")
                        && !target.starts_with('/')
                    {
                        let resolved = resolve_qrc_rel_path(self_dir, target);
                        if resolved == self_import_url && suffix.trim().is_empty() {
                            has_self_import = true;
                        }
                        lines.push(format!("import \"{resolved}\"{suffix}"));
                        continue;
                    }
                    if target == self_import_url && suffix.trim().is_empty() {
                        has_self_import = true;
                    }
                }
            }
            lines.push(raw_line.to_owned());
            continue;
        }
        lines.push(raw_line.to_owned());
    }

    if !has_self_import {
        let insert_at = if let Some(i) = last_import_idx {
            i + 1
        } else if let Some(p) = last_pragma_idx {
            p + 1
        } else {
            0
        };
        lines.insert(insert_at, self_import_line);
    }

    let mut out = lines.join("\n");
    if src.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn compile_theme_qml_overlay(
    theme_id: &str,
    theme_dir: Option<&Path>,
) -> Result<Vec<String>, String> {
    if theme_id.is_empty() || theme_id == "default" {
        clear_qml_overrides();
        return Ok(Vec::new());
    }
    let Some(tdir) = theme_dir else {
        clear_qml_overrides();
        return Ok(Vec::new());
    };
    let direct_qml_dir = tdir.join("qml");
    if !direct_qml_dir.is_dir() {
        clear_qml_overrides();
        return Ok(Vec::new());
    }
    let mut direct_files = Vec::new();
    collect_direct_overrides(&direct_qml_dir, &direct_qml_dir, &mut direct_files);
    if direct_files.is_empty() {
        clear_qml_overrides();
        return Ok(Vec::new());
    }
    let Some(themes_root) = crate::theme_manager::ensure_themes_dir() else {
        clear_qml_overrides();
        return Ok(Vec::new());
    };

    let compiled_root = themes_root.join(".compiled").join(theme_id).join("qml");
    if compiled_root.exists() {
        let _ = std::fs::remove_dir_all(&compiled_root);
    }
    if std::fs::create_dir_all(&compiled_root).is_err() {
        clear_qml_overrides();
        return Err("Failed to prepare compiled QML overlay directory.".to_owned());
    }

    let mut active_rels: Vec<String> = Vec::new();
    let mut overridden: HashSet<String> = HashSet::new();

    for (rel, src_path) in direct_files {
        let dest = compiled_root.join(&rel);
        if let Some(parent) = dest.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let wrote = if rel.to_ascii_lowercase().ends_with(".qml") {
            std::fs::read_to_string(&src_path)
                .ok()
                .map(|raw| rewrite_qml_imports_for_override(&rel, &raw))
                .map(|rewritten| std::fs::write(&dest, rewritten).is_ok())
                .unwrap_or(false)
        } else {
            std::fs::copy(&src_path, &dest).is_ok()
        };
        if wrote && overridden.insert(rel.clone()) {
            active_rels.push(rel);
        }
    }

    if active_rels.is_empty() {
        clear_qml_overrides();
        Ok(active_rels)
    } else if activate_qml_overrides(&compiled_root, &active_rels) {
        Ok(active_rels)
    } else {
        Err(format!(
            "Theme '{theme_id}' failed QML validation; reverted to Default."
        ))
    }
}
