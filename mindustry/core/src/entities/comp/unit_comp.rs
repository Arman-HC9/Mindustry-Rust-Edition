// port of: Mindustry-160.8/core/src/mindustry/entities/comp/UnitComp.java

//! Port notes: `controller` is `Option<Rc<dyn UnitController>>` (null until the type is set, like Java).
//! `controller()` reads it (NullPointerException when unset) and `set_controller(next)` is the Java setter method.

use std::rc::Rc;

use arc_core::math::angles::Angles;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use arc_core::events::Events;
use arc_core::rt::fdlibm;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::game::team::Team;
use crate::content::blocks::Blocks;
use crate::content::unit_types::UnitTypes;
use crate::entities::abilities::ability::AbilityT;
use crate::entities::units::unit_controller::UnitController;
use crate::content::fx::Fx;
use crate::entities::damage::Damage;
use crate::entities::effect_class::Effect;
use crate::game::event_type::{Trigger, UnitDestroyEvent};
use crate::gen_::*;
use crate::graphics::trail::Trail;
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::blocks::environment::floor::Floor;

#[implements(
    Healthc, Physicsc, Hitboxc, Statusc, Teamc, Itemsc, Rotc, Unitc, Weaponsc, Drawc, Syncc, Shieldc, Minerc, Builderc,
    crate::logic::ranged::Ranged
)]
#[component(base = true)]
pub struct UnitComp {
    #[java_name("controller")]
    controller_ref: Option<Rc<dyn UnitController>>,
    #[init(Vec::new())]
    abilities: Vec<Rc<dyn AbilityT>>,
    #[init(UnitTypes::alpha())]
    type_: &'static dyn UnitTypeT,
    spawned_by_core: bool,
    flag: f64,

    #[transient]
    trail: Option<Trail>,
    // TODO could be better represented as a unit
    #[transient]
    docked_type: Option<&'static dyn UnitTypeT>,

    #[transient]
    last_commanded: Option<String>,
    #[transient]
    #[init(-1.0)]
    shadow_alpha: f32,
    #[transient]
    heal_time: f32,
    #[transient]
    last_fog_pos: i32,
    /// Only used in suicide units
    #[transient]
    has_target: bool,
    #[transient]
    #[init(Mathf::random_f(10.0))]
    resupply_time: f32,
    #[transient]
    was_player: bool,
    #[transient]
    was_healed: bool,

    #[sync_local]
    elevation: f32,
    #[transient]
    was_flying: bool,
    #[transient]
    drown_time: f32,
    #[transient]
    splash_timer: f32,
    #[transient]
    last_drown_floor: Option<&'static Floor>,
}

impl UnitComp {
    pub const warpDst: f32 = 8.0;

    /// `checkTarget(boolean targetAir, boolean targetGround)`
    pub fn check_target<E: Unitc + ?Sized>(this: &E, target_air: bool, target_ground: bool) -> bool {
        (this.is_grounded() && target_ground) || (this.is_flying() && target_air)
    }

    /// `isGrounded()`
    pub fn is_grounded<E: Unitc + ?Sized>(this: &E) -> bool {
        this.elevation() < 0.001
    }

    /// `isFlying()`
    pub fn is_flying<E: Unitc + ?Sized>(this: &E) -> bool {
        this.elevation() >= 0.09
    }

    /// `canDrown()`
    pub fn can_drown<E: Unitc + ?Sized>(this: &E) -> bool {
        this.is_grounded() && this.type_().can_drown.get()
    }

    /// `drownFloor()`
    pub fn drown_floor<E: Unitc + ?Sized>(this: &E) -> Option<&'static Floor> {
        Some(this.floor_on())
    }

    /// `wobble()`
    pub fn wobble<E: Unitc + ?Sized>(this: &E) {
        let t = Time::get();
        let phase = t.time + (this.id() % 10) as f32 * 12.0;
        this.set_x(this.x() + Mathf::sin_scl(phase, 25.0, 0.05) * t.delta * this.elevation());
        this.set_y(this.y() + Mathf::cos_scl(phase, 25.0, 0.05) * t.delta * this.elevation());
    }

    /// `moveAt(Vec2 vector, float acceleration)`
    pub fn move_at_accel<E: Unitc + ?Sized>(this: &E, vector: Vec2, acceleration: f32) {
        // target vector (`tmp1`)
        let t = vector;
        // delta vector (`tmp2`)
        let mut d = t;
        let mut vel = this.vel();
        d.sub(&vel).limit(acceleration * vector.len() * Time::get().delta);
        vel.add(&d);
    }

    /// `floorSpeedMultiplier()`
    pub fn floor_speed_multiplier<E: Unitc + ?Sized>(this: &E) -> f32 {
        let on = if this.is_flying() || this.type_().hovering.get() { Floor::of_block(Blocks::air()) } else { this.floor_on() };
        fdlibm::pow(on.speed_multiplier.get() as f64, this.type_().floor_multiplier.get() as f64) as f32 * this.speed_multiplier()
    }

    /// Called when this unit was unloaded from a factory or spawn point.
    /// `unloaded()`
    pub fn unloaded<E: Unitc + ?Sized>(_this: &E) {}

    /// `updateBoosting(boolean boost)`
    pub fn update_boosting<E: Unitc + ?Sized>(this: &E, boost: bool) {
        this.update_boosting_event(boost, false);
    }

    /// `updateBoosting(boolean boost, boolean event)`
    pub fn update_boosting_event<E: Unitc + ?Sized>(this: &E, boost: bool, event: bool) {
        let ty = this.type_();
        if !ty.can_boost.get() || this.dead() {
            return;
        }

        let should_boost = boost || this.on_solid() || (this.is_flying() && !this.can_land());
        this.set_elevation(Mathf::approach_delta(
            this.elevation(),
            if ty.can_boost.get() { Mathf::num(should_boost) as f32 } else { 0.0 },
            if should_boost { ty.rise_speed.get() } else { ty.descent_speed.get() },
        ));
        if event {
            Events::fire_enum(Trigger::unitCommandBoost);
        }
    }

    /// Move based on preferred unit movement type.
    /// `movePref(Vec2 movement)`
    pub fn move_pref<E: Unitc + ?Sized>(this: &E, movement: Vec2) {
        if this.type_().omni_movement.get() {
            this.move_at(movement);
        } else {
            this.rotate_move(movement);
        }
    }

    /// `moveAt(Vec2 vector)`
    pub fn move_at<E: Unitc + ?Sized>(this: &E, vector: Vec2) {
        this.move_at_accel(vector, this.type_().accel.get());
    }

    /// `approach(Vec2 vector)`
    pub fn approach<E: Unitc + ?Sized>(this: &E, vector: Vec2) {
        let alpha = this.type_().accel.get() * this.speed();
        this.vel().approach_delta(&vector, alpha);
    }

    /// `rotateMove(Vec2 vec)`
    pub fn rotate_move<E: Unitc + ?Sized>(this: &E, vec: Vec2) {
        // `Tmp.v2`
        let mut v = Vec2::new(0.0, 0.0);
        v.trns(this.rotation(), vec.len());
        this.move_at(v);

        if !vec.is_zero() {
            this.set_rotation(Angles::move_toward(this.rotation(), vec.angle(), this.type_().rotate_speed.get() * Time::get().delta * this.speed_multiplier()));
        }
    }

    /// `aimLook(Position pos)`
    pub fn aim_look<E: Unitc + ?Sized>(this: &E, pos: &dyn Position) {
        this.aim_pos(pos);
        this.look_at_pos(pos);
    }

    /// `aimLook(float x, float y)`
    pub fn aim_look_xy<E: Unitc + ?Sized>(this: &E, x: f32, y: f32) {
        this.aim(x, y);
        this.look_at_xy(x, y);
    }

    /// @return approx. square size of the physical hitbox for physics
    /// `isPathImpassable(int tileX, int tileY)`
    pub fn is_path_impassable<E: Unitc + ?Sized>(this: &E, tile_x: i32, tile_y: i32) -> bool {
        !this.type_().flying.get()
            && Vars::world().tiles().in_(tile_x, tile_y)
            && this.type_().path_cost.borrow().as_ref().is_some_and(|c| c(this.team().id, Vars::pathfinder().get(tile_x, tile_y)) == -1)
    }

    /// `physicSize()`
    pub fn physic_size<E: Unitc + ?Sized>(this: &E) -> f32 {
        this.hit_size_field() * 0.7
    }

    /// @return whether there is solid, un-occupied ground under this unit.
    /// `canLand()`
    pub fn can_land<E: Unitc + ?Sized>(this: &E) -> bool {
        let psize = this.physic_size();
        let self_ptr = this as *const E as *const ();
        !this.on_solid()
            && !crate::entities::units_class::Units::any(
                this.x() - psize / 2.0,
                this.y() - psize / 2.0,
                psize,
                psize,
                |f| !std::ptr::addr_eq(Rc::as_ptr(f), self_ptr) && f.is_grounded(),
            )
    }

    /// `inRange(Position other)`
    pub fn in_range<E: Unitc + ?Sized>(this: &E, other: &dyn Position) -> bool {
        this.within_pos(other, this.type_().range.get())
    }

    /// `hasWeapons()`
    pub fn has_weapons<E: Unitc + ?Sized>(this: &E) -> bool {
        this.type_().has_weapons()
    }

    /// @return speed with boost & floor multipliers factored in.
    /// `speed()`
    pub fn speed<E: Unitc + ?Sized>(this: &E) -> f32 {
        let ty = this.type_();
        let strafe_penalty = if this.is_grounded() || !this.is_player() {
            1.0
        } else {
            let a = this.vel().angle();
            Mathf::lerp(1.0, ty.strafe_penalty.get(), Angles::angle_dist(a, this.rotation()) / 180.0)
        };
        let boost = Mathf::lerp(1.0, if ty.can_boost.get() { ty.boost_multiplier.get() } else { 1.0 }, this.elevation());
        ty.speed.get() * strafe_penalty * boost * this.floor_speed_multiplier()
    }

    /// @return where the unit wants to look at.
    /// `prefRotation()`
    pub fn pref_rotation<E: Unitc + ?Sized>(this: &E) -> f32 {
        if this.actively_building() && this.type_().rotate_to_building.get() {
            let plan = this.build_plan().unwrap_or_else(|| panic!("NullPointerException: buildPlan"));
            return this.angle_to(&*plan);
        } else if let Some(tile) = this.mine_tile() {
            return this.angle_to(&*tile);
        } else if this.moving() && this.type_().omni_movement.get() {
            return this.vel().angle();
        }
        this.rotation()
    }

    /// `ammof()`
    pub fn ammof<E: Unitc + ?Sized>(_this: &E) -> f32 {
        1.0
    }

    /// `icon()`: a preview UI icon for this unit.
    pub fn icon<E: Unitc + ?Sized>(this: &E) -> Option<arc_core::graphics::g2d::texture_region::TextureRegion> {
        this.type_().ui_icon.borrow().clone()
    }

    /// `displayable()`
    pub fn displayable<E: Unitc + ?Sized>(this: &E) -> bool {
        this.type_().hoverable.get()
    }

    /// `range()`
    #[iface(crate::logic::ranged::Ranged)]
    pub fn range<E: Unitc + ?Sized>(this: &E) -> f32 {
        this.type_().max_range.get()
    }

    /// `clipSize()`
    #[replace]
    pub fn clip_size<E: Unitc + ?Sized>(this: &E) -> f32 {
        let ty = this.type_();
        if this.is_building() {
            return if Vars::state().rules.infinite_resources {
                f32::MAX
            } else {
                arc_core::math::mathf::java_fmax(ty.clip_size.get(), ty.region.borrow().width as f32) + ty.build_range.get() + (Vars::tilesize * 4) as f32
            };
        }
        if this.mining() {
            return ty.clip_size.get() + ty.mine_range.get();
        }
        ty.clip_size.get()
    }

    /// `canShoot()`
    #[replace]
    pub fn can_shoot<E: Unitc + ?Sized>(this: &E) -> bool {
        // cannot shoot while boosting
        !this.disarmed() && !(this.type_().can_boost.get() && this.is_flying())
    }

    /// `isEnemy()`
    pub fn is_enemy<E: Unitc + ?Sized>(this: &E) -> bool {
        this.type_().is_enemy.get()
    }

    /// `collision(Hitboxc other, float x, float y)`
    pub fn collision<E: Unitc + ?Sized>(this: &E, other: &dyn Hitboxc, _x: f32, _y: f32) {
        if let Some(bullet) = other.as_bulletc() {
            this.controller().hit(bullet);
        }
    }

    /// `itemCapacity()`
    pub fn item_capacity<E: Unitc + ?Sized>(this: &E) -> i32 {
        this.type_().item_capacity.get()
    }

    /// `bounds()`
    pub fn bounds<E: Unitc + ?Sized>(this: &E) -> f32 {
        this.hit_size_field() * 2.0
    }

    /// `controller(UnitController next)`
    pub fn set_controller<E: Unitc + ?Sized>(this: &E, next: Rc<dyn UnitController>) {
        this.set_controller_ref(Some(next.clone()));
        let me = this.rc_unitc().unwrap_or_else(|| panic!("ClassCastException: not a Unit"));
        let same = next.unit().is_some_and(|u| Rc::ptr_eq(&u, &me));
        if !same {
            next.set_unit(Some(me));
        }
    }

    /// `controller()`
    pub fn controller<E: Unitc + ?Sized>(this: &E) -> Rc<dyn UnitController> {
        this.controller_ref().unwrap_or_else(|| panic!("NullPointerException: Unit.controller is null"))
    }

    /// `controller` (nullable: before the type is set)
    pub fn controller_opt<E: Unitc + ?Sized>(this: &E) -> Option<Rc<dyn UnitController>> {
        this.controller_ref()
    }

    /// `resetController()`
    pub fn reset_controller<E: Unitc + ?Sized>(this: &E) {
        this.set_controller(this.type_().create_controller(this.as_unitc().unwrap()));
    }

    /// `isAI()`
    pub fn is_ai<E: Unitc + ?Sized>(this: &E) -> bool {
        this.controller_opt().is_some_and(|c| c.as_ai().is_some())
    }

    /// @return whether the unit *can* be commanded, even if its controller is not currently CommandAI.
    /// `allowCommand()`
    pub fn allow_command<E: Unitc + ?Sized>(this: &E) -> bool {
        this.controller_opt().is_some_and(|c| (*c).controller_any().is::<crate::ai::types::command_ai::CommandAI>())
    }

    /// @return whether the unit has a CommandAI controller
    /// `isCommandable()`
    pub fn is_commandable<E: Unitc + ?Sized>(this: &E) -> bool {
        this.controller_opt().is_some_and(|c| (*c).controller_any().is::<crate::ai::types::command_ai::CommandAI>())
    }

    /// `command()`
    pub fn command<E: Unitc + ?Sized>(this: &E) -> Rc<crate::ai::types::command_ai::CommandAI> {
        let ctrl = this.controller();
        if let Some(ai) = (*ctrl).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>() {
            ai.rc()
        } else {
            panic!("IllegalArgumentException: Unit cannot be commanded - check isCommandable() first.");
        }
    }

    /// `playerControllable()`
    pub fn player_controllable<E: Unitc + ?Sized>(this: &E) -> bool {
        this.type_().player_controllable.get()
            && !this.controller_opt().is_some_and(|c| {
                (*c).controller_any()
                    .downcast_ref::<crate::ai::types::logic_ai::LogicAI>()
                    .is_some_and(|ai| ai.controller.borrow().as_ref().is_some_and(|b| b.block().privileged.get()))
            })
    }

    /// `set(UnitType def, UnitController controller)`
    pub fn set_type_controller<E: Unitc + ?Sized>(this: &E, def: &'static dyn UnitTypeT, controller: Rc<dyn UnitController>) {
        if !std::ptr::addr_eq(this.type_() as *const dyn UnitTypeT, def as *const dyn UnitTypeT) {
            this.set_type(def);
        }
        this.set_controller(controller);
    }

    /// `lookAt(float angle)`
    pub fn look_at<E: Unitc + ?Sized>(this: &E, angle: f32) {
        this.set_rotation(Angles::move_toward(this.rotation(), angle, this.type_().rotate_speed.get() * Time::get().delta * this.speed_multiplier()));
    }

    /// `lookAt(Position pos)`
    pub fn look_at_pos<E: Unitc + ?Sized>(this: &E, pos: &dyn Position) {
        this.look_at(this.angle_to(pos));
    }

    /// `lookAt(float x, float y)`
    pub fn look_at_xy<E: Unitc + ?Sized>(this: &E, x: f32, y: f32) {
        this.look_at(this.angle_to_xy(x, y));
    }

    /// `canTarget(Teamc other)`
    pub fn can_target<E: Unitc + ?Sized>(this: &E, other: Option<&dyn Teamc>) -> bool {
        let Some(other) = other else { return false };
        match other.as_unitc() {
            Some(u) => u.check_target(this.type_().target_air.get(), this.type_().target_ground.get()),
            None => other.as_buildingc().is_some() && this.type_().target_ground.get(),
        }
    }

    /// `isMissile()`
    pub fn is_missile<E: Unitc + ?Sized>(this: &E) -> bool {
        this.as_timed_killc().is_some()
    }

    /// `collisionLayer()`
    pub fn collision_layer<E: Unitc + ?Sized>(this: &E) -> i32 {
        let ty = this.type_();
        // PhysicsProcess: layerGround = 0, layerLegs = 1, layerFlying = 2
        if ty.allow_leg_step.get() && ty.leg_physics_layer.get() {
            1
        } else if this.is_grounded() {
            0
        } else {
            2
        }
    }

    /// `setType(UnitType type)`
    pub fn set_type<E: Unitc + ?Sized>(this: &E, ty: &'static dyn UnitTypeT) {
        this.set_type_(ty);
        this.set_max_health(ty.health.get());
        this.set_drag(ty.drag.get());
        this.set_armor(ty.armor.get());
        this.set_hit_size(ty.hit_size.get());

        if this.mounts().len() != ty.weapons.borrow().len() {
            this.setup_weapons(ty);
        }
        let type_abilities = ty.abilities.borrow().clone();
        let replace = {
            let abilities = this.abilities();
            abilities.len() != type_abilities.len()
                || (!abilities.is_empty() && abilities[0].simple_name() == "EmptyDataAbility")
        };
        if replace {
            let old = this.abilities().clone();
            let mut abilities: Vec<Rc<dyn AbilityT>> = Vec::with_capacity(type_abilities.len());
            for (i, a) in type_abilities.iter().enumerate() {
                let copy = a.copy();
                if i < old.len() {
                    copy.data.set(old[i].data.get());
                }
                abilities.push(copy);
            }
            *this.abilities() = abilities;
        }
        if this.controller_ref().is_none() {
            this.set_controller(ty.create_controller(this.as_unitc().unwrap()));
        }
    }

    /// `afterSync()`
    pub fn after_sync<E: Unitc + ?Sized>(this: &E) {
        // set up type info after reading
        this.set_type(this.type_());
        let me = this.rc_unitc();
        this.controller().set_unit(me);
    }

    /// `afterRead()`
    pub fn after_read<E: Unitc + ?Sized>(this: &E) {
        this.set_type(this.type_());
        let me = this.rc_unitc();
        this.controller().set_unit(me);
        // reset controller state
        if !this.controller().as_ai().is_some_and(|ai| ai.keep_state()) {
            this.set_controller(this.type_().create_controller(this.as_unitc().unwrap()));
        }
    }

    /// `afterReadAll()`
    pub fn after_read_all<E: Unitc + ?Sized>(this: &E) {
        if let Some(me) = this.as_unitc() {
            this.controller().after_read(me);
        }
    }

    /// `cap()`
    pub fn cap<E: Unitc + ?Sized>(this: &E) -> i32 {
        crate::entities::units_class::Units::get_cap(this.team())
    }

    /// `count()`
    pub fn count<E: Unitc + ?Sized>(this: &E) -> i32 {
        this.team().data().count_type(this.type_())
    }

    /// `add()`
    pub fn add<E: Unitc + ?Sized>(this: &E) {
        this.team().data().update_count(Some(this.type_()), 1);

        // check if over unit cap
        if this.type_().use_unit_cap.get() && Self::count(this) > Self::cap(this) && !this.spawned_by_core() && !this.dead() && !Vars::state().rules.editor {
            crate::gen_::call::Call::unit_cap_death(this.rc_unitc());
            this.team().data().update_count(Some(this.type_()), -1);
        }

        if let Some(me) = this.rc_unitc() {
            Vars::unit_physics().add(&me);
        }
    }

    /// `remove()`
    pub fn remove<E: Unitc + ?Sized>(this: &E) {
        this.team().data().update_count(Some(this.type_()), -1);
        if let Some(c) = this.controller_ref() {
            if let Some(me) = this.as_unitc() {
                c.removed(me);
            }
        }

        // make sure trail doesn't just go poof
        let faded = this.trail().as_ref().filter(|t| t.size() > 0).map(|t| (t.width(), t.copy()));
        if let Some((width, trail)) = faded {
            let color = this.type_().trail_color.get().unwrap_or_else(|| this.team().color.get());
            crate::content::fx::Fx::trail_fade().at_full(this.x(), this.y(), width, color, Some(Rc::new(std::cell::RefCell::new(trail))));
        }
    }

    /// `targetable(Team targeter)`
    pub fn targetable<E: Unitc + ?Sized>(this: &E, targeter: &'static crate::game::team::Team) -> bool {
        this.type_().targetable_unit(this.as_unitc().unwrap(), targeter)
    }

    /// `hittable()`
    pub fn hittable<E: Unitc + ?Sized>(this: &E) -> bool {
        this.type_().hittable_unit(this.as_unitc().unwrap())
    }

    /// `collides(Hitboxc other)`
    #[replace]
    pub fn collides<E: Unitc + ?Sized>(this: &E, _other: &dyn Hitboxc) -> bool {
        this.hittable()
    }

    /// `isSyncHidden(Team team)`
    #[replace]
    pub fn is_sync_hidden<E: Unitc + ?Sized>(this: &E, team: &'static Team) -> bool {
        // shooting reveals position so bullets can be seen
        !this.is_shooting() && Self::in_fog_to(this, team)
    }

    /// `handleSyncHidden()`
    #[replace]
    pub fn handle_sync_hidden<E: Unitc + ?Sized>(this: &E) {
        this.remove();
        Vars::net_client().clear_removed_entity(this.id());
    }

    /// `inFogTo(Team viewer)`
    #[replace]
    pub fn in_fog_to<E: Unitc + ?Sized>(this: &E, viewer: &'static Team) -> bool {
        if std::ptr::eq(this.team(), viewer) || !Vars::state().rules.fog {
            return false;
        }

        let fc = Vars::fog_control();
        if this.hit_size() <= 16.0 {
            !fc.is_visible(Some(viewer), this.x(), this.y())
        } else {
            // for large hitsizes, check around the unit instead
            let trns = this.hit_size() / 2.0;
            for p in arc_core::math::geom::geometry::d8.iter() {
                if fc.is_visible(Some(viewer), this.x() + p.x as f32 * trns, this.y() + p.y as f32 * trns) {
                    return false;
                }
            }
            true
        }
    }

    /// `killable()`
    pub fn killable<E: Unitc + ?Sized>(this: &E) -> bool {
        this.type_().killable_unit(this.as_unitc().unwrap())
    }

    /// `landed()`
    pub fn landed<E: Unitc + ?Sized>(this: &E) {
        if this.type_().mech_land_shake.get() > 0.0 {
            crate::entities::effect_class::Effect::shake(this.type_().mech_land_shake.get(), this.type_().mech_land_shake.get(), this.as_unitc().unwrap());
        }
        this.type_().landed(this.as_unitc().unwrap());
    }

    /// `heal(float amount)`
    pub fn heal_amount<E: Unitc + ?Sized>(this: &E, amount: f32) {
        if this.health() < this.max_health() && amount > 0.0 {
            this.set_was_healed(true);
        }
    }

    /// `updateDrowning()`
    pub fn update_drowning<E: Unitc + ?Sized>(this: &E) {
        let floor = this.drown_floor();

        match floor {
            Some(floor) if floor.is_liquid.get() && floor.drown_time.get() > 0.0 && this.can_drown() => {
                this.set_last_drown_floor(Some(floor));
                this.set_drown_time(
                    this.drown_time() + Time::get().delta / (this.hit_size_field() / 8.0 * this.type_().drown_time_multiplier.get() * floor.drown_time.get()),
                );
                if Mathf::chance_delta(0.05) {
                    floor.drown_update_effect.get().at_rot_color(this.x(), this.y(), this.hit_size_field(), floor.map_color.get());
                }

                if this.drown_time() >= 0.999 && !Vars::net().client() {
                    this.kill();
                    if let Some(me) = this.rc_unitc() {
                        Events::fire(&crate::game::event_type::UnitDrownEvent { unit: me });
                    }
                }
            }
            _ => {
                this.set_drown_time(this.drown_time() - Time::get().delta / 50.0);
            }
        }

        this.set_drown_time(Mathf::clamp(this.drown_time(), 0.0, 1.0));
    }

    /// `shouldUpdateController()`
    pub fn should_update_controller<E: Unitc + ?Sized>(_this: &E) -> bool {
        true
    }

    /// `display(Table table)`
    pub fn display<E: Unitc + ?Sized>(this: &E, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        if let Some(me) = this.rc_unitc() {
            this.type_().display(&me, table);
        }
    }

    /// `isPlayer()`
    pub fn is_player<E: Unitc + ?Sized>(this: &E) -> bool {
        this.controller_ref().is_some_and(|c| (*c).controller_any().is::<crate::gen_::Player>())
    }

    /// `getControllerName()`
    pub fn get_controller_name<E: Unitc + ?Sized>(this: &E) -> Option<String> {
        if this.is_player() {
            return this.controller_ref().and_then(|c| (*c).controller_any().downcast_ref::<crate::gen_::Player>().map(|p| p.colored_name()));
        }
        this.controller_ref().and_then(|c| (*c).controller_any().downcast_ref::<crate::ai::types::logic_ai::LogicAI>().and_then(|ai| ai.controller.borrow().as_ref().and_then(|b| b.last_accessed())))
    }

    /// `getPlayer()`
    pub fn get_player<E: Unitc + ?Sized>(this: &E) -> Option<Rc<dyn UnitController>> {
        if this.is_player() { this.controller_ref() } else { None }
    }

    /// `toString()`
    pub fn java_to_string<E: Unitc + ?Sized>(this: &E) -> String {
        format!(
            "Unit#{}:{} ({}, {})",
            this.id(),
            (this.type_() as &dyn crate::ctype::content::ContentT),
            arc_core::rt::java::float_to_string(this.x()),
            arc_core::rt::java::float_to_string(this.y())
        )
    }

    /// `draw()`
    pub fn draw<E: Unitc + ?Sized>(this: &E) {
        this.type_().draw(this.as_unitc().expect("ClassCastException: not a Unit"));
    }

    /// `update()`
    pub fn update<E: Unitc + ?Sized>(this: &E) {
        let Some(me) = this.rc_unitc() else { return };
        let ty = this.type_();
        let delta = Time::get().delta;
        let state = Vars::state();
        let tilesize = Vars::tilesize as f32;

        crate::type_::unit_type::UnitType::update_unit(ty, &me);

        // Sometimes becomes NaN at extreme delta
        if this.x().is_nan() || this.y().is_nan() {
            this.remove();
            return;
        }

        // update bounds
        if ty.bounded.get() {
            let world = Vars::world();
            let mut bot = 0.0;
            let mut left = 0.0;
            let mut top = world.unit_height() as f32;
            let mut right = world.unit_width() as f32;

            // TODO hidden map rules only apply to player teams? should they?
            if state.rules.limit_map_area && !this.team().is_ai() {
                bot = state.rules.limit_y as f32 * tilesize;
                left = state.rules.limit_x as f32 * tilesize;
                top = state.rules.limit_height as f32 * tilesize + bot;
                right = state.rules.limit_width as f32 * tilesize + left;
            }

            if !Vars::net().client() || this.is_local() {
                let mut dx = 0.0;
                let mut dy = 0.0;

                // repel unit out of bounds
                if this.x() < left {
                    dx += -(this.x() - left) / Self::warpDst;
                }
                if this.y() < bot {
                    dy += -(this.y() - bot) / Self::warpDst;
                }
                if this.x() > right - tilesize {
                    dx -= (this.x() - (right - tilesize)) / Self::warpDst;
                }
                if this.y() > top - tilesize {
                    dy -= (this.y() - (top - tilesize)) / Self::warpDst;
                }

                // cap velocity to prevent infinity when using timecontrol or similar mods
                let max_magnitude = 10.0 / java_fmax(delta, 1.0);

                this.vel_add_net_xy(Mathf::clamp(dx * delta, -max_magnitude, max_magnitude), Mathf::clamp(dy * delta, -max_magnitude, max_magnitude));
                let margin = tilesize * 1.0;
                this.set_x(Mathf::clamp(this.x(), left - margin, right - tilesize + margin));
                this.set_y(Mathf::clamp(this.y(), bot - margin, top - tilesize + margin));
            }

            // clamp position if not flying
            if this.is_grounded() {
                this.set_x(Mathf::clamp(this.x(), left, right - tilesize));
                this.set_y(Mathf::clamp(this.y(), bot, top - tilesize));
            }

            // kill when out of bounds
            let fwb = Vars::finalWorldBounds;
            if this.x() < -fwb + left || this.y() < -fwb + bot || this.x() >= right + fwb || this.y() >= top + fwb {
                this.kill();
            }
        }

        if this.health().is_nan() {
            this.set_health(0.0);
            this.kill();
        }

        // update drown/flying state
        let floor = this.floor_on();
        let tile = this.tile_on();

        if this.is_flying() != this.was_flying() {
            if this.was_flying() {
                if let Some(tile) = &tile {
                    Fx::unit_land().at_rot_color(this.x(), this.y(), if floor.is_liquid.get() { 1.0 } else { 0.5 }, tile.get_floor_color());
                }
            }

            this.set_was_flying(this.is_flying());
        }

        if !ty.hovering.get() && this.is_grounded() && ty.emit_walk_effect.get() {
            this.set_splash_timer(this.splash_timer() + Mathf::dst(this.delta_x(), this.delta_y(), 0.0, 0.0));
            if this.splash_timer() >= (7.0 + this.hit_size_field() / 8.0) {
                floor.walk_effect.get().at_rot_color(
                    this.x(),
                    this.y(),
                    this.hit_size_field() / 8.0,
                    tile.as_ref().map_or_else(|| floor.map_color.get(), |t| t.get_floor_color()),
                );
                this.set_splash_timer(0.0);

                if ty.emit_walk_sound.get() {
                    floor.walk_sound.borrow().at_volume(this.x(), this.y(), Mathf::random_range(floor.walk_sound_pitch_min.get(), floor.walk_sound_pitch_max.get()), floor.walk_sound_volume.get());
                }
            }
        }

        this.update_drowning();

        if this.was_healed() && this.heal_time() <= -1.0 {
            this.set_heal_time(1.0);
        }
        this.set_heal_time(this.heal_time() - delta / 20.0);
        this.set_was_healed(false);

        // die on captured sectors immediately
        {
            let state = Vars::state();
            if this.team().is_only_ai() && state.is_campaign() && state.get_sector().is_some_and(|s| s.is_captured()) {
                this.kill();
            }
        }

        if !Vars::headless() {
            let control = Vars::control();
            let pos = this.as_posc().expect("Posc");
            control.sound.loop_pos(&ty.loop_sound.borrow(), pos, ty.loop_sound_volume.get());
            if !std::sync::Arc::ptr_eq(&ty.move_sound.borrow(), &crate::gen_::Sounds::none()) {
                let progress = Mathf::clamp(this.vel().len() / ty.speed.get(), 0.0, 1.0);
                let pitch = Mathf::lerp(ty.move_sound_pitch_min.get(), ty.move_sound_pitch_max.get(), progress);
                control.sound.loop_pos_pitch(&ty.move_sound.borrow(), pos, ty.move_sound_volume.get() * progress, pitch);
            }
        }

        // check if environment is unsupported
        if !ty.supports_env(state.rules.env) && !this.dead() {
            crate::gen_::call::Call::unit_env_death(Some(me.clone()));
            this.team().data().update_count(Some(ty), -1);
        }

        let abilities = this.abilities().clone();
        for a in abilities.iter() {
            a.update(&me);
        }

        if this.trail().is_some() {
            let scale = if ty.use_engine_elevation.get() { this.elevation() } else { 1.0 };
            let offset = ty.engine_offset.get() / 2.0 + ty.engine_offset.get() / 2.0 * scale;
            let rot = this.rotation();
            let (cx, cy) = (this.x() + Angles::trnsx(rot + 180.0, offset), this.y() + Angles::trnsy(rot + 180.0, offset));
            if let Some(trail) = this.trail().as_mut() {
                trail.length = ty.trail_length.get();
                trail.update(cx, cy);
            }
        }

        this.set_drag(ty.drag.get() * (if this.is_grounded() { floor.drag_multiplier.get() } else { 1.0 }) * this.drag_multiplier() * state.rules.drag_multiplier);

        // apply knockback based on spawns
        if !std::ptr::eq(this.team(), state.rules.wave_team) && state.has_spawns() && (!Vars::net().client() || this.is_local()) && this.hittable() {
            let relative_size = state.rules.drop_zone_radius + this.hit_size_field() / 2.0 + 1.0;
            for spawn in Vars::spawner().get_spawns().iter() {
                if this.within_xy(spawn.worldx(), spawn.worldy(), relative_size) {
                    let mut v1 = Vec2::new(this.x(), this.y());
                    v1.sub_xy(spawn.worldx(), spawn.worldy()).set_length(0.1 + 1.0 - Mathf::dst(this.x(), this.y(), spawn.worldx(), spawn.worldy()) / relative_size).scl(0.45 * delta);
                    this.vel_add_net(v1);
                }
            }
        }

        // simulate falling down
        if this.dead() || this.health() <= 0.0 {
            // less drag when dead
            this.set_drag(0.01);

            // standard fall smoke
            if Mathf::chance_delta(0.1) {
                let mut v1 = Vec2::default();
                v1.rnd(Mathf::range(this.hit_size_field()));
                ty.fall_effect.get().at(this.x() + v1.x, this.y() + v1.y);
            }

            // thruster fall trail
            if Mathf::chance_delta(0.2) {
                let offset = ty.engine_offset.get() / 2.0 + ty.engine_offset.get() / 2.0 * this.elevation();
                let range = Mathf::range(ty.engine_size.get());
                ty.fall_engine_effect.get().at_rot(
                    this.x() + Angles::trnsx(this.rotation() + 180.0, offset) + Mathf::range(range),
                    this.y() + Angles::trnsy(this.rotation() + 180.0, offset) + Mathf::range(range),
                    Mathf::random(),
                );
            }

            // move down
            this.set_elevation(this.elevation() - ty.fall_speed.get() * delta);

            if this.is_grounded() || this.health() <= -this.max_health() * ty.wreck_health_multiplier.get() {
                crate::gen_::call::Call::unit_destroy(this.id());
            }
        }

        if let Some(tile) = &tile {
            if let Some(build) = tile.build() {
                build.unit_on_any(&me);
            }
        }

        if let Some(tile) = &tile {
            if this.is_grounded() && !ty.hovering.get() {
                // unit block update
                if let Some(build) = tile.build() {
                    build.unit_on(&me);
                }

                // apply damage
                if floor.damage_taken.get() > 0.0 {
                    this.damage_continuous(floor.damage_taken.get());
                }
            }
        }

        // kill entities on tiles that are solid to them
        if tile.is_some() && !this.can_pass_on() {
            // boost if possible
            if ty.can_boost.get() {
                this.set_elevation(1.0);
            } else if !Vars::net().client() && !(!Vars::headless() && this.is_remote()) {
                this.kill();
            }
        }

        // AI only updates on the server
        if !Vars::net().client() && !this.dead() && this.should_update_controller() {
            this.controller().update_unit();
        }

        // clear controller when it becomes invalid
        if !this.controller().is_valid_controller() {
            this.reset_controller();
        }

        // remove units spawned by the core
        if this.spawned_by_core() && !this.is_player() && !this.dead() {
            crate::gen_::call::Call::unit_despawn(Some(me.clone()));
        }
    }

    /// Actually destroys the unit, removing it and creating explosions.
    /// `destroy()`
    pub fn destroy<E: Unitc + ?Sized>(this: &E) {
        if !this.is_added() || !this.killable() {
            return;
        }
        let Some(me) = this.rc_unitc() else { return };
        let ty = this.type_();
        let state = Vars::state();

        let stack = this.stack();
        let (item, amount) = (stack.item, stack.amount);
        drop(stack);
        let explosiveness = 2.0 + item.explosiveness.get() * amount as f32 * 1.53;
        let flammability = item.flammability.get() * amount as f32 / 1.9;
        let power = item.charge.get() * Mathf::pow(amount as f32, 1.11) * 160.0;

        if !this.spawned_by_core() {
            Damage::dynamic_explosion_base_shake(
                this.x(),
                this.y(),
                flammability,
                explosiveness,
                power,
                (this.bounds() + ty.leg_length.get() / 1.7) / 2.0,
                state.rules.damage_explosions && state.rules.unit_crash_damage(this.team()) > 0.0,
                item.flammability.get() > 1.0,
                Some(this.team()),
                ty.death_explosion_effect.get(),
                0.0,
            );
        } else {
            ty.death_explosion_effect.get().at_rot(this.x(), this.y(), this.bounds() / 2.0 / 8.0);
        }

        let shake = if ty.death_shake.get() < 0.0 { 3.0 + this.hit_size_field() / 3.0 } else { ty.death_shake.get() };

        if ty.create_scorch.get() {
            Effect::scorch(this.x(), this.y(), (this.hit_size_field() / 5.0) as i32);
        }
        Effect::shake(shake, shake, &*me);
        ty.death_sound.borrow().at_pos_volume(&*me, 1.0, ty.death_sound_volume.get());

        Events::fire(&UnitDestroyEvent { unit: me.clone() });

        if explosiveness > 7.0 && (this.is_local() || this.was_player()) {
            Events::fire_enum(Trigger::suicideBomb);
        }

        let mounts = this.mounts().clone();
        for mount in mounts.iter() {
            let weapon = mount.borrow().weapon;
            let (total_shots,) = (mount.borrow().total_shots,);
            if weapon.shoot_on_death.get() && !(weapon.bullet.get().is_some_and(|b| b.kill_shooter.get()) && total_shots > 0) {
                if let Some(effect) = weapon.shoot_on_death_effect.get() {
                    if !this.has_target() {
                        mount.borrow_mut().allow_shoot_effects = false;
                        effect.at_rot(this.x(), this.y(), this.rotation());
                    }
                }

                {
                    let mut m = mount.borrow_mut();
                    m.reload = 0.0;
                    m.shoot = true;
                }
                weapon.update(&me, mount);
            }
        }

        // if this unit crash landed (was flying), damage stuff in a radius
        if ty.flying.get() && !this.spawned_by_core() && ty.create_wreck.get() && state.rules.unit_crash_damage(this.team()) > 0.0 {
            let shields = Vars::indexer().get_enemy(this.team(), crate::world::meta::block_flag::BlockFlag::shield);
            let crash_damage = Mathf::pow(this.hit_size_field(), 0.75) * ty.crash_damage_multiplier.get() * 2.5 * state.rules.unit_crash_damage(this.team());
            let (ux, uy) = (this.x(), this.y());
            if shields.size() == 0 || !shields.iter().any(|b| b.as_explosion_shield().is_some_and(|s| s.absorb_explosion(ux, uy, crash_damage))) {
                Damage::damage_full(Some(this.team()), this.x(), this.y(), Mathf::pow(this.hit_size_field(), 0.94) * 1.25, crash_damage, true, false, true);
            }
        }

        if !Vars::headless() && ty.create_scorch.get() {
            let regions = ty.wreck_regions.borrow().clone();
            for region in regions.iter() {
                if region.found() {
                    let range = ty.hit_size.get() / 4.0;
                    let mut v = arc_core::math::geom::vec2::Vec2::new(0.0, 0.0);
                    v.rnd(range);
                    crate::entities::effect_class::Effect::decal(region, this.x() + v.x, this.y() + v.y, this.rotation() - 90.0);
                }
            }
        }

        let abilities = this.abilities().clone();
        for a in abilities.iter() {
            a.death(&me);
        }

        ty.killed(&*me);

        this.remove();
    }

    /// `killed()`
    pub fn killed<E: Unitc + ?Sized>(this: &E) {
        let Some(me) = this.rc_unitc() else { return };
        let ty = this.type_();
        this.set_was_player(this.is_local());
        this.set_health(java_fmin(this.health(), 0.0));
        this.set_dead(true);

        // don't waste time when the unit is already on the ground, just destroy it
        if !ty.flying.get() || !ty.create_wreck.get() {
            this.destroy();
        } else {
            ty.wreck_sound.borrow().at_pos_volume(&*me, 1.0, ty.wreck_sound_volume.get());
        }
    }

    /// `kill()`
    #[replace]
    pub fn kill<E: Unitc + ?Sized>(this: &E) {
        if this.dead() || Vars::net().client() || !this.killable() {
            return;
        }

        // deaths are synced; this calls killed()
        crate::gen_::call::Call::unit_death(this.id());
    }

    /// `sense(LAccess sensor)`
    pub fn sense<E: Unitc + ?Sized>(this: &E, sensor: crate::logic::l_access::LAccess) -> f64 {
        use crate::logic::global_vars::GlobalVars;
        use crate::logic::l_access::LAccess as L;
        use crate::core::world::World;
        let b = |v: bool| if v { 1.0 } else { 0.0 };
        let tilesize = Vars::tilesize as f32;
        let ctrl = this.controller();
        let as_player: Option<&dyn crate::gen_::Playerc> = (*ctrl).controller_any().downcast_ref::<crate::gen_::Player>().map(|p| p as &dyn crate::gen_::Playerc);
        match sensor {
            L::totalItems => this.stack().amount as f64,
            L::itemCapacity => this.type_().item_capacity.get() as f64,
            L::rotation => this.rotation() as f64,
            L::health => this.health() as f64,
            L::shield => this.shield() as f64,
            L::maxHealth => this.max_health() as f64,
            L::flying => b(this.is_flying()),
            L::x => World::conv(this.x()) as f64,
            L::y => World::conv(this.y()) as f64,
            L::velocityX => (this.vel().x * 60.0 / tilesize) as f64,
            L::velocityY => (this.vel().y * 60.0 / tilesize) as f64,
            L::dead => b(this.dead() || !this.is_added()),
            L::team => this.team().id as f64,
            L::shooting => b(this.is_shooting()),
            L::boosting => b(this.type_().can_boost.get() && this.is_flying()),
            L::range => (this.range() / tilesize) as f64,
            L::shootX => World::conv(this.aim_x()) as f64,
            L::shootY => World::conv(this.aim_y()) as f64,
            // a player without connection (the local one) uses the camera
            L::cameraX => as_player.map_or(0.0, |p| World::conv(p.con().as_ref().map_or_else(|| if arc_core::core::Core::has_camera() { arc_core::core::Core::camera().position.x } else { 0.0 }, |c| c.data().view_x)) as f64),
            L::cameraY => as_player.map_or(0.0, |p| World::conv(p.con().as_ref().map_or_else(|| if arc_core::core::Core::has_camera() { arc_core::core::Core::camera().position.y } else { 0.0 }, |c| c.data().view_y)) as f64),
            L::cameraWidth => as_player.map_or(0.0, |p| World::conv(p.con().as_ref().map_or_else(|| if arc_core::core::Core::has_camera() { arc_core::core::Core::camera().width } else { 0.0 }, |c| c.data().view_width)) as f64),
            L::cameraHeight => as_player.map_or(0.0, |p| World::conv(p.con().as_ref().map_or_else(|| if arc_core::core::Core::has_camera() { arc_core::core::Core::camera().height } else { 0.0 }, |c| c.data().view_height)) as f64),
            L::mining => b(this.mining()),
            L::mineX => if this.mining() { this.mine_tile().unwrap().x.get() as f64 } else { -1.0 },
            L::mineY => if this.mining() { this.mine_tile().unwrap().y.get() as f64 } else { -1.0 },
            L::buildX => if this.is_building() { this.build_plan().unwrap().x.get() as f64 } else { -1.0 },
            L::buildY => if this.is_building() { this.build_plan().unwrap().y.get() as f64 } else { -1.0 },
            L::armor => (if this.armor_override() >= 0.0 { this.armor_override() } else { this.armor() }) as f64,
            L::flag => this.flag(),
            L::speed => (this.type_().speed.get() * 60.0 / tilesize * this.speed_multiplier()) as f64,
            L::controlled => {
                if !this.is_valid() {
                    0.0
                } else if (*ctrl).controller_any().is::<crate::ai::types::logic_ai::LogicAI>() {
                    GlobalVars::ctrlProcessor as f64
                } else if as_player.is_some() {
                    GlobalVars::ctrlPlayer as f64
                } else if (*ctrl).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>().is_some_and(|c| c.has_command()) {
                    GlobalVars::ctrlCommand as f64
                } else {
                    0.0
                }
            }
            L::payloadCount => this.as_payloadc().map_or(0.0, |p| p.payloads().len() as f64),
            L::totalPayload => this.as_payloadc().map_or(0.0, |p| (p.payload_used() / (tilesize * tilesize)) as f64),
            L::payloadCapacity => (this.type_().payload_capacity.get() / Vars::tilePayload) as f64,
            L::size => (this.hit_size() / tilesize) as f64,
            L::color => {
                let c = this.team().color.get();
                arc_core::graphics::color::Color::to_double_bits_f(c.r, c.g, c.b, 1.0)
            }
            L::selectedRotation => as_player.map_or(0.0, |p| p.selected_rotation() as f64),
            L::pingX => as_player.filter(|p| p.is_pinging()).map_or(f64::NAN, |p| World::conv(p.ping_x()) as f64),
            L::pingY => as_player.filter(|p| p.is_pinging()).map_or(f64::NAN, |p| World::conv(p.ping_y()) as f64),
            _ => f64::NAN,
        }
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object<E: Unitc + ?Sized>(this: &E, sensor: crate::logic::l_access::LAccess) -> crate::logic::senseable::Sensed {
        use crate::logic::l_access::LAccess as L;
        use crate::logic::l_var::LObj;
        use crate::logic::senseable::Sensed;
        use crate::ctype::content::ContentT;
        let ctrl = this.controller();
        let as_player: Option<&dyn crate::gen_::Playerc> = (*ctrl).controller_any().downcast_ref::<crate::gen_::Player>().map(|p| p as &dyn crate::gen_::Playerc);
        Sensed::Value(match sensor {
            L::r#type => Some(LObj::Content(this.type_() as &'static dyn ContentT)),
            L::name => as_player.map(|p| LObj::Str(Rc::from(p.name().as_str()))),
            L::firstItem => if this.stack().amount == 0 { None } else { Some(LObj::Content(this.item() as &'static dyn ContentT)) },
            L::controller => {
                if !this.is_valid() {
                    None
                } else if let Some(la) = (*ctrl).controller_any().downcast_ref::<crate::ai::types::logic_ai::LogicAI>() {
                    la.controller.borrow().clone().map(LObj::Building)
                } else {
                    this.rc_entityc().map(LObj::Entity)
                }
            }
            L::payloadType => this.as_payloadc().and_then(|pay| {
                let payloads = pay.payloads();
                let last = payloads.last()?;
                if let Some(u) = last.as_any().downcast_ref::<crate::world::blocks::payloads::unit_payload::UnitPayload>() {
                    Some(LObj::Content(u.unit.type_() as &'static dyn ContentT))
                } else {
                    last.as_any().downcast_ref::<crate::world::blocks::payloads::build_payload::BuildPayload>().map(|b| LObj::Content(b.block() as &'static dyn ContentT))
                }
            }),
            L::building => if this.is_building() && !this.build_plan().unwrap().breaking.get() { this.build_plan().unwrap().tile().and_then(|t| t.build()).map(LObj::Building) } else { None },
            L::breaking => if this.is_building() && this.build_plan().unwrap().breaking.get() { this.build_plan().unwrap().tile().and_then(|t| t.build()).map(LObj::Building) } else { None },
            L::selectedBlock => as_player.and_then(|p| p.selected_block()).map(|b| LObj::Content(b as &'static dyn ContentT)),
            L::pingText => as_player.filter(|p| p.is_pinging()).and_then(|p| p.ping_text()).map(|t| LObj::Str(Rc::from(t.as_str()))),
            _ => return Sensed::NoSensed,
        })
    }

    /// `sense(Content content)`
    pub fn sense_content<E: Unitc + ?Sized>(this: &E, content: &'static dyn crate::ctype::content::ContentT) -> f64 {
        use crate::world::blocks::payloads::build_payload::BuildPayload;
        use crate::world::blocks::payloads::unit_payload::UnitPayload;
        if content.find_class::<crate::type_::item::Item>().is_some_and(|i| std::ptr::eq(i, this.stack().item)) {
            return this.stack().amount as f64;
        }
        if let Some(u) = content.find_class::<crate::type_::unit_type::UnitType>().map(|u| u.this()) {
            return this.as_payloadc().map_or(0.0, |pay| {
                pay.payloads().iter().filter(|p| p.as_any().downcast_ref::<UnitPayload>().is_some_and(|up| std::ptr::addr_eq(up.unit.type_() as *const dyn crate::type_::unit_type::UnitTypeT, u as *const dyn crate::type_::unit_type::UnitTypeT))).count() as f64
            });
        }
        if let Some(bl) = content.find_class::<crate::world::block::Block>().map(|b| b.this()) {
            return this.as_payloadc().map_or(0.0, |pay| {
                pay.payloads().iter().filter(|p| p.as_any().downcast_ref::<BuildPayload>().is_some_and(|bp| std::ptr::addr_eq(bp.build.block() as *const dyn crate::world::block::BlockT, bl as *const dyn crate::world::block::BlockT))).count() as f64
            });
        }
        if let Some(effect) = content.find_class::<crate::type_::status_effect::StatusEffect>() {
            return if this.has_effect(effect) { (this.get_duration(effect) / 60.0) as f64 } else { 0.0 };
        }
        f64::NAN
    }

    /// `setProp(LAccess prop, double value)`
    pub fn set_prop<E: Unitc + ?Sized>(this: &E, prop: crate::logic::l_access::LAccess, value: f64) {
        use crate::core::world::World;
        use crate::logic::l_access::LAccess as L;
        let tilesize = Vars::tilesize as f64;
        match prop {
            L::health => {
                this.set_health(Mathf::clamp_double(value, 0.0, this.max_health() as f64) as f32);
                if this.health() <= 0.0 && !this.dead() {
                    this.kill();
                }
            }
            L::shield => this.set_shield((value as f32).max(0.0)),
            L::x => {
                this.set_x(World::unconv(value as f32));
                if !this.is_local() {
                    this.snap_interpolation();
                }
            }
            L::y => {
                this.set_y(World::unconv(value as f32));
                if !this.is_local() {
                    this.snap_interpolation();
                }
            }
            L::velocityX => this.vel().x = (value * tilesize / 60.0) as f32,
            L::velocityY => this.vel().y = (value * tilesize / 60.0) as f32,
            L::rotation => this.set_rotation(value as f32),
            L::team => {
                if !Vars::net().client() {
                    {
                    let team = crate::game::team::Team::get(value as i32);
                        let ctrl = this.controller();
                        if let Some(p) = (*ctrl).controller_any().downcast_ref::<crate::gen_::Player>() {
                            p.set_player_team(team);
                        }
                        drop(ctrl);
                        Self::assign_team(this, team);
                    }
                }
            }
            L::flag => this.set_flag(value),
            L::speed => this.status_speed(Mathf::clamp(value as f32, 0.0, 1000.0)),
            L::armor => this.status_armor((value as f32).max(0.0)),
            _ => {}
        }
    }

    /// `this.team = team`: only the field (the setter of a block unit also changes the team of its block).
    fn assign_team<E: Unitc + ?Sized>(this: &E, team: &'static crate::game::team::Team) {
        match this.as_any().downcast_ref::<BlockUnitUnit>() {
            Some(unit) => unit.team.set(team),
            None => this.set_team(team),
        }
    }

    /// `setProp(LAccess prop, Object value)`
    pub fn set_prop_obj<E: Unitc + ?Sized>(this: &E, prop: crate::logic::l_access::LAccess, value: Option<crate::logic::l_var::LObj>) {
        use crate::logic::l_access::LAccess as L;
        use crate::logic::l_var::LObj;
        match prop {
            L::team => {
                if let Some(LObj::Team(t)) = &value {
                    if !Vars::net().client() {
                        let ctrl = this.controller();
                        if let Some(p) = (*ctrl).controller_any().downcast_ref::<crate::gen_::Player>() {
                            p.set_player_team(t);
                        }
                        drop(ctrl);
                        Self::assign_team(this, t);
                    }
                }
            }
            L::payloadType => {
                // only serverside
                if let Some(pay) = this.as_payloadc() {
                    if !Vars::net().client() {
                        match &value {
                            Some(LObj::Content(c)) if c.find_class::<crate::world::block::Block>().map(|b| b.this()).is_some() => {
                                let b = c.find_class::<crate::world::block::Block>().map(|b| b.this()).unwrap();
                                if b.synthetic() {
                                    let build = b.new_building().create(b, this.team());
                                    if pay.can_pickup_build(&build) {
                                        pay.add_payload(Rc::new(crate::world::blocks::payloads::build_payload::BuildPayload::new_build(build)));
                                    }
                                }
                            }
                            Some(LObj::Content(c)) if c.find_class::<crate::type_::unit_type::UnitType>().map(|u| u.this()).is_some() => {
                                let ut = c.find_class::<crate::type_::unit_type::UnitType>().map(|u| u.this()).unwrap();
                                let unit = ut.create(this.team());
                                if pay.can_pickup_unit(&unit) {
                                    pay.add_payload(Rc::new(crate::world::blocks::payloads::unit_payload::UnitPayload::new(unit)));
                                }
                            }
                            None if !pay.payloads().is_empty() => {
                                pay.payloads().pop();
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// `setProp(UnlockableContent content, double value)`
    pub fn set_prop_content<E: Unitc + ?Sized>(this: &E, content: &'static dyn crate::ctype::content::ContentT, value: f64) {
        if let Some(item) = content.find_class::<crate::type_::item::Item>() {
            let cap = this.type_().item_capacity.get();
            let mut stack = this.stack();
            stack.item = item;
            stack.amount = Mathf::clamp_int(value as i32, 0, cap);
        }
        if let Some(effect) = content.find_class::<crate::type_::status_effect::StatusEffect>() {
            this.set_duration(effect, value as f32 * 60.0);
        }
    }

}
