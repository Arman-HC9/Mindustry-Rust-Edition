// port of: Mindustry-160.8/core/src/mindustry/entities/comp/UnitTetherComp.java

use std::rc::Rc;

use mindustry_attrs::*;

use crate::gen_::*;

#[implements(Unitc)]
#[component]
pub struct UnitTetherComp {
    /// spawner unit cannot be read directly for technical reasons.
    #[transient]
    spawner: Option<Rc<dyn Unitc>>,
    #[init(-1)]
    spawner_unit_id: i32,
}

impl UnitTetherComp {
    /// `afterRead()`
    pub fn after_read<E: UnitTetherc + ?Sized>(this: &E) {
        if this.spawner_unit_id() != -1 {
            this.set_spawner(Groups::unit().get_by_id(this.spawner_unit_id()).map(|u| u as Rc<dyn Unitc>));
        }
        this.set_spawner_unit_id(-1);
    }

    /// `afterSync()`
    pub fn after_sync<E: UnitTetherc + ?Sized>(this: &E) {
        if this.spawner_unit_id() != -1 {
            this.set_spawner(Groups::unit().get_by_id(this.spawner_unit_id()).map(|u| u as Rc<dyn Unitc>));
        }
        this.set_spawner_unit_id(-1);
    }

    /// `update()`
    pub fn update<E: UnitTetherc + ?Sized>(this: &E) {
        match this.spawner() {
            Some(s) if s.is_valid() && std::ptr::eq(s.team(), this.team()) => {
                this.set_spawner_unit_id(s.id());
            }
            _ => {
                if let Some(me) = this.rc_unitc() {
                    crate::gen_::call::Call::unit_despawn(Some(me.clone()));
                }
            }
        }
    }
}
