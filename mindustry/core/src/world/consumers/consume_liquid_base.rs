// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeLiquidBase.java

use std::cell::Cell;

use crate::type_::liquid::LiquidT;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `ConsumeLiquidBase` (abstract)
pub struct ConsumeLiquidBase {
    pub consume: Consume,
    /// amount used per frame
    pub amount: Cell<f32>,
}

/// The liquid consumers of a single liquid kind.
pub trait ConsumeLiquidBaseT: ConsumeT {
    fn liquid_base(&self) -> &ConsumeLiquidBase;

    /// `consumes(Liquid liquid)`
    fn consumes(&self, liquid: &'static dyn LiquidT) -> bool;
}

impl ConsumeLiquidBase {
    /// `ConsumeLiquidBase(float amount)`
    pub fn new(amount: f32) -> ConsumeLiquidBase {
        ConsumeLiquidBase { consume: Consume::new(), amount: Cell::new(amount) }
    }

    /// `ConsumeLiquidBase()`
    pub fn new_default() -> ConsumeLiquidBase {
        Self::new(0.0)
    }

    /// `apply(Block block)`
    pub fn apply_base(&self, block: &'static dyn BlockT) {
        block.has_liquids.set(true);
    }
}
