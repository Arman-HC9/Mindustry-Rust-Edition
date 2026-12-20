// port of: Arc-160.8/arc-core/src/arc/util/PerformanceCounter.java

//! Class to keep track of the time and load (percentage of total time) a specific task takes. Call `start()` just before
//! starting the task and `stop()` right after. You can do this multiple times if required. Every render or update call
//! `tick()` to update the values. The `time` `FloatCounter` provides access to the minimum, maximum, average,
//! total and current time (in seconds) the task takes. Likewise for the `load` value, which is the percentage of the total time.
//! @author xoppa

use std::fmt;

use crate::math::float_counter::FloatCounter;
use crate::util::log::Log;
use crate::util::time::Time;

const nano2seconds: f32 = 1.0 / 1000000000.0;

#[derive(Clone, Debug)]
pub struct PerformanceCounter {
    /// The time value of this counter (seconds)
    pub time: FloatCounter,
    /// The load value of this counter
    pub load: FloatCounter,
    /// The name of this counter
    pub name: String,
    /// The current value in seconds, you can manually increase this using your own timing mechanism if needed, if you do so,
    /// you also need to update `valid`.
    pub current: f32,
    /// Flag to indicate that the current value is valid, you need to set this to true if using your own timing mechanism
    pub valid: bool,
    start_time: i64,
    last_tick: i64,
}

impl PerformanceCounter {
    /// `PerformanceCounter(String name)`
    pub fn new(name: &str) -> Self {
        Self::with_window(name, 5)
    }

    /// `PerformanceCounter(String name, int windowSize)`
    pub fn with_window(name: &str, window_size: i32) -> Self {
        PerformanceCounter {
            time: FloatCounter::new(window_size),
            load: FloatCounter::new(1),
            name: name.to_string(),
            current: 0.0,
            valid: false,
            start_time: 0,
            last_tick: 0,
        }
    }

    /// Updates the time and load counters and resets the time. Call `start()` to begin a new count. The values are only
    /// valid after at least two calls to this method.
    pub fn tick(&mut self) {
        let t = Time::nanos();
        if self.last_tick > 0 {
            self.tick_delta(t.wrapping_sub(self.last_tick) as f32 * nano2seconds);
        }
        self.last_tick = t;
    }

    /// `tick(float delta)`: updates the time and load counters and resets the time. Call `start()` to begin a new count.
    pub fn tick_delta(&mut self, delta: f32) {
        if !self.valid {
            Log::err("[PerformanceCounter] Invalid data, check if you called PerformanceCounter#stop()", &[]);
            return;
        }

        self.time.put(self.current / nano2seconds);

        let current_load = if delta == 0.0 { 0.0 } else { self.current / delta };
        let latest = self.load.latest;
        self.load.put(if delta > 1.0 { current_load } else { delta * current_load + (1.0 - delta) * latest });

        self.current = 0.0;
        self.valid = false;
    }

    /// Start counting, call this method just before performing the task you want to keep track of. Call `stop()` when done.
    pub fn start(&mut self) {
        self.start_time = Time::nanos();
        self.valid = false;
    }

    /// Stop counting, call this method right after you performed the task you want to keep track of. Call `start()` again
    /// when you perform more of that task.
    pub fn stop(&mut self) {
        if self.start_time > 0 {
            self.current += Time::nanos().wrapping_sub(self.start_time) as f32 * nano2seconds;
            self.start_time = 0;
            self.valid = true;
        }
    }

    /// Resets this performance counter to its defaults values.
    pub fn reset(&mut self) {
        self.time.reset();
        self.load.reset();
        self.start_time = 0;
        self.last_tick = 0;
        self.current = 0.0;
        self.valid = false;
    }

    /// `toString(StringBuilder sb)`: appends "name:\n  time: value\n  load: value%".
    pub fn to_string_sb<'a>(&self, sb: &'a mut String) -> &'a mut String {
        sb.push_str(&self.name);
        sb.push_str(":\n  time: ");
        Self::commas(sb, self.time.value as i32);
        sb.push_str("\n  load: ");
        sb.push_str(&((self.load.value * 100.0) as i32).to_string());
        sb.push('%');
        sb
    }

    fn commas(builder: &mut String, mut number: i32) {
        let mut sub = String::new();
        let mut index = 0;
        while number > 0 {
            let digit = number % 10;
            sub.push_str(&digit.to_string());
            number /= 10;
            index += 1;
            if index % 3 == 0 && number > 0 {
                sub.push(',');
            }
        }
        builder.extend(sub.chars().rev());
    }
}

impl fmt::Display for PerformanceCounter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut sb = String::new();
        f.write_str(self.to_string_sb(&mut sb))
    }
}
