// port of: Mindustry-160.8/core/src/mindustry/type/ItemStack.java

//! Port notes: a value type (`Clone`); owners that Java code mutates in place keep it in a `RefCell`. `ItemStack[]`
//! is `Vec<ItemStack>`; `with(Object...)` takes `(item, amount)` pairs.

use std::cmp::Ordering;
use std::fmt;

use arc_core::math::mathf::Mathf;

use crate::content::items::Items;
use crate::ctype::content::{same, ContentExt};
use crate::type_::item::Item;

#[derive(Clone, mindustry_attrs::Reflect)]
#[java(class = "mindustry.type.ItemStack", equals = "ItemStack::java_equals")]
pub struct ItemStack {
    pub item: &'static Item,
    pub amount: i32,
}

impl ItemStack {
    /// `empty`
    pub const empty: &'static [ItemStack] = &[];

    /// `ItemStack(Item item, int amount)` with a non-null item.
    pub fn new(item: &'static Item, amount: i32) -> ItemStack {
        ItemStack { item, amount }
    }

    /// `ItemStack(Item item, int amount)`: a null item is `Items.copper`.
    pub fn new_nullable(item: Option<&'static Item>, amount: i32) -> ItemStack {
        ItemStack { item: item.unwrap_or_else(Items::copper), amount }
    }

    /// `ItemStack()`: serialization only (prevent nulls).
    pub fn new_default() -> ItemStack {
        ItemStack { item: Items::copper(), amount: 0 }
    }

    pub fn set(&mut self, item: &'static Item, amount: i32) -> &mut Self {
        self.item = item;
        self.amount = amount;
        self
    }

    pub fn copy(&self) -> ItemStack {
        ItemStack::new(self.item, self.amount)
    }

    /// `equals(ItemStack other)`
    pub fn equals(&self, other: Option<&ItemStack>) -> bool {
        other.is_some_and(|o| same(o.item, self.item) && o.amount == self.amount)
    }

    pub fn mult(stacks: &[ItemStack], amount: f32) -> Vec<ItemStack> {
        stacks.iter().map(|s| ItemStack::new(s.item, Mathf::round(s.amount as f32 * amount))).collect()
    }

    /// `with(Object... items)`
    pub fn with(items: &[(&'static Item, i32)]) -> Vec<ItemStack> {
        items.iter().map(|(i, a)| ItemStack::new(i, *a)).collect()
    }

    /// `list(Object... items)`
    pub fn list(items: &[(&'static Item, i32)]) -> Vec<ItemStack> {
        Self::with(items)
    }

    /// `copy(ItemStack[] stacks)`
    pub fn copy_all(stacks: &[ItemStack]) -> Vec<ItemStack> {
        stacks.iter().map(ItemStack::copy).collect()
    }

    /// `compareTo(ItemStack itemStack)`
    pub fn compare_to(&self, item_stack: &ItemStack) -> i32 {
        self.item.compare_to(item_stack.item)
    }
}

impl PartialEq for ItemStack {
    fn eq(&self, o: &Self) -> bool {
        o.amount == self.amount && same(self.item, o.item)
    }
}

impl PartialOrd for ItemStack {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.compare_to(other).cmp(&0))
    }
}

impl fmt::Display for ItemStack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.item.to_string_(), self.amount)
    }
}

impl fmt::Debug for ItemStack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Default for ItemStack {
    /// `ItemStack()`
    fn default() -> Self {
        ItemStack::new_default()
    }
}

impl ItemStack {
    /// `equals(Object o)`
    pub fn java_equals(&self, stack: &ItemStack) -> bool {
        stack.amount == self.amount && std::ptr::eq(self.item, stack.item)
    }
}
