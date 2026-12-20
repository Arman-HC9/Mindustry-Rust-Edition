// port of: Arc-160.8/arc-core/src/arc/scene/ui/layout/Scl.java

//! UI scaling (statics are thread-locals of the main thread).

use std::cell::Cell;

use crate::core::Core;

thread_local! {
    static SCL: Cell<f32> = const { Cell::new(-1.0) };
    static ADDITION: Cell<f32> = const { Cell::new(0.0) };
    static PRODUCT: Cell<f32> = const { Cell::new(1.0) };
}

const DEBUG_SCALE: f32 = 1.0;

pub struct Scl;

impl Scl {
    pub fn set_product(product: f32) {
        PRODUCT.with(|p| p.set(product));
        SCL.with(|s| s.set(-1.0));
    }

    pub fn set_addition(addition: f32) {
        ADDITION.with(|a| a.set(addition));
        SCL.with(|s| s.set(-1.0));
    }

    /// `scl()`
    pub fn scl1() -> f32 {
        Self::scl(1.0)
    }

    /// `scl(float amount)`
    pub fn scl(amount: f32) -> f32 {
        if SCL.with(|s| s.get()) < 0.0 {
            let product = PRODUCT.with(|p| p.get());
            //calculate scaling value if it hasn't been set yet
            let scl = if Core::app().is_desktop() || Core::app().is_web() {
                product
            } else {
                //mobile scaling
                let addition = ADDITION.with(|a| a.get());
                let r = crate::rt::java::math_round_d((Core::graphics().get_density() / 1.5 + addition) as f64 / 0.5);
                f32::max(r as f32 * 0.5, 1.0) * product
            };
            SCL.with(|s| s.set(scl));
        }
        amount * SCL.with(|s| s.get()) * DEBUG_SCALE
    }
}
