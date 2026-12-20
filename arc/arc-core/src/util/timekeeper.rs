// port of: Arc-160.8/arc-core/src/arc/util/Timekeeper.java

use crate::util::time::Time;

/// Keeps track of a time interval.
#[derive(Clone, Debug)]
pub struct Timekeeper {
    interval_ms: i64,
    last_time: i64,
}

impl Timekeeper {
    fn new(ms: i64) -> Self {
        Timekeeper { interval_ms: ms, last_time: 0 }
    }

    pub fn of_millis(ms: i64) -> Self {
        Self::new(ms)
    }

    pub fn of_ticks(ticks: f32) -> Self {
        Self::of_seconds(ticks / 60.0)
    }

    pub fn of_seconds(seconds: f32) -> Self {
        Self::new((seconds * 1000.0) as i64)
    }

    /// Returns true if the interval has passed since the last reset(); resets the timer if true.
    pub fn poll(&mut self) -> bool {
        let result = self.get();
        if result {
            self.reset();
        }
        result
    }

    /// Returns true if the interval has passed since the last reset().
    pub fn get(&self) -> bool {
        Time::time_since_millis(self.last_time) > self.interval_ms
    }

    /// Resets the timer; the interval will need to pass until get() returns true again.
    pub fn reset(&mut self) {
        self.last_time = Time::millis();
    }
}
