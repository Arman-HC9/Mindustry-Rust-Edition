//! CacheBatch as `Core.batch`: Draw/Fill record sprites into a SpriteCache (texture runs, counts, reserve, draw).
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::gl20::GL20;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::nio_typed::IntBuffer;

/// A no-op GL whose shaders compile and whose buffers get non-zero handles.
struct CompilingGL(i32);

impl GL20 for CompilingGL {
    fn gl_create_shader(&mut self, _type: i32) -> i32 {
        1
    }

    fn gl_create_program(&mut self) -> i32 {
        1
    }

    fn gl_gen_buffer(&mut self) -> i32 {
        self.0 += 1;
        self.0
    }

    fn gl_get_shaderiv(&mut self, _shader: i32, _pname: i32, params: &IntBuffer) {
        params.duplicate().put_at(0, 1);
    }

    fn gl_get_programiv(&mut self, _program: i32, _pname: i32, params: &IntBuffer) {
        params.duplicate().put_at(0, 1);
    }
}

#[test]
fn cache_batch_records_sprites() {
    use arc_core::graphics::g2d::batch::Batch;
    use arc_core::graphics::g2d::cache_batch::CacheBatch;
    use arc_core::graphics::g2d::sprite_cache::SpriteCache;

    Core::set_gl(Box::new(CompilingGL(0)));
    Core::set_graphics(Box::new(MockGraphics::new()));
    let atlas = TextureAtlas::new();
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(8, 8)));
    let other = Rc::new(Texture::new_pixmap(&Pixmap::new(4, 4)));
    atlas.add_region("white", &tex, 0, 0, 1, 1);
    Core::set_atlas(Rc::new(atlas));

    let batch = Rc::new(CacheBatch::new(SpriteCache::new_size(100, true)));
    Core::set_batch(batch.clone());
    batch.begin_cache();
    for i in 0..5 {
        Fill::rect(i as f32, 0.0, 1.0, 1.0);
    }
    Draw::rect_wh(&arc_core::graphics::g2d::texture_region::TextureRegion::new_texture(&other), 0.0, 0.0, 2.0, 2.0);
    Fill::rect(9.0, 9.0, 1.0, 1.0);
    let id = batch.end_cache();
    assert_eq!(id, 0);
    {
        let cache = batch.cache.borrow();
        let c = cache.get_caches().get(0);
        assert_eq!(c.texture_count, 3);
        assert_eq!(c.counts, vec![30, 6, 6]);
        assert_eq!(c.max_count, 7 * 4 * 5);
        assert_eq!(cache.get_sprites_used(), 7);
    }
    batch.begin_cache();
    assert_eq!(batch.cache.borrow_mut().reserve(10), 10);
    assert_eq!(batch.end_cache(), 1);
    assert_eq!(batch.cache.borrow().get_sprites_used(), 17);
    batch.begin_draw();
    batch.draw_cache(0);
    batch.cache.borrow_mut().draw_range(0, 2, 4);
    batch.end_draw();
    assert_eq!(batch.cache.borrow().render_calls, 6);
    batch.dispose();
}
