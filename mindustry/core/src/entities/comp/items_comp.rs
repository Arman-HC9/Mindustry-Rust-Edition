// port of: Mindustry-160.8/core/src/mindustry/entities/comp/ItemsComp.java

use arc_core::math::mathf::Mathf;
use mindustry_attrs::*;

use crate::gen_::*;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;

#[implements(Posc)]
#[component]
pub struct ItemsComp {
    #[init(ItemStack::new_default())]
    stack: ItemStack,
    #[transient]
    item_time: f32,
}

impl ItemsComp {
    /// `itemCapacity()`
    #[abstract_]
    pub fn item_capacity<E: Itemsc + ?Sized>(_this: &E) -> i32 {
        unreachable!()
    }

    /// `update()`
    pub fn update<E: Itemsc + ?Sized>(this: &E) {
        let cap = this.item_capacity();
        {
            let mut stack = this.stack();
            stack.amount = Mathf::clamp_int(stack.amount, 0, cap);
        }
        this.set_item_time(Mathf::lerp_delta(this.item_time(), Mathf::num(this.has_item()) as f32, 0.05));
    }

    /// `item()`
    pub fn item<E: Itemsc + ?Sized>(this: &E) -> &'static Item {
        this.stack().item
    }

    /// `clearItem()`
    pub fn clear_item<E: Itemsc + ?Sized>(this: &E) {
        this.stack().amount = 0;
    }

    /// `acceptsItem(Item item)`
    pub fn accepts_item<E: Itemsc + ?Sized>(this: &E, item: &'static Item) -> bool {
        !this.has_item() || {
            let (sitem, amount) = {
                let s = this.stack();
                (s.item, s.amount)
            };
            std::ptr::eq(item, sitem) && amount.wrapping_add(1) <= this.item_capacity()
        }
    }

    /// `hasItem()`
    pub fn has_item<E: Itemsc + ?Sized>(this: &E) -> bool {
        this.stack().amount > 0
    }

    /// `addItem(Item item)`
    pub fn add_item<E: Itemsc + ?Sized>(this: &E, item: &'static Item) {
        this.add_item_amount(item, 1);
    }

    /// `addItem(Item item, int amount)`
    pub fn add_item_amount<E: Itemsc + ?Sized>(this: &E, item: &'static Item, amount: i32) {
        let cap = this.item_capacity();
        let mut stack = this.stack();
        stack.amount = if std::ptr::eq(stack.item, item) { stack.amount.wrapping_add(amount) } else { amount };
        stack.item = item;
        stack.amount = Mathf::clamp_int(stack.amount, 0, cap);
    }

    /// `maxAccepted(Item item)`
    pub fn max_accepted<E: Itemsc + ?Sized>(this: &E, item: &'static Item) -> i32 {
        let cap = this.item_capacity();
        let s = this.stack();
        if !std::ptr::eq(s.item, item) && s.amount > 0 { 0 } else { cap.wrapping_sub(s.amount) }
    }
}
