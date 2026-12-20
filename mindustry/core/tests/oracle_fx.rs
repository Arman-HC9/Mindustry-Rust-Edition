//! Oracle for Fx: every effect rendered at three times of its life (golden: oracle/golden/FxOracle.txt). Effects whose
//! renderer is still PORT-INCOMPLETE (todo!()), and those that throw in Java (null data, missing atlas regions), are
//! skipped.
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::java::float_to_string as f;
use mindustry::content::fx::Fx;

const GOLDEN: &str = include_str!("../../../oracle/golden/FxOracle.txt");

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

    fn draw_region(&self, _region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        emit(format!(
            "R {} {} {} {} {} {} {} c={} m={}",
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

/// golden sections by effect name
fn sections() -> Vec<(String, Vec<&'static str>)> {
    let mut out: Vec<(String, Vec<&'static str>)> = Vec::new();
    for line in GOLDEN.lines() {
        if let Some(rest) = line.strip_prefix("# ") {
            out.push((rest.split(' ').next().unwrap().to_string(), vec![line]));
        } else {
            out.last_mut().unwrap().1.push(line);
        }
    }
    out
}

#[test]
fn oracle_fx() {
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics::new()));
    Core::set_batch(Rc::new(RecBatch::default()));
    let atlas = TextureAtlas::new();
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(64, 64)));
    atlas.add_region("white", &tex, 1, 1, 1, 1);
    atlas.add_region("circle", &tex, 0, 0, 32, 32);
    atlas.add_region("shape-3", &tex, 32, 0, 32, 32);
    Core::set_atlas(Rc::new(atlas));
    // the todo!() of incomplete renderers are expected: keep their messages out of the output
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.payload().downcast_ref::<String>().map(|s| s.as_str()).or_else(|| info.payload().downcast_ref::<&str>().copied()).unwrap_or("");
        if !msg.contains("PORT-INCOMPLETE") {
            default_hook(info);
        }
    }));

    let color = Color::value_of("ff8040");
    let golden = sections();
    assert_eq!(golden.len(), Fx::NAMES.len(), "effect count");
    let (mut checked, mut skipped) = (0, Vec::new());
    for (name, expected) in &golden {
        let e = Fx::by_name(name).unwrap_or_else(|| panic!("no effect {name}"));
        OUT.with(|o| o.borrow_mut().clear());
        emit(format!(
            "# {} id={} life={} clip={} layer={} follow={} rot={}",
            name,
            e.id,
            f(e.lifetime.get()),
            f(e.clip.get()),
            f(e.layer.get()),
            e.follow_parent.get(),
            e.rot_with_parent.get()
        ));
        let mut incomplete = false;
        for t in [0.1f32, 0.5, 0.9] {
            emit(format!("t {}", f(t)));
            let r = catch_unwind(AssertUnwindSafe(|| {
                e.this().render(7, color, e.lifetime.get() * t, e.lifetime.get(), 30.0, 100.0, 50.0, None)
            }));
            match r {
                Ok(l) => emit(format!("= {} z={}", f(l), f(Draw::get_z()))),
                Err(p) => {
                    let msg = p
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                        .unwrap_or_default();
                    Draw::reset();
                    if msg.contains("PORT-INCOMPLETE") || expected.iter().any(|l| l.starts_with("EXC")) {
                        incomplete = true;
                        break;
                    }
                    panic!("{name}: {msg}");
                }
            }
        }
        if incomplete || expected.iter().any(|l| l.starts_with("EXC")) {
            skipped.push(name.clone());
            continue;
        }
        let got = OUT.with(|o| o.borrow().clone());
        for (i, (g, x)) in got.iter().zip(expected.iter()).enumerate() {
            assert_eq!(g, x, "{name}: line {i}");
        }
        assert_eq!(got.len(), expected.len(), "{name}: line count");
        checked += 1;
    }
    let _ = std::panic::take_hook();
    eprintln!("Fx: {checked} effects identical, {} skipped: {}", skipped.len(), skipped.join(" "));
    assert!(checked > 150);
}
