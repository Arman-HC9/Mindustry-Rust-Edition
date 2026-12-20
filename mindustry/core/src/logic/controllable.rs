// port of: Mindustry-160.8/core/src/mindustry/logic/Controllable.java

use std::rc::Rc;

use crate::game::team::Team;
use crate::gen_::Entityc;
use crate::logic::l_access::LAccess;
use crate::logic::l_var::LObj;

/// An object that can be controlled with logic.
///
/// Port notes: buildings and units are controlled through their class tables (`BuildingVt.control`, `Unitc.control`); this
/// trait is the interface for the other implementors and for callers that only know a `Controllable`.
pub trait Controllable {
    /// `control(LAccess type, double p1, double p2, double p3, double p4)`
    fn control(&self, type_: LAccess, p1: f64, p2: f64, p3: f64, p4: f64);

    /// `control(LAccess type, Object p1, double p2, double p3, double p4)`
    fn control_obj(&self, type_: LAccess, p1: Option<&LObj>, p2: f64, p3: f64, p4: f64);

    /// `team()`
    fn team(&self) -> &'static Team;
}

#[allow(dead_code)]
fn _assert_object_safe(_: Option<Rc<dyn Controllable>>, _: Option<Rc<dyn Entityc>>) {}
