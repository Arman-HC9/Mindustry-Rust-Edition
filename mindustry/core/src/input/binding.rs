// port of: Mindustry-160.8/core/src/mindustry/input/Binding.java

//! Port notes: the `static final` key binds are created together, in declaration order (their registration order is
//! the order of `KeyBind.all()`), on first access; key binds are `Rc` (thread_local, like arc's `KeyBind`).

use std::rc::Rc;

use arc_core::input::key_bind::{Axis, KeyBind};
use arc_core::input::key_code::KeyCode;

use crate::vars::Vars;

struct Bindings {
    move_x: Rc<KeyBind>,
    move_y: Rc<KeyBind>,
    mouse_move: Rc<KeyBind>,
    pan: Rc<KeyBind>,
    boost: Rc<KeyBind>,
    respawn: Rc<KeyBind>,
    control: Rc<KeyBind>,
    select: Rc<KeyBind>,
    deselect: Rc<KeyBind>,
    break_block: Rc<KeyBind>,
    pickup_cargo: Rc<KeyBind>,
    drop_cargo: Rc<KeyBind>,
    clear_building: Rc<KeyBind>,
    pause_building: Rc<KeyBind>,
    rotate: Rc<KeyBind>,
    rotate_placed: Rc<KeyBind>,
    diagonal_placement: Rc<KeyBind>,
    pick: Rc<KeyBind>,
    ping: Rc<KeyBind>,
    rebuild_select: Rc<KeyBind>,
    schematic_select: Rc<KeyBind>,
    schematic_flip_x: Rc<KeyBind>,
    schematic_flip_y: Rc<KeyBind>,
    schematic_menu: Rc<KeyBind>,
    command_mode: Rc<KeyBind>,
    command_queue: Rc<KeyBind>,
    create_control_group: Rc<KeyBind>,
    select_all_units: Rc<KeyBind>,
    select_all_unit_factories: Rc<KeyBind>,
    select_all_unit_transport: Rc<KeyBind>,
    select_across_screen: Rc<KeyBind>,
    cancel_orders: Rc<KeyBind>,
    unit_stance_hold_fire: Rc<KeyBind>,
    unit_stance_pursue_target: Rc<KeyBind>,
    unit_stance_patrol: Rc<KeyBind>,
    unit_stance_ram: Rc<KeyBind>,
    unit_stance_boost: Rc<KeyBind>,
    unit_stance_hold_position: Rc<KeyBind>,
    unit_command_move: Rc<KeyBind>,
    unit_command_repair: Rc<KeyBind>,
    unit_command_rebuild: Rc<KeyBind>,
    unit_command_assist: Rc<KeyBind>,
    unit_command_mine: Rc<KeyBind>,
    unit_command_enter_payload: Rc<KeyBind>,
    unit_command_load_units: Rc<KeyBind>,
    unit_command_load_blocks: Rc<KeyBind>,
    unit_command_unload_payload: Rc<KeyBind>,
    unit_command_loop_payload: Rc<KeyBind>,
    category_prev: Rc<KeyBind>,
    category_next: Rc<KeyBind>,
    block_select_left: Rc<KeyBind>,
    block_select_right: Rc<KeyBind>,
    block_select_up: Rc<KeyBind>,
    block_select_down: Rc<KeyBind>,
    block_select01: Rc<KeyBind>,
    block_select02: Rc<KeyBind>,
    block_select03: Rc<KeyBind>,
    block_select04: Rc<KeyBind>,
    block_select05: Rc<KeyBind>,
    block_select06: Rc<KeyBind>,
    block_select07: Rc<KeyBind>,
    block_select08: Rc<KeyBind>,
    block_select09: Rc<KeyBind>,
    block_select10: Rc<KeyBind>,
    zoom: Rc<KeyBind>,
    detach_camera: Rc<KeyBind>,
    teleport_cursor: Rc<KeyBind>,
    menu: Rc<KeyBind>,
    fullscreen: Rc<KeyBind>,
    pause: Rc<KeyBind>,
    skip_wave: Rc<KeyBind>,
    minimap: Rc<KeyBind>,
    research: Rc<KeyBind>,
    planet_map: Rc<KeyBind>,
    block_info: Rc<KeyBind>,
    toggle_menus: Rc<KeyBind>,
    screenshot: Rc<KeyBind>,
    toggle_power_lines: Rc<KeyBind>,
    toggle_block_status: Rc<KeyBind>,
    player_list: Rc<KeyBind>,
    chat: Rc<KeyBind>,
    chat_history_prev: Rc<KeyBind>,
    chat_history_next: Rc<KeyBind>,
    chat_scroll: Rc<KeyBind>,
    chat_mode: Rc<KeyBind>,
    console: Rc<KeyBind>,
    debug_hitboxes: Rc<KeyBind>,
    performance_metrics: Rc<KeyBind>,
}

thread_local! {
    static BINDINGS: Bindings = Bindings {
            move_x: KeyBind::add_category("move_x", Axis::new_axis(KeyCode::a, KeyCode::d), "general"),
            move_y: KeyBind::add("move_y", Axis::new_axis(KeyCode::s, KeyCode::w)),
            mouse_move: KeyBind::add("mouse_move", KeyCode::mouseBack),
            pan: KeyBind::add("pan", KeyCode::mouseForward),
            boost: KeyBind::add("boost", KeyCode::shiftLeft),
            respawn: KeyBind::add("respawn", KeyCode::v),
            control: KeyBind::add("control", KeyCode::controlLeft),
            select: KeyBind::add("select", KeyCode::mouseLeft),
            deselect: KeyBind::add("deselect", KeyCode::mouseRight),
            break_block: KeyBind::add("break_block", KeyCode::mouseRight),
            pickup_cargo: KeyBind::add("pickupCargo", KeyCode::leftBracket),
            drop_cargo: KeyBind::add("dropCargo", KeyCode::rightBracket),
            clear_building: KeyBind::add("clear_building", KeyCode::q),
            pause_building: KeyBind::add("pause_building", KeyCode::e),
            rotate: KeyBind::add("rotate", Axis::new_key(KeyCode::scroll)),
            rotate_placed: KeyBind::add("rotateplaced", KeyCode::r),
            diagonal_placement: KeyBind::add("diagonal_placement", KeyCode::controlLeft),
            pick: KeyBind::add("pick", KeyCode::mouseMiddle),
            ping: KeyBind::add("ping", KeyCode::p),
            rebuild_select: KeyBind::add("rebuild_select", KeyCode::b),
            schematic_select: KeyBind::add("schematic_select", KeyCode::f),
            schematic_flip_x: KeyBind::add("schematic_flip_x", KeyCode::z),
            schematic_flip_y: KeyBind::add("schematic_flip_y", KeyCode::x),
            schematic_menu: KeyBind::add("schematic_menu", KeyCode::t),
            command_mode: KeyBind::add_category("command_mode", KeyCode::shiftLeft, "command"),
            command_queue: KeyBind::add("command_queue", KeyCode::mouseMiddle),
            create_control_group: KeyBind::add("create_control_group", KeyCode::controlLeft),
            select_all_units: KeyBind::add("select_all_units", KeyCode::g),
            select_all_unit_factories: KeyBind::add("select_all_unit_factories", KeyCode::h),
            select_all_unit_transport: KeyBind::add("select_all_unit_transport", KeyCode::unset),
            select_across_screen: KeyBind::add("select_across_screen", KeyCode::altLeft),
            cancel_orders: KeyBind::add("cancel_orders", KeyCode::unset),
            unit_stance_hold_fire: KeyBind::add("unit_stance_hold_fire", KeyCode::unset),
            unit_stance_pursue_target: KeyBind::add("unit_stance_pursue_target", KeyCode::unset),
            unit_stance_patrol: KeyBind::add("unit_stance_patrol", KeyCode::unset),
            unit_stance_ram: KeyBind::add("unit_stance_ram", KeyCode::unset),
            unit_stance_boost: KeyBind::add("unit_stance_boost", KeyCode::unset),
            unit_stance_hold_position: KeyBind::add("unit_stance_hold_position", KeyCode::unset),
            unit_command_move: KeyBind::add("unit_command_move", KeyCode::unset),
            unit_command_repair: KeyBind::add("unit_command_repair", KeyCode::unset),
            unit_command_rebuild: KeyBind::add("unit_command_rebuild", KeyCode::unset),
            unit_command_assist: KeyBind::add("unit_command_assist", KeyCode::unset),
            unit_command_mine: KeyBind::add("unit_command_mine", KeyCode::unset),
            unit_command_enter_payload: KeyBind::add("unit_command_enter_payload", KeyCode::unset),
            unit_command_load_units: KeyBind::add("unit_command_load_units", KeyCode::unset),
            unit_command_load_blocks: KeyBind::add("unit_command_load_blocks", KeyCode::unset),
            unit_command_unload_payload: KeyBind::add("unit_command_unload_payload", KeyCode::unset),
            unit_command_loop_payload: KeyBind::add("unit_command_loop_payload", KeyCode::unset),
            category_prev: KeyBind::add_category("category_prev", KeyCode::comma, "blocks"),
            category_next: KeyBind::add("category_next", KeyCode::period),
            block_select_left: KeyBind::add("block_select_left", KeyCode::left),
            block_select_right: KeyBind::add("block_select_right", KeyCode::right),
            block_select_up: KeyBind::add("block_select_up", KeyCode::up),
            block_select_down: KeyBind::add("block_select_down", KeyCode::down),
            block_select01: KeyBind::add("block_select_01", KeyCode::num1),
            block_select02: KeyBind::add("block_select_02", KeyCode::num2),
            block_select03: KeyBind::add("block_select_03", KeyCode::num3),
            block_select04: KeyBind::add("block_select_04", KeyCode::num4),
            block_select05: KeyBind::add("block_select_05", KeyCode::num5),
            block_select06: KeyBind::add("block_select_06", KeyCode::num6),
            block_select07: KeyBind::add("block_select_07", KeyCode::num7),
            block_select08: KeyBind::add("block_select_08", KeyCode::num8),
            block_select09: KeyBind::add("block_select_09", KeyCode::num9),
            block_select10: KeyBind::add("block_select_10", KeyCode::num0),
            zoom: KeyBind::add_category("zoom", Axis::new_key(KeyCode::scroll), "view"),
            detach_camera: KeyBind::add("detach_camera", KeyCode::unset),
            teleport_cursor: KeyBind::add("teleport_cursor", KeyCode::unset),
            menu: KeyBind::add("menu", if Vars::android() { KeyCode::back } else { KeyCode::escape }),
            fullscreen: KeyBind::add("fullscreen", KeyCode::f11),
            pause: KeyBind::add("pause", KeyCode::space),
            skip_wave: KeyBind::add("skip_wave", KeyCode::unset),
            minimap: KeyBind::add("minimap", KeyCode::m),
            research: KeyBind::add("research", KeyCode::j),
            planet_map: KeyBind::add("planet_map", KeyCode::n),
            block_info: KeyBind::add("block_info", KeyCode::f1),
            toggle_menus: KeyBind::add("toggle_menus", KeyCode::c),
            screenshot: KeyBind::add("screenshot", KeyCode::f12),
            toggle_power_lines: KeyBind::add("toggle_power_lines", KeyCode::f5),
            toggle_block_status: KeyBind::add("toggle_block_status", KeyCode::f6),
            player_list: KeyBind::add_category("player_list", KeyCode::tab, "multiplayer"),
            chat: KeyBind::add("chat", KeyCode::enter),
            chat_history_prev: KeyBind::add("chat_history_prev", KeyCode::up),
            chat_history_next: KeyBind::add("chat_history_next", KeyCode::down),
            chat_scroll: KeyBind::add("chat_scroll", Axis::new_key(KeyCode::scroll)),
            chat_mode: KeyBind::add("chat_mode", KeyCode::tab),
            console: KeyBind::add("console", KeyCode::f8),
            debug_hitboxes: KeyBind::add("debug_hitboxes", KeyCode::unset),
            performance_metrics: KeyBind::add("performance_metrics", KeyCode::unset),
    };
}

/// `Binding`
pub struct Binding;

impl Binding {
    /// dummy static class initializer
    /// `init()`
    pub fn init() {
        BINDINGS.with(|_| {});
    }

    /// `moveX`
    pub fn move_x() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.move_x.clone())
    }

    /// `moveY`
    pub fn move_y() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.move_y.clone())
    }

    /// `mouseMove`
    pub fn mouse_move() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.mouse_move.clone())
    }

    /// `pan`
    pub fn pan() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.pan.clone())
    }

    /// `boost`
    pub fn boost() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.boost.clone())
    }

    /// `respawn`
    pub fn respawn() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.respawn.clone())
    }

    /// `control`
    pub fn control() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.control.clone())
    }

    /// `select`
    pub fn select() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.select.clone())
    }

    /// `deselect`
    pub fn deselect() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.deselect.clone())
    }

    /// `breakBlock`
    pub fn break_block() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.break_block.clone())
    }

    /// `pickupCargo`
    pub fn pickup_cargo() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.pickup_cargo.clone())
    }

    /// `dropCargo`
    pub fn drop_cargo() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.drop_cargo.clone())
    }

    /// `clearBuilding`
    pub fn clear_building() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.clear_building.clone())
    }

    /// `pauseBuilding`
    pub fn pause_building() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.pause_building.clone())
    }

    /// `rotate`
    pub fn rotate() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.rotate.clone())
    }

    /// `rotatePlaced`
    pub fn rotate_placed() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.rotate_placed.clone())
    }

    /// `diagonalPlacement`
    pub fn diagonal_placement() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.diagonal_placement.clone())
    }

    /// `pick`
    pub fn pick() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.pick.clone())
    }

    /// `ping`
    pub fn ping() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.ping.clone())
    }

    /// `rebuildSelect`
    pub fn rebuild_select() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.rebuild_select.clone())
    }

    /// `schematicSelect`
    pub fn schematic_select() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.schematic_select.clone())
    }

    /// `schematicFlipX`
    pub fn schematic_flip_x() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.schematic_flip_x.clone())
    }

    /// `schematicFlipY`
    pub fn schematic_flip_y() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.schematic_flip_y.clone())
    }

    /// `schematicMenu`
    pub fn schematic_menu() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.schematic_menu.clone())
    }

    /// `commandMode`
    pub fn command_mode() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.command_mode.clone())
    }

    /// `commandQueue`
    pub fn command_queue() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.command_queue.clone())
    }

    /// `createControlGroup`
    pub fn create_control_group() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.create_control_group.clone())
    }

    /// `selectAllUnits`
    pub fn select_all_units() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.select_all_units.clone())
    }

    /// `selectAllUnitFactories`
    pub fn select_all_unit_factories() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.select_all_unit_factories.clone())
    }

    /// `selectAllUnitTransport`
    pub fn select_all_unit_transport() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.select_all_unit_transport.clone())
    }

    /// `selectAcrossScreen`
    pub fn select_across_screen() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.select_across_screen.clone())
    }

    /// `cancelOrders`
    pub fn cancel_orders() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.cancel_orders.clone())
    }

    /// `unitStanceHoldFire`
    pub fn unit_stance_hold_fire() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_stance_hold_fire.clone())
    }

    /// `unitStancePursueTarget`
    pub fn unit_stance_pursue_target() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_stance_pursue_target.clone())
    }

    /// `unitStancePatrol`
    pub fn unit_stance_patrol() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_stance_patrol.clone())
    }

    /// `unitStanceRam`
    pub fn unit_stance_ram() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_stance_ram.clone())
    }

    /// `unitStanceBoost`
    pub fn unit_stance_boost() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_stance_boost.clone())
    }

    /// `unitStanceHoldPosition`
    pub fn unit_stance_hold_position() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_stance_hold_position.clone())
    }

    /// `unitCommandMove`
    pub fn unit_command_move() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_move.clone())
    }

    /// `unitCommandRepair`
    pub fn unit_command_repair() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_repair.clone())
    }

    /// `unitCommandRebuild`
    pub fn unit_command_rebuild() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_rebuild.clone())
    }

    /// `unitCommandAssist`
    pub fn unit_command_assist() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_assist.clone())
    }

    /// `unitCommandMine`
    pub fn unit_command_mine() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_mine.clone())
    }

    /// `unitCommandEnterPayload`
    pub fn unit_command_enter_payload() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_enter_payload.clone())
    }

    /// `unitCommandLoadUnits`
    pub fn unit_command_load_units() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_load_units.clone())
    }

    /// `unitCommandLoadBlocks`
    pub fn unit_command_load_blocks() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_load_blocks.clone())
    }

    /// `unitCommandUnloadPayload`
    pub fn unit_command_unload_payload() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_unload_payload.clone())
    }

    /// `unitCommandLoopPayload`
    pub fn unit_command_loop_payload() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.unit_command_loop_payload.clone())
    }

    /// `categoryPrev`
    pub fn category_prev() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.category_prev.clone())
    }

    /// `categoryNext`
    pub fn category_next() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.category_next.clone())
    }

    /// `blockSelectLeft`
    pub fn block_select_left() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select_left.clone())
    }

    /// `blockSelectRight`
    pub fn block_select_right() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select_right.clone())
    }

    /// `blockSelectUp`
    pub fn block_select_up() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select_up.clone())
    }

    /// `blockSelectDown`
    pub fn block_select_down() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select_down.clone())
    }

    /// `blockSelect01`
    pub fn block_select01() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select01.clone())
    }

    /// `blockSelect02`
    pub fn block_select02() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select02.clone())
    }

    /// `blockSelect03`
    pub fn block_select03() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select03.clone())
    }

    /// `blockSelect04`
    pub fn block_select04() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select04.clone())
    }

    /// `blockSelect05`
    pub fn block_select05() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select05.clone())
    }

    /// `blockSelect06`
    pub fn block_select06() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select06.clone())
    }

    /// `blockSelect07`
    pub fn block_select07() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select07.clone())
    }

    /// `blockSelect08`
    pub fn block_select08() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select08.clone())
    }

    /// `blockSelect09`
    pub fn block_select09() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select09.clone())
    }

    /// `blockSelect10`
    pub fn block_select10() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_select10.clone())
    }

    /// `zoom`
    pub fn zoom() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.zoom.clone())
    }

    /// `detachCamera`
    pub fn detach_camera() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.detach_camera.clone())
    }

    /// `teleportCursor`
    pub fn teleport_cursor() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.teleport_cursor.clone())
    }

    /// `menu`
    pub fn menu() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.menu.clone())
    }

    /// `fullscreen`
    pub fn fullscreen() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.fullscreen.clone())
    }

    /// `pause`
    pub fn pause() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.pause.clone())
    }

    /// `skipWave`
    pub fn skip_wave() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.skip_wave.clone())
    }

    /// `minimap`
    pub fn minimap() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.minimap.clone())
    }

    /// `research`
    pub fn research() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.research.clone())
    }

    /// `planetMap`
    pub fn planet_map() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.planet_map.clone())
    }

    /// `blockInfo`
    pub fn block_info() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.block_info.clone())
    }

    /// `toggleMenus`
    pub fn toggle_menus() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.toggle_menus.clone())
    }

    /// `screenshot`
    pub fn screenshot() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.screenshot.clone())
    }

    /// `togglePowerLines`
    pub fn toggle_power_lines() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.toggle_power_lines.clone())
    }

    /// `toggleBlockStatus`
    pub fn toggle_block_status() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.toggle_block_status.clone())
    }

    /// `playerList`
    pub fn player_list() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.player_list.clone())
    }

    /// `chat`
    pub fn chat() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.chat.clone())
    }

    /// `chatHistoryPrev`
    pub fn chat_history_prev() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.chat_history_prev.clone())
    }

    /// `chatHistoryNext`
    pub fn chat_history_next() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.chat_history_next.clone())
    }

    /// `chatScroll`
    pub fn chat_scroll() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.chat_scroll.clone())
    }

    /// `chatMode`
    pub fn chat_mode() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.chat_mode.clone())
    }

    /// `console`
    pub fn console() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.console.clone())
    }

    /// `debugHitboxes`
    pub fn debug_hitboxes() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.debug_hitboxes.clone())
    }

    /// `performanceMetrics`
    pub fn performance_metrics() -> Rc<KeyBind> {
        BINDINGS.with(|b| b.performance_metrics.clone())
    }
}
