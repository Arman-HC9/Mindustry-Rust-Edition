// port of: Mindustry-160.8/core/src/mindustry/entities/units/AIController.java


//! Port notes: AI controllers are shared `Rc<dyn AIControllerT>` (upcast to `Rc<dyn UnitController>`), with
//! embedded base fields and a static [`AIControllerVt`] virtual table for Java subclass overrides.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::math::angles::Angles;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use crate::vars::Vars;
use arc_core::math::mathf::Mathf;
use arc_core::util::interval::Interval;
use arc_core::util::time::Time;

use crate::ai::unit_stance::UnitStance;
use crate::entities::predict::Predict;
use crate::entities::units::unit_controller::UnitController;
use crate::entities::units_class::Units;
use crate::gen_::{Bulletc, Teamc, Unitc};
use crate::world::meta::block_flag::BlockFlag;
use crate::world::tile::Tile;

/// Virtual method table for [`AIController`] and its subclasses.
pub struct AIControllerVt {
    pub reset_timers: fn(&dyn AIControllerT),
    pub update_unit: fn(&dyn AIControllerT),
    pub has_stance: fn(&dyn AIControllerT, Option<&'static UnitStance>) -> bool,
    pub stance_changed: fn(&dyn AIControllerT),
    pub keep_state: fn(&dyn AIControllerT) -> bool,
    pub after_read: fn(&dyn AIControllerT, &dyn Unitc),
    pub is_logic_controllable: fn(&dyn AIControllerT) -> bool,
    pub fallback: fn(&dyn AIControllerT) -> Option<Rc<dyn AIControllerT>>,
    pub use_fallback: fn(&dyn AIControllerT) -> bool,
    pub update_visuals: fn(&dyn AIControllerT),
    pub update_movement: fn(&dyn AIControllerT),
    pub update_targeting: fn(&dyn AIControllerT),
    pub update_weapons: fn(&dyn AIControllerT),
    pub invalid: fn(&dyn AIControllerT, Option<&dyn Teamc>) -> bool,
    pub alter_pathfind: fn(&dyn AIControllerT, Vec2) -> Vec2,
    pub check_target: fn(&dyn AIControllerT, Option<&dyn Teamc>, f32, f32, f32) -> bool,
    pub should_fire: fn(&dyn AIControllerT) -> bool,
    pub should_shoot: fn(&dyn AIControllerT) -> bool,
    pub target: fn(&dyn AIControllerT, f32, f32, f32, bool, bool) -> Option<Rc<dyn Teamc>>,
    pub retarget: fn(&dyn AIControllerT) -> bool,
    pub find_main_target: fn(&dyn AIControllerT, f32, f32, f32, bool, bool) -> Option<Rc<dyn Teamc>>,
    pub find_target: fn(&dyn AIControllerT, f32, f32, f32, bool, bool) -> Option<Rc<dyn Teamc>>,
    pub command_target: fn(&dyn AIControllerT, Option<Rc<dyn Teamc>>),
    pub command_position: fn(&dyn AIControllerT, Option<Vec2>),
    pub init: fn(&dyn AIControllerT),
    pub pref_speed: fn(&dyn AIControllerT) -> f32,
    pub hit: fn(&dyn AIControllerT, &dyn Bulletc),
    pub removed: fn(&dyn AIControllerT, &dyn Unitc),
    pub is_valid_controller: fn(&dyn AIControllerT) -> bool,
}

/// An [`AIController`] of any subclass.
pub trait AIControllerT: UnitController + Any {
    fn ai(&self) -> &AIController;
    fn vt(&self) -> &'static AIControllerVt;
    fn as_ai_any(&self) -> &dyn Any;
    fn super_ai(&self) -> Option<&dyn AIControllerT>;
}

/// Implements [`AIControllerT`] for a subclass embedding its parent in `$field` (`self` for `AIController`).
#[macro_export]
macro_rules! impl_ai_controller {
    ($ty:ty, $field:ident, $vt:expr) => {
        impl $crate::entities::units::ai_controller::AIControllerT for $ty {
            fn ai(&self) -> &$crate::entities::units::ai_controller::AIController {
                $crate::entities::units::ai_controller::AIControllerT::ai(&self.$field)
            }

            fn vt(&self) -> &'static $crate::entities::units::ai_controller::AIControllerVt {
                &$vt
            }

            fn as_ai_any(&self) -> &dyn std::any::Any {
                self
            }

            fn super_ai(&self) -> Option<&dyn $crate::entities::units::ai_controller::AIControllerT> {
                Some(&self.$field)
            }
        }
    };
}

impl<T: AIControllerT + 'static> UnitController for T {
    fn as_ai(&self) -> Option<&dyn AIControllerT> {
        Some(self)
    }

    fn set_unit(&self, unit: Option<Rc<dyn Unitc>>) {
        AIController::set_unit_virt(self, unit);
    }

    fn unit(&self) -> Option<Rc<dyn Unitc>> {
        self.ai().unit_opt()
    }

    fn hit(&self, bullet: &dyn Bulletc) {
        (self.vt().hit)(self, bullet);
    }

    fn is_valid_controller(&self) -> bool {
        (self.vt().is_valid_controller)(self)
    }

    fn is_logic_controllable(&self) -> bool {
        (self.vt().is_logic_controllable)(self)
    }

    fn update_unit(&self) {
        (self.vt().update_unit)(self);
    }

    fn removed(&self, unit: &dyn Unitc) {
        (self.vt().removed)(self, unit);
    }

    fn after_read(&self, unit: &dyn Unitc) {
        (self.vt().after_read)(self, unit);
    }
}

/// `AIController`
pub struct AIController {
    pub unit: RefCell<Option<Weak<dyn Unitc>>>,
    pub timer: RefCell<Interval>,
    pub fallback: RefCell<Option<Rc<dyn AIControllerT>>>,
    pub no_target_time: Cell<f32>,
    /// main target that is being faced
    pub target: RefCell<Option<Rc<dyn Teamc>>>,
    pub bomber_target: RefCell<Option<Rc<dyn Teamc>>>,
    pub turning_away: Cell<bool>,
}

impl AIControllerT for AIController {
    fn ai(&self) -> &AIController {
        self
    }

    fn vt(&self) -> &'static AIControllerVt {
        &Self::VT
    }

    fn as_ai_any(&self) -> &dyn Any {
        self
    }

    fn super_ai(&self) -> Option<&dyn AIControllerT> {
        None
    }
}

impl Default for AIController {
    fn default() -> Self {
        Self::new_part()
    }
}

impl AIController {
    pub const rotateBackTimer: f32 = 60.0 * 5.0;
    pub const timerTarget: i32 = 0;
    pub const timerTarget2: i32 = 1;
    pub const timerTarget3: i32 = 2;
    pub const timerTarget4: i32 = 3;

    pub const VT: AIControllerVt = AIControllerVt {
        reset_timers: Self::reset_timers,
        update_unit: Self::update_unit,
        has_stance: Self::has_stance,
        stance_changed: Self::stance_changed,
        keep_state: Self::keep_state,
        after_read: Self::after_read,
        is_logic_controllable: Self::is_logic_controllable,
        fallback: Self::fallback,
        use_fallback: Self::use_fallback,
        update_visuals: Self::update_visuals,
        update_movement: Self::update_movement,
        update_targeting: Self::update_targeting,
        update_weapons: Self::update_weapons,
        invalid: Self::invalid,
        alter_pathfind: Self::alter_pathfind,
        check_target: Self::check_target,
        should_fire: Self::should_fire,
        should_shoot: Self::should_shoot,
        target: Self::target,
        retarget: Self::retarget,
        find_main_target: Self::find_main_target,
        find_target: Self::find_target,
        command_target: Self::command_target,
        command_position: Self::command_position,
        init: Self::init,
        pref_speed: Self::pref_speed,
        hit: Self::hit,
        removed: Self::removed,
        is_valid_controller: Self::is_valid_controller,
    };

    /// Creates the base `AIController` fields and runs `resetTimers()`.
    pub fn new_part() -> Self {
        let ai = Self::new_part_no_timers();
        Self::reset_timers(&ai);
        ai
    }

    /// The fields only, for the classes that override `resetTimers()`.
    pub fn new_part_no_timers() -> Self {
        Self {
            unit: RefCell::new(None),
            timer: RefCell::new(Interval::with_capacity(4)),
            fallback: RefCell::new(None),
            no_target_time: Cell::new(0.0),
            target: RefCell::new(None),
            bomber_target: RefCell::new(None),
            turning_away: Cell::new(false),
        }
    }

    /// `new AIController()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// Returns the controlled unit, if any.
    pub fn unit_opt(&self) -> Option<Rc<dyn Unitc>> {
        self.unit.borrow().as_ref().and_then(|w| w.upgrade())
    }

    /// Returns the controlled unit, panicking if unset (Java NullPointerException).
    pub fn unit(&self) -> Rc<dyn Unitc> {
        self.unit_opt().unwrap_or_else(|| panic!("NullPointerException: AIController.unit is null"))
    }

    /// `unit(Unit unit)`
    pub fn set_unit_virt(this: &dyn AIControllerT, unit: Option<Rc<dyn Unitc>>) {
        let same = match (this.ai().unit_opt(), &unit) {
            (None, None) => true,
            (Some(a), Some(b)) => Rc::ptr_eq(&a, b),
            _ => false,
        };
        if same {
            return;
        }
        *this.ai().unit.borrow_mut() = unit.as_ref().map(Rc::downgrade);
        (this.vt().init)(this);
    }

    /// `resetTimers()`
    pub fn reset_timers(this: &dyn AIControllerT) {
        let mut timer = this.ai().timer.borrow_mut();
        timer.reset(Self::timerTarget, Mathf::random_f(40.0));
        timer.reset(Self::timerTarget2, Mathf::random_f(60.0));
    }

    /// `updateUnit()`
    pub fn update_unit(this: &dyn AIControllerT) {
        let ai = this.ai();
        // use fallback AI when possible
        if (this.vt().use_fallback)(this) {
            let mut fb = ai.fallback.borrow().clone();
            if fb.is_none() {
                fb = (this.vt().fallback)(this);
                *ai.fallback.borrow_mut() = fb.clone();
            }
            if let Some(fb) = fb {
                let unit = ai.unit_opt();
                let needs_unit = match (fb.unit(), &unit) {
                    (None, None) => false,
                    (Some(a), Some(b)) => !Rc::ptr_eq(&a, b),
                    _ => true,
                };
                if needs_unit {
                    fb.set_unit(unit);
                }
                fb.update_unit();
                return;
            }
        }

        (this.vt().update_visuals)(this);
        (this.vt().update_targeting)(this);
        (this.vt().update_movement)(this);
    }

    /// `hasStance(@Nullable UnitStance stance)`
    pub fn has_stance(this: &dyn AIControllerT, stance: Option<&'static UnitStance>) -> bool {
        let unit = this.ai().unit();
        if let Some(ctrl) = unit.controller_opt() {
            if let Some(cmd) = (*ctrl).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>() {
                return cmd.has_stance_self(stance);
            }
        }
        false
    }

    /// Called when the parent CommandAI changes its stance.
    /// `stanceChanged()`
    pub fn stance_changed(_this: &dyn AIControllerT) {}

    /// @return whether controller state should not be reset after reading.
    /// `keepState()`
    pub fn keep_state(_this: &dyn AIControllerT) -> bool {
        false
    }

    /// `afterRead(Unit unit)`
    pub fn after_read(_this: &dyn AIControllerT, _unit: &dyn Unitc) {}

    /// `isLogicControllable()`
    pub fn is_logic_controllable(_this: &dyn AIControllerT) -> bool {
        true
    }

    /// `stopShooting()`
    pub fn stop_shooting(this: &dyn AIControllerT) {
        let unit = this.ai().unit();
        for mount in unit.mounts().iter() {
            // ignore mount controllable stats too, they should not shoot either
            mount.borrow_mut().shoot = false;
        }
    }

    /// `fallback()`
    pub fn fallback(_this: &dyn AIControllerT) -> Option<Rc<dyn AIControllerT>> {
        None
    }

    /// `useFallback()`
    pub fn use_fallback(_this: &dyn AIControllerT) -> bool {
        false
    }

    /// `updateVisuals()`
    pub fn update_visuals(this: &dyn AIControllerT) {
        let unit = this.ai().unit();
        if unit.is_flying() {
            if unit.type_().wobble.get() {
                unit.wobble();
            }
            unit.look_at(unit.pref_rotation());
        }
    }

    /// `updateMovement()`
    pub fn update_movement(_this: &dyn AIControllerT) {}

    /// `updateTargeting()`
    pub fn update_targeting(this: &dyn AIControllerT) {
        if this.ai().unit().has_weapons() {
            (this.vt().update_weapons)(this);
        }
    }

    /// For ground units: Looks at the target, or the movement position. Does not apply to non-omni units.
    /// `faceTarget()`
    pub fn face_target(this: &dyn AIControllerT) {
        let ai = this.ai();
        let unit = ai.unit();
        let ty = unit.type_();
        if ty.omni_movement.get() || unit.as_mechc().is_some() {
            let target = ai.target.borrow().clone();
            if !Units::invalidate_target_unit(target.as_deref(), &*unit, unit.range()) && ty.face_target.get() && ty.has_weapons() {
                let target = target.unwrap();
                let first_bullet = ty.weapons.borrow()[0].bullet.get().expect("NullPointerException: weapon.bullet");
                let pos = Predict::intercept_bullet(unit.as_posc().unwrap(), target.as_posc().unwrap(), first_bullet);
                unit.look_at_pos(&pos);
            } else if unit.moving() {
                unit.look_at(unit.vel().angle());
            }
        }
    }

    /// `faceMovement()`
    pub fn face_movement(this: &dyn AIControllerT) {
        let unit = this.ai().unit();
        if (unit.type_().omni_movement.get() || unit.as_mechc().is_some()) && unit.moving() {
            unit.look_at(unit.vel().angle());
        }
    }

    /// `invalid(Teamc target)`
    pub fn invalid(this: &dyn AIControllerT, target: Option<&dyn Teamc>) -> bool {
        let unit = this.ai().unit();
        Units::invalidate_target_no_range(target.and_then(|t| t.as_posc()), unit.team(), unit.x(), unit.y())
    }

    /// `pathfind(int pathTarget)`
    pub fn pathfind(this: &dyn AIControllerT, path_target: i32) {
        Self::pathfind_stop(this, path_target, true);
    }

    /// `pathfind(int pathTarget, boolean stopAtTargetTile)`
    pub fn pathfind_stop(this: &dyn AIControllerT, path_target: i32, stop_at_target_tile: bool) {
        Self::pathfind_avoid(this, path_target, stop_at_target_tile, false);
    }

    /// `pathfind(int pathTarget, boolean stopAtTargetTile, boolean avoidance)`
    pub fn pathfind_avoid(this: &dyn AIControllerT, path_target: i32, stop_at_target_tile: bool, avoidance: bool) {
        let unit = this.ai().unit();
        let cost_type = unit.type_().flowfield_path_type.get();

        let Some(tile) = unit.tile_on() else { return };
        // `PhysicsProcess.layerGround` = 0
        let avoid_id = if avoidance && unit.collision_layer() == 0 { unit.id() } else { 0 };
        let target_tile = Vars::pathfinder().get_field(unit.team(), cost_type, path_target).get_next_tile_avoid(&tile, avoid_id);

        let Some(target_tile) = target_tile else { panic!("NullPointerException: pathfind target tile") };
        if (Rc::ptr_eq(&tile, &target_tile) && stop_at_target_tile) || !unit.can_pass(target_tile.x.get() as i32, target_tile.y.get() as i32) {
            return;
        }

        // TODO: this may be buggy, figure out if it's the cause of the issue
        let mut vec = Vec2::new(0.0, 0.0);
        vec.trns(unit.angle_to_xy(target_tile.worldx(), target_tile.worldy()), (this.vt().pref_speed)(this));
        unit.move_pref(vec);
    }

    /// `alterPathfind(Vec2 vec)`
    pub fn alter_pathfind(_this: &dyn AIControllerT, vec: Vec2) -> Vec2 {
        vec
    }

    /// `targetInvalidated()`
    pub fn target_invalidated(this: &dyn AIControllerT) {
        // immediately find a new target
        this.ai().timer.borrow_mut().reset(Self::timerTarget, -1.0);
    }

    /// `updateWeapons()`
    pub fn update_weapons(this: &dyn AIControllerT) {
        let ai = this.ai();
        let unit = ai.unit();
        let rotation = unit.rotation() - 90.0;
        let ret = (this.vt().retarget)(this);

        if ret {
            let main_target = (this.vt().find_main_target)(
                this,
                unit.x(),
                unit.y(),
                unit.range(),
                unit.type_().target_air.get(),
                unit.type_().target_ground.get(),
            );
            *ai.target.borrow_mut() = main_target;
        }

        ai.no_target_time.set(ai.no_target_time.get() + Time::get().delta);

        let cur_target = ai.target.borrow().clone();
        if (this.vt().invalid)(this, cur_target.as_deref()) {
            if let Some(t) = &cur_target {
                if let Some(h) = t.as_healthc() {
                    if !h.is_valid() {
                        Self::target_invalidated(this);
                    }
                }
            }
            *ai.target.borrow_mut() = None;
        } else {
            ai.no_target_time.set(0.0);
        }

        unit.set_is_shooting(false);

        let mounts = unit.mounts().clone();
        let single_target = unit.type_().single_target.get();
        let auto_drop_bombs = unit.type_().auto_drop_bombs.get();
        let main_target = ai.target.borrow().clone();

        for mount_ref in mounts {
            let (weapon, mut m_target, m_rot, base_rot) = {
                let m = mount_ref.borrow();
                (m.weapon, m.target.clone(), m.rotation, m.weapon.base_rotation.get())
            };
            let wrange = weapon.range();

            // let uncontrollable weapons do their own thing
            if !weapon.controllable.get() || weapon.no_attack.get() {
                continue;
            }

            if !weapon.ai_controllable.get() {
                mount_ref.borrow_mut().rotate = false;
                continue;
            }

            let mount_x = unit.x() + Angles::trnsx_xy(rotation, weapon.x.get(), weapon.y.get());
            let mount_y = unit.y() + Angles::trnsy_xy(rotation, weapon.x.get(), weapon.y.get());

            if single_target {
                m_target = main_target.clone();
            } else {
                if ret {
                    let bullet = weapon.bullet.get().expect("NullPointerException: weapon.bullet");
                    m_target = (this.vt().find_target)(this, mount_x, mount_y, wrange, bullet.collides_air.get(), bullet.collides_ground.get());
                }
                if (this.vt().check_target)(this, m_target.as_deref(), mount_x, mount_y, wrange) {
                    m_target = None;
                }
            }

            let mut shoot = false;
            let mut aim_x_val = None;
            let mut aim_y_val = None;

            if let Some(t) = &m_target {
                let target_hit_size = t
                    .as_hitboxc()
                    .map(|h| h.hit_size())
                    .or_else(|| t.as_buildingc().map(|b| b.hit_size()))
                    .unwrap_or(0.0);
                shoot = t.within_xy(mount_x, mount_y, wrange + target_hit_size / 2.0) && (this.vt().should_shoot)(this);

                if auto_drop_bombs && !shoot {
                    let invalid_bomber = {
                        let bt = ai.bomber_target.borrow();
                        match &*bt {
                            None => true,
                            Some(b) => {
                                let b_hit = b
                                    .as_hitboxc()
                                    .map(|h| h.hit_size())
                                    .or_else(|| b.as_buildingc().map(|b| b.hit_size()))
                                    .unwrap_or(0.0);
                                !b.is_added() || !b.within_pos(unit.as_posc().unwrap(), unit.hit_size() / 2.0 + b_hit / 2.0)
                            }
                        }
                    };
                    if invalid_bomber {
                        *ai.bomber_target.borrow_mut() = Units::closest_target(
                            unit.team(),
                            unit.x(),
                            unit.y(),
                            unit.hit_size(),
                            |u| !u.is_flying(),
                            |_| true,
                        );
                    }
                    shoot = ai.bomber_target.borrow().is_some();
                }

                let bullet = weapon.bullet.get().expect("NullPointerException: weapon.bullet");
                let to = Predict::intercept_bullet(unit.as_posc().unwrap(), t.as_posc().unwrap(), bullet);
                aim_x_val = Some(to.x);
                aim_y_val = Some(to.y);
            }

            let mut m_shoot = shoot;
            let m_rotate = shoot;
            if !(this.vt().should_fire)(this) {
                m_shoot = false;
            }

            unit.set_is_shooting(unit.is_shooting() || m_shoot);

            let rotate_back = m_target.is_none()
                && !shoot
                && !Angles::within(m_rot, base_rot, 0.01)
                && ai.no_target_time.get() >= Self::rotateBackTimer;

            {
                let mut m = mount_ref.borrow_mut();
                m.target = m_target;
                if let (Some(ax), Some(ay)) = (aim_x_val, aim_y_val) {
                    m.aim_x = ax;
                    m.aim_y = ay;
                }
                m.shoot = m_shoot;
                m.rotate = m_rotate;
                if rotate_back {
                    m.rotate = true;
                    let mut v = Vec2::new(0.0, 0.0);
                    v.trns(unit.rotation() + base_rot, 5.0);
                    m.aim_x = mount_x + v.x;
                    m.aim_y = mount_y + v.y;
                }
            }

            if shoot {
                if let (Some(ax), Some(ay)) = (aim_x_val, aim_y_val) {
                    unit.set_aim_x(ax);
                    unit.set_aim_y(ay);
                }
            }
        }
    }

    /// `checkTarget(Teamc target, float x, float y, float range)`
    pub fn check_target(this: &dyn AIControllerT, target: Option<&dyn Teamc>, x: f32, y: f32, range: f32) -> bool {
        let unit = this.ai().unit();
        Units::invalidate_target(target.and_then(|t| t.as_posc()), unit.team(), x, y, range)
    }

    /// @return whether the unit should actually fire bullets (as opposed to just targeting something)
    /// `shouldFire()`
    pub fn should_fire(_this: &dyn AIControllerT) -> bool {
        true
    }

    /// `shouldShoot()`
    pub fn should_shoot(_this: &dyn AIControllerT) -> bool {
        true
    }

    /// `targetFlag(float x, float y, BlockFlag flag, boolean enemy)`
    pub fn target_flag(this: &dyn AIControllerT, x: f32, y: f32, flag: BlockFlag, enemy: bool) -> Option<Rc<dyn Teamc>> {
        let unit = this.ai().unit();
        if std::ptr::eq(unit.team(), crate::game::team::Team::derelict()) {
            return None;
        }
        let idx = crate::vars::Vars::indexer();
        let list = if enemy { idx.get_enemy(unit.team(), flag) } else { idx.get_flagged(unit.team(), flag) };
        Self::find_closest(x, y, &list, |_| true).map(|b| b as Rc<dyn Teamc>)
    }

    /// `targetFlagActive(float x, float y, BlockFlag flag, boolean enemy)`
    pub fn target_flag_active(this: &dyn AIControllerT, x: f32, y: f32, flag: BlockFlag, enemy: bool) -> Option<Rc<dyn Teamc>> {
        let unit = this.ai().unit();
        if std::ptr::eq(unit.team(), crate::game::team::Team::derelict()) {
            return None;
        }
        let idx = crate::vars::Vars::indexer();
        let list = if enemy { idx.get_enemy(unit.team(), flag) } else { idx.get_flagged(unit.team(), flag) };
        Self::find_closest(x, y, &list, |t| {
            (t.items().as_ref().is_some_and(|i| i.any()) || t.status() != crate::world::meta::block_status::BlockStatus::noInput) && t.block().targetable.get()
        })
        .map(|b| b as Rc<dyn Teamc>)
    }

    /// `Geometry.findClosest(float x, float y, Iterable<T> list, Boolf<T> predicate)`
    fn find_closest(
        x: f32,
        y: f32,
        list: &arc_core::struct_::seq::Seq<Rc<dyn crate::gen_::Buildingc>>,
        mut predicate: impl FnMut(&Rc<dyn crate::gen_::Buildingc>) -> bool,
    ) -> Option<Rc<dyn crate::gen_::Buildingc>> {
        let mut closest: Option<Rc<dyn crate::gen_::Buildingc>> = None;
        let mut cdist = 0.0;
        for t in list.iter() {
            if !predicate(t) {
                continue;
            }
            let dst = t.dst2_xy(x, y);
            if closest.is_none() || dst < cdist {
                closest = Some(t.clone());
                cdist = dst;
            }
        }
        closest
    }

    /// `target(float x, float y, float range, boolean air, boolean ground)`
    pub fn target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        let unit = this.ai().unit();
        let target_under = unit.type_().target_under_blocks.get();
        Units::closest_target(
            unit.team(),
            x,
            y,
            range,
            |u| u.check_target(air, ground),
            |t| ground && (target_under || !t.block().under_bullets.get()),
        )
    }

    /// `retarget()`
    pub fn retarget(this: &dyn AIControllerT) -> bool {
        let ai = this.ai();
        let delay = if ai.target.borrow().is_none() { 40.0 } else { 90.0 };
        ai.timer.borrow_mut().get_id(Self::timerTarget, delay)
    }

    /// `findMainTarget(float x, float y, float range, boolean air, boolean ground)`
    pub fn find_main_target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        (this.vt().find_target)(this, x, y, range, air, ground)
    }

    /// `findTarget(float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        (this.vt().target)(this, x, y, range, air, ground)
    }

    /// `commandTarget(Teamc moveTo)`
    pub fn command_target(_this: &dyn AIControllerT, _move_to: Option<Rc<dyn Teamc>>) {}

    /// `commandPosition(Vec2 pos)`
    pub fn command_position(_this: &dyn AIControllerT, _pos: Option<Vec2>) {}

    /// Called after this controller is assigned a unit.
    /// `init()`
    pub fn init(_this: &dyn AIControllerT) {}

    /// `getClosestSpawner()`
    pub fn get_closest_spawner(this: &dyn AIControllerT) -> Option<Rc<Tile>> {
        let spawner = crate::vars::Vars::spawner_opt()?;
        let unit = this.ai().unit();
        let spawns = spawner.get_spawns();
        let mut closest: Option<Rc<Tile>> = None;
        let mut cdst = f32::INFINITY;
        for t in spawns.iter() {
            let dst = t.dst2_xy(unit.x(), unit.y());
            if closest.is_none() || dst < cdst {
                cdst = dst;
                closest = Some(t.clone());
            }
        }
        closest
    }

    /// `unloadPayloads()`
    pub fn unload_payloads(this: &dyn AIControllerT) {
        let ai = this.ai();
        let unit = ai.unit();
        let Some(pay) = unit.as_payloadc() else { return };
        let target = ai.target.borrow().clone();
        let last_is_unit = pay.payloads().last().is_some_and(|p| p.as_any().downcast_ref::<crate::world::blocks::payloads::unit_payload::UnitPayload>().is_some());
        if pay.has_payload() && last_is_unit && target.as_ref().is_some_and(|t| t.as_buildingc().is_some()) {
            let range = unit.type_().range.get();
            if target.as_ref().is_some_and(|t| t.within_pos(&*unit, (range + 1.0).max(75.0))) {
                pay.drop_last_payload();
            }
        }
    }

    /// `circleAttack(float circleLength)`
    pub fn circle_attack(this: &dyn AIControllerT, circle_length: f32) {
        let ai = this.ai();
        let Some(target) = ai.target.borrow().clone() else { return };
        let unit = ai.unit();

        let mut vec = Vec2::new(target.get_x() - unit.x(), target.get_y() - unit.y());
        let ang = unit.angle_to(target.as_posc().unwrap());
        let diff = Angles::angle_dist(ang, unit.rotation());

        if let Some(u) = target.as_unitc() {
            if u.collision_layer() == unit.collision_layer() {
                let avoid_dist = u.physic_size() + 30.0;
                if ai.turning_away.get() {
                    vec.set_length((this.vt().pref_speed)(this)).scl(-1.0);
                    unit.move_pref(vec);

                    if !unit.within_pos(u.as_posc().unwrap(), unit.type_().circle_target_radius.get() * 0.5 + u.physic_size()) {
                        ai.turning_away.set(false);
                    }
                    return;
                } else if unit.within_pos(u.as_posc().unwrap(), avoid_dist) {
                    ai.turning_away.set(true);
                }
            }
        }

        if diff > 70.0 && vec.len() < circle_length {
            let va = unit.vel().angle();
            vec.set_angle(va);
        } else if unit.type_().omni_movement.get() {
            let va = unit.vel().angle();
            let ta = vec.angle();
            vec.set_angle(Angles::move_toward(va, ta, 6.0));
        }

        vec.set_length((this.vt().pref_speed)(this));
        unit.move_pref(vec);
    }

    /// `circle(Position target, float circleLength)`
    pub fn circle(this: &dyn AIControllerT, target: Option<&dyn Position>, circle_length: f32) {
        Self::circle_speed(this, target, circle_length, (this.vt().pref_speed)(this));
    }

    /// `circle(Position target, float circleLength, float speed)`
    pub fn circle_speed(this: &dyn AIControllerT, target: Option<&dyn Position>, circle_length: f32, speed: f32) {
        let Some(target) = target else { return };
        let unit = this.ai().unit();

        let mut vec = Vec2::new(target.get_x() - unit.x(), target.get_y() - unit.y());
        let len = vec.len();
        if len < circle_length {
            vec.rotate((circle_length - len) / circle_length * 180.0);
        }
        vec.set_length(speed);
        unit.move_pref(vec);
    }

    /// `moveTo(Position target, float circleLength)`
    pub fn move_to(this: &dyn AIControllerT, target: Option<&dyn Position>, circle_length: f32) {
        Self::move_to_smooth(this, target, circle_length, 100.0);
    }

    /// `moveTo(Position target, float circleLength, float smooth)`
    pub fn move_to_smooth(this: &dyn AIControllerT, target: Option<&dyn Position>, circle_length: f32, smooth: f32) {
        let keep = this.ai().unit().is_flying();
        Self::move_to_offset(this, target, circle_length, smooth, keep, None);
    }

    /// `moveTo(Position target, float circleLength, float smooth, boolean keepDistance, @Nullable Vec2 offset)`
    pub fn move_to_offset(this: &dyn AIControllerT, target: Option<&dyn Position>, circle_length: f32, smooth: f32, keep_distance: bool, offset: Option<Vec2>) {
        Self::move_to_full(this, target, circle_length, smooth, keep_distance, offset, false);
    }

    /// `moveTo(Position target, float circleLength, float smooth, boolean keepDistance, @Nullable Vec2 offset, boolean arrive)`
    pub fn move_to_full(
        this: &dyn AIControllerT,
        target: Option<&dyn Position>,
        circle_length: f32,
        smooth: f32,
        keep_distance: bool,
        offset: Option<Vec2>,
        arrive: bool,
    ) {
        let Some(target) = target else { return };
        let unit = this.ai().unit();
        let speed = (this.vt().pref_speed)(this);

        let mut vec = Vec2::new(target.get_x() - unit.x(), target.get_y() - unit.y());
        let length = if circle_length <= 0.001 {
            1.0
        } else {
            Mathf::clamp((unit.dst_pos(target) - circle_length) / smooth, -1.0, 1.0)
        };

        vec.set_length(speed * length);

        if arrive && length > 0.0 {
            let accel = unit.type_().accel.get();
            let (vx, vy) = {
                let vel = unit.vel();
                (vel.x, vel.y)
            };
            let mut v3 = Vec2::new(-vx / accel * 2.0 + (target.get_x() - unit.x()), -vy / accel * 2.0 + (target.get_y() - unit.y()));
            if unit.type_().omni_movement.get() || unit.type_().rotate_move_first.get() {
                vec.add(&v3);
                vec.limit(speed * length);
            } else {
                // directly move the unit to prevent a backwards movement vector from messing things up
                v3.limit(speed * length);
                unit.move_at(v3);
            }
        }

        if length < -0.5 {
            if keep_distance {
                vec.rotate(180.0);
            } else {
                vec.set_zero();
            }
        } else if length < 0.0 {
            vec.set_zero();
        }

        if let Some(offset) = offset {
            vec.add(&offset);
            vec.set_length(speed * length);
        }

        // ignore invalid movement values
        if vec.is_nan() || vec.is_infinite() || vec.is_zero() {
            return;
        }

        if !unit.type_().omni_movement.get() && unit.type_().rotate_move_first.get() {
            let angle = vec.angle();
            unit.look_at(angle);
            if Angles::within(unit.rotation(), angle, 3.0) {
                unit.move_pref(vec);
            }
        } else {
            unit.move_pref(vec);
        }
    }

    /// `prefSpeed()`
    pub fn pref_speed(this: &dyn AIControllerT) -> f32 {
        this.ai().unit().speed()
    }

    /// `hit(Bullet bullet)`
    pub fn hit(_this: &dyn AIControllerT, _bullet: &dyn Bulletc) {}

    /// `removed(Unit unit)`
    pub fn removed(_this: &dyn AIControllerT, _unit: &dyn Unitc) {}

    /// `isValidController()`
    pub fn is_valid_controller(_this: &dyn AIControllerT) -> bool {
        true
    }
}

impl dyn AIControllerT {
    /// Returns the `T` part of this AI controller, walking the embedded superclass parts.
    pub fn find_class<T: Any>(&self) -> Option<&T> {
        let mut cur: &dyn AIControllerT = self;
        loop {
            if let Some(t) = cur.as_ai_any().downcast_ref::<T>() {
                return Some(t);
            }
            cur = cur.super_ai()?;
        }
    }

    pub fn update_unit_virt(&self) {
        (self.vt().update_unit)(self)
    }

    pub fn has_stance(&self, stance: Option<&'static UnitStance>) -> bool {
        (self.vt().has_stance)(self, stance)
    }

    pub fn stance_changed(&self) {
        (self.vt().stance_changed)(self)
    }

    pub fn keep_state(&self) -> bool {
        (self.vt().keep_state)(self)
    }

    pub fn command_target(&self, move_to: Option<Rc<dyn Teamc>>) {
        (self.vt().command_target)(self, move_to)
    }

    pub fn command_position(&self, pos: Option<Vec2>) {
        (self.vt().command_position)(self, pos)
    }

    pub fn update_visuals(&self) {
        (self.vt().update_visuals)(self)
    }

    pub fn update_targeting(&self) {
        (self.vt().update_targeting)(self)
    }

    pub fn update_movement(&self) {
        (self.vt().update_movement)(self)
    }
}
