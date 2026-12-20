// port of: Arc-160.8/arc-core/src/arc/util/Tmp.java

//! Temporary stuff. DO NOT USE IN ANY MULTITHREADED CODE!
//!
//! Port notes: each Java `static final` temporary is a thread-local scratch object reached through an
//! accessor (`Tmp::v1()`), see `thread_temp!`. Re-fetch it after any call that may also use it.

use crate::graphics::color::Color;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::math::geom::bezier::Bezier;
use crate::math::geom::circle::Circle;
use crate::math::geom::point2::Point2;
use crate::math::geom::rect::Rect;
use crate::math::geom::vec2::Vec2;
use crate::math::geom::vec3::Vec3;
use crate::math::mat::Mat;

pub struct Tmp;

impl Tmp {
    crate::thread_temp!(pub fn v1() -> Vec2 = Vec2::new(0.0, 0.0));
    crate::thread_temp!(pub fn v2() -> Vec2 = Vec2::new(0.0, 0.0));
    crate::thread_temp!(pub fn v3() -> Vec2 = Vec2::new(0.0, 0.0));
    crate::thread_temp!(pub fn v4() -> Vec2 = Vec2::new(0.0, 0.0));
    crate::thread_temp!(pub fn v5() -> Vec2 = Vec2::new(0.0, 0.0));
    crate::thread_temp!(pub fn v6() -> Vec2 = Vec2::new(0.0, 0.0));

    crate::thread_temp!(pub fn v31() -> Vec3 = Vec3::new(0.0, 0.0, 0.0));
    crate::thread_temp!(pub fn v32() -> Vec3 = Vec3::new(0.0, 0.0, 0.0));
    crate::thread_temp!(pub fn v33() -> Vec3 = Vec3::new(0.0, 0.0, 0.0));
    crate::thread_temp!(pub fn v34() -> Vec3 = Vec3::new(0.0, 0.0, 0.0));

    crate::thread_temp!(pub fn r1() -> Rect = Rect::new(0.0, 0.0, 0.0, 0.0));
    crate::thread_temp!(pub fn r2() -> Rect = Rect::new(0.0, 0.0, 0.0, 0.0));
    crate::thread_temp!(pub fn r3() -> Rect = Rect::new(0.0, 0.0, 0.0, 0.0));

    crate::thread_temp!(pub fn cr1() -> Circle = Circle::new(0.0, 0.0, 0.0));
    crate::thread_temp!(pub fn cr2() -> Circle = Circle::new(0.0, 0.0, 0.0));
    crate::thread_temp!(pub fn cr3() -> Circle = Circle::new(0.0, 0.0, 0.0));

    crate::thread_temp!(pub fn t1() -> Vec2 = Vec2::new(0.0, 0.0));

    crate::thread_temp!(pub fn tr1() -> TextureRegion = TextureRegion::new());
    crate::thread_temp!(pub fn tr2() -> TextureRegion = TextureRegion::new());

    crate::thread_temp!(pub fn c1() -> Color = Color::new());
    crate::thread_temp!(pub fn c2() -> Color = Color::new());
    crate::thread_temp!(pub fn c3() -> Color = Color::new());
    crate::thread_temp!(pub fn c4() -> Color = Color::new());

    crate::thread_temp!(pub fn p1() -> Point2 = Point2::new(0, 0));
    crate::thread_temp!(pub fn p2() -> Point2 = Point2::new(0, 0));
    crate::thread_temp!(pub fn p3() -> Point2 = Point2::new(0, 0));

    crate::thread_temp!(pub fn m1() -> Mat = Mat::new());
    crate::thread_temp!(pub fn m2() -> Mat = Mat::new());
    crate::thread_temp!(pub fn m3() -> Mat = Mat::new());
    crate::thread_temp!(pub fn m4() -> Mat = Mat::new());

    crate::thread_temp!(pub fn bz2() -> Bezier<Vec2> = Bezier::default());
    crate::thread_temp!(pub fn bz3() -> Bezier<Vec3> = Bezier::default());
}
