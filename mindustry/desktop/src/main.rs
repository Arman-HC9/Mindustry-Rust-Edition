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
    exit_now();
}

/// `System.exit(0)`: ends the process without the C library's `exit`, which waits for the stdio stream a native file dialog is being
/// read from (the game would stay frozen after quitting while such a dialog is open).
fn exit_now() -> ! {
    unsafe extern "C" {
        fn _exit(status: std::ffi::c_int) -> !;
    }
    let _ = std::io::Write::flush(&mut std::io::stdout());
    // SAFETY: `_exit` only ends the process; the game has been disposed by the launcher.
    unsafe { _exit(0) }
}
