// port of: Arc-160.8/arc-core/test/PixmapTest.java
//! (`ArcNativesLoader.load()` has no Rust counterpart: the pixmap operations are always the Rust ones.)
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::math::geom::intersector::Intersector;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::util::log::Log;
use arc_core::util::time::Time;

#[test]
fn pixmap_create() {
    //test with no natives
    let mut pix = Pixmap::new(100, 100);
    pix.fill_circle(50, 50, 30, Color::red.rgba());

    assert_eq!(Color::red.rgba(), pix.get(50, 50));
    assert_eq!(Color::red.rgba(), pix.get(54, 54));
    assert_eq!(0, pix.get(0, 0));

    pix = Pixmap::new(100, 100);
    pix.fill_circle(50, 50, 30, Color::red.rgba());

    assert_eq!(Color::red.rgba(), pix.get(50, 50));
    assert_eq!(Color::red.rgba(), pix.get(54, 54));
    assert_eq!(0, pix.get(0, 0));
}

#[test]
fn pixmap_bounds() {
    let x = 176;

    let base = Pixmap::new(176, 269);
    let mut crop = Pixmap::new(176, 176);

    crop.draw_full_f(&base, 0, 176, x, x, 0, 0, x, x, true);
}

thread_local! {
    static RECT: RefCell<Rect> = RefCell::new(Rect::default());
    static V1: Cell<Vec2> = Cell::new(Vec2::default());
    static V2: Cell<Vec2> = Cell::new(Vec2::default());
}

fn randomize() {
    RECT.with(|r| {
        r.borrow_mut().set(Mathf::random_f(30.0), Mathf::random_f(30.0), 8.0, 8.0);
    });
    V1.with(|v| v.set(Vec2::new(Mathf::random_f(30.0), Mathf::random_f(30.0))));
    V2.with(|v| v.set(Vec2::new(Mathf::random_f(30.0), Mathf::random_f(30.0))));
}

#[test]
fn test_pixmap_draw() {
    let mut src = Pixmap::new(500, 500);
    let mut dst = src.copy();

    for x in 0..src.width {
        for y in 0..src.height {
            src.set_raw(x, y, Mathf::rand().next_int());
        }
    }

    for _ in 0..50 {
        dst.draw_at(&src, Mathf::random_int(src.width), Mathf::random_int(src.height));
    }
}

/// A benchmark of 100 million segment/rectangle intersections per method (run with `--ignored`).
#[test]
#[ignore]
fn raycasts() {
    let results = Cell::new(0);

    bench(
        &|| {
            randomize();

            let hit = RECT.with(|r| Intersector::intersect_segment_rectangle_v(&V1.get(), &V2.get(), &r.borrow()));
            results.set(results.get() + if hit { 1 } else { 0 });
        },
        &|| {
            randomize();

            let (v1, v2) = (V1.get(), V2.get());
            let hit = RECT.with(|r| {
                let r = r.borrow();
                Intersector::intersect_segment_rectangle_fast(v1.x, v1.y, v2.x, v2.y, r.x, r.y, r.width, r.height)
            });
            results.set(results.get() + if hit { 1 } else { 0 });
        },
        100_000_000,
    );

    Log::info("@", &[&results.get()]);
}

fn bench(a: &dyn Fn(), b: &dyn Fn(), amount: i32) {
    for _ in 0..amount / 3 {
        a();
        b();
    }

    Time::mark();

    for _ in 0..amount {
        a();
    }

    Log::info(&format!("Time for A: {}", arc_core::rt::java::float_to_string(Time::elapsed())), &[]);

    Time::mark();

    for _ in 0..amount {
        b();
    }

    Log::info(&format!("Time for B: {}", arc_core::rt::java::float_to_string(Time::elapsed())), &[]);
}
