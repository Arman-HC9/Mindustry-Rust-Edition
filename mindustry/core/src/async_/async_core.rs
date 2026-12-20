// port of: Mindustry-160.8/core/src/mindustry/async/AsyncCore.java

//! Port notes: the game's statics belong to one thread, so the processes of the "async" step run on the main thread: `process()`
//! runs right after `begin()` (the processes only touch their own buffers while the main loop runs, and their results are
//! read at the next `begin()`: the double-buffered result is the same). `Vars.unitPhysics` and `Vars.avoidance` are the
//! processes of the core created by `AsyncCore()`.

use std::rc::Rc;

use arc_core::events::Events;

use crate::async_::async_process::AsyncProcess;
use crate::async_::avoidance_process::AvoidanceProcess;
use crate::async_::physics_process::PhysicsProcess;
use crate::game::event_type::{ResetEvent, WorldLoadEvent};
use crate::vars::Vars;

/// `AsyncCore`
pub struct AsyncCore {
    /// all processes to be executed each frame
    pub processes: Vec<Rc<dyn AsyncProcess>>,
}

impl AsyncCore {
    /// `AsyncCore()`
    pub fn new() -> Rc<AsyncCore> {
        let unit_physics = Rc::new(PhysicsProcess::new());
        let avoidance = Rc::new(AvoidanceProcess::new());
        Vars::set_unit_physics(unit_physics.clone());
        Vars::set_avoidance(Some(avoidance.clone()));
        let core = Rc::new(AsyncCore { processes: vec![unit_physics, avoidance] });

        let c = core.clone();
        Events::on(move |_: &WorldLoadEvent| {
            for p in c.processes.iter() {
                p.init();
            }
        });

        let c = core.clone();
        Events::on(move |_: &ResetEvent| {
            for p in c.processes.iter() {
                p.reset();
            }
        });

        core
    }

    /// `begin()`
    pub fn begin(&self) {
        if Vars::state().is_playing() {
            // sync begin
            for p in self.processes.iter() {
                p.begin();
            }

            // submit all tasks
            for p in self.processes.iter() {
                if p.should_process() {
                    p.process();
                }
            }
        }
    }

    /// `end()`
    pub fn end(&self) {
        if Vars::state().is_playing() {
            // sync end (flush data)
            for p in self.processes.iter() {
                p.end();
            }
        }
    }
}
