//! Renders through the real GL stack (SpriteBatch shader, mesh, texture upload, ortho projection) and reads pixels back.
use std::cell::RefCell;
use std::rc::Rc;

use arc_backend_sdl::backend::sdl::sdl_application::SdlApplication;
use arc_backend_sdl::backend::sdl::sdl_config::SdlConfig;
use arc_core::application_listener::ApplicationListener;
use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::sprite_batch::SpriteBatch;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl20::{GL_COLOR_BUFFER_BIT, GL_RGBA, GL_UNSIGNED_BYTE};
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::rt::nio::ByteBuffer;

struct Render {
    frames: i32,
    region: Option<TextureRegion>,
}

fn pixel(x: i32, y: i32) -> [u8; 4] {
    let buf = ByteBuffer::allocate_direct(4);
    Core::gl().gl_read_pixels(x, y, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, Some(&buf));
    let s = buf.as_slice();
    [s[0], s[1], s[2], s[3]]
}

impl ApplicationListener for Render {
    fn init(&mut self) {
        Core::set_batch(Rc::new(SpriteBatch::new()));
        let mut p = Pixmap::new(4, 4);
        p.fill(Color::red.rgba8888());
        let tex = Rc::new(Texture::new_pixmap(&p));
        self.region = Some(TextureRegion::new_texture(&tex));
        let mut w = Pixmap::new(4, 4);
        w.fill(Color::white.rgba8888());
        let white = Rc::new(Texture::new_pixmap(&w));
        let atlas = TextureAtlas::new();
        atlas.add_region("white", &white, 1, 1, 1, 1);
        Core::set_atlas(Rc::new(atlas));
    }

    fn update(&mut self) {
        self.frames += 1;
        Core::gl().gl_clear_color(0.0, 0.0, 1.0, 1.0);
        Core::gl().gl_clear(GL_COLOR_BUFFER_BIT);
        Draw::proj_ortho(0.0, 0.0, 320.0, 200.0);
        Draw::rect_wh(self.region.as_ref().unwrap(), 50.0, 50.0, 40.0, 40.0);
        Draw::color_c(&Color::green);
        Fill::rect(200.0, 100.0, 20.0, 20.0);
        Draw::reset();
        Draw::flush();
        if self.frames == 3 {
            println!("texture center {:?} (red expected)", pixel(50, 50));
            println!("fill center {:?} (green expected)", pixel(200, 100));
            println!("background {:?} (blue expected)", pixel(10, 190));
            println!("gl error {}", Core::gl().gl_get_error());
            Core::app().exit();
        }
    }
}

fn main() {
    let config = SdlConfig { title: "arc-rs render".into(), width: 320, height: 200, gl_versions: vec![[3, 2], [2, 0]], ..SdlConfig::default() };
    SdlApplication::run(Rc::new(RefCell::new(Render { frames: 0, region: None })), config);
}
