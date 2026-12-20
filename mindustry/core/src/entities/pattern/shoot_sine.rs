// port of: Mindustry-160.8/core/src/mindustry/entities/pattern/ShootSine.java

use std::cell::Cell;

use arc_core::math::mathf::Mathf;

use crate::entities::pattern::shoot_pattern::{leak, BulletHandler, ShootPattern, ShootPatternT};

/// `ShootSine`
#[derive(Clone)]
pub struct ShootSine {
    pub shoot_pattern: ShootPattern,
    /// scaling applied to bullet index
    pub scl: Cell<f32>,
    /// magnitude of sine curve for position displacement
    pub mag: Cell<f32>,
}

impl ShootSine {
    /// The fields of `ShootSine()`.
    pub fn new_part() -> ShootSine {
        ShootSine { shoot_pattern: ShootPattern::new_part(), scl: Cell::new(4.0), mag: Cell::new(20.0) }
    }

    /// `ShootSine(float scl, float mag)`
    pub fn new_scl_mag(scl: f32, mag: f32) -> &'static ShootSine {
        let p = Self::new_part();
        p.scl.set(scl);
        p.mag.set(mag);
        leak(p)
    }

    /// `ShootSine()`
    pub fn new() -> &'static ShootSine {
        leak(Self::new_part())
    }
}

impl ShootPatternT for ShootSine {
    crate::shoot_pattern_base!(shoot_pattern);

    fn shoot_barrel(&self, total_shots: i32, handler: &mut dyn BulletHandler, _barrel_incrementer: Option<&mut dyn FnMut()>) {
        let p = &self.shoot_pattern;
        for i in 0..p.shots.get() {
            let angle_offset = Mathf::sin_scl((i + total_shots) as f32, self.scl.get(), self.mag.get());
            handler.shoot(0.0, 0.0, angle_offset, p.first_shot_delay.get() + p.shot_delay.get() * i as f32);
        }
    }
}

impl std::ops::Deref for ShootSine {
    type Target = ShootPattern;

    fn deref(&self) -> &ShootPattern {
        &self.shoot_pattern
    }
}
