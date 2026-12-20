// port of: Mindustry-160.8/core/src/mindustry/entities/comp/TimerComp.java

use arc_core::util::interval::Interval;
use mindustry_attrs::*;

use crate::gen_::*;

#[component]
pub struct TimerComp {
    #[transient]
    #[init(Interval::with_capacity(6))]
    timer: Interval,
}

impl TimerComp {
    /// `timer(int index, float time)`
    pub fn timer_index<E: Timerc + ?Sized>(this: &E, index: i32, time: f32) -> bool {
        if time.is_infinite() {
            return false;
        }
        this.timer().get_id(index, time)
    }
}
