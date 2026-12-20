// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/Lines.java

//! Static helpers that draw lines and outlines on `Core.batch`.
//!
//! Port notes: the private static scratch vectors are locals (no state survives between calls in Java either); the line
//! builder (`floatBuilder`, `building`), `floats`, `stroke`, `circlePrecision` and `useLegacyLine` are thread-locals. The
//! Java overloads are suffixed by their arguments. `Math.sin`/`Math.atan2` use `rt::fdlibm` (StrictMath).

use std::cell::{Cell, RefCell};

use super::draw::Draw;
use super::fill::Fill;
use super::texture_region::TextureRegion;
use crate::core::Core;
use crate::graphics::color::Color;
use crate::math::geom::position::Position;
use crate::math::geom::rect::Rect;
use crate::math::geom::vec2::Vec2;
use crate::math::geom::vector::Vector;
use crate::math::mathf::{self, Mathf};
use crate::rt::fdlibm;
use crate::struct_::float_seq::FloatSeq;

thread_local! {
    static USE_LEGACY_LINE: Cell<bool> = const { Cell::new(false) };
    static STROKE: Cell<f32> = const { Cell::new(1.0) };
    static FLOATS: RefCell<FloatSeq> = RefCell::new(FloatSeq::new());
    static FLOAT_BUILDER: RefCell<FloatSeq> = RefCell::new(FloatSeq::new());
    static BUILDING: Cell<bool> = const { Cell::new(false) };
    static CIRCLE_PRECISION: Cell<f32> = const { Cell::new(0.4) };
}

const MITER_LIMIT: f32 = 4.0;

/// The `D`/`E`/`D2`/`E2`/`q1..q4` scratch points of `polyline`.
#[derive(Default)]
struct Join {
    d: Vec2,
    e: Vec2,
    d2: Vec2,
    e2: Vec2,
}

pub struct Lines;

impl Lines {
    /// `Lines.useLegacyLine`
    pub fn use_legacy_line() -> bool {
        USE_LEGACY_LINE.with(|c| c.get())
    }

    /// `Lines.useLegacyLine = value`
    pub fn set_use_legacy_line(value: bool) {
        USE_LEGACY_LINE.with(|c| c.set(value));
    }

    fn stroke_value() -> f32 {
        STROKE.with(|s| s.get())
    }

    pub fn set_circle_precision(amount: f32) {
        CIRCLE_PRECISION.with(|c| c.set(amount));
    }

    pub fn circle_vertices(rad: f32) -> i32 {
        11 + (rad * CIRCLE_PRECISION.with(|c| c.get())) as i32
    }

    /// `lineAngle(float x, float y, float angle, float length, boolean cap)`
    pub fn line_angle_cap(x: f32, y: f32, angle: f32, length: f32, cap: bool) {
        let mut vector = Vec2::default();
        vector.trns(angle, length);
        Self::line_cap(x, y, x + vector.x, y + vector.y, cap);
    }

    /// `lineAngle(float x, float y, float angle, float length)`
    pub fn line_angle(x: f32, y: f32, angle: f32, length: f32) {
        let mut vector = Vec2::default();
        vector.trns(angle, length);
        Self::line(x, y, x + vector.x, y + vector.y);
    }

    /// `lineAngle(float x, float y, float angle, float length, float offset)`
    pub fn line_angle_offset(x: f32, y: f32, angle: f32, length: f32, offset: f32) {
        let mut vector = Vec2::default();
        vector.trns(angle, 1.0);
        Self::line(x + vector.x * offset, y + vector.y * offset, x + vector.x * (length + offset), y + vector.y * (length + offset));
    }

    /// `lineAngleCenter(float x, float y, float angle, float length, boolean cap)`
    pub fn line_angle_center_cap(x: f32, y: f32, angle: f32, length: f32, cap: bool) {
        let mut vector = Vec2::default();
        vector.trns(angle, length);
        Self::line_cap(x - vector.x / 2.0, y - vector.y / 2.0, x + vector.x / 2.0, y + vector.y / 2.0, cap);
    }

    /// `lineAngleCenter(float x, float y, float angle, float length)`
    pub fn line_angle_center(x: f32, y: f32, angle: f32, length: f32) {
        let mut vector = Vec2::default();
        vector.trns(angle, length);
        Self::line(x - vector.x / 2.0, y - vector.y / 2.0, x + vector.x / 2.0, y + vector.y / 2.0);
    }

    /// Draws a line between two points.
    pub fn line(x: f32, y: f32, x2: f32, y2: f32) {
        Self::line_cap(x, y, x2, y2, true);
    }

    /// `line(float x, float y, Color c, float x2, float y2, Color c2)`
    pub fn line_colors(x: f32, y: f32, c: &Color, x2: f32, y2: f32, c2: &Color) {
        let white = Core::atlas().white();
        Self::line_region_colors(&white, x, y, c, x2, y2, c2, true);
    }

    /// `line(float x, float y, float x2, float y2, boolean cap)`
    pub fn line_cap(x: f32, y: f32, x2: f32, y2: f32, cap: bool) {
        let white = Core::atlas().white();
        let color = Core::batch().get_packed_color();
        Self::line_region_packed(&white, x, y, color, x2, y2, color, cap);
    }

    /// `line(TextureRegion region, float x, float y, float x2, float y2, boolean cap)`
    pub fn line_region(region: &TextureRegion, x: f32, y: f32, x2: f32, y2: f32, cap: bool) {
        let color = Core::batch().get_packed_color();
        Self::line_region_packed(region, x, y, color, x2, y2, color, cap);
    }

    /// `line(TextureRegion region, float x, float y, Color c, float x2, float y2, Color c2, boolean cap)`
    #[allow(clippy::too_many_arguments)]
    pub fn line_region_colors(region: &TextureRegion, x: f32, y: f32, c: &Color, x2: f32, y2: f32, c2: &Color, cap: bool) {
        Self::line_region_packed(region, x, y, c.to_float_bits(), x2, y2, c2.to_float_bits(), cap);
    }

    /// `line(TextureRegion region, float x, float y, float color1, float x2, float y2, float color2, boolean cap)`
    #[allow(clippy::too_many_arguments)]
    pub fn line_region_packed(region: &TextureRegion, x: f32, y: f32, color1: f32, x2: f32, y2: f32, color2: f32, cap: bool) {
        let stroke = Self::stroke_value();
        if Self::use_legacy_line() {
            let length = Mathf::dst(x, y, x2, y2) + if !cap { 0.0 } else { stroke };
            let angle = (Mathf::atan2(x2 - x, y2 - y)) * mathf::radDeg;

            if cap {
                Draw::rect_origin(region, x - stroke / 2.0 + length / 2.0, y, length, stroke, stroke / 2.0, stroke / 2.0, angle);
            } else {
                Draw::rect_origin(region, x + length / 2.0, y, length, stroke, 0.0, stroke / 2.0, angle);
            }
        } else {
            let hstroke = stroke / 2.0;
            let len = Mathf::len(x2 - x, y2 - y);
            let diffx = (x2 - x) / len * hstroke;
            let diffy = (y2 - y) / len * hstroke;

            if cap {
                Fill::quad_region_c(
                    region,
                    x - diffx - diffy,
                    y - diffy + diffx,
                    color1,
                    x - diffx + diffy,
                    y - diffy - diffx,
                    color1,
                    x2 + diffx + diffy,
                    y2 + diffy - diffx,
                    color2,
                    x2 + diffx - diffy,
                    y2 + diffy + diffx,
                    color2,
                );
            } else {
                Fill::quad_region(region, x - diffy, y + diffx, x + diffy, y - diffx, x2 + diffy, y2 - diffx, x2 - diffy, y2 + diffx);
            }
        }
    }

    /// `linePoint(Position p)`
    pub fn line_point_pos(p: &dyn Position) {
        Self::line_point(p.get_x(), p.get_y());
    }

    pub fn line_point(x: f32, y: f32) {
        if !BUILDING.with(|b| b.get()) {
            panic!("IllegalStateException: Not building");
        }
        FLOAT_BUILDER.with(|f| f.borrow_mut().add2(x, y));
    }

    pub fn begin_line() {
        if BUILDING.with(|b| b.get()) {
            panic!("IllegalStateException: Already building");
        }
        FLOAT_BUILDER.with(|f| f.borrow_mut().clear());
        BUILDING.with(|b| b.set(true));
    }

    /// `endLine()`
    pub fn end_line() {
        Self::end_line_wrap(false);
    }

    /// `endLine(boolean wrap)`
    pub fn end_line_wrap(wrap: bool) {
        Self::end_line_flat(wrap, false);
    }

    /// `endLine(boolean wrap, boolean flatEnd)`
    pub fn end_line_flat(wrap: bool, flat_end: bool) {
        if !BUILDING.with(|b| b.get()) {
            panic!("IllegalStateException: Not building");
        }
        let (items, size) = FLOAT_BUILDER.with(|f| {
            let f = f.borrow();
            (f.items.clone(), f.size)
        });
        Self::polyline_flat(&items, size, wrap, flat_end);
        BUILDING.with(|b| b.set(false));
    }

    /// `polyline(FloatSeq points, boolean wrap)`
    pub fn polyline_seq(points: &FloatSeq, wrap: bool) {
        Self::polyline(&points.items, points.size, wrap);
    }

    /// `polyline(float[] points, int length, boolean wrap)`
    pub fn polyline(points: &[f32], length: i32, wrap: bool) {
        Self::polyline_flat(points, length, wrap, false);
    }

    /// `polyline(float[] points, int length, boolean wrap, boolean flatEnd)`
    //implementation taken from https://github.com/earlygrey/shapedrawer/blob/master/drawer/src/space/earlygrey/shapedrawer/ShapeDrawer.java
    pub fn polyline_flat(points: &[f32], length: i32, wrap: bool, flat_end: bool) {
        if length < 4 {
            return;
        }

        let half_width = 0.5 * Self::stroke_value();
        let length = length as usize;

        let mut a = Vec2::default();
        let mut b = Vec2::default();
        let mut c = Vec2::default();
        let mut j = Join::default();
        let mut j0 = Join::default();
        let (mut q1, mut q2, mut q3, mut q4) = (Vec2::default(), Vec2::default(), Vec2::default(), Vec2::default());

        let mut i = 2;
        while i < length - 2 {
            a.set_xy(points[i - 2], points[i - 1]);
            b.set_xy(points[i], points[i + 1]);
            c.set_xy(points[i + 2], points[i + 3]);

            Self::prepare_pointy_join(&a, &b, &c, &mut j, half_width, flat_end);
            //D2/E2 are the points to be reused as the start of the NEXT quad (may differ from D/E if beveled)
            let (x3, y3) = (j.d2.x, j.d2.y);
            let (x4, y4) = (j.e2.x, j.e2.y);

            q3.set(&j.d);
            q4.set(&j.e);

            if i == 2 {
                if !wrap {
                    Self::prepare_flat_endpoint(points[2], points[3], points[0], points[1], &mut j.d, &mut j.e, half_width);
                    q1.set(&j.e);
                    q2.set(&j.d);
                } else {
                    let vec1 = Vec2::new(points[length - 2], points[length - 1]);
                    Self::prepare_pointy_join(&vec1, &a, &b, &mut j0, half_width, flat_end);
                    q1.set(&j0.e2);
                    q2.set(&j0.d2);
                }
            }

            Self::push_quad(&q1, &q2, &q3, &q4);
            q1.set_xy(x4, y4);
            q2.set_xy(x3, y3);
            i += 2;
        }

        if !wrap {
            //draw last link on path
            Self::prepare_flat_endpoint(b.x, b.y, c.x, c.y, &mut j.d, &mut j.e, half_width);
            q3.set(&j.e);
            q4.set(&j.d);
            Self::push_quad(&q1, &q2, &q3, &q4);
        } else {
            //draw last link on path
            a.set_xy(points[0], points[1]);
            Self::prepare_pointy_join(&b, &c, &a, &mut j, half_width, flat_end);
            q3.set(&j.d);
            q4.set(&j.e);
            Self::push_quad(&q1, &q2, &q3, &q4);

            //draw connection back to first vertex
            q1.set(&j.d2);
            q2.set(&j.e2);
            q3.set(&j0.e);
            q4.set(&j0.d);
            Self::push_quad(&q1, &q2, &q3, &q4);
        }
    }

    fn push_quad(q1: &Vec2, q2: &Vec2, q3: &Vec2, q4: &Vec2) {
        Fill::quad(q1.x, q1.y, q2.x, q2.y, q3.x, q3.y, q4.x, q4.y);
    }

    fn push_bevel_fill(p1: &Vec2, p2: &Vec2, apex: &Vec2) {
        Fill::quad(p1.x, p1.y, apex.x, apex.y, apex.x, apex.y, p2.x, p2.y);
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_flat_endpoint(path_point_x: f32, path_point_y: f32, end_point_x: f32, end_point_y: f32, d: &mut Vec2, e: &mut Vec2, half_line_width: f32) {
        let mut v = Vec2::default();
        v.set_xy(end_point_x, end_point_y).sub_xy(path_point_x, path_point_y).set_length(half_line_width);
        d.set_xy(v.y, -v.x).add_xy(end_point_x, end_point_y);
        e.set_xy(-v.y, v.x).add_xy(end_point_x, end_point_y);
    }

    fn prepare_pointy_join(a: &Vec2, b: &Vec2, c: &Vec2, j: &mut Join, half_line_width: f32, flat_end: bool) {
        let mut ab = *b;
        ab.sub(a);
        let mut bc = *c;
        bc.sub(b);

        let angle = Self::angle_rad(&ab, &bc);

        if Mathf::equal(angle, 0.0) || Mathf::equal(angle, mathf::PI2) {
            // prepareStraightJoin
            ab.set_length(half_line_width);
            j.d.set_xy(-ab.y, ab.x).add(b);
            j.e.set_xy(ab.y, -ab.x).add(b);
            j.d2.set(&j.d);
            j.e2.set(&j.e);
            return;
        }

        let bends_left = angle < 0.0;
        let sin = fdlibm::sin(angle as f64) as f32;

        if !flat_end && 1.0 / sin.abs() <= MITER_LIMIT {
            let len = half_line_width / sin;
            ab.set_length(len);
            bc.set_length(len);
            let mut inside = *b;
            inside.sub(&ab).add(&bc);
            let mut outside = *b;
            outside.add(&ab).sub(&bc);
            if bends_left {
                j.d = inside;
                j.e = outside;
            } else {
                j.e = inside;
                j.d = outside;
            }
            j.d2.set(&j.d);
            j.e2.set(&j.e);
        } else {
            ab.set_length(half_line_width);
            j.d.set_xy(-ab.y, ab.x).add(b);
            j.e.set_xy(ab.y, -ab.x).add(b);

            bc.set_length(half_line_width);
            j.d2.set_xy(-bc.y, bc.x).add(b);
            j.e2.set_xy(bc.y, -bc.x).add(b);

            let outside_ab = if bends_left { j.e } else { j.d };
            let outside_bc = if bends_left { j.e2 } else { j.d2 };
            Self::push_bevel_fill(&outside_ab, &outside_bc, b);
        }
    }

    fn angle_rad(v: &Vec2, reference: &Vec2) -> f32 {
        fdlibm::atan2((reference.x * v.y - reference.y * v.x) as f64, (v.x * reference.x + v.y * reference.y) as f64) as f32
    }

    pub fn dash_line(x1: f32, y1: f32, x2: f32, y2: f32, divisions: i32) {
        let dx = x2 - x1;
        let dy = y2 - y1;

        let mut i = 0;
        while i < divisions {
            let fi = i as f32;
            let fd = divisions as f32;
            Self::line(x1 + (fi / fd) * dx, y1 + (fi / fd) * dy, x1 + ((fi + 1.0) / fd) * dx, y1 + ((fi + 1.0) / fd) * dy);
            i += 2;
        }
    }

    pub fn circle(x: f32, y: f32, rad: f32) {
        Self::poly(x, y, Self::circle_vertices(rad), rad);
    }

    /// `ellipse(float x, float y, float rad, float width, float height, float rot)` (draws the ellipse twice, like Java)
    pub fn ellipse(x: f32, y: f32, rad: f32, width: f32, height: f32, rot: f32) {
        Self::ellipse_sides(Self::circle_vertices(rad), x, y, width * rad, height * rad, rot);
        Self::begin_line();
        let sides = Self::circle_vertices(rad) as f32;
        let space = 360.0 / sides;
        let mut u = Vec2::default();
        let mut i = 0;
        while (i as f32) < sides {
            let a = space * i as f32;
            u.trns_xy(rot, rad * width * Mathf::cos_deg(a), rad * height * Mathf::sin_deg(a));
            Self::line_point(x + u.x, y + u.y);
            i += 1;
        }
        Self::end_line_wrap(true);
    }

    /// `ellipse(int sides, float x, float y, float width, float height, float rot)`
    pub fn ellipse_sides(sides: i32, x: f32, y: f32, width: f32, height: f32, rot: f32) {
        Self::begin_line();
        let space = 360.0 / sides as f32;
        let mut u = Vec2::default();
        for i in 0..sides {
            let a = space * i as f32;
            u.trns_xy(rot, width * Mathf::cos_deg(a), height * Mathf::sin_deg(a));
            Self::line_point(x + u.x, y + u.y);
        }
        Self::end_line_wrap(true);
    }

    pub fn dash_circle(x: f32, y: f32, radius: f32) {
        let scale_factor = 0.6;
        let mut sides = 10 + (radius * scale_factor) as i32;
        if sides % 2 == 1 {
            sides += 1;
        }

        let mut vector = Vec2::default();

        let mut i = 0;
        while i < sides {
            vector.set_xy(radius, 0.0).rotate(360.0 / sides as f32 * i as f32 + 90.0);
            let x1 = vector.x;
            let y1 = vector.y;

            vector.set_xy(radius, 0.0).rotate(360.0 / sides as f32 * (i + 1) as f32 + 90.0);

            Self::line(x1 + x, y1 + y, vector.x + x, vector.y + y);
            i += 2;
        }
    }

    /// `spikes(float x, float y, float radius, float length, int spikes, float rot)`
    pub fn spikes_rot(x: f32, y: f32, radius: f32, length: f32, spikes: i32, rot: f32) {
        let mut vector = Vec2::new(0.0, 1.0);
        let step = 360.0 / spikes as f32;

        for i in 0..spikes {
            vector.trns(i as f32 * step + rot, radius);
            let x1 = vector.x;
            let y1 = vector.y;
            vector.set_length(radius + length);

            Self::line(x + x1, y + y1, x + vector.x, y + vector.y);
        }
    }

    /// `spikes(float x, float y, float rad, float length, int spikes)`
    pub fn spikes(x: f32, y: f32, rad: f32, length: f32, spikes: i32) {
        Self::spikes_rot(x, y, rad, length, spikes, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn quad(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, x4: f32, y4: f32) {
        let seq = FLOAT_BUILDER.with(|f| {
            let mut f = f.borrow_mut();
            f.clear();
            f.add4(x1, y1, x2, y2);
            f.add4(x3, y3, x4, y4);
            (f.items.clone(), f.size)
        });
        Self::polyline(&seq.0, seq.1, true);
    }

    /// `poly(float x, float y, int sides, float radius, float startAngle, float endAngle)`
    pub fn poly_range(x: f32, y: f32, sides: i32, radius: f32, start_angle: f32, end_angle: f32) {
        let space = (end_angle - start_angle) / sides as f32;
        let hstep = Self::stroke_value() / 2.0 / Mathf::cos_deg(space / 2.0);
        let r1 = radius - hstep;
        let r2 = radius + hstep;

        for i in 0..sides {
            let a = space * i as f32 + start_angle;
            let cos = Mathf::cos_deg(a);
            let sin = Mathf::sin_deg(a);
            let cos2 = Mathf::cos_deg(a + space);
            let sin2 = Mathf::sin_deg(a + space);

            Fill::quad(x + r1 * cos, y + r1 * sin, x + r1 * cos2, y + r1 * sin2, x + r2 * cos2, y + r2 * sin2, x + r2 * cos, y + r2 * sin);
        }
    }

    /// `poly(float x, float y, int sides, float radius, float angle)`
    pub fn poly_rot(x: f32, y: f32, sides: i32, radius: f32, angle: f32) {
        Self::poly_range(x, y, sides, radius, angle, angle + 360.0);
    }

    /// `poly(float x, float y, int sides, float radius)`
    pub fn poly(x: f32, y: f32, sides: i32, radius: f32) {
        Self::poly_rot(x, y, sides, radius, 0.0);
    }

    /// `poly(Vec2[] vertices, float offsetx, float offsety, float scl)`
    pub fn poly_vertices(vertices: &[Vec2], offsetx: f32, offsety: f32, scl: f32) {
        for i in 0..vertices.len() {
            let current = vertices[i];
            let next = if i == vertices.len() - 1 { vertices[0] } else { vertices[i + 1] };

            Self::line(current.x * scl + offsetx, current.y * scl + offsety, next.x * scl + offsetx, next.y * scl + offsety);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn curve(x1: f32, y1: f32, cx1: f32, cy1: f32, cx2: f32, cy2: f32, x2: f32, y2: f32, mut segments: i32) {
        // Algorithm shamelessly stolen from shaperenderer class
        let subdiv_step = 1.0 / segments as f32;
        let subdiv_step2 = subdiv_step * subdiv_step;
        let subdiv_step3 = subdiv_step * subdiv_step * subdiv_step;

        let pre1 = 3.0 * subdiv_step;
        let pre2 = 3.0 * subdiv_step2;
        let pre4 = 6.0 * subdiv_step2;
        let pre5 = 6.0 * subdiv_step3;

        let tmp1x = x1 - cx1 * 2.0 + cx2;
        let tmp1y = y1 - cy1 * 2.0 + cy2;

        let tmp2x = (cx1 - cx2) * 3.0 - x1 + x2;
        let tmp2y = (cy1 - cy2) * 3.0 - y1 + y2;

        let mut fx = x1;
        let mut fy = y1;

        let mut dfx = (cx1 - x1) * pre1 + tmp1x * pre2 + tmp2x * subdiv_step3;
        let mut dfy = (cy1 - y1) * pre1 + tmp1y * pre2 + tmp2y * subdiv_step3;

        let mut ddfx = tmp1x * pre4 + tmp2x * pre5;
        let mut ddfy = tmp1y * pre4 + tmp2y * pre5;

        let dddfx = tmp2x * pre5;
        let dddfy = tmp2y * pre5;

        Self::begin_line();

        while segments > 0 {
            segments -= 1;
            Self::line_point(fx, fy);
            fx += dfx;
            fy += dfy;
            dfx += ddfx;
            dfy += ddfy;
            ddfx += dddfx;
            ddfy += dddfy;
        }
        Self::line_point(x2, y2);

        Self::end_line();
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
        let mut vector = Vec2::default();
        let (items, size) = FLOATS.with(|f| {
            let mut floats = f.borrow_mut();
            floats.clear();

            for i in 0..=max {
                vector.trns(i as f32 / max as f32 * fraction * 360.0 + rotation, radius);
                let x1 = vector.x;
                let y1 = vector.y;
                vector.trns((i + 1) as f32 / max as f32 * fraction * 360.0 + rotation, radius);

                floats.add2(x1 + x, y1 + y);
            }
            (floats.items.clone(), floats.size)
        });

        Self::polyline(&items, size, false);
    }

    /// `square(float x, float y, float rad)`
    pub fn square(x: f32, y: f32, rad: f32) {
        Self::rect(x - rad, y - rad, rad * 2.0, rad * 2.0);
    }

    /// `square(float x, float y, float rad, float rot)`
    pub fn square_rot(x: f32, y: f32, rad: f32, rot: f32) {
        Self::poly_rot(x, y, 4, rad, rot - 45.0);
    }

    /// `rect(float x, float y, float width, float height, float xspace, float yspace)`
    pub fn rect_space_xy(mut x: f32, mut y: f32, mut width: f32, mut height: f32, xspace: f32, yspace: f32) {
        x -= xspace;
        y -= yspace;
        width += xspace * 2.0;
        height += yspace * 2.0;

        let stroke = Self::stroke_value();
        Fill::crect(x, y, width, stroke);
        Fill::crect(x, y + height, width, -stroke);

        Fill::crect(x + width, y, -stroke, height);
        Fill::crect(x, y, stroke, height);
    }

    /// `rect(float x, float y, float width, float height)`
    pub fn rect(x: f32, y: f32, width: f32, height: f32) {
        Self::rect_space(x, y, width, height, 0.0);
    }

    /// `rect(Rect rect)`
    pub fn rect_r(rect: &Rect) {
        Self::rect_space(rect.x, rect.y, rect.width, rect.height, 0.0);
    }

    /// `rect(float x, float y, float width, float height, float space)`
    pub fn rect_space(x: f32, y: f32, width: f32, height: f32, space: f32) {
        Self::rect_space_xy(x, y, width, height, space, space);
    }

    pub fn stroke(thick: f32) {
        STROKE.with(|s| s.set(thick));
    }

    /// `stroke(float thick, Color color)`
    pub fn stroke_color(thick: f32, color: &Color) {
        STROKE.with(|s| s.set(thick));
        Draw::color_c(color);
    }

    pub fn get_stroke() -> f32 {
        Self::stroke_value()
    }
}
