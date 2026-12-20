// port of: Arc-160.8/arc-core/src/arc/math/Angles.java

//! Angle utilities (degrees).
//!
//! Port notes: the static `rand` and `rv` temporaries are thread-local and re-read after every callback,
//! so a callback that re-enters `Angles` clobbers the state exactly like in Java.

use std::cell::UnsafeCell;

use super::geom::vec2::Vec2;
use super::mathf::{self, Mathf};
use super::rand::Rand;

pub struct Angles;

thread_local! {
    static RAND: UnsafeCell<Rand> = UnsafeCell::new(Rand::new());
    static RV: UnsafeCell<Vec2> = const { UnsafeCell::new(Vec2::new(0.0, 0.0)) };
}

fn rand() -> &'static mut Rand {
    RAND.with(|r| unsafe { &mut *r.get() })
}

fn rv() -> &'static mut Vec2 {
    RV.with(|r| unsafe { &mut *r.get() })
}

/// `ParticleConsumer.accept(float x, float y, float fin, float fout)`
pub type ParticleConsumer<'a> = &'a mut dyn FnMut(f32, f32, f32, f32);

impl Angles {
    pub fn forward_distance(angle1: f32, angle2: f32) -> f32 {
        (angle1 - angle2).abs()
    }

    pub fn backward_distance(angle1: f32, angle2: f32) -> f32 {
        360.0 - (angle1 - angle2).abs()
    }

    pub fn within(a: f32, b: f32, margin: f32) -> bool {
        Self::angle_dist(a, b) <= margin
    }

    pub fn angle_dist(a: f32, b: f32) -> f32 {
        let a = Mathf::mod_(a, 360.0);
        let b = Mathf::mod_(b, 360.0);
        mathf::java_fmin(
            if (a - b) < 0.0 { a - b + 360.0 } else { a - b },
            if (b - a) < 0.0 { b - a + 360.0 } else { b - a },
        )
    }

    pub fn near(a: f32, b: f32, range: f32) -> bool {
        Self::angle_dist(a, b) < range
    }

    pub fn clamp_range(angle: f32, dest: f32, range: f32) -> f32 {
        let dst = Self::angle_dist(angle, dest);
        if dst <= range { angle } else { Self::move_toward(angle, dest, dst - range) }
    }

    pub fn move_toward(angle: f32, to: f32, speed: f32) -> f32 {
        if Self::angle_dist(angle, to).abs() < speed {
            return to;
        }
        let mut angle = Mathf::mod_(angle, 360.0);
        let to = Mathf::mod_(to, 360.0);
        if (angle > to) == (Self::backward_distance(angle, to) > Self::forward_distance(angle, to)) {
            angle -= speed;
        } else {
            angle += speed;
        }
        angle
    }

    /// `angle(float x, float y)`
    pub fn angle_origin(x: f32, y: f32) -> f32 {
        Self::angle(0.0, 0.0, x, y)
    }

    /// `angle(float x, float y, float x2, float y2)`
    /// The angle from the projection of (cx, cy) by `Core.camera` to the mouse position.
    pub fn mouse_angle(cx: f32, cy: f32) -> f32 {
        let avector = crate::core::Core::camera().project_xy(cx, cy);
        let input = crate::core::Core::input();
        Self::angle(avector.x, avector.y, input.mouse_x() as f32, input.mouse_y() as f32)
    }

    pub fn angle(x: f32, y: f32, x2: f32, y2: f32) -> f32 {
        let mut ang = Mathf::atan2(x2 - x, y2 - y) * mathf::radDeg;
        if ang < 0.0 {
            ang += 360.0;
        }
        ang
    }

    pub fn angle_rad(x: f32, y: f32, x2: f32, y2: f32) -> f32 {
        Mathf::atan2(x2 - x, y2 - y)
    }

    /// `trnsx(float angle, float len)`
    pub fn trnsx(angle: f32, len: f32) -> f32 {
        len * Mathf::cos_deg(angle)
    }

    /// `trnsy(float angle, float len)`
    pub fn trnsy(angle: f32, len: f32) -> f32 {
        len * Mathf::sin_deg(angle)
    }

    /// `trnsx(float angle, float x, float y)`
    pub fn trnsx_xy(angle: f32, x: f32, y: f32) -> f32 {
        rv().set_xy(x, y).rotate(angle).x
    }

    /// `trnsy(float angle, float x, float y)`
    pub fn trnsy_xy(angle: f32, x: f32, y: f32) -> f32 {
        rv().set_xy(x, y).rotate(angle).y
    }

    /// `circleVectors(int points, float length, Floatc2 pos)`
    pub fn circle_vectors(points: i32, length: f32, mut pos: impl FnMut(f32, f32)) {
        for i in 0..points {
            let f = i as f32 * 360.0 / points as f32;
            pos(Self::trnsx(f, length), Self::trnsy(f, length));
        }
    }

    /// `circleVectors(int points, float length, float offset, Floatc2 pos)`
    pub fn circle_vectors_offset(points: i32, length: f32, offset: f32, mut pos: impl FnMut(f32, f32)) {
        for i in 0..points {
            let f = i as f32 * 360.0 / points as f32 + offset;
            pos(Self::trnsx(f, length), Self::trnsy(f, length));
        }
    }

    /// `randVectors(long seed, int amount, float length, Floatc2 cons)`
    pub fn rand_vectors(seed: i64, amount: i32, length: f32, mut cons: impl FnMut(f32, f32)) {
        rand().set_seed(seed);
        for _ in 0..amount {
            let a = rand().random(360.0);
            rv().trns(a, length);
            let (x, y) = (rv().x, rv().y);
            cons(x, y);
        }
    }

    /// `randLenVectors(long seed, int amount, float length, Floatc2 cons)`
    pub fn rand_len_vectors(seed: i64, amount: i32, length: f32, mut cons: impl FnMut(f32, f32)) {
        rand().set_seed(seed);
        for _ in 0..amount {
            let a = rand().random(360.0);
            let l = rand().random(length);
            rv().trns(a, l);
            let (x, y) = (rv().x, rv().y);
            cons(x, y);
        }
    }

    /// `randLenVectors(long seed, int amount, float minLength, float length, Floatc2 cons)`
    pub fn rand_len_vectors_min(seed: i64, amount: i32, min_length: f32, length: f32, mut cons: impl FnMut(f32, f32)) {
        rand().set_seed(seed);
        for _ in 0..amount {
            let a = rand().random(360.0);
            let l = min_length + rand().random(length);
            rv().trns(a, l);
            let (x, y) = (rv().x, rv().y);
            cons(x, y);
        }
    }

    /// `randLenVectors(long seed, int amount, float length, float angle, float range, Floatc2 cons)`
    pub fn rand_len_vectors_angle(
        seed: i64,
        amount: i32,
        length: f32,
        angle: f32,
        range: f32,
        mut cons: impl FnMut(f32, f32),
    ) {
        rand().set_seed(seed);
        for _ in 0..amount {
            let a = angle + rand().range(range);
            let l = rand().random(length);
            rv().trns(a, l);
            let (x, y) = (rv().x, rv().y);
            cons(x, y);
        }
    }

    /// `randLenVectors(long seed, int amount, float length, float angle, float range, float spread, Floatc2 cons)`
    pub fn rand_len_vectors_spread(
        seed: i64,
        amount: i32,
        length: f32,
        angle: f32,
        range: f32,
        spread: f32,
        mut cons: impl FnMut(f32, f32),
    ) {
        rand().set_seed(seed);
        for _ in 0..amount {
            let a = angle + rand().range(range);
            let l = rand().random(length);
            rv().trns(a, l);
            let x = rv().x + rand().range(spread);
            let y = rv().y + rand().range(spread);
            cons(x, y);
        }
    }

    /// `randLenVectors(long seed, float fin, int amount, float length, ParticleConsumer cons)`
    pub fn rand_len_vectors_fin(seed: i64, fin: f32, amount: i32, length: f32, cons: ParticleConsumer) {
        rand().set_seed(seed);
        for _ in 0..amount {
            let l = rand().next_float();
            let a = rand().random(360.0);
            rv().trns(a, length * l * fin);
            let (x, y) = (rv().x, rv().y);
            cons(x, y, fin * l, (1.0 - fin) * l);
        }
    }

    /// `randLenVectors(long seed, float fin, int amount, float length, float angle, float range, ParticleConsumer cons)`
    pub fn rand_len_vectors_fin_angle(
        seed: i64,
        fin: f32,
        amount: i32,
        length: f32,
        angle: f32,
        range: f32,
        cons: ParticleConsumer,
    ) {
        rand().set_seed(seed);
        for _ in 0..amount {
            let a = angle + rand().range(range);
            let l = rand().random(length * fin);
            rv().trns(a, l);
            let (x, y) = (rv().x, rv().y);
            let f = fin * rand().next_float();
            cons(x, y, f, 0.0);
        }
    }
}
