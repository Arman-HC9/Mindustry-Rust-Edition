//! Compiles Arc's bundled tinyfiledialogs (copied from `extensions/filedialogs/csrc`) into this crate,
//! like the `arc-filedialogs` native of the Java build.
fn main() {
    let csrc = concat!(env!("CARGO_MANIFEST_DIR"), "/csrc");
    println!("cargo:rerun-if-changed={csrc}/tinyfiledialogs.c");
    cc::Build::new().file(format!("{csrc}/tinyfiledialogs.c")).include(csrc).warnings(false).compile("arc_filedialogs");
}
