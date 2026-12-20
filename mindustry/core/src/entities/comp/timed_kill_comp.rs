// port of: Mindustry-160.8/core/src/mindustry/entities/comp/TimedKillComp.java

use arc_core::math::mathf::java_fmin;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::gen_::*;

#[implements(Entityc, Healthc, arc_core::math::scaled::Scaled)]
#[component]
pub struct TimedKillComp {
    time: f32,
    lifetime: f32,
}

impl TimedKillComp {
    /// called last so pooling and removal happens then.
    /// `update()`
    #[method_priority(100)]
    pub fn update<E: TimedKillc + ?Sized>(this: &E) {
        this.set_time(java_fmin(this.time() + Time::get().delta, this.lifetime()));

        if this.time() >= this.lifetime() {
            this.kill();
        }
    }

    /// `fin()`
    #[iface(arc_core::math::scaled::Scaled)]
    pub fn fin<E: TimedKillc + ?Sized>(this: &E) -> f32 {
        this.time() / this.lifetime()
    }
}
