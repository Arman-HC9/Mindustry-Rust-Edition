//! SpriteBatch with z-sorting: requests (including re-entrant `Draw.draw` runnables) are replayed on flush without
//! RefCell conflicts, and the draw-call counter follows the Java accounting.
use std::cell::Cell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::sprite_batch::SpriteBatch;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::graphics::gl20::GL20;
use arc_core::rt::nio_typed::IntBuffer;
use arc_core::mock::mock_graphics::MockGraphics;

/// A no-op GL whose shaders and programs compile and link.
struct CompilingGL;

impl GL20 for CompilingGL {
    fn gl_create_shader(&mut self, _type: i32) -> i32 {
        1
    }

    fn gl_create_program(&mut self) -> i32 {
        1
    }

    fn gl_get_shaderiv(&mut self, _shader: i32, _pname: i32, params: &IntBuffer) {
        params.duplicate().put_at(0, 1);
    }

    fn gl_get_programiv(&mut self, _program: i32, _pname: i32, params: &IntBuffer) {
        params.duplicate().put_at(0, 1);
    }
}

#[test]
fn sorted_requests_replay() {
    Core::set_gl(Box::new(CompilingGL));
    Core::set_graphics(Box::new(MockGraphics::new()));
    let atlas = TextureAtlas::new();
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(8, 8)));
    atlas.add_region("white", &tex, 0, 0, 1, 1);
    atlas.add_region("circle", &tex, 0, 0, 8, 8);
    Core::set_atlas(Rc::new(atlas));
    let batch = Rc::new(SpriteBatch::new_size(16));
    Core::set_batch(batch.clone());

    let before = SpriteBatch::total_draw_calls();
    Draw::sort(true);
    let ran = Rc::new(Cell::new(0));
    for i in 0..40 {
        Draw::z((i % 5) as f32);
        Fill::rect(i as f32, 0.0, 2.0, 2.0);
        let r = ran.clone();
        Draw::draw(
            (i % 3) as f32,
            Rc::new(move || {
                r.set(r.get() + 1);
                Lines::line(0.0, 0.0, 1.0, 1.0);
                Fill::circle(0.0, 0.0, 2.0);
            }),
        );
    }
    Draw::flush();
    assert_eq!(ran.get(), 40);
    // while sorting: 40 rects + 40 runnables; while flushing, each runnable's line goes through draw(Texture, ...) (counted)
    // and its circle through draw(region) → drawSuper (not counted), as in Java
    assert_eq!(SpriteBatch::total_draw_calls() - before, 40 + 40 + 40);
    Draw::sort(false);
    Fill::rect(0.0, 0.0, 1.0, 1.0);
    Draw::flush();
}

