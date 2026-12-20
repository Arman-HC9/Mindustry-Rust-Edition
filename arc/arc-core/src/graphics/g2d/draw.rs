// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/Draw.java

//! Static drawing helpers on `Core.batch`: color, mix color, z, blending, shaders, projection and region drawing.
//!
//! Port notes: the static fields are thread-locals. The public fields `scl`, `xscl`, `yscl` are reached through
//! `Draw::scl()`/`set_scl` etc.; the Java methods `scl(float)`, `scl(float, float)` and `scl()` (which set `xscl`/`yscl`) are
//! `scl_f`, `scl_xy` and `scl_reset`. The `Draw.color(...)`/`rect(...)` overloads are suffixed by their arguments.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::batch::{Runnable, ShaderRef};
use super::fill::Fill;
use super::lines::Lines;
use super::screen_quad::ScreenQuad;
use super::sprite_batch::SPRITE_SIZE;
use super::texture_region::TextureRegion;
use crate::core::Core;
use crate::func::float_floatf::FloatFloatf;
use crate::graphics::blending::Blending;
use crate::graphics::camera::Camera;
use crate::graphics::color::{clearFloatBits, whiteFloatBits, Color};
use crate::graphics::g2d::batch::Batch;
use crate::graphics::gl::frame_buffer::FrameBuffer;
use crate::graphics::gl_class::Gl;
use crate::graphics::texture::Texture;
use crate::math::geom::position::Position;
use crate::math::geom::vec2::Vec2;
use crate::math::mat::Mat;
use crate::math::mathf::Mathf;
use crate::util::tmp::Tmp;

thread_local! {
    static SQUAD: RefCell<Option<ScreenQuad>> = const { RefCell::new(None) };
    static VERTICES: RefCell<[f32; SPRITE_SIZE as usize]> = const { RefCell::new([0.0; SPRITE_SIZE as usize]) };
    static Z_TRANSFORMER: RefCell<Option<FloatFloatf>> = const { RefCell::new(None) };
    static ACTUAL_Z: Cell<f32> = const { Cell::new(0.0) };
    static SCL: Cell<f32> = const { Cell::new(1.0) };
    static XSCL: Cell<f32> = const { Cell::new(1.0) };
    static YSCL: Cell<f32> = const { Cell::new(1.0) };
}

pub struct Draw;

impl Draw {
    // --- public static fields ---

    /// `Draw.scl`
    pub fn scl() -> f32 {
        SCL.with(|c| c.get())
    }

    /// `Draw.scl = value`
    pub fn set_scl(value: f32) {
        SCL.with(|c| c.set(value));
    }

    /// `Draw.xscl`
    pub fn xscl() -> f32 {
        XSCL.with(|c| c.get())
    }

    /// `Draw.xscl = value`
    pub fn set_xscl(value: f32) {
        XSCL.with(|c| c.set(value));
    }

    /// `Draw.yscl`
    pub fn yscl() -> f32 {
        YSCL.with(|c| c.get())
    }

    /// `Draw.yscl = value`
    pub fn set_yscl(value: f32) {
        YSCL.with(|c| c.set(value));
    }

    fn batch() -> Rc<dyn Batch> {
        Core::batch()
    }

    fn with_quad(f: impl FnOnce(&mut ScreenQuad)) {
        // (the quad is taken out while rendering: shaders may draw)
        let mut quad = SQUAD.with(|q| q.borrow_mut().take()).unwrap_or_default();
        f(&mut quad);
        SQUAD.with(|q| *q.borrow_mut() = Some(quad));
    }

    /// Blits a fullscreen quad with the given shader. (Java: `blit(Shader shader)`)
    pub fn blit(shader: &dyn crate::graphics::gl::shader::ShaderImpl) {
        shader.shader().bind();
        shader.apply();
        Self::with_quad(|q| q.render(shader.shader()));
    }

    /// Blits a fullscreen quad of a texture with the given shader. (Java: `blit(Texture texture, Shader shader)`)
    pub fn blit_texture(texture: &Texture, shader: &dyn crate::graphics::gl::shader::ShaderImpl) {
        texture.bind_unit(0);
        shader.shader().bind();
        shader.apply();
        Self::with_quad(|q| q.render(shader.shader()));
    }

    /// Blits a frame buffer with the given shader. (Java: `blit(FrameBuffer buffer, Shader shader)`)
    pub fn blit_buffer(buffer: &FrameBuffer, shader: &dyn crate::graphics::gl::shader::ShaderImpl) {
        Self::blit_texture(buffer.get_texture(), shader);
    }

    /// Sets the batch to the specified batch, flushing the previous one. (Java: `batch(Batch nextBatch)`)
    pub fn set_batch(next_batch: Rc<dyn Batch>) {
        Self::flush();
        Core::set_batch(next_batch);
    }

    /// Switches the batch for the duration of `run`. (Java: `batch(Batch nextBatch, Runnable run)`)
    pub fn batch_run(next_batch: Rc<dyn Batch>, run: impl FnOnce()) {
        let prev = Core::batch();
        prev.flush();

        Core::set_batch(next_batch.clone());

        run();

        next_batch.flush();

        Core::set_batch(prev);
    }

    /// Note that sorting is not supported in stencil operations!
    pub fn stencil(stencil: impl FnOnce(), contents: impl FnOnce()) {
        Self::begin_stencil();
        stencil();
        Self::begin_stenciled();
        contents();
        Self::end_stencil();
    }

    pub fn begin_stencil() {
        Self::flush();

        Gl::stencil_mask(0xFF);
        Gl::color_mask(false, false, false, false);
        Gl::enable(Gl::stencilTest);
        Gl::stencil_func(Gl::always, 1, 0xFF);
        Gl::stencil_mask(0xFF);
        Gl::stencil_op(Gl::replace, Gl::replace, Gl::replace);
    }

    pub fn begin_stenciled() {
        Self::flush();

        Gl::stencil_op(Gl::keep, Gl::keep, Gl::keep);
        Gl::color_mask(true, true, true, true);
        Gl::stencil_func(Gl::equal, 1, 0xFF);
    }

    pub fn end_stencil() {
        Self::flush();
        Gl::disable(Gl::stencilTest);
    }

    /// `scl(float nscl)`: sets `xscl` and `yscl`.
    pub fn scl_f(nscl: f32) {
        Self::scl_xy(nscl, nscl);
    }

    /// `scl(float nxscl, float nyscl)`
    pub fn scl_xy(nxscl: f32, nyscl: f32) {
        Self::set_xscl(nxscl);
        Self::set_yscl(nyscl);
    }

    /// `scl()`: resets `xscl` and `yscl` to 1.
    pub fn scl_reset() {
        Self::scl_xy(1.0, 1.0);
    }

    pub fn get_shader() -> Option<ShaderRef> {
        Self::batch().get_shader()
    }

    /// `shader(Shader shader)`
    pub fn shader(shader: ShaderRef) {
        Self::shader_apply(Some(shader), true);
    }

    /// `shader(Shader shader, boolean apply)`
    pub fn shader_apply(shader: Option<ShaderRef>, apply: bool) {
        Self::batch().set_shader_apply(shader, apply);
    }

    /// `shader()`: back to the default shader.
    pub fn shader_reset() {
        Self::batch().set_shader(None);
    }

    pub fn sort(sort: bool) {
        Self::batch().set_sort(sort);
    }

    /// `zTransform(FloatFloatf f)`
    pub fn z_transform(f: Option<FloatFloatf>) {
        Z_TRANSFORMER.with(|z| *z.borrow_mut() = f);
    }

    /// `zTransform()`
    pub fn z_transform_reset() {
        Self::z_transform(None);
    }

    /// `z()`
    pub fn get_z() -> f32 {
        ACTUAL_Z.with(|z| z.get())
    }

    /// `z(float z)`
    pub fn z(z: f32) {
        ACTUAL_Z.with(|a| a.set(z));
        let transformer = Z_TRANSFORMER.with(|t| t.borrow().clone());
        let z = match transformer {
            None => z,
            Some(f) => f(z),
        };
        Self::batch().z(z);
    }

    pub fn get_color_alpha() -> f32 {
        let abgr = Color::float_to_int_color(Self::batch().get_packed_color());
        ((abgr as u32 & 0xff000000) >> 24) as f32 / 255.0
    }

    pub fn get_color_packed() -> f32 {
        Self::batch().get_packed_color()
    }

    pub fn get_mix_color_packed() -> f32 {
        Self::batch().get_packed_mix_color()
    }

    /// `getColor()`: a temporary color.
    pub fn get_color() -> Color {
        let mut c = Color::new();
        c.set_abgr8888(Self::batch().get_packed_color());
        c
    }

    /// `getMixColor()`: a temporary color.
    pub fn get_mix_color() -> Color {
        let mut c = Color::new();
        c.set_abgr8888(Self::batch().get_packed_mix_color());
        c
    }

    /// `mixcol(Color color, float a)`
    pub fn mixcol_a(color: &Color, a: f32) {
        Self::batch().set_packed_mix_color(Color::to_float_bits_f(color.r, color.g, color.b, Mathf::clamp01(a)));
    }

    /// `mixcol(Color a, Color b, float prog)`
    pub fn mixcol_lerp(a: &Color, b: &Color, prog: f32) {
        let bits = Tmp::c1().set_color(a).lerp(b, prog).to_float_bits();
        Self::batch().set_packed_mix_color(bits);
    }

    /// `mixcol()`
    pub fn mixcol() {
        Self::batch().set_packed_mix_color(clearFloatBits());
    }

    /// `mixcol(float color)`
    pub fn mixcol_packed(color: f32) {
        Self::batch().set_packed_mix_color(color);
    }

    /// `tint(Color a, Color b, float s)`
    pub fn tint_lerp(a: &Color, b: &Color, s: f32) {
        Tmp::c1().set_color(a).lerp(b, s);
        let alpha = Self::get_color_alpha();
        Tmp::c1().a = alpha;
        let c = *Tmp::c1();
        Self::color_c(&c);
    }

    /// `tint(Color color)`
    pub fn tint(color: &Color) {
        let alpha = Self::get_color_alpha();
        Self::batch().set_packed_color(Color::to_float_bits_f(color.r, color.g, color.b, alpha));
    }

    pub fn color_mul(color: &Color, mul: f32) {
        Self::color_rgba(color.r * mul, color.g * mul, color.b * mul, 1.0);
    }

    /// `color(Color color)`
    pub fn color_c(color: &Color) {
        Self::batch().set_packed_color(color.to_float_bits());
    }

    /// `color(Color color, float alpha)`
    pub fn color_ca(color: &Color, alpha: f32) {
        Self::batch().set_packed_color(Color::to_float_bits_f(color.r, color.g, color.b, Mathf::clamp01(alpha)));
    }

    /// `color(int color)`
    pub fn color_int(color: i32) {
        let bits = Tmp::c1().set_rgba8888(color).to_float_bits();
        Self::batch().set_packed_color(bits);
    }

    /// `color(float color)`
    pub fn color_packed(color: f32) {
        Self::batch().set_packed_color(color);
    }

    /// Automatically mixes colors. (Java: `color(Color a, Color b, Color c, float progress)`)
    pub fn color_3(a: &Color, b: &Color, c: &Color, progress: f32) {
        let carr = [*a, *b, *c];
        Tmp::c1().lerp_colors(&carr, progress);
        let col = *Tmp::c1();
        Self::color_c(&col);
    }

    /// Automatically mixes colors. (Java: `color(Color a, Color b, float s)`)
    pub fn color_lerp(a: &Color, b: &Color, s: f32) {
        let bits = Tmp::c1().set_color(a).lerp(b, s).to_float_bits();
        Self::batch().set_packed_color(bits);
    }

    /// `color()`: white.
    pub fn color() {
        Self::batch().set_packed_color(whiteFloatBits());
    }

    /// `color(float r, float g, float b)`
    pub fn color_rgb(r: f32, g: f32, b: f32) {
        Self::batch().set_packed_color(Color::to_float_bits_f(r, g, b, 1.0));
    }

    /// `color(float r, float g, float b, float a)`
    pub fn color_rgba(r: f32, g: f32, b: f32, a: f32) {
        Self::batch().set_packed_color(Color::to_float_bits_f(r, g, b, Mathf::clamp01(a)));
    }

    /// Lightness color.
    pub fn colorl(l: f32) {
        Self::color_rgb(l, l, l);
    }

    /// Lightness color.
    pub fn colorl_a(l: f32, a: f32) {
        Self::color_rgba(l, l, l, a);
    }

    pub fn blend(blending: Blending) {
        Self::batch().set_blending(blending);
    }

    /// `blend()`: normal blending.
    pub fn blend_reset() {
        Self::blend(Blending::normal);
    }

    pub fn get_blend() -> Blending {
        Self::batch().get_blending()
    }

    pub fn reset() {
        Self::color();
        Self::mixcol();
        Self::scl_xy(1.0, 1.0);
        Lines::stroke(1.0);
    }

    pub fn alpha(alpha: f32) {
        let b = Self::batch();
        let abgr = Color::float_to_int_color(b.get_packed_color());
        let raw_alpha = (Mathf::clamp01(alpha) * 255.0) as i32;
        b.set_packed_color(Color::int_to_float_color((abgr & 0x00ffffff) | (raw_alpha << 24)));
    }

    /// `fbo(FrameBuffer buffer, int worldWidth, int worldHeight, int tilesize)`
    pub fn fbo_buffer(buffer: &FrameBuffer, world_width: i32, world_height: i32, tilesize: i32) {
        Self::fbo(buffer.get_texture(), world_width, world_height, tilesize);
    }

    /// `fbo(Texture texture, int worldWidth, int worldHeight, int tilesize)`
    pub fn fbo(texture: &Rc<Texture>, world_width: i32, world_height: i32, tilesize: i32) {
        Self::fbo_offset(texture, world_width, world_height, tilesize, 0.0);
    }

    /// `fbo(Texture texture, int worldWidth, int worldHeight, int tilesize, float offset)`
    pub fn fbo_offset(texture: &Rc<Texture>, world_width: i32, world_height: i32, tilesize: i32, offset: f32) {
        let ww = (world_width * tilesize) as f32;
        let wh = (world_height * tilesize) as f32;
        let camera: &Camera = Core::camera();
        let (cx, cy, cw, ch) = (camera.position.x, camera.position.y, camera.width, camera.height);
        let x = cx + offset;
        let y = cy + offset;
        let u = (x - cw / 2.0) / ww;
        let v = (y - ch / 2.0) / wh;
        let u2 = (x + cw / 2.0) / ww;
        let v2 = (y + ch / 2.0) / wh;

        Tmp::tr1().set_texture(texture);
        Tmp::tr1().set_uv(u, v2, u2, v);

        let tr = Tmp::tr1().clone();
        Self::rect_wh(&tr, cx, cy, cw, ch);
    }

    /// `draw(float z, Runnable run)`
    pub fn draw(z: f32, run: Runnable) {
        Self::z(z);
        Self::batch().draw_run(run);
    }

    /// `drawRange(float z, Runnable begin, Runnable end)`
    pub fn draw_range(z: f32, begin: Runnable, end: Runnable) {
        Self::draw_range_by(z, 0.001, begin, end);
    }

    /// `drawRange(float z, float range, Runnable begin, Runnable end)`
    pub fn draw_range_by(z: f32, range: f32, begin: Runnable, end: Runnable) {
        Self::draw(z - range, begin);
        Self::draw(z + range, end);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn quad(
        region: &TextureRegion,
        x1: f32,
        y1: f32,
        c1: f32,
        x2: f32,
        y2: f32,
        c2: f32,
        x3: f32,
        y3: f32,
        c3: f32,
        x4: f32,
        y4: f32,
        c4: f32,
    ) {
        let mcolor = Self::batch().get_packed_mix_color();
        let u = region.u;
        let v = region.v2;
        let u2 = region.u2;
        let v2 = region.v;
        let vertices = [
            x1, y1, c1, u, v, mcolor, //
            x2, y2, c2, u, v2, mcolor, //
            x3, y3, c3, u2, v2, mcolor, //
            x4, y4, c4, u2, v, mcolor,
        ];
        VERTICES.with(|v| *v.borrow_mut() = vertices);
        Self::vert_region(region, &vertices);
    }

    fn vert_region(region: &TextureRegion, vertices: &[f32]) {
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        Self::vert(&texture, vertices, 0, vertices.len() as i32);
    }

    /// `rect()`: a rectangle covering the camera.
    pub fn rect() {
        let camera = Core::camera();
        let (x, y, w, h) = (camera.position.x, camera.position.y, camera.width, camera.height);
        Fill::rect(x, y, w, h);
    }

    /// `rect(String region, float x, float y, float w, float h)`
    pub fn rect_name_wh(region: &str, x: f32, y: f32, w: f32, h: f32) {
        let r = Core::atlas().find(region);
        Self::rect_wh(&r, x, y, w, h);
    }

    /// `rect(TextureRegion region, float x, float y, float w, float h)`
    pub fn rect_wh(region: &TextureRegion, x: f32, y: f32, w: f32, h: f32) {
        Self::batch().draw_region(region, x - w / 2.0, y - h / 2.0, 0.0, 0.0, w, h, 0.0);
    }

    /// `rect(TextureRegion region, float x, float y)`
    pub fn rect_region(region: &TextureRegion, x: f32, y: f32) {
        Self::rect_wh(region, x, y, region.width as f32 * region.scl() * Self::xscl(), region.height as f32 * region.scl() * Self::yscl());
    }

    /// `rect(String region, float x, float y)`
    pub fn rect_name(region: &str, x: f32, y: f32) {
        let r = Core::atlas().find(region);
        Self::rect_region(&r, x, y);
    }

    /// `rect(TextureRegion region, float x, float y, float w, float h, float originX, float originY, float rotation)`
    #[allow(clippy::too_many_arguments)]
    pub fn rect_origin(region: &TextureRegion, x: f32, y: f32, w: f32, h: f32, origin_x: f32, origin_y: f32, rotation: f32) {
        Self::batch().draw_region(region, x - w / 2.0, y - h / 2.0, origin_x, origin_y, w, h, rotation);
    }

    /// `rect(String region, float x, float y, float w, float h, float originX, float originY, float rotation)`
    #[allow(clippy::too_many_arguments)]
    pub fn rect_name_origin(region: &str, x: f32, y: f32, w: f32, h: f32, origin_x: f32, origin_y: f32, rotation: f32) {
        let r = Core::atlas().find(region);
        Self::batch().draw_region(&r, x - w / 2.0, y - h / 2.0, origin_x, origin_y, w, h, rotation);
    }

    /// `rect(TextureRegion region, float x, float y, float w, float h, float rotation)`
    pub fn rect_rot_wh(region: &TextureRegion, x: f32, y: f32, w: f32, h: f32, rotation: f32) {
        Self::rect_origin(region, x, y, w, h, w / 2.0, h / 2.0, rotation);
    }

    /// `rect(String region, float x, float y, float w, float h, float rotation)`
    pub fn rect_name_rot_wh(region: &str, x: f32, y: f32, w: f32, h: f32, rotation: f32) {
        let r = Core::atlas().find(region);
        Self::rect_origin(&r, x, y, w, h, w / 2.0, h / 2.0, rotation);
    }

    /// `rect(TextureRegion region, Position pos, float w, float h)`
    pub fn rect_pos_wh(region: &TextureRegion, pos: &dyn Position, w: f32, h: f32) {
        Self::rect_wh(region, pos.get_x(), pos.get_y(), w, h);
    }

    /// `rect(TextureRegion region, Position pos, float w, float h, float rotation)`
    pub fn rect_pos_rot_wh(region: &TextureRegion, pos: &dyn Position, w: f32, h: f32, rotation: f32) {
        Self::rect_rot_wh(region, pos.get_x(), pos.get_y(), w, h, rotation);
    }

    /// `rect(TextureRegion region, Position pos, float rotation)`
    pub fn rect_pos_rot(region: &TextureRegion, pos: &dyn Position, rotation: f32) {
        Self::rect_rot(region, pos.get_x(), pos.get_y(), rotation);
    }

    /// `rect(TextureRegion region, float x, float y, float rotation)`
    pub fn rect_rot(region: &TextureRegion, x: f32, y: f32, rotation: f32) {
        Self::rect_rot_wh(region, x, y, region.width as f32 * region.scl() * Self::xscl(), region.height as f32 * region.scl() * Self::yscl(), rotation);
    }

    /// `rect(String region, float x, float y, float rotation)`
    pub fn rect_name_rot(region: &str, x: f32, y: f32, rotation: f32) {
        let r = Core::atlas().find(region);
        Self::rect_rot(&r, x, y, rotation);
    }

    pub fn vert(texture: &Rc<Texture>, vertices: &[f32], offset: i32, length: i32) {
        Self::batch().draw_vertices(texture, vertices, offset, length);
    }

    pub fn flush() {
        if Core::has_batch() {
            Self::batch().flush();
        }
    }

    pub fn discard() {
        Self::batch().discard();
    }

    /// `proj(float x, float y, float w, float h)`
    pub fn proj_ortho(x: f32, y: f32, w: f32, h: f32) {
        Self::flush();
        Self::batch().get_projection().set_ortho(x, y, w, h);
    }

    /// `proj(Camera proj)`
    pub fn proj_camera(proj: &Camera) {
        Self::proj_set(&proj.mat);
    }

    /// `proj(Mat proj)`
    pub fn proj_set(proj: &Mat) {
        Self::batch().set_projection(proj);
    }

    /// `proj()`: a copy of the projection matrix (Java returns the live matrix: modify it through `proj_set`).
    pub fn proj() -> Mat {
        *Self::batch().get_projection()
    }

    /// `trans(Mat trans)`
    pub fn trans_set(trans: &Mat) {
        Self::batch().set_transform(trans);
    }

    /// `trans()`: a copy of the transform matrix (Java returns the live matrix: modify it through `trans_set`).
    pub fn trans() -> Mat {
        *Self::batch().get_transform()
    }

    /// `wrap(Texture texture)`: a temporary region (`Tmp.tr2`) covering the texture.
    pub fn wrap(texture: &Rc<Texture>) -> TextureRegion {
        Tmp::tr2().set_texture(texture);
        Tmp::tr2().clone()
    }

    /// `rectv(TextureRegion region, float x, float y, float width, float height, Cons<Vec2> tweaker)`
    pub fn rectv(region: &TextureRegion, x: f32, y: f32, width: f32, height: f32, tweaker: &dyn Fn(&mut Vec2)) {
        Self::rectv_rot(region, x, y, width, height, 0.0, tweaker);
    }

    /// `rectv(TextureRegion region, float x, float y, float width, float height, float rotation, Cons<Vec2> tweaker)`
    pub fn rectv_rot(region: &TextureRegion, x: f32, y: f32, width: f32, height: f32, rotation: f32, tweaker: &dyn Fn(&mut Vec2)) {
        Self::rectv_origin(region, x, y, width, height, width / 2.0, height / 2.0, rotation, tweaker);
    }

    /// `rectv(TextureRegion region, float x, float y, float width, float height, float originX, float originY, float rotation, Cons<Vec2> tweaker)`
    #[allow(clippy::too_many_arguments)]
    pub fn rectv_origin(
        region: &TextureRegion,
        mut x: f32,
        mut y: f32,
        width: f32,
        height: f32,
        origin_x: f32,
        origin_y: f32,
        rotation: f32,
        tweaker: &dyn Fn(&mut Vec2),
    ) {
        x -= width / 2.0;
        y -= height / 2.0;

        //bottom left and top right corner points relative to origin
        let world_origin_x = x + origin_x;
        let world_origin_y = y + origin_y;
        let fx = -origin_x;
        let fy = -origin_y;
        let fx2 = width - origin_x;
        let fy2 = height - origin_y;

        // rotate
        let cos = Mathf::cos_deg(rotation);
        let sin = Mathf::sin_deg(rotation);

        let mut x1 = cos * fx - sin * fy + world_origin_x;
        let mut y1 = sin * fx + cos * fy + world_origin_y;
        let mut x2 = cos * fx - sin * fy2 + world_origin_x;
        let mut y2 = sin * fx + cos * fy2 + world_origin_y;
        let mut x3 = cos * fx2 - sin * fy2 + world_origin_x;
        let mut y3 = sin * fx2 + cos * fy2 + world_origin_y;
        let mut x4 = x1 + (x3 - x2);
        let mut y4 = y3 - (y2 - y1);

        let tweak = |px: &mut f32, py: &mut f32| {
            let mut v = *Tmp::v1().set_xy(*px, *py);
            tweaker(&mut v);
            Tmp::v1().set_xy(v.x, v.y);
            *px = v.x;
            *py = v.y;
        };
        tweak(&mut x1, &mut y1);
        tweak(&mut x2, &mut y2);
        tweak(&mut x3, &mut y3);
        tweak(&mut x4, &mut y4);

        let u = region.u;
        let v = region.v2;
        let u2 = region.u2;
        let v2 = region.v;

        let b = Self::batch();
        let color = b.get_packed_color();
        let mix_color = b.get_packed_mix_color();

        let vertices = [
            x1, y1, color, u, v, mix_color, //
            x2, y2, color, u, v2, mix_color, //
            x3, y3, color, u2, v2, mix_color, //
            x4, y4, color, u2, v, mix_color,
        ];
        VERTICES.with(|vs| *vs.borrow_mut() = vertices);
        Self::vert_region(region, &vertices);
    }
}
