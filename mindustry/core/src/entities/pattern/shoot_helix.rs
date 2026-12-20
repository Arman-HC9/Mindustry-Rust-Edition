// port of: Mindustry-160.8/core/src/mindustry/entities/pattern/ShootHelix.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::math::mathf::{self, Mathf};

use crate::entities::pattern::shoot_pattern::{leak, BulletHandler, ShootPattern, ShootPatternT};
use crate::gen_::Bulletc;

/// `ShootHelix`
#[derive(Clone)]
pub struct ShootHelix {
    pub shoot_pattern: ShootPattern,
    pub scl: Cell<f32>,
    pub mag: Cell<f32>,
    pub offset: Cell<f32>,
}

impl ShootHelix {
    /// The fields of `ShootHelix()`.
    pub fn new_part() -> ShootHelix {
        ShootHelix { shoot_pattern: ShootPattern::new_part(), scl: Cell::new(2.0), mag: Cell::new(1.5), offset: Cell::new(mathf::PI * 1.25) }
    }

    /// `ShootHelix(float scl, float mag)`
    pub fn new_scl_mag(scl: f32, mag: f32) -> &'static ShootHelix {
        let p = Self::new_part();
        p.scl.set(scl);
        p.mag.set(mag);
        leak(p)
    }

    /// `ShootHelix(float scl, float mag, float offset)`
    pub fn new_scl_mag_offset(scl: f32, mag: f32, offset: f32) -> &'static ShootHelix {
        let p = Self::new_part();
        p.scl.set(scl);
        p.mag.set(mag);
        p.offset.set(offset);
        leak(p)
    }

    /// `ShootHelix()`
    pub fn new() -> &'static ShootHelix {
        leak(Self::new_part())
    }
}

impl ShootPatternT for ShootHelix {
    crate::shoot_pattern_base!(shoot_pattern);

    fn shoot_barrel(&self, _total_shots: i32, handler: &mut dyn BulletHandler, _barrel_incrementer: Option<&mut dyn FnMut()>) {
        let p = &self.shoot_pattern;
        for i in 0..p.shots.get() {
            for sign in Mathf::signs {
                let (offset, scl, mag) = (self.offset.get(), self.scl.get(), self.mag.get());
                handler.shoot_move(
                    0.0,
                    0.0,
                    0.0,
                    p.first_shot_delay.get() + p.shot_delay.get() * i as f32,
                    Some(Rc::new(move |b: &dyn Bulletc| b.move_relative(0.0, Mathf::sin_scl(b.time() + offset, scl, mag * sign as f32)))),
                );
            }
        }
    }
}

impl std::ops::Deref for ShootHelix {
    type Target = ShootPattern;

    fn deref(&self) -> &ShootPattern {
        &self.shoot_pattern
    }
}
