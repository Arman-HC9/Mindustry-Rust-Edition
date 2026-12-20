// port of: Mindustry-160.8/core/src/mindustry/maps/filters/MirrorFilter.java

#![allow(unused_imports)]

use std::cell::Cell;
use std::rc::Rc;

use crate::content::blocks::Blocks;
use crate::maps::filters::filter_option::{self, FilterOption};
use crate::maps::filters::generate_filter::*;
use crate::world::block::BlockT;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;

fn same(a: &'static dyn BlockT, b: &'static dyn BlockT) -> bool {
    std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT)
}

/// `MirrorFilter`
#[derive(Clone)]
pub struct MirrorFilter {
    pub base: GenerateFilterBase,
    pub angle: Cell<i32>,
    pub rotate: Cell<bool>,
    pub axis_x: Cell<f32>,
    pub axis_y: Cell<f32>,
}

impl Default for MirrorFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl MirrorFilter {
    /// `MirrorFilter()`
    pub fn new() -> MirrorFilter {
        MirrorFilter {
            base: GenerateFilterBase::default(),
            angle: Cell::new(45),
            rotate: Cell::new(false),
            axis_x: Cell::new(0.5),
            axis_y: Cell::new(0.5),
        }
    }

    /// `coord(float axis, int size)`
    fn coord(axis: f32, size: i32) -> f32 {
        if size <= 1 {
            return 0.0;
        }
        arc_core::math::mathf::Mathf::clamp(axis, 0.0, 1.0) * (size as f32 - 1.0)
    }

    /// `mirror(int width, int height, Vec2 p, float x0, float y0, float x1, float y1)`
    #[allow(clippy::too_many_arguments)]
    fn mirror(&self, width: i32, height: i32, p: &mut Vec2, x0: f32, y0: f32, x1: f32, y1: f32) {
        // special case: uneven map mirrored at 45 degree angle (or someone might just want rotational symmetry)
        if (width != height && self.angle.get() % 90 != 0) || self.rotate.get() {
            p.x = width as f32 - p.x - 1.0;
            p.y = height as f32 - p.y - 1.0;
        } else {
            let dx = x1 - x0;
            let dy = y1 - y0;

            let a = (dx * dx - dy * dy) / (dx * dx + dy * dy);
            let b = 2.0 * dx * dy / (dx * dx + dy * dy);

            let (px, py) = (p.x, p.y);
            p.set_xy(a * (px - x0) + b * (py - y0) + x0, b * (px - x0) - a * (py - y0) + y0);
        }
    }

    /// `getDrawRect(Image image, Rect out)`
    pub fn get_draw_rect(image: Option<&dyn arc_core::scene::element::Element>, out: &mut arc_core::math::geom::rect::Rect) {
        use arc_core::scene::element::ElementExt;
        let Some(image) = image else {
            out.set(0.0, 0.0, 0.0, 0.0);
            return;
        };
        let Some(drawable) = image.find_class::<arc_core::scene::ui::image::Image>().and_then(|i| i.get_drawable()) else {
            out.set(0.0, 0.0, 0.0, 0.0);
            return;
        };

        let size = arc_core::util::scaling::Scaling::fit.apply(drawable.get_min_width(), drawable.get_min_height(), image.get_width(), image.get_height());
        // account for fit scaling so handles stay on the actual map area
        out.set((image.get_width() - size.x) / 2.0, (image.get_height() - size.y) / 2.0, size.x, size.y);
    }

    /// `clipHalfLine(Vec2 v, float xmin, float ymin, float xmax, float ymax)`
    fn clip_half_line(v: &mut Vec2, xmin: f32, ymin: f32, xmax: f32, ymax: f32) {
        // finds the coordinates of the intersection of the half line created by the vector at (0,0) with the clipping rectangle
        let s = 1.0 / (if v.x < 0.0 { v.x / xmin } else { v.x / xmax }).abs().max((if v.y < 0.0 { v.y / ymin } else { v.y / ymax }).abs());
        v.scl(s);
    }

    /// `left(Vec2 a, Vec2 b, Vec2 c)`
    fn left(a: &Vec2, b: &Vec2, c: &Vec2) -> bool {
        (b.x - a.x) * (c.y - a.y) > (b.y - a.y) * (c.x - a.x)
    }
}

impl GenerateFilterT for MirrorFilter {
    crate::generate_filter_base!(MirrorFilter);
    crate::filter_json_fields!("angle" => angle: i32, "rotate" => rotate: bool, "axisX" => axis_x: f32, "axisY" => axis_y: f32);

    fn draw(&self, image: &dyn arc_core::scene::element::Element) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::math::geom::rect::Rect;
        use arc_core::math::mathf::Mathf;
        use arc_core::scene::element::ElementExt;
        use arc_core::scene::ui::layout::scl::Scl;
        use crate::graphics::pal::Pal;

        let mut r1 = Rect::default();
        Self::get_draw_rect(Some(image), &mut r1);
        if r1.width <= 0.0 || r1.height <= 0.0 {
            return;
        }

        let px = r1.x + Mathf::clamp(self.axis_x.get(), 0.0, 1.0) * r1.width;
        let py = r1.y + Mathf::clamp(self.axis_y.get(), 0.0, 1.0) * r1.height;

        let mut v1 = Vec2::new(0.0, 0.0);
        v1.trns(self.angle.get() as f32 - 90.0, 99999.0);
        Self::clip_half_line(&mut v1, r1.x - px, r1.y - py, r1.x + r1.width - px, r1.y + r1.height - py);
        let mut v2 = v1;
        v2.scl(-1.0); // opposite of v1
        Self::clip_half_line(&mut v2, r1.x - px, r1.y - py, r1.x + r1.width - px, r1.y + r1.height - py);

        let (ix, iy) = (image.base().x.get(), image.base().y.get());
        v1.add_xy(px + ix, py + iy);
        v2.add_xy(px + ix, py + iy);

        Lines::stroke_color(Scl::scl(8.0), &Pal::darkerGray);
        Lines::line(v1.x, v1.y, v2.x, v2.y);
        Lines::stroke_color(Scl::scl(3.0), &Pal::accent);
        Lines::line(v1.x, v1.y, v2.x, v2.y);

        Draw::color_c(&Pal::accent);
        Fill::circle(px + ix, py + iy, Scl::scl(6.0));
        Draw::color_c(&Pal::darkerGray);
        Fill::circle(px + ix, py + iy, Scl::scl(4.0));
        Draw::reset();
    }

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider_step("angle", move || a.angle.get() as f32, move |v| b.angle.set(v as i32), 0.0, 360.0, 15.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::toggle("rotate", move || a.rotate.get(), move |v| b.rotate.set(v))
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockMetalFloor5
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let mut v1 = Vec2::default();
        v1.trns_exact((self.angle.get() - 90) as f32, 1.0);
        let mut v2 = v1;
        v2.scl(-1.0);

        // place the mirror line at the configured normalized pivot
        let (cx, cy) = (Self::coord(self.axis_x.get(), input.width), Self::coord(self.axis_y.get(), input.height));
        v1.add_xy(cx, cy);
        v2.add_xy(cx, cy);

        let mut v3 = Vec2::default();
        v3.set_xy(input.x as f32, input.y as f32);

        if !Self::left(&v1, &v2, &v3) {
            self.mirror(input.width, input.height, &mut v3, v1.x, v1.y, v2.x, v2.y);
            let tile = input.tile(v3.x, v3.y);
            input.floor = tile.floor.get();
            if !tile.block().synthetic() {
                input.block = tile.block();
            }
            input.overlay = tile.overlay.get();
            input.packed_data = tile.get_packed_data();
        }
    }
}
