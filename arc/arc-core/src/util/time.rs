// port of: Arc-160.8/arc-core/src/arc/util/Time.java

//! Global time state: `Time.delta`, `Time.time`, delayed runs, and timing helpers.
//!
//! Port notes: the Java static fields live in the `Time` struct, reached through `Time::get()`.
//! Never hold that reference across a callback that may itself use `Time` (delayed runs re-enter it).
//! `runTask` goes through `arc.util.Timer` (see its notes on the application bridge).

use std::rc::Rc;

use crate::core::Core;
use crate::rt::global::Global;
use crate::struct_::long_seq::LongSeq;
use crate::struct_::seq::Seq;
use crate::util::timer::{Task, Timer};

pub const toSeconds: f32 = 60.0;
pub const toMinutes: f32 = 60.0 * 60.0;
pub const toHours: f32 = 60.0 * 60.0 * 60.0;
pub const nanosPerMilli: i64 = 1000000;

/// `Time.DelayRun`
pub struct DelayRun {
    pub delay: f32,
    pub finish: Option<Rc<dyn Fn()>>,
}

impl crate::util::pooling::pool::Poolable for DelayRun {
    fn reset(&mut self) {
        self.delay = 0.0;
        self.finish = None;
    }
}

/// The static state of `arc.util.Time`.
pub struct Time {
    /// Delta time in ticks (1 tick = 1/60 s), clamped to [0, 3] by the default provider.
    pub delta: f32,
    /// Ticks since the game began (updated by `update`).
    pub time: f32,
    /// Ticks since the application started (updated by `updateGlobal`).
    pub global_time: f32,
    time_raw: f64,
    global_time_raw: f64,
    runs: Vec<DelayRun>,
    marks: LongSeq,
    deltaimpl: Rc<dyn Fn() -> f32>,
}

static TIME: Global<Time> = Global::lazy(|| Time {
    delta: 1.0,
    time: 0.0,
    global_time: 0.0,
    time_raw: 0.0,
    global_time_raw: 0.0,
    runs: Vec::new(),
    marks: LongSeq::new(),
    deltaimpl: Rc::new(|| (Core::graphics().get_delta_time() * 60.0).min(3.0)),
});

/// See [`Time::set_fixed_millis`].
#[cfg(debug_assertions)]
static FIXED_MILLIS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

impl Time {
    /// The static `Time` state.
    #[inline]
    pub fn get() -> &'static mut Time {
        TIME.get()
    }

    /// Number of pending delayed runs (`getRuns().size`).
    pub fn runs_count() -> i32 {
        Self::get().runs.len() as i32
    }

    /// `oldRuns = getRuns(); setRuns(runs)`: installs another run list and returns the current one (Java swaps references).
    pub fn swap_runs(runs: Vec<DelayRun>) -> Vec<DelayRun> {
        std::mem::replace(&mut Self::get().runs, runs)
    }

    /// `setRuns(Seq<DelayRun> runs)`
    pub fn set_runs(runs: Seq<DelayRun>) {
        Self::get().runs = runs.into_iter().collect();
    }

    /// `getRuns()`: takes the current runs out (they can be put back with `set_runs`).
    pub fn take_runs() -> Seq<DelayRun> {
        Seq::from(std::mem::take(&mut Self::get().runs))
    }

    /// Runs a task with a delay of several ticks. If Time.clear() is called, this task will be cancelled.
    pub fn run(delay: f32, r: impl Fn() + 'static) {
        Self::get().runs.push(DelayRun { delay, finish: Some(Rc::new(r)) });
    }

    /// Runs a task with a delay of several ticks. Unless the application is closed, this task will always complete.
    pub fn run_task(delay: f32, r: impl Fn() + 'static) -> Task {
        Timer::schedule_runnable(r, delay / 60.0)
    }

    /// Marks the start of a performance check.
    pub fn mark() {
        let n = Self::nanos();
        Self::get().marks.add(n);
    }

    /// Returns time elapsed since the last mark, in milliseconds (-1 if no mark).
    pub fn elapsed() -> f32 {
        let t = Self::get();
        if t.marks.size == 0 {
            -1.0
        } else {
            let m = t.marks.pop();
            Self::time_since_nanos(m) as f32 / 1000000.0
        }
    }

    /// Advances global time by the graphics delta and updates `delta`.
    pub fn update_global() {
        let dt = Core::graphics().get_delta_time() * 60.0;
        let t = Self::get();
        t.global_time_raw += dt as f64;
        let provider = t.deltaimpl.clone();
        let d = provider();
        let t = Self::get();
        t.delta = d;
        if t.time_raw.is_infinite() || t.time_raw.is_nan() {
            t.time_raw = 0.0;
        }
        t.time = t.time_raw as f32;
        t.global_time = t.global_time_raw as f32;
    }

    /// Advances `time` by `delta` and runs any expired delayed tasks.
    pub fn update() {
        {
            let t = Self::get();
            t.time_raw += t.delta as f64;
            if t.time_raw.is_infinite() || t.time_raw.is_nan() {
                t.time_raw = 0.0;
            }
            t.time = t.time_raw as f32;
            t.global_time = t.global_time_raw as f32;
        }
        // Java iterates `runs` with its iterator; runs added during the loop are visited too.
        // Finished runs are collected into `removal` and removed after the loop.
        let mut removal: Vec<usize> = Vec::new();
        let mut i = 0;
        while i < Self::get().runs.len() {
            let delta = Self::get().delta;
            let run = &mut Self::get().runs[i];
            run.delay -= delta;
            if run.delay <= 0.0 {
                let finish = run.finish.clone();
                if let Some(f) = finish {
                    f();
                }
                removal.push(i);
            }
            i += 1;
        }
        // runs.removeAll(removal): each finished run removed once (ordered remove keeps the others' order)
        let runs = &mut Self::get().runs;
        for &idx in removal.iter().rev() {
            if idx < runs.len() {
                runs.remove(idx);
            }
        }
    }

    pub fn get_internal_time() -> f64 {
        Self::get().time_raw
    }

    /// Sets `globalTime` (only for the tests: the private `globalTimeRaw` in Java).
    pub fn set_internal_global_time(time_internal: f64) {
        let t = Self::get();
        t.global_time_raw = time_internal;
        t.global_time = time_internal as f32;
    }

    pub fn set_internal_time(time_internal: f64) {
        let t = Self::get();
        t.time_raw = time_internal;
        t.time = time_internal as f32;
    }

    /// Cancels all pending delayed runs.
    pub fn clear() {
        Self::get().runs.clear();
    }

    pub fn set_delta_provider(implementation: impl Fn() -> f32 + 'static) {
        let p: Rc<dyn Fn() -> f32> = Rc::new(implementation);
        Self::get().deltaimpl = p.clone();
        let d = p();
        Self::get().delta = d;
    }

    /// The current value of the system timer, in nanoseconds.
    pub fn nanos() -> i64 {
        #[cfg(debug_assertions)]
        if let Some(fixed) = Self::fixed_millis() {
            return fixed * 1_000_000;
        }
        crate::rt::java::nano_time()
    }

    /// The current value of the system timer, in milliseconds.
    pub fn millis() -> i64 {
        #[cfg(debug_assertions)]
        if let Some(fixed) = Self::fixed_millis() {
            return fixed;
        }
        crate::rt::java::current_time_millis()
    }

    /// The clock set by [`Time::set_fixed_millis`] (debug builds, no Java equivalent).
    pub fn fixed_millis() -> Option<i64> {
        #[cfg(debug_assertions)]
        {
            let fixed = FIXED_MILLIS.load(std::sync::atomic::Ordering::Relaxed);
            (fixed > 0).then_some(fixed)
        }
        #[cfg(not(debug_assertions))]
        None
    }

    /// `millis()` and `nanos()` return this value from now on, so that a scripted run does not depend on the speed of the computer
    /// (debug builds, no Java equivalent).
    pub fn set_fixed_millis(_millis: i64) {
        #[cfg(debug_assertions)]
        FIXED_MILLIS.store(_millis, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn nanos_to_millis(nanos: i64) -> i64 {
        nanos / nanosPerMilli
    }

    pub fn millis_to_nanos(millis: i64) -> i64 {
        millis.wrapping_mul(nanosPerMilli)
    }

    /// Get the time in nanos passed since a previous time.
    pub fn time_since_nanos(prev_time: i64) -> i64 {
        Self::nanos().wrapping_sub(prev_time)
    }

    /// Get the time in millis passed since a previous time.
    pub fn time_since_millis(prev_time: i64) -> i64 {
        Self::millis().wrapping_sub(prev_time)
    }
}
