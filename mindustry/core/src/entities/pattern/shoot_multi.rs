// port of: Mindustry-160.8/core/src/mindustry/entities/pattern/ShootMulti.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::entities::mover::Mover;
use crate::entities::pattern::shoot_pattern::{leak, BulletHandler, ShootPattern, ShootPatternT};
use crate::gen_::Bulletc;

/// `ShootMulti`
#[derive(Clone)]
pub struct ShootMulti {
    pub shoot_pattern: ShootPattern,
    pub source: Cell<Option<&'static dyn ShootPatternT>>,
    pub dest: RefCell<Vec<&'static dyn ShootPatternT>>,
}

impl ShootMulti {
    /// The fields of `ShootMulti()`.
    pub fn new_part() -> ShootMulti {
        ShootMulti { shoot_pattern: ShootPattern::new_part(), source: Cell::new(None), dest: RefCell::new(Vec::new()) }
    }

    /// `ShootMulti(ShootPattern source, ShootPattern... dest)`
    pub fn new_source_dest(source: &'static dyn ShootPatternT, dest: Vec<&'static dyn ShootPatternT>) -> &'static ShootMulti {
        let p = Self::new_part();
        p.source.set(Some(source));
        *p.dest.borrow_mut() = dest;
        leak(p)
    }

    /// `ShootMulti()`
    pub fn new() -> &'static ShootMulti {
        leak(Self::new_part())
    }
}

impl ShootPatternT for ShootMulti {
    crate::shoot_pattern_base!(shoot_pattern);

    /// deep copy needed for flips
    fn flip(&self) {
        let source = self.source.get().expect("NullPointerException: source").copy();
        source.flip();
        self.source.set(Some(source));
        let mut dest = self.dest.borrow().clone();
        for d in dest.iter_mut() {
            *d = d.copy();
            d.flip();
        }
        *self.dest.borrow_mut() = dest;
    }

    fn shoot_barrel(&self, total_shots: i32, handler: &mut dyn BulletHandler, barrel_incrementer: Option<&mut dyn FnMut()>) {
        let dest = self.dest.borrow().clone();
        let source = self.source.get().expect("NullPointerException: source");
        let mut outer = |x: f32, y: f32, rotation: f32, delay: f32, move_: Option<Mover>| {
            for pattern in &dest {
                let mut inner = |x2: f32, y2: f32, rot2: f32, delay2: f32, mover: Option<Mover>| {
                    let combined: Option<Mover> = if move_.is_none() && mover.is_none() {
                        None
                    } else {
                        let (m1, m2) = (move_.clone(), mover.clone());
                        Some(Rc::new(move |b: &dyn Bulletc| {
                            if let Some(m) = &m1 {
                                m(b);
                            }
                            if let Some(m) = &m2 {
                                m(b);
                            }
                        }))
                    };
                    handler.shoot_move(x + x2, y + y2, rotation + rot2, delay + delay2, combined);
                };
                pattern.shoot_barrel(total_shots, &mut inner, None);
            }
        };
        source.shoot_barrel(total_shots, &mut outer, barrel_incrementer);
    }
}

impl std::ops::Deref for ShootMulti {
    type Target = ShootPattern;

    fn deref(&self) -> &ShootPattern {
        &self.shoot_pattern
    }
}
