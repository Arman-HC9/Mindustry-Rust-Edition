// port of: Mindustry-160.8/core/src/mindustry/graphics/Pixelator.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::graphics::texture::TextureFilter;
use arc_core::math::mathf::Mathf;

use crate::graphics::layer::Layer;
use crate::graphics::shaders::Shaders;
use crate::vars::Vars;

struct PixelatorState {
    buffer: RefCell<FrameBuffer>,
    px: Cell<f32>,
    py: Cell<f32>,
    pre: Cell<f32>,
}

/// `Pixelator`
pub struct Pixelator {
    s: Rc<PixelatorState>,
}

impl Pixelator {
    pub fn new() -> Pixelator {
        let buffer = FrameBuffer::new();
        buffer.get_texture().set_filter_min_mag(TextureFilter::nearest, TextureFilter::nearest);
        Pixelator { s: Rc::new(PixelatorState { buffer: RefCell::new(buffer), px: Cell::new(0.0), py: Cell::new(0.0), pre: Cell::new(0.0) }) }
    }

    /// `drawPixelate()`
    pub fn draw_pixelate(&self) {
        let renderer = Vars::renderer();
        self.s.pre.set(renderer.get_scale());
        let mut scale = renderer.get_scale();
        scale = (scale as i32) as f32;
        renderer.set_scale(scale);

        let camera = Core::camera();
        camera.width = (camera.width as i32) as f32;
        camera.height = (camera.height as i32) as f32;

        self.s.px.set(camera.position.x);
        self.s.py.set(camera.position.y);
        let (px, py) = (self.s.px.get(), self.s.py.get());
        camera.position.set_xy((px as i32) as f32 + if (camera.width as i32) % 2 == 0 { 0.0 } else { 0.5 }, (py as i32) as f32 + if (camera.height as i32) % 2 == 0 { 0.0 } else { 0.5 });

        let mut w = camera.width as i32;
        let mut h = camera.height as i32;

        if renderer.is_cutscene() {
            w = (camera.width * renderer.land_scale() / renderer.get_scale()) as i32;
            h = (camera.height * renderer.land_scale() / renderer.get_scale()) as i32;
        }

        w = Mathf::clamp_int(w, 2, Core::graphics().get_width());
        h = Mathf::clamp_int(h, 2, Core::graphics().get_height());

        self.s.buffer.borrow_mut().resize(w, h);
        self.s.buffer.borrow_mut().begin_clear(&Color::clear);

        renderer.draw();
    }

    /// `register()`
    pub fn register(&self) {
        let this = self.s.clone();
        Draw::draw(Layer::end, Rc::new(move || {
            this.buffer.borrow_mut().end();
            Blending::disabled.apply();
            this.buffer.borrow().blit(&*Shaders::screenspace());

            Core::camera().position.set_xy(this.px.get(), this.py.get());
            Vars::renderer().set_scale(this.pre.get());
        }));
    }

    /// `enabled()`
    pub fn enabled(&self) -> bool {
        Vars::renderer().pixelate.get()
    }

    /// `dispose()`
    pub fn dispose(&self) {
        self.s.buffer.borrow_mut().dispose();
    }
}

impl Default for Pixelator {
    fn default() -> Self {
        Self::new()
    }
}
