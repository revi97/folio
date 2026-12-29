fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var_os("CARGO_FEATURE_MOCK").is_some() {
        return;
    }

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // Locate libmpv via pkg-config (native builds) or standard Homebrew / Windows paths.
    if target_os != "windows"
        && let Ok(output) = std::process::Command::new("pkg-config")
            .args(["--libs-only-L", "mpv"])
            .output()
        && output.status.success()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for token in stdout.split_whitespace() {
            if let Some(dir) = token.strip_prefix("-L") {
                println!("cargo:rustc-link-search=native={dir}");
            }
        }
    }

    if target_os == "macos" {
        for dir in ["/opt/homebrew/opt/mpv/lib", "/usr/local/opt/mpv/lib"] {
            if std::path::Path::new(dir).exists() {
                println!("cargo:rustc-link-search=native={dir}");
            }
        }
    }

    if target_os == "windows"
        && let Ok(mpv_dir) = std::env::var("MPV_LIB_DIR")
    {
        println!("cargo:rustc-link-search=native={mpv_dir}");
    }

    println!("cargo:rustc-link-lib=mpv");
}
