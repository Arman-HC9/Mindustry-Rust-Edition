// port of: Mindustry-160.8/core/src/mindustry/entities/pattern/ShootAlternate.java

use std::cell::Cell;

use arc_core::math::mathf::Mathf;

use crate::entities::pattern::shoot_pattern::{leak, BulletHandler, ShootPattern, ShootPatternT};

/// `ShootAlternate`
#[derive(Clone)]
pub struct ShootAlternate {
    pub shoot_pattern: ShootPattern,
    /// number of barrels used for shooting.
    pub barrels: Cell<i32>,
    /// spread between barrels, in world units - not degrees.
    pub spread: Cell<f32>,
    /// offset of barrel to start on
    pub barrel_offset: Cell<i32>,
    /// If true, the shoot order is flipped.
    pub mirror: Cell<bool>,
}

impl ShootAlternate {
    /// The fields of `ShootAlternate()`.
    pub fn new_part() -> ShootAlternate {
        ShootAlternate {
            shoot_pattern: ShootPattern::new_part(),
            barrels: Cell::new(2),
            spread: Cell::new(5.0),
            barrel_offset: Cell::new(0),
            mirror: Cell::new(false),
        }
    }

    /// `ShootAlternate(float spread)`
    pub fn new_spread(spread: f32) -> &'static ShootAlternate {
        let p = Self::new_part();
        p.spread.set(spread);
        leak(p)
    }

    /// `ShootAlternate()`
    pub fn new() -> &'static ShootAlternate {
        leak(Self::new_part())
    }
}

impl ShootPatternT for ShootAlternate {
    crate::shoot_pattern_base!(shoot_pattern);

    fn flip(&self) {
        self.mirror.set(!self.mirror.get());
    }

    fn shoot_barrel(&self, total_shots: i32, handler: &mut dyn BulletHandler, mut barrel_incrementer: Option<&mut dyn FnMut()>) {
        let p = &self.shoot_pattern;
        let barrels = self.barrels.get();
        for i in 0..p.shots.get() {
            let index = ((total_shots + i + self.barrel_offset.get()) % barrels) as f32 - (barrels - 1) as f32 / 2.0;
            handler.shoot(index * self.spread.get() * -(Mathf::sign_bool(self.mirror.get()) as f32), 0.0, 0.0, p.first_shot_delay.get() + p.shot_delay.get() * i as f32);
            if let Some(b) = barrel_incrementer.as_mut() {
                b();
            }
        }
    }
}

impl std::ops::Deref for ShootAlternate {
    type Target = ShootPattern;

    fn deref(&self) -> &ShootPattern {
        &self.shoot_pattern
    }
}
