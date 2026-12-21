// port of: Mindustry-160.8/core/src/mindustry/core/PerfCounter.java

//! Port notes: the per-constant state of the Java enum lives in a thread_local table indexed by the ordinal.

use std::cell::RefCell;

use arc_core::core::Core;
use arc_core::math::windowed_mean::WindowedMean;
use arc_core::util::time::{nanosPerMilli, Time};

/// Simple per-frame time counter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(non_camel_case_types)]
pub enum PerfCounter {
    frame,
    update,
    other,
    stateUpdate,
    entityMisc,
    entityUpdate,
    buildingUpdate,
    powerUpdate,
    unitUpdate,
    unitPhysicsAsync,
    unitPhysicsWait,
    bulletUpdate,
    ui,
    render,
}

struct State {
    last_update_frame: i64,
    value_refresh_time: i64,
    refresh_value: f32,
    begin_time: i64,
    part_value: i64,
    began: bool,
    mean: WindowedMean,
}

const MEAN_WINDOW: i32 = 120;
const REFRESH_TIME_MILLIS: i64 = 100;

thread_local! {
    static STATES: RefCell<Vec<State>> = RefCell::new(
        (0..PerfCounter::all.len()).map(|_| State { last_update_frame: -1, value_refresh_time: 0, refresh_value: 0.0, begin_time: 0, part_value: 0, began: false, mean: WindowedMean::new(MEAN_WINDOW) }).collect()
    );
}

impl PerfCounter {
    /// `PerfCounter.all`
    pub const all: [PerfCounter; 14] = [
        PerfCounter::frame,
        PerfCounter::update,
        PerfCounter::other,
        PerfCounter::stateUpdate,
        PerfCounter::entityMisc,
        PerfCounter::entityUpdate,
        PerfCounter::buildingUpdate,
        PerfCounter::powerUpdate,
        PerfCounter::unitUpdate,
        PerfCounter::unitPhysicsAsync,
        PerfCounter::unitPhysicsWait,
        PerfCounter::bulletUpdate,
        PerfCounter::ui,
        PerfCounter::render,
    ];

    /// `PerfCounter.displayedCounters`
    pub const displayedCounters: [PerfCounter; 9] = [
        PerfCounter::powerUpdate,
        PerfCounter::buildingUpdate,
        PerfCounter::entityMisc,
        PerfCounter::bulletUpdate,
        PerfCounter::unitUpdate,
        PerfCounter::render,
        PerfCounter::ui,
        PerfCounter::stateUpdate,
        PerfCounter::other,
    ];

    fn with<R>(self, f: impl FnOnce(&mut State) -> R) -> R {
        STATES.with(|s| f(&mut s.borrow_mut()[self as usize]))
    }

    fn frame_id() -> i64 {
        // (the unit tests have no graphics at all)
        if arc_core::core::GRAPHICS.is_set() { Core::graphics().get_frame_id() } else { 0 }
    }

    /// `add(long nanos)`
    pub fn add(self, nanos: i64) {
        let id = Self::frame_id();
        self.with(|s| {
            s.mean.add(nanos as f32);
            s.last_update_frame = id;
        });
    }

    /// `begin()`
    pub fn begin(self) {
        let id = Self::frame_id();
        self.with(|s| {
            s.last_update_frame = id;
            s.began = true;
            s.begin_time = Time::nanos();
        });
    }

    /// `end()`
    pub fn end(self) {
        self.end_subtract(0);
    }

    /// `end(long subtract)`
    pub fn end_subtract(self, subtract: i64) {
        let id = Self::frame_id();
        self.with(|s| {
            if !s.began {
                return;
            }
            s.last_update_frame = id;
            s.began = false;
            s.mean.add((Time::time_since_nanos(s.begin_time) - subtract) as f32);
        });
    }

    /// `checkUpdate()`
    pub fn check_update(self) {
        let id = Self::frame_id();
        self.with(|s| {
            if s.last_update_frame < id {
                s.mean.add(0.0);
            }
        });
    }

    /// `beginPart()`
    pub fn begin_part(self) {
        self.with(|s| {
            s.began = true;
            s.begin_time = Time::nanos();
        });
    }

    /// `endPart()`
    pub fn end_part(self) {
        self.with(|s| {
            if !s.began {
                return;
            }
            s.began = false;
            s.part_value += Time::time_since_nanos(s.begin_time);
        });
    }

    /// `finishParts()`
    pub fn finish_parts(self) {
        let id = Self::frame_id();
        self.with(|s| {
            s.last_update_frame = id;
            s.mean.add(s.part_value as f32);
            s.part_value = 0;
        });
    }

    /// Value with a periodic refresh interval applied, to prevent jittery UI.
    /// `valueMs()`
    pub fn value_ms(self) -> f32 {
        let due = self.with(|s| Time::time_since_millis(s.value_refresh_time) > REFRESH_TIME_MILLIS);
        if due {
            let v = self.raw_value_ms();
            self.with(|s| {
                s.refresh_value = v;
                s.value_refresh_time = Time::millis();
            });
        }
        self.with(|s| s.refresh_value)
    }

    /// `latestValueNs()`
    pub fn latest_value_ns(self) -> i64 {
        self.with(|s| s.mean.latest() as i64)
    }

    /// Raw value without a refresh interval. This will be unstable.
    /// `rawValueMs()`
    pub fn raw_value_ms(self) -> f32 {
        self.with(|s| s.mean.raw_mean() / nanosPerMilli as f32)
    }

    /// `rawValueNs()`
    pub fn raw_value_ns(self) -> i64 {
        self.with(|s| s.mean.raw_mean() as i64)
    }
}
