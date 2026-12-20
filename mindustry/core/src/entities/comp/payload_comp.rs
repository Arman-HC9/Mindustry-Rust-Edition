// port of: Mindustry-160.8/core/src/mindustry/entities/comp/PayloadComp.java

use std::rc::Rc;
use arc_core::scene::element::ElementExt;

use arc_core::events::Events;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use mindustry_attrs::*;

use crate::content::fx::Fx;
use crate::core::world::World;
use crate::entities::entity_group::EntityGroup;
use crate::entities::units_class::Units;
use crate::game::event_type::{PayloadDropEvent, PickupEvent};
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::build_::Build;
use crate::world::blocks::payloads::build_payload::BuildPayload;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use crate::world::blocks::power::power_graph::PowerGraph;

#[implements(Posc, Rotc, Hitboxc, Unitc)]
#[component]
pub struct PayloadComp {
    payloads: Vec<Rc<dyn Payload>>,
    #[transient]
    payload_power: Option<Rc<PowerGraph>>,
}

impl PayloadComp {
    /// `update()`
    pub fn update<E: Payloadc + ?Sized>(this: &E) {
        if let Some(pp) = this.payload_power() {
            pp.clear();
        }

        let pays: Vec<Rc<dyn Payload>> = this.payloads().clone();
        for pay in pays.iter() {
            if let Some(pb) = pay.as_any().downcast_ref::<BuildPayload>() {
                if pb.build.power().is_some() {
                    if this.payload_power().is_none() {
                        this.set_payload_power(Some(PowerGraph::new_no_entity(false)));
                    }
                    this.payload_power().unwrap().add(Some(&pb.build));
                }
            }
        }

        if let Some(pp) = this.payload_power() {
            pp.update();
        }

        let me = this.rc_unitc();
        for pay in pays.iter() {
            pay.set(this.x(), this.y(), this.rotation());
            pay.update(me.as_ref(), None);
        }

        this.payloads().retain(|p| !p.is_dead());
    }

    /// `remove()`
    pub fn remove<E: Payloadc + ?Sized>(this: &E) {
        for pay in this.payloads().iter() {
            pay.remove();
        }
        this.payloads().clear();
    }

    /// `destroy()`
    pub fn destroy<E: Payloadc + ?Sized>(this: &E) {
        if Vars::state().rules.unit_payloads_explode {
            let pays: Vec<Rc<dyn Payload>> = this.payloads().clone();
            for p in pays {
                p.destroyed();
            }
        }
    }

    /// `contentInfo(Table table, float itemSize, float width)`
    pub fn content_info<E: Payloadc + ?Sized>(this: &E, table: &arc_core::scene::ui::layout::table::Table, item_size: f32, width: f32) {
        table.clear();
        table.top().left();

        let mut pad = 0.0;
        let items = this.payloads().len() as f32;
        if item_size * items + pad * items > width {
            pad = (width - item_size * items) / items;
        }

        let icons: Vec<_> = this.payloads().iter().map(|p| p.icon()).collect();
        for icon in icons {
            table.image_region(&icon).size(item_size).pad_right(pad);
        }
    }

    /// `payloadUsed()`
    pub fn payload_used<E: Payloadc + ?Sized>(this: &E) -> f32 {
        this.payloads().iter().map(|p| p.size() * p.size()).sum()
    }

    /// `canPickup(Unit unit)`
    pub fn can_pickup_unit<E: Payloadc + ?Sized>(this: &E, unit: &Rc<dyn Unitc>) -> bool {
        let ty = this.type_();
        ty.pickup_units.get()
            && this.payload_used() + unit.hit_size() * unit.hit_size() <= ty.payload_capacity.get() + 0.001
            && std::ptr::eq(unit.team(), this.team())
            && unit.is_ai()
            && unit.type_().allowed_in_payloads.get()
    }

    /// `canPickup(Building build)`
    pub fn can_pickup_build<E: Payloadc + ?Sized>(this: &E, build: &Rc<dyn Buildingc>) -> bool {
        let ts = Vars::tilesize as f32;
        let size = build.block().size.get() as f32;
        this.payload_used() + size * size * ts * ts <= this.type_().payload_capacity.get() + 0.001 && build.can_pickup() && std::ptr::eq(build.team(), this.team())
    }

    /// `canPickupPayload(Payload pay)`
    pub fn can_pickup_payload<E: Payloadc + ?Sized>(this: &E, pay: &Rc<dyn Payload>) -> bool {
        this.payload_used() + pay.size() * pay.size() <= this.type_().payload_capacity.get() + 0.001 && (this.type_().pickup_units.get() || pay.as_any().downcast_ref::<UnitPayload>().is_none())
    }

    /// `hasPayload()`
    pub fn has_payload<E: Payloadc + ?Sized>(this: &E) -> bool {
        !this.payloads().is_empty()
    }

    /// `addPayload(Payload load)`
    pub fn add_payload<E: Payloadc + ?Sized>(this: &E, load: Rc<dyn Payload>) {
        this.payloads().push(load);
    }

    /// `pickup(Unit unit)`
    pub fn pickup_unit<E: Payloadc + ?Sized>(this: &E, unit: &Rc<dyn Unitc>) {
        if unit.is_added() {
            unit.team().data().update_count(Some(unit.type_()), 1);
        }

        unit.remove();
        this.add_payload(Rc::new(UnitPayload::new(unit.clone())));
        Fx::unit_pickup().at_pos(&**unit);
        if Vars::net().client() {
            // PORT-INCOMPLETE: `netClient.clearRemovedEntity(unit.id)` (client networking not ported)
        }
        if let Some(me) = this.rc_unitc() {
            crate::gen_::Sounds::payloadPickup().at_pos_pitch(&*me, Mathf::random_range(0.9, 1.1));
        }

        if let Some(me) = this.rc_unitc() {
            Events::fire(&PickupEvent { carrier: me, unit: Some(unit.clone()), build: None });
        }
    }

    /// `pickup(Building tile)`
    pub fn pickup_build<E: Payloadc + ?Sized>(this: &E, tile: &Rc<dyn Buildingc>) {
        tile.picked_up();
        tile.tile().remove();
        tile.after_picked_up();

        this.add_payload(Rc::new(BuildPayload::new_build(tile.clone())));
        Fx::unit_pickup().at_pos(&**tile);
        if let Some(me) = this.rc_unitc() {
            crate::gen_::Sounds::payloadPickup().at_pos(&*me);
        }

        if let Some(me) = this.rc_unitc() {
            Events::fire(&PickupEvent { carrier: me, unit: None, build: Some(tile.clone()) });
        }
    }

    /// `dropLastPayload()`
    pub fn drop_last_payload<E: Payloadc + ?Sized>(this: &E) -> bool {
        let Some(load) = this.payloads().last().cloned() else { return false };

        // can't drop
        if this.try_drop_payload(&load) {
            this.payloads().pop();
            return true;
        }
        false
    }

    /// `tryDropPayload(Payload payload)`
    pub fn try_drop_payload<E: Payloadc + ?Sized>(this: &E, payload: &Rc<dyn Payload>) -> bool {
        let on = this.tile_on();

        // clear removed state of unit so it can be synced
        if Vars::net().client() && payload.as_any().downcast_ref::<UnitPayload>().is_some() {
            // PORT-INCOMPLETE: `netClient.clearRemovedEntity(u.unit.id)`
        }

        // drop off payload on an acceptor if possible
        if let Some(on) = &on {
            if let Some(b) = on.build() {
                if std::ptr::eq(b.team(), this.team()) && b.accept_payload(&b, payload) {
                    Fx::unit_drop().at_pos(&*b);
                    b.handle_payload(&b, payload);
                    this.play_payload_drop_sound(payload);
                    return true;
                }
            }
        }

        if let Some(b) = payload.as_any().downcast_ref::<BuildPayload>() {
            return this.drop_block(b);
        } else if let Some(p) = payload.as_any().downcast_ref::<UnitPayload>() {
            return this.drop_unit(p);
        }
        false
    }

    /// `canDropPayload()`
    pub fn can_drop_payload<E: Payloadc + ?Sized>(this: &E) -> bool {
        let Some(payload) = this.payloads().last().cloned() else { return false };
        let on = this.tile_on();

        // drop off payload on an acceptor if possible
        if let Some(on) = &on {
            if let Some(b) = on.build() {
                if std::ptr::eq(b.team(), this.team()) && b.accept_payload(&b, &payload) {
                    return true;
                }
            }
        }

        if let Some(b) = payload.as_any().downcast_ref::<BuildPayload>() {
            let tile = &b.build;
            let off = tile.block().offset.get();
            let tx = World::to_tile(this.x() - off);
            let ty = World::to_tile(this.y() - off);
            return Vars::world().tile(tx, ty).is_some() && Build::valid_place_visible(tile.block(), tile.team(), tx, ty, tile.rotation(), false);
        } else if let Some(p) = payload.as_any().downcast_ref::<UnitPayload>() {
            let u = &p.unit;
            let v = Vec2::new(0.0, 0.0);
            return !(!u.can_pass(World::to_tile(this.x() + v.x), World::to_tile(this.y() + v.y)) || Units::count_square(this.x(), this.y(), u.physic_size(), |o| o.is_grounded() && o.hit_size() > 14.0) > 1);
        }
        false
    }

    /// `dropUnit(UnitPayload payload)`
    pub fn drop_unit<E: Payloadc + ?Sized>(this: &E, payload: &UnitPayload) -> bool {
        let u = &payload.unit;

        // can't drop ground units
        let mut v = Vec2::new(0.0, 0.0);
        v.set_xy(Mathf::random_range(-1.0, 1.0), Mathf::random_range(-1.0, 1.0)).set_length(Mathf::random_f(2.0));
        if !u.can_pass(World::to_tile(this.x() + v.x), World::to_tile(this.y() + v.y)) || Units::count_square(this.x(), this.y(), u.physic_size(), |o| o.is_grounded() && o.hit_size() > 14.0) > 1 {
            return false;
        }

        if let Some(me) = this.rc_unitc() {
            Fx::unit_drop().at_pos(&*me);
        }

        // clients do not drop payloads
        if Vars::net().client() {
            return true;
        }

        u.set(this.x() + v.x, this.y() + v.y);
        u.set_rotation(this.rotation());
        // reassign unit ID, since it was set to null
        u.set_id(EntityGroup::<dyn Entityc>::next_id());
        // ensure unit is added to the group
        if !u.is_added() {
            u.team().data().update_count(Some(u.type_()), -1);
        }
        u.add();
        u.unloaded();
        if let Some(me) = this.rc_unitc() {
            Events::fire(&PayloadDropEvent { carrier: me, unit: Some(u.clone()), build: None });
        }
        let p: Rc<dyn Payload> = Rc::new(UnitPayload::new(u.clone()));
        this.play_payload_drop_sound(&p);

        true
    }

    /// @return whether the tile has been successfully placed.
    /// `dropBlock(BuildPayload payload)`
    pub fn drop_block<E: Payloadc + ?Sized>(this: &E, payload: &BuildPayload) -> bool {
        let tile = &payload.build;
        let off = tile.block().offset.get();
        let tx = World::to_tile(this.x() - off);
        let ty = World::to_tile(this.y() - off);
        let on = Vars::world().tile(tx, ty);
        if let Some(on) = on {
            if Build::valid_place_visible(tile.block(), tile.team(), tx, ty, tile.rotation(), false) {
                payload.place_rot(&on, tile.rotation());
                if let Some(me) = this.rc_unitc() {
                    Events::fire(&PayloadDropEvent { carrier: me, unit: None, build: Some(tile.clone()) });
                }

                if let Some(name) = this.get_controller_name() {
                    payload.build.set_last_accessed(Some(name));
                }

                Fx::unit_drop().at_pos(&**tile);
                on.block().place_effect.get().at_rot(on.drawx(), on.drawy(), on.block().size.get() as f32);
                on.block().place_sound.borrow().at_pos(&**tile);
                return true;
            }
        }

        false
    }

    /// `playPayloadDropSound(Payload payload)`
    pub fn play_payload_drop_sound<E: Payloadc + ?Sized>(this: &E, payload: &Rc<dyn Payload>) {
        let drop_sound = if payload.size() <= 12.0 {
            crate::gen_::Sounds::payloadDrop1()
        } else if payload.size() <= 20.0 {
            crate::gen_::Sounds::payloadDrop2()
        } else {
            crate::gen_::Sounds::payloadDrop3()
        };
        if let Some(me) = this.rc_unitc() {
            drop_sound.at_pos_pitch(&*me, Mathf::random_range(0.9, 1.1));
        }
    }
}
