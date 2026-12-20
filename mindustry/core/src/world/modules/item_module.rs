// port of: Mindustry-160.8/core/src/mindustry/world/modules/ItemModule.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::windowed_mean::WindowedMean;
use arc_core::rt::global::Global;
use arc_core::struct_::bits::Bits;
use arc_core::util::interval::Interval;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::type_::item::Item;
use crate::type_::item_seq::ItemSeq;
use crate::type_::item_stack::ItemStack;
use crate::vars::Vars;
use crate::world::modules::block_module::BlockModule;

/// The static flow caches shared by every module (`cacheFlow`, `cacheSums`, `displayFlow`, `cacheBits`, `flowTimer`).
struct FlowStatics {
    cache_flow: Option<Vec<WindowedMean>>,
    cache_sums: Option<Vec<f32>>,
    display_flow: Option<Vec<f32>>,
    cache_bits: Bits,
    flow_timer: Interval,
}

static FLOW: Global<FlowStatics> = Global::lazy(|| FlowStatics {
    cache_flow: None,
    cache_sums: None,
    display_flow: None,
    cache_bits: Bits::new(),
    flow_timer: Interval::with_capacity(2),
});

/// `ItemModule`
#[derive(Clone)]
pub struct ItemModuleData {
    items: Vec<i32>,
    total: i32,
    take_rotation: i32,
    /// `flow != null`: the module shares the static flow windows (`flow = cacheFlow`).
    flow: bool,
}

impl Default for ItemModuleData {
    fn default() -> Self {
        ItemModuleData { items: vec![0; Vars::content().items_size() as usize], total: 0, take_rotation: 0, flow: false }
    }
}

#[allow(non_upper_case_globals)]
impl ItemModuleData {
    /// Total number of samples of flow rate that are taken.
    pub const flowWindowSize: i32 = 12;
    /// Interval between which samples are added to the window, in ticks.
    pub const flowPollInterval: f32 = 10.0;
    /// Visual refresh rate of the value, in ticks. Doesn't affect values, just reduces high-frequency flickering.
    pub const flowVisualRefreshInterval: f32 = 15.0;

    /// `set(ItemModule other)`
    pub fn set_module(&mut self, other: &ItemModuleData) {
        self.total = other.total;
        self.take_rotation = other.take_rotation;
        let n = self.items.len();
        self.items.copy_from_slice(&other.items[..n]);
    }

    /// `updateFlow()`
    pub fn update_flow(&mut self) {
        let st = FLOW.get();
        // update the flow at N fps at most
        if st.flow_timer.get_id(1, Self::flowPollInterval) {
            let len = Vars::content().items_size() as usize;
            if self.items.len() != len {
                self.items.resize(len, 0);
            }

            if !self.flow || st.cache_flow.as_ref().map_or(0, |f| f.len()) != len || st.cache_sums.is_none() || st.cache_flow.is_none() {
                if st.cache_flow.as_ref().is_none_or(|f| f.len() != self.items.len()) {
                    st.cache_flow = Some((0..self.items.len()).map(|_| WindowedMean::new(Self::flowWindowSize)).collect());
                    st.cache_sums = Some(vec![0.0; self.items.len()]);
                    st.display_flow = Some(vec![0.0; self.items.len()]);
                } else {
                    for f in st.cache_flow.as_mut().unwrap().iter_mut() {
                        f.reset();
                    }
                    st.cache_sums.as_mut().unwrap().fill(0.0);
                    st.cache_bits.clear();
                }

                st.display_flow.as_mut().unwrap().fill(-1.0);

                self.flow = true;
            }

            let update_flow = st.flow_timer.get(Self::flowVisualRefreshInterval);

            let flow = st.cache_flow.as_mut().unwrap();
            let sums = st.cache_sums.as_mut().unwrap();
            let display = st.display_flow.as_mut().unwrap();
            for i in 0..self.items.len() {
                flow[i].add(sums[i]);
                if sums[i] > 0.0 {
                    st.cache_bits.set(i as i32);
                }
                sums[i] = 0.0;

                if update_flow {
                    display[i] = if flow[i].has_enough_data() { flow[i].mean() / Self::flowPollInterval } else { -1.0 };
                }
            }
        }
    }

    /// `stopFlow()`
    pub fn stop_flow(&mut self) {
        self.flow = false;
    }

    /// `length()`
    pub fn length(&self) -> i32 {
        self.items.len() as i32
    }

    /// @return a specific item's flow rate in items/s; any value < 0 means not ready.
    /// `getFlowRate(Item item)`
    pub fn get_flow_rate(&self, item: &Item) -> f32 {
        if !self.flow {
            return -1.0;
        }
        match &FLOW.get().display_flow {
            Some(d) => d[item.id.get() as usize] * 60.0,
            None => -1.0,
        }
    }

    /// `hasFlowItem(Item item)`
    pub fn has_flow_item(&self, item: &Item) -> bool {
        self.flow && FLOW.get().cache_bits.get(item.id.get() as i32)
    }

    /// `each(ItemConsumer cons)`
    pub fn each(&self, mut cons: impl FnMut(&'static Item, i32)) {
        for i in 0..self.items.len() {
            if self.items[i] != 0 {
                cons(Vars::content().item(i as i32).expect("NullPointerException"), self.items[i]);
            }
        }
    }

    /// `sum(ItemCalculator calc)`
    pub fn sum(&self, mut calc: impl FnMut(&'static Item, i32) -> f32) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..self.items.len() {
            if self.items[i] > 0 {
                sum += calc(Vars::content().item(i as i32).expect("NullPointerException"), self.items[i]);
            }
        }
        sum
    }

    /// `has(int id)`
    pub fn has_id(&self, id: i32) -> bool {
        self.items[id as usize] > 0
    }

    /// `has(Item item)`
    pub fn has(&self, item: &Item) -> bool {
        self.get(item) > 0
    }

    /// `has(Item item, int amount)`
    pub fn has_amount(&self, item: &Item, amount: i32) -> bool {
        self.get(item) >= amount
    }

    /// `has(ItemStack[] stacks)`
    pub fn has_stacks(&self, stacks: &[ItemStack]) -> bool {
        stacks.iter().all(|stack| self.has_amount(stack.item, stack.amount))
    }

    /// `has(ItemSeq items)`
    pub fn has_seq(&self, items: &ItemSeq) -> bool {
        Vars::content().items().into_iter().all(|item| self.has_amount(item, items.get(item)))
    }

    /// `has(ItemStack[] stacks, float multiplier)`
    pub fn has_stacks_mult(&self, stacks: &[ItemStack], multiplier: f32) -> bool {
        for stack in stacks {
            if stack.item.id.get() as usize >= self.items.len()
                || !self.has_amount(stack.item, arc_core::rt::java::math_round_f(stack.amount as f32 * multiplier))
            {
                return false;
            }
        }
        true
    }

    /// Returns true if this entity has at least one of each item in each stack.
    /// `hasOne(ItemStack[] stacks)`
    pub fn has_one(&self, stacks: &[ItemStack]) -> bool {
        stacks.iter().all(|stack| self.has_amount(stack.item, 1))
    }

    /// `empty()`
    pub fn empty(&self) -> bool {
        self.total == 0
    }

    /// `total()`
    pub fn total(&self) -> i32 {
        self.total
    }

    /// `any()`
    pub fn any(&self) -> bool {
        self.total > 0
    }

    /// `first()`
    pub fn first(&self) -> Option<&'static Item> {
        let i = self.items.iter().position(|&v| v > 0)?;
        Vars::content().item(i as i32)
    }

    /// `take()`
    pub fn take(&mut self) -> Option<&'static Item> {
        let len = self.items.len() as i32;
        for i in 0..len {
            let mut index = i.wrapping_add(self.take_rotation);
            if index >= len {
                index -= len;
            }
            if self.items[index as usize] > 0 {
                self.items[index as usize] -= 1;
                self.total -= 1;
                self.take_rotation = index + 1;
                return Vars::content().item(index);
            }
        }
        None
    }

    /// `get(int id)`
    pub fn get_id(&self, id: i32) -> i32 {
        self.items[id as usize]
    }

    /// `get(Item item)`
    pub fn get(&self, item: &Item) -> i32 {
        self.items[item.id.get() as usize]
    }

    /// `set(Item item, int amount)`
    pub fn set(&mut self, item: &Item, amount: i32) {
        let id = item.id.get() as usize;
        self.total = self.total.wrapping_add(amount.wrapping_sub(self.items[id]));
        self.items[id] = amount;
    }

    /// `add(Iterable<ItemStack> stacks)`
    pub fn add_stacks(&mut self, stacks: &[ItemStack]) {
        for stack in stacks {
            self.add(stack.item, stack.amount);
        }
    }

    /// `add(ItemSeq stacks)`
    pub fn add_seq(&mut self, stacks: &ItemSeq) {
        stacks.each(|item, amount| self.add(item, amount));
    }

    /// `add(ItemModule items)`
    pub fn add_module(&mut self, items: &ItemModuleData) {
        for i in 0..items.items.len() {
            self.add_index(i, items.items[i]);
        }
    }

    /// `add(Item item, int amount)`
    pub fn add(&mut self, item: &Item, amount: i32) {
        self.add_index(item.id.get() as usize, amount);
    }

    /// `add(int item, int amount)`
    fn add_index(&mut self, item: usize, amount: i32) {
        self.items[item] = self.items[item].wrapping_add(amount);
        self.total = self.total.wrapping_add(amount);
        if self.flow {
            FLOW.get().cache_sums.as_mut().expect("NullPointerException")[item] += amount as f32;
        }
    }

    /// `handleFlow(Item item, int amount)`
    pub fn handle_flow(&mut self, item: &Item, amount: i32) {
        if self.flow {
            FLOW.get().cache_sums.as_mut().expect("NullPointerException")[item.id.get() as usize] += amount as f32;
        }
    }

    /// `undoFlow(Item item)`
    pub fn undo_flow(&mut self, item: &Item) {
        if self.flow {
            FLOW.get().cache_sums.as_mut().expect("NullPointerException")[item.id.get() as usize] -= 1.0;
        }
    }

    /// `remove(Item item, int amount)`
    pub fn remove(&mut self, item: &Item, amount: i32) {
        let id = item.id.get() as usize;
        let amount = amount.min(self.items[id]);

        self.items[id] -= amount;
        self.total = self.total.wrapping_sub(amount);
    }

    /// `remove(ItemStack[] stacks)`
    pub fn remove_stacks(&mut self, stacks: &[ItemStack]) {
        for stack in stacks {
            self.remove(stack.item, stack.amount);
        }
    }

    /// `remove(ItemSeq stacks)`
    pub fn remove_seq(&mut self, stacks: &ItemSeq) {
        stacks.each(|item, amount| self.remove(item, amount));
    }

    /// `remove(ItemStack stack)`
    pub fn remove_stack(&mut self, stack: &ItemStack) {
        self.remove(stack.item, stack.amount);
    }

    /// `clear()`
    pub fn clear(&mut self) {
        self.items.fill(0);
        self.total = 0;
    }

    /// `checkArrayCapacity(int size)`
    pub fn check_array_capacity(&mut self, size: i32) {
        if self.items.len() != size as usize {
            self.items.resize(size as usize, 0);
        }
        let st = FLOW.get();
        st.cache_flow = None;
        st.cache_sums = None;
        st.display_flow = None;
        self.flow = false;
    }

    /// `ItemSeq.add(ItemModule itemModule)`
    pub fn add_to_seq(&self, seq: &mut ItemSeq) {
        self.each(|item, amount| seq.add_amount(item, amount));
    }
}

impl BlockModule for ItemModuleData {
    fn write(&self, write: &mut Writes) {
        let amount = self.items.iter().filter(|&&i| i > 0).count() as i32;

        write.s(amount);

        for i in 0..self.items.len() {
            if self.items[i] > 0 {
                write.s(i as i32); // item ID
                write.i(self.items[i]); // item amount
            }
        }
    }

    fn read_legacy(&mut self, read: &mut Reads, legacy: bool) {
        // just in case, reset items
        self.items.fill(0);
        let count = if legacy { read.ub() } else { read.s() as i32 };
        self.total = 0;

        for _ in 0..count {
            let itemid = if legacy { read.ub() } else { read.s() as i32 };
            let itemamount = read.i();
            if let Some(item) = Vars::content().item(itemid) {
                self.items[item.id.get() as usize] = itemamount;
                self.total = self.total.wrapping_add(itemamount);
            }
        }
    }
}

impl std::fmt::Display for ItemModuleData {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut res = String::from("ItemModule{");
        let mut any = false;
        let items = Vars::content().items();
        for i in 0..self.items.len() {
            if self.items[i] != 0 {
                res.push_str(&format!("{}:{},", items[i].name, self.items[i]));
                any = true;
            }
        }
        if any {
            res.pop();
        }
        res.push('}');
        f.write_str(&res)
    }
}

/// `ItemModule`: a reference to the module (Java object identity: buildings of a core network share one module;
/// `clone()` shares, `copy()` duplicates).
#[derive(Clone)]
pub struct ItemModule(Rc<RefCell<ItemModuleData>>);

impl Default for ItemModule {
    fn default() -> Self {
        ItemModule::new()
    }
}

#[allow(non_upper_case_globals)]
impl ItemModule {
    pub const flowWindowSize: i32 = ItemModuleData::flowWindowSize;
    pub const flowPollInterval: f32 = ItemModuleData::flowPollInterval;
    pub const flowVisualRefreshInterval: f32 = ItemModuleData::flowVisualRefreshInterval;

    /// The static field `empty`: a shared empty module (created at first use, when the items exist).
    pub fn empty_module() -> &'static ItemModule {
        static EMPTY: Global<Option<&'static ItemModule>> = Global::lazy(|| None);
        EMPTY.get().get_or_insert_with(|| Box::leak(Box::new(ItemModule::new())))
    }

    /// `ItemModule()`
    pub fn new() -> ItemModule {
        ItemModule(Rc::new(RefCell::new(ItemModuleData::default())))
    }

    /// `a == b` (the same module object)
    pub fn same(&self, other: &ItemModule) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// `copy()`
    pub fn copy(&self) -> ItemModule {
        let out = ItemModule::new();
        out.set_module(self);
        out
    }

    /// `set(ItemModule other)`
    pub fn set_module(&self, other: &ItemModule) {
        if self.same(other) {
            return;
        }
        self.0.borrow_mut().set_module(&other.0.borrow());
    }

    /// `add(ItemModule items)`
    pub fn add_module(&self, items: &ItemModule) {
        if self.same(items) {
            let copy = items.copy();
            self.0.borrow_mut().add_module(&copy.0.borrow());
        } else {
            self.0.borrow_mut().add_module(&items.0.borrow());
        }
    }

    /// `each(ItemConsumer cons)`: the amounts are read live, so that the callback may change the module
    pub fn each(&self, mut cons: impl FnMut(&'static Item, i32)) {
        let mut i = 0;
        loop {
            let amount = {
                let d = self.0.borrow();
                if i >= d.length() as usize {
                    break;
                }
                d.get_id(i as i32)
            };
            if amount != 0 {
                cons(Vars::content().item(i as i32).expect("NullPointerException"), amount);
            }
            i += 1;
        }
    }

    /// `sum(ItemCalculator calc)`
    pub fn sum(&self, mut calc: impl FnMut(&'static Item, i32) -> f32) -> f32 {
        let mut sum = 0.0f32;
        let mut i = 0;
        loop {
            let amount = {
                let d = self.0.borrow();
                if i >= d.length() as usize {
                    break;
                }
                d.get_id(i as i32)
            };
            if amount > 0 {
                sum += calc(Vars::content().item(i as i32).expect("NullPointerException"), amount);
            }
            i += 1;
        }
        sum
    }

    /// `add(Iterable<ItemStack> stacks)`
    pub fn add_stacks(&self, stacks: &[ItemStack]) {
        for stack in stacks {
            self.add(stack.item, stack.amount);
        }
    }

    /// `add(ItemSeq stacks)`
    pub fn add_seq(&self, stacks: &ItemSeq) {
        stacks.each(|item, amount| self.add(item, amount));
    }

    /// `ItemSeq.add(ItemModule itemModule)`
    pub fn add_to_seq(&self, seq: &mut ItemSeq) {
        self.each(|item, amount| seq.add_amount(item, amount));
    }

    pub fn update_flow(&self) {
        self.0.borrow_mut().update_flow()
    }

    pub fn stop_flow(&self) {
        self.0.borrow_mut().stop_flow()
    }

    pub fn length(&self) -> i32 {
        self.0.borrow().length()
    }

    pub fn get_flow_rate(&self, item: &Item) -> f32 {
        self.0.borrow().get_flow_rate(item)
    }

    pub fn has_flow_item(&self, item: &Item) -> bool {
        self.0.borrow().has_flow_item(item)
    }

    pub fn has_id(&self, id: i32) -> bool {
        self.0.borrow().has_id(id)
    }

    pub fn has(&self, item: &Item) -> bool {
        self.0.borrow().has(item)
    }

    pub fn has_amount(&self, item: &Item, amount: i32) -> bool {
        self.0.borrow().has_amount(item, amount)
    }

    pub fn has_stacks(&self, stacks: &[ItemStack]) -> bool {
        self.0.borrow().has_stacks(stacks)
    }

    pub fn has_seq(&self, items: &ItemSeq) -> bool {
        self.0.borrow().has_seq(items)
    }

    pub fn has_stacks_mult(&self, stacks: &[ItemStack], multiplier: f32) -> bool {
        self.0.borrow().has_stacks_mult(stacks, multiplier)
    }

    pub fn has_one(&self, stacks: &[ItemStack]) -> bool {
        self.0.borrow().has_one(stacks)
    }

    pub fn empty(&self) -> bool {
        self.0.borrow().empty()
    }

    pub fn total(&self) -> i32 {
        self.0.borrow().total()
    }

    pub fn any(&self) -> bool {
        self.0.borrow().any()
    }

    pub fn first(&self) -> Option<&'static Item> {
        self.0.borrow().first()
    }

    pub fn take(&self) -> Option<&'static Item> {
        self.0.borrow_mut().take()
    }

    pub fn get_id(&self, id: i32) -> i32 {
        self.0.borrow().get_id(id)
    }

    pub fn get(&self, item: &Item) -> i32 {
        self.0.borrow().get(item)
    }

    pub fn set(&self, item: &Item, amount: i32) {
        self.0.borrow_mut().set(item, amount)
    }

    pub fn add(&self, item: &Item, amount: i32) {
        self.0.borrow_mut().add(item, amount)
    }

    pub fn handle_flow(&self, item: &Item, amount: i32) {
        self.0.borrow_mut().handle_flow(item, amount)
    }

    pub fn undo_flow(&self, item: &Item) {
        self.0.borrow_mut().undo_flow(item)
    }

    pub fn remove(&self, item: &Item, amount: i32) {
        self.0.borrow_mut().remove(item, amount)
    }

    pub fn remove_stacks(&self, stacks: &[ItemStack]) {
        self.0.borrow_mut().remove_stacks(stacks)
    }

    pub fn remove_seq(&self, stacks: &ItemSeq) {
        self.0.borrow_mut().remove_seq(stacks)
    }

    pub fn remove_stack(&self, stack: &ItemStack) {
        self.0.borrow_mut().remove_stack(stack)
    }

    pub fn clear(&self) {
        self.0.borrow_mut().clear()
    }

    pub fn check_array_capacity(&self, size: i32) {
        self.0.borrow_mut().check_array_capacity(size)
    }
}

impl BlockModule for ItemModule {
    fn write(&self, write: &mut Writes) {
        BlockModule::write(&*self.0.borrow(), write)
    }

    fn read_legacy(&mut self, read: &mut Reads, legacy: bool) {
        self.0.borrow_mut().read_legacy(read, legacy)
    }
}

impl std::fmt::Display for ItemModule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.borrow().fmt(f)
    }
}
