//! `mindustry-desktop`: the desktop client (`DesktopLauncher.main`).

fn main() {
    let assets = std::env::var("MINDUSTRY_ASSETS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Mindustry-160.8/core/assets").to_string());
    let resources = std::env::var("MINDUSTRY_RESOURCES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources").to_string());
    arc_core::rt::jfile::add_classpath_root(assets);
    arc_core::rt::jfile::add_classpath_root(resources);
    // the shaders of the `arc.fx` extension (`vfxshaders/`), used by the loading screen's bloom
    arc_core::rt::jfile::add_classpath_root(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Arc-160.8/extensions/fx/assets").to_string());
    mindustry_desktop::desktop::desktop_launcher::DesktopLauncher::main(std::env::args().skip(1).collect());
}
