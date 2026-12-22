// port of: Mindustry-160.8/core/src/mindustry/ai/types/CommandAI.java

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::{self, java_fmax};
use arc_core::struct_::bits::Bits;
use arc_core::struct_::int_seq::IntSeq;

use arc_core::util::time::Time;

use crate::ai::control_pathfinder::{costIdLegs, ControlPathfinder};
use crate::ai::unit_command::UnitCommand;
use crate::core::world::World;
use crate::ai::unit_stance::UnitStance;
use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units_class::Units;
use crate::gen_::{Buildingc, Groups, Teamc, Unitc};
use crate::vars::Vars;

/// Entry stored in `CommandAI.commandQueue`.
#[derive(Clone)]
pub enum CommandPos {
    Build(Rc<dyn Buildingc>),
    Unit(Rc<dyn Unitc>),
    Vec(Vec2),
}

impl CommandPos {
    pub fn get_x(&self) -> f32 {
        match self {
            CommandPos::Build(b) => b.get_x(),
            CommandPos::Unit(u) => u.get_x(),
            CommandPos::Vec(v) => v.x,
        }
    }

    pub fn get_y(&self) -> f32 {
        match self {
            CommandPos::Build(b) => b.get_y(),
            CommandPos::Unit(u) => u.get_y(),
            CommandPos::Vec(v) => v.y,
        }
    }

    pub fn is_valid(&self) -> bool {
        match self {
            CommandPos::Build(b) => b.is_valid(),
            CommandPos::Unit(u) => u.is_valid(),
            CommandPos::Vec(_) => true,
        }
    }

    pub fn same(&self, other: &CommandPos) -> bool {
        match (self, other) {
            (CommandPos::Build(a), CommandPos::Build(b)) => Rc::ptr_eq(a, b),
            (CommandPos::Unit(a), CommandPos::Unit(b)) => Rc::ptr_eq(a, b),
            (CommandPos::Vec(a), CommandPos::Vec(b)) => *a == *b,
            _ => false,
        }
    }
}

/// `CommandAI`
pub struct CommandAI {
    pub base: AIController,
    pub command_queue: RefCell<Vec<CommandPos>>,
    pub target_pos: RefCell<Option<Vec2>>,
    pub target_build: RefCell<Option<Rc<dyn Buildingc>>>,
    pub attack_target: RefCell<Option<Rc<dyn Teamc>>>,
    pub group_index: Cell<i32>,
    /// `group`
    pub group: RefCell<Option<Rc<crate::ai::unit_group::UnitGroup>>>,
    /// All encountered unreachable buildings of this AI. Why a sequence? Because contains() is very rarely called on it.
    pub unreachable_buildings: RefCell<IntSeq>,
    /// ID of unit read as target. This is set up after reading. Do not access!
    pub read_attack_target: Cell<i32>,

    pub stop_at_target: Cell<bool>,
    pub stop_when_in_range: Cell<bool>,
    pub last_target_pos: RefCell<Option<Vec2>>,
    pub blocking_unit: Cell<bool>,
    pub time_spent_blocked: Cell<f32>,
    pub payload_pickup_cooldown: Cell<f32>,
    pub transfer_state: Cell<i32>,

    /// Current command this unit is following.
    pub command: Cell<Option<&'static UnitCommand>>,
    /// Stance, usually related to firing mode. Each bit is a stance ID.
    pub stances: RefCell<Bits>,
    /// Current controller instance based on command.
    pub command_controller: RefCell<Option<Rc<dyn AIControllerT>>>,
    /// Last command type assigned. Used for detecting command changes.
    pub last_command: Cell<Option<&'static UnitCommand>>,
    self_weak: Weak<CommandAI>,
}

crate::impl_ai_controller!(CommandAI, base, CommandAI::VT);

impl CommandAI {
    pub const maxCommandQueueSize: i32 = 50;
    pub const avoidInterval: i32 = 10;
    pub const transferStateNone: i32 = 0;
    pub const transferStateLoad: i32 = 1;
    pub const transferStateUnload: i32 = 2;

    pub const VT: AIControllerVt = AIControllerVt {
        has_stance: Self::has_stance,
        stance_changed: Self::stance_changed,
        init: Self::init,
        is_logic_controllable: Self::is_logic_controllable,
        update_unit: Self::update_unit,
        find_main_target: Self::find_main_target,
        removed: Self::removed,
        after_read: Self::after_read,
        should_fire: Self::should_fire,
        hit: Self::hit,
        keep_state: Self::keep_state,
        find_target: Self::find_target,
        retarget: Self::retarget,
        command_position: Self::command_position,
        command_target: Self::command_target,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self::new_with_weak(Weak::new())
    }

    fn new_with_weak(self_weak: Weak<CommandAI>) -> Self {
        let stance_count = Vars::content().unit_stances().len() as i32;
        Self {
            base: AIController::new_part(),
            command_queue: RefCell::new(Vec::with_capacity(5)),
            target_pos: RefCell::new(None),
            target_build: RefCell::new(None),
            attack_target: RefCell::new(None),
            group_index: Cell::new(0),
            group: RefCell::new(None),
            unreachable_buildings: RefCell::new(IntSeq::with_capacity(8)),
            read_attack_target: Cell::new(-1),
            stop_at_target: Cell::new(false),
            stop_when_in_range: Cell::new(false),
            last_target_pos: RefCell::new(None),
            blocking_unit: Cell::new(false),
            time_spent_blocked: Cell::new(0.0),
            payload_pickup_cooldown: Cell::new(0.0),
            transfer_state: Cell::new(Self::transferStateNone),
            command: Cell::new(None),
            stances: RefCell::new(Bits::with_bits(stance_count)),
            command_controller: RefCell::new(None),
            last_command: Cell::new(None),
            self_weak,
        }
    }

    /// `new CommandAI()`
    pub fn new() -> Rc<Self> {
        Rc::new_cyclic(|w| Self::new_with_weak(w.clone()))
    }

    /// Returns an `Rc<CommandAI>` handle to this instance.
    pub fn rc(&self) -> Rc<Self> {
        self.self_weak.upgrade().expect("CommandAI created outside Rc")
    }

    /// `currentCommand()`
    pub fn current_command(&self) -> &'static UnitCommand {
        self.command.get().unwrap_or_else(UnitCommand::move_command)
    }

    /// Attempts to assign a command to this unit. If not supported by the unit type, does nothing.
    /// `command(UnitCommand command)`
    pub fn set_command(&self, command: &'static UnitCommand) {
        let unit = self.base.unit();
        if unit.type_().commands.borrow().iter().any(|c| std::ptr::eq(*c, command)) {
            unit.set_mine_tile(None);
            unit.clear_building();
            self.command.set(Some(command));
        }
    }

    pub fn has_stance_self(&self, stance: Option<&'static UnitStance>) -> bool {
        stance.is_some_and(|st| self.stances.borrow().get(st.id.get() as i32))
    }

    /// `hasStance(@Nullable UnitStance stance)`
    pub fn has_stance(this: &dyn AIControllerT, stance: Option<&'static UnitStance>) -> bool {
        this.find_class::<Self>().unwrap().has_stance_self(stance)
    }

    /// `setStance(UnitStance stance, boolean enabled)`
    pub fn set_stance_enabled(&self, stance: &'static UnitStance, enabled: bool) {
        if enabled {
            self.set_stance(stance);
        } else {
            self.disable_stance(stance);
        }
    }

    /// `setStance(UnitStance stance)`
    pub fn set_stance(&self, stance: &'static UnitStance) {
        // this happens when an older save reads the default "shoot" stance, or any other removed stance
        if std::ptr::eq(stance, UnitStance::stop()) {
            return;
        }
        {
            let mut stances = self.stances.borrow_mut();
            stances.and_not(&stance.incompatible_stance_bits.borrow());
            stances.set(stance.id.get() as i32);
        }
        self.stance_changed_self();
    }

    /// `disableStance(UnitStance stance)`
    pub fn disable_stance(&self, stance: &'static UnitStance) {
        self.stances.borrow_mut().clear_bit(stance.id.get() as i32);
        self.stance_changed_self();
    }

    pub fn stance_changed_self(&self) {
        let ctrl = self.command_controller.borrow().clone();
        if let Some(ctrl) = ctrl {
            if !ctrl.as_ai_any().is::<CommandAI>() {
                ctrl.stance_changed();
            }
        }
    }

    /// `stanceChanged()`
    pub fn stance_changed(this: &dyn AIControllerT) {
        this.find_class::<Self>().unwrap().stance_changed_self();
    }

    /// `init()`
    pub fn init(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        if s.command.get().is_none() {
            let unit = s.base.unit();
            let ty = unit.type_();
            let cmds = ty.commands.borrow();
            let mut cmd = if ty.default_command.get().is_none() && !cmds.is_empty() {
                Some(cmds[0])
            } else {
                ty.default_command.get()
            };
            if cmd.is_none() {
                cmd = Some(UnitCommand::move_command());
            }
            s.command.set(cmd);
        }
    }

    /// `isLogicControllable()`
    pub fn is_logic_controllable(this: &dyn AIControllerT) -> bool {
        !this.find_class::<Self>().unwrap().has_command()
    }

    /// `isAttacking()`
    pub fn is_attacking(&self) -> bool {
        let unit = self.base.unit();
        self.base.target.borrow().as_ref().is_some_and(|t| unit.within_pos(t.as_posc().unwrap(), unit.range() + 10.0))
    }

    /// `updateUnit()`
    pub fn update_unit(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();

        if s.command.get().is_some_and(|c| std::ptr::eq(c, UnitCommand::mine_command()))
            && !s.has_stance_self(Some(UnitStance::mine_auto()))
            && !crate::ai::item_unit_stance::ItemUnitStance::all().iter().any(|st| s.has_stance_self(Some(st)))
        {
            s.set_stance(UnitStance::mine_auto());
        }

        let target = s.base.target.borrow().clone();
        if s.has_stance_self(Some(UnitStance::pursue_target()))
            && !s.has_stance_self(Some(UnitStance::patrol()))
            && target.is_some()
            && s.attack_target.borrow().is_none()
            && s.target_pos.borrow().is_none()
        {
            s.command_target_stop(target.clone(), false);
        }

        if s.has_stance_self(Some(UnitStance::patrol()))
            && s.has_stance_self(Some(UnitStance::pursue_target()))
            && target.is_some()
            && s.attack_target.borrow().is_none()
        {
            if let Some(tp) = *s.target_pos.borrow() {
                s.command_queue.borrow_mut().push(CommandPos::Vec(tp));
            }
            s.command_target_stop(target, false);
        }

        // remove invalid targets
        s.command_queue.borrow_mut().retain(|e| e.is_valid());

        // assign defaults
        if s.command.get().is_none() {
            let ty = unit.type_();
            let cmds = ty.commands.borrow();
            if !cmds.is_empty() {
                s.command.set(Some(ty.default_command.get().unwrap_or(cmds[0])));
            }
        }

        // update command controller based on index.
        let cur_command = s.command.get();
        let same_cmd = match (s.last_command.get(), cur_command) {
            (None, None) => true,
            (Some(a), Some(b)) => std::ptr::eq(a, b),
            _ => false,
        };
        if !same_cmd {
            s.last_command.set(cur_command);
            let ctrl = cur_command.and_then(|c| (c.controller)(&*unit));
            *s.command_controller.borrow_mut() = ctrl;
        }

        // use the command controller if it is provided, and bail out.
        let cmd_ctrl = s.command_controller.borrow().clone();
        if let Some(cc) = cmd_ctrl {
            let needs_unit = cc.unit().is_none_or(|u| !Rc::ptr_eq(&u, &unit));
            if needs_unit {
                cc.set_unit(Some(unit));
            }
            cc.update_unit();
        } else {
            s.default_behavior();
            if s.should_boost() && unit.type_().can_boost.get() {
                let near_attack = s.attack_target.borrow().as_ref().is_some_and(|t| unit.within_pos(t.as_posc().unwrap(), unit.range()));
                let near_patrol = s.has_stance_self(Some(UnitStance::patrol()))
                    && s.base.target.borrow().as_ref().is_some_and(|t| unit.within_pos(t.as_posc().unwrap(), unit.range()));
                if near_attack || near_patrol {
                    unit.update_boosting(false);
                } else {
                    unit.update_boosting_event(true, true);
                }
            } else {
                unit.update_boosting(false);
            }
        }
    }

    /// `shouldBoost()`
    pub fn should_boost(&self) -> bool {
        self.has_stance_self(Some(UnitStance::boost()))
            || self.command.get().is_some_and(|c| std::ptr::eq(c, UnitCommand::enter_payload_command()))
    }

    /// `clearCommands()`
    pub fn clear_commands(&self) {
        self.command_queue.borrow_mut().clear();
        *self.target_pos.borrow_mut() = None;
        *self.attack_target.borrow_mut() = None;
    }

    /// `findMainTarget(float x, float y, float range, boolean air, boolean ground)`
    pub fn find_main_target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        if !unit.type_().auto_find_target.get()
            && !s.has_stance_self(Some(UnitStance::patrol()))
            && !(s.target_pos.borrow().is_none() || s.near_attack_target(unit.x(), unit.y(), unit.range()))
        {
            return None;
        }
        AIController::find_main_target(this, x, y, range, air, ground)
    }

    /// `tryPickupUnit(Payloadc pay)`
    fn try_pickup_unit(&self, pay: &dyn crate::gen_::Payloadc) {
        let unit = self.base.unit();
        let ty = unit.type_();
        let target = crate::entities::units_class::Units::closest(unit.team(), unit.x(), unit.y(), ty.hit_size.get() * 2.0, |u| {
            u.is_ai() && !Rc::ptr_eq(u, &unit) && u.is_grounded() && pay.can_pickup_unit(u) && u.within_pos(&*unit, u.hit_size() + unit.hit_size())
        });
        if let Some(target) = target {
            crate::gen_::call::Call::picked_unit_payload(Some(unit.clone()), Some(target));
        }
    }

    /// `defaultBehavior()`
    pub fn default_behavior(&self) {
        let unit = self.base.unit();
        let ty = unit.type_();

        let cmd_is = |c: &'static UnitCommand| self.command.get().is_some_and(|x| std::ptr::eq(x, c));

        if !Vars::net().client() {
            if let Some(pay) = unit.as_payloadc() {
                self.payload_pickup_cooldown.set(self.payload_pickup_cooldown.get() - Time::get().delta);

                // auto-drop everything
                if cmd_is(UnitCommand::unload_payload_command()) && pay.has_payload() {
                    crate::gen_::call::Call::payload_dropped(Some(unit.clone()), unit.x(), unit.y());
                }

                // try to pick up what's under it
                if cmd_is(UnitCommand::load_units_command()) {
                    self.try_pickup_unit(pay);
                }

                // try to pick up a block
                let at_target = self.target_pos.borrow().is_none_or(|tp| unit.within_xy(tp.x, tp.y, 1.0));
                if cmd_is(UnitCommand::load_blocks_command()) && at_target {
                    if let Some(build) = Vars::world().build_world(unit.x(), unit.y()) {
                        if Vars::state().teams.can_interact(unit.team(), build.team()) {
                            // pick up block's payload
                            let current = build.get_payload();
                            if current.as_ref().is_some_and(|c| pay.can_pickup_payload(c)) {
                                crate::gen_::call::Call::picked_build_payload(Some(unit.clone()), Some(build.clone()), false);
                                // pick up whole building directly
                            } else if !std::ptr::eq(build.block().build_visibility.get(), crate::world::meta::build_visibility::BuildVisibility::hidden()) && build.can_pickup() && pay.can_pickup_build(&build) {
                                crate::gen_::call::Call::picked_build_payload(Some(unit.clone()), Some(build.clone()), true);
                            }
                        }
                    }
                }
            }

            if cmd_is(UnitCommand::enter_payload_command()) && ty.allowed_in_payloads.get() {
                let build = if self.target_pos.borrow().is_none() { unit.build_on() } else { self.target_build.borrow().clone() };
                if let Some(build) = build {
                    if build.can_control_select(&unit) {
                        let tmp: Rc<dyn crate::world::blocks::payloads::payload::Payload> = Rc::new(crate::world::blocks::payloads::unit_payload::UnitPayload::new(unit.clone()));
                        if std::ptr::eq(build.team(), unit.team()) && build.accept_payload(&build, &tmp) {
                            crate::gen_::call::Call::unit_entered_payload(Some(unit.clone()), Some(build));
                            return; // no use updating after this, the unit is gone!
                        }
                    }
                }
            }
        }

        AIController::update_visuals(self);
        AIController::update_targeting(self);

        let cur_attack = self.attack_target.borrow().clone();
        if let Some(at) = &cur_attack {
            if AIController::invalid(self, Some(&**at)) {
                *self.attack_target.borrow_mut() = None;
                *self.target_pos.borrow_mut() = None;
            }
        }

        // move on to the next target
        if self.attack_target.borrow().is_none() && self.target_pos.borrow().is_none() {
            self.finish_path();
        }

        let ramming = self.has_stance_self(Some(UnitStance::ram()));

        let __tmp = self.attack_target.borrow().clone();
        if let Some(at) = __tmp {
            // don't target where target dummies are right now, target their block
            let dummy_building = at.as_target_dummyc().and_then(|t| t.building());
            let new_pos = match &dummy_building {
                Some(b) => Vec2::new(b.get_x(), b.get_y()),
                None => Vec2::new(at.get_x(), at.get_y()),
            };
            *self.target_pos.borrow_mut() = Some(new_pos);
            *self.last_target_pos.borrow_mut() = Some(new_pos);

            if unit.is_grounded() && ty.path_cost_id.get() != costIdLegs && !ramming {
                if let Some(build) = at.as_buildingc() {
                    if build.tile().solid() {
                        if let Some(best) = build.find_closest_edge(Some(unit.as_posc().unwrap()), &|t| t.solid()) {
                            *self.target_pos.borrow_mut() = Some(Vec2::new(best.worldx(), best.worldy()));
                        }
                    }
                }
            }
        }

        let engage_range = ty.range.get() - 10.0;
        let within_attack_range = self
            .attack_target
            .borrow()
            .as_ref()
            .is_some_and(|at| unit.within_pos(at.as_posc().unwrap(), engage_range) && !ramming);

        let tp_opt = *self.target_pos.borrow();
        if let Some(tp) = tp_opt {
            let mut move_ = true;
            let is_final_point = self.command_queue.borrow().is_empty();
            let mut current_destination = tp;

            let tb = Vars::world().build_world(tp.x, tp.y);
            *self.target_build.borrow_mut() = tb.clone();
            if unit.is_grounded() && ty.path_cost_id.get() != costIdLegs && !ramming {
                if let Some(build) = &tb {
                    if build.tile().solid() && build.block().accepts_unit_payloads.get() {
                        if let Some(best) = build.find_closest_edge(Some(unit.as_posc().unwrap()), &|t| t.solid()) {
                            current_destination.set_xy(best.worldx(), best.worldy());
                        }
                    }
                }
            }

            // target straight-line point it is currently moving to; can include pathfinding sub-waypoints
            let mut move_target = current_destination;
            // destination + formation offset
            let mut offseted_destination = current_destination;

            // the enter payload command requires an exact position
            let cmd = self.command.get();
            if let Some(group) = self.group.borrow().as_ref() {
                if group.valid.get() && self.group_index.get() < group.units.borrow().len() as i32 && !cmd.is_some_and(|c| std::ptr::eq(c, UnitCommand::enter_payload_command())) {
                    if let Some(pos) = group.positions.borrow().as_ref() {
                        let gi = self.group_index.get() as usize;
                        offseted_destination.add_xy(pos[gi * 2], pos[gi * 2 + 1]);
                    }
                }
            }

            let target_build_now = Vars::world().build_world(tp.x, tp.y);

            let patrol_stop = self.has_stance_self(Some(UnitStance::patrol()))
                && !self.has_stance_self(Some(UnitStance::pursue_target()))
                && self.base.target.borrow().as_ref().is_some_and(|t| unit.within_pos(t.as_posc().unwrap(), ty.range.get() - 2.0))
                && !ty.circle_target.get();
            // (Java operator precedence: `a && b || (c)` — the target building part does not depend on the command)
            let enter_stop = (cmd.is_some_and(|c| std::ptr::eq(c, UnitCommand::enter_payload_command())) && unit.within_pos(&current_destination, 4.0))
                || target_build_now.as_ref().is_some_and(|b| !ty.circle_target.get() && unit.within_pos(b.as_posc().unwrap(), (b.block().size.get() * Vars::tilesize) as f32 / 2.0 * 0.9));
            let loop_stop = cmd.is_some_and(|c| std::ptr::eq(c, UnitCommand::loop_payload_command())) && unit.within_pos(&offseted_destination, 10.0);

            if patrol_stop || enter_stop || loop_stop {
                move_ = false;
            }

            let mut always_arrive = false;
            let mut is_final_point = is_final_point;

            if unit.is_grounded() && !ramming {
                if self.base.timer.borrow_mut().get_id(AIController::timerTarget3, Self::avoidInterval as f32) {
                    let mut dst_pos = Vec2::default();
                    dst_pos.trns(unit.rotation(), unit.hit_size() / 2.0);
                    let max = unit.hit_size() / 2.0;
                    let radius = java_fmax(7.0, max);
                    let margin = 4.0;
                    let me_rc = unit.rc_unitc().unwrap();
                    let target_pos_now = *self.target_pos.borrow();
                    let blocking = Units::nearby_check(unit.x() + dst_pos.x - radius / 2.0, unit.y() + dst_pos.y - radius / 2.0, radius, radius, &mut |u: &Rc<dyn Unitc>| {
                        if Rc::ptr_eq(u, &me_rc) || !u.within_pos(unit.as_posc().unwrap(), u.hit_size() / 2.0 + unit.hit_size() / 2.0 + margin) {
                            return false;
                        }
                        let ctrl = u.controller();
                        let Some(ai) = (*ctrl).controller_any().downcast_ref::<CommandAI>() else { return false };
                        let Some(other_tp) = *ai.target_pos.borrow() else { return false };
                        // stop for other unit only if it's closer to the target
                        let Some(tp2) = target_pos_now else { return false };
                        other_tp == tp2
                            && u.dst2_xy(tp2.x, tp2.y) < unit.dst2_xy(tp2.x, tp2.y)
                            // don't stop if they're facing the same way
                            && !Angles::within(unit.rotation(), u.rotation(), 15.0)
                            // must be near an obstacle, stopping in open ground is pointless
                            && ControlPathfinder::is_near_obstacle(&*unit, unit.tile_x(), unit.tile_y(), u.tile_x(), u.tile_y())
                    });
                    self.blocking_unit.set(blocking);
                }

                let max_block_time = 60.0 * 5.0;

                if self.blocking_unit.get() {
                    self.time_spent_blocked.set(self.time_spent_blocked.get() + Time::get().delta);

                    if self.time_spent_blocked.get() >= max_block_time * 2.0 {
                        self.time_spent_blocked.set(0.0);
                    }
                } else {
                    self.time_spent_blocked.set(0.0);
                }

                let mut unreachable = false;

                // if the unit is next to the target, stop asking the pathfinder how to get there, it's a waste of CPU
                // TODO maybe stop moving too?
                if within_attack_range {
                    move_ = true;
                    move_target = offseted_destination;
                } else {
                    let result = Vars::control_path().get_path_position_main(&unit.rc_unitc().unwrap(), &offseted_destination, &current_destination);

                    unreachable = result.unreachable;
                    move_ &= result.move_ && (!self.blocking_unit.get() || self.time_spent_blocked.get() > max_block_time);
                    if result.move_ {
                        move_target = result.dest;
                    }

                    // do not wiggle in place
                    if ty.naval.get()
                        && result.next.as_ref().is_some_and(|n| !unit.can_pass(n.x.get() as i32, n.y.get() as i32))
                        && move_
                        && unit.tile_on().zip(Vars::world().tile_world(move_target.x, move_target.y)).is_some_and(|(a, b)| Rc::ptr_eq(&a, &b))
                    {
                        move_ = false;
                    }
                }

                // rare case where unit must be perfectly aligned (happens with 1-tile gaps)
                always_arrive = move_target.epsilon_equals_xy(unit.tile_x() as f32 * Vars::tilesize as f32, unit.tile_y() as f32 * Vars::tilesize as f32, mathf::FLOAT_ROUNDING_ERROR);

                // we've reached the final point if the returned coordinate is equal to the supplied input
                is_final_point &= arc_core::math::geom::vector::Vector::epsilon_equals(&offseted_destination, &move_target, 4.1);

                // if the path is invalid, stop trying and record the end as unreachable
                if unit.team().is_ai() && (unreachable || unit.is_path_impassable(World::to_tile(offseted_destination.x), World::to_tile(offseted_destination.y))) {
                    if let Some(build) = self.attack_target.borrow().as_ref().and_then(|t| t.as_buildingc()) {
                        self.unreachable_buildings.borrow_mut().add_unique(build.pos());
                    }
                    *self.attack_target.borrow_mut() = None;
                    self.finish_path();
                    return;
                }
            } else {
                move_target = offseted_destination;
            }

            if cmd.is_some_and(|c| std::ptr::eq(c, UnitCommand::loop_payload_command())) {
                always_arrive = true;
            }

            if move_ {
                let at = self.attack_target.borrow().clone();
                if ty.circle_target.get() && at.is_some() {
                    *self.base.target.borrow_mut() = at;
                    AIController::circle_attack(self, ty.circle_target_radius.get());
                } else {
                    let circle_len = if within_attack_range {
                        engage_range
                    } else if unit.is_grounded() {
                        0.0
                    } else if at.is_some() && !ramming {
                        engage_range
                    } else {
                        0.0
                    };
                    let smooth = if unit.is_flying() { 40.0 } else { 100.0 };
                    AIController::move_to_full(self, Some(&move_target), circle_len, smooth, false, None, is_final_point || always_arrive);
                }
            }

            let at = self.attack_target.borrow().clone();
            if let Some(at_ref) = &at {
                if self.stop_at_target.get() && unit.within_pos(at_ref.as_posc().unwrap(), engage_range - 1.0) {
                    *self.attack_target.borrow_mut() = None;
                }
            }

            if unit.is_flying()
                && move_
                && !(ty.circle_target.get() && !ty.omni_movement.get())
                && self.attack_target.borrow().as_ref().is_none_or(|t| !unit.within_pos(t.as_posc().unwrap(), ty.range.get()))
            {
                unit.look_at_pos(&offseted_destination);
            } else {
                AIController::face_target(self);
            }

            let exact = cmd.is_some_and(|c| c.exact_arrival.get());
            let reached = unit.within_pos(
                &offseted_destination,
                if exact && self.command_queue.borrow().is_empty() {
                    1.0
                } else {
                    java_fmax(5.0, unit.hit_size() / 2.0)
                },
            ) || (!ty.omni_movement.get()
                && ty.flying.get()
                && !ty.rotate_move_first.get()
                && !exact
                && Angles::angle_dist(unit.angle_to(&offseted_destination), unit.rotation()) > 60.0
                && unit.within_pos(&offseted_destination, arc_core::math::mathf::java_fmin(50.0, 360.0 / ty.rotate_speed.get() * ty.speed.get() / (mathf::pi * 2.0))));

            if self.attack_target.borrow().is_none() && reached {
                self.finish_path();
            }

            if self.stop_when_in_range.get() && self.target_pos.borrow().is_some() && unit.within_pos(&offseted_destination, engage_range * 0.9) {
                self.finish_path();
                self.stop_when_in_range.set(false);
            }
        } else if self.base.target.borrow().is_some() {
            if ty.circle_target.get() && Self::should_fire(self) {
                AIController::circle_attack(self, ty.circle_target_radius.get());
            } else {
                AIController::face_target(self);
            }
        }
    }

    fn finish_path(&self) {
        let cmd = self.command.get();
        if cmd.is_some_and(|c| std::ptr::eq(c, UnitCommand::enter_payload_command())) && self.command_queue.borrow().is_empty() {
            if let Some(tp) = *self.target_pos.borrow() {
                if Vars::world().build_world(tp.x, tp.y).is_some_and(|b| b.block().accepts_unit_payloads.get()) {
                    return;
                }
            }
        }

        if !Vars::net().client() && cmd.is_some_and(|c| std::ptr::eq(c, UnitCommand::loop_payload_command())) {
            if let Some(pay) = self.base.unit().as_payloadc() {
                if self.transfer_state.get() == Self::transferStateNone {
                    self.transfer_state.set(if pay.has_payload() { Self::transferStateUnload } else { Self::transferStateLoad });
                }

                if self.payload_pickup_cooldown.get() > 0.0 {
                    return;
                }

                let unit = self.base.unit();
                if self.transfer_state.get() == Self::transferStateUnload {
                    // drop until there's a failure
                    let mut prev = -1;
                    while pay.has_payload() && prev != pay.payloads().len() as i32 {
                        prev = pay.payloads().len() as i32;
                        crate::gen_::call::Call::payload_dropped(Some(unit.clone()), unit.x(), unit.y());
                    }

                    // wait for everything to unload before running code below
                    if pay.has_payload() {
                        return;
                    }
                    self.payload_pickup_cooldown.set(60.0);
                } else if self.transfer_state.get() == Self::transferStateLoad {
                    // pick up units until there's a failure
                    let mut prev = -1;
                    while prev != pay.payloads().len() as i32 {
                        prev = pay.payloads().len() as i32;
                        self.try_pickup_unit(pay);
                    }

                    // wait to load things before running code below
                    if !pay.has_payload() {
                        return;
                    }
                    self.payload_pickup_cooldown.set(60.0);
                }

                // it will never finish
                if self.command_queue.borrow().is_empty() {
                    return;
                }
            }
        }

        self.transfer_state.set(Self::transferStateNone);
        let prev = self.target_pos.borrow_mut().take();

        let next = {
            let mut q = self.command_queue.borrow_mut();
            if q.is_empty() { None } else { Some(q.remove(0)) }
        };

        if let Some(next) = next {
            match &next {
                CommandPos::Build(b) => self.command_target_stop(Some(b.clone() as Rc<dyn Teamc>), self.stop_at_target.get()),
                CommandPos::Unit(u) => self.command_target_stop(Some(u.clone() as Rc<dyn Teamc>), self.stop_at_target.get()),
                CommandPos::Vec(v) => Self::command_position(self, Some(*v)),
            }

            if let Some(prev_v) = prev {
                if self.has_stance_self(Some(UnitStance::patrol()))
                    || cmd.is_some_and(|c| std::ptr::eq(c, UnitCommand::loop_payload_command()))
                {
                    self.command_queue.borrow_mut().push(CommandPos::Vec(prev_v));
                }
            }

            // make sure spot in formation is reachable
            let group = self.group.borrow().clone();
            if let Some(group) = group {
                group.update_raycast(self.group_index.get() as usize, &Vec2::new(next.get_x(), next.get_y()));
            }
        } else {
            *self.group.borrow_mut() = None;
        }
    }

    /// `removed(Unit unit)`
    pub fn removed(this: &dyn AIControllerT, _unit: &dyn Unitc) {
        this.find_class::<Self>().unwrap().clear_commands();
    }

    /// `commandQueue(Position location)`
    pub fn command_queue_pos(&self, location: CommandPos) {
        if self.target_pos.borrow().is_none() && self.attack_target.borrow().is_none() {
            match location {
                CommandPos::Build(b) => self.command_target_stop(Some(b as Rc<dyn Teamc>), self.stop_at_target.get()),
                CommandPos::Unit(u) => self.command_target_stop(Some(u as Rc<dyn Teamc>), self.stop_at_target.get()),
                CommandPos::Vec(v) => Self::command_position(self, Some(v)),
            }
        } else {
            let mut q = self.command_queue.borrow_mut();
            if (q.len() as i32) < Self::maxCommandQueueSize && !q.iter().any(|e| e.same(&location)) {
                q.push(location);
            }
        }
    }

    /// `afterRead(Unit unit)`
    pub fn after_read(this: &dyn AIControllerT, _unit: &dyn Unitc) {
        let s = this.find_class::<Self>().unwrap();
        let id = s.read_attack_target.get();
        if id != -1 {
            *s.attack_target.borrow_mut() = Groups::unit().get_by_id(id).map(|u| u as Rc<dyn Teamc>);
            s.read_attack_target.set(-1);
        }
    }

    /// `shouldFire()`
    pub fn should_fire(this: &dyn AIControllerT) -> bool {
        !this.find_class::<Self>().unwrap().has_stance_self(Some(UnitStance::hold_fire()))
    }

    /// `hit(Bullet bullet)`
    pub fn hit(this: &dyn AIControllerT, bullet: &dyn crate::gen_::Bulletc) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        if unit.team().is_ai() && s.attack_target.borrow().is_none() {
            if let Some(owner) = bullet.owner() {
                if owner.as_bulletc().is_none() {
                    if let Some(teamc) = owner.rc_teamc() {
                        if !std::ptr::eq(teamc.team(), unit.team()) {
                            let bad_unit = teamc.as_unitc().is_some_and(|u| !u.check_target(unit.type_().target_air.get(), unit.type_().target_ground.get()));
                            if !bad_unit && s.base.timer.borrow_mut().get_id(AIController::timerTarget4, 60.0 * 10.0) {
                                s.command_target_stop(Some(teamc), true);
                            }
                        }
                    }
                }
            }
        }
    }

    /// `keepState()`
    pub fn keep_state(_this: &dyn AIControllerT) -> bool {
        true
    }

    /// `findTarget(float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        let s = this.find_class::<Self>().unwrap();
        if !s.near_attack_target(x, y, range) {
            AIController::find_target(this, x, y, range, air, ground)
        } else {
            let at = s.attack_target.borrow().clone();
            if Units::is_hittable(at.as_deref().and_then(|t| t.as_posc()), air, ground) {
                at
            } else {
                None
            }
        }
    }

    /// `nearAttackTarget(float x, float y, float range)`
    pub fn near_attack_target(&self, x: f32, y: f32, range: f32) -> bool {
        let at = self.attack_target.borrow();
        let Some(at) = &*at else { return false };
        let hit_size = at
            .as_hitboxc()
            .map(|h| h.hit_size())
            .or_else(|| at.as_buildingc().map(|b| b.hit_size()))
            .unwrap_or(0.0);
        at.within_xy(x, y, range + 3.0 + hit_size / 2.0)
    }

    /// `retarget()`
    pub fn retarget(this: &dyn AIControllerT) -> bool {
        let s = this.find_class::<Self>().unwrap();
        let delay = if s.attack_target.borrow().is_some() { 10.0 } else { 20.0 };
        s.base.timer.borrow_mut().get_id(AIController::timerTarget, delay)
    }

    /// `hasCommand()`
    pub fn has_command(&self) -> bool {
        self.target_pos.borrow().is_some()
    }

    /// `setupLastPos()`
    pub fn setup_last_pos(&self) {
        *self.last_target_pos.borrow_mut() = *self.target_pos.borrow();
    }

    /// `commandPosition(Vec2 pos)`
    pub fn command_position(this: &dyn AIControllerT, pos: Option<Vec2>) {
        let Some(pos) = pos else { return };
        let s = this.find_class::<Self>().unwrap();
        s.command_position_range(Some(pos), false);
        let __tmp = s.command_controller.borrow().clone();
        if let Some(cc) = __tmp {
            cc.command_position(Some(pos));
        }
    }

    /// `commandPosition(Vec2 pos, boolean stopWhenInRange)`
    pub fn command_position_range(&self, pos: Option<Vec2>, stop_when_in_range: bool) {
        let Some(pos) = pos else { return };
        let mut tp = pos;
        let unit = self.base.unit();
        if self.command.get().is_some_and(|c| c.snap_to_building.get()) {
            if let Some(build) = Vars::world().build_world(tp.x, tp.y) {
                if std::ptr::eq(build.team(), unit.team()) {
                    tp.set_xy(build.get_x(), build.get_y());
                }
            }
        }
        *self.target_pos.borrow_mut() = Some(tp);
        *self.last_target_pos.borrow_mut() = Some(tp);
        *self.attack_target.borrow_mut() = None;
        self.stop_when_in_range.set(stop_when_in_range);
    }

    /// `commandTarget(Teamc moveTo)`
    pub fn command_target(this: &dyn AIControllerT, move_to: Option<Rc<dyn Teamc>>) {
        let s = this.find_class::<Self>().unwrap();
        s.command_target_stop(move_to.clone(), false);
        let __tmp = s.command_controller.borrow().clone();
        if let Some(cc) = __tmp {
            cc.command_target(move_to);
        }
    }

    /// `commandTarget(Teamc moveTo, boolean stopAtTarget)`
    pub fn command_target_stop(&self, move_to: Option<Rc<dyn Teamc>>, stop_at_target: bool) {
        *self.attack_target.borrow_mut() = move_to;
        self.stop_at_target.set(stop_at_target);
    }
}
