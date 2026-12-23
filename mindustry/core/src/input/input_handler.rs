// port of: Mindustry-160.8/core/src/mindustry/input/InputHandler.java

//! Port notes: `add()`/`remove()` register the input processors in the subclass (`DesktopInput`), which is the processor itself.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use mindustry_attrs::remote;

use crate::ai::types::command_ai::{CommandAI, CommandPos};
use crate::ai::unit_command::UnitCommand;
use crate::ai::unit_group::UnitGroup;
use crate::ai::unit_stance::UnitStance;
use crate::async_::physics_process::PhysicsProcess;
use crate::content::fx::Fx;
use crate::entities::effect_class::entity_data;
use crate::entities::units_class::Units;
use crate::game::event_type::{BuildRotateEvent, BuildingCommandEvent, ConfigEvent, DepositEvent, TapEvent, Trigger, UnitControlEvent, WithdrawEvent};
use crate::gen_::call::Call;
use crate::gen_::{Buildingc, Entityc, Itemsc, Playerc, Unitc};
use crate::io::type_io::JObj;
use crate::net::administration::ActionType;
use crate::net::validate_exception::ValidateException;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::type_::liquid::LiquidT;
use crate::type_::liquid_stack::LiquidStack;
use crate::vars::Vars;
use crate::world::tile::Tile;

thread_local! {
    /// `queuedCommands`
    static QUEUED_COMMANDS: RefCell<Vec<(Vec2, Vec<Rc<dyn Unitc>>)>> = const { RefCell::new(Vec::new()) };
}

fn validate(player: Option<&Rc<dyn Playerc>>, message: &str) -> ! {
    std::panic::panic_any(ValidateException::new(player.cloned(), message))
}

/// `Math.round`-free `updateLastAccess(Player player)` of a building.
fn update_last_access(build: &dyn Buildingc, player: &Rc<dyn Playerc>) {
    build.set_last_accessed(Some(player.colored_name()));
}

/// `InputHandler.PlaceLine`
#[derive(Default, Clone, Copy)]
pub struct PlaceLine {
    pub x: i32,
    pub y: i32,
    pub rotation: i32,
    pub last: bool,
}

type Plans = Rc<RefCell<Vec<Rc<crate::entities::units::build_plan::BuildPlan>>>>;
pub type PlanTree = Rc<RefCell<arc_core::math::geom::quad_tree::QuadTree<Rc<crate::entities::units::build_plan::BuildPlan>>>>;

/// `InputHandler`: the instance state shared by `DesktopInput` and `MobileInput` (its virtual methods are in
/// [`InputHandlerVt`]; the subclass keeps its own state in `sub`).
pub struct InputHandler {
    pub vt: std::cell::Cell<&'static InputHandlerVt>,
    /// The state of the subclass (`DesktopInput`/`MobileInput`).
    pub sub: RefCell<Option<Rc<dyn std::any::Any>>>,
    /// `detector`: the gesture detector of the subclass (`add()`/`remove()`)
    pub detector: RefCell<Option<arc_core::input::input_processor::InputProcessorRef>>,
    /// the handler itself as an `InputProcessor` (`Core.input.addProcessor(this)`): only `MobileInput` overrides `touchDown`/`touchUp`
    pub processor: RefCell<Option<arc_core::input::input_processor::InputProcessorRef>>,
    /// If true, there is a cutscene currently occurring in logic.
    pub logic_cutscene: std::cell::Cell<bool>,
    pub logic_hide_hud: std::cell::Cell<bool>,
    pub logic_cam_pan: RefCell<Vec2>,
    pub logic_cam_speed: std::cell::Cell<f32>,
    pub logic_cutscene_zoom: std::cell::Cell<f32>,
    /// If any of these functions return true, input is locked.
    pub input_locks: RefCell<Vec<Rc<dyn Fn() -> bool>>>,
    pub control_interval: RefCell<arc_core::util::interval::Interval>,
    pub override_line_rotation: std::cell::Cell<bool>,
    pub rotation: std::cell::Cell<i32>,
    pub dropping_item: std::cell::Cell<bool>,
    pub item_deposit_cooldown: std::cell::Cell<f32>,
    pub is_building: std::cell::Cell<bool>,
    pub build_was_auto_paused: std::cell::Cell<bool>,
    pub was_shooting: std::cell::Cell<bool>,
    pub controlled_type: std::cell::Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
    pub recent_respawn_timer: std::cell::Cell<f32>,
    pub last_schematic: RefCell<Option<Rc<crate::game::schematic::Schematic>>>,
    pub line: RefCell<PlaceLine>,
    pub bplan: Rc<crate::entities::units::build_plan::BuildPlan>,
    pub line_plans: Plans,
    pub select_plans: Plans,
    pub last_plans: RefCell<std::collections::VecDeque<Rc<crate::entities::units::build_plan::BuildPlan>>>,
    pub last_unit: RefCell<Option<Rc<dyn Unitc>>>,
    pub spectating: RefCell<Option<Rc<dyn Unitc>>>,
    // for RTS controls
    pub selected_units: RefCell<Vec<Rc<dyn Unitc>>>,
    pub command_buildings: RefCell<Vec<Rc<dyn Buildingc>>>,
    pub command_mode: std::cell::Cell<bool>,
    pub command_rect: std::cell::Cell<bool>,
    pub tapped_one: std::cell::Cell<bool>,
    pub command_rect_x: std::cell::Cell<f32>,
    pub command_rect_y: std::cell::Cell<f32>,
    /// Groups of units saved to different hotkeys
    pub control_groups: RefCell<Vec<Option<arc_core::struct_::int_seq::IntSeq>>>,
    plans_out: RefCell<Vec<Rc<crate::entities::units::build_plan::BuildPlan>>>,
    pub inv: Rc<crate::ui::fragments::block_inventory_fragment::BlockInventoryFragment>,
    pub config: Rc<crate::ui::fragments::block_config_fragment::BlockConfigFragment>,
    pub plan_config: Rc<crate::ui::fragments::plan_config_fragment::PlanConfigFragment>,
    /// `group`
    pub group: Rc<arc_core::scene::ui::layout::widget_group::WidgetGroup>,
    /// `uiGroup`
    pub ui_group: RefCell<Option<Rc<arc_core::scene::ui::layout::widget_group::WidgetGroup>>>,
    pub player_plan_tree: PlanTree,
    pub select_plan_tree: PlanTree,
    pub all_plans: Rc<QueryEachable>,
    pub all_select_lines: Rc<QueryEachable>,
    pub all_render_plans_config: Rc<QueryEachable>,
}

/// The methods of `InputHandler` that `DesktopInput`/`MobileInput` override.
pub struct InputHandlerVt {
    /// `update()`
    pub update: fn(&Rc<InputHandler>),
    /// `updateState()`
    pub update_state: fn(&Rc<InputHandler>),
    /// `reset()`
    pub reset: fn(&Rc<InputHandler>),
    /// `multiUnitSelect()`
    pub multi_unit_select: fn(&InputHandler) -> bool,
    /// `isBreaking()`
    pub is_breaking: fn(&InputHandler) -> bool,
    /// `onConfigurable()`
    pub on_configurable: fn(&InputHandler) -> bool,
    /// `schemOriginX()`
    pub schem_origin_x: fn(&InputHandler) -> i32,
    /// `schemOriginY()`
    pub schem_origin_y: fn(&InputHandler) -> i32,
    /// `getMouseX()`
    pub get_mouse_x: fn(&InputHandler) -> f32,
    /// `getMouseY()`
    pub get_mouse_y: fn(&InputHandler) -> f32,
    /// `drawBottom()`
    pub draw_bottom: fn(&InputHandler),
    /// `drawTop()`
    pub draw_top: fn(&InputHandler),
    /// `drawOverSelect()`
    pub draw_over_select: fn(&InputHandler),
    /// `useSchematic(Schematic schem, boolean checkHidden)` (abstract)
    pub use_schematic: fn(&InputHandler, &Rc<crate::game::schematic::Schematic>, bool),
    /// `selectedBlock()`
    pub selected_block: fn(&InputHandler) -> bool,
    /// `panCamera(Vec2 position)`
    pub pan_camera: fn(&InputHandler, &Vec2),
    /// `buildUI(Group group)`
    pub build_ui: fn(&Rc<InputHandler>, &dyn arc_core::scene::element::Element),
    /// `buildPlacementUI(Table table)`
    pub build_placement_ui: fn(&Rc<InputHandler>, &arc_core::scene::ui::layout::table::Table),
    /// `isPlacing()`
    pub is_placing: fn(&InputHandler) -> bool,
    /// `isRebuildSelecting()`
    pub is_rebuild_selecting: fn(&InputHandler) -> bool,
    /// `getSyncedPlans(Seq<BuildPlan> out)`
    pub get_synced_plans: fn(&InputHandler, &mut Vec<Rc<crate::entities::units::build_plan::BuildPlan>>),
    /// `drawPlan(BuildPlan plan)` (protected)
    pub draw_plan: fn(&InputHandler, &Rc<crate::entities::units::build_plan::BuildPlan>),
}


impl InputHandler {
    /// `transferItemEffect(Item item, float x, float y, Itemsc to)`
    #[remote(called = server, unreliable, packet = "TransferItemEffectCallPacket")]
    pub fn transfer_item_effect(item: Option<&'static Item>, x: f32, y: f32, to: Option<Rc<dyn Itemsc>>) {
        let (Some(item), Some(to)) = (item, to) else { return };
        Self::create_item_transfer(item, 1, x, y, to.rc_entityc().expect("Entityc"), None);
    }

    /// `takeItems(Building build, Item item, int amount, Unit to)`
    #[remote(called = server, unreliable, packet = "TakeItemsCallPacket")]
    pub fn take_items(build: Option<Rc<dyn Buildingc>>, item: Option<&'static Item>, amount: i32, to: Option<Rc<dyn Unitc>>) {
        let (Some(to), Some(build), Some(item)) = (to, build, item) else { return };

        let removed = build.remove_stack(item, to.max_accepted(item).min(amount));
        if removed == 0 {
            return;
        }

        to.add_item_amount(item, removed);
        for j in 0..Mathf::clamp_int(removed / 3, 1, 8) {
            let (bx, by, t) = (build.x(), build.y(), to.clone());
            Time::run(j as f32 * 3.0, move || Call::transfer_item_effect(Some(item), bx, by, t.rc_itemsc()));
        }
    }

    /// `transferItemToUnit(Item item, float x, float y, Itemsc to)`
    #[remote(called = server, unreliable, packet = "TransferItemToUnitCallPacket")]
    pub fn transfer_item_to_unit(item: Option<&'static Item>, x: f32, y: f32, to: Option<Rc<dyn Itemsc>>) {
        let (Some(item), Some(to)) = (item, to) else { return };
        let t = to.clone();
        Self::create_item_transfer(item, 1, x, y, to.rc_entityc().expect("Entityc"), Some(Box::new(move || t.add_item(item))));
    }

    /// `setItem(Building build, Item item, int amount)`
    #[remote(called = server, unreliable, packet = "SetItemCallPacket")]
    pub fn set_item(build: Option<Rc<dyn Buildingc>>, item: Option<&'static Item>, amount: i32) {
        let (Some(build), Some(item)) = (build, item) else { return };
        let Some(items) = build.items().clone() else { return };
        items.set(item, amount);
    }

    /// `setItems(Building build, ItemStack[] items)`
    #[remote(called = server, unreliable, packet = "SetItemsCallPacket")]
    pub fn set_items(build: Option<Rc<dyn Buildingc>>, items: Vec<ItemStack>) {
        let Some(build) = build else { return };
        let Some(module) = build.items().clone() else { return };

        for stack in items {
            module.set(stack.item, stack.amount);
        }
    }

    /// `setTileItems(Item item, int amount, int[] positions)`
    #[remote(called = server, unreliable, packet = "SetTileItemsCallPacket")]
    pub fn set_tile_items(item: Option<&'static Item>, amount: i32, positions: Vec<i32>) {
        let Some(item) = item else { return };
        for pos in positions {
            if let Some(build) = Vars::world().build_pos(pos) {
                if let Some(items) = build.items().clone() {
                    items.set(item, amount);
                }
            }
        }
    }

    /// `clearItems(Building build)`
    #[remote(called = server, unreliable, packet = "ClearItemsCallPacket")]
    pub fn clear_items(build: Option<Rc<dyn Buildingc>>) {
        let Some(build) = build else { return };
        let Some(items) = build.items().clone() else { return };
        items.clear();
    }

    /// `setLiquid(Building build, Liquid liquid, float amount)`
    #[remote(called = server, unreliable, packet = "SetLiquidCallPacket")]
    pub fn set_liquid(build: Option<Rc<dyn Buildingc>>, liquid: Option<&'static dyn LiquidT>, amount: f32) {
        let (Some(build), Some(liquid)) = (build, liquid) else { return };
        let Some(liquids) = build.liquids() else { return };
        liquids.set(liquid, amount);
    }

    /// `setLiquids(Building build, LiquidStack[] liquids)`
    #[remote(called = server, unreliable, packet = "SetLiquidsCallPacket")]
    pub fn set_liquids(build: Option<Rc<dyn Buildingc>>, liquids: Vec<LiquidStack>) {
        let Some(build) = build else { return };
        let Some(module) = build.liquids() else { return };

        for stack in liquids {
            module.set(stack.liquid, stack.amount);
        }
    }

    /// `setTileLiquids(Liquid liquid, float amount, int[] positions)`
    #[remote(called = server, unreliable, packet = "SetTileLiquidsCallPacket")]
    pub fn set_tile_liquids(liquid: Option<&'static dyn LiquidT>, amount: f32, positions: Vec<i32>) {
        let Some(liquid) = liquid else { return };
        for pos in positions {
            if let Some(build) = Vars::world().build_pos(pos) {
                if let Some(liquids) = build.liquids().as_mut() {
                    liquids.set(liquid, amount);
                }
            }
        }
    }

    /// `clearLiquids(Building build)`
    #[remote(called = server, unreliable, packet = "ClearLiquidsCallPacket")]
    pub fn clear_liquids(build: Option<Rc<dyn Buildingc>>) {
        let Some(build) = build else { return };
        if let Some(liquids) = build.liquids().as_mut() {
            liquids.clear();
        }
    }

    /// `transferItemTo(Unit unit, Item item, int amount, float x, float y, Building build)`
    #[remote(called = server, unreliable, packet = "TransferItemToCallPacket")]
    pub fn transfer_item_to(unit: Option<Rc<dyn Unitc>>, item: Option<&'static Item>, amount: i32, x: f32, y: f32, build: Option<Rc<dyn Buildingc>>) {
        let (Some(build), Some(item)) = (build, item) else { return };
        if build.items().is_none() {
            return;
        }

        if let Some(u) = &unit {
            if std::ptr::eq(u.item(), item) {
                let mut stack = u.stack();
                stack.amount = (stack.amount - amount).max(0);
            }
        }

        for i in 0..Mathf::clamp_int(amount / 3, 1, 8) {
            let b = build.clone();
            Time::run(i as f32 * 3.0, move || Self::create_item_transfer(item, amount, x, y, b.rc_entityc().expect("Entityc"), Some(Box::new(|| {}))));
        }
        if amount > 0 {
            build.handle_stack(item, amount, unit.as_ref().map(|u| &**u as &dyn crate::gen_::Teamc));
        }
    }

    /// `deletePlans(Player player, int[] positions)`
    #[remote(called = both, targets = both, forward, unreliable, packet = "DeletePlansCallPacket")]
    pub fn delete_plans(player: Option<Rc<dyn Playerc>>, positions: Vec<i32>) {
        if Vars::net().server() && !Vars::net_server_admins().allow_action(player.as_ref(), ActionType::removePlanned, &mut |a| a.plans = Some(positions.clone())) {
            validate(player.as_ref(), "Player cannot remove plans.");
        }

        let Some(player) = player else { return };

        let data = player.team().data();
        let mut plans = data.plans.borrow_mut();
        // O(n^2) search here; no way around it
        let mut i = 0;
        'outer: while i < plans.len() {
            for &pos in &positions {
                if plans[i].x as i32 == Point2::x_of(pos) as i32 && plans[i].y as i32 == Point2::y_of(pos) as i32 {
                    plans[i].removed.set(true);
                    plans.remove(i);
                    continue 'outer;
                }
            }
            i += 1;
        }
    }

    /// `pingLocation(Player player, float x, float y, String text)`
    #[remote(called = server, targets = both, forward, packet = "PingLocationCallPacket")]
    pub fn ping_location(player: Option<Rc<dyn Playerc>>, x: f32, y: f32, text: Option<String>) {
        if Vars::net().server()
            && !Vars::net_server_admins().allow_action(player.as_ref(), ActionType::pingLocation, &mut |event| {
                event.ping_x = x;
                event.ping_y = y;
                event.ping_text = text.clone();
            })
        {
            validate(player.as_ref(), "Player was not allowed to ping a location.");
        }

        if let (Some(player), Some(local)) = (&player, Vars::player_opt()) {
            if std::ptr::eq(player.team(), local.team()) {
                player.set_ping_x(x);
                player.set_ping_y(y);
                player.set_ping_time(1.0);
                player.set_ping_text(match &text {
                    Some(t) if !t.is_empty() => Some(if t.chars().count() as i32 > Vars::maxPingTextLength {
                        format!("{}...", t.chars().take(Vars::maxPingTextLength as usize).collect::<String>())
                    } else {
                        t.clone()
                    }),
                    _ => None,
                });
            }
        }
    }

    /// `createItemTransfer(Item item, int amount, float x, float y, Position to, Runnable done)`
    pub fn create_item_transfer(item: &'static Item, amount: i32, x: f32, y: f32, to: Rc<dyn Entityc>, done: Option<Box<dyn Fn()>>) {
        let fx = Fx::item_transfer();
        fx.at_full(x, y, amount as f32, item.color.get(), Some(entity_data(to)));
        if let Some(done) = done {
            Time::run(fx.lifetime.get(), done);
        }
    }

    /// `commandUnits(Player player, int[] unitIds, Building buildTarget, Unit unitTarget, Vec2 posTarget, boolean queueCommand, boolean finalBatch)`
    #[remote(called = server, targets = both, forward, packet = "CommandUnitsCallPacket")]
    #[allow(clippy::too_many_arguments)]
    pub fn command_units(
        player: Option<Rc<dyn Playerc>>,
        unit_ids: Vec<i32>,
        build_target: Option<Rc<dyn Buildingc>>,
        unit_target: Option<Rc<dyn Unitc>>,
        pos_target: Option<Vec2>,
        queue_command: bool,
        final_batch: bool,
    ) {
        let Some(player) = player else { return };

        if Vars::net().server() && !Vars::net_server_admins().allow_action(Some(&player), ActionType::commandUnits, &mut |event| event.unit_ids = Some(unit_ids.clone())) {
            validate(Some(&player), "Player cannot command units.");
        }

        let team_target: Option<Rc<dyn crate::gen_::Teamc>> = match (&build_target, &unit_target) {
            (Some(b), _) => b.rc_teamc(),
            (None, Some(u)) => u.rc_teamc(),
            _ => None,
        };
        let target_as_vec = match &team_target {
            Some(t) => Vec2::new(t.x(), t.y()),
            None => pos_target.expect("NullPointerException: posTarget"),
        };
        let mut any_commanded_target = false;
        let mut to_add: Vec<Rc<dyn Unitc>> = Vec::new();

        if unit_target.is_some() || build_target.is_some() {
            Events::fire_enum(Trigger::unitCommandAttack);
        } else {
            Events::fire_enum(Trigger::unitCommandPosition);
        }

        for &id in &unit_ids {
            let Some(unit) = crate::gen_::Groups::unit().get_by_id(id) else { continue };
            if !std::ptr::eq(unit.team(), player.team()) {
                continue;
            }
            let controller = unit.controller();
            let Some(ai) = controller.controller_any().downcast_ref::<CommandAI>() else { continue };

            // implicitly order it to move
            if ai.command.get().is_none() || ai.command.get().is_some_and(|c| c.switch_to_move.get()) {
                ai.set_command(UnitCommand::move_command());
            }

            let valid_team_target = team_target.as_ref().is_some_and(|t| {
                !std::ptr::eq(t.team(), player.team())
                    && !(unit_target.as_ref().is_some_and(|u| std::ptr::addr_eq(Rc::as_ptr(u), Rc::as_ptr(t)) && !unit.can_target(Some(&**u as &dyn crate::gen_::Teamc))))
                    && !(build_target.is_some() && !unit.type_().target_ground.get())
            });

            if valid_team_target {
                any_commanded_target = true;
                let t = team_target.clone().unwrap();
                if queue_command {
                    if let Some(b) = &build_target {
                        ai.command_queue_pos(CommandPos::Build(b.clone()));
                    } else if let Some(u) = &unit_target {
                        ai.command_queue_pos(CommandPos::Unit(u.clone()));
                    }
                } else {
                    ai.command_queue.borrow_mut().clear();
                    CommandAI::command_target(controller.as_ai().expect("AIController"), Some(t));
                }
            } else if let Some(pos) = pos_target {
                if queue_command {
                    ai.command_queue_pos(CommandPos::Vec(pos));
                } else {
                    ai.command_queue.borrow_mut().clear();
                    CommandAI::command_position(controller.as_ai().expect("AIController"), Some(pos));
                }
            }

            unit.set_last_commanded(Some(player.colored_name()));
            if ai.command_queue.borrow().is_empty() {
                *ai.group.borrow_mut() = None;
            }

            to_add.push(unit.clone());
        }

        QUEUED_COMMANDS.with(|q| {
            let mut q = q.borrow_mut();
            match q.iter_mut().find(|(v, _)| v.x == target_as_vec.x && v.y == target_as_vec.y) {
                Some((_, list)) => list.extend(to_add),
                None => q.push((target_as_vec, to_add)),
            }
        });

        // in the "final batch" of commands, assign formations based on EVERYTHING that was commanded.
        if final_batch {
            // each physics layer has its own group
            let mut groups: Vec<Option<Rc<UnitGroup>>> = vec![None; PhysicsProcess::layers as usize];
            let units = QUEUED_COMMANDS.with(|q| {
                let mut q = q.borrow_mut();
                let i = q.iter().position(|(v, _)| v.x == target_as_vec.x && v.y == target_as_vec.y);
                i.map(|i| q.remove(i).1).unwrap_or_default()
            });

            for unit in units {
                let controller = unit.controller();
                if let Some(ai) = controller.controller_any().downcast_ref::<CommandAI>() {
                    // only assign a group when this is not a queued command
                    if ai.command_queue.borrow().is_empty() && unit_ids.len() > 1 {
                        let mut layer = unit.collision_layer();

                        if layer == -1 {
                            layer = 0;
                        }

                        let group = groups[layer as usize].get_or_insert_with(UnitGroup::new).clone();
                        group.units.borrow_mut().push(unit.clone());
                        *ai.group.borrow_mut() = Some(group);
                    }
                }
            }

            for (i, group) in groups.iter().enumerate() {
                if let Some(group) = group {
                    if !group.units.borrow().is_empty() {
                        group.calculate_formation(&target_as_vec, i as i32);
                    }
                }
            }
        }

        if !unit_ids.is_empty() && Vars::player_opt().is_some_and(|p| Rc::ptr_eq(&p, &player)) && !Vars::state().is_paused() {
            if any_commanded_target {
                if let Some(t) = &team_target {
                    Fx::attack_command().at(t.x(), t.y());
                }
            } else if let Some(p) = pos_target {
                Fx::move_command().at(p.x, p.y);
            }
        }
    }

    /// `setUnitStanceChunked(IntSeq ids, UnitStance stance, boolean enable)`
    pub fn set_unit_stance_chunked(ids: &[i32], stance: &'static UnitStance, enable: bool) {
        for values in ids.chunks(1000) {
            Call::set_unit_stance(Some(Vars::player()), values.to_vec(), Some(stance), enable);
        }
    }

    /// `setUnitCommandChunked(IntSeq ids, UnitCommand command)`
    pub fn set_unit_command_chunked(ids: &[i32], command: &'static UnitCommand) {
        for values in ids.chunks(1000) {
            Call::set_unit_command(Some(Vars::player()), values.to_vec(), Some(command));
        }
    }

    /// `setUnitCommand(Player player, int[] unitIds, UnitCommand command)`
    #[remote(called = server, targets = both, forward, packet = "SetUnitCommandCallPacket")]
    pub fn set_unit_command(player: Option<Rc<dyn Playerc>>, unit_ids: Vec<i32>, command: Option<&'static UnitCommand>) {
        let (Some(player), Some(command)) = (player, command) else { return };

        if Vars::net().server()
            && !Vars::net_server_admins().allow_action(Some(&player), ActionType::commandUnits, &mut |event| {
                event.unit_ids = Some(unit_ids.clone());
                event.unit_command = Some(command);
            })
        {
            validate(Some(&player), "Player cannot command units.");
        }

        for id in unit_ids {
            let Some(unit) = crate::gen_::Groups::unit().get_by_id(id) else { continue };
            let controller = unit.controller();
            let Some(ai) = controller.controller_any().downcast_ref::<CommandAI>() else { continue };
            if std::ptr::eq(unit.team(), player.team()) && unit.type_().allow_command(&*unit, command) {
                let reset = command.reset_target.get() || ai.current_command().reset_target.get();
                ai.set_command(command);
                if reset {
                    *ai.target_pos.borrow_mut() = None;
                    *ai.attack_target.borrow_mut() = None;
                }
                unit.set_last_commanded(Some(player.colored_name()));

                // make sure its current stance is valid with its current command
                let mut stances_out = Vec::new();
                unit.type_().get_unit_stances(&*unit, &mut stances_out);
                for stance in Vars::content().unit_stances().iter() {
                    // disable stances that the unit does not support anymore (TODO: this is slow!)
                    if CommandAI::has_stance(controller.as_ai().expect("AIController"), Some(stance)) && !stances_out.iter().any(|s| std::ptr::eq(*s, *stance)) {
                        ai.disable_stance(stance);
                    }
                }
            }
        }
    }

    /// `setUnitStance(Player player, int[] unitIds, UnitStance stance, boolean enable)`
    #[remote(called = server, targets = both, forward, packet = "SetUnitStanceCallPacket")]
    pub fn set_unit_stance(player: Option<Rc<dyn Playerc>>, unit_ids: Vec<i32>, stance: Option<&'static UnitStance>, enable: bool) {
        let (Some(player), Some(stance)) = (player, stance) else { return };

        if Vars::net().server() && !Vars::net_server_admins().allow_action(Some(&player), ActionType::commandUnits, &mut |event| event.unit_ids = Some(unit_ids.clone())) {
            validate(Some(&player), "Player cannot command units.");
        }

        for id in unit_ids {
            let Some(unit) = crate::gen_::Groups::unit().get_by_id(id) else { continue };
            let controller = unit.controller();
            let Some(ai) = controller.controller_any().downcast_ref::<CommandAI>() else { continue };
            if std::ptr::eq(unit.team(), player.team()) {
                if std::ptr::eq(stance, UnitStance::stop()) {
                    // not a real stance, just cancels orders
                    ai.clear_commands();
                } else if unit.type_().allow_stance(&*unit, stance) {
                    // if toggle is not allowed, the stance will always be set to true when pressed
                    ai.set_stance_enabled(stance, !stance.toggle.get() || enable);
                }
                unit.set_last_commanded(Some(player.colored_name()));
            }
        }
    }

    /// `commandBuilding(Player player, int[] buildings, Vec2 target)`
    #[remote(called = server, targets = both, forward, packet = "CommandBuildingCallPacket")]
    pub fn command_building(player: Option<Rc<dyn Playerc>>, buildings: Vec<i32>, target: Option<Vec2>) {
        let (Some(player), Some(target)) = (player, target) else { return };

        if Vars::net().server() && !Vars::net_server_admins().allow_action(Some(&player), ActionType::commandBuilding, &mut |event| event.building_positions = Some(buildings.clone())) {
            validate(Some(&player), "Player cannot command buildings.");
        }

        for pos in buildings {
            let Some(build) = Vars::world().build_pos(pos) else { continue };

            if !std::ptr::eq(build.team(), player.team()) || !build.is_commandable() {
                continue;
            }

            build.on_command(target);
            update_last_access(&*build, &player);

            if !Vars::state().is_paused() && Vars::player_opt().is_some_and(|p| Rc::ptr_eq(&p, &player)) {
                Fx::move_command().at(target.x, target.y);
            }

            Events::fire(&BuildingCommandEvent { player: player.clone(), building: build.clone(), position: target });
        }
    }

    /// `requestItem(Player player, Building build, Item item, int amount)`
    #[remote(called = server, targets = both, forward, packet = "RequestItemCallPacket")]
    pub fn request_item(player: Option<Rc<dyn Playerc>>, build: Option<Rc<dyn Buildingc>>, item: Option<&'static Item>, amount: i32) {
        let (Some(player), Some(build), Some(item)) = (player, build, item) else { return };
        if !build.interactable(player.team()) || !player.within_pos(&*build, Vars::itemTransferRange) || player.dead() || amount <= 0 {
            return;
        }

        if Vars::net().server()
            && (!Units::can_interact(Some(&*player), Some(&*build))
                || !Vars::net_server_admins().allow_action_tile(Some(&player), ActionType::withdrawItem, Some(build.tile()), &mut |action| {
                    action.item = Some(item);
                    action.item_amount = amount;
                }))
        {
            validate(Some(&player), "Player cannot request items.");
        }

        let unit = player.unit_ref().expect("unit");
        Call::take_items(Some(build.clone()), Some(item), unit.max_accepted(item).min(amount), Some(unit.clone()));
        Events::fire(&WithdrawEvent { tile: build, player, item, amount });
    }

    /// `transferInventory(Player player, Building build)`
    #[remote(targets = both, forward, called = server, packet = "TransferInventoryCallPacket")]
    pub fn transfer_inventory(player: Option<Rc<dyn Playerc>>, build: Option<Rc<dyn Buildingc>>) {
        let (Some(player), Some(build)) = (player, build) else { return };
        if !player.within_pos(&*build, Vars::itemTransferRange) || build.items().is_none() || player.dead() || !build.allow_deposit() {
            return;
        }

        if Vars::net().server() {
            let unit = player.unit_ref().expect("unit");
            let amount = unit.stack().amount;
            // to avoid rejecting deposit packets that happen to overlap due to packet speed differences, the actual cap is double the cooldown with 2 deposits.
            let rate_ok = player.is_local() || player.item_deposit_rate().allow((Vars::state().rules.item_deposit_cooldown * 1000.0 * 2.0) as i64, 2);
            if amount <= 0
                || !Units::can_interact(Some(&*player), Some(&*build))
                || !rate_ok
                || !Vars::net_server_admins().allow_action_tile(Some(&player), ActionType::depositItem, Some(build.tile()), &mut |action| {
                    action.item_amount = unit.stack().amount;
                    action.item = Some(unit.item());
                })
            {
                validate(Some(&player), "Player cannot transfer an item.");
            }
        }

        let unit = player.unit_ref().expect("unit");
        let item = unit.item();
        let amount = unit.stack().amount;
        let accepted = build.accept_stack(item, amount, Some(&*unit as &dyn crate::gen_::Teamc));

        Call::transfer_item_to(Some(unit.clone()), Some(item), accepted, unit.x(), unit.y(), Some(build.clone()));

        Events::fire(&DepositEvent { tile: build, player, item, amount: accepted });
    }

    /// `requestUnitPayload(Player player, Unit target)`
    #[remote(targets = both, called = server, packet = "RequestUnitPayloadCallPacket")]
    pub fn request_unit_payload(player: Option<Rc<dyn Playerc>>, target: Option<Rc<dyn Unitc>>) {
        let (Some(player), Some(target)) = (player, target) else { return };
        let Some(unit) = player.unit_ref() else { return };
        let Some(pay) = unit.as_payloadc() else { return };

        if target.is_ai() && target.is_grounded() && pay.can_pickup_unit(&target) && target.within_pos(&*unit, unit.type_().hit_size.get() * 2.0 + target.type_().hit_size.get() * 2.0) {
            Call::picked_unit_payload(Some(unit.clone()), Some(target));
        }
    }

    /// `requestBuildPayload(Player player, Building build)`
    #[remote(targets = both, called = server, packet = "RequestBuildPayloadCallPacket")]
    pub fn request_build_payload(player: Option<Rc<dyn Playerc>>, build: Option<Rc<dyn Buildingc>>) {
        let (Some(player), Some(build)) = (player, build) else { return };
        let Some(unit) = player.unit_ref() else { return };
        let Some(pay) = unit.as_payloadc() else { return };

        if !unit.within_pos(&*build, Vars::tilesize as f32 * build.block().size.get() as f32 * 1.2 + Vars::tilesize as f32 * 5.0) {
            return;
        }

        if Vars::net().server()
            && !Vars::net_server_admins().allow_action_tile(Some(&player), ActionType::pickupBlock, Some(build.tile()), &mut |action| action.unit = Some(unit.clone()))
        {
            validate(Some(&player), "Player cannot pick up a block.");
        }

        if Vars::state().teams.can_interact(unit.team(), build.team()) {
            // pick up block's payload
            let current = build.get_payload();
            if current.as_ref().is_some_and(|c| pay.can_pickup_payload(c)) {
                Call::picked_build_payload(Some(unit.clone()), Some(build.clone()), false);
                // pick up whole building directly
            } else if !std::ptr::eq(build.block().build_visibility.get(), crate::world::meta::build_visibility::BuildVisibility::hidden()) && build.can_pickup() && pay.can_pickup_build(&build) {
                Call::picked_build_payload(Some(unit.clone()), Some(build.clone()), true);
            }
        }
    }

    /// `pickedUnitPayload(Unit unit, Unit target)`
    #[remote(targets = server, called = server, packet = "PickedUnitPayloadCallPacket")]
    pub fn picked_unit_payload(unit: Option<Rc<dyn Unitc>>, target: Option<Rc<dyn Unitc>>) {
        let Some(target) = target else { return };
        match unit.as_ref().and_then(|u| u.as_payloadc()) {
            Some(pay) => pay.pickup_unit(&target),
            None => target.remove(),
        }
    }

    /// `pickedBuildPayload(Unit unit, Building build, boolean onGround)`
    #[remote(targets = server, called = server, packet = "PickedBuildPayloadCallPacket")]
    pub fn picked_build_payload(unit: Option<Rc<dyn Unitc>>, build: Option<Rc<dyn Buildingc>>, on_ground: bool) {
        let Some(build) = build else { return };
        let pay = unit.as_ref().and_then(|u| u.as_payloadc());
        if let (Some(pay), Some(unit)) = (pay, unit.as_ref()) {
            if on_ground {
                if !std::ptr::eq(build.block().build_visibility.get(), crate::world::meta::build_visibility::BuildVisibility::hidden()) && build.can_pickup() && pay.can_pickup_build(&build) {
                    pay.pickup_build(&build);
                } else {
                    crate::gen_::Sounds::payloadPickup().at_pos_pitch(&**unit, Mathf::random_range(0.9, 1.1));
                    Fx::unit_pickup().at(build.x(), build.y());
                    build.tile().remove();
                }
            } else {
                let current = build.get_payload();
                if current.as_ref().is_some_and(|c| pay.can_pickup_payload(c)) {
                    if let Some(taken) = build.take_payload() {
                        crate::gen_::Sounds::payloadPickup().at_pos_pitch(&**unit, Mathf::random_range(0.9, 1.1));
                        pay.add_payload(taken);
                        Fx::unit_pickup().at(build.x(), build.y());
                    }
                }
            }
        } else if on_ground {
            if let Some(unit) = &unit {
                crate::gen_::Sounds::payloadPickup().at_pos_pitch(&**unit, Mathf::random_range(0.9, 1.1));
            }
            Fx::unit_pickup().at(build.x(), build.y());
            build.tile().remove();
        }
    }

    /// `requestDropPayload(Player player, float x, float y)`
    #[remote(targets = both, called = server, packet = "RequestDropPayloadCallPacket")]
    pub fn request_drop_payload(player: Option<Rc<dyn Playerc>>, x: f32, y: f32) {
        let Some(player) = player else { return };
        if Vars::net().client() || player.dead() {
            return;
        }

        let unit = player.unit_ref().expect("unit");
        let Some(pay) = unit.as_payloadc() else { return };

        if pay.payloads().is_empty() {
            return;
        }

        if Vars::net().server()
            && !Vars::net_server_admins().allow_action_tile(Some(&player), ActionType::dropPayload, unit.tile_on(), &mut |action| action.payload = pay.payloads().last().cloned())
        {
            validate(Some(&player), "Player cannot drop a payload.");
        }

        // apply margin of error
        let mut v = Vec2::new(x, y);
        {
            use arc_core::math::geom::vector::Vector;
            v.sub_xy(unit.x(), unit.y()).limit(Vars::tilesize as f32 * 4.0);
        }
        v.add_xy(unit.x(), unit.y());

        Call::payload_dropped(Some(unit.clone()), v.x, v.y);
    }

    /// `payloadDropped(Unit unit, float x, float y)`
    #[remote(called = server, targets = server, packet = "PayloadDroppedCallPacket")]
    pub fn payload_dropped(unit: Option<Rc<dyn Unitc>>, x: f32, y: f32) {
        let Some(unit) = unit else { return };
        if let Some(pay) = unit.as_payloadc() {
            let (prevx, prevy) = (unit.x(), unit.y());
            unit.set(x, y);
            pay.drop_last_payload();
            unit.set(prevx, prevy);
        }
    }

    /// `unitEnteredPayload(Unit unit, Building build)`
    #[remote(called = server, packet = "UnitEnteredPayloadCallPacket")]
    pub fn unit_entered_payload(unit: Option<Rc<dyn Unitc>>, build: Option<Rc<dyn Buildingc>>) {
        let (Some(unit), Some(build)) = (unit, build) else { return };
        if !std::ptr::eq(unit.team(), build.team()) {
            return;
        }

        unit.remove();

        // reset the enter command
        {
            let controller = unit.controller();
            if let Some(ai) = controller.controller_any().downcast_ref::<CommandAI>() {
                if ai.command.get().is_some_and(|c| std::ptr::eq(c, UnitCommand::enter_payload_command())) {
                    ai.clear_commands();
                    ai.command.set(Some(UnitCommand::move_command()));
                }
            }
        }

        // clear removed state of unit so it can be synced
        if Vars::net().client() {
            if let Some(client) = Vars::net_client_opt() {
                client.clear_removed_entity(unit.id());
            }
        }

        let unit_pay: Rc<dyn crate::world::blocks::payloads::payload::Payload> = Rc::new(crate::world::blocks::payloads::unit_payload::UnitPayload::new(unit.clone()));

        if build.accept_payload(&build, &unit_pay) {
            Fx::unit_drop().at(build.x(), build.y());
            build.handle_payload(&build, &unit_pay);
        }
    }

    /// `dropItem(Player player, float angle)`
    #[remote(targets = client, called = server, packet = "DropItemCallPacket")]
    pub fn drop_item(player: Option<Rc<dyn Playerc>>, angle: f32) {
        let Some(player) = player else { return };
        let Some(unit) = player.unit_ref() else { return };

        if Vars::net().server() && unit.stack().amount <= 0 {
            validate(Some(&player), "Player cannot drop an item.");
        }

        Fx::drop_item().at_full(unit.x(), unit.y(), angle, arc_core::graphics::color::Color::white, Some(entity_data_item(unit.item())));
        unit.clear_item();
    }

    /// `rotateBlock(Player player, Building build, boolean direction)`
    #[remote(targets = both, called = server, forward, unreliable, packet = "RotateBlockCallPacket")]
    pub fn rotate_block(player: Option<Rc<dyn Playerc>>, build: Option<Rc<dyn Buildingc>>, direction: bool) {
        let Some(build) = build else { return };

        if Vars::net().server()
            && (!Units::can_interact(player.as_deref(), Some(&*build))
                || !Vars::net_server_admins().allow_action_tile(player.as_ref(), ActionType::rotate, Some(build.tile()), &mut |action| {
                    action.rotation = Mathf::mod_int(build.rotation() + Mathf::sign_bool(direction), 4)
                }))
        {
            validate(player.as_ref(), "Player cannot rotate a block.");
        }

        if let Some(p) = &player {
            update_last_access(&*build, p);
        }
        let previous = build.rotation();
        build.set_rotation(Mathf::mod_int(build.rotation() + Mathf::sign_bool(direction), 4));
        build.update_proximity();
        build.no_sleep();
        Fx::rotate_block().at_rot_data(build.x(), build.y(), build.block().size.get() as f32, None);
        if !Vars::headless() {
            crate::gen_::Sounds::blockRotate().at_pos_pitch(&*build, 1.0 + Mathf::range(0.1));
        }
        Events::fire(&BuildRotateEvent { build: build.clone(), unit: player.as_ref().and_then(|p| p.unit_ref()), previous });
    }

    /// `tileConfig(Player player, Building build, Object value)`
    #[remote(targets = both, called = both, forward, packet = "TileConfigCallPacket")]
    pub fn tile_config(player: Option<Rc<dyn Playerc>>, build: Option<Rc<dyn Buildingc>>, value: Option<JObj>) {
        if build.is_none() && Vars::net().server() {
            validate(player.as_ref(), "building is null");
        }
        let Some(build) = build else { return };

        if Vars::net().server()
            && (!Units::can_interact(player.as_deref(), Some(&*build))
                || !Vars::net_server_admins().allow_action_tile(player.as_ref(), ActionType::configure, Some(build.tile()), &mut |action| action.config = value.clone()))
        {
            let player = player.as_ref().expect("NullPointerException: player");
            if let Some(con) = player.con().clone() {
                // undo the config on the client
                let packet = crate::gen_::call::TileConfigCallPacket::with_values(Some(player.clone()), Some(build.clone()), build.config());
                con.send(std::sync::Arc::new(packet), true);
            }

            if !player.is_local() {
                validate(Some(player), "Player cannot configure a tile.");
            } else {
                return;
            }
        }
        if let Some(p) = &player {
            update_last_access(&*build, p);
        }
        build.configured(player.as_ref().filter(|p| !p.dead()).and_then(|p| p.unit_ref()).as_ref(), value.as_ref());
        Events::fire(&ConfigEvent { tile: build, player, value });
    }

    /// only useful for servers or local mods, and is not replicated across clients
    /// uses unreliable packets due to high frequency
    /// `tileTap(Player player, Tile tile)`
    #[remote(targets = both, called = both, unreliable, packet = "TileTapCallPacket")]
    pub fn tile_tap(player: Option<Rc<dyn Playerc>>, tile: Option<Rc<Tile>>) {
        let Some(tile) = tile else { return };

        Events::fire(&TapEvent { player, tile });
    }

    /// `buildingControlSelect(Player player, Building build)`
    #[remote(targets = both, called = server, packet = "BuildingControlSelectCallPacket")]
    pub fn building_control_select(player: Option<Rc<dyn Playerc>>, build: Option<Rc<dyn Buildingc>>) {
        let (Some(player), Some(build)) = (player, build) else { return };
        if player.dead() {
            return;
        }

        // make sure player is allowed to control the building
        if Vars::net().server() {
            let best = crate::entities::comp::player_comp::PlayerComp::best_core(&*player);
            let not_best = best.as_ref().is_none_or(|b| !Rc::ptr_eq(b, &build));
            if (!Vars::state().rules.possession_allowed && not_best)
                || !Vars::net_server_admins().allow_action(Some(&player), ActionType::buildSelect, &mut |action| action.tile = Some(build.tile()))
            {
                validate(Some(&player), "Player cannot control a building.");
            }
        }

        let unit = player.unit_ref().expect("unit");
        if std::ptr::eq(player.team(), build.team()) && build.can_control_select(&unit) {
            Call::unit_building_control_select(Some(unit.clone()), Some(build.clone()));

            if !unit.dead() && unit.spawned_by_core() && !unit.is_player() {
                Call::unit_despawn(Some(unit));
            }
        }
    }

    /// `unitBuildingControlSelect(Unit unit, Building build)`
    #[remote(called = server, packet = "UnitBuildingControlSelectCallPacket")]
    pub fn unit_building_control_select(unit: Option<Rc<dyn Unitc>>, build: Option<Rc<dyn Buildingc>>) {
        let Some(unit) = unit else { return };
        if unit.dead() {
            return;
        }
        let Some(build) = build else { panic!("NullPointerException: build") };

        // client skips checks to prevent ghost units
        if std::ptr::eq(unit.team(), build.team()) && (Vars::net().client() || build.can_control_select(&unit)) {
            build.on_control_select(&unit);
        }
    }

    /// `unitControl(Player player, Unit unit)`
    #[remote(targets = both, called = both, forward, packet = "UnitControlCallPacket")]
    pub fn unit_control(player: Option<Rc<dyn Playerc>>, unit: Option<Rc<dyn Unitc>>) {
        let Some(player) = player else { return };

        // make sure player is allowed to control the unit
        if Vars::net().server() && (!Vars::state().rules.possession_allowed || !Vars::net_server_admins().allow_action(Some(&player), ActionType::control, &mut |action| action.unit = unit.clone())) {
            validate(Some(&player), "Player cannot control a unit.");
        }

        match &unit {
            // just clear the unit (is this used?)
            None => player.clear_unit(),
            // make sure it's AI controlled, so players can't overwrite each other
            Some(u) if u.is_ai() && std::ptr::eq(u.team(), player.team()) && !u.dead() && u.player_controllable() => {
                if Vars::net().client() && player.is_local() {
                    player.set_just_switch_from(player.unit_ref());
                    player.set_just_switch_to(Some(u.clone()));
                }

                // TODO range check for docking?
                let before = player.unit_ref();

                crate::entities::comp::player_comp::PlayerComp::set_unit(&*player, Some(u.clone()));

                if let Some(before) = before {
                    if before.spawned_by_core() {
                        u.set_docked_type(Some(before.type_()));
                    } else if before.docked_type().is_some_and(|d| d.core_unit_dock.get()) {
                        // direct dock transfer???
                        u.set_docked_type(before.docked_type());
                    }

                    if before.spawned_by_core() && !before.is_player() {
                        Call::unit_despawn(Some(before));
                    }
                }

                // (where the unit is when the effect starts)
                let uc = u.clone();
                Time::run(Fx::unit_spirit().lifetime.get(), move || Fx::unit_control().at_full(uc.x(), uc.y(), 0.0, arc_core::graphics::color::Color::white, Some(entity_data(uc.rc_entityc().expect("Entityc")))));
                if !player.dead() {
                    Fx::unit_spirit().at_full(player.x(), player.y(), 0.0, arc_core::graphics::color::Color::white, Some(entity_data(u.rc_entityc().expect("Entityc"))));
                }
            }
            Some(_) => {
                if Vars::net().server() {
                    // reject forwarding the packet if the unit was dead, AI or team
                    validate(Some(&player), "Player attempted to control invalid unit.");
                }
            }
        }

        Events::fire(&UnitControlEvent { player, unit });
    }

    /// `unitClear(Player player)`
    #[remote(targets = both, called = server, forward, packet = "UnitClearCallPacket")]
    pub fn unit_clear(player: Option<Rc<dyn Playerc>>) {
        let Some(player) = player else { return };

        // make sure player is allowed to control the building
        if Vars::net().server() && !Vars::net_server_admins().allow_action(Some(&player), ActionType::respawn, &mut |_| {}) {
            validate(Some(&player), "Player cannot respawn.");
        }

        if !player.dead() && !player.unit_ref().expect("unit").spawned_by_core() {
            let unit = player.unit_ref().expect("unit");
            let mut docked = unit.docked_type();

            // get best core unit type as approximation
            if docked.is_none() {
                if let Some(closest) = crate::entities::comp::player_comp::PlayerComp::best_core(&*player) {
                    docked = (closest.block() as &dyn crate::ctype::content::ContentT)
                        .find_class::<crate::world::blocks::storage::core_block::CoreBlock>()
                        .and_then(|c| c.unit_type.get());
                }
            }

            // respawn if necessary
            if let Some(docked) = docked.filter(|d| d.core_unit_dock.get()) {
                // TODO animation, etc
                Fx::spawn().at(player.x(), player.y());

                if !Vars::net().client() {
                    let new_unit = docked.create(player.team());
                    new_unit.set(unit.x(), unit.y());
                    // translate backwards so it doesn't spawn stuck in the unit
                    if unit.is_flying() && new_unit.type_().flying.get() {
                        let mut v = Vec2::default();
                        v.trns(unit.rotation() + 180.0, unit.hit_size() / 2.0 + new_unit.hit_size() / 2.0);
                        new_unit.set(new_unit.x() + v.x, new_unit.y() + v.y);
                    }
                    new_unit.set_rotation(unit.rotation());
                    // unit.impulse(0f, -3f);
                    // TODO should there be an impulse?
                    let controller: Rc<dyn crate::entities::units::unit_controller::UnitController> = player.rc_playerc().expect("Playerc");
                    new_unit.set_controller(controller);
                    new_unit.set_spawned_by_core(true);
                    new_unit.add();
                }

                // skip standard respawn code
                return;
            }
        }
        // should only get to this code if docking failed or this isn't a docking unit

        // problem: this gets called on both ends. it shouldn't be.
        Fx::spawn().at(player.x(), player.y());
        player.clear_unit();
        crate::entities::comp::player_comp::PlayerComp::check_spawn(&*player);
        player.set_death_timer(crate::entities::comp::player_comp::PlayerComp::deathDelay + 1.0); // for instant respawn
    }

    /// `removeQueueBlock(int x, int y, boolean breaking)`
    #[remote(variants = one, packet = "RemoveQueueBlockCallPacket")]
    pub fn remove_queue_block(x: i32, y: i32, breaking: bool) {
        let Some(player) = Vars::player_opt() else { return };
        if !player.dead() {
            if let Some(u) = player.unit_ref() {
                u.remove_build(x, y, breaking);
            }
        }
    }
}

/// An item as effect data.
fn entity_data_item(item: &'static Item) -> arc_core::rt::java::AnyObj {
    Rc::new(item)
}

thread_local! {
    /// `Vars.control.input.block`: the block currently selected for placement by the local input handler (there is only one at a time).
    static INPUT_BLOCK: std::cell::Cell<Option<&'static dyn crate::world::block::BlockT>> = const { std::cell::Cell::new(None) };
}

impl InputHandler {
    /// `control.input.block`
    pub fn block() -> Option<&'static dyn crate::world::block::BlockT> {
        INPUT_BLOCK.with(|b| b.get())
    }

    /// `control.input.block = block`
    pub fn set_block(block: Option<&'static dyn crate::world::block::BlockT>) {
        INPUT_BLOCK.with(|b| b.set(block));
    }
}

/// `InputHandler.QueryEachable`: in the interest of preserving compatibility, this implementation replaces Eachable with
/// its own methods, and requires blocks to cast it to use it properly (`Eachable::as_any`). It's a massive hack.
/// (`extra_tree` is the second tree that the anonymous subclass of `createPlanLists` searches: `selectPlanTree`.)
pub struct QueryEachable {
    tree: Option<PlanTree>,
    fallback: Vec<Plans>,
    extra_tree: Option<PlanTree>,
}

impl QueryEachable {
    /// `QueryEachable(QuadTree<BuildPlan> tree, Seq<BuildPlan>... fallback)`
    pub fn new(tree: Option<PlanTree>, fallback: Vec<Plans>) -> QueryEachable {
        QueryEachable { tree, fallback, extra_tree: None }
    }

    /// `new QueryEachable(tree, fallback){ find(...) also searches extra_tree }`
    pub fn with_extra_tree(tree: Option<PlanTree>, fallback: Vec<Plans>, extra_tree: Option<PlanTree>) -> QueryEachable {
        QueryEachable { tree, fallback, extra_tree }
    }

    /// `new QueryEachable(tree)`
    pub fn of_tree(tree: PlanTree) -> QueryEachable {
        QueryEachable { tree: Some(tree), fallback: Vec::new(), extra_tree: None }
    }

    /// `find(int x, int y, Boolf<BuildPlan> check)`
    pub fn find(&self, x: i32, y: i32, check: &mut dyn FnMut(&Rc<crate::entities::units::build_plan::BuildPlan>) -> bool) -> Option<Rc<crate::entities::units::build_plan::BuildPlan>> {
        self.find_size(x, y, 1, check)
    }

    /// `find(int x, int y, int size, Boolf<BuildPlan> check)`
    pub fn find_size(&self, x: i32, y: i32, size: i32, check: &mut dyn FnMut(&Rc<crate::entities::units::build_plan::BuildPlan>) -> bool) -> Option<Rc<crate::entities::units::build_plan::BuildPlan>> {
        let ts = Vars::tilesize as f32;
        let area = |t: &PlanTree, check: &mut dyn FnMut(&Rc<crate::entities::units::build_plan::BuildPlan>) -> bool| {
            t.borrow().find(x as f32 * ts - ts / 2.0 * size as f32, y as f32 * ts - ts / 2.0 * size as f32, size as f32 * ts, size as f32 * ts, check).cloned()
        };
        if let Some(tree) = &self.tree {
            if let Some(plan) = area(tree, check) {
                return Some(plan);
            }
        }
        for fallback in &self.fallback {
            if let Some(result) = fallback.borrow().iter().find(|p| check(p)) {
                return Some(result.clone());
            }
        }
        if let Some(extra) = &self.extra_tree {
            return area(extra, check);
        }
        None
    }
}

impl arc_core::util::eachable::Eachable<Rc<crate::entities::units::build_plan::BuildPlan>> for QueryEachable {
    fn each(&self, _cons: &mut dyn FnMut(&Rc<crate::entities::units::build_plan::BuildPlan>)) {
        // you're not supposed to use this method anymore
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
}

impl InputHandler {
    /// Used for dropping items.
    pub fn player_select_range() -> f32 {
        if Vars::mobile() { 17.0 } else { 11.0 }
    }
    /// Maximum line length.
    pub const maxLength: i32 = 100;
    pub const unitSelectRadScl: f32 = 1.0;

    pub const VT: InputHandlerVt = InputHandlerVt {
        update: Self::update_base,
        update_state: Self::update_state_base,
        reset: Self::reset_base,
        multi_unit_select: |_| false,
        is_breaking: |_| false,
        on_configurable: |_| false,
        schem_origin_x: |s| s.raw_tile_x(),
        schem_origin_y: |s| s.raw_tile_y(),
        get_mouse_x: |_| arc_core::core::Core::input().mouse_x() as f32,
        get_mouse_y: |_| arc_core::core::Core::input().mouse_y() as f32,
        draw_bottom: |_| {},
        draw_top: |_| {},
        draw_over_select: |_| {},
        use_schematic: |_, _, _| {},
        selected_block: |s| s.is_placing(),
        pan_camera: |s, position| {
            if !s.locked() {
                arc_core::core::Core::camera().position.set_xy(position.x, position.y);
            }
        },
        build_ui: |_, _| {},
        build_placement_ui: |_, _| {},
        is_placing: Self::is_placing_base,
        is_rebuild_selecting: Self::is_rebuild_selecting_base,
        get_synced_plans: Self::get_synced_plans_base,
        draw_plan: Self::draw_plan_base,
    };

    /// The `controlGroupBindings`
    pub fn control_group_bindings() -> [Rc<arc_core::input::key_bind::KeyBind>; 10] {
        use crate::input::binding::Binding;
        [Binding::block_select01(), Binding::block_select02(), Binding::block_select03(), Binding::block_select04(), Binding::block_select05(), Binding::block_select06(), Binding::block_select07(), Binding::block_select08(), Binding::block_select09(), Binding::block_select10()]
    }

    /// A quad tree of build plans (`BuildPlan implements QuadTreeObject`).
    fn plan_tree(bounds: arc_core::math::geom::rect::Rect) -> arc_core::math::geom::quad_tree::QuadTree<Rc<crate::entities::units::build_plan::BuildPlan>> {
        arc_core::math::geom::quad_tree::QuadTree::with_hitbox(bounds, Rc::new(|p: &Rc<crate::entities::units::build_plan::BuildPlan>, out: &mut arc_core::math::geom::rect::Rect| {
            arc_core::math::geom::quad_tree::QuadTreeObject::hitbox(&**p, out);
        }))
    }

    /// `InputHandler()` (the part before the subclass constructor; the event listeners are installed by [`InputHandler::install`])
    pub fn new() -> InputHandler {
        let bounds = || arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
        let player_plan_tree: PlanTree = Rc::new(RefCell::new(Self::plan_tree(bounds())));
        let select_plan_tree: PlanTree = Rc::new(RefCell::new(Self::plan_tree(bounds())));
        let line_plans: Plans = Rc::new(RefCell::new(Vec::new()));
        let select_plans: Plans = Rc::new(RefCell::new(Vec::new()));
        // `createPlanLists()`
        let all_plans = Rc::new(QueryEachable::with_extra_tree(Some(player_plan_tree.clone()), vec![line_plans.clone()], Some(select_plan_tree.clone())));
        let all_select_lines = Rc::new(QueryEachable::new(None, vec![select_plans.clone(), line_plans.clone()]));
        let all_render_plans_config = Rc::new(QueryEachable::new(Some(player_plan_tree.clone()), vec![select_plans.clone()]));
        InputHandler {
            vt: std::cell::Cell::new(&Self::VT),
            sub: RefCell::new(None),
            detector: RefCell::new(None),
            processor: RefCell::new(None),
            logic_cutscene: std::cell::Cell::new(false),
            logic_hide_hud: std::cell::Cell::new(false),
            logic_cam_pan: RefCell::new(Vec2::new(0.0, 0.0)),
            logic_cam_speed: std::cell::Cell::new(0.1),
            logic_cutscene_zoom: std::cell::Cell::new(-1.0),
            input_locks: RefCell::new(vec![
                Rc::new(|| Vars::renderer().is_cutscene()),
                // `logicCutscene` is read through the instance (see `locked()`)
            ]),
            control_interval: RefCell::new(arc_core::util::interval::Interval::new()),
            override_line_rotation: std::cell::Cell::new(false),
            rotation: std::cell::Cell::new(1),
            dropping_item: std::cell::Cell::new(false),
            item_deposit_cooldown: std::cell::Cell::new(0.0),
            is_building: std::cell::Cell::new(true),
            build_was_auto_paused: std::cell::Cell::new(false),
            was_shooting: std::cell::Cell::new(false),
            controlled_type: std::cell::Cell::new(None),
            recent_respawn_timer: std::cell::Cell::new(0.0),
            last_schematic: RefCell::new(None),
            line: RefCell::new(PlaceLine::default()),
            bplan: Rc::new(crate::entities::units::build_plan::BuildPlan::new_empty()),
            line_plans,
            select_plans,
            last_plans: RefCell::new(std::collections::VecDeque::new()),
            last_unit: RefCell::new(None),
            spectating: RefCell::new(None),
            selected_units: RefCell::new(Vec::new()),
            command_buildings: RefCell::new(Vec::new()),
            command_mode: std::cell::Cell::new(false),
            command_rect: std::cell::Cell::new(false),
            tapped_one: std::cell::Cell::new(false),
            command_rect_x: std::cell::Cell::new(0.0),
            command_rect_y: std::cell::Cell::new(0.0),
            control_groups: RefCell::new((0..10).map(|_| None).collect()),
            plans_out: RefCell::new(Vec::new()),
            inv: crate::ui::fragments::block_inventory_fragment::BlockInventoryFragment::new(),
            config: crate::ui::fragments::block_config_fragment::BlockConfigFragment::new(),
            plan_config: crate::ui::fragments::plan_config_fragment::PlanConfigFragment::new(),
            group: {
                let g = arc_core::scene::ui::layout::widget_group::WidgetGroup::create(vec![]);
                arc_core::scene::element::ElementExt::set_touchable(&*g, arc_core::scene::event::touchable::Touchable::childrenOnly);
                g
            },
            ui_group: RefCell::new(None),
            player_plan_tree,
            select_plan_tree,
            all_plans,
            all_select_lines,
            all_render_plans_config,
        }
    }

    /// Wraps the instance and installs the event listeners of the Java constructor.
    pub fn install(this: Rc<InputHandler>) -> Rc<InputHandler> {
        let w = Rc::downgrade(&this);
        std::mem::forget(Events::on(|e: &crate::game::event_type::UnitDestroyEvent| {
            {
                let u = &e.unit;
                if u.is_player() && crate::gen_::Entityc::is_local(&**u) && u.type_().weapons.borrow().iter().any(|w| w.weapon().bullet.get().is_some_and(|b| b.bullet_type().kill_shooter.get())) {
                    Vars::player().set_shooting(false);
                }
            }
        }));
        let w1 = w.clone();
        std::mem::forget(Events::on(move |_: &crate::game::event_type::WorldLoadEvent| {
            if let Some(i) = w1.upgrade() {
                i.init_quadtrees();
            }
        }));
        let w2 = w;
        std::mem::forget(Events::on(move |_: &crate::game::event_type::ResetEvent| {
            if let Some(i) = w2.upgrade() {
                (i.vt.get().reset)(&i);
            }
        }));
        this
    }

    /// `initQuadtrees()`
    pub fn init_quadtrees(&self) {
        let world = Vars::world();
        let bounds = || arc_core::math::geom::rect::Rect::new(0.0, 0.0, world.unit_width() as f32, world.unit_height() as f32);
        *self.player_plan_tree.borrow_mut() = Self::plan_tree(bounds());
        *self.select_plan_tree.borrow_mut() = Self::plan_tree(bounds());
    }

    /// `updateSelectQuadtree()`
    pub fn update_select_quadtree(&self) {
        let mut seq = arc_core::struct_::seq::Seq::new();
        for p in self.select_plans.borrow().iter() {
            seq.add(p.clone());
        }
        self.select_plan_tree.borrow_mut().fill(&seq);
    }

    /// Adds an input lock; if this function returns true, input is locked. Used for mod 'cutscenes' or custom camera panning.
    /// `addLock(Boolp lock)`
    pub fn add_lock(&self, lock: Rc<dyn Fn() -> bool>) {
        self.input_locks.borrow_mut().push(lock);
    }

    /// @return whether most input is locked, for 'cutscenes'
    /// `locked()`
    pub fn locked(&self) -> bool {
        self.logic_cutscene.get() || self.input_locks.borrow().iter().any(|l| l())
    }

    /// `showSchematicSave()`
    pub fn show_schematic_save(&self) {
        let Some(last) = self.last_schematic.borrow().clone() else { return };

        Vars::ui().show_text_input_len("@schematic.add", "@name", 1000, "", Rc::new(move |text: String| {
            let replacement = Vars::schematics().all().into_iter().find(|s| s.name() == text);
            if let Some(replacement) = replacement {
                let last = last.clone();
                Vars::ui().show_confirm("@confirm", "@schematic.replace", Rc::new(move || {
                    let new = Vars::schematics().overwrite(&replacement, last.copy_data());
                    Vars::ui().show_info_fade("@schematic.saved");
                    if let Some(d) = Vars::ui().schematics.borrow().as_ref() {
                        d.show_info(&new);
                    }
                }));
            } else {
                let mut copy = last.copy_data();
                copy.tags.put("name".to_string(), text);
                copy.tags.put("description".to_string(), String::new());
                let added = Vars::schematics().add(copy);
                Vars::ui().show_info_fade("@schematic.saved");
                if let Some(d) = Vars::ui().schematics.borrow().as_ref() {
                    d.show_info(&added);
                }
                Events::fire(&crate::game::event_type::SchematicCreateEvent { schematic: added });
            }
        }));
    }

    /// `isUsingSchematic()`
    pub fn is_using_schematic(&self) -> bool {
        !self.select_plans.borrow().is_empty()
    }

    /// `spectate(Unit unit)`
    pub fn spectate(&self, unit: Rc<dyn Unitc>) {
        arc_core::core::Core::camera().position.set_xy(crate::gen_::Posc::x(&*unit), crate::gen_::Posc::y(&*unit));
        *self.spectating.borrow_mut() = Some(unit);
    }

    /// `reset()`
    pub fn reset_base(this: &Rc<InputHandler>) {
        this.logic_cutscene.set(false);
        this.logic_hide_hud.set(false);
        this.command_buildings.borrow_mut().clear();
        this.selected_units.borrow_mut().clear();
        this.item_deposit_cooldown.set(0.0);
        this.control_groups.borrow_mut().iter_mut().for_each(|g| *g = None);
        *this.last_unit.borrow_mut() = None;
        this.last_plans.borrow_mut().clear();
        let p = Vars::player();
        p.set_shooting(false);
        p.set_ping_time(0.0);
    }

    /// `getSyncedPlans(Seq<BuildPlan> out)`
    pub fn get_synced_plans(&self, out: &mut Vec<Rc<crate::entities::units::build_plan::BuildPlan>>) {
        (self.vt.get().get_synced_plans)(self, out)
    }

    /// `getSyncedPlans(Seq<BuildPlan> out)` of `InputHandler` (`super`)
    pub fn get_synced_plans_base(&self, out: &mut Vec<Rc<crate::entities::units::build_plan::BuildPlan>>) {
        for plan in self.last_plans.borrow().iter() {
            if !plan.breaking.get() {
                out.push(plan.clone());
            }
        }
    }

    /// `update()`
    pub fn update_base(this: &Rc<InputHandler>) {
        let player = Vars::player();
        let delta = Time::get().delta;

        if this.spectating.borrow().as_ref().is_some_and(|s| !s.is_valid() || !std::ptr::eq(s.team(), player.team())) {
            *this.spectating.borrow_mut() = None;
        }

        if this.logic_cutscene.get() && !Vars::renderer().is_cutscene() {
            let pan = *this.logic_cam_pan.borrow();
            arc_core::core::Core::camera().position.lerp_delta(&pan, this.logic_cam_speed.get());
        } else {
            this.logic_cutscene_zoom.set(-1.0);
        }

        this.item_deposit_cooldown.set(this.item_deposit_cooldown.get() - delta / 60.0);

        {
            let pt = player.team();
            arc_core::rt::java::remove_all_unordered(&mut this.command_buildings.borrow_mut(), |b| !b.is_valid() || !b.is_commandable() || !std::ptr::eq(b.team(), pt));
        }

        if !this.command_mode.get() {
            this.command_rect.set(false);
        }

        if player.is_builder() {
            let unit = player.unit().expect("unit");
            {
                let mut player_plans = unit.plans();
                let lu_differs = !this.last_unit.borrow().as_ref().is_some_and(|l| Rc::ptr_eq(l, &unit));
                if lu_differs && player_plans.len() <= 1 {
                    for plan in this.last_plans.borrow().iter() {
                        player_plans.push_back(plan.clone());
                    }
                }
                let mut last = this.last_plans.borrow_mut();
                if last.len() != player_plans.len() || (!last.is_empty() && !player_plans.is_empty() && !Rc::ptr_eq(last.front().unwrap(), player_plans.front().unwrap())) {
                    last.clear();
                    for plan in player_plans.iter() {
                        last.push_back(plan.clone());
                    }
                }
            }
        }

        *this.last_unit.borrow_mut() = player.unit();

        this.player_plan_tree.borrow_mut().clear();
        if !player.dead() {
            let u = player.unit().expect("unit");
            let mut tree = this.player_plan_tree.borrow_mut();
            for plan in u.plans().iter() {
                tree.insert(plan.clone());
            }
        }

        if let Some(ui) = Vars::ui_opt() {
            if let Some(c) = ui.chatfrag.borrow().as_ref() {
                player.set_typing(c.shown());
            }
        }

        if player.dead() {
            this.dropping_item.set(false);
        }

        if player.is_builder() {
            player.unit().expect("unit").set_update_building(this.is_building.get());
        }

        // you don't want selected blocks while locked, looks weird
        if this.locked() {
            Self::set_block(None);
        }

        player.set_selected_block(Self::block());
        player.set_selected_rotation(this.rotation.get());

        this.was_shooting.set(player.shooting());

        // only reset the controlled type and control a unit after the timer runs out
        // essentially, this means the client waits for ~1 second after controlling something before trying to control something else automatically
        if !player.dead() {
            this.recent_respawn_timer.set(this.recent_respawn_timer.get() - delta / 70.0);
            let unit = player.unit().expect("unit");
            if this.recent_respawn_timer.get() <= 0.0 && !player.just_switch_from().is_some_and(|j| Rc::ptr_eq(&j, &unit)) {
                this.controlled_type.set(Some(unit.type_()));
            }
        }

        if let Some(ct) = this.controlled_type.get() {
            if player.dead() && ct.unit_type().player_controllable.get() {
                let (px, py) = (player.x(), player.y());
                let unit = Units::closest_no_range(player.team(), px, py, |u| {
                    !u.is_player() && std::ptr::addr_eq(u.type_() as *const dyn crate::type_::unit_type::UnitTypeT, ct as *const dyn crate::type_::unit_type::UnitTypeT) && u.player_controllable() && !u.dead()
                });

                if let Some(unit) = unit {
                    // only trying controlling once a second to prevent packet spam
                    if !Vars::net().client() || this.control_interval.borrow_mut().get_id(0, 70.0) {
                        this.recent_respawn_timer.set(1.0);
                        Call::unit_control(Some(player.clone()), Some(unit));
                    }
                }
            }
        }
    }

    /// `checkUnit()`
    pub fn check_unit(&self) {
        let player = Vars::player();
        let Some(ct) = self.controlled_type.get() else { return };
        if !ct.unit_type().player_controllable.get() {
            return;
        }
        let (px, py) = (player.x(), player.y());
        let mut unit = Units::closest_no_range(player.team(), px, py, |u| {
            !u.is_player() && std::ptr::addr_eq(u.type_() as *const dyn crate::type_::unit_type::UnitTypeT, ct as *const dyn crate::type_::unit_type::UnitTypeT) && !u.dead()
        });
        if unit.is_none() && std::ptr::addr_eq(ct as *const dyn crate::type_::unit_type::UnitTypeT, crate::content::unit_types::UnitTypes::block() as *const _) {
            unit = Vars::world().build_world(px, py).and_then(|b| b.as_control_block().filter(|c| c.can_control()).map(|c| c.unit()));
        }

        if let Some(unit) = unit {
            if Vars::net().client() {
                Call::unit_control(Some(player.clone()), Some(unit));
            } else {
                { let controller: Rc<dyn crate::entities::units::unit_controller::UnitController> = player.rc_playerc().expect("Playerc"); unit.set_controller(controller); }
            }
        }
    }

    /// `updateState()`
    pub fn update_state_base(this: &Rc<InputHandler>) {
        if Vars::state().is_menu() {
            this.controlled_type.set(None);
            this.logic_cutscene.set(false);
            this.config.force_hide();
            this.command_mode.set(false);
            this.command_rect.set(false);
        }
    }

    /// `rawTileX()`
    pub fn raw_tile_x(&self) -> i32 {
        crate::core::world::World::to_tile(arc_core::core::Core::input().mouse_world().x)
    }

    /// `rawTileY()`
    pub fn raw_tile_y(&self) -> i32 {
        crate::core::world::World::to_tile(arc_core::core::Core::input().mouse_world().y)
    }

    /// `tileX(float cursorX)`
    pub fn tile_x(&self, cursor_x: f32) -> i32 {
        let mut vec = arc_core::core::Core::input().mouse_world_xy(cursor_x, 0.0);
        if self.selected_block() {
            let off = Self::block().expect("block").block().offset.get();
            vec.sub_xy(off, off);
        }
        crate::core::world::World::to_tile(vec.x)
    }

    /// `tileY(float cursorY)`
    pub fn tile_y(&self, cursor_y: f32) -> i32 {
        let mut vec = arc_core::core::Core::input().mouse_world_xy(0.0, cursor_y);
        if self.selected_block() {
            let off = Self::block().expect("block").block().offset.get();
            vec.sub_xy(off, off);
        }
        crate::core::world::World::to_tile(vec.y)
    }

    /// Returns the tile at the specified MOUSE coordinates.
    /// `tileAt(float x, float y)`
    pub fn tile_at(&self, x: f32, y: f32) -> Option<Rc<Tile>> {
        Vars::world().tile(self.tile_x(x), self.tile_y(y))
    }

    /// Forces the camera to a position and enables panning on desktop.
    /// `panCamera(Vec2 position)`
    pub fn pan_camera(&self, position: &Vec2) {
        (self.vt.get().pan_camera)(self, position);
    }

    /// `selectedBlock()`
    pub fn selected_block(&self) -> bool {
        (self.vt.get().selected_block)(self)
    }

    /// `isPlacing()`
    pub fn is_placing(&self) -> bool {
        (self.vt.get().is_placing)(self)
    }

    /// `isPlacing()` of `InputHandler` (`super`)
    pub fn is_placing_base(&self) -> bool {
        Self::block().is_some()
    }

    /// `isBreaking()`
    pub fn is_breaking(&self) -> bool {
        (self.vt.get().is_breaking)(self)
    }

    /// `isRebuildSelecting()`
    pub fn is_rebuild_selecting(&self) -> bool {
        (self.vt.get().is_rebuild_selecting)(self)
    }

    /// `isRebuildSelecting()` of `InputHandler` (`super`)
    pub fn is_rebuild_selecting_base(&self) -> bool {
        arc_core::core::Core::input().key_down_bind(&crate::input::binding::Binding::rebuild_select())
    }

    /// `getMouseX()`
    pub fn get_mouse_x(&self) -> f32 {
        (self.vt.get().get_mouse_x)(self)
    }

    /// `getMouseY()`
    pub fn get_mouse_y(&self) -> f32 {
        (self.vt.get().get_mouse_y)(self)
    }

    /// `mouseAngle(float x, float y)`
    pub fn mouse_angle(&self, x: f32, y: f32) -> f32 {
        let mut v = arc_core::core::Core::input().mouse_world_xy(self.get_mouse_x(), self.get_mouse_y());
        v.sub_xy(x, y);
        v.angle()
    }

    /// `multiUnitSelect()`
    pub fn multi_unit_select(&self) -> bool {
        (self.vt.get().multi_unit_select)(self)
    }

    /// `canShoot()`
    pub fn can_shoot(&self) -> bool {
        let player = Vars::player();
        let unit = player.unit().expect("unit");
        Self::block().is_none()
            && !(self.vt.get().on_configurable)(self)
            && !self.is_dropping_item()
            && !unit.actively_building()
            && !(unit.as_mechc().is_some() && unit.is_flying())
            && !unit.mining()
            && !self.command_mode.get()
    }

    /// `isDroppingItem()`
    pub fn is_dropping_item(&self) -> bool {
        self.dropping_item.get()
    }

    /// `canDropItem()`
    pub fn can_drop_item(&self) -> bool {
        let i = arc_core::core::Core::input();
        self.dropping_item.get() && !self.can_tap_player(i.mouse_world_x(), i.mouse_world_y())
    }

    /// `tryDropItems(Building build, float x, float y)`
    pub fn try_drop_items(&self, build: Option<Rc<dyn Buildingc>>, x: f32, y: f32) {
        let player = Vars::player();
        if player.dead() {
            return;
        }
        let unit = player.unit().expect("unit");

        if !self.dropping_item.get() || unit.stack().amount <= 0 || self.can_tap_player(x, y) || Vars::state().is_paused() {
            self.dropping_item.set(false);
            return;
        }

        self.dropping_item.set(false);

        let stack = unit.stack().clone();

        if let Some(build) = build.filter(|b| b.accept_stack(stack.item, stack.amount, Some(&*unit as &dyn crate::gen_::Teamc)) > 0 && b.interactable(player.team()) && b.block().has_items.get() && unit.stack().amount > 0) {
            if build.allow_deposit() && self.can_deposit_item(&*build) {
                Call::transfer_inventory(Some(player.clone()), Some(build));
                self.item_deposit_cooldown.set(Vars::state().rules.item_deposit_cooldown);
            }
        } else {
            Call::drop_item(player.angle_to_xy(x, y));
        }
    }

    /// `canDepositItem(Building build)`
    pub fn can_deposit_item(&self, build: &dyn Buildingc) -> bool {
        // takes advantage of itemDepositCooldown being able to be negative, allows the cooldown to be different for each building
        let dc = build.block().deposit_cooldown.get();
        if dc >= 0.0 {
            return self.item_deposit_cooldown.get() - Vars::state().rules.item_deposit_cooldown <= -dc;
        }
        self.item_deposit_cooldown.get() <= 0.0
    }

    /// `tryTapPlayer(float x, float y)`
    pub fn try_tap_player(&self, x: f32, y: f32) -> bool {
        if self.can_tap_player(x, y) {
            self.dropping_item.set(true);
            return true;
        }
        false
    }

    /// `canTapPlayer(float x, float y)`
    pub fn can_tap_player(&self, x: f32, y: f32) -> bool {
        let player = Vars::player();
        player.within_xy(x, y, Self::player_select_range()) && !player.dead() && player.unit().expect("unit").stack().amount > 0 && Self::block().is_none()
    }

    /// `tryBeginMine(Tile tile)`
    pub fn try_begin_mine(&self, tile: &Rc<Tile>) -> bool {
        let player = Vars::player();
        if !player.dead() && self.can_mine(tile) {
            player.unit().expect("unit").set_mine_tile(Some(tile.clone()));
            return true;
        }
        false
    }

    /// `tryStopMine()`
    pub fn try_stop_mine(&self) -> bool {
        let player = Vars::player();
        if !player.dead() && player.unit().expect("unit").mining() {
            player.unit().expect("unit").set_mine_tile(None);
            return true;
        }
        false
    }

    /// `tryStopMine(Tile tile)`
    pub fn try_stop_mine_tile(&self, tile: &Rc<Tile>) -> bool {
        let player = Vars::player();
        if !player.dead() && player.unit().expect("unit").mine_tile().is_some_and(|t| Rc::ptr_eq(&t, tile)) {
            player.unit().expect("unit").set_mine_tile(None);
            return true;
        }
        false
    }

    /// `tryRepairDerelict(Tile selected)`
    pub fn try_repair_derelict(&self, selected: &Rc<Tile>) -> bool {
        if self.can_repair_derelict(Some(selected)) {
            let b = selected.build().expect("build");
            Vars::player().unit().expect("unit").add_build(Rc::new(crate::entities::units::build_plan::BuildPlan::new_config(b.tile_x(), b.tile_y(), b.rotation(), Some(selected.block()), b.config())));
            return true;
        }
        false
    }

    /// `canRepairDerelict(Tile tile)`
    pub fn can_repair_derelict(&self, tile: Option<&Rc<Tile>>) -> bool {
        let player = Vars::player();
        let Some(tile) = tile else { return false };
        let Some(b) = tile.build() else { return false };
        !player.dead()
            && !Vars::state().rules.editor
            && !std::ptr::eq(player.team(), crate::game::team::Team::derelict())
            && std::ptr::eq(b.team(), crate::game::team::Team::derelict())
            && crate::ctype::unlockable_content::UnlockableExt::unlocked_now_host(b.block())
            && crate::world::build_::Build::valid_place(tile.block(), player.team(), b.tile_x(), b.tile_y(), b.rotation())
    }

    /// `canMine(Tile tile)`
    pub fn can_mine(&self, tile: &Rc<Tile>) -> bool {
        let player = Vars::player();
        if arc_core::core::Core::scene().has_mouse() || player.dead() {
            return false;
        }
        let unit = player.unit().expect("unit");
        let doubletap = arc_core::core::Core::settings().get_bool("doubletapmine");
        unit.valid_mine(Some(tile))
            && unit.get_mine_result(Some(tile)).is_some_and(|it| unit.accepts_item(it))
            && !((!doubletap && tile.floor().player_unmineable.get()) && tile.overlay().item_drop.get().is_none())
            && !((!doubletap && tile.overlay().player_unmineable.get()) && tile.overlay().item_drop.get().is_some())
    }

    /// `validPlace(int x, int y, Block type, int rotation)`
    pub fn valid_place(&self, x: i32, y: i32, type_: &'static dyn crate::world::block::BlockT, rotation: i32) -> bool {
        self.valid_place_ignore(x, y, type_, rotation, None)
    }

    /// `validPlace(int x, int y, Block type, int rotation, BuildPlan ignore)`
    pub fn valid_place_ignore(&self, x: i32, y: i32, type_: &'static dyn crate::world::block::BlockT, rotation: i32, ignore: Option<&Rc<crate::entities::units::build_plan::BuildPlan>>) -> bool {
        self.valid_place_units(x, y, type_, rotation, ignore, false)
    }

    /// `validPlace(int x, int y, Block type, int rotation, BuildPlan ignore, boolean ignoreUnits)`
    pub fn valid_place_units(&self, x: i32, y: i32, type_: &'static dyn crate::world::block::BlockT, rotation: i32, ignore: Option<&Rc<crate::entities::units::build_plan::BuildPlan>>, ignore_units: bool) -> bool {
        use crate::world::build_::Build;
        let player = Vars::player();
        let ok = if ignore_units { Build::valid_place_ignore_units(type_, player.team(), x, y, rotation, true, true) } else { Build::valid_place(type_, player.team(), x, y, rotation) };
        if !ok {
            return false;
        }

        if player.is_builder() && !player.unit().expect("unit").plans().is_empty() {
            let ts = Vars::tilesize as f32;
            let off = type_.block().offset.get();
            let s = type_.block().size.get() as f32 * ts;
            let tree = self.player_plan_tree.borrow();
            return tree
                .find(x as f32 * ts + off - s / 2.0, y as f32 * ts + off - s / 2.0, s, s, &mut |plan| {
                    !ignore.is_some_and(|i| Rc::ptr_eq(i, plan)) && !plan.breaking.get() && !(plan.block.get().is_some_and(|pb| type_.can_replace(pb)) && plan.x.get() == x && plan.y.get() == y)
                })
                .is_none();
        }

        true
    }

    /// `validBreak(int x, int y)`
    pub fn valid_break(&self, x: i32, y: i32) -> bool {
        crate::world::build_::Build::valid_break(Vars::player().team(), x, y)
    }

    /// `tryBreakBlock(int x, int y)`
    pub fn try_break_block(&self, x: i32, y: i32) {
        if self.valid_break(x, y) {
            self.break_block(x, y);
        }
    }

    /// `breakBlock(int x, int y)`
    pub fn break_block(&self, x: i32, y: i32) {
        let player = Vars::player();
        if !player.is_builder() {
            return;
        }

        let Some(mut tile) = Vars::world().tile(x, y) else { return };
        if let Some(b) = tile.build() {
            tile = b.tile();
        }
        player.unit().expect("unit").add_build(Rc::new(crate::entities::units::build_plan::BuildPlan::new_remove(tile.x.get() as i32, tile.y.get() as i32)));
    }

    /// `planMatches(BuildPlan plan)`
    pub fn plan_matches(&self, plan: &crate::entities::units::build_plan::BuildPlan) -> bool {
        let tile = Vars::world().tile(plan.x.get(), plan.y.get());
        tile.is_some_and(|t| {
            t.build().is_some_and(|b| {
                b.find_class::<crate::world::blocks::construct_block::ConstructBuild>().is_some_and(|c| {
                    plan.block.get().is_some_and(|pb| std::ptr::addr_eq(c.current.get() as *const dyn crate::world::block::BlockT, pb as *const dyn crate::world::block::BlockT))
                })
            })
        })
    }

    /// `rebuildArea(int x1, int y1, int x2, int y2)`
    pub fn rebuild_area(&self, x1: i32, y1: i32, x2: i32, y2: i32) {
        use crate::input::placement::Placement;
        let player = Vars::player();
        let result = Placement::normalize_area(x1, y1, x2, y2, self.rotation.get(), false, 999999999);
        let ts = Vars::tilesize as f32;
        let r1 = arc_core::math::geom::rect::Rect::new(result.x as f32 * ts, result.y as f32 * ts, (result.x2 - result.x) as f32 * ts, (result.y2 - result.y) as f32 * ts);

        let Some(unit) = player.unit() else { return };
        for plan in player.team().data().plans.borrow().iter() {
            let mut r2 = arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
            plan.block.block().bounds(plan.x as i32, plan.y as i32, &mut r2);
            if r2.overlaps(&r1) {
                unit.add_build(Rc::new(crate::entities::units::build_plan::BuildPlan::new_config(plan.x as i32, plan.y as i32, plan.rotation as i32, Some(plan.block), plan.config.clone())));
            }
        }

        let mut seen = std::collections::HashSet::new();
        for x in result.x..=result.x2 {
            for y in result.y..=result.y2 {
                if let Some(tile) = Vars::world().tile_building(x, y) {
                    if tile.build().is_some() && seen.insert(tile.pos()) {
                        self.try_repair_derelict(&tile);
                    }
                }
            }
        }
    }

    /// `selectedUnit()`
    pub fn selected_unit(&self) -> Option<Rc<dyn Unitc>> {
        let player = Vars::player();
        let mw = arc_core::core::Core::input().mouse_world();
        if let Some(unit) = Units::closest(player.team(), mw.x, mw.y, 40.0, |u| u.is_ai() && u.player_controllable()) {
            let mut r1 = arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
            unit.hitbox(&mut r1);
            r1.grow(6.0);
            if arc_core::math::geom::shape2_d::Shape2D::contains(&r1, mw.x, mw.y) {
                return Some(unit);
            }
        }

        let build = Vars::world().build_world(mw.x, mw.y)?;
        // (`unit()` creates the unit of the block: only asked once the block can be controlled)
        let cont = build.as_control_block().filter(|c| c.can_control() && std::ptr::eq(build.team(), player.team()))?;
        let cu = cont.unit();
        if !player.unit().is_some_and(|pu| Rc::ptr_eq(&pu, &cu)) && cu.is_ai() {
            return Some(cu);
        }
        None
    }

    /// `selectedControlBuild()`
    pub fn selected_control_build(&self) -> Option<Rc<dyn Buildingc>> {
        let player = Vars::player();
        let mw = arc_core::core::Core::input().mouse_world();
        let build = Vars::world().build_world(mw.x, mw.y)?;
        if !player.dead() && build.can_control_select(&player.unit().expect("unit")) && std::ptr::eq(build.team(), player.team()) {
            return Some(build);
        }
        None
    }

    /// `selectedCommandUnit(float x, float y)`
    pub fn selected_command_unit(&self, x: f32, y: f32) -> Option<Rc<dyn Unitc>> {
        let player = Vars::player();
        let data = player.team().data();
        let mut found: arc_core::struct_::seq::Seq<Rc<dyn Unitc>> = arc_core::struct_::seq::Seq::new();
        let rad = 4.0f32;
        data.tree().intersect(x - rad / 2.0, y - rad / 2.0, rad, rad, &mut found);
        let mut best: Option<(f32, Rc<dyn Unitc>)> = None;
        for u in found.iter() {
            if !u.is_commandable() {
                continue;
            }
            let score = u.dst_xy(x, y) - u.hit_size() / 2.0;
            if best.as_ref().is_none_or(|(s, _)| score <= *s) {
                best = Some((score, u.clone()));
            }
        }
        best.map(|(_, u)| u)
    }

    /// `selectedEnemyUnit(float x, float y)`
    pub fn selected_enemy_unit(&self, x: f32, y: f32) -> Option<Rc<dyn Unitc>> {
        let player = Vars::player();
        let rad = 4.0f32;
        let mut found: arc_core::struct_::seq::Seq<Rc<dyn Unitc>> = arc_core::struct_::seq::Seq::new();

        for d in Vars::state().teams.present.borrow().iter() {
            if !std::ptr::eq(d.team, player.team()) {
                d.tree().intersect(x - rad / 2.0, y - rad / 2.0, rad, rad, &mut found);
            }
        }

        let mut best: Option<(f32, Rc<dyn Unitc>)> = None;
        for u in found.iter() {
            if u.in_fog_to(player.team()) {
                continue;
            }
            let score = u.dst_xy(x, y) - u.hit_size() / 2.0;
            if best.as_ref().is_none_or(|(s, _)| score <= *s) {
                best = Some((score, u.clone()));
            }
        }
        best.map(|(_, u)| u)
    }

    /// `selectedCommandBuildings(float x, float y, float w, float h)`
    pub fn selected_command_buildings(&self, x: f32, y: f32, w: f32, h: f32) -> Vec<Rc<dyn Buildingc>> {
        let player = Vars::player();
        let data = player.team().data();
        let mut out = Vec::new();
        let tree = data.building_tree.borrow();
        let Some(tree) = tree.as_ref() else { return out };
        let rad = 4.0f32;
        let mut r = arc_core::math::geom::rect::Rect::new(x - rad / 2.0, y - rad / 2.0, rad * 2.0 + w, rad * 2.0 + h);
        r.normalize();
        tree.intersect_rect_each(&r, &mut |b| {
            if b.is_commandable() {
                out.push(b.clone());
            }
        });
        out
    }

    /// `selectedCommandUnits(float x, float y, float w, float h, Boolf<Unit> predicate)`
    pub fn selected_command_units_pred(&self, x: f32, y: f32, w: f32, h: f32, predicate: &dyn Fn(&Rc<dyn Unitc>) -> bool) -> Vec<Rc<dyn Unitc>> {
        let player = Vars::player();
        let data = player.team().data();
        let rad = 4.0f32;
        let mut r = arc_core::math::geom::rect::Rect::new(x - rad / 2.0, y - rad / 2.0, rad * 2.0 + w, rad * 2.0 + h);
        r.normalize();
        let mut found: arc_core::struct_::seq::Seq<Rc<dyn Unitc>> = arc_core::struct_::seq::Seq::new();
        data.tree().intersect_rect(&r, &mut found);
        let mut found = found.items;
        arc_core::rt::java::remove_all_unordered(&mut found, |u| !u.is_commandable() || !predicate(u));
        found
    }

    /// `selectedCommandUnits(float x, float y, float w, float h)`
    pub fn selected_command_units(&self, x: f32, y: f32, w: f32, h: f32) -> Vec<Rc<dyn Unitc>> {
        self.selected_command_units_pred(x, y, w, h, &|_| true)
    }

    /// `selectUnitsRect()`
    pub fn select_units_rect(&self) {
        if self.command_mode.get() && self.command_rect.get() {
            if !self.tapped_one.get() {
                let i = arc_core::core::Core::input();
                let (cx, cy) = (self.command_rect_x.get(), self.command_rect_y.get());
                let units = self.selected_command_units(cx, cy, i.mouse_world_x() - cx, i.mouse_world_y() - cy);
                if self.multi_unit_select() {
                    // tiny brain method of unique addition
                    self.selected_units.borrow_mut().retain(|u| !units.iter().any(|n| Rc::ptr_eq(n, u)));
                } else {
                    // nothing selected, clear units
                    self.selected_units.borrow_mut().clear();
                }
                self.command_buildings.borrow_mut().clear();

                self.selected_units.borrow_mut().extend(units);
                if self.selected_units.borrow().is_empty() {
                    let b = self.selected_command_buildings(cx, cy, i.mouse_world_x() - cx, i.mouse_world_y() - cy);
                    self.command_buildings.borrow_mut().extend(b);
                }
                Events::fire_enum(Trigger::unitCommandChange);
            }
            self.command_rect.set(false);
        }
    }

    /// `selectTypedUnits()`
    pub fn select_typed_units(&self) {
        if self.command_mode.get() {
            let i = arc_core::core::Core::input();
            if let Some(unit) = self.selected_command_unit(i.mouse_world_x(), i.mouse_world_y()) {
                self.selected_units.borrow_mut().clear();
                let mut r = arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
                arc_core::core::Core::camera().bounds(&mut r);
                let ty = unit.type_();
                let units = self.selected_command_units_pred(r.x, r.y, r.width, r.height, &|u| std::ptr::addr_eq(u.type_() as *const dyn crate::type_::unit_type::UnitTypeT, ty as *const dyn crate::type_::unit_type::UnitTypeT));
                self.selected_units.borrow_mut().extend(units);
                Events::fire_enum(Trigger::unitCommandChange);
            }
        }
    }

    /// `tapCommandUnit()`
    pub fn tap_command_unit(&self) {
        if self.command_mode.get() {
            let player = Vars::player();
            let i = arc_core::core::Core::input();
            let unit = self.selected_command_unit(i.mouse_world_x(), i.mouse_world_y());
            let build = Vars::world().build_world(i.mouse_world_x(), i.mouse_world_y());
            if let Some(unit) = unit {
                let mut sel = self.selected_units.borrow_mut();
                if let Some(pos) = sel.iter().position(|u| Rc::ptr_eq(u, &unit)) {
                    sel.remove(pos);
                } else {
                    sel.push(unit);
                }
                self.command_buildings.borrow_mut().clear();
            } else {
                // deselect
                self.selected_units.borrow_mut().clear();

                match build {
                    Some(build) if std::ptr::eq(build.team(), player.team()) && build.is_commandable() => {
                        let mut cb = self.command_buildings.borrow_mut();
                        if let Some(pos) = cb.iter().position(|b| Rc::ptr_eq(b, &build)) {
                            // (an unordered list)
                            cb.swap_remove(pos);
                        } else {
                            cb.push(build);
                        }
                    }
                    _ => self.command_buildings.borrow_mut().clear(),
                }
            }
            Events::fire_enum(Trigger::unitCommandChange);
        }
    }

    /// `commandTap(float screenX, float screenY)`
    pub fn command_tap(&self, screen_x: f32, screen_y: f32) {
        self.command_tap_queue(screen_x, screen_y, false);
    }

    /// `commandTap(float screenX, float screenY, boolean queue)`
    pub fn command_tap_queue(&self, screen_x: f32, screen_y: f32, queue: bool) {
        if !self.command_mode.get() {
            return;
        }
        let player = Vars::player();
        // right click: move to position
        let target = arc_core::core::Core::input().mouse_world_xy(screen_x, screen_y);

        let units: Vec<Rc<dyn Unitc>> = self.selected_units.borrow().clone();
        if !units.is_empty() {
            let mut attack_b: Option<Rc<dyn Buildingc>> = Vars::world().build_world(target.x, target.y);
            let mut attack_u: Option<Rc<dyn Unitc>> = None;
            if attack_b.as_ref().is_none_or(|b| std::ptr::eq(b.team(), player.team())) {
                attack_b = None;
                attack_u = self.selected_enemy_unit(target.x, target.y);
            }

            let ids: Vec<i32> = units.iter().map(|u| u.id()).collect();

            let max_chunk_size = 200usize;

            if ids.len() > max_chunk_size {
                let mut i = 0;
                while i < ids.len() {
                    let data = ids[i..(i + max_chunk_size).min(ids.len())].to_vec();
                    Call::command_units(Some(player.clone()), data, attack_b.clone(), attack_u.clone(), Some(target), queue, i + max_chunk_size >= ids.len());
                    i += max_chunk_size;
                }
            } else {
                Call::command_units(Some(player.clone()), ids, attack_b, attack_u, Some(target), queue, true);
            }
        }

        let cb: Vec<i32> = self.command_buildings.borrow().iter().map(|b| b.pos()).collect();
        if !cb.is_empty() {
            Call::command_building(Some(player.clone()), cb, Some(target));
        }
    }

    /// `tryPickupPayload()`
    pub fn try_pickup_payload(&self) {

        let player = Vars::player();
        // (the player can be dead: `null instanceof Payloadc` is false)
        let Some(unit) = player.unit() else { return };
        let Some(pay) = unit.as_payloadc() else { return };

        let (px, py) = (pay.x(), pay.y());
        let target = Units::closest(player.team(), px, py, unit.type_().hit_size.get() * 2.0, |u| {
            u.is_ai() && u.is_grounded() && pay.can_pickup_unit(u) && u.within_pos(&*unit, u.hit_size() + unit.hit_size())
        });
        if let Some(target) = target {
            Call::request_unit_payload(Some(player.clone()), Some(target));
        } else {
            let Some(build) = Vars::world().build_world(px, py) else { return };
            let current = build.get_payload();

            if Vars::state().teams.can_interact(unit.team(), build.team())
                && ((current.as_ref().is_some_and(|c| pay.can_pickup_payload(c)))
                    || (!std::ptr::eq(build.block().build_visibility.get(), crate::world::meta::build_visibility::BuildVisibility::hidden()) && build.can_pickup() && pay.can_pickup_build(&build)))
            {
                Call::request_build_payload(Some(player.clone()), Some(build));
            }
        }
    }

    /// `tryDropPayload()`
    pub fn try_drop_payload(&self) {
        let player = Vars::player();
        // (the player can be dead: `null instanceof Payloadc` is false)
        let Some(unit) = player.unit() else { return };
        let Some(pay) = unit.as_payloadc() else { return };
        if !pay.can_drop_payload() {
            return;
        }

        Call::request_drop_payload(Some(player.clone()), player.x(), player.y());
    }

    /// `checkConfigTap()`
    pub fn check_config_tap(&self) -> bool {
        let i = arc_core::core::Core::input();
        self.config.is_shown() && self.config.get_selected().is_some_and(|b| b.on_configure_tapped(i.mouse_world_x(), i.mouse_world_y()))
    }

    /// Handles tile tap events that are not platform specific.
    /// `tileTapped(Building build)`
    pub fn tile_tapped(&self, build: Option<Rc<dyn Buildingc>>) -> bool {
        let player = Vars::player();
        self.plan_config.hide();
        let Some(build) = build else {
            self.inv.hide();
            self.config.hide_config();
            self.command_buildings.borrow_mut().clear();
            return false;
        };
        let (mut consumed, mut showed_inventory) = (false, false);

        // select building for commanding
        if build.is_commandable() && self.command_mode.get() {
            // TODO handled in tap.
            consumed = true;
        } else if build.block().configurable.get() && build.interactable(player.team()) {
            // check if tapped block is configurable
            consumed = true;
            let selected_agrees = |b: &Rc<dyn Buildingc>| b.on_configure_build_tapped(&build);
            if (!self.config.is_shown() && build.should_show_configure(&player))
                // alternatively, the current selected block 'agrees' to switch config tiles
                || (self.config.is_shown() && self.config.get_selected().is_some_and(|s| selected_agrees(&s)) && build.should_show_configure(&player))
            {
                build.block().configure_sound.borrow().at_bus(build.x(), build.y(), 1.0, 1.0, &Vars::control().sound.ui_bus);
                crate::ui::fragments::block_config_fragment::BlockConfigFragment::show_config(&self.config, build.clone());
            }
            // otherwise...
        } else if !self.config.has_config_mouse() {
            // make sure a configuration fragment isn't on the cursor
            // then, if it's shown and the current block 'agrees' to hide, hide it.
            if self.config.is_shown() && self.config.get_selected().is_some_and(|s| s.on_configure_build_tapped(&build)) {
                consumed = true;
                self.config.hide_config();
            }

            if self.config.is_shown() {
                consumed = true;
            }
        }

        // call tapped event
        if !consumed && build.interactable(player.team()) {
            build.tapped();
        }

        // consume tap event if necessary
        if build.interactable(player.team()) && build.block().consumes_tap.get() {
            consumed = true;
        } else if build.interactable(player.team()) && build.block().synthetic() && (!consumed || build.block().allow_config_inventory.get()) && build.block().has_items.get() && build.items().as_ref().is_some_and(|i| i.total() > 0) {
            crate::ui::fragments::block_inventory_fragment::BlockInventoryFragment::show_for(&self.inv, build.clone());
            consumed = true;
            showed_inventory = true;
        }

        if !showed_inventory {
            self.inv.hide();
        }

        consumed
    }

    /// `add()`: the UI and quadtrees (the input processors are registered by the subclass).
    pub fn add_base(this: &Rc<InputHandler>) {
        use arc_core::scene::element::ElementExt;
        let scene = arc_core::core::Core::scene();
        if let Some(table) = scene.find("inputTable") {
            if let Some(t) = table.find_class::<arc_core::scene::ui::layout::table::Table>() {
                t.clear();
                (this.vt.get().build_placement_ui)(this, t);
            }
        }

        let ui_group = arc_core::scene::ui::layout::widget_group::WidgetGroup::create(vec![]);
        ui_group.set_touchable(arc_core::scene::event::touchable::Touchable::childrenOnly);
        ui_group.set_fill_parent(true);
        if let Some(hud) = Vars::ui().hud_group.borrow().as_ref() {
            hud.add_child(ui_group.clone());
            ui_group.to_back();
            (this.vt.get().build_ui)(this, &*ui_group);

            this.group.set_fill_parent(true);
            match scene.find("overlaymarker") {
                Some(m) => hud.add_child_before(&m, this.group.clone()),
                None => hud.add_child(this.group.clone()),
            }
        }
        *this.ui_group.borrow_mut() = Some(ui_group);

        this.inv.build(&*this.group);
        crate::ui::fragments::block_config_fragment::BlockConfigFragment::set_current(&this.config);
        crate::ui::fragments::block_config_fragment::BlockConfigFragment::build(&this.config, &*this.group);
        crate::ui::fragments::plan_config_fragment::PlanConfigFragment::build(&this.plan_config, &*this.group);

        this.init_quadtrees();
    }

    /// `remove()`: the UI (the input processors are removed by the subclass).
    pub fn remove_base(&self) {
        use arc_core::scene::element::ElementExt;
        self.group.remove();
        if let Some(d) = self.detector.borrow_mut().take() {
            arc_core::core::Core::input().remove_processor(&d);
        }
        if let Some(p) = self.processor.borrow_mut().take() {
            arc_core::core::Core::input().remove_processor(&p);
        }
        if let Some(table) = arc_core::core::Core::scene().find("inputTable") {
            if let Some(t) = table.find_class::<arc_core::scene::ui::layout::table::Table>() {
                t.clear();
            }
        }
        if let Some(g) = self.ui_group.borrow_mut().take() {
            g.remove();
        }
    }
}

impl InputHandler {
    /// `rotatePlans(Seq<BuildPlan> plans, int direction)`
    pub fn rotate_plans(&self, plans: &[Rc<crate::entities::units::build_plan::BuildPlan>], direction: i32) {
        let ts = Vars::tilesize as f32;
        let (ox, oy) = ((self.vt.get().schem_origin_x)(self), (self.vt.get().schem_origin_y)(self));

        for plan in plans {
            if plan.breaking.get() {
                continue;
            }
            let block = plan.block();

            let off = if block.block().size.get() % 2 == 0 { -0.5f32 } else { 0.0 };

            plan.point_config(&mut |p| {
                let (mut cx, mut cy) = (p.x as f32 + off, p.y as f32 + off);
                let lx = cx;

                if direction >= 0 {
                    cx = -cy;
                    cy = lx;
                } else {
                    cx = cy;
                    cy = -lx;
                }
                p.set(Mathf::floor(cx - off), Mathf::floor(cy - off));
            });

            // rotate actual plan, centered on its multiblock position
            let boff = block.block().offset.get();
            let mut wx = (plan.x.get() - ox) as f32 * ts + boff;
            let mut wy = (plan.y.get() - oy) as f32 * ts + boff;
            let x = wx;
            if direction >= 0 {
                wx = -wy;
                wy = x;
            } else {
                wx = wy;
                wy = -x;
            }
            plan.x.set(crate::core::world::World::to_tile(wx - boff) + ox);
            plan.y.set(crate::core::world::World::to_tile(wy - boff) + oy);
            plan.rotation.set(block.plan_rotation(Mathf::mod_int(plan.rotation.get() + direction, 4)));
        }
    }

    /// `flipPlans(Seq<BuildPlan> plans, boolean x)`
    pub fn flip_plans(&self, plans: &[Rc<crate::entities::units::build_plan::BuildPlan>], x: bool) {
        let ts = Vars::tilesize;
        let origin = (if x { (self.vt.get().schem_origin_x)(self) } else { (self.vt.get().schem_origin_y)(self) }) * ts;

        for plan in plans {
            if plan.breaking.get() {
                continue;
            }
            let block = plan.block();
            let boff = block.block().offset.get();

            let value = -((if x { plan.x.get() } else { plan.y.get() } * ts) as f32 - origin as f32 + boff) + origin as f32;

            if x {
                plan.x.set(((value - boff) / ts as f32) as i32);
            } else {
                plan.y.set(((value - boff) / ts as f32) as i32);
            }

            let even = block.block().size.get() % 2 == 0;
            plan.point_config(&mut |p| {
                if x {
                    if even {
                        p.x -= 1;
                    }
                    p.x = -p.x;
                } else {
                    if even {
                        p.y -= 1;
                    }
                    p.y = -p.y;
                }
            });

            // flip rotation
            block.block().flip_rotation(plan, x);
        }
    }

    /// Returns the selection plan that overlaps this position, or null.
    /// `getPlan(int x, int y, int size, BuildPlan skip)`
    pub fn get_plan(&self, x: i32, y: i32, size: i32, skip: Option<&Rc<crate::entities::units::build_plan::BuildPlan>>) -> Option<Rc<crate::entities::units::build_plan::BuildPlan>> {
        use arc_core::math::geom::rect::Rect;
        let ts = Vars::tilesize as f32;
        let offset = ((size + 1) % 2) as f32 * ts / 2.0;
        let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
        r2.set_size_xy(ts * size as f32);
        r2.set_centered(x as f32 * ts + offset, y as f32 * ts + offset, ts * size as f32);

        let test = |plan: &Rc<crate::entities::units::build_plan::BuildPlan>| -> bool {
            if skip.is_some_and(|s| Rc::ptr_eq(s, plan)) {
                return false;
            }
            let Some(other) = plan.tile() else { return false };

            let mut r1 = Rect::new(0.0, 0.0, 0.0, 0.0);
            if !plan.breaking.get() {
                let b = plan.block().block();
                r1.set_centered(other.worldx() + b.offset.get(), other.worldy() + b.offset.get(), b.size.get() as f32 * ts);
            } else {
                let b = other.block().block();
                r1.set_centered(other.worldx() + b.offset.get(), other.worldy() + b.offset.get(), b.size.get() as f32 * ts);
            }

            r2.overlaps(&r1)
        };

        let player = Vars::player();
        if !player.dead() {
            for plan in player.unit().expect("unit").plans().iter() {
                if test(plan) {
                    return Some(plan.clone());
                }
            }
        }

        self.select_plans.borrow().iter().find(|p| test(p)).cloned()
    }

    /// `getPlan(int x, int y)`
    pub fn get_plan_at(&self, x: i32, y: i32) -> Option<Rc<crate::entities::units::build_plan::BuildPlan>> {
        self.get_plan(x, y, 1, None)
    }

    /// `flushSelectPlans(Seq<BuildPlan> plans)`
    pub fn flush_select_plans(&self, plans: &[Rc<crate::entities::units::build_plan::BuildPlan>]) {
        for plan in plans {
            let Some(block) = plan.block.get() else { continue };
            if self.valid_place_units(plan.x.get(), plan.y.get(), block, plan.rotation.get(), None, true) {
                let other = self.get_plan(plan.x.get(), plan.y.get(), block.block().size.get(), None);
                match other {
                    None => self.select_plans.borrow_mut().push(Rc::new(plan.copy())),
                    Some(other) => {
                        if !other.breaking.get() && other.x.get() == plan.x.get() && other.y.get() == plan.y.get() && other.block().block().size.get() == block.block().size.get() {
                            self.select_plans.borrow_mut().retain(|p| !Rc::ptr_eq(p, &other));
                            self.select_plans.borrow_mut().push(Rc::new(plan.copy()));
                        }
                    }
                }
            }
        }
    }

    /// `flushPlansReverse(Seq<BuildPlan> plans)`
    pub fn flush_plans_reverse(&self, plans: &[Rc<crate::entities::units::build_plan::BuildPlan>]) {
        let player = Vars::player();
        // reversed iteration.
        for plan in plans.iter().rev() {
            let Some(block) = plan.block.get() else { continue };
            if self.valid_place_units(plan.x.get(), plan.y.get(), block, plan.rotation.get(), None, true) {
                let copy = Rc::new(plan.copy());
                block.block().on_new_plan(&copy);
                let Some(unit) = player.unit() else { return };
                unit.add_build_tail(copy.clone(), false);
                self.player_plan_tree.borrow_mut().insert(copy);
            }
        }
    }

    /// `flushPlans(Seq<BuildPlan> plans)`
    pub fn flush_plans(&self, plans: &[Rc<crate::entities::units::build_plan::BuildPlan>]) {
        let player = Vars::player();
        for plan in plans {
            let Some(block) = plan.block.get() else { continue };
            if self.valid_place_units(plan.x.get(), plan.y.get(), block, plan.rotation.get(), None, true) {
                let copy = Rc::new(plan.copy());
                block.block().on_new_plan(&copy);
                let Some(unit) = player.unit() else { return };
                unit.add_build(copy.clone());
                self.player_plan_tree.borrow_mut().insert(copy);
            }
        }
    }

    /// Remove everything from the queue in a selection.
    /// `removeSelection(int x1, int y1, int x2, int y2)`
    pub fn remove_selection(&self, x1: i32, y1: i32, x2: i32, y2: i32) {
        self.remove_selection_flush(x1, y1, x2, y2, false, Self::maxLength);
    }

    /// `removeSelection(int x1, int y1, int x2, int y2, int maxLength)`
    pub fn remove_selection_length(&self, x1: i32, y1: i32, x2: i32, y2: i32, max_length: i32) {
        self.remove_selection_flush(x1, y1, x2, y2, false, max_length);
    }

    /// `removeSelection(int x1, int y1, int x2, int y2, boolean flush)`
    pub fn remove_selection_flush_default(&self, x1: i32, y1: i32, x2: i32, y2: i32, flush: bool) {
        self.remove_selection_flush(x1, y1, x2, y2, flush, Self::maxLength);
    }

    /// `removeSelection(int x1, int y1, int x2, int y2, boolean flush, int maxLength)`
    pub fn remove_selection_flush(&self, x1: i32, y1: i32, x2: i32, y2: i32, flush: bool, max_length: i32) {
        use crate::input::placement::Placement;
        use arc_core::math::geom::rect::Rect;
        let player = Vars::player();
        let ts = Vars::tilesize as f32;
        let result = Placement::normalize_area(x1, y1, x2, y2, self.rotation.get(), false, max_length);
        for x in 0..=(result.x2 - result.x).abs() {
            for y in 0..=(result.y2 - result.y).abs() {
                let wx = x1 + x * (x2 - x1).signum();
                let wy = y1 + y * (y2 - y1).signum();

                let Some(tile) = Vars::world().tile_building(wx, wy) else { continue };

                if !flush {
                    self.try_break_block(wx, wy);
                } else if self.valid_break(tile.x.get() as i32, tile.y.get() as i32) && !self.select_plans.borrow().iter().any(|r| r.tile().is_some_and(|t| Rc::ptr_eq(&t, &tile))) {
                    self.select_plans.borrow_mut().push(Rc::new(crate::entities::units::build_plan::BuildPlan::new_remove(tile.x.get() as i32, tile.y.get() as i32)));
                }
            }
        }

        // remove build plans
        let r1 = Rect::new(result.x as f32 * ts, result.y as f32 * ts, (result.x2 - result.x) as f32 * ts, (result.y2 - result.y) as f32 * ts);

        if !player.dead() {
            let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
            player.unit().expect("unit").plans().retain(|plan| !(!plan.breaking.get() && plan.bounds(&mut r2).overlaps(&r1)));

            // don't remove plans on desktop, where flushing is false
            if flush {
                self.select_plans.borrow_mut().retain(|plan| !(!plan.breaking.get() && plan.bounds(&mut r2).overlaps(&r1)));
            }
        }

        let mut removed: Vec<i32> = Vec::new();

        // remove blocks to rebuild
        {
            let data = player.team().data();
            let mut plans = data.plans.borrow_mut();
            let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
            plans.retain(|plan| {
                if plan.block.block().bounds(plan.x as i32, plan.y as i32, &mut r2).overlaps(&r1) {
                    removed.push(Point2::pack(plan.x as i32, plan.y as i32));
                    plan.removed.set(true);
                    false
                } else {
                    true
                }
            });
        }

        // TODO array may be too large?
        if !removed.is_empty() && Vars::net().active() {
            Call::delete_plans(Some(player.clone()), removed);
        }
    }

    /// `updateLine(int x1, int y1, int x2, int y2)`
    pub fn update_line_to(&self, x1: i32, y1: i32, x2: i32, y2: i32) {
        let Some(block) = Self::block() else { return };
        let mut plans = Vec::new();
        self.iterate_line(x1, y1, x2, y2, &mut |l| {
            self.rotation.set(l.rotation);
            let plan = crate::entities::units::build_plan::BuildPlan::new_config(l.x, l.y, l.rotation, Some(block), block.block().next_config());
            plan.anim_scale.set(1.0);
            plans.push(Rc::new(plan));
        });

        if arc_core::core::Core::settings().get_bool("blockreplace") {
            let mut seq: arc_core::struct_::seq::Seq<Rc<crate::entities::units::build_plan::BuildPlan>> = arc_core::struct_::seq::Seq::new();
            for p in &plans {
                seq.add(p.clone());
            }
            for plan in plans.iter() {
                let replace = plan.block().block().get_replacement(plan, &seq);
                if crate::ctype::unlockable_content::UnlockableExt::unlocked_now(replace) {
                    plan.block.set(Some(replace));
                }
            }

            block.block().handle_placement_line(&mut seq);
            plans = seq.iter().cloned().collect();
        }
        *self.line_plans.borrow_mut() = plans;
    }

    /// `updateLine(int x1, int y1)`
    pub fn update_line(&self, x1: i32, y1: i32) {
        self.update_line_to(x1, y1, self.tile_x(self.get_mouse_x()), self.tile_y(self.get_mouse_y()));
    }

    /// `iterateLine(int startX, int startY, int endX, int endY, Cons<PlaceLine> cons)`
    pub fn iterate_line(&self, start_x: i32, start_y: i32, end_x: i32, end_y: i32, cons: &mut dyn FnMut(&PlaceLine)) {
        use crate::input::placement::Placement;
        use arc_core::math::geom::rect::Rect;
        let ts = Vars::tilesize as f32;
        let block = Self::block();
        let blk = block.map(|b| b.block());
        let mut diagonal = arc_core::core::Core::input().key_down_bind(&crate::input::binding::Binding::diagonal_placement());

        if arc_core::core::Core::settings().get_bool("swapdiagonal") && Vars::mobile() {
            diagonal = !diagonal;
        }

        if blk.is_some_and(|b| b.swap_diagonal_placement.get()) {
            diagonal = !diagonal;
        }

        let mut end_rotation = -1;
        let start = Vars::world().build(start_x, start_y);
        let end = Vars::world().build(end_x, end_y);
        let chained = |b: &Option<Rc<dyn Buildingc>>| b.as_ref().is_some_and(|b| b.as_chained_building().is_some());
        let mut points = if diagonal && blk.is_none_or(|b| b.allow_diagonal.get()) {
            if block.is_some_and(|b| chained(&start) && chained(&end) && b.can_replace(end.as_ref().unwrap().block()) && b.can_replace(start.as_ref().unwrap().block())) {
                Placement::upgrade_line(start_x, start_y, end_x, end_y)
            } else {
                Placement::pathfind_line(blk.is_some_and(|b| b.conveyor_placement.get()), start_x, start_y, end_x, end_y)
            }
        } else if blk.is_some_and(|b| b.allow_rectangle_placement.get()) {
            Placement::normalize_rectangle(start_x, start_y, end_x, end_y, blk.unwrap().size.get())
        } else {
            Placement::normalize_line(start_x, start_y, end_x, end_y)
        };
        if points.size() > 1 && chained(&end) {
            let second_to_last = points.get(points.size() - 2);
            if !chained(&Vars::world().build(second_to_last.x, second_to_last.y)) {
                end_rotation = end.as_ref().unwrap().rotation();
            }
        }

        if let Some(b) = block {
            b.block().change_placement_path_diagonal(&mut points, self.rotation.get(), diagonal);
        }

        let angle = arc_core::math::angles::Angles::angle(start_x as f32, start_y as f32, end_x as f32, end_y as f32);
        let mut base_rotation = self.rotation.get();
        if !self.override_line_rotation.get() || diagonal {
            base_rotation = if start_x == end_x && start_y == end_y { self.rotation.get() } else { ((angle + 45.0) / 90.0) as i32 % 4 };
        }

        let mut r3 = Rect::new(-1.0, -1.0, 0.0, 0.0);

        for i in 0..points.size() {
            let point = *points.get(i);

            if let Some(b) = blk {
                let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
                r2.set_size_xy(b.size.get() as f32 * ts);
                r2.set_centered(point.x as f32 * ts + b.offset.get(), point.y as f32 * ts + b.offset.get(), b.size.get() as f32 * ts);
                if r2.overlaps(&r3) {
                    continue;
                }
            }

            let next = if i == points.size() - 1 { None } else { Some(*points.get(i + 1)) };
            let mut line = self.line.borrow_mut();
            line.x = point.x;
            line.y = point.y;
            if (!self.override_line_rotation.get() || diagonal) && !(blk.is_some_and(|b| b.ignore_line_rotation.get()) && !Vars::mobile()) {
                let mut result = base_rotation;
                if let Some(next) = next {
                    result = Tile::relative_to_static(point.x, point.y, next.x, next.y) as i32;
                } else if end_rotation != -1 {
                    result = end_rotation;
                } else if blk.is_some_and(|b| b.conveyor_placement.get()) && i > 0 {
                    let prev = *points.get(i - 1);
                    result = Tile::relative_to_static(prev.x, prev.y, point.x, point.y) as i32;
                }
                if result != -1 {
                    line.rotation = result;
                }
            } else {
                line.rotation = self.rotation.get();
            }
            line.last = next.is_none();
            let l = *line;
            drop(line);
            cons(&l);

            if let Some(b) = blk {
                r3.set_size_xy(b.size.get() as f32 * ts);
                r3.set_centered(point.x as f32 * ts + b.offset.get(), point.y as f32 * ts + b.offset.get(), b.size.get() as f32 * ts);
            }
        }
    }
}

impl InputHandler {
    /// `drawSelected(int x, int y, Block block, Color color)`
    pub fn draw_selected(&self, x: i32, y: i32, block: &dyn crate::world::block::BlockT, color: arc_core::graphics::color::Color) {
        crate::graphics::drawf::Drawf::selected(x, y, block.block(), color);
    }

    /// `drawBreaking(BuildPlan plan)`
    pub fn draw_breaking_plan(&self, plan: &crate::entities::units::build_plan::BuildPlan) {
        if plan.breaking.get() {
            self.draw_breaking(plan.x.get(), plan.y.get());
        } else if let Some(b) = plan.block.get() {
            self.draw_selected(plan.x.get(), plan.y.get(), b, crate::graphics::pal::Pal::remove);
        }
    }

    /// `drawBreaking(int x, int y)`
    pub fn draw_breaking(&self, x: i32, y: i32) {
        let Some(tile) = Vars::world().tile(x, y) else { return };
        self.draw_selected(x, y, tile.block(), crate::graphics::pal::Pal::remove);
    }

    /// `drawOverlapCheck(Block block, int cursorX, int cursorY, boolean valid)`
    pub fn draw_overlap_check(&self, block: &'static dyn crate::world::block::BlockT, cursor_x: i32, cursor_y: i32, valid: bool) {
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        if !valid && Vars::state().rules.place_range_check {
            if let Some(blocker) = crate::world::build_::Build::get_enemy_overlap(block, Vars::player().team(), cursor_x, cursor_y) {
                if blocker.was_visible() {
                    Drawf::selected_tile(&blocker.tile(), Pal::remove);
                    let ts = Vars::tilesize as f32;
                    let b = block.block();
                    let mut v1 = Vec2::new(cursor_x as f32, cursor_y as f32);
                    arc_core::math::geom::vector::Vector::scl(&mut v1, ts).add_xy(b.offset.get(), b.offset.get()).sub_xy(blocker.x(), blocker.y());
                    arc_core::math::geom::vector::Vector::scl(&mut v1, -1.0);
                    arc_core::math::geom::vector::Vector::nor(&mut v1);
                    Drawf::dash_line_dst(
                        Pal::remove,
                        cursor_x as f32 * ts + b.offset.get() + v1.x * b.size.get() as f32 * ts / 2.0,
                        cursor_y as f32 * ts + b.offset.get() + v1.y * b.size.get() as f32 * ts / 2.0,
                        blocker.x() + v1.x * -(blocker.block().size.get() as f32) * ts / 2.0,
                        blocker.y() + v1.y * -(blocker.block().size.get() as f32) * ts / 2.0,
                    );
                }
            }
        }
    }

    /// `drawArrow(Block block, int x, int y, int rotation)`
    pub fn draw_arrow_default(&self, block: &'static dyn crate::world::block::BlockT, x: i32, y: i32, rotation: i32) {
        self.draw_arrow(block, x, y, rotation, self.valid_place(x, y, block, rotation));
    }

    /// `drawArrow(Block block, int x, int y, int rotation, boolean valid)`
    pub fn draw_arrow(&self, block: &'static dyn crate::world::block::BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        use arc_core::graphics::g2d::draw::Draw;
        use crate::graphics::pal::Pal;
        let ts = Vars::tilesize as f32;
        let b = block.block();
        let trns = ((b.size.get() / 2) as f32) * ts;
        let d = arc_core::math::geom::geometry::Geometry::d4(rotation);
        let (dx, dy) = (d.x as f32, d.y as f32);
        let offsetx = x as f32 * ts + b.offset.get() + dx * trns;
        let offsety = y as f32 * ts + b.offset.get() + dy * trns;

        Draw::color_c(&if !valid { Pal::removeBack } else { Pal::accentBack });
        let region_arrow = arc_core::core::Core::atlas().find("place-arrow");

        let (w, h) = (region_arrow.width as f32 * region_arrow.scl(), region_arrow.height as f32 * region_arrow.scl());
        Draw::rect_rot_wh(&region_arrow, offsetx, offsety - 1.0, w, h, (rotation * 90 - 90) as f32);

        Draw::color_c(&if !valid { Pal::remove } else { Pal::accent });
        Draw::rect_rot_wh(&region_arrow, offsetx, offsety, w, h, (rotation * 90 - 90) as f32);
    }

    /// `drawOverPlan(BuildPlan plan, boolean valid)`
    pub fn draw_over_plan_valid(&self, plan: &Rc<crate::entities::units::build_plan::BuildPlan>, valid: bool) {
        use arc_core::graphics::g2d::draw::Draw;
        use crate::graphics::pal::Pal;
        Draw::reset();
        Draw::mixcol_a(&if !valid { Pal::breakInvalid } else { arc_core::graphics::color::Color::white }, (if !valid { 0.4 } else { 0.24 }) + Mathf::absin(Time::get().global_time, 6.0, 0.28));
        Draw::alpha(1.0);
        plan.block().block().draw_plan_config_top(plan, &*self.all_select_lines);
        Draw::reset();
    }

    /// `drawOverPlan(BuildPlan plan)`
    pub fn draw_over_plan(&self, plan: &Rc<crate::entities::units::build_plan::BuildPlan>) {
        let valid = self.valid_place(plan.x.get(), plan.y.get(), plan.block(), plan.rotation.get());
        self.draw_over_plan_valid(plan, valid);
    }

    /// `drawPlan(BuildPlan plan, boolean valid)`
    pub fn draw_plan_valid(&self, plan: &Rc<crate::entities::units::build_plan::BuildPlan>, valid: bool) {
        plan.block().block().draw_plan(plan, &*self.all_plans, valid);
    }

    /// `drawPlan(BuildPlan plan)`
    pub fn draw_plan(&self, plan: &Rc<crate::entities::units::build_plan::BuildPlan>) {
        (self.vt.get().draw_plan)(self, plan)
    }

    /// `drawPlan(BuildPlan plan)` of `InputHandler` (`super`)
    pub fn draw_plan_base(&self, plan: &Rc<crate::entities::units::build_plan::BuildPlan>) {
        let valid = self.valid_place(plan.x.get(), plan.y.get(), plan.block(), plan.rotation.get());
        plan.cached_valid.set(valid);
        self.draw_plan_valid(plan, valid);
    }

    /// Draws a placement icon for a specific block.
    /// `drawPlan(int x, int y, Block block, int rotation)`
    pub fn draw_plan_at(&self, x: i32, y: i32, block: &'static dyn crate::world::block::BlockT, rotation: i32) {
        self.bplan.set(x, y, rotation, Some(block));
        if block.block().save_config.get() {
            *self.bplan.config.borrow_mut() = block.block().last_config.borrow().clone();
        }
        self.bplan.anim_scale.set(1.0);
        block.block().draw_plan(&self.bplan, &*self.all_plans, self.valid_place(x, y, block, rotation));
    }

    /// Draws build plans of other players.
    /// `drawOtherBuildPlans()`
    pub fn draw_other_build_plans(&self) {
        use crate::entities::units::build_plan::BuildPlan;
        use crate::graphics::drawf::Drawf;
        use crate::gen_::Groups;
        use arc_core::math::geom::rect::Rect;
        use arc_core::math::geom::shape2_d::Shape2D;
        let ts = Vars::tilesize as f32;
        let mouse = arc_core::core::Core::input().mouse_world();
        let local = Vars::player();
        let mut overlapping: Option<(Rc<BuildPlan>, Rc<dyn Playerc>)> = None;

        let players: Vec<Rc<dyn Playerc>> = Groups::player().iter().collect();
        for player in players {
            let plans = player.get_preview_plans();
            if Rc::ptr_eq(&player, &local) || !std::ptr::eq(player.team(), local.team()) {
                player.preview_plans_current().clear(); // don't keep irrelevant plans around
                continue;
            }

            let tree = player.preview_plan_tree().clone();
            let tree = tree.unwrap_or_else(|| {
                let bounds = self.player_plan_tree.borrow().bounds;
                let tree: PlanTree = Rc::new(RefCell::new(Self::plan_tree(bounds)));
                player.set_preview_plan_tree(Some(tree.clone()));
                player.set_plan_eachable(Some(Rc::new(QueryEachable::of_tree(tree.clone()))));
                tree
            });
            let eachable = player.plan_eachable().clone().expect("planEachable");

            if player.preview_plans_dirty() {
                player.set_preview_plans_dirty(false);
                // retain animation state
                for plan in &plans {
                    let same = |b: &Rc<BuildPlan>| std::ptr::addr_eq(b.block() as *const dyn crate::world::block::BlockT, plan.block() as *const dyn crate::world::block::BlockT) && b.x.get() == plan.x.get() && b.y.get() == plan.y.get();
                    let prev = tree.borrow().find(plan.drawx(), plan.drawy(), 1.0, 1.0, &mut |b| same(b)).cloned();
                    if let Some(prev) = prev {
                        plan.anim_scale.set(prev.anim_scale.get());
                    }
                }
                let mut list = arc_core::struct_::seq::Seq::new();
                for plan in &plans {
                    list.add(plan.clone());
                }
                tree.borrow_mut().fill(&list);
            }

            let current = if player.is_builder() { player.unit().and_then(|u| u.build_plan()) } else { None };
            let mut r1 = Rect::new(0.0, 0.0, 0.0, 0.0);
            arc_core::core::Core::camera().bounds(&mut r1);
            r1.grow(ts * 2.0);

            let mut visible = arc_core::struct_::seq::Seq::new();
            tree.borrow().intersect_rect(&r1, &mut visible);
            for plan in visible.iter() {
                if plan.block.get().is_none()
                    || plan.is_done()
                    || current.as_ref().is_some_and(|c| player.x() == c.x.get() as f32 && player.y() == c.y.get() as f32 && player.unit().is_some_and(|u| u.actively_building()))
                {
                    continue;
                }

                let block = plan.block().block();
                let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
                r2.set_centered(plan.drawx(), plan.drawy(), block.size.get() as f32 * ts);
                if r2.contains(mouse.x, mouse.y) {
                    overlapping = Some((plan.clone(), player.clone()));
                }

                plan.anim_scale.set(arc_core::math::mathf::Mathf::lerp_delta(plan.anim_scale.get(), 1.0, 0.2));
                let hovered = overlapping.as_ref().is_some_and(|(p, _)| Rc::ptr_eq(p, plan));
                block.draw_other_player_plan(plan, &*eachable, if hovered { 0.7 } else { 0.25 });
            }
        }

        if let Some((plan, player)) = overlapping {
            let block = plan.block().block();
            let color = *player.color();
            Drawf::arrow_color(plan.drawx(), plan.drawy(), player.x(), player.y(), block.size.get() as f32 * ts * 0.6 + ts / 2.0, 2.0, color);
            Drawf::selected(plan.x.get(), plan.y.get(), block, color);
            block.draw_place_text_color(&player.name(), plan.x.get(), plan.y.get(), &color, false);
        }
    }

    /// `drawBuildPlans()`
    pub fn draw_build_plans(&self) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::geom::rect::Rect;
        let player = Vars::player();
        if !player.is_builder() {
            return;
        }

        let ts = Vars::tilesize as f32;
        let u = player.unit().expect("unit");
        let current = u.build_plan();

        let mut r1 = Rect::new(0.0, 0.0, 0.0, 0.0);
        arc_core::core::Core::camera().bounds(&mut r1);
        let mut plans_out = arc_core::struct_::seq::Seq::new();
        self.player_plan_tree.borrow().intersect_rect(&r1, &mut plans_out);

        let in_range = |plan: &Rc<crate::entities::units::build_plan::BuildPlan>| {
            u.within_xy(plan.x.get() as f32 * ts, plan.y.get() as f32 * ts, u.type_().build_range.get()) || Vars::state().is_editor()
        };

        for plan in plans_out.iter() {
            if plan.progress.get() > 0.01 || (current.as_ref().is_some_and(|c| Rc::ptr_eq(c, plan)) && plan.initialized.get() && in_range(plan)) {
                continue;
            }

            plan.anim_scale.set(1.0);
            if plan.breaking.get() {
                self.draw_breaking_plan(plan);
            } else {
                let b = plan.block();
                b.block().draw_plan_alpha(plan, &*self.all_plans, crate::world::build_::Build::valid_place(b, player.team(), plan.x.get(), plan.y.get(), plan.rotation.get()) || self.plan_matches(plan), 1.0);
            }
        }

        let mut r3 = Rect::new(0.0, 0.0, 0.0, 0.0);
        arc_core::core::Core::camera().bounds(&mut r3);

        Draw::reset();

        // TODO: cannot query for links that are offscreen
        let plans: Vec<_> = u.plans().iter().cloned().collect();
        for plan in plans {
            if plan.progress.get() > 0.01 || plan.breaking.get() || (current.as_ref().is_some_and(|c| Rc::ptr_eq(c, &plan)) && plan.initialized.get() && in_range(&plan)) {
                continue;
            }

            let b = plan.block().block();
            let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
            r2.set_centered(plan.drawx(), plan.drawy(), b.plan_config_clip_size());
            if r2.overlaps(&r3) {
                Draw::mixcol_a(&arc_core::graphics::color::Color::white, 0.24 + Mathf::absin(Time::get().global_time, 6.0, 0.28));
                b.draw_plan_config_top(&plan, &*self.all_render_plans_config);
                Draw::reset();
            }
        }
    }

    /// `drawCommand(Unit sel)`
    pub fn draw_command_unit(&self, sel: &Rc<dyn Unitc>) {
        use crate::graphics::pal::Pal;
        let sel_in = self.selected_units.borrow().iter().any(|u| Rc::ptr_eq(u, sel));
        crate::graphics::drawf::Drawf::poly(sel.x(), sel.y(), 6, sel.hit_size() / Self::unitSelectRadScl + Mathf::absin_time(4.0, 1.0), 0.0, if sel_in { Pal::remove } else { Pal::accent });
    }

    /// `drawCommand(Building build)`
    pub fn draw_command_building(&self, build: &Rc<dyn Buildingc>) {
        use crate::graphics::pal::Pal;
        let sel_in = self.command_buildings.borrow().iter().any(|b| Rc::ptr_eq(b, build));
        crate::graphics::drawf::Drawf::poly(build.x(), build.y(), 4, build.hit_size() / 1.4 + 0.5 + Mathf::absin_time(4.0, 1.0), 0.0, if sel_in { Pal::remove } else { Pal::accent });
    }

    /// `drawCommanded()`
    pub fn draw_commanded(this: &Rc<InputHandler>) {
        use arc_core::graphics::g2d::draw::Draw;
        use crate::graphics::layer::Layer;
        {
            let t = this.clone();
            Draw::draw(Layer::plans, Rc::new(move || t.draw_commanded_flying(true)));
        }
        {
            let t = this.clone();
            Draw::draw(Layer::groundUnit - 1.0, Rc::new(move || t.draw_commanded_flying(false)));
        }
        {
            let t = this.clone();
            Draw::draw(Layer::overlayUI, Rc::new(move || t.draw_commanded_targets()));
        }
    }

    /// `drawCommandedTargets()`
    pub fn draw_commanded_targets(&self) {
        use crate::ai::types::command_ai::CommandAI;
        if self.command_mode.get() {
            for unit in self.selected_units.borrow().iter() {
                if let Some(ctrl) = unit.controller_opt() {
                    if let Some(ai) = ctrl.controller_any().downcast_ref::<CommandAI>() {
                        let cmd = ai.current_command();

                        if let Some(at) = ai.attack_target.borrow().as_ref() {
                            if cmd.draw_target.get() {
                                crate::graphics::drawf::Drawf::target(at.get_x(), at.get_y(), 6.0, crate::graphics::pal::Pal::remove);
                            }
                        }
                    }
                }
            }
        }
    }

    /// `drawCommanded(boolean flying)`
    pub fn draw_commanded_flying(&self, flying: bool) {
        use crate::ai::types::command_ai::{CommandAI, CommandPos};
        use crate::ai::types::logic_ai::LogicAI;
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use arc_core::graphics::color::Color;
        use arc_core::graphics::g2d::{draw::Draw, fill::Fill, lines::Lines};

        let line_limit = 6.5f32;
        let sides = 6;
        let alpha = 0.5f32;

        if self.command_mode.get() {
            // happens sometimes
            self.selected_units.borrow_mut().retain(|u| u.allow_command());

            let units: Vec<_> = self.selected_units.borrow().clone();
            for unit in units {
                let ctrl = unit.controller_opt();
                let color = if ctrl.as_ref().is_some_and(|c| c.controller_any().is::<LogicAI>()) { crate::game::team::Team::malis().color.get() } else { Pal::accent };
                let with_alpha = |a: f32| { let mut c = color; c.a = a; c };

                let mut last_pos: Option<Vec2> = None;

                if let Some(ctrl) = &ctrl {
                    if let Some(ai) = ctrl.controller_any().downcast_ref::<CommandAI>() {
                        let cmd = ai.current_command();
                        last_pos = ai.attack_target.borrow().as_ref().map(|t| Vec2::new(t.get_x(), t.get_y())).or(*ai.target_pos.borrow());

                        if (unit.is_flying() || unit.type_().allow_leg_step.get()) != flying {
                            continue;
                        }

                        // draw target line
                        if let (Some(tp), true) = (*ai.target_pos.borrow(), cmd.draw_target.get()) {
                            let at = ai.attack_target.borrow().as_ref().map(|t| Vec2::new(t.get_x(), t.get_y()));
                            let line_dest = at.unwrap_or(tp);
                            Drawf::limit_line_color(&*unit, &line_dest, unit.hit_size() / Self::unitSelectRadScl + 1.0, line_limit, with_alpha(alpha));

                            if at.is_none() {
                                Drawf::square_color(line_dest.x, line_dest.y, 3.5, with_alpha(alpha));

                                if std::ptr::eq(cmd, crate::ai::unit_command::UnitCommand::enter_payload_command()) {
                                    match Vars::world().build_world(line_dest.x, line_dest.y) {
                                        Some(build) if build.block().accepts_unit_payloads.get() && std::ptr::eq(build.team(), unit.team()) => {
                                            Drawf::selected_tile(&build.tile(), color);
                                        }
                                        _ => Drawf::cross(line_dest.x, line_dest.y, 7.0, Pal::remove),
                                    }
                                }
                            }
                        }
                    }
                }

                let rad = unit.hit_size() / Self::unitSelectRadScl + 1.0;

                Fill::light_inner(unit.x(), unit.y(), sides, (rad * 0.8).max(0.0), rad, 0.0, &with_alpha(0.0), &with_alpha(0.7));

                Lines::stroke(1.0);
                Draw::color_c(&color);
                Lines::poly(unit.x(), unit.y(), sides, rad + 0.5);
                Draw::reset();

                let mut last = last_pos.unwrap_or(Vec2::new(unit.x(), unit.y()));

                if let Some(ctrl) = &ctrl {
                    if let Some(ai) = ctrl.controller_any().downcast_ref::<CommandAI>() {
                        // draw command queue
                        if ai.current_command().draw_target.get() && !ai.command_queue.borrow().is_empty() {
                            for next in ai.command_queue.borrow().iter() {
                                let np = Vec2::new(next.get_x(), next.get_y());
                                Drawf::limit_line_color(&last, &np, line_limit, line_limit, with_alpha(alpha));
                                last = np;

                                if let CommandPos::Vec(vec) = next {
                                    Drawf::square_color(vec.x, vec.y, 3.5, with_alpha(alpha));
                                } else {
                                    Drawf::target(np.x, np.y, 6.0, Pal::remove);
                                }
                            }
                        }

                        if let (Some(tp), true, Some(pay)) = (*ai.target_pos.borrow(), std::ptr::eq(ai.current_command(), crate::ai::unit_command::UnitCommand::loop_payload_command()), unit.as_payloadc()) {
                            Draw::color_ca(&color, 0.4 + Mathf::absin_time(5.0, 0.5));
                            let icon = if pay.has_payload() { crate::gen_::Icon::download() } else { crate::gen_::Icon::upload() };
                            let region = icon.as_texture_region_drawable().and_then(|t| t.get_region()).unwrap_or_default();
                            let (offset, size) = (11.0f32, 8.0f32);
                            Draw::rect_wh(&region, tp.x, tp.y + offset, size, size / region.ratio());

                            if let Some(first) = ai.command_queue.borrow().first() {
                                let icon = if !pay.has_payload() { crate::gen_::Icon::download() } else { crate::gen_::Icon::upload() };
                                let region = icon.as_texture_region_drawable().and_then(|t| t.get_region()).unwrap_or_default();
                                Draw::rect_wh(&region, first.get_x(), first.get_y() + offset, size, size / region.ratio());
                            }
                            Draw::color();
                        }
                    }
                }
            }

            if flying {
                let color = Pal::accent;
                for command_build in self.command_buildings.borrow().iter() {
                    Drawf::square(command_build.x(), command_build.y(), command_build.hit_size() / 1.4 + 1.0);
                    if let Some(cpos) = command_build.get_command_position() {
                        Drawf::limit_line_color(&**command_build, &cpos, command_build.hit_size() / 2.0, line_limit, { let mut c: Color = color; c.a = alpha; c });
                        Drawf::square_color(cpos.x, cpos.y, 3.5, { let mut c: Color = color; c.a = alpha; c });
                    }
                }
            }
        }

        Draw::reset();
    }

    /// `drawUnitSelection()`
    pub fn draw_unit_selection(&self) {
        use arc_core::graphics::g2d::{draw::Draw, fill::Fill};
        if self.command_rect.get() && self.command_mode.get() {
            let i = arc_core::core::Core::input();
            let (x2, y2) = (i.mouse_world_x(), i.mouse_world_y());
            let (cx, cy) = (self.command_rect_x.get(), self.command_rect_y.get());
            let units = self.selected_command_units(cx, cy, x2 - cx, y2 - cy);
            for unit in &units {
                self.draw_command_unit(unit);
            }
            if units.is_empty() {
                for build in self.selected_command_buildings(cx, cy, x2 - cx, y2 - cy) {
                    self.draw_command_building(&build);
                }
            }

            Draw::color_ca(&crate::graphics::pal::Pal::accent, 0.3);
            Fill::crect(cx, cy, x2 - cx, y2 - cy);
        }

        if self.command_mode.get() && !self.command_rect.get() {
            let i = arc_core::core::Core::input();
            if let Some(sel) = self.selected_command_unit(i.mouse_world_x(), i.mouse_world_y()) {
                let su = self.selected_units.borrow();
                if !(!self.multi_unit_select() && su.len() == 1 && su.iter().any(|u| Rc::ptr_eq(u, &sel))) {
                    drop(su);
                    self.draw_command_unit(&sel);
                }
            }
        }
    }

    /// `drawSelection(int x1, int y1, int x2, int y2, int maxLength, Color col1, Color col2, boolean withText)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_selection_full(&self, x1: i32, y1: i32, x2: i32, y2: i32, max_length: i32, col1: arc_core::graphics::color::Color, col2: arc_core::graphics::color::Color, with_text: bool) {
        use crate::input::placement::Placement;
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        let result = Placement::normalize_draw_area(crate::content::blocks::Blocks::air(), x1, y1, x2, y2, false, max_length, 1.0);

        Lines::stroke(2.0);

        Draw::color_c(&col1);
        Lines::rect(result.x, result.y - 1.0, result.x2 - result.x, result.y2 - result.y);
        Draw::color_c(&col2);
        Lines::rect(result.x, result.y, result.x2 - result.x, result.y2 - result.y);

        if with_text {
            let ts = Vars::tilesize as f32;
            let font = crate::ui::fonts::Fonts::outline();
            font.set_color(&col2);
            let ints = font.uses_integer_positions();
            font.set_use_integer_positions(false);
            let z = Draw::get_z();
            Draw::z(crate::graphics::layer::Layer::endPixeled);
            let scale = Vars::renderer().camerascale.get();
            font.get_data().set_scale(1.0 / scale);

            let width = ((result.x2 - result.x) / ts) as i32;
            let height = ((result.y2 - result.y) / ts) as i32;
            let area = width * height;
            let offset = 5.0 / scale * ts;
            let i = arc_core::core::Core::input();

            font.draw(
                &format!("{}x{} ({})", width, height, area),
                i.mouse_world_x() + if i.mouse_world_x() > x1 as f32 * ts { offset } else { -offset },
                i.mouse_world_y() + if i.mouse_world_y() > y1 as f32 * ts { offset } else { -offset },
            );

            font.set_color(&arc_core::graphics::color::Color::white);
            font.get_data().set_scale(1.0);
            font.set_use_integer_positions(ints);
            Draw::z(z);
        }
    }

    /// `drawSelection(int x1, int y1, int x2, int y2, int maxLength)`
    pub fn draw_selection(&self, x1: i32, y1: i32, x2: i32, y2: i32, max_length: i32) {
        use crate::graphics::pal::Pal;
        self.draw_selection_full(x1, y1, x2, y2, max_length, Pal::accentBack, Pal::accent, true);
    }

    /// `drawBreakSelection(int x1, int y1, int x2, int y2, int maxLength, boolean useSelectPlans)`
    pub fn draw_break_selection_plans(&self, x1: i32, y1: i32, x2: i32, y2: i32, max_length: i32, use_select_plans: bool) {
        use crate::graphics::pal::Pal;
        use crate::input::placement::Placement;
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        use arc_core::math::geom::rect::Rect;
        let player = Vars::player();
        let result = Placement::normalize_draw_area(crate::content::blocks::Blocks::air(), x1, y1, x2, y2, false, max_length, 1.0);
        let dresult = Placement::normalize_area(x1, y1, x2, y2, self.rotation.get(), false, max_length);

        for x in dresult.x..=dresult.x2 {
            for y in dresult.y..=dresult.y2 {
                let Some(tile) = Vars::world().tile_building(x, y) else { continue };
                if !self.valid_break(tile.x.get() as i32, tile.y.get() as i32) {
                    continue;
                }

                self.draw_breaking(tile.x.get() as i32, tile.y.get() as i32);
            }
        }

        let r1 = Rect::new(result.x, result.y, result.x2 - result.x, result.y2 - result.y);

        Draw::color_c(&Pal::remove);
        Lines::stroke(1.0);

        let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);
        if !player.dead() {
            let plans: Vec<_> = player.unit().expect("unit").plans().iter().cloned().collect();
            for plan in plans {
                if !plan.breaking.get() && plan.bounds(&mut r2).overlaps(&r1) {
                    self.draw_breaking_plan(&plan);
                }
            }
        }

        if use_select_plans {
            let plans: Vec<_> = self.select_plans.borrow().clone();
            for plan in plans {
                if !plan.breaking.get() && plan.bounds(&mut r2).overlaps(&r1) {
                    self.draw_breaking_plan(&plan);
                }
            }
        }

        for plan in player.team().data().plans.borrow().iter() {
            if plan.block.block().bounds(plan.x as i32, plan.y as i32, &mut r2).overlaps(&r1) {
                self.draw_selected(plan.x as i32, plan.y as i32, plan.block, Pal::remove);
            }
        }

        Lines::stroke(2.0);

        Draw::color_c(&Pal::removeBack);
        Lines::rect(result.x, result.y - 1.0, result.x2 - result.x, result.y2 - result.y);
        Draw::color_c(&Pal::remove);
        Lines::rect(result.x, result.y, result.x2 - result.x, result.y2 - result.y);
    }

    /// `drawBreakSelection(int x1, int y1, int x2, int y2, int maxLength)`
    pub fn draw_break_selection_length(&self, x1: i32, y1: i32, x2: i32, y2: i32, max_length: i32) {
        self.draw_break_selection_plans(x1, y1, x2, y2, max_length, true);
    }

    /// `drawBreakSelection(int x1, int y1, int x2, int y2)`
    pub fn draw_break_selection(&self, x1: i32, y1: i32, x2: i32, y2: i32) {
        self.draw_break_selection_length(x1, y1, x2, y2, Self::maxLength);
    }

    /// `drawRebuildSelection(int x1, int y1, int x2, int y2)`
    pub fn draw_rebuild_selection(&self, x1: i32, y1: i32, x2: i32, y2: i32) {
        use crate::graphics::pal::Pal;
        use crate::input::placement::Placement;
        use arc_core::math::geom::rect::Rect;
        self.draw_selection_full(x1, y1, x2, y2, 0, Pal::sapBulletBack, Pal::sapBullet, false);

        let result = Placement::normalize_draw_area(crate::content::blocks::Blocks::air(), x1, y1, x2, y2, false, 0, 1.0);

        let r1 = Rect::new(result.x, result.y, result.x2 - result.x, result.y2 - result.y);
        let mut r2 = Rect::new(0.0, 0.0, 0.0, 0.0);

        for plan in Vars::player().team().data().plans.borrow().iter() {
            if plan.block.block().bounds(plan.x as i32, plan.y as i32, &mut r2).overlaps(&r1) {
                self.draw_selected(plan.x as i32, plan.y as i32, plan.block, Pal::sapBullet);
            }
        }

        let dresult = Placement::normalize_area(x1, y1, x2, y2, self.rotation.get(), false, 999999999);

        let mut seen = std::collections::HashSet::new();
        for x in dresult.x..=dresult.x2 {
            for y in dresult.y..=dresult.y2 {
                let Some(tile) = Vars::world().tile_building(x, y) else { continue };
                if seen.insert(tile.pos()) && self.can_repair_derelict(Some(&tile)) {
                    self.draw_selected(tile.x.get() as i32, tile.y.get() as i32, tile.block(), Pal::sapBullet);
                }
            }
        }
    }
}
