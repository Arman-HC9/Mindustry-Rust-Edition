// port of: Mindustry-160.8/core/src/mindustry/ai/UnitCommand.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::input::key_bind::KeyBind;

use crate::ai::types::builder_ai::BuilderAI;
use crate::ai::types::miner_ai::MinerAI;
use crate::ai::types::repair_ai::RepairAI;
use crate::ai::unit_stance::UnitStance;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::mappable_content::MappableContent;
use crate::entities::units::ai_controller::AIControllerT;
use crate::gen_::Unitc;
use crate::input::binding::Binding;

/// `Func<Unit, AIController>`
pub type CommandControllerFn = Rc<dyn Fn(&dyn Unitc) -> Option<Rc<dyn AIControllerT>>>;

/// Defines a pattern of behavior that an RTS-controlled unit should follow. Shows up in the command UI.
pub struct UnitCommand {
    pub mappable: MappableContent,
    /// Name of UI icon (from Icon class).
    pub icon: String,
    /// Controller that this unit will use when this command is used. Return None for "default" behavior.
    pub controller: CommandControllerFn,
    /// If true, this unit will automatically switch away to the move command when given a position.
    pub switch_to_move: Cell<bool>,
    /// Whether to draw the movement/attack target.
    pub draw_target: Cell<bool>,
    /// Whether to reset targets when switching to or from this command.
    pub reset_target: Cell<bool>,
    /// Whether to snap the command destination to ally buildings.
    pub snap_to_building: Cell<bool>,
    /// If true, the unit will arrive at this command's exact endpoint.
    pub exact_arrival: Cell<bool>,
    /// If true, this command refreshes the list of stances when selected TODO: do not use, this will likely be removed later!
    pub refresh_on_select: Cell<bool>,
    /// Key to press for this command.
    pub keybind: RefCell<Option<Rc<KeyBind>>>,
    /// Extra stances that are available when this command is selected. These ignore incompatibleStances.
    pub extra_stances: RefCell<Vec<&'static UnitStance>>,
}

impl std::ops::Deref for UnitCommand {
    type Target = MappableContent;

    fn deref(&self) -> &MappableContent {
        &self.mappable
    }
}

crate::impl_content!(UnitCommand, mappable, UnitCommand::VT);

crate::content_statics! {
    UnitCommand {
        move_command move_command_opt set_move_command: &'static UnitCommand,
        repair_command repair_command_opt set_repair_command: &'static UnitCommand,
        rebuild_command rebuild_command_opt set_rebuild_command: &'static UnitCommand,
        assist_command assist_command_opt set_assist_command: &'static UnitCommand,
        mine_command mine_command_opt set_mine_command: &'static UnitCommand,
        enter_payload_command enter_payload_command_opt set_enter_payload_command: &'static UnitCommand,
        load_units_command load_units_command_opt set_load_units_command: &'static UnitCommand,
        load_blocks_command load_blocks_command_opt set_load_blocks_command: &'static UnitCommand,
        unload_payload_command unload_payload_command_opt set_unload_payload_command: &'static UnitCommand,
        loop_payload_command loop_payload_command_opt set_loop_payload_command: &'static UnitCommand,
    }
}

impl UnitCommand {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.ai.UnitCommand",
        get_content_type: |_| ContentType::unitCommand,
        to_string: |c| format!("UnitCommand:{}", UnitCommand::of(c).name),
        ..MappableContent::VT
    };

    /// `(UnitCommand)content`
    pub fn of(this: &dyn ContentT) -> &UnitCommand {
        this.find_class::<UnitCommand>().unwrap_or_else(|| panic!("ClassCastException: not a UnitCommand"))
    }

    /// `UnitCommand(String name, String icon, Func<Unit, AIController> controller)`
    pub fn new(name: &str, icon: &str, controller: Option<CommandControllerFn>) -> &'static UnitCommand {
        let controller = controller.unwrap_or_else(|| Rc::new(|_| None));
        let c = leak(UnitCommand {
            mappable: MappableContent::new_part(name),
            icon: icon.to_string(),
            controller,
            switch_to_move: Cell::new(true),
            draw_target: Cell::new(false),
            reset_target: Cell::new(true),
            snap_to_building: Cell::new(false),
            exact_arrival: Cell::new(false),
            refresh_on_select: Cell::new(false),
            keybind: RefCell::new(None),
            extra_stances: RefCell::new(Vec::new()),
        });
        MappableContent::init(c);
        c
    }

    /// `UnitCommand(String name, String icon, KeyBind keybind, Func<Unit, AIController> controller)`
    pub fn new_keybind(name: &str, icon: &str, keybind: Option<Rc<KeyBind>>, controller: Option<CommandControllerFn>) -> &'static UnitCommand {
        let c = Self::new(name, icon, controller);
        *c.keybind.borrow_mut() = keybind;
        c
    }

    /// `localized()`
    pub fn localized(&self) -> String {
        Core::bundle().get(&format!("command.{}", self.name))
    }

    /// `getIcon()`
    pub fn get_icon(&self) -> arc_core::scene::style::drawable::DrawableRef {
        crate::gen_::Icon::icons().get(&self.icon.to_string()).cloned().unwrap_or_else(crate::gen_::Icon::cancel)
    }

    /// `getEmoji()`
    pub fn get_emoji(&self) -> u16 {
        crate::gen_::Iconc::codes().get_or(&self.icon.to_string(), crate::gen_::Iconc::cancel as i32) as u16
    }

    /// `loadAll()`
    pub fn load_all() {
        let c = Self::new_keybind("move", "right", Some(Binding::unit_command_move()), None);
        c.draw_target.set(true);
        c.reset_target.set(false);
        Self::set_move_command(c);

        Self::set_repair_command(Self::new_keybind(
            "repair",
            "modeSurvival",
            Some(Binding::unit_command_repair()),
            Some(Rc::new(|_| Some(RepairAI::new()))),
        ));
        Self::set_rebuild_command(Self::new_keybind(
            "rebuild",
            "hammer",
            Some(Binding::unit_command_rebuild()),
            Some(Rc::new(|_| Some(BuilderAI::new()))),
        ));
        Self::set_assist_command(Self::new_keybind(
            "assist",
            "players",
            Some(Binding::unit_command_assist()),
            Some(Rc::new(|_| {
                let ai = BuilderAI::new();
                ai.only_assist.set(true);
                Some(ai)
            })),
        ));

        let c = Self::new_keybind(
            "mine",
            "production",
            Some(Binding::unit_command_mine()),
            Some(Rc::new(|_| Some(MinerAI::new()))),
        );
        c.refresh_on_select.set(true);
        Self::set_mine_command(c);

        let c = Self::new_keybind("enterPayload", "downOpen", Some(Binding::unit_command_enter_payload()), None);
        c.switch_to_move.set(false);
        c.draw_target.set(true);
        c.reset_target.set(false);
        c.snap_to_building.set(true);
        Self::set_enter_payload_command(c);

        let c = Self::new_keybind("loadUnits", "upload", Some(Binding::unit_command_load_units()), None);
        c.switch_to_move.set(false);
        c.draw_target.set(true);
        c.reset_target.set(false);
        Self::set_load_units_command(c);

        let c = Self::new_keybind("loadBlocks", "up", Some(Binding::unit_command_load_blocks()), None);
        c.switch_to_move.set(false);
        c.draw_target.set(true);
        c.reset_target.set(false);
        c.exact_arrival.set(true);
        Self::set_load_blocks_command(c);

        let c = Self::new_keybind("unloadPayload", "download", Some(Binding::unit_command_unload_payload()), None);
        c.switch_to_move.set(false);
        c.draw_target.set(true);
        c.reset_target.set(false);
        Self::set_unload_payload_command(c);

        let c = Self::new_keybind("loopPayload", "resize", Some(Binding::unit_command_loop_payload()), None);
        c.switch_to_move.set(false);
        c.draw_target.set(true);
        c.reset_target.set(false);
        Self::set_loop_payload_command(c);
    }
}
