//! Opens an SDL window for 30 frames: GL version, GL30 availability, clear, sizes, then exits.
use std::cell::RefCell;
use std::rc::Rc;

use arc_backend_sdl::backend::sdl::sdl_application::SdlApplication;
use arc_backend_sdl::backend::sdl::sdl_config::SdlConfig;
use arc_core::application_listener::ApplicationListener;
use arc_core::core::Core;
use arc_core::graphics::gl20::GL_COLOR_BUFFER_BIT;

struct Smoke {
    frames: i32,
}

impl ApplicationListener for Smoke {
    fn init(&mut self) {
        let g = Core::graphics();
        println!("init: GL {:?} gl30={} size {}x{} backbuffer {}x{}", g.get_gl_version().get_debug_version_string(), g.is_gl30_available(), g.get_width(), g.get_height(), g.get_back_buffer_width(), g.get_back_buffer_height());
    }

    fn update(&mut self) {
        self.frames += 1;
        let t = self.frames as f32 / 30.0;
        Core::gl().gl_clear_color(t, 0.2, 1.0 - t, 1.0);
        Core::gl().gl_clear(GL_COLOR_BUFFER_BIT);
        if self.frames == 30 {
            println!("frame {} id {} fps {} error {}", self.frames, Core::graphics().get_frame_id(), Core::graphics().get_frames_per_second(), Core::gl().gl_get_error());
            Core::app().exit();
        }
    }

    fn dispose(&mut self) {
        println!("dispose");
    }
}

fn main() {
    let config = SdlConfig { title: "arc-rs smoke".into(), width: 320, height: 200, gl_versions: vec![[3, 2], [2, 0]], ..SdlConfig::default() };
    SdlApplication::run(Rc::new(RefCell::new(Smoke { frames: 0 })), config);
    println!("exited");
}
