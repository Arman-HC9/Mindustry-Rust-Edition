// port of: Mindustry-160.8/desktop/src/mindustry/desktop/ErrorDialog.java

use arc_backend_sdl::backend::sdl::jni::sdl::SDL;
use arc_core::util::log::Log;

/// `ErrorDialog`
pub struct ErrorDialog;

impl ErrorDialog {
    /// `show(String text)`
    pub fn show(text: &str) -> ! {
        Log::err("@", &[&text]);
        if std::env::var_os("MINDUSTRY_NO_DIALOG").is_none() {
        // will fail in the future on 32-bit platforms as no natives will be loaded
        SDL::SDL_ShowSimpleMessageBox(arc_backend_sdl::backend::sdl::jni::sdl::SDL_MESSAGEBOX_ERROR, "it's over", text);
        }
        std::process::exit(1);
    }
}
