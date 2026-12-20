// port of: Mindustry-160.8/core/src/mindustry/type/PayloadSeq.java

use std::cell::RefCell;

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::ctype::content::{ContentExt, ContentT};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::UnlockableT;
use crate::type_::payload_stack::PayloadStack;
use crate::vars::Vars;

/// `PayloadSeq`: counts of blocks and unit types (kept in insertion order; the Java `ObjectIntMap` is keyed by
/// object identity, so its iteration order is unspecified).
#[derive(Default)]
pub struct PayloadSeq {
    payloads: RefCell<Vec<(&'static dyn UnlockableT, i32)>>,
    total: std::cell::Cell<i32>,
}

fn same(a: &dyn ContentT, b: &dyn ContentT) -> bool {
    std::ptr::addr_eq(a as *const dyn ContentT, b as *const dyn ContentT)
}

impl PayloadSeq {
    /// `new PayloadSeq()`
    pub fn new() -> PayloadSeq {
        PayloadSeq::default()
    }

    /// `isEmpty()`
    pub fn is_empty(&self) -> bool {
        self.total.get() == 0
    }

    /// `any()`
    pub fn any(&self) -> bool {
        self.total.get() > 0
    }

    /// `total()`
    pub fn total(&self) -> i32 {
        self.total.get()
    }

    /// `add(UnlockableContent block)`
    pub fn add(&self, block: &'static dyn UnlockableT) {
        self.add_amount(Some(block), 1);
    }

    /// `add(UnlockableContent block, int amount)`
    pub fn add_amount(&self, block: Option<&'static dyn UnlockableT>, amount: i32) {
        let Some(block) = block else { return };
        let mut p = self.payloads.borrow_mut();
        match p.iter_mut().find(|(c, _)| same(*c, block)) {
            Some(e) => e.1 += amount,
            None => p.push((block, amount)),
        }
        self.total.set(self.total.get() + amount);
    }

    /// `remove(UnlockableContent block)`
    pub fn remove(&self, block: &'static dyn UnlockableT) {
        self.add_amount(Some(block), -1);
    }

    /// `remove(UnlockableContent block, int amount)`
    pub fn remove_amount(&self, block: &'static dyn UnlockableT, amount: i32) {
        self.add_amount(Some(block), -amount);
    }

    /// `remove(Seq<PayloadStack> stacks)`
    pub fn remove_stacks(&self, stacks: &[PayloadStack]) {
        for b in stacks {
            self.remove_amount(b.item, b.amount);
        }
    }

    /// `removeAll(Boolf<UnlockableContent> pred)`
    pub fn remove_all(&self, mut pred: impl FnMut(&'static dyn UnlockableT) -> bool) -> &PayloadSeq {
        let mut p = self.payloads.borrow_mut();
        let mut removed = 0;
        p.retain(|(c, n)| {
            if pred(*c) {
                removed += *n;
                false
            } else {
                true
            }
        });
        self.total.set(self.total.get() - removed);
        self
    }

    /// `clear()`
    pub fn clear(&self) {
        self.payloads.borrow_mut().clear();
        self.total.set(0);
    }

    /// `get(UnlockableContent block)`
    pub fn get(&self, block: &dyn ContentT) -> i32 {
        self.payloads.borrow().iter().find(|(c, _)| same(*c, block)).map_or(0, |e| e.1)
    }

    /// `contains(Seq<PayloadStack> stacks)`
    pub fn contains_stacks(&self, stacks: &[PayloadStack]) -> bool {
        !stacks.iter().any(|b| self.get(b.item) < b.amount)
    }

    /// `contains(UnlockableContent block, int amount)`
    pub fn contains_amount(&self, block: &dyn ContentT, amount: i32) -> bool {
        self.get(block) >= amount
    }

    /// `contains(UnlockableContent block)`
    pub fn contains(&self, block: &dyn ContentT) -> bool {
        self.get(block) >= 1
    }

    /// `contains(PayloadStack stack)`
    pub fn contains_stack(&self, stack: &PayloadStack) -> bool {
        self.get(stack.item) >= stack.amount
    }

    /// `write(Writes write)`
    pub fn write(&self, write: &mut Writes) {
        // IMPORTANT NOTICE: size is negated here because I changed the format of this class at some point
        // negated = new format
        let p = self.payloads.borrow();
        write.s(-(p.len() as i32));
        for (key, value) in p.iter() {
            write.b(key.get_content_type().ordinal());
            write.s(key.id.get() as i32);
            write.i(*value);
        }
    }

    /// `read(Reads read)`
    pub fn read(&self, read: &mut Reads) {
        self.total.set(0);
        self.payloads.borrow_mut().clear();
        let amount = read.s() as i32;
        if amount >= 0 {
            // old format, block only - can safely ignore, really
            for _ in 0..amount {
                let b = Vars::content().block_by_id(read.s() as i32);
                let n = read.i();
                self.add_amount(b.map(|b| b as &'static dyn UnlockableT), n);
            }
        } else {
            // new format
            for _ in 0..-amount {
                let ty = ContentType::all[read.ub() as usize];
                let id = read.s() as i32;
                let content = Vars::content().get_by_id(ty, id);
                let n = read.i();
                self.add_amount(content.and_then(Self::unlockable), n);
            }
        }
    }

    /// `(UnlockableContent)content`
    fn unlockable(c: &'static dyn ContentT) -> Option<&'static dyn UnlockableT> {
        match c.get_content_type() {
            ContentType::block => Some(crate::world::block::Block::of(c).this()),
            ContentType::unit => Some(crate::type_::unit_type::UnitType::of(c).this()),
            ContentType::item => c.find_class::<crate::type_::item::Item>().map(|i| i as &'static dyn UnlockableT),
            ContentType::liquid => Some(crate::type_::liquid::Liquid::of(c).this()),
            _ => None,
        }
    }
}
