// port of: Mindustry-160.8/core/src/mindustry/entities/pattern/ShootSpread.java

use std::cell::Cell;

use crate::entities::pattern::shoot_pattern::{leak, BulletHandler, ShootPattern, ShootPatternT};

/// `ShootSpread`
#[derive(Clone)]
pub struct ShootSpread {
    pub shoot_pattern: ShootPattern,
    /// spread between bullets, in degrees.
    pub spread: Cell<f32>,
}

impl ShootSpread {
    /// The fields of `ShootSpread()`.
    pub fn new_part() -> ShootSpread {
        ShootSpread { shoot_pattern: ShootPattern::new_part(), spread: Cell::new(5.0) }
    }

    /// `ShootSpread(int shots, float spread)`
    pub fn new_shots_spread(shots: i32, spread: f32) -> &'static ShootSpread {
        let p = Self::new_part();
        p.shoot_pattern.shots.set(shots);
        p.spread.set(spread);
        leak(p)
    }

    /// `ShootSpread()`
    pub fn new() -> &'static ShootSpread {
        leak(Self::new_part())
    }

    /// `circle(int points)`
    pub fn circle(points: i32) -> &'static ShootSpread {
        Self::new_shots_spread(points, 360.0 / points as f32)
    }
}

impl ShootPatternT for ShootSpread {
    crate::shoot_pattern_base!(shoot_pattern);

    fn shoot_barrel(&self, _total_shots: i32, handler: &mut dyn BulletHandler, _barrel_incrementer: Option<&mut dyn FnMut()>) {
        let p = &self.shoot_pattern;
        let shots = p.shots.get();
        for i in 0..shots {
            let angle_offset = i as f32 * self.spread.get() - (shots - 1) as f32 * self.spread.get() / 2.0;
            handler.shoot(0.0, 0.0, angle_offset, p.first_shot_delay.get() + p.shot_delay.get() * i as f32);
        }
    }
}

impl std::ops::Deref for ShootSpread {
    type Target = ShootPattern;

    fn deref(&self) -> &ShootPattern {
        &self.shoot_pattern
    }
}
