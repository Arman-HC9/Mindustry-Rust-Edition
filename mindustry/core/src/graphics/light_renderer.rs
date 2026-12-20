// port of: Mindustry-160.8/core/src/mindustry/graphics/LightRenderer.java

//! Renders overlay lights. Client only.

use std::cell::RefCell;

use arc_core::core::Core;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::graphics::gl_class::Gl;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;

use crate::graphics::shaders::Shaders;
use crate::vars::Vars;

const SCALING: i32 = 4;

/// `LightRenderer.CircleLight`
#[derive(Clone, Copy, Default)]
struct CircleLight {
    x: f32,
    y: f32,
    color: f32,
    radius: f32,
}

impl CircleLight {
    fn set(&mut self, x: f32, y: f32, color: f32, radius: f32) {
        self.x = x;
        self.y = y;
        self.color = color;
        self.radius = radius;
    }
}

/// `LightRenderer`
pub struct LightRenderer {
    vertices: RefCell<[f32; 24]>,
    buffer: RefCell<FrameBuffer>,
    lights: RefCell<Vec<Box<dyn FnOnce(&LightRenderer)>>>,
    circles: RefCell<Vec<CircleLight>>,
    circle_index: RefCell<usize>,
    circle_region: RefCell<Option<TextureRegion>>,
}

impl LightRenderer {
    pub fn new() -> LightRenderer {
        LightRenderer {
            vertices: RefCell::new([0.0; 24]),
            buffer: RefCell::new(FrameBuffer::new()),
            lights: RefCell::new(Vec::new()),
            circles: RefCell::new(Vec::new()),
            circle_index: RefCell::new(0),
            circle_region: RefCell::new(None),
        }
    }

    /// `add(Runnable run)`
    pub fn add(&self, run: impl FnOnce() + 'static) {
        if !self.enabled() {
            return;
        }

        self.lights.borrow_mut().push(Box::new(move |_| run()));
    }

    /// `add(float x, float y, float radius, Color color, float opacity)`
    pub fn add_circle(&self, x: f32, y: f32, radius: f32, color: &Color, opacity: f32) {
        if !self.enabled() || radius <= 0.0 {
            return;
        }

        // TODO: clipping.

        let res = Color::to_float_bits_f(color.r, color.g, color.b, opacity);

        let mut idx = self.circle_index.borrow_mut();
        let mut circles = self.circles.borrow_mut();
        if circles.len() <= *idx {
            circles.push(CircleLight::default());
        }

        // pool circles to prevent runaway GC usage from lambda capturing
        circles[*idx].set(x, y, res, radius);

        *idx += 1;
    }

    /// `add(float x, float y, TextureRegion region, Color color, float opacity)`
    pub fn add_region(&self, x: f32, y: f32, region: &TextureRegion, color: &Color, opacity: f32) {
        self.add_region_rot(x, y, region, 0.0, color, opacity);
    }

    /// `add(float x, float y, TextureRegion region, float rotation, Color color, float opacity)`
    pub fn add_region_rot(&self, x: f32, y: f32, region: &TextureRegion, rotation: f32, color: &Color, opacity: f32) {
        if !self.enabled() {
            return;
        }

        let res = color.to_float_bits();
        let (xscl, yscl) = (Draw::xscl(), Draw::yscl());
        let region = region.clone();

        self.add(move || {
            Draw::color_packed(res);
            Draw::alpha(opacity);
            Draw::scl_xy(xscl, yscl);
            Draw::rect_rot(&region, x, y, rotation);
            Draw::scl_reset();
        });
    }

    /// `line(float x, float y, float x2, float y2, float stroke, Color tint, float alpha)`
    pub fn line(&self, x: f32, y: f32, x2: f32, y2: f32, stroke: f32, tint: &Color, alpha: f32) {
        if !self.enabled() {
            return;
        }

        let tint = *tint;
        self.lights.borrow_mut().push(Box::new(move |me| {
            Draw::color_ca(&tint, alpha);

            let rot = Mathf::angle_exact(x2 - x, y2 - y);

            let ledge = Core::atlas().find("circle-end");
            let lmid = Core::atlas().find("circle-mid");

            let color = Draw::get_color_packed();

            let mut u = lmid.u;
            let mut v = lmid.v2;
            let mut u2 = lmid.u2;
            let mut v2 = lmid.v;

            let mut tmp = Vec2::default();
            tmp.trns_exact(rot + 90.0, stroke);
            let v1 = tmp;

            let (lx1, ly1) = (x - v1.x, y - v1.y);
            let (lx2, ly2) = (x + v1.x, y + v1.y);
            let (lx3, ly3) = (x2 + v1.x, y2 + v1.y);
            let (lx4, ly4) = (x2 - v1.x, y2 - v1.y);

            let mut vertices = me.vertices.borrow_mut();
            let set = |vs: &mut [f32; 24], quad: [(f32, f32, f32, f32); 4]| {
                for (i, (px, py, pu, pv)) in quad.iter().enumerate() {
                    vs[i * 6] = *px;
                    vs[i * 6 + 1] = *py;
                    vs[i * 6 + 2] = color;
                    vs[i * 6 + 3] = *pu;
                    vs[i * 6 + 4] = *pv;
                    vs[i * 6 + 5] = 0.0;
                }
            };

            set(&mut vertices, [(lx1, ly1, u, v), (lx2, ly2, u, v2), (lx3, ly3, u2, v2), (lx4, ly4, u2, v)]);
            Draw::vert(ledge.texture.as_ref().unwrap(), &*vertices, 0, 24);

            let mut tmp2 = Vec2::default();
            tmp2.trns_exact(rot, stroke);
            let v3 = tmp2;

            u = ledge.u;
            v = ledge.v2;
            u2 = ledge.u2;
            v2 = ledge.v;

            set(&mut vertices, [(lx4, ly4, u, v), (lx3, ly3, u, v2), (lx3 + v3.x, ly3 + v3.y, u2, v2), (lx4 + v3.x, ly4 + v3.y, u2, v)]);
            Draw::vert(ledge.texture.as_ref().unwrap(), &*vertices, 0, 24);

            set(&mut vertices, [(lx2, ly2, u, v), (lx1, ly1, u, v2), (lx1 - v3.x, ly1 - v3.y, u2, v2), (lx2 - v3.x, ly2 - v3.y, u2, v)]);
            Draw::vert(ledge.texture.as_ref().unwrap(), &*vertices, 0, 24);
        }));
    }

    /// `enabled()`
    pub fn enabled(&self) -> bool {
        let state = Vars::state();
        state.rules.lighting && state.rules.ambient_light.a > 0.0001 && Vars::renderer().draw_light.get()
    }

    /// `draw()`
    pub fn draw(&self) {
        if !Vars::enable_light() {
            self.lights.borrow_mut().clear();
            *self.circle_index.borrow_mut() = 0;
            return;
        }

        if self.circle_region.borrow().is_none() {
            *self.circle_region.borrow_mut() = Some(Core::atlas().find("circle-shadow"));
        }

        self.buffer.borrow_mut().resize(Core::graphics().get_width() / SCALING, Core::graphics().get_height() / SCALING);

        Draw::color();
        self.buffer.borrow_mut().begin_clear(&Color::clear);
        Draw::sort(false);
        Gl::blend_equation_separate(Gl::funcAdd, Gl::max);
        // apparently necessary
        Blending::normal.apply();

        let lights = std::mem::take(&mut *self.lights.borrow_mut());
        for run in lights {
            run(self);
        }

        let n = *self.circle_index.borrow();
        let circles: Vec<CircleLight> = self.circles.borrow()[..n].to_vec();
        let region = self.circle_region.borrow().clone().unwrap();
        for cir in circles {
            Draw::color_packed(cir.color);
            Draw::rect_wh(&region, cir.x, cir.y, cir.radius * 2.0, cir.radius * 2.0);
        }

        Draw::reset();
        Draw::sort(true);
        self.buffer.borrow_mut().end();
        Gl::blend_equation_separate(Gl::funcAdd, Gl::funcAdd);

        Draw::color();
        Shaders::light().ambient.set(Vars::state().rules.ambient_light);
        self.buffer.borrow().blit(&*Shaders::light());

        self.lights.borrow_mut().clear();
        *self.circle_index.borrow_mut() = 0;
    }
}

impl Default for LightRenderer {
    fn default() -> Self {
        Self::new()
    }
}
