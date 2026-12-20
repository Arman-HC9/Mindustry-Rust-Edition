// port of: Mindustry-160.8/core/src/mindustry/entities/comp/TimedComp.java

use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::gen_::*;

#[implements(Entityc, arc_core::math::scaled::Scaled)]
#[component]
pub struct TimedComp {
    time: f32,
    lifetime: f32,
}

impl TimedComp {
    /// called last so pooling and removal happens then.
    /// `update()`
    #[method_priority(100)]
    pub fn update<E: Timedc + ?Sized>(this: &E) {
        this.set_time(arc_core::math::mathf::java_fmin(this.time() + Time::get().delta, this.lifetime()));

        if this.time() >= this.lifetime() {
            this.remove();
        }
    }

    /// `fin()`
    #[iface(arc_core::math::scaled::Scaled)]
    pub fn fin<E: Timedc + ?Sized>(this: &E) -> f32 {
        this.time() / this.lifetime()
    }
}
