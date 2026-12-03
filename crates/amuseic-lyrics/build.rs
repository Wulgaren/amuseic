#[cfg(feature = "qt")]
fn main() {
    use cxx_qt_build::{CxxQtBuilder, QmlModule};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn qmake_query(var: &str) -> Option<String> {
        let candidates: Vec<String> = match std::env::var("QMAKE") {
            Ok(q) if !q.trim().is_empty() => vec![q],
            _ => vec!["qmake6".to_string(), "qmake".to_string()],
        };
        for qmake in candidates {
            let Ok(out) = Command::new(&qmake).args(["-query", var]).output() else {
                continue;
            };
            if !out.status.success() {
                continue;
            }
            let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !val.is_empty() {
                return Some(val);
            }
        }
        None
    }

    fn host_tool_name(tool: &str) -> String {
        let suffix = std::env::consts::EXE_SUFFIX;
        if suffix.is_empty() || tool.ends_with(suffix) {
            tool.to_string()
        } else {
            format!("{tool}{suffix}")
        }
    }

    fn find_qt_tool(tool: &str, env_override: &str) -> PathBuf {
        if let Ok(p) = std::env::var(env_override) {
            if !p.trim().is_empty() {
                return PathBuf::from(p);
            }
        }
        let tool_exe = host_tool_name(tool);
        for key in ["QT_HOST_BINS", "QT_HOST_LIBEXECS"] {
            if let Some(dir) = qmake_query(key) {
                for name in [&tool_exe, tool] {
                    let candidate = Path::new(&dir).join(name);
                    if candidate.exists() {
                        return candidate;
                    }
                }
            }
            if let Ok(dir) = std::env::var(key) {
                for name in [&tool_exe, tool] {
                    let candidate = Path::new(&dir).join(name);
                    if candidate.exists() {
                        return candidate;
                    }
                }
            }
        }
        if let Ok(qt_dir) = std::env::var("QT_DIR") {
            for name in [&tool_exe, tool] {
                for sub in [
                    format!("bin/{name}"),
                    format!("libexec/{name}"),
                    format!("share/qt/libexec/{name}"),
                ] {
                    let candidate = Path::new(&qt_dir).join(sub);
                    if candidate.exists() {
                        return candidate;
                    }
                }
            }
        }
        PathBuf::from(tool_exe)
    }

    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    let shaders_src_dir = manifest_dir.join("shaders");
    let shaders_out_dir = out_dir.join("shaders");
    std::fs::create_dir_all(&shaders_out_dir).expect("create OUT_DIR/shaders");
    println!("cargo::rerun-if-changed={}", shaders_src_dir.display());

    let shader_files = [
        "syllable_mask.frag",
        "text_blur.frag",
        "text_blur_rhi.vert",
        "text_blur_rhi.frag",
        "yourlyrics_mask.frag",
    ];
    let qsb = find_qt_tool("qsb", "QSB_PATH");

    let mut qrc = String::from("<RCC>\n    <qresource prefix=\"/amuseic_lyrics/shaders\">\n");
    for name in shader_files {
        let src = shaders_src_dir.join(name);
        println!("cargo::rerun-if-changed={}", src.display());
        let qsb_name = format!("{name}.qsb");
        let dst = shaders_out_dir.join(&qsb_name);

        let status = Command::new(&qsb)
            .args(["--glsl", "300es,330", "--hlsl", "50", "--msl", "12", "-o"])
            .arg(&dst)
            .arg(&src)
            .status()
            .unwrap_or_else(|e| {
                panic!(
                    "Failed to invoke Qt Shader Baker (`{}`) for {}: {e}. \
                     Install Qt 6.7+ Shader Tools or set QSB_PATH.",
                    qsb.display(),
                    src.display()
                )
            });

        assert!(
            status.success(),
            "qsb failed with exit code {:?} while compiling {}",
            status.code(),
            src.display()
        );
        qrc.push_str(&format!(
            "        <file alias=\"{qsb_name}\">{}</file>\n",
            dst.display()
        ));
    }
    qrc.push_str("    </qresource>\n</RCC>\n");

    let qrc_path = out_dir.join("amuseic_lyrics_resources.qrc");
    std::fs::write(&qrc_path, qrc).expect("write amuseic_lyrics_resources.qrc");

    println!("cargo::rerun-if-changed=src/text_layout_metrics.h");
    println!("cargo::rerun-if-changed=src/text_layout_metrics.cpp");
    println!("cargo::rerun-if-changed=src/text_blur_rhi.h");
    println!("cargo::rerun-if-changed=src/text_blur_rhi.cpp");

    let moc = find_qt_tool("moc", "MOC_PATH");
    let moc_out = out_dir.join("moc_text_blur_rhi.cpp");
    let moc_status = Command::new(&moc)
        .arg(manifest_dir.join("src/text_blur_rhi.h"))
        .arg("-o")
        .arg(&moc_out)
        .status()
        .unwrap_or_else(|e| panic!("Failed to run Qt moc (`{}`): {e}", moc.display()));
    assert!(moc_status.success(), "moc failed on src/text_blur_rhi.h");

    let mut private_includes = Vec::new();
    if let Some(qt_ver) = qmake_query("QT_VERSION") {
        if let Some(libs_dir) = qmake_query("QT_INSTALL_LIBS") {
            let fw_priv = PathBuf::from(libs_dir)
                .join("QtGui.framework")
                .join("Headers")
                .join(&qt_ver)
                .join("QtGui");
            if fw_priv.exists() {
                private_includes.push(fw_priv);
            }
        }
        if let Some(hdrs_dir) = qmake_query("QT_INSTALL_HEADERS") {
            let inc_priv = PathBuf::from(hdrs_dir)
                .join("QtGui")
                .join(&qt_ver)
                .join("QtGui");
            if inc_priv.exists() {
                private_includes.push(inc_priv);
            }
        }
    }

    let mut builder = CxxQtBuilder::new_qml_module(
        QmlModule::new("com.amuseic.lyrics")
            .version(1, 0)
            .qml_file("qml/LyricsView.qml")
            .qml_file("qml/YouLyLyricsView.qml")
            .qml_file("qml/YourLyricsView.qml"),
    )
    .qrc(&qrc_path)
    .qt_module("Gui")
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .files(["src/qt_bridge.rs", "src/yourlyrics_qt_bridge.rs"]);

    builder = unsafe {
        builder.cc_builder(move |cc| {
            cc.cpp(true);
            if target_env == "msvc" {
                cc.flag("/std:c++17").flag("/Zc:__cplusplus");
            } else {
                cc.flag_if_supported("-std=c++17");
            }
            cc.file("src/text_layout_metrics.cpp")
                .file("src/text_blur_rhi.cpp")
                .file(&moc_out)
                .include("src")
                .includes(&private_includes);
        })
    };

    builder.build();
}

#[cfg(not(feature = "qt"))]
fn main() {}
