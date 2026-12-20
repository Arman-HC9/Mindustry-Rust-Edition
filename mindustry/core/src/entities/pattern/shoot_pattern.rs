// port of: Mindustry-160.8/core/src/mindustry/entities/pattern/ShootPattern.java

//! Port notes: patterns are configuration objects referenced by weapons, turrets and bullets for the whole game:
//! they are leaked (`&'static dyn ShootPatternT`), fields in `Cell`s (Java code mutates them after creation).
//! `copy()` (`Object.clone`) is `clone_leak()`: every class derives `Clone`. The overloads
//! `shoot(int, BulletHandler, Runnable)` / `shoot(int, BulletHandler)` are `shoot_barrel` / `shoot`.

use std::any::Any;
use std::cell::Cell;

use crate::entities::mover::Mover;

/// `BulletHandler`
pub trait BulletHandler {
    /// `shoot(float x, float y, float rotation, float delay, Mover move)`
    /// x, y: offset of bullet, should be transformed by weapon rotation; rotation: rotation offset relative to
    /// weapon; delay: bullet delay in ticks
    fn shoot_move(&mut self, x: f32, y: f32, rotation: f32, delay: f32, move_: Option<Mover>);

    /// `shoot(float x, float y, float rotation, float delay)`
    fn shoot(&mut self, x: f32, y: f32, rotation: f32, delay: f32) {
        self.shoot_move(x, y, rotation, delay, None);
    }
}

impl<F: FnMut(f32, f32, f32, f32, Option<Mover>)> BulletHandler for F {
    fn shoot_move(&mut self, x: f32, y: f32, rotation: f32, delay: f32, move_: Option<Mover>) {
        self(x, y, rotation, delay, move_)
    }
}

/// A pattern of any class.
pub trait ShootPatternT: Any {
    /// The `ShootPattern` part.
    fn pattern(&self) -> &ShootPattern;

    fn as_any(&self) -> &dyn Any;

    /// `copy()`: `clone()` of the outer object, leaked.
    fn copy(&self) -> &'static dyn ShootPatternT;

    /// Called on a single "trigger pull". This function should call the handler with any bullets that result.
    /// `shoot(int totalShots, BulletHandler handler, @Nullable Runnable barrelIncrementer)`
    fn shoot_barrel(&self, total_shots: i32, handler: &mut dyn BulletHandler, _barrel_incrementer: Option<&mut dyn FnMut()>) {
        // the default implementation calls the "soft deprecated" variant for mod compatibility, so overrides from
        // older mods can function properly
        self.shoot(total_shots, handler);
    }

    /// Called on a single "trigger pull". This function should call the handler with any bullets that result.
    /// `shoot(int totalShots, BulletHandler handler)`
    fn shoot(&self, _total_shots: i32, handler: &mut dyn BulletHandler) {
        let p = self.pattern();
        for i in 0..p.shots.get() {
            handler.shoot(0.0, 0.0, 0.0, p.first_shot_delay.get() + p.shot_delay.get() * i as f32);
        }
    }

    /// Subclasses should override this to flip its sides.
    fn flip(&self) {}
}

impl std::ops::Deref for dyn ShootPatternT {
    type Target = ShootPattern;

    fn deref(&self) -> &ShootPattern {
        self.pattern()
    }
}

/// `ShootPattern`: handles different types of bullet patterns for shooting.
#[derive(Clone)]
pub struct ShootPattern {
    /// amount of shots per "trigger pull"
    pub shots: Cell<i32>,
    /// delay in ticks before first shot
    pub first_shot_delay: Cell<f32>,
    /// delay in ticks between shots
    pub shot_delay: Cell<f32>,
}

/// Leaks a pattern (patterns live as long as the content using them).
pub fn leak<T: ShootPatternT>(p: T) -> &'static T {
    Box::leak(Box::new(p))
}

/// The `ShootPatternT` boilerplate of a class whose `ShootPattern` part is `$($path).+`.
#[macro_export]
macro_rules! shoot_pattern_base {
    ($($path:ident).+) => {
        fn pattern(&self) -> &$crate::entities::pattern::shoot_pattern::ShootPattern {
            &self.$($path).+
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn copy(&self) -> &'static dyn $crate::entities::pattern::shoot_pattern::ShootPatternT {
            $crate::entities::pattern::shoot_pattern::leak(self.clone())
        }
    };
}

impl Default for ShootPattern {
    fn default() -> Self {
        Self::new_part()
    }
}

impl ShootPattern {
    /// The fields of `ShootPattern()`.
    pub fn new_part() -> ShootPattern {
        ShootPattern { shots: Cell::new(1), first_shot_delay: Cell::new(0.0), shot_delay: Cell::new(0.0) }
    }

    /// `new ShootPattern()`
    pub fn new() -> &'static ShootPattern {
        leak(Self::new_part())
    }
}

impl ShootPatternT for ShootPattern {
    fn pattern(&self) -> &ShootPattern {
        self
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn copy(&self) -> &'static dyn ShootPatternT {
        leak(self.clone())
    }
}
