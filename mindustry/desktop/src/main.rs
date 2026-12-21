//! `mindustry-desktop`: the desktop client (`DesktopLauncher.main`).

fn main() {
    // the Rust binaries have no jar: the assets are the `assets`/`resources` folders next to the executable (or `MINDUSTRY_ASSETS`/
    // `MINDUSTRY_RESOURCES`), or, with the `embed-assets` feature, compiled into the executable
    #[cfg(feature = "embed-assets")]
    {
        arc_core::rt::jfile::register_default_roots(None);
        mindustry_embedded_assets::register();
    }
    #[cfg(not(feature = "embed-assets"))]
    arc_core::rt::jfile::register_default_roots(Some((concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"), concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources"))));
    mindustry_desktop::desktop::desktop_launcher::DesktopLauncher::main(std::env::args().skip(1).collect());
}
