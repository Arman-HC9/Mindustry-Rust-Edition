//! Runs Mindustry's code generators (the port of `annotations/`, crate `mindustry-macros`) over this crate's sources:
//! the generated modules (`mindustry.gen.*`) are written to `OUT_DIR/gen` and included as `mindustry::gen_`.
use std::path::PathBuf;

fn main() {
    // the Rust edition logs `[Rust] Version: ...` where the Java edition logs the JVM version
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let version = std::process::Command::new(rustc).arg("--version").output().ok().and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
    println!("cargo:rustc-env=MINDUSTRY_RUSTC_VERSION={}", version.trim().trim_start_matches("rustc "));
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = manifest.join("src");
    let root = manifest.join("../../../Mindustry-160.8");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("gen");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed={}", root.join("core/assets/sounds").display());
    println!("cargo:rerun-if-changed={}", root.join("core/assets/music").display());
    println!("cargo:rerun-if-changed={}", root.join("core/assets-raw/sprites/ui").display());
    println!("cargo:rerun-if-changed={}", root.join("annotations/src/main/resources").display());
    if let Err(e) = mindustry_macros::annotations::base_processor::run(&root, &src, &out) {
        panic!("code generation failed:\n{e}");
    }
}
