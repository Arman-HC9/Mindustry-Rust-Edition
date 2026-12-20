// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/Fill.java

//! Static helpers that draw filled shapes on `Core.batch`, using the atlas' "white" and "circle" regions.
//!
//! Port notes: the Java overloads are suffixed by their arguments (`quad_c` for per-vertex colors, `quad_region`,
//! `quad_texture`, `poly_seq`, `poly_sides`…).

use std::cell::RefCell;
use std::rc::Rc;

use super::draw::Draw;
use super::texture_region::TextureRegion;
use crate::core::Core;
use crate::graphics::color::{clearFloatBits, Color};
use crate::graphics::texture::Texture;
use crate::math::angles::Angles;
use crate::math::geom::circle::Circle;
use crate::math::geom::polygon::Polygon;
use crate::math::geom::rect::Rect;
use crate::math::mathf::Mathf;
use crate::struct_::float_seq::FloatSeq;

thread_local! {
    static CIRCLE_REGION: RefCell<Option<TextureRegion>> = const { RefCell::new(None) };
    static POLY_FLOATS: RefCell<FloatSeq> = RefCell::new(FloatSeq::new());
}

pub struct Fill;

impl Fill {
    /// `quad(float x1, float y1, float x2, float y2, float x3, float y3, float x4, float y4)`
    #[allow(clippy::too_many_arguments)]
    pub fn quad(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, x4: f32, y4: f32) {
        let color = Core::batch().get_packed_color();
        Self::quad_c(x1, y1, color, x2, y2, color, x3, y3, color, x4, y4, color);
    }

    /// `quad(float x1, float y1, float c1, ..., float x4, float y4, float c4)`
    #[allow(clippy::too_many_arguments)]
    pub fn quad_c(x1: f32, y1: f32, c1: f32, x2: f32, y2: f32, c2: f32, x3: f32, y3: f32, c3: f32, x4: f32, y4: f32, c4: f32) {
        let region = Core::atlas().white();
        let mcolor = Core::batch().get_packed_mix_color();
        let u = region.u;
        let v = region.v;
        let vertices = [
            x1, y1, c1, u, v, mcolor, //
            x2, y2, c2, u, v, mcolor, //
            x3, y3, c3, u, v, mcolor, //
            x4, y4, c4, u, v, mcolor,
        ];
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        Draw::vert(&texture, &vertices, 0, vertices.len() as i32);
    }

    /// `quad(TextureRegion region, float x1, float y1, ..., float x4, float y4)`
    #[allow(clippy::too_many_arguments)]
    pub fn quad_region(region: &TextureRegion, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, x4: f32, y4: f32) {
        let color = Core::batch().get_packed_color();
        Self::quad_region_c(region, x1, y1, color, x2, y2, color, x3, y3, color, x4, y4, color);
    }

    /// `quad(TextureRegion region, float x1, float y1, float c1, ..., float x4, float y4, float c4)`
    #[allow(clippy::too_many_arguments)]
    pub fn quad_region_c(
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
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        Self::quad_texture(
            &texture, x1, y1, c1, region.u, region.v, x2, y2, c2, region.u, region.v2, x3, y3, c3, region.u2, region.v2, x4, y4, c4, region.u2,
            region.v,
        );
    }

    /// `quad(Texture texture, float x1, float y1, float c1, float u1, float v1, ...)`
    #[allow(clippy::too_many_arguments)]
    pub fn quad_texture(
        texture: &Rc<Texture>,
        x1: f32,
        y1: f32,
        c1: f32,
        u1: f32,
        v1: f32,
        x2: f32,
        y2: f32,
        c2: f32,
        u2: f32,
        v2: f32,
        x3: f32,
        y3: f32,
        c3: f32,
        u3: f32,
        v3: f32,
        x4: f32,
        y4: f32,
        c4: f32,
        u4: f32,
        v4: f32,
    ) {
        let mcolor = Core::batch().get_packed_mix_color();
        let vertices = [
            x1, y1, c1, u1, v1, mcolor, //
            x2, y2, c2, u2, v2, mcolor, //
            x3, y3, c3, u3, v3, mcolor, //
            x4, y4, c4, u4, v4, mcolor,
        ];
        Draw::vert(texture, &vertices, 0, vertices.len() as i32);
    }

    pub fn tri(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) {
        Self::quad(x1, y1, x2, y2, x3, y3, x3, y3);
    }

    /// Draws a drop shadow (bottom left corner and size).
    pub fn drop_shadow_rect(x: f32, y: f32, width: f32, height: f32, blur: f32, opacity: f32) {
        Self::drop_shadow(x + width / 2.0, y + height / 2.0, width, height, blur, opacity);
    }

    /// Draws a drop shadow (center and size).
    pub fn drop_shadow(x: f32, y: f32, width: f32, height: f32, blur: f32, opacity: f32) {
        let edge = clearFloatBits();
        let center = Color::to_float_bits_f(0.0, 0.0, 0.0, opacity);

        let inside = blur / 2.0;
        let outside = blur;

        let x1 = x - (width / 2.0 - inside).max(0.0);
        let y1 = y - (height / 2.0 - inside).max(0.0);
        let x2 = x + (width / 2.0 - inside).max(0.0);
        let y2 = y + (height / 2.0 - inside).max(0.0);
        let bx1 = x1 - outside;
        let by1 = y1 - outside;
        let bx2 = x2 + outside;
        let by2 = y2 + outside;

        //center
        Self::quad_c(x1, y1, center, x2, y1, center, x2, y2, center, x1, y2, center);

        //bottom
        Self::quad_c(x1, y1, center, bx1, by1, edge, bx2, by1, edge, x2, y1, center);

        //right
        Self::quad_c(x2, y1, center, bx2, by1, edge, bx2, by2, edge, x2, y2, center);

        //top
        Self::quad_c(x1, y2, center, bx1, by2, edge, bx2, by2, edge, x2, y2, center);

        //left
        Self::quad_c(x1, y1, center, bx1, by1, edge, bx1, by2, edge, x1, y2, center);
    }

    /// `light(float x, float y, int sides, float radius, Color center, Color edge)`
    pub fn light(x: f32, y: f32, sides: i32, radius: f32, center: &Color, edge: &Color) {
        Self::light_rot(x, y, sides, radius, 0.0, center, edge);
    }

    /// `light(float x, float y, int sides, float radius, float rotation, Color center, Color edge)`
    #[allow(clippy::too_many_arguments)]
    pub fn light_rot(x: f32, y: f32, sides: i32, radius: f32, rotation: f32, center: &Color, edge: &Color) {
        let centerf = center.to_float_bits();
        let edgef = edge.to_float_bits();
        let sides = Mathf::ceil(sides as f32 / 2.0) * 2;
        let space = 360.0 / sides as f32;

        let mut i = 0;
        while i < sides {
            let fi = i as f32;
            let px = Angles::trnsx(space * fi + rotation, radius);
            let py = Angles::trnsy(space * fi + rotation, radius);
            let px2 = Angles::trnsx(space * (fi + 1.0) + rotation, radius);
            let py2 = Angles::trnsy(space * (fi + 1.0) + rotation, radius);
            let px3 = Angles::trnsx(space * (fi + 2.0) + rotation, radius);
            let py3 = Angles::trnsy(space * (fi + 2.0) + rotation, radius);
            Self::quad_c(x, y, centerf, x + px, y + py, edgef, x + px2, y + py2, edgef, x + px3, y + py3, edgef);
            i += 2;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn light_inner(x: f32, y: f32, sides: i32, inner_radius: f32, radius: f32, rotation: f32, center: &Color, edge: &Color) {
        let centerf = center.to_float_bits();
        let edgef = edge.to_float_bits();
        let space = 360.0 / sides as f32;

        for i in 0..sides {
            let fi = i as f32;
            let px = Angles::trnsx(space * fi + rotation, radius);
            let py = Angles::trnsy(space * fi + rotation, radius);
            let px2 = Angles::trnsx(space * (fi + 1.0) + rotation, radius);
            let py2 = Angles::trnsy(space * (fi + 1.0) + rotation, radius);

            Self::quad_c(
                x + Angles::trnsx(space * fi + rotation, inner_radius),
                y + Angles::trnsy(space * fi + rotation, inner_radius),
                centerf,
                x + px,
                y + py,
                edgef,
                x + px2,
                y + py2,
                edgef,
                x + Angles::trnsx(space * (fi + 1.0) + rotation, inner_radius),
                y + Angles::trnsy(space * (fi + 1.0) + rotation, inner_radius),
                centerf,
            );
        }
    }

    pub fn poly_begin() {
        POLY_FLOATS.with(|p| p.borrow_mut().clear());
    }

    pub fn poly_point(x: f32, y: f32) {
        POLY_FLOATS.with(|p| p.borrow_mut().add2(x, y));
    }

    pub fn poly_end() {
        let (items, size) = POLY_FLOATS.with(|p| {
            let p = p.borrow();
            (p.items.clone(), p.size)
        });
        Self::poly_array(&items, size);
    }

    /// `poly(Polygon p)`
    pub fn poly_polygon(p: &Polygon) {
        let v = p.get_transformed_vertices().clone();
        Self::poly_array(&v, v.len() as i32);
    }

    /// `poly(FloatSeq vertices)`
    pub fn poly_seq(vertices: &FloatSeq) {
        Self::poly_array(&vertices.items, vertices.size);
    }

    /// `poly(float[] vertices, int length)`
    pub fn poly_array(vertices: &[f32], length: i32) {
        if length < 2 * 3 {
            return;
        }
        let mut i = 2usize;
        while (i as i32) < length - 4 {
            Self::quad(vertices[0], vertices[1], vertices[i], vertices[i + 1], vertices[i + 2], vertices[i + 3], vertices[i + 4], vertices[i + 5]);
            i += 4;
        }
    }

    /// `poly(float x, float y, int sides, float radius)`
    pub fn poly(x: f32, y: f32, sides: i32, radius: f32) {
        Self::poly_rot(x, y, sides, radius, 0.0);
    }

    /// `poly(float x, float y, int sides, float radius, float rotation)`
    pub fn poly_rot(x: f32, y: f32, sides: i32, radius: f32, rotation: f32) {
        //for 3 and 4 sides, a single quad will suffice, so an alternative optimized implementation is used
        if sides == 3 {
            Self::tri(
                x + Angles::trnsx(rotation, radius),
                y + Angles::trnsy(rotation, radius),
                x + Angles::trnsx(120.0 + rotation, radius),
                y + Angles::trnsy(120.0 + rotation, radius),
                x + Angles::trnsx(240.0 + rotation, radius),
                y + Angles::trnsy(240.0 + rotation, radius),
            );
        } else if sides == 4 {
            Self::quad(
                x + Angles::trnsx(rotation, radius),
                y + Angles::trnsy(rotation, radius),
                x + Angles::trnsx(90.0 + rotation, radius),
                y + Angles::trnsy(90.0 + rotation, radius),
                x + Angles::trnsx(180.0 + rotation, radius),
                y + Angles::trnsy(180.0 + rotation, radius),
                x + Angles::trnsx(270.0 + rotation, radius),
                y + Angles::trnsy(270.0 + rotation, radius),
            );
        } else {
            let space = 360.0 / sides as f32;

            let mut i = 0;
            while i < sides - 1 {
                let fi = i as f32;
                let px = Angles::trnsx(space * fi + rotation, radius);
                let py = Angles::trnsy(space * fi + rotation, radius);
                let px2 = Angles::trnsx(space * (fi + 1.0) + rotation, radius);
                let py2 = Angles::trnsy(space * (fi + 1.0) + rotation, radius);
                let px3 = Angles::trnsx(space * (fi + 2.0) + rotation, radius);
                let py3 = Angles::trnsy(space * (fi + 2.0) + rotation, radius);
                Self::quad(x, y, x + px, y + py, x + px2, y + py2, x + px3, y + py3);
                i += 2;
            }

            let m = sides % 2;

            if m == 0 {
                return;
            }

            let fi = (sides - 1) as f32;

            let px = Angles::trnsx(space * fi + rotation, radius);
            let py = Angles::trnsy(space * fi + rotation, radius);
            let px2 = Angles::trnsx(space * (fi + 1.0) + rotation, radius);
            let py2 = Angles::trnsy(space * (fi + 1.0) + rotation, radius);

            Self::tri(x, y, x + px, y + py, x + px2, y + py2);
        }
    }

    /// `arc(float x, float y, float radius, float fraction)`
    pub fn arc(x: f32, y: f32, radius: f32, fraction: f32) {
        Self::arc_rot(x, y, radius, fraction, 0.0);
    }

    /// `arc(float x, float y, float radius, float fraction, float rotation)`
    pub fn arc_rot(x: f32, y: f32, radius: f32, fraction: f32, rotation: f32) {
        Self::arc_sides(x, y, radius, fraction, rotation, 50);
    }

    /// `arc(float x, float y, float radius, float fraction, float rotation, int sides)`
    pub fn arc_sides(x: f32, y: f32, radius: f32, fraction: f32, rotation: f32, sides: i32) {
        let max = Mathf::ceil(sides as f32 * fraction);
        Self::poly_begin();
        Self::poly_point(x, y);

        for i in 0..=max {
            let a = i as f32 / max as f32 * fraction * 360.0 + rotation;
            let x1 = Angles::trnsx(a, radius);
            let y1 = Angles::trnsy(a, radius);

            Self::poly_point(x + x1, y + y1);
        }
        Self::poly_point(x, y);

        Self::poly_end();
    }

    /// `circle(Circle c)`
    pub fn circle_c(c: &Circle) {
        Self::circle(c.x, c.y, c.radius);
    }

    pub fn circle(x: f32, y: f32, radius: f32) {
        let region = CIRCLE_REGION.with(|r| {
            let mut r = r.borrow_mut();
            let stale = match r.as_ref() {
                None => true,
                Some(reg) => reg.texture.as_ref().is_none_or(|t| t.is_disposed()),
            };
            if stale {
                *r = Some(Core::atlas().find("circle"));
            }
            r.clone().unwrap()
        });
        Draw::rect_wh(&region, x, y, radius * 2.0, radius * 2.0);
    }

    /// `rect(Rect r)`
    pub fn rect_r(r: &Rect) {
        Self::crect(r.x, r.y, r.width, r.height);
    }

    /// `rect(float x, float y, float w, float h)`
    pub fn rect(x: f32, y: f32, w: f32, h: f32) {
        let white = Core::atlas().white();
        Draw::rect_wh(&white, x, y, w, h);
    }

    /// `rect(float x, float y, float w, float h, float rot)`
    pub fn rect_rot(x: f32, y: f32, w: f32, h: f32, rot: f32) {
        let white = Core::atlas().white();
        Draw::rect_rot_wh(&white, x, y, w, h, rot);
    }

    /// Rectangle from its bottom left corner.
    pub fn crect(x: f32, y: f32, w: f32, h: f32) {
        let white = Core::atlas().white();
        Draw::rect_wh(&white, x + w / 2.0, y + h / 2.0, w, h);
    }

    /// Skewed rectangle.
    pub fn rects(x: f32, y: f32, w: f32, h: f32, skew: f32) {
        Self::quad(x, y, x + w, y, x + w + skew, y + h, x + skew, y + h);
    }

    /// `square(float x, float y, float radius)`
    pub fn square(x: f32, y: f32, radius: f32) {
        Self::rect(x, y, radius * 2.0, radius * 2.0);
    }

    /// `square(float x, float y, float radius, float rotation)`
    pub fn square_rot(x: f32, y: f32, radius: f32, rotation: f32) {
        let white = Core::atlas().white();
        Draw::rect_rot_wh(&white, x, y, radius * 2.0, radius * 2.0, rotation);
    }
}
