// port of: Mindustry-160.8/core/src/mindustry/entities/comp/PlayerComp.java

// PORT-INCOMPLETE: closestCore, icon (CoreBlock.unitType, uiIcon), displayAmmo (BlockUnitc), reset's team (fields reset here; the
// default team and the controller reset need Rules.defaultTeam/UnitType.createController), unit(Unit)'s CommandAI
// command save/restore, `control.input.block = null` and UnitChangeEvent, draw/drawPing/drawName (renderer, Fonts),
// sendMessage/sendUnformatted (ui.chatfrag, Call.sendMessage, netServer.chatFormatter), getInfo (netServer.admins),
// fields previewPlanTree/planEachable (QuadTree of plans, QueryEachable).

//! Port notes: the field `unit` is `unit_ref` (`unit()` is the `UnitController` method) and the method `team(Team)` is
//! `set_player_team` (the field setter `set_team` only writes the field).

use std::rc::Rc;
use std::sync::Arc;

use arc_core::graphics::color::Color;
use arc_core::math::mathf::Mathf;
use arc_core::util::ratekeeper::Ratekeeper;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::ai::unit_command::UnitCommand;
use crate::entities::units::build_plan::BuildPlan;
use crate::entities::units::unit_controller::UnitController;
use crate::game::team::Team;
use crate::gen_::*;
use crate::net::net_connection::NetConnection;
use crate::net::packets::KickReason;
use crate::vars::Vars;
use crate::world::block::BlockT;

#[implements(UnitController, Entityc, Syncc, Timerc, Drawc)]
#[entity_def(Playerc; serialize = false)]
#[component(base = true)]
pub struct PlayerComp {
    #[read_only]
    #[java_name("unit")]
    unit_ref: Option<Rc<dyn Unitc>>,
    #[transient]
    con: Option<Arc<dyn NetConnection>>,
    #[read_only]
    #[init(Team::sharded())]
    team: &'static Team,
    #[sync_local]
    typing: bool,
    #[sync_local]
    shooting: bool,
    #[sync_local]
    boosting: bool,
    #[sync_local]
    selected_block: Option<&'static dyn BlockT>,
    #[sync_local]
    selected_rotation: i32,
    #[sync_local]
    mouse_x: f32,
    #[sync_local]
    mouse_y: f32,
    /// command the unit had before it was controlled.
    #[no_sync]
    last_command: Option<&'static UnitCommand>,
    admin: bool,
    #[init(String::from("frog"))]
    name: String,
    #[init(Color::new())]
    color: Color,
    #[transient]
    #[init(String::from("en"))]
    locale: String,
    #[transient]
    death_timer: f32,
    #[transient]
    #[init(String::new())]
    last_text: String,
    #[transient]
    text_fade_time: f32,
    #[transient]
    #[init(Ratekeeper::new())]
    item_deposit_rate: Ratekeeper,
    #[transient]
    ping_x: f32,
    #[transient]
    ping_y: f32,
    #[transient]
    ping_time: f32,
    #[transient]
    ping_text: Option<String>,
    #[transient]
    last_read_unit: Option<Rc<dyn Unitc>>,
    #[transient]
    wrong_read_units: i32,
    #[transient]
    just_switch_from: Option<Rc<dyn Unitc>>,
    #[transient]
    just_switch_to: Option<Rc<dyn Unitc>>,
    #[transient]
    #[init(-1)]
    last_preview_plan_group: i32,
    #[transient]
    #[init(-1)]
    last_preview_plan_group_server: i32,
    #[transient]
    last_preview_plan_timestamp: i64,
    #[transient]
    receiving_new_plan_group: bool,
    #[transient]
    #[init(Vec::new())]
    preview_plans_current: Vec<Rc<BuildPlan>>,
    #[transient]
    #[init(Vec::new())]
    preview_plans_assembling: Vec<Rc<BuildPlan>>,
    #[transient]
    preview_plans_dirty: bool,
}

fn same_unit(a: &Option<Rc<dyn Unitc>>, b: &Option<Rc<dyn Unitc>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        _ => false,
    }
}

impl PlayerComp {
    pub const deathDelay: f32 = 60.0;
    pub const pingDuration: f32 = 20.0 * 60.0;

    /// `getPreviewPlans()`
    pub fn get_preview_plans<E: Playerc + ?Sized>(this: &E) -> Vec<Rc<BuildPlan>> {
        // ms needed after first plan is received to "commit" the plans.
        let time_to_commit = 100;
        if Time::time_since_millis(this.last_preview_plan_timestamp()) >= time_to_commit && this.receiving_new_plan_group() {
            this.set_receiving_new_plan_group(false);
            this.set_preview_plans_dirty(true);
            let assembling = std::mem::take(&mut *this.preview_plans_assembling());
            *this.preview_plans_current() = assembling;
        }
        this.preview_plans_current().clone()
    }

    /// `handlePreviewPlans(int groupId, Seq<BuildPlan> plans)`
    pub fn handle_preview_plans<E: Playerc + ?Sized>(this: &E, group_id: i32, plans: Option<&[Rc<BuildPlan>]>) {
        if group_id > this.last_preview_plan_group() {
            // new group received, prepare to add plans for this group
            this.preview_plans_assembling().clear();
            this.set_last_preview_plan_group(group_id);
            this.set_receiving_new_plan_group(true);
            this.set_last_preview_plan_timestamp(Time::millis());
        } else if group_id < this.last_preview_plan_group() {
            // packet is outdated, likely sent out of order
            return;
        } else if !this.receiving_new_plan_group() {
            // the window has closed, no more plans will be received
            return;
        }

        let Some(plans) = plans else { return };

        let assembling_len = this.preview_plans_assembling().len() as i32;
        let added = (plans.len() as i32).min(Vars::maxPlayerPreviewPlans - assembling_len);
        if added > 0 {
            this.preview_plans_assembling().extend(plans[..added as usize].iter().cloned());
        }
    }

    /// `isBuilder()`
    pub fn is_builder<E: Playerc + ?Sized>(this: &E) -> bool {
        this.unit_ref().is_some_and(|u| u.can_build())
    }

    /// `reset()`
    pub fn reset<E: Playerc + ?Sized>(this: &E) {
        this.set_player_team(Vars::state().rules.default_team);
        this.set_admin(false);
        this.set_typing(false);
        this.set_text_fade_time(0.0);
        this.set_x(0.0);
        this.set_y(0.0);
        this.set_last_preview_plan_timestamp(0);
        this.set_last_preview_plan_group(-1);
        this.set_last_preview_plan_group_server(-1);
        this.preview_plans_current().clear();
        this.preview_plans_assembling().clear();
        this.set_receiving_new_plan_group(false);
        this.set_preview_plans_dirty(false);
        if !this.dead() {
            if let Some(u) = this.unit_ref() {
                u.reset_controller();
            }
            this.set_unit_ref(None);
        }
    }

    /// `isValidController()`
    #[iface(UnitController)]
    pub fn is_valid_controller<E: Playerc + ?Sized>(this: &E) -> bool {
        this.is_added()
    }

    /// `isLogicControllable()`
    #[iface(UnitController)]
    pub fn is_logic_controllable<E: Playerc + ?Sized>(_this: &E) -> bool {
        false
    }

    /// `clipSize()`
    #[replace]
    pub fn clip_size<E: Playerc + ?Sized>(_this: &E) -> f32 {
        f32::MAX
    }

    /// `afterSync()`
    pub fn after_sync<E: Playerc + ?Sized>(this: &E) {
        // fix rubberbanding:
        // when the player recs a unit that they JUST transitioned away from, use the new unit instead
        // reason: we know the server is lying here, essentially skip the unit snapshot because we know the client's
        // information is more recent
        if this.is_local() && this.just_switch_from().is_some() && same_unit(&this.unit_ref(), &this.just_switch_from()) && this.just_switch_to().is_some() {
            this.set_unit_ref(this.just_switch_to());
            // if several snapshots have passed and this unit is still incorrect, something's wrong
            this.set_wrong_read_units(this.wrong_read_units() + 1);
            if this.wrong_read_units() >= 2 {
                this.set_just_switch_from(None);
                this.set_wrong_read_units(0);
            }
        } else {
            this.set_just_switch_from(None);
            this.set_just_switch_to(None);
            this.set_wrong_read_units(0);
        }

        // simulate a unit change after sync
        let set = this.unit_ref();
        this.set_unit_ref(this.last_read_unit());
        this.set_unit(set);
        this.set_last_read_unit(this.unit_ref());

        if let Some(unit) = this.unit_ref() {
            unit.aim(this.mouse_x(), this.mouse_y());
            // this is only necessary when the thing being controlled isn't synced
            unit.control_weapons_shoot(this.shooting(), this.shooting());
            // extra precaution, necessary for non-synced things
            let me: Rc<dyn UnitController> = this.rc_playerc().unwrap_or_else(|| panic!("ClassCastException: not a Player"));
            unit.set_controller(me);
        }
    }

    /// `core()`
    pub fn core<E: Playerc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        this.team().core()
    }

    /// @return largest/closest core, with the largest cores getting priority
    /// `bestCore()`
    pub fn best_core<E: Playerc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        let cores = this.team().cores();
        let (x, y) = (this.x(), this.y());
        let env = Vars::state().rules.env;
        let single = cores.len() == 1;
        // if someone screws up the map and adds an invalid core, prioritize the core that's supported
        // if there's only one core, there are no other options
        let mut best: Option<&Rc<dyn Buildingc>> = None;
        for b in cores.iter() {
            let supported = single
                || (b.block() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::storage::core_block::CoreBlock>().and_then(|c| c.unit_type.get()).is_some_and(|t| t.supports_env(env));
            if !supported {
                continue;
            }
            let better = match best {
                None => true,
                Some(cur) => {
                    let (sa, sb) = (-b.block().size.get(), -cur.block().size.get());
                    sa < sb || (sa == sb && b.dst2_xy(x, y) < cur.dst2_xy(x, y))
                }
            };
            if better {
                best = Some(b);
            }
        }
        best.cloned()
    }

    /// `checkSpawn()`
    pub fn check_spawn<E: Playerc + ?Sized>(this: &E) {
        if let Some(core) = Self::best_core(this) {
            if let (Some(c), Some(me)) = (core.find_class::<crate::world::blocks::storage::core_block::CoreBuild>(), this.rc_playerc()) {
                c.request_spawn(&me);
            }
        }
    }

    /// `update()`
    pub fn update<E: Playerc + ?Sized>(this: &E) {
        if this.unit_ref().is_some_and(|u| !u.is_valid()) {
            this.clear_unit();
        }

        if !this.dead() {
            let unit = this.unit_ref().unwrap();
            this.set_x(unit.x());
            this.set_y(unit.y());
            unit.set_team(this.team());
            this.set_death_timer(0.0);

            // update some basic state to sync things
            let ty = unit.type_();
            if ty.can_boost.get() {
                let should_boost = unit.on_solid() || this.boosting() || (unit.is_flying() && !unit.can_land());
                unit.set_elevation(Mathf::approach_delta(
                    unit.elevation(),
                    if should_boost { 1.0 } else { 0.0 },
                    if should_boost { ty.rise_speed.get() } else { ty.descent_speed.get() },
                ));
            }
        }
        else if let Some(core) = Self::best_core(this) {
            // have a small delay before death to prevent the camera from jumping around too quickly
            // (this is not for balance, it just looks better this way)
            this.set_death_timer(this.death_timer() + Time::get().delta);
            if this.death_timer() >= Self::deathDelay {
                // request spawn - this happens serverside only
                if let (Some(c), Some(me)) = (core.find_class::<crate::world::blocks::storage::core_block::CoreBuild>(), this.rc_playerc()) {
                    c.request_spawn(&me);
                }
                this.set_death_timer(0.0);
            }
        }

        this.set_text_fade_time(this.text_fade_time() - Time::get().delta / (60.0 * 5.0));
    }

    /// `remove()`
    pub fn remove<E: Playerc + ?Sized>(this: &E) {
        // clear unit upon removal
        if this.unit_ref().is_some() {
            this.clear_unit();
        }

        this.set_last_read_unit(None);
        this.set_just_switch_to(None);
        this.set_just_switch_from(None);
    }

    /// `team(Team team)`
    pub fn set_player_team<E: Playerc + ?Sized>(this: &E, team: &'static Team) {
        this.set_team(team);
        if let Some(unit) = this.unit_ref() {
            unit.set_team(team);
        }
    }

    /// `clearUnit()`
    pub fn clear_unit<E: Playerc + ?Sized>(this: &E) {
        this.set_unit(None);
    }

    /// `unit()`
    #[iface(UnitController)]
    pub fn unit<E: Playerc + ?Sized>(this: &E) -> Option<Rc<dyn Unitc>> {
        this.unit_ref()
    }

    /// `unit(Unit unit)`
    #[iface(UnitController)]
    pub fn set_unit<E: Playerc + ?Sized>(this: &E, unit: Option<Rc<dyn Unitc>>) {
        // refuse to switch when the unit was just transitioned from
        if this.is_local() && this.just_switch_from().is_some() && same_unit(&unit, &this.just_switch_from()) && this.just_switch_to().is_some() {
            return;
        }

        if same_unit(&this.unit_ref(), &unit) {
            return;
        }

        // save last command this unit had
        if let Some(u) = &unit {
            if let Some(ctrl) = u.controller_opt() {
                if let Some(ai) = (*ctrl).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>() {
                    this.set_last_command(ai.command.get());
                }
            }
        }

        if let Some(old) = this.unit_ref() {
            // un-control the old unit
            old.reset_controller();
            // restore last command issued before it was controlled
            if let Some(lc) = this.last_command() {
                if let Some(ctrl) = old.controller_opt() {
                    if let Some(ai) = (*ctrl).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>() {
                        ai.set_command(lc);
                    }
                }
            }
        }

        this.set_unit_ref(unit.clone());
        if let Some(unit) = unit {
            unit.set_team(this.team());
            let me: Rc<dyn UnitController> = this.rc_playerc().unwrap_or_else(|| panic!("ClassCastException: not a Player"));
            unit.set_controller(me);

            // this player just became remote, snap the interpolation so it doesn't go wild
            if unit.is_remote() && !Vars::net().client() {
                unit.snap_interpolation();
            }

            if !Vars::headless() && this.is_local() {
                crate::input::input_handler::InputHandler::set_block(None);
            }
        }

        if let (Some(me), Some(u)) = (this.rc_playerc(), this.unit_ref().clone()) {
            arc_core::events::Events::fire(&crate::game::event_type::UnitChangeEvent { player: me, unit: u });
        }
    }

    /// `icon()`
    pub fn icon<E: Playerc + ?Sized>(this: &E) -> Option<arc_core::graphics::g2d::texture_region::TextureRegion> {
        // display default icon for dead players
        if Self::dead(this) {
            let alpha = crate::content::unit_types::UnitTypes::alpha().ui_icon.borrow().clone();
            if Self::core(this).is_none() {
                return alpha;
            }
            let Some(best_core) = Self::best_core(this) else { return alpha };
            return best_core.find_class::<crate::world::blocks::storage::core_block::CoreBuild>().and_then(|c| c.core_block().unit_type.get()).and_then(|t| t.ui_icon.borrow().clone());
        }

        this.unit_ref().and_then(|u| u.icon())
    }

    /// `displayAmmo()`
    pub fn display_ammo<E: Playerc + ?Sized>(this: &E) -> bool {
        this.unit_ref().is_some_and(|u| u.as_block_unitc().is_some())
    }

    /// `dead()`
    pub fn dead<E: Playerc + ?Sized>(this: &E) -> bool {
        this.unit_ref().is_none_or(|u| !u.is_valid())
    }

    /// `ip()`
    pub fn ip<E: Playerc + ?Sized>(this: &E) -> String {
        match this.con().clone() {
            None => "localhost".into(),
            Some(con) => con.base().address.clone(),
        }
    }

    /// `uuid()`
    pub fn uuid<E: Playerc + ?Sized>(this: &E) -> String {
        match this.con().clone() {
            None => "[LOCAL]".into(),
            Some(con) => con.data().uuid.clone(),
        }
    }

    /// `usid()`
    pub fn usid<E: Playerc + ?Sized>(this: &E) -> String {
        match this.con().clone() {
            None => "[LOCAL]".into(),
            Some(con) => con.data().usid.clone(),
        }
    }

    fn con_npe<E: Playerc + ?Sized>(this: &E) -> Arc<dyn NetConnection> {
        this.con().clone().unwrap_or_else(|| panic!("NullPointerException: Player.con is null"))
    }

    /// `kick(KickReason reason)`
    pub fn kick<E: Playerc + ?Sized>(this: &E, reason: KickReason) {
        Self::con_npe(this).kick_reason(reason);
    }

    /// `kick(KickReason reason, long duration)`
    pub fn kick_duration<E: Playerc + ?Sized>(this: &E, reason: KickReason, duration: i64) {
        Self::con_npe(this).kick_reason_duration(reason, duration);
    }

    /// `kick(String reason)`
    pub fn kick_message<E: Playerc + ?Sized>(this: &E, reason: &str) {
        Self::con_npe(this).kick_message(reason);
    }

    /// `kick(String reason, long duration)`
    pub fn kick_message_duration<E: Playerc + ?Sized>(this: &E, reason: &str, duration: i64) {
        Self::con_npe(this).kick_message_duration(reason, duration);
    }

    /// `isPinging()`
    pub fn is_pinging<E: Playerc + ?Sized>(this: &E) -> bool {
        this.ping_time() > 0.0
    }

    /// @return name with a markup color prefix
    /// `coloredName()`
    pub fn colored_name<E: Playerc + ?Sized>(this: &E) -> String {
        format!("[#{}]{}", this.color().to_string().to_uppercase(), this.name())
    }

    /// `plainName()`
    pub fn plain_name<E: Playerc + ?Sized>(this: &E) -> String {
        arc_core::util::strings::Strings::strip_colors(&this.name())
    }

    /// `sendMessage(String text)`
    pub fn send_message<E: Playerc + ?Sized>(this: &E, text: &str) {
        Self::send_message_full(this, text, None, None);
    }

    /// `sendMessage(String text, Player from)`
    pub fn send_message_from<E: Playerc + ?Sized>(this: &E, text: &str, from: Option<Rc<dyn Playerc>>) {
        Self::send_message_full(this, text, from, None);
    }

    /// `sendMessage(String text, Player from, String unformatted)`
    pub fn send_message_full<E: Playerc + ?Sized>(this: &E, text: &str, from: Option<Rc<dyn Playerc>>, unformatted: Option<&str>) {
        if this.is_local() {
            if let Some(ui) = Vars::ui_opt() {
                if let Some(c) = ui.chatfrag.borrow().as_ref() {
                    c.add_message(Some(text));
                }
            }
        } else {
            let con = Self::con_npe(this);
            crate::gen_::call::Call::send_message_from_con(&*con, Some(text.to_string()), unformatted.map(str::to_string), from);
        }
    }

    /// `sendUnformatted(String unformatted)`
    pub fn send_unformatted<E: Playerc + ?Sized>(this: &E, unformatted: &str) {
        Self::send_unformatted_from(this, None, unformatted);
    }

    /// `sendUnformatted(Player from, String unformatted)`
    pub fn send_unformatted_from<E: Playerc + ?Sized>(this: &E, from: Option<Rc<dyn Playerc>>, unformatted: &str) {
        let formatted = (Vars::net_server().chat_formatter.borrow())(from.as_ref(), unformatted);
        Self::send_message_full(this, &formatted, from, Some(unformatted));
    }

    /// `getInfo()`
    pub fn get_info<E: Playerc + ?Sized>(this: &E) -> Rc<std::cell::RefCell<crate::net::administration::PlayerInfo>> {
        if this.is_local() {
            panic!("IllegalArgumentException: Local players cannot be traced and do not have info.");
        }
        Vars::net_server_admins().get_info(&this.uuid())
    }
}
