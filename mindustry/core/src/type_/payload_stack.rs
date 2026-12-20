// port of: Mindustry-160.8/core/src/mindustry/type/PayloadStack.java

use crate::content::blocks::Blocks;
use crate::ctype::content::ContentExt;
use crate::ctype::unlockable_content::UnlockableT;

/// `PayloadStack`: a block or unit type and an amount.
#[derive(Clone, Copy)]
pub struct PayloadStack {
    pub item: &'static dyn UnlockableT,
    pub amount: i32,
}

impl PayloadStack {
    /// `PayloadStack(UnlockableContent item, int amount)`
    pub fn new(item: &'static dyn UnlockableT, amount: i32) -> PayloadStack {
        PayloadStack { item, amount }
    }

    /// `PayloadStack(UnlockableContent item)`
    pub fn new_item(item: &'static dyn UnlockableT) -> PayloadStack {
        PayloadStack { item, amount: 1 }
    }

    /// `PayloadStack()`
    pub fn new_default() -> PayloadStack {
        PayloadStack { item: Blocks::router(), amount: 1 }
    }

    /// `with(Object... items)`: `(content, amount)` pairs (the Java `Number.intValue()` is done by the caller).
    pub fn with(items: &[(&'static dyn UnlockableT, i32)]) -> Vec<PayloadStack> {
        items.iter().map(|&(item, amount)| PayloadStack::new(item, amount)).collect()
    }

    /// `list(Object... items)`
    pub fn list(items: &[(&'static dyn UnlockableT, i32)]) -> Vec<PayloadStack> {
        Self::with(items)
    }

    /// `compareTo(PayloadStack stack)`
    pub fn compare_to(&self, stack: &PayloadStack) -> i32 {
        self.item.compare_to(stack.item)
    }
}

impl PartialEq for PayloadStack {
    /// `equals(Object o)`
    fn eq(&self, stack: &PayloadStack) -> bool {
        stack.amount == self.amount && std::ptr::addr_eq(self.item as *const dyn UnlockableT, stack.item as *const dyn UnlockableT)
    }
}

impl std::fmt::Display for PayloadStack {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BlockStack{{item={}, amount={}}}", self.item.to_string_(), self.amount)
    }
}
