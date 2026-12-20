// port of: Mindustry-160.8/core/src/mindustry/entities/pattern/ShootSummon.java

use std::cell::Cell;

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;

use crate::entities::pattern::shoot_pattern::{leak, BulletHandler, ShootPattern, ShootPatternT};

/// `ShootSummon`
#[derive(Clone)]
pub struct ShootSummon {
    pub shoot_pattern: ShootPattern,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub radius: Cell<f32>,
    pub spread: Cell<f32>,
}

impl ShootSummon {
    /// The fields of `ShootSummon()`.
    pub fn new_part() -> ShootSummon {
        ShootSummon { shoot_pattern: ShootPattern::new_part(), x: Cell::new(0.0), y: Cell::new(0.0), radius: Cell::new(0.0), spread: Cell::new(0.0) }
    }

    /// `ShootSummon(float x, float y, float radius, float spread)`
    pub fn new_with(x: f32, y: f32, radius: f32, spread: f32) -> &'static ShootSummon {
        let p = Self::new_part();
        p.x.set(x);
        p.y.set(y);
        p.radius.set(radius);
        p.spread.set(spread);
        leak(p)
    }

    /// `ShootSummon()`
    pub fn new() -> &'static ShootSummon {
        leak(Self::new_part())
    }
}

impl ShootPatternT for ShootSummon {
    crate::shoot_pattern_base!(shoot_pattern);

    fn shoot_barrel(&self, _total_shots: i32, handler: &mut dyn BulletHandler, _barrel_incrementer: Option<&mut dyn FnMut()>) {
        let p = &self.shoot_pattern;
        for i in 0..p.shots.get() {
            // Tmp.v1
            let mut v = Vec2::new(0.0, 0.0);
            v.trns(Mathf::random_f(360.0), Mathf::random_f(self.radius.get()));
            handler.shoot(self.x.get() + v.x, self.y.get() + v.y, Mathf::range(self.spread.get()), p.first_shot_delay.get() + p.shot_delay.get() * i as f32);
        }
    }
}

impl std::ops::Deref for ShootSummon {
    type Target = ShootPattern;

    fn deref(&self) -> &ShootPattern {
        &self.shoot_pattern
    }
}
