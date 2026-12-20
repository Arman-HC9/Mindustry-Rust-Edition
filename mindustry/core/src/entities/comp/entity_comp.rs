// port of: Mindustry-160.8/core/src/mindustry/entities/comp/EntityComp.java

//! Port notes (all components): a component is read by the entity generator (`mindustry-macros`, `EntityProcess`).
//! Its fields are listed by `#[component] struct XComp { … }` (which compiles to a unit struct), its methods are
//! associated functions generic over the entity (`this: &E`), which reach the fields through the accessors of the
//! generated interfaces (`this.x()`, `this.set_x(v)`). `self()`/`as()` are `rc_xc()`/`as_xc()`.

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use mindustry_attrs::*;

use crate::entities::entity_group::EntityGroup;
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::blocks::rot_block::RotBlock;

#[base_component]
#[component]
pub struct EntityComp {
    #[transient]
    added: bool,
    #[transient]
    #[init(EntityGroup::next_id())]
    id: i32,
}

impl EntityComp {
    /// `isAdded()`
    pub fn is_added<E: Entityc + ?Sized>(this: &E) -> bool {
        this.added()
    }

    /// `update()`
    pub fn update<E: Entityc + ?Sized>(_this: &E) {}

    /// `remove()`
    pub fn remove<E: Entityc + ?Sized>(this: &E) {
        this.set_added(false);
    }

    /// `add()`
    pub fn add<E: Entityc + ?Sized>(this: &E) {
        this.set_added(true);
    }

    /// `isLocal()`
    pub fn is_local<E: Entityc + ?Sized>(this: &E) -> bool {
        let player = Vars::player_opt();
        let this_ptr = this as *const E as *const ();
        if player.as_ref().is_some_and(|p| std::ptr::addr_eq(std::rc::Rc::as_ptr(p), this_ptr)) {
            return true;
        }
        match this.as_unitc() {
            None => false,
            // `u.controller() == player` (identity; both may be null)
            Some(u) => match (u.controller_opt(), &player) {
                (None, None) => true,
                (Some(c), Some(p)) => std::ptr::addr_eq(std::rc::Rc::as_ptr(&c), std::rc::Rc::as_ptr(p)),
                _ => false,
            },
        }
    }

    /// `isRemote()`
    pub fn is_remote<E: Entityc + ?Sized>(this: &E) -> bool {
        this.as_unitc().is_some_and(|u| u.is_player()) && !this.is_local()
    }

    /// `classId()`
    #[internal_impl]
    #[abstract_]
    pub fn class_id<E: Entityc + ?Sized>(_this: &E) -> i32 {
        unreachable!()
    }

    /// `serialize()`
    #[internal_impl]
    #[abstract_]
    pub fn serialize<E: Entityc + ?Sized>(_this: &E) -> bool {
        unreachable!()
    }

    /// `read(Reads read)`
    #[method_priority(1)]
    pub fn read<E: Entityc + ?Sized>(this: &E, _read: &mut Reads) {
        this.after_read();
    }

    /// `write(Writes write)`
    pub fn write<E: Entityc + ?Sized>(_this: &E, _write: &mut Writes) {}

    /// `beforeWrite()`
    pub fn before_write<E: Entityc + ?Sized>(_this: &E) {}

    /// `afterRead()`
    pub fn after_read<E: Entityc + ?Sized>(_this: &E) {}

    /// called after all entities have been read (useful for ID resolution)
    /// `afterReadAll()`
    pub fn after_read_all<E: Entityc + ?Sized>(_this: &E) {}

    /// `instanceof ChainedBuilding`
    pub fn as_chained_building<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::world::blocks::distribution::chained_building::ChainedBuilding> {
        None
    }

    /// `instanceof HeatBlock`
    pub fn as_heat_block<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::world::blocks::heat::heat_block::HeatBlock> {
        None
    }

    /// `instanceof HeatConsumer`
    pub fn as_heat_consumer<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::world::blocks::heat::heat_consumer::HeatConsumer> {
        None
    }

    /// `instanceof ControlBlock`
    pub fn as_control_block<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::world::blocks::control_block::ControlBlock> {
        None
    }

    /// `instanceof ExplosionShield`
    pub fn as_explosion_shield<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::world::blocks::explosion_shield::ExplosionShield> {
        None
    }

    /// `instanceof UnitTetherBlock`
    pub fn as_unit_tether_block<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::world::blocks::unit_tether_block::UnitTetherBlock> {
        None
    }

    /// `instanceof LaunchAnimator`
    pub fn as_launch_animator<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::world::blocks::launch_animator::LaunchAnimator> {
        None
    }

    /// `instanceof Ranged` (port: entities that have a range override it).
    pub fn as_ranged<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::logic::ranged::Ranged> {
        None
    }

    /// `instanceof LPrintable` (port: entities that print override it).
    pub fn as_printable<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::logic::l_printable::LPrintable> {
        None
    }

    /// `instanceof LReadable` (port: entities that are readable override it).
    pub fn as_readable<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::logic::l_readable::LReadable> {
        None
    }

    /// `instanceof LWritable` (port: entities that are writable override it).
    pub fn as_writable<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::logic::l_writable::LWritable> {
        None
    }

    /// `instanceof LDrawable` (port: entities that can be drawn on override it).
    pub fn as_drawable<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn crate::logic::l_drawable::LDrawable> {
        None
    }

    /// `instanceof RotBlock` (port: entities that are rotated blocks override it).
    pub fn as_rot_block<E: Entityc + ?Sized>(_this: &E) -> Option<&dyn RotBlock> {
        None
    }
}
