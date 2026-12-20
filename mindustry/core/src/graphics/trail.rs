// port of: Mindustry-160.8/core/src/mindustry/graphics/Trail.java

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::{radDeg, Mathf};
use arc_core::struct_::float_seq::FloatSeq;
use arc_core::util::time::Time;

/// `Trail`
#[derive(Clone)]
pub struct Trail {
    pub length: i32,

    pub points: FloatSeq,
    pub last_x: f32,
    pub last_y: f32,
    pub last_angle: f32,
    pub counter: f32,
    pub last_w: f32,
}

impl Trail {
    /// `Trail(int length)`
    pub fn new(length: i32) -> Trail {
        Trail { length, points: FloatSeq::with_capacity(length.wrapping_mul(3)), last_x: -1.0, last_y: -1.0, last_angle: -1.0, counter: 0.0, last_w: 0.0 }
    }

    /// `copy()`
    pub fn copy(&self) -> Trail {
        let mut out = Trail::new(self.length);
        out.points.add_all(&self.points);
        out.last_x = self.last_x;
        out.last_y = self.last_y;
        out.last_angle = self.last_angle;
        out
    }

    /// `width()`
    pub fn width(&self) -> f32 {
        self.last_w
    }

    /// `clear()`
    pub fn clear(&mut self) {
        self.points.clear();
    }

    /// `size()`
    pub fn size(&self) -> i32 {
        self.points.size / 3
    }

    /// `drawCap(Color color, float width)`
    pub fn draw_cap(&self, color: &Color, width: f32) {
        if self.points.size > 0 {
            Draw::color_c(color);
            let items = &self.points.items;
            let i = self.points.size - 3;
            let (x1, y1, w1) = (items[i as usize], items[i as usize + 1], items[i as usize + 2]);
            let w = w1 * width / (self.points.size / 3) as f32 * i as f32 / 3.0 * 2.0;
            if w1 <= 0.001 {
                return;
            }
            Draw::rect_name_rot_wh("hcircle", x1, y1, w, w, -radDeg * self.last_angle + 180.0);
            Draw::reset();
        }
    }

    /// `draw(Color color, float width)`
    pub fn draw(&self, color: &Color, width: f32) {
        Draw::color_c(color);
        let items = &self.points.items;
        let size_n = self.points.size;
        let mut last_angle = self.last_angle;
        // `width / (points.size / 3)`: int division, then float (Infinity when empty, like Java)
        let size = width / (size_n / 3) as f32;

        let mut i = 0;
        while i < size_n {
            let iu = i as usize;
            let (mut x1, mut y1, mut w1) = (items[iu], items[iu + 1], items[iu + 2]);
            let (x2, y2, w2);

            // last position is always lastX/Y/W
            if i < size_n - 3 {
                x2 = items[iu + 3];
                y2 = items[iu + 4];
                w2 = items[iu + 5];

                if i == 0 && size_n >= (self.length - 1) * 3 {
                    x1 = Mathf::lerp(x1, x2, self.counter);
                    y1 = Mathf::lerp(y1, y2, self.counter);
                    w1 = Mathf::lerp(w1, w2, self.counter);
                }
            } else {
                x2 = self.last_x;
                y2 = self.last_y;
                w2 = self.last_w;
            }

            let z2 = -Angles::angle_rad(x1, y1, x2, y2);
            // end of the trail (i = 0) has the same angle as the next.
            let z1 = if i == 0 { z2 } else { last_angle };
            if w1 <= 0.001 || w2 <= 0.001 {
                i += 3;
                continue;
            }

            let fi = i as f32 / 3.0;
            let cx = Mathf::sin(z1) * fi * size * w1;
            let cy = Mathf::cos(z1) * fi * size * w1;
            let nx = Mathf::sin(z2) * (fi + 1.0) * size * w2;
            let ny = Mathf::cos(z2) * (fi + 1.0) * size * w2;

            Fill::quad(x1 - cx, y1 - cy, x1 + cx, y1 + cy, x2 + nx, y2 + ny, x2 - nx, y2 - ny);

            last_angle = z2;
            i += 3;
        }

        Draw::reset();
    }

    /// Removes the last point from the trail at intervals.
    /// `shorten()`
    pub fn shorten(&mut self) {
        self.counter += Time::get().delta;
        let count = arc_core::rt::java::f2i(self.counter);
        self.counter -= count as f32;

        if count > 0 && self.points.size > 0 {
            self.points.remove_range(0, (count * 3 - 1).min(self.points.size - 1));
        }
    }

    /// Adds a new point to the trail at intervals.
    /// `update(float x, float y)`
    pub fn update(&mut self, x: f32, y: f32) {
        self.update_width(x, y, 1.0);
    }

    /// Adds a new point to the trail at intervals.
    /// `update(float x, float y, float width)`
    pub fn update_width(&mut self, x: f32, y: f32, width: f32) {
        self.counter += Time::get().delta;
        let count = arc_core::rt::java::f2i(self.counter);
        self.counter -= count as f32;

        if count > 0 {
            let to_remove = self.points.size + (count - 1 - self.length) * 3;
            if to_remove > 0 && self.points.size > 0 {
                self.points.remove_range(0, (to_remove - 1).min(self.points.size - 1));
            }

            // if lastX is -1, this trail has never updated, so only add one point - there is nothing to interpolate with
            if count == 1 || self.last_x == -1.0 {
                self.points.add3(x, y, width);
            } else {
                for i in 0..count {
                    let f = (i as f32 + 1.0) / count as f32;
                    self.points.add3(Mathf::lerp(self.last_x, x, f), Mathf::lerp(self.last_y, y, f), Mathf::lerp(self.last_w, width, f));
                }
            }
        }

        // update last position regardless, so it joins at the origin
        self.last_angle = -Angles::angle_rad(x, y, self.last_x, self.last_y);
        self.last_x = x;
        self.last_y = y;
        self.last_w = width;
    }
}
