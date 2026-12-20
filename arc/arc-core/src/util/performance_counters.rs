// port of: Arc-160.8/arc-core/src/arc/util/PerformanceCounters.java

//! A group of `PerformanceCounter`s ticked together.
//! @author xoppa

use crate::rt::java::float_compare;
use crate::struct_::seq::Seq;
use crate::util::performance_counter::PerformanceCounter;
use crate::util::time::Time;

const nano2seconds: f32 = 1.0 / 1000000000.0;

#[derive(Default)]
pub struct PerformanceCounters {
    pub counters: Seq<PerformanceCounter>,
    last_tick: i64,
}

impl PerformanceCounters {
    pub fn new() -> Self {
        PerformanceCounters { counters: Seq::new(), last_tick: 0 }
    }

    /// `add(String name, int windowSize)`: adds a new counter and returns it.
    pub fn add_window(&mut self, name: &str, window_size: i32) -> &mut PerformanceCounter {
        self.counters.add(PerformanceCounter::with_window(name, window_size));
        self.counters.peek_mut()
    }

    /// `add(String name)`
    pub fn add(&mut self, name: &str) -> &mut PerformanceCounter {
        self.counters.add(PerformanceCounter::new(name));
        self.counters.peek_mut()
    }

    pub fn tick(&mut self) {
        let t = Time::nanos();
        if self.last_tick > 0 {
            self.tick_delta(t.wrapping_sub(self.last_tick) as f32 * nano2seconds);
        }
        self.last_tick = t;
    }

    /// `tick(float deltaTime)`
    pub fn tick_delta(&mut self, delta_time: f32) {
        for i in 0..self.counters.size() {
            self.counters.get_mut(i).tick_delta(delta_time);
        }
    }

    /// `toString()`: sorts the counters by decreasing load (this mutates `counters`, as in Java).
    pub fn to_java_string(&mut self) -> String {
        self.counters.sort_by(|a, b| -float_compare(a.load.value, b.load.value));
        let mut sb = String::new();
        let n = self.counters.size();
        for i in 0..n {
            self.counters.get(i).to_string_sb(&mut sb);
            if i != n - 1 {
                sb.push('\n');
            }
        }
        sb
    }
}
