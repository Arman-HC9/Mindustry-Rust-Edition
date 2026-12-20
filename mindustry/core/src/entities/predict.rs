// port of: Mindustry-160.8/core/src/mindustry/entities/Predict.java

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use arc_core::util::time::Time;

use crate::entities::bullet::bullet_type::BulletType;
use crate::gen_::{Hitboxc, Posc};

/// Class for predicting shoot angles based on velocities of targets.
pub struct Predict;

impl Predict {
    /// Calculates of intercept of a stationary and moving target. Do not call from multiple threads!
    /// `intercept(float srcx, float srcy, float dstx, float dsty, float dstvx, float dstvy, float v)`
    pub fn intercept(srcx: f32, srcy: f32, dstx: f32, dsty: f32, mut dstvx: f32, mut dstvy: f32, v: f32) -> Vec2 {
        let delta = Time::get().delta;
        dstvx /= delta;
        dstvy /= delta;
        let tx = dstx - srcx;
        let ty = dsty - srcy;

        // Get quadratic equation components
        let a = dstvx * dstvx + dstvy * dstvy - v * v;
        let b = 2.0 * (dstvx * tx + dstvy * ty);
        let c = tx * tx + ty * ty;

        // Solve quadratic
        let ts = Self::quad(a, b, c);

        // Find smallest positive solution
        let mut sol = Vec2::new(dstx, dsty);
        if let Some(ts) = ts {
            let (t0, t1) = (ts.x, ts.y);
            let mut t = java_fmin(t0, t1);
            if t < 0.0 {
                t = java_fmax(t0, t1);
            }
            if t > 0.0 {
                sol = Vec2::new(dstx + dstvx * t, dsty + dstvy * t);
            }
        }

        sol
    }

    /// `intercept(Position src, Position dst, float v)`
    pub fn intercept_pos(src: &dyn Posc, dst: &dyn Posc, v: f32) -> Vec2 {
        Self::intercept_offset(src, dst, 0.0, 0.0, v)
    }

    /// `intercept(Position src, Position dst, BulletType bullet)`
    pub fn intercept_bullet(src: &dyn Posc, dst: &dyn Posc, bullet: &BulletType) -> Vec2 {
        Self::intercept_offset_vel(src, dst, 0.0, 0.0, bullet.keep_velocity.get(), bullet.speed.get())
    }

    /// `intercept(Position src, Position dst, float offsetx, float offsety, float v)`
    pub fn intercept_offset(src: &dyn Posc, dst: &dyn Posc, offsetx: f32, offsety: f32, v: f32) -> Vec2 {
        Self::intercept_offset_vel(src, dst, offsetx, offsety, true, v)
    }

    /// `intercept(Position src, Position dst, float offsetx, float offsety, boolean useSrcVelocity, float v)`
    pub fn intercept_offset_vel(src: &dyn Posc, dst: &dyn Posc, offsetx: f32, offsety: f32, use_src_velocity: bool, v: f32) -> Vec2 {
        let mut ddx = 0.0f32;
        let mut ddy = 0.0f32;
        if let Some(h) = dst.as_hitboxc() {
            ddx += h.delta_x();
            ddy += h.delta_y();
        }
        if use_src_velocity {
            if let Some(h) = src.as_hitboxc() {
                ddx -= h.delta_x();
                ddy -= h.delta_y();
            }
        }
        Self::intercept(src.get_x(), src.get_y(), dst.get_x() + offsetx, dst.get_y() + offsety, ddx, ddy, v)
    }

    /// See {@link #intercept(float, float, float, float, float, float, float)}.
    /// `intercept(Hitboxc src, Hitboxc dst, float v)`
    pub fn intercept_hitbox(src: &dyn Hitboxc, dst: &dyn Hitboxc, v: f32) -> Vec2 {
        let denom = 2.0 * Time::get().delta;
        // Java passes `src.deltaX()` for both X and Y here; keep exact parity.
        Self::intercept(
            src.get_x(),
            src.get_y(),
            dst.get_x(),
            dst.get_y(),
            dst.delta_x() - src.delta_x() / denom,
            dst.delta_y() - src.delta_x() / denom,
            v,
        )
    }

    /// `quad(float a, float b, float c)` (private)
    fn quad(mut a: f32, b: f32, c: f32) -> Option<Vec2> {
        let mut sol = None;
        if a.abs() < 1e-6 {
            if b.abs() < 1e-6 {
                sol = if c.abs() < 1e-6 { Some(Vec2::new(0.0, 0.0)) } else { None };
            }
            // Java writes `vec.set(-c / b, -c / b)` without assigning `sol`, leaving `sol == null`.
        } else {
            let mut disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                disc = Mathf::sqrt(disc);
                a *= 2.0;
                sol = Some(Vec2::new((-b - disc) / a, (-b + disc) / a));
            }
        }
        sol
    }
}
