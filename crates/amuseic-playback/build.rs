fn main() {
    #[cfg(target_os = "macos")]
    {
        println!("cargo::rerun-if-changed=src/coreml_sing.mm");
        cc::Build::new()
            .file("src/coreml_sing.mm")
            .cpp(true)
            .flag("-fobjc-arc")
            .flag("-std=c++17")
            .compile("amuseic_coreml_sing");
        println!("cargo::rustc-link-lib=framework=CoreML");
        println!("cargo::rustc-link-lib=framework=Foundation");
    }
}
