//! Oracle for Draw / Fill / Lines: the vertices sent to the batch (golden: oracle/golden/DrawOracle.txt).
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::nine_patch::NinePatch;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::{Texture, TextureFilter};
use arc_core::math::geom::vector::Vector;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::java::float_to_string as f;

const GOLDEN: &str = include_str!("../../../oracle/golden/DrawOracle.txt");

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn emit(s: String) {
    OUT.with(|o| o.borrow_mut().push(s));
}

#[derive(Default)]
struct RecBatch {
    base: BatchBase,
}

impl Batch for RecBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn draw_vertices(&self, _texture: &Rc<Texture>, v: &[f32], offset: i32, count: i32) {
        let mut b = format!("V {count}:");
        for x in &v[offset as usize..(offset + count) as usize] {
            b.push(' ');
            b.push_str(&f(*x));
        }
        emit(b);
    }

    fn draw_region(&self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        emit(format!(
            "R {} {} {} {} | {} {} {} {} {} {} {} c={} m={}",
            f(region.u),
            f(region.v),
            f(region.u2),
            f(region.v2),
            f(x),
            f(y),
            f(origin_x),
            f(origin_y),
            f(width),
            f(height),
            f(rotation),
            f(self.base.color_packed.get()),
            f(self.base.mix_color_packed.get())
        ));
    }

    fn flush(&self) {}
}

#[test]
fn oracle_draw() {
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics::new()));
    let batch = Rc::new(RecBatch::default());
    Core::set_batch(batch.clone());
    let atlas = TextureAtlas::new();
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(64, 64)));
    atlas.add_region("white", &tex, 1, 1, 1, 1);
    atlas.add_region("circle", &tex, 0, 0, 32, 32);
    Core::set_atlas(Rc::new(atlas));
    let reg = TextureRegion::new_texture_xywh(&tex, 8, 16, 16, 8);

    emit("# draw".into());
    Draw::color_rgba(1.0, 0.5, 0.25, 0.8);
    emit(format!("{} {} a={}", f(Draw::get_color_packed()), Draw::get_color(), f(Draw::get_color_alpha())));
    Draw::alpha(0.5);
    emit(Draw::get_color().to_string());
    Draw::mixcol_a(&Color::red, 0.3);
    emit(Draw::get_mix_color().to_string());
    Draw::mixcol_lerp(&Color::red, &Color::blue, 0.25);
    emit(Draw::get_mix_color().to_string());
    Draw::tint(&Color::green);
    emit(Draw::get_color().to_string());
    Draw::color_3(&Color::red, &Color::blue, &Color::green, 0.6);
    emit(Draw::get_color().to_string());
    Draw::color_int(0x11223344);
    emit(Draw::get_color().to_string());
    Draw::mixcol();
    Draw::rect_region(&reg, 10.0, 20.0);
    Draw::rect_rot(&reg, 10.0, 20.0, 30.0);
    Draw::rect_origin(&reg, 10.0, 20.0, 5.0, 6.0, 1.0, 2.0, 45.0);
    Draw::set_scl(2.0);
    Draw::scl_xy(1.5, 0.5);
    Draw::rect_region(&reg, 1.0, 2.0);
    Draw::reset();
    Draw::rectv_origin(&reg, 5.0, 6.0, 7.0, 8.0, 7.0 / 2.0, 8.0 / 2.0, 33.0, &|v| {
        v.scl(1.5);
    });
    Draw::quad(&reg, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0);
    Draw::z_transform(Some(Rc::new(|z| z * 2.0)));
    Draw::z(3.0);
    emit(format!("z {} {}", f(Draw::get_z()), f(batch.base.z.get())));
    Draw::z_transform_reset();

    emit("# fill".into());
    Draw::color_rgb(0.2, 0.4, 0.6);
    Fill::quad(0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0);
    Fill::tri(0.0, 0.0, 3.0, 0.0, 0.0, 3.0);
    Fill::poly_rot(5.0, 5.0, 3, 10.0, 15.0);
    Fill::poly_rot(5.0, 5.0, 4, 10.0, 15.0);
    Fill::poly_rot(5.0, 5.0, 7, 10.0, 15.0);
    Fill::poly(5.0, 5.0, 8, 10.0);
    Fill::circle(1.0, 2.0, 3.0);
    Fill::rect(1.0, 2.0, 3.0, 4.0);
    Fill::rect_rot(1.0, 2.0, 3.0, 4.0, 30.0);
    Fill::crect(1.0, 2.0, 3.0, 4.0);
    Fill::rects(1.0, 2.0, 3.0, 4.0, 5.0);
    Fill::square_rot(1.0, 2.0, 3.0, 20.0);
    Fill::light(0.0, 0.0, 5, 10.0, &Color::white, &Color::clear);
    Fill::light_inner(0.0, 0.0, 3, 4.0, 10.0, 10.0, &Color::white, &Color::clear);
    Fill::drop_shadow(0.0, 0.0, 10.0, 20.0, 4.0, 0.5);
    Fill::arc_sides(0.0, 0.0, 10.0, 0.3, 10.0, 8);

    emit("# lines".into());
    Lines::stroke(2.0);
    Lines::line(0.0, 0.0, 10.0, 5.0);
    Lines::line_cap(0.0, 0.0, 10.0, 5.0, false);
    Lines::line_angle(1.0, 1.0, 30.0, 10.0);
    Lines::line_angle_center(1.0, 1.0, 30.0, 10.0);
    Lines::poly(0.0, 0.0, 6, 10.0);
    Lines::circle(0.0, 0.0, 5.0);
    Lines::polyline(&[0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 20.0, 10.5, 0.0, 1.0], 10, false);
    Lines::polyline(&[0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0], 8, true);
    Lines::polyline(&[0.0, 0.0, 10.0, 0.0, 0.0, 1.0, 5.0, 5.0], 8, false);
    Lines::polyline(&[0.0, 0.0, 10.0, 0.0, 20.0, 0.0], 6, false);
    Lines::curve(0.0, 0.0, 5.0, 10.0, 15.0, 10.0, 20.0, 0.0, 4);
    Lines::arc_sides(0.0, 0.0, 10.0, 0.25, 5.0, 6);
    Lines::dash_circle(0.0, 0.0, 4.0);
    Lines::dash_line(0.0, 0.0, 10.0, 10.0, 4);
    Lines::spikes_rot(0.0, 0.0, 3.0, 2.0, 3, 10.0);
    Lines::rect_space(1.0, 2.0, 10.0, 20.0, 1.0);
    Lines::square_rot(0.0, 0.0, 5.0, 10.0);
    Lines::ellipse_sides(12, 0.0, 0.0, 4.0, 2.0, 30.0);
    Lines::quad(0.0, 0.0, 5.0, 0.0, 5.0, 5.0, 0.0, 5.0);
    Lines::set_use_legacy_line(true);
    Lines::line(0.0, 0.0, 10.0, 5.0);
    Lines::line_cap(0.0, 0.0, 10.0, 5.0, false);
    Lines::set_use_legacy_line(false);

    emit("# ninepatch".into());
    Draw::color_rgba(0.9, 0.8, 0.7, 0.6);
    let mut np = NinePatch::new_splits(&reg, 2, 3, 1, 2);
    np.set_color(&Color::rgbaf(0.5, 1.0, 1.0, 1.0));
    np.draw(1.0, 2.0, 30.0, 20.0);
    np.draw_transformed(1.0, 2.0, 3.0, 4.0, 30.0, 20.0, 1.5, 2.0, 15.0);
    np.draw_transformed(1.0, 2.0, 3.0, 4.0, 30.0, 20.0, 1.5, 2.0, 0.0);
    emit(format!("{} {} {} {}", f(np.get_total_width()), f(np.get_total_height()), f(np.get_pad_left()), f(np.get_pad_bottom())));
    np.set_padding(1.0, 2.0, 3.0, 4.0);
    np.scale(2.0, 0.5);
    emit(format!(
        "{} {} {} {} {} {}",
        f(np.get_pad_left()),
        f(np.get_pad_right()),
        f(np.get_pad_top()),
        f(np.get_pad_bottom()),
        f(np.get_left_width()),
        f(np.get_middle_height())
    ));
    tex.set_filter_min_mag(TextureFilter::linear, TextureFilter::nearest);
    NinePatch::new_splits(&reg, 0, 4, 0, 3).draw(0.0, 0.0, 10.0, 10.0);
    NinePatch::new_region(&reg).draw(5.0, 5.0, 6.0, 7.0);
    let mut patches: Vec<Option<TextureRegion>> = vec![None; 9];
    patches[0] = Some(TextureRegion::new_texture_xywh(&tex, 0, 0, 4, 4));
    patches[3] = Some(TextureRegion::new_texture_xywh(&tex, 0, 0, 5, 4));
    match arc_core::rt::throwable::try_catch(|| NinePatch::new_patches(&patches)) {
        Ok(_) => emit("no error".into()),
        Err(e) => emit(format!("ERR {}", e.get_message().unwrap_or("null"))),
    }

    let out = OUT.with(|o| o.borrow().clone());
    let lines: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(&lines).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), lines.len());
}
