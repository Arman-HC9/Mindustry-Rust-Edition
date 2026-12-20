// port of: Arc-160.8/arc-core/src/arc/util/Bench.java

//! Simple named-section timing, logged with `Log.info`.

use crate::rt::global::Global;
use crate::struct_::object_map::ObjectMap;
use crate::util::log::Log;
use crate::util::time::Time;

#[derive(Default)]
struct BenchState {
    total_start: i64,
    last_name: Option<String>,
    times: ObjectMap<String, i64>,
    last: i64,
}

static STATE: Global<BenchState> = Global::lazy(BenchState::default);

pub struct Bench;

impl Bench {
    pub fn begin(name: &str) {
        if STATE.get().last_name.is_some() {
            Self::endi();
        } else {
            STATE.get().total_start = Time::millis();
        }
        let s = STATE.get();
        s.last = Time::millis();
        s.last_name = Some(name.to_string());
    }

    pub fn end() {
        Self::endi();
        let s = STATE.get();
        let total = Time::time_since_millis(s.total_start);
        s.times.each(|name, time| {
            let percent = (*time as f32 / total as f32 * 100.0) as i32;
            Log::info("[PERF] @: @ms (@%)", &[name, time, &percent]);
        });
        Log::info("[PERF] TOTAL: @ms", &[&total]);
    }

    fn endi() {
        let s = STATE.get();
        let elapsed = Time::time_since_millis(s.last);
        // Java puts a null key when end() is called without begin(); ObjectMap rejects it.
        let name = s.last_name.take().expect("IllegalArgumentException: key cannot be null.");
        s.times.put(name, elapsed);
    }
}
