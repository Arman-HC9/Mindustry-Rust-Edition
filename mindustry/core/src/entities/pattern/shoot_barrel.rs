// port of: Mindustry-160.8/core/src/mindustry/entities/pattern/ShootBarrel.java

use std::cell::{Cell, RefCell};

use crate::entities::pattern::shoot_pattern::{leak, BulletHandler, ShootPattern, ShootPatternT};

/// `ShootBarrel`
#[derive(Clone)]
pub struct ShootBarrel {
    pub shoot_pattern: ShootPattern,
    /// barrels [in x, y, rotation] format.
    pub barrels: RefCell<Vec<f32>>,
    /// offset of barrel to start on
    pub barrel_offset: Cell<i32>,
}

impl ShootBarrel {
    /// The fields of `ShootBarrel()`.
    pub fn new_part() -> ShootBarrel {
        ShootBarrel { shoot_pattern: ShootPattern::new_part(), barrels: RefCell::new(vec![0.0, 0.0, 0.0]), barrel_offset: Cell::new(0) }
    }

    /// `ShootBarrel()`
    pub fn new() -> &'static ShootBarrel {
        leak(Self::new_part())
    }
}

impl ShootPatternT for ShootBarrel {
    crate::shoot_pattern_base!(shoot_pattern);

    fn flip(&self) {
        // barrels = barrels.clone() (the array is not shared with the original)
        let mut b = self.barrels.borrow().clone();
        let mut i = 0;
        while i < b.len() {
            b[i] *= -1.0;
            b[i + 2] *= -1.0;
            i += 3;
        }
        *self.barrels.borrow_mut() = b;
    }

    fn shoot_barrel(&self, total_shots: i32, handler: &mut dyn BulletHandler, mut barrel_incrementer: Option<&mut dyn FnMut()>) {
        let p = &self.shoot_pattern;
        for i in 0..p.shots.get() {
            let (x, y, r) = {
                let barrels = self.barrels.borrow();
                let index = (((i + total_shots + self.barrel_offset.get()) % (barrels.len() as i32 / 3)) * 3) as usize;
                (barrels[index], barrels[index + 1], barrels[index + 2])
            };
            handler.shoot(x, y, r, p.first_shot_delay.get() + p.shot_delay.get() * i as f32);
            if let Some(b) = barrel_incrementer.as_mut() {
                b();
            }
        }
    }
}

impl std::ops::Deref for ShootBarrel {
    type Target = ShootPattern;

    fn deref(&self) -> &ShootPattern {
        &self.shoot_pattern
    }
}
