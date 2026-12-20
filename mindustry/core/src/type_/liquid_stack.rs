// port of: Mindustry-160.8/core/src/mindustry/type/LiquidStack.java

// PORT-INCOMPLETE: `LiquidStack()` (serialization only) defaults to `Liquids.water` (Liquids not ported yet).

//! Port notes: a value type like `ItemStack`; `with(Object...)` takes `(liquid, amount)` pairs.

use std::fmt;

use crate::ctype::content::{same, ContentExt};
use crate::type_::liquid::LiquidT;

#[derive(Clone)]
pub struct LiquidStack {
    pub liquid: &'static dyn LiquidT,
    pub amount: f32,
}

impl LiquidStack {
    /// `empty`
    pub const empty: &'static [LiquidStack] = &[];

    pub fn new(liquid: &'static dyn LiquidT, amount: f32) -> LiquidStack {
        LiquidStack { liquid, amount }
    }

    pub fn set(&mut self, liquid: &'static dyn LiquidT, amount: f32) -> &mut Self {
        self.liquid = liquid;
        self.amount = amount;
        self
    }

    pub fn copy(&self) -> LiquidStack {
        LiquidStack::new(self.liquid, self.amount)
    }

    /// `equals(LiquidStack other)`
    pub fn equals(&self, other: Option<&LiquidStack>) -> bool {
        other.is_some_and(|o| same(o.liquid, self.liquid) && o.amount == self.amount)
    }

    pub fn mult(stacks: &[LiquidStack], amount: f32) -> Vec<LiquidStack> {
        stacks.iter().map(|s| LiquidStack::new(s.liquid, s.amount * amount)).collect()
    }

    /// `with(Object... items)`
    pub fn with(items: &[(&'static dyn LiquidT, f32)]) -> Vec<LiquidStack> {
        items.iter().map(|(l, a)| LiquidStack::new(*l, *a)).collect()
    }

    /// `list(Object... items)`
    pub fn list(items: &[(&'static dyn LiquidT, f32)]) -> Vec<LiquidStack> {
        Self::with(items)
    }

    /// `compareTo(LiquidStack liquidStack)`
    pub fn compare_to(&self, liquid_stack: &LiquidStack) -> i32 {
        self.liquid.compare_to(liquid_stack.liquid)
    }
}

impl PartialEq for LiquidStack {
    fn eq(&self, o: &Self) -> bool {
        same(o.liquid, self.liquid) && o.amount == self.amount
    }
}

impl fmt::Display for LiquidStack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LiquidStack{{liquid={}, amount={}}}", self.liquid.to_string_(), arc_core::rt::java::float_to_string(self.amount))
    }
}
