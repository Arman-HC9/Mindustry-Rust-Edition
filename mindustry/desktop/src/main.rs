//! `mindustry-desktop`: the desktop client (`DesktopLauncher.main`).

fn main() {
    let assets = std::env::var("MINDUSTRY_ASSETS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets").to_string());
    let resources = std::env::var("MINDUSTRY_RESOURCES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources").to_string());
    arc_core::rt::jfile::add_classpath_root(assets);
    arc_core::rt::jfile::add_classpath_root(resources);
    mindustry_desktop::desktop::desktop_launcher::DesktopLauncher::main(std::env::args().skip(1).collect());
}
