// port of: Mindustry-160.8/core/src/mindustry/entities/comp/UnderwaterMoveComp.java

use mindustry_attrs::*;

use crate::async_::physics_process::PhysicsProcess;
use crate::gen_::*;
use crate::graphics::drawf::Drawf;

#[implements(WaterMovec)]
#[component]
pub struct UnderwaterMoveComp {}

impl UnderwaterMoveComp {
    /// `draw()`
    #[method_priority(10)]
    #[replace]
    pub fn draw<E: Unitc + UnderwaterMovec + ?Sized>(this: &E) {
        // TODO draw status effects?
        if let Some(rc) = this.rc_unitc() {
            Drawf::underwater(std::rc::Rc::new(move || rc.type_().draw(&*rc)));
        }
    }

    /// `collisionLayer()`
    pub fn collision_layer<E: Unitc + UnderwaterMovec + ?Sized>(_this: &E) -> i32 {
        PhysicsProcess::layerUnderwater
    }

    /// `hittable()`
    pub fn hittable<E: Unitc + UnderwaterMovec + ?Sized>(_this: &E) -> bool {
        false
    }

    /// `targetable(Team targeter)`
    pub fn targetable<E: Unitc + UnderwaterMovec + ?Sized>(_this: &E, _targeter: &'static crate::game::team::Team) -> bool {
        false
    }
}
