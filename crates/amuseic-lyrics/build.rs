#[cfg(feature = "qt")]
fn main() {
    use cxx_qt_build::{CxxQtBuilder, QmlModule};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn qmake_query(var: &str) -> Option<String> {
        let qmake = std::env::var("QMAKE").unwrap_or_else(|_| "qmake6".to_string());
        let out = Command::new(qmake).args(["-query", var]).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if val.is_empty() { None } else { Some(val) }
    }

    fn find_qt_tool(tool: &str, env_override: &str) -> PathBuf {
        if let Ok(p) = std::env::var(env_override) {
            return PathBuf::from(p);
        }
        for key in ["QT_HOST_BINS", "QT_HOST_LIBEXECS"] {
            if let Some(dir) = qmake_query(key) {
                let candidate = Path::new(&dir).join(tool);
                if candidate.exists() {
                    return candidate;
                }
            }
            if let Ok(dir) = std::env::var(key) {
                let candidate = Path::new(&dir).join(tool);
                if candidate.exists() {
                    return candidate;
                }
            }
        }
        if let Ok(qt_dir) = std::env::var("QT_DIR") {
            for sub in [
                format!("bin/{tool}"),
                format!("libexec/{tool}"),
                format!("share/qt/libexec/{tool}"),
            ] {
                let candidate = Path::new(&qt_dir).join(sub);
                if candidate.exists() {
                    return candidate;
                }
            }
        }
        PathBuf::from(tool)
    }

    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    let shaders_src_dir = manifest_dir.join("shaders");
    let shaders_out_dir = out_dir.join("shaders");
    std::fs::create_dir_all(&shaders_out_dir).expect("create OUT_DIR/shaders");
    println!("cargo::rerun-if-changed={}", shaders_src_dir.display());

    let shader_files = ["syllable_mask.frag", "text_blur.frag"];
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

    let mut builder = CxxQtBuilder::new_qml_module(
        QmlModule::new("com.amuseic.lyrics")
            .version(1, 0)
            .qml_file("qml/YouLyLyricsView.qml"),
    )
    .qrc(&qrc_path)
    .qt_module("Gui")
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .files(["src/qt_bridge.rs"]);

    builder = unsafe {
        builder.cc_builder(|cc| {
            cc.cpp(true)
                .flag_if_supported("-std=c++17")
                .file("src/text_layout_metrics.cpp")
                .include("src");
        })
    };

    builder.build();
}

#[cfg(not(feature = "qt"))]
fn main() {}
