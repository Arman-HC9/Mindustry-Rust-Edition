// port of: Mindustry-160.8/core/src/mindustry/type/ItemSeq.java

// PORT-INCOMPLETE: add(ItemModule) is ItemModule::add_to_seq (ItemModule.each).

use arc_core::rt::reflect::{self as r, Class, ClassOf, FromValue, Reflect, ToValue, Value};
use arc_core::struct_::seq::Seq;
use arc_core::util::serialization::json::{JResult, Json, JsonSerializable};
use arc_core::util::serialization::json_value::JsonValue;

use crate::io::json_io::JsonIO;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::vars::Vars;

/// `ItemSeq`
#[derive(Clone)]
pub struct ItemSeq {
    values: Vec<i32>,
    pub total: i32,
}

impl Default for ItemSeq {
    fn default() -> Self {
        ItemSeq { values: vec![0; Vars::content().items_size() as usize], total: 0 }
    }
}

impl ItemSeq {
    /// `ItemSeq()`
    pub fn new() -> ItemSeq {
        ItemSeq::default()
    }

    /// `ItemSeq(Seq<ItemStack> stacks)`
    pub fn from_stacks(stacks: &Seq<ItemStack>) -> ItemSeq {
        let mut s = ItemSeq::new();
        for stack in stacks.iter() {
            s.add_stack(stack);
        }
        s
    }

    /// `checkNegative()`
    pub fn check_negative(&mut self) {
        for v in self.values.iter_mut() {
            if *v < 0 {
                *v = 0;
            }
        }
    }

    /// `copy()`
    pub fn copy(&self) -> ItemSeq {
        self.clone()
    }

    /// `each(ItemConsumer cons)`
    pub fn each(&self, mut cons: impl FnMut(&'static Item, i32)) {
        for i in 0..self.values.len() {
            if self.values[i] != 0 {
                cons(Vars::content().item(i as i32).expect("NullPointerException"), self.values[i]);
            }
        }
    }

    /// `clear()`
    pub fn clear(&mut self) {
        self.total = 0;
        self.values.fill(0);
    }

    /// `toSeq()`
    pub fn to_seq(&self) -> Seq<ItemStack> {
        let mut out = Seq::new();
        for i in 0..self.values.len() {
            if self.values[i] != 0 {
                out.add(ItemStack::new(Vars::content().item(i as i32).expect("NullPointerException"), self.values[i]));
            }
        }
        out
    }

    /// `toArray()`
    pub fn to_array(&self) -> Vec<ItemStack> {
        self.to_seq().items
    }

    /// `min(int number)`
    pub fn min(&mut self, number: i32) {
        for item in Vars::content().items() {
            self.set(item, self.get(item).min(number));
        }
    }

    /// `has(Item item)`
    pub fn has(&self, item: &Item) -> bool {
        self.values[item.id.get() as usize] > 0
    }

    /// `has(ItemSeq seq)`
    pub fn has_seq(&self, seq: &ItemSeq) -> bool {
        for i in 0..self.values.len() {
            if seq.values[i] > self.values[i] {
                return false;
            }
        }
        true
    }

    /// `has(Item item, int amount)`
    pub fn has_amount(&self, item: &Item, amount: i32) -> bool {
        self.values[item.id.get() as usize] >= amount
    }

    /// `get(Item item)`
    pub fn get(&self, item: &Item) -> i32 {
        self.values[item.id.get() as usize]
    }

    /// `set(Item item, int amount)`
    pub fn set(&mut self, item: &Item, amount: i32) {
        self.add_amount(item, amount.wrapping_sub(self.values[item.id.get() as usize]));
    }

    /// `add(ItemStack[] stacks)`
    pub fn add_stacks(&mut self, stacks: &[ItemStack]) {
        for s in stacks {
            self.add_stack(s);
        }
    }

    /// `add(ItemSeq seq)`
    pub fn add_seq(&mut self, seq: &ItemSeq) {
        seq.each(|item, amount| self.add_amount(item, amount));
    }

    /// `add(ItemStack stack)`
    pub fn add_stack(&mut self, stack: &ItemStack) {
        self.add_amount(stack.item, stack.amount);
    }

    /// `add(Item item)`
    pub fn add(&mut self, item: &Item) {
        self.add_amount(item, 1);
    }

    /// `add(Item item, int amount)`
    pub fn add_amount(&mut self, item: &Item, amount: i32) {
        let id = item.id.get() as usize;
        // data patches can change item array length
        if id >= self.values.len() {
            return;
        }
        self.values[id] = self.values[id].wrapping_add(amount);
        self.total = self.total.wrapping_add(amount);
    }

    /// `remove(ItemStack stack)`
    pub fn remove_stack(&mut self, stack: &ItemStack) {
        self.add_amount(stack.item, stack.amount.wrapping_neg());
    }

    /// `remove(Item item)`
    pub fn remove(&mut self, item: &Item) {
        self.add_amount(item, -1);
    }

    /// `remove(Item item, int amount)`
    pub fn remove_amount(&mut self, item: &Item, amount: i32) {
        self.add_amount(item, amount.wrapping_neg());
    }

    /// `iterator()`
    pub fn iter(&self) -> impl Iterator<Item = ItemStack> {
        self.to_seq().items.into_iter()
    }
}

impl JsonSerializable for ItemSeq {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        for item in Vars::content().items() {
            let v = self.values[item.id.get() as usize];
            if v != 0 {
                json.write_value_named(&item.name, &Value::Int(v))?;
            }
        }
        Ok(())
    }

    fn read(&mut self, _json: &mut Json, json_data: &JsonValue) -> JResult<()> {
        self.total = 0;
        for item in Vars::content().items() {
            let v = json_data.get_int_or(&item.name, 0);
            self.values[item.id.get() as usize] = v;
            self.total = self.total.wrapping_add(v);
        }
        Ok(())
    }
}

impl std::fmt::Display for ItemSeq {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&JsonIO::print(&JsonIO::write(&self.to_value())))
    }
}

/// `mindustry.type.ItemSeq` for reflection (JsonSerializable).
pub static ITEM_SEQ_CLASS: Class =
    Class { new_instance: Some(|| Value::obj(ItemSeq::new())), ..Class::plain("mindustry.type.ItemSeq", Some(&r::OBJECT)) };

impl Reflect for ItemSeq {
    fn get_class(&self) -> &'static Class {
        &ITEM_SEQ_CLASS
    }

    fn as_json_serializable(&mut self) -> Option<&mut dyn JsonSerializable> {
        Some(self)
    }
}

impl ClassOf for ItemSeq {
    const CLASS: &'static Class = &ITEM_SEQ_CLASS;
}

impl ToValue for ItemSeq {
    fn to_value(&self) -> Value {
        Value::obj(self.clone())
    }
}

impl FromValue for ItemSeq {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Obj(o) => o.borrow().downcast_ref::<ItemSeq>().expect("ClassCastException").clone(),
            _ => panic!("IllegalArgumentException: expected ItemSeq"),
        }
    }
}
