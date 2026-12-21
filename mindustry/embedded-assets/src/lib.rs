//! `mindustry-embedded-assets`: the contents of `assets/` and `resources/` compiled into the executable, so that the game is a
//! single file (what the jar is for the Java game). Registered as a classpath source with [`register`]; classpath directories
//! (`MINDUSTRY_ASSETS`, `MINDUSTRY_RESOURCES`) still take precedence, which lets a modder override a file.

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

struct Embedded;

impl arc_core::rt::jfile::EmbeddedResources for Embedded {
    fn get(&self, path: &str) -> Option<&'static [u8]> {
        FILES.binary_search_by(|(p, _)| (*p).cmp(path)).ok().map(|i| FILES[i].1)
    }
}

static EMBEDDED: Embedded = Embedded;

/// Registers the embedded files as classpath resources.
pub fn register() {
    arc_core::rt::jfile::add_embedded_resources(&EMBEDDED);
}

/// The number of embedded files.
pub fn count() -> usize {
    FILES.len()
}
