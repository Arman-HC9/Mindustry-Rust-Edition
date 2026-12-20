// port of: Mindustry-160.8/core/src/mindustry/ai/UnitStance.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::input::key_bind::KeyBind;
use arc_core::struct_::bits::Bits;

use crate::ai::item_unit_stance::ItemUnitStance;
use crate::ai::unit_command::UnitCommand;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::mappable_content::MappableContent;
use crate::input::binding::Binding;
use crate::vars::Vars;

/// `UnitStance`
pub struct UnitStance {
    pub mappable: MappableContent,
    /// Name of UI icon (from Icon class).
    pub icon: RefCell<String>,
    /// Key to press for this stance.
    pub keybind: RefCell<Option<Rc<KeyBind>>>,
    /// Commands that are mutually exclusive to this stance. This is used for convenience, for writing only!
    pub incompatible_commands: RefCell<Vec<&'static UnitCommand>>,
    /// Stances that are mutually exclusive to this stance. This is used for convenience, for writing only!
    pub incompatible_stances: RefCell<Vec<&'static UnitStance>>,
    /// If true, this stance can be toggled on or off.
    pub toggle: Cell<bool>,
    /// Incompatible stances as a bitset for easier operations. This is where incompatibility is actually stored.
    pub incompatible_stance_bits: RefCell<Bits>,
    pub incompatible_command_bits: RefCell<Bits>,
}

impl std::ops::Deref for UnitStance {
    type Target = MappableContent;

    fn deref(&self) -> &MappableContent {
        &self.mappable
    }
}

crate::impl_content!(UnitStance, mappable, UnitStance::VT);

crate::content_statics! {
    UnitStance {
        stop stop_opt set_stop: &'static UnitStance,
        hold_fire hold_fire_opt set_hold_fire: &'static UnitStance,
        pursue_target pursue_target_opt set_pursue_target: &'static UnitStance,
        patrol patrol_opt set_patrol: &'static UnitStance,
        ram ram_opt set_ram: &'static UnitStance,
        boost boost_opt set_boost: &'static UnitStance,
        hold_position hold_position_opt set_hold_position: &'static UnitStance,
        mine_auto mine_auto_opt set_mine_auto: &'static UnitStance,
    }
}

impl UnitStance {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.ai.UnitStance",
        init: Self::init_vt,
        get_content_type: |_| ContentType::unitStance,
        to_string: |c| format!("UnitStance:{}", UnitStance::of(c).name),
        ..MappableContent::VT
    };

    /// `(UnitStance)content`
    pub fn of(this: &dyn ContentT) -> &UnitStance {
        this.find_class::<UnitStance>().unwrap_or_else(|| panic!("ClassCastException: not a UnitStance"))
    }

    /// The fields of `UnitStance(String name, String icon, KeyBind keybind, boolean toggle)`.
    pub fn new_part(name: &str, icon: &str, keybind: Option<Rc<KeyBind>>, toggle: bool) -> UnitStance {
        UnitStance {
            mappable: MappableContent::new_part(name),
            icon: RefCell::new(icon.to_string()),
            keybind: RefCell::new(keybind),
            incompatible_commands: RefCell::new(Vec::new()),
            incompatible_stances: RefCell::new(Vec::new()),
            toggle: Cell::new(toggle),
            incompatible_stance_bits: RefCell::new(Bits::new()),
            incompatible_command_bits: RefCell::new(Bits::new()),
        }
    }

    /// `UnitStance(String name, String icon, KeyBind keybind, boolean toggle)`
    pub fn new_toggle(name: &str, icon: &str, keybind: Option<Rc<KeyBind>>, toggle: bool) -> &'static UnitStance {
        let s = leak(Self::new_part(name, icon, keybind, toggle));
        MappableContent::init(s);
        s
    }

    /// `UnitStance(String name, String icon, KeyBind keybind)`
    pub fn new(name: &str, icon: &str, keybind: Option<Rc<KeyBind>>) -> &'static UnitStance {
        Self::new_toggle(name, icon, keybind, true)
    }

    /// `init()`
    fn init_vt(this: &dyn ContentT) {
        (MappableContent::VT.init)(this);
        let me = Self::of(this);

        for stance in me.incompatible_stances.borrow().iter() {
            if std::ptr::eq(*stance, me) {
                continue;
            }
            me.incompatible_stance_bits.borrow_mut().set(stance.id.get() as i32);
            stance.incompatible_stance_bits.borrow_mut().set(me.id.get() as i32);
        }

        for command in me.incompatible_commands.borrow().iter() {
            me.incompatible_command_bits.borrow_mut().set(command.id.get() as i32);
        }
    }

    /// `isCompatible(@Nullable UnitCommand other)`
    pub fn is_compatible(&self, other: Option<&UnitCommand>) -> bool {
        other.is_none_or(|o| !self.incompatible_command_bits.borrow().get(o.id.get() as i32))
    }

    /// `localized()` (overridden by ItemUnitStance)
    pub fn localized(this: &dyn ContentT) -> String {
        if let Some(item) = this.find_class::<ItemUnitStance>() {
            return item.localized();
        }
        Core::bundle().get(&format!("stance.{}", Self::of(this).name))
    }

    /// `getIcon()` (overridden by ItemUnitStance)
    pub fn get_icon(this: &dyn ContentT) -> arc_core::scene::style::drawable::DrawableRef {
        if let Some(item) = this.find_class::<ItemUnitStance>() {
            return item.get_icon();
        }
        crate::gen_::Icon::icons().get(&Self::of(this).icon.borrow().clone()).cloned().unwrap_or_else(crate::gen_::Icon::cancel)
    }

    /// `getEmoji()`
    pub fn get_emoji(&self) -> u16 {
        crate::gen_::Iconc::codes().get_or(&self.icon.borrow().clone(), crate::gen_::Iconc::cancel as i32) as u16
    }

    /// `loadAll()`
    pub fn load_all() {
        Self::set_stop(Self::new_toggle("stop", "cancel", Some(Binding::cancel_orders()), false));
        Self::set_hold_fire(Self::new("holdfire", "none", Some(Binding::unit_stance_hold_fire())));
        Self::set_pursue_target(Self::new("pursuetarget", "right", Some(Binding::unit_stance_pursue_target())));

        let s = Self::new("patrol", "refresh", Some(Binding::unit_stance_patrol()));
        s.incompatible_commands.borrow_mut().extend([UnitCommand::repair_command(), UnitCommand::assist_command(), UnitCommand::rebuild_command()]);
        Self::set_patrol(s);

        Self::set_ram(Self::new("ram", "rightOpen", Some(Binding::unit_stance_ram())));

        let s = Self::new("boost", "up", Some(Binding::unit_stance_boost()));
        s.incompatible_commands.borrow_mut().extend([UnitCommand::rebuild_command(), UnitCommand::repair_command(), UnitCommand::assist_command(), UnitCommand::enter_payload_command()]);
        Self::set_boost(s);

        Self::set_hold_position(Self::new("holdposition", "effect", Some(Binding::unit_stance_hold_position())));
        Self::set_mine_auto(Self::new_toggle("mineauto", "settings", None, false));

        let items = Vars::content().items().clone();
        for item in items {
            ItemUnitStance::new(item);
        }

        for c in [UnitCommand::repair_command(), UnitCommand::assist_command(), UnitCommand::rebuild_command()] {
            c.extra_stances.borrow_mut().push(Self::hold_position());
        }
    }

    /// `loadAfterMods()`
    pub fn load_after_mods() {
        // load stances for mod items
        let items = Vars::content().items().clone();
        for item in items {
            if ItemUnitStance::get_by_item(Some(item)).is_none() {
                ItemUnitStance::new(item);
            }
        }
    }
}
