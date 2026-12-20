// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/PowerGraph.java

//! Port notes: a graph is shared by the power modules of its buildings (`Rc<PowerGraph>`, interior mutability). Its
//! updater entity holds it weakly (the Java strong cycle graph <-> entity would leak): the graph removes its entity
//! when it is dropped (abandoned graphs have already removed it in Java). The static work buffers of the Java class
//! (queue, outArray1/2, closedSet) are locals.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::math::mathf::{java_fmin, Mathf};
use arc_core::math::windowed_mean::WindowedMean;
use arc_core::rt::global::Global;
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::queue::Queue;
use arc_core::struct_::seq::Seq;
use arc_core::util::time::Time;

use crate::entities::comp::building_comp::same_build;
use crate::gen_::{Buildingc, Entityc, PowerGraphUpdater, PowerGraphUpdaterc};

type Builds = RefCell<Seq<Rc<dyn Buildingc>>>;

/// `PowerGraph`
pub struct PowerGraph {
    // do not modify any of these unless you know what you're doing!
    pub producers: Builds,
    pub consumers: Builds,
    pub batteries: Builds,
    pub all: Builds,

    entity: Option<Rc<PowerGraphUpdater>>,
    power_balance: RefCell<WindowedMean>,
    last_power_produced: Cell<f32>,
    last_power_needed: Cell<f32>,
    last_power_stored: Cell<f32>,
    last_scaled_power_in: Cell<f32>,
    last_scaled_power_out: Cell<f32>,
    last_capacity: Cell<f32>,
    // diodes workaround for correct energy production info
    energy_delta: Cell<f32>,

    graph_id: i32,
}

static LAST_GRAPH_ID: Global<i32> = Global::lazy(|| 0);

fn next_graph_id() -> i32 {
    let id = LAST_GRAPH_ID.get();
    let v = *id;
    *id = id.wrapping_add(1);
    v
}

fn seq() -> Builds {
    RefCell::new(Seq::with_ordered_capacity(false, 16))
}

/// `seq.get(i)` read again at each step (the Java loops read `size` at each iteration).
fn at(s: &Builds, i: i32) -> Option<Rc<dyn Buildingc>> {
    let s = s.borrow();
    if i < s.size() {
        Some(s.get(i).clone())
    } else {
        None
    }
}

impl Drop for PowerGraph {
    fn drop(&mut self) {
        if let Some(e) = &self.entity {
            e.remove();
        }
    }
}

impl PowerGraph {
    fn with_entity(entity: bool) -> Rc<PowerGraph> {
        Rc::new_cyclic(|w: &Weak<PowerGraph>| {
            let entity = if entity {
                let e = PowerGraphUpdater::create();
                e.set_graph(w.clone());
                Some(e)
            } else {
                None
            };
            PowerGraph {
                producers: seq(),
                consumers: seq(),
                batteries: seq(),
                all: seq(),
                entity,
                power_balance: RefCell::new(WindowedMean::new(60)),
                last_power_produced: Cell::new(0.0),
                last_power_needed: Cell::new(0.0),
                last_power_stored: Cell::new(0.0),
                last_scaled_power_in: Cell::new(0.0),
                last_scaled_power_out: Cell::new(0.0),
                last_capacity: Cell::new(0.0),
                energy_delta: Cell::new(0.0),
                graph_id: next_graph_id(),
            }
        })
    }

    /// `PowerGraph()`
    pub fn new() -> Rc<PowerGraph> {
        Self::with_entity(true)
    }

    /// `PowerGraph(boolean noEntity)`
    pub fn new_no_entity(_no_entity: bool) -> Rc<PowerGraph> {
        Self::with_entity(false)
    }

    /// `getID()`
    pub fn get_id(&self) -> i32 {
        self.graph_id
    }

    /// `getLastScaledPowerIn()`
    pub fn get_last_scaled_power_in(&self) -> f32 {
        self.last_scaled_power_in.get()
    }

    /// `getLastScaledPowerOut()`
    pub fn get_last_scaled_power_out(&self) -> f32 {
        self.last_scaled_power_out.get()
    }

    /// `getLastCapacity()`
    pub fn get_last_capacity(&self) -> f32 {
        self.last_capacity.get()
    }

    /// `getPowerBalance()`
    pub fn get_power_balance(&self) -> f32 {
        self.power_balance.borrow_mut().raw_mean()
    }

    /// `hasPowerBalanceSamples()`
    pub fn has_power_balance_samples(&self) -> bool {
        self.power_balance.borrow().has_enough_data()
    }

    /// `getLastPowerNeeded()`
    pub fn get_last_power_needed(&self) -> f32 {
        self.last_power_needed.get()
    }

    /// `getLastPowerProduced()`
    pub fn get_last_power_produced(&self) -> f32 {
        self.last_power_produced.get()
    }

    /// `getLastPowerStored()`
    pub fn get_last_power_stored(&self) -> f32 {
        self.last_power_stored.get()
    }

    /// `transferPower(float amount)`
    pub fn transfer_power(&self, amount: f32) {
        if amount > 0.0 {
            self.charge_batteries(amount);
        } else {
            self.use_batteries(-amount);
        }
        self.energy_delta.set(self.energy_delta.get() + amount);
    }

    /// `getSatisfaction()`
    pub fn get_satisfaction(&self) -> f32 {
        if Mathf::zero(self.last_power_produced.get()) {
            0.0
        } else if Mathf::zero(self.last_power_needed.get()) {
            1.0
        } else {
            Mathf::clamp01(self.last_power_produced.get() / self.last_power_needed.get())
        }
    }

    /// `getPowerProduced()`
    pub fn get_power_produced(&self) -> f32 {
        let mut power_produced = 0.0;
        let mut i = 0;
        while let Some(producer) = at(&self.producers, i) {
            power_produced += producer.get_power_production() * producer.delta();
            i += 1;
        }
        power_produced
    }

    /// `getPowerNeeded()`
    pub fn get_power_needed(&self) -> f32 {
        let mut power_needed = 0.0;
        let mut i = 0;
        while let Some(consumer) = at(&self.consumers, i) {
            let consume_power = consumer.block().cons_power.get();
            if consumer.should_consume_power() {
                power_needed += consume_power.expect("NullPointerException: consPower").requested_power(&*consumer) * consumer.delta();
            }
            i += 1;
        }
        power_needed
    }

    fn status(b: &dyn Buildingc) -> f32 {
        b.power().as_ref().expect("NullPointerException: power").status
    }

    fn set_status(b: &dyn Buildingc, v: f32) {
        b.power().as_mut().expect("NullPointerException: power").status = v;
    }

    fn capacity(b: &dyn Buildingc) -> f32 {
        b.block().cons_power.get().expect("NullPointerException: consPower").capacity.get()
    }

    /// `getBatteryStored()`
    pub fn get_battery_stored(&self) -> f32 {
        let mut total_accumulator = 0.0;
        let mut i = 0;
        while let Some(battery) = at(&self.batteries, i) {
            if battery.enabled() {
                total_accumulator += Self::status(&*battery) * Self::capacity(&*battery);
            }
            i += 1;
        }
        total_accumulator
    }

    /// `getBatteryCapacity()`
    pub fn get_battery_capacity(&self) -> f32 {
        let mut total_capacity = 0.0;
        let mut i = 0;
        while let Some(battery) = at(&self.batteries, i) {
            if battery.enabled() {
                total_capacity += (1.0 - Self::status(&*battery)) * Self::capacity(&*battery);
            }
            i += 1;
        }
        total_capacity
    }

    /// `getTotalBatteryCapacity()`
    pub fn get_total_battery_capacity(&self) -> f32 {
        let mut total_capacity = 0.0;
        let mut i = 0;
        while let Some(battery) = at(&self.batteries, i) {
            if battery.enabled() {
                total_capacity += Self::capacity(&*battery);
            }
            i += 1;
        }
        total_capacity
    }

    /// `useBatteries(float needed)`
    pub fn use_batteries(&self, needed: f32) -> f32 {
        let stored = self.get_battery_stored();
        if Mathf::equal(stored, 0.0) {
            return 0.0;
        }

        let used = java_fmin(stored, needed);
        let consumed_power_percentage = java_fmin(1.0, needed / stored);
        let mut i = 0;
        while let Some(battery) = at(&self.batteries, i) {
            if battery.enabled() {
                Self::set_status(&*battery, Self::status(&*battery) * (1.0 - consumed_power_percentage));
            }
            i += 1;
        }
        used
    }

    /// `chargeBatteries(float excess)`
    pub fn charge_batteries(&self, excess: f32) -> f32 {
        let capacity = self.get_battery_capacity();
        // how much of the missing in each battery % is charged
        let charged_percent = java_fmin(excess / capacity, 1.0);
        if Mathf::equal(capacity, 0.0) {
            return 0.0;
        }

        let mut i = 0;
        while let Some(battery) = at(&self.batteries, i) {
            // TODO why would it be 0
            if battery.enabled() && Self::capacity(&*battery) > 0.0 {
                let s = Self::status(&*battery);
                Self::set_status(&*battery, s + (1.0 - s) * charged_percent);
            }
            i += 1;
        }
        java_fmin(excess, capacity)
    }

    /// `distributePower(float needed, float produced, boolean charged)`
    pub fn distribute_power(&self, needed: f32, produced: f32, charged: bool) {
        // distribute even if not needed. this is because some might be requiring power but not using it; it updates
        // consumers
        let coverage = if Mathf::zero(needed) && Mathf::zero(produced) && !charged && Mathf::zero(self.last_power_stored.get()) {
            0.0
        } else if Mathf::zero(needed) {
            1.0
        } else {
            java_fmin(1.0, produced / needed)
        };
        let mut i = 0;
        while let Some(consumer) = at(&self.consumers, i) {
            // TODO how would it even be null
            let cons = consumer.block().cons_power.get().expect("NullPointerException: consPower");
            if cons.buffered.get() {
                if !Mathf::zero(cons.capacity.get()) {
                    // Add an equal percentage of power to all buffers, based on the global power coverage in this graph
                    let maximum_rate = cons.requested_power(&*consumer) * coverage * consumer.delta();
                    Self::set_status(&*consumer, Mathf::clamp01(Self::status(&*consumer) + maximum_rate / cons.capacity.get()));
                }
            } else {
                // valid consumers get power as usual
                if consumer.should_consume_power() {
                    Self::set_status(&*consumer, coverage);
                } else {
                    // invalid consumers get an estimate, if they were to activate
                    let mut s = java_fmin(1.0, produced / (needed + cons.usage.get() * consumer.delta()));
                    // just in case
                    if s.is_nan() {
                        s = 0.0;
                    }
                    Self::set_status(&*consumer, s);
                }
            }
            i += 1;
        }
    }

    /// `update()`
    pub fn update(&self) {
        let first = self.consumers.borrow().first_opt().cloned();
        if let Some(first) = first {
            if first.cheating() {
                // when cheating, just set status to 1
                let all: Vec<_> = self.consumers.borrow().iter().cloned().collect();
                for tile in all {
                    Self::set_status(&*tile, 1.0);
                }

                self.last_power_needed.set(1.0);
                self.last_power_produced.set(1.0);
                return;
            }
        }

        let power_needed = self.get_power_needed();
        let mut power_produced = self.get_power_produced();

        self.last_power_needed.set(power_needed);
        self.last_power_produced.set(power_produced);

        let delta = Time::get().delta;
        self.last_scaled_power_in.set((power_produced + self.energy_delta.get()) / delta);
        self.last_scaled_power_out.set(power_needed / delta);
        self.last_capacity.set(self.get_total_battery_capacity());
        self.last_power_stored.set(self.get_battery_stored());

        self.power_balance.borrow_mut().add((self.last_power_produced.get() - self.last_power_needed.get() + self.energy_delta.get()) / delta);
        self.energy_delta.set(0.0);

        if !(self.consumers.borrow().size() == 0 && self.producers.borrow().size() == 0 && self.batteries.borrow().size() == 0) {
            let mut charged = false;

            if !Mathf::equal(power_needed, power_produced) {
                if power_needed > power_produced {
                    let power_battery_used = self.use_batteries(power_needed - power_produced);
                    power_produced += power_battery_used;
                    self.last_power_produced.set(self.last_power_produced.get() + power_battery_used);
                } else if power_produced > power_needed {
                    charged = true;
                    power_produced -= self.charge_batteries(power_produced - power_needed);
                }
            }

            self.distribute_power(power_needed, power_produced, charged);
        }
    }

    /// `addGraph(PowerGraph graph)`
    pub fn add_graph(self: &Rc<Self>, graph: &Rc<PowerGraph>) {
        if Rc::ptr_eq(graph, self) {
            return;
        }

        // merge into other graph instead.
        if graph.all.borrow().size() > self.all.borrow().size() {
            graph.add_graph(self);
            return;
        }

        // other entity should be removed as the graph was merged
        if let Some(e) = &graph.entity {
            e.remove();
        }

        let all: Vec<_> = graph.all.borrow().iter().cloned().collect();
        for tile in all {
            self.add(Some(&tile));
        }
        self.check_add();
    }

    /// `add(Building build)`
    pub fn add(self: &Rc<Self>, build: Option<&Rc<dyn Buildingc>>) {
        let Some(build) = build else { return };
        if build.power().is_none() {
            return;
        }

        let (same_graph, init) = {
            let p = build.power();
            let p = p.as_ref().unwrap();
            (Rc::ptr_eq(&p.graph, self), p.init)
        };
        if !same_graph || !init {
            // any old graph that is added here MUST be invalid, remove it
            let old = build.power().as_ref().unwrap().graph.clone();
            if !Rc::ptr_eq(&old, self) {
                if let Some(e) = &old.entity {
                    e.remove();
                }
            }

            {
                let mut p = build.power();
                let p = p.as_mut().unwrap();
                p.graph = self.clone();
                p.init = true;
            }
            drop(old);
            self.all.borrow_mut().add(build.clone());

            let block = build.block();
            let cons_power = block.cons_power.get();
            if block.outputs_power.get() && block.consumes_power.get() && !cons_power.expect("NullPointerException: consPower").buffered.get() {
                self.producers.borrow_mut().add(build.clone());
                self.consumers.borrow_mut().add(build.clone());
            } else if block.outputs_power.get() && block.consumes_power.get() {
                self.batteries.borrow_mut().add(build.clone());
            } else if block.outputs_power.get() {
                self.producers.borrow_mut().add(build.clone());
            } else if block.consumes_power.get() && cons_power.is_some() {
                self.consumers.borrow_mut().add(build.clone());
            }
        }
    }

    /// `checkAdd()`
    pub fn check_add(&self) {
        if let Some(e) = &self.entity {
            e.add();
        }
    }

    /// `clear()`
    pub fn clear(&self) {
        self.all.borrow_mut().clear();
        self.producers.borrow_mut().clear();
        self.consumers.borrow_mut().clear();
        self.batteries.borrow_mut().clear();
        // nothing left
        if let Some(e) = &self.entity {
            e.remove();
        }
    }

    /// `reflow(Building tile)`
    pub fn reflow(self: &Rc<Self>, tile: &Rc<dyn Buildingc>) {
        let mut queue: Queue<Rc<dyn Buildingc>> = Queue::new();
        let mut out_array2: Seq<Rc<dyn Buildingc>> = Seq::new();
        queue.add_last(tile.clone());
        let mut closed_set = IntSet::new();
        while queue.size() > 0 {
            let child = queue.remove_first();
            self.add(Some(&child));
            self.check_add();
            child.get_power_connections(&mut out_array2);
            for next in out_array2.iter() {
                if closed_set.add(next.pos()) {
                    queue.add_last(next.clone());
                }
            }
        }
    }

    /// Used for unit tests only.
    pub fn remove_list(&self, build: &Rc<dyn Buildingc>) {
        self.all.borrow_mut().remove_by(|b| same_build(b, build));
        self.producers.borrow_mut().remove_by(|b| same_build(b, build));
        self.consumers.borrow_mut().remove_by(|b| same_build(b, build));
        self.batteries.borrow_mut().remove_by(|b| same_build(b, build));
    }

    /// Note that this does not actually remove the building from the graph;
    /// it creates *new* graphs that contain the correct buildings. Doing this invalidates the graph.
    pub fn remove(self: &Rc<Self>, tile: &Rc<dyn Buildingc>) {
        let mut out_array1: Seq<Rc<dyn Buildingc>> = Seq::new();
        let mut out_array2: Seq<Rc<dyn Buildingc>> = Seq::new();
        // go through all the connections of this tile
        tile.get_power_connections(&mut out_array1);
        for other in out_array1.iter() {
            // a graph has already been assigned to this tile from a previous call, skip it
            if !Rc::ptr_eq(&other.power().as_ref().unwrap().graph, self) {
                continue;
            }

            // create graph for this branch
            let graph = PowerGraph::new();
            graph.check_add();
            graph.add(Some(other));
            // add to queue for BFS
            let mut queue: Queue<Rc<dyn Buildingc>> = Queue::new();
            queue.add_last(other.clone());
            while queue.size() > 0 {
                // get child from queue
                let child = queue.remove_first();
                // add it to the new branch graph
                graph.add(Some(&child));
                // go through connections
                child.get_power_connections(&mut out_array2);
                for next in out_array2.iter() {
                    // make sure it hasn't looped back, and that the new graph being assigned hasn't already been
                    // assigned; also skip closed tiles
                    if !same_build(next, tile) && !Rc::ptr_eq(&next.power().as_ref().unwrap().graph, &graph) {
                        graph.add(Some(next));
                        queue.add_last(next.clone());
                    }
                }
            }
            // update the graph once so direct consumers without any connected producer lose their power
            graph.update();
        }

        // implied empty graph here
        if let Some(e) = &self.entity {
            e.remove();
        }
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        let f = |s: &Builds| {
            let s = s.borrow();
            format!("[{}]", s.iter().map(|b| b.java_to_string()).collect::<Vec<_>>().join(", "))
        };
        format!(
            "PowerGraph{{producers={}, consumers={}, batteries={}, all={}, graphID={}}}",
            f(&self.producers),
            f(&self.consumers),
            f(&self.batteries),
            f(&self.all),
            self.graph_id
        )
    }
}
