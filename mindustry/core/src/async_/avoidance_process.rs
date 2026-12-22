// port of: Mindustry-160.8/core/src/mindustry/async/AvoidanceProcess.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_seq::IntSeq;

use crate::async_::async_process::AsyncProcess;
use crate::async_::physics_process::PhysicsProcess;
use crate::vars::Vars;

/// `AvoidanceProcess`
pub struct AvoidanceProcess {
    /// cached world size (`wwidth`, `wheight`)
    wwidth: Cell<i32>,
    wheight: Cell<i32>,

    buffer1: RefCell<Option<Rc<RefCell<Vec<i32>>>>>,
    buffer2: RefCell<Option<Rc<RefCell<Vec<i32>>>>>,
    swap: Cell<bool>,

    requests: RefCell<IntSeq>,

    avoidance: RefCell<Option<Rc<RefCell<Vec<i32>>>>>,
    modified: Cell<bool>,
    active: Cell<bool>,
}

impl Default for AvoidanceProcess {
    fn default() -> Self {
        Self::new()
    }
}

impl AvoidanceProcess {
    /// `AvoidanceProcess()`
    pub fn new() -> AvoidanceProcess {
        AvoidanceProcess {
            wwidth: Cell::new(0),
            wheight: Cell::new(0),
            buffer1: RefCell::new(None),
            buffer2: RefCell::new(None),
            swap: Cell::new(false),
            requests: RefCell::new(IntSeq::new()),
            avoidance: RefCell::new(None),
            modified: Cell::new(false),
            active: Cell::new(false),
        }
    }

    /// `getAvoidance()`
    pub fn get_avoidance(&self) -> Option<Rc<RefCell<Vec<i32>>>> {
        if !self.active.get() {
            // lazily initialize and begin processing after this first request
            let size = (self.wwidth.get() * self.wheight.get()) as usize;
            *self.buffer1.borrow_mut() = Some(Rc::new(RefCell::new(vec![0; size])));
            *self.buffer2.borrow_mut() = Some(Rc::new(RefCell::new(vec![0; size])));
            self.active.set(true);
        }
        self.avoidance.borrow().clone()
    }
}

impl AsyncProcess for AvoidanceProcess {
    fn init(&self) {
        self.wwidth.set(Vars::world().width());
        self.wheight.set(Vars::world().height());
    }

    fn reset(&self) {
        *self.buffer1.borrow_mut() = None;
        *self.buffer2.borrow_mut() = None;
        *self.avoidance.borrow_mut() = None;
        self.swap.set(false);
        self.modified.set(false);
        self.active.set(false);
        self.requests.borrow_mut().clear();
    }

    fn begin(&self) {
        if !self.active.get() {
            return;
        }

        self.requests.borrow_mut().clear();

        *self.avoidance.borrow_mut() = if !self.swap.get() { self.buffer1.borrow().clone() } else { self.buffer2.borrow().clone() };

        for team in Vars::state().teams.present.borrow().iter() {
            // only do avoidance if it's relevant to the team
            if team.team.is_ai() && !team.team.rules().rts_ai {
                for unit in team.units.borrow().iter() {
                    if unit.collision_layer() == PhysicsProcess::layerGround {
                        // scaling is oversized 2x because units need to avoid things that are at their origin tile
                        let scaling = 2.0;
                        let mut requests = self.requests.borrow_mut();
                        requests.add(Point2::pack(unit.tile_x(), unit.tile_y()));
                        requests.add((unit.hit_size() * Vars::unitCollisionRadiusScale / Vars::tilesize as f32 * scaling).to_bits() as i32);
                        requests.add(unit.id());
                    }
                }
            }
        }
    }

    fn process(&self) {
        // double buffering; one buffer is always valid (not being updated)
        let buffer = if self.swap.get() { self.buffer1.borrow().clone() } else { self.buffer2.borrow().clone() };
        self.swap.set(!self.swap.get());

        let Some(buffer) = buffer else { return };
        let mut buffer = buffer.borrow_mut();
        // technically, this is wrong, and will lead to flickering avoidance when all units are gone, but this doesn't matter because it's not being queried either way
        if self.modified.get() {
            buffer.fill(0);
        }

        let requests = self.requests.borrow();
        self.modified.set(requests.size > 0);

        let total = requests.size;
        let (wwidth, wheight) = (self.wwidth.get(), self.wheight.get());
        let mut i = 0;
        while i < total {
            let point = requests.items[i as usize];
            let id = requests.items[i as usize + 2];
            let rx = Point2::x_of(point) as i32;
            let ry = Point2::y_of(point) as i32;
            let rad = f32::from_bits(requests.items[i as usize + 1] as u32);
            let rad2 = rad * rad;

            let r = Mathf::clamp_int(1, Mathf::ceil(rad), 20);

            for dx in -r..=r {
                for dy in -r..=r {
                    let x = dx + rx;
                    let y = dy + ry;
                    if x >= 0 && y >= 0 && x < wwidth && y < wheight && ((dx * dx + dy * dy) as f32) <= rad2 {
                        let idx = (x + y * wwidth) as usize;
                        buffer[idx] = buffer[idx].max(i32::MAX.wrapping_sub(id));
                    }
                }
            }
            i += 3;
        }
    }

    fn should_process(&self) -> bool {
        self.active.get()
    }
}
