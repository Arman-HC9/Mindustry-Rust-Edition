//! Compiles Arc's bundled tinyfiledialogs (`Arc-160.8/extensions/filedialogs/csrc`, used in place) into this crate,
//! like the `arc-filedialogs` native of the Java build.
fn main() {
    let csrc = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Arc-160.8/extensions/filedialogs/csrc");
    println!("cargo:rerun-if-changed={csrc}/tinyfiledialogs.c");
    cc::Build::new().file(format!("{csrc}/tinyfiledialogs.c")).include(csrc).warnings(false).compile("arc_filedialogs");
}
