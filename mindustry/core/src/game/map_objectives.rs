// port of: Mindustry-160.8/core/src/mindustry/game/MapObjectives.java

//! Handles and executes in-map objectives.
//!
//! Port notes: Java's class hierarchy (`MapObjective` and its subclasses, `ObjectiveMarker` and its subclasses) is a set of
//! `#[derive(Reflect)]` structs whose base fields are declared first by the [`objective_struct!`]/[`marker_struct!`] macros
//! (the order of `Json.writeFields`: superclass fields first); the instances are shared `Obj` values and the base
//! behavior goes through the [`MapObjectiveT`]/[`ObjectiveMarkerT`] traits (the dispatch downcasts the `Obj`).

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::interp::{pow2Out, Interp};
use arc_core::scene::ui::layout::scl::Scl;
use crate::entities::comp::world_label_comp::WorldLabelComp;
use crate::graphics::pal::Pal;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::rt::message_format::FmtArg;
use arc_core::rt::reflect::{self as r, Class, ClassOf, FromValue, HasClass, Obj, Reflect, ToValue, Value};
use arc_core::util::serialization::json::{JResult, Json, JsonSerializable};
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;
use mindustry_attrs::Reflect;

use crate::content::blocks::Blocks;
use crate::content::items::Items;
use crate::content::unit_types::UnitTypes;
use crate::ctype::content::{Content, ContentRef, ContentT};
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::team::Team;
use crate::logic::l_executor::LExecutor;
use crate::logic::l_marker_control::LMarkerControl;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::Block;

/// `mindustry.game.MapObjectives.MapObjective` for reflection.
pub static MAP_OBJECTIVE_CLASS: Class = Class::plain("mindustry.game.MapObjectives$MapObjective", Some(&r::OBJECT));
/// `mindustry.game.MapObjectives.ObjectiveMarker` for reflection.
pub static OBJECTIVE_MARKER_CLASS: Class =
    Class { array_class: Some(&OBJECTIVE_MARKER_ARRAY), ..Class::plain("mindustry.game.MapObjectives$ObjectiveMarker", Some(&r::OBJECT)) };
/// `ObjectiveMarker[]`
pub static OBJECTIVE_MARKER_ARRAY: Class = Class::array("[Lmindustry.game.MapObjectives$ObjectiveMarker;", &OBJECTIVE_MARKER_CLASS);

impl r::HasArrayClass for MarkerRef {
    const ARRAY_CLASS: &'static Class = &OBJECTIVE_MARKER_ARRAY;
}

/// A marker value (`ObjectiveMarker` field or array element): a shared marker object.
#[derive(Clone)]
pub struct MarkerRef(pub Obj);

impl ClassOf for MarkerRef {
    const CLASS: &'static Class = &OBJECTIVE_MARKER_CLASS;
}

impl HasClass for MarkerRef {
    fn class() -> &'static Class {
        &OBJECTIVE_MARKER_CLASS
    }
}

impl ToValue for MarkerRef {
    fn to_value(&self) -> Value {
        Value::Obj(self.0.clone())
    }
}

impl FromValue for MarkerRef {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Obj(o) => MarkerRef(o.clone()),
            _ => panic!("IllegalArgumentException: expected a marker"),
        }
    }
}

/// An `UnlockableContent` field.
#[derive(Clone, Copy)]
pub struct UContent(pub &'static dyn ContentT);

impl ClassOf for UContent {
    const CLASS: &'static Class = &crate::ctype::content::UNLOCKABLE_CONTENT_CLASS;
}

impl HasClass for UContent {
    fn class() -> &'static Class {
        &crate::ctype::content::UNLOCKABLE_CONTENT_CLASS
    }
}

impl ToValue for UContent {
    fn to_value(&self) -> Value {
        Value::obj(ContentRef { class: &crate::ctype::content::UNLOCKABLE_CONTENT_CLASS, content: self.0 })
    }
}

impl FromValue for UContent {
    fn from_value(v: &Value) -> Self {
        UContent(ContentRef::get(v))
    }
}

fn copper() -> &'static Item {
    Items::copper()
}

fn block_of(b: &'static dyn crate::world::block::BlockT) -> &'static Block {
    Block::of(b)
}

// ---------------------------------------------------------------------------------------------------------------
// objectives
// ---------------------------------------------------------------------------------------------------------------

/// The behavior shared by the objective classes (`MapObjective`).
pub trait MapObjectiveT {
    /// @return True if this objective is done and should be removed from the executor.
    fn update(&mut self) -> bool;
    /// Reset internal state, if any.
    fn reset(&mut self) {}
    /// @return Basic mission display text. If null, falls back to standard text.
    fn text(&mut self) -> Option<String> {
        None
    }
    /// Validate fields after reading to make sure none of them are null.
    fn validate(&mut self) {}
    /// `toString()`
    fn java_to_string(&self) -> String;

    /// If true, this objective is not shown in the status text.
    fn hidden(&self) -> bool;
    fn completed(&self) -> bool;
    fn set_completed(&mut self, v: bool);
    fn dep_finished(&self) -> bool;
    fn set_dep_finished(&mut self, v: bool);
    fn parents(&self) -> &Vec<Obj>;
    fn parents_mut(&mut self) -> &mut Vec<Obj>;
    fn children_mut(&mut self) -> &mut Vec<Obj>;
    fn flags_added(&self) -> &Vec<String>;
    fn flags_removed(&self) -> &Vec<String>;
    fn completion_logic_code(&self) -> Option<String>;
    fn details_field(&self) -> Option<String>;
    fn set_details_field(&mut self, d: Option<String>);
    fn markers_field(&self) -> &Vec<MarkerRef>;
    fn editor(&mut self) -> (&mut i32, &mut i32);

    /// Called once after `update()` returns true, before this objective is removed.
    fn done(&mut self) {
        let state = Vars::state();
        for f in self.flags_removed() {
            state.rules.objective_flags.remove(f);
        }
        for f in self.flags_added() {
            state.rules.objective_flags.add(f.clone());
        }
        self.set_completed(true);
        LExecutor::run_logic_script(self.completion_logic_code().as_deref());
    }

    /// @return true if all parents are completed, rendering this objective able to execute.
    fn dependency_finished(&mut self) -> bool {
        if self.dep_finished() {
            return true;
        }
        for parent in self.parents() {
            if !with_objective(parent, |p| p.completed()).unwrap_or(false) {
                return false;
            }
        }
        self.set_dep_finished(true);
        true
    }

    /// @return true if this objective is done (practically, has been removed from the executor).
    fn is_completed(&self) -> bool {
        self.completed()
    }

    /// @return Whether this objective should run at all.
    fn qualified(&mut self) -> bool {
        !self.completed() && self.dependency_finished()
    }

    /// @return Details that appear upon click.
    fn details(&self) -> Option<String> {
        self.details_field()
    }
}

macro_rules! objective_struct {
    ($(#[$sm:meta])* $name:ident, $java:expr, { $($(#[$fm:meta])* $f:ident : $t:ty = $d:expr),* $(,)? }) => {
        $(#[$sm])*
        #[derive(Clone, Reflect)]
        #[java(class = $java)]
        pub struct $name {
            pub hidden: bool,
            pub details: Option<String>,
            pub completion_logic_code: Option<String>,
            pub flags_added: Vec<String>,
            pub flags_removed: Vec<String>,
            pub markers: Vec<MarkerRef>,
            /// The parents of this objective. All parents must be done in order for this to be updated.
            #[java(skip)]
            pub parents: Vec<Obj>,
            #[java(skip)]
            pub children: Vec<Obj>,
            #[java(skip)]
            pub editor_x: i32,
            #[java(skip)]
            pub editor_y: i32,
            /// Whether this objective has been done yet. This is internally set.
            pub completed: bool,
            #[java(skip)]
            pub dep_finished: bool,
            $($(#[$fm])* pub $f: $t,)*
        }

        impl Default for $name {
            fn default() -> Self {
                $name {
                    hidden: false,
                    details: None,
                    completion_logic_code: None,
                    flags_added: Vec::new(),
                    flags_removed: Vec::new(),
                    markers: Vec::new(),
                    parents: Vec::new(),
                    children: Vec::new(),
                    editor_x: -999,
                    editor_y: -999,
                    completed: false,
                    dep_finished: false,
                    $($f: $d,)*
                }
            }
        }

        impl $name {
            /// the shared object
            pub fn into_obj(self) -> Obj {
                Rc::new(RefCell::new(self))
            }
        }
    };
}

macro_rules! objective_base {
    ($name:ident) => {
        fn hidden(&self) -> bool {
            self.hidden
        }
        fn completed(&self) -> bool {
            self.completed
        }
        fn set_completed(&mut self, v: bool) {
            self.completed = v;
        }
        fn dep_finished(&self) -> bool {
            self.dep_finished
        }
        fn set_dep_finished(&mut self, v: bool) {
            self.dep_finished = v;
        }
        fn parents(&self) -> &Vec<Obj> {
            &self.parents
        }
        fn parents_mut(&mut self) -> &mut Vec<Obj> {
            &mut self.parents
        }
        fn children_mut(&mut self) -> &mut Vec<Obj> {
            &mut self.children
        }
        fn flags_added(&self) -> &Vec<String> {
            &self.flags_added
        }
        fn flags_removed(&self) -> &Vec<String> {
            &self.flags_removed
        }
        fn completion_logic_code(&self) -> Option<String> {
            self.completion_logic_code.clone()
        }
        fn details_field(&self) -> Option<String> {
            self.details.clone()
        }
        fn set_details_field(&mut self, d: Option<String>) {
            self.details = d;
        }
        fn markers_field(&self) -> &Vec<MarkerRef> {
            &self.markers
        }
        fn editor(&mut self) -> (&mut i32, &mut i32) {
            (&mut self.editor_x, &mut self.editor_y)
        }
    };
}

objective_struct!(
    /// Research a specific piece of content in the tech tree.
    ResearchObjective, "mindustry.game.MapObjectives$ResearchObjective",
    { content: UContent = UContent(copper()) }
);
objective_struct!(
    /// Produce a specific piece of content in the tech tree (essentially research with different text).
    ProduceObjective, "mindustry.game.MapObjectives$ProduceObjective",
    { content: UContent = UContent(copper()) }
);
objective_struct!(
    /// Have a certain amount of item in your core.
    ItemObjective, "mindustry.game.MapObjectives$ItemObjective",
    { item: &'static Item = copper(), amount: i32 = 1 }
);
objective_struct!(
    /// Get a certain amount of item in your core (through a block, not manually.)
    CoreItemObjective, "mindustry.game.MapObjectives$CoreItemObjective",
    { item: &'static Item = copper(), amount: i32 = 2 }
);
objective_struct!(
    /// Build a certain amount of a block.
    BuildCountObjective, "mindustry.game.MapObjectives$BuildCountObjective",
    { block: &'static Block = block_of(Blocks::conveyor()), count: i32 = 1 }
);
objective_struct!(
    /// Produce a certain amount of a unit.
    UnitCountObjective, "mindustry.game.MapObjectives$UnitCountObjective",
    { unit: &'static crate::type_::unit_type::UnitType = crate::type_::unit_type::UnitType::of(UnitTypes::dagger()), count: i32 = 1 }
);
objective_struct!(
    /// Destroy a certain amount of enemy units.
    DestroyUnitsObjective, "mindustry.game.MapObjectives$DestroyUnitsObjective",
    { count: i32 = 1 }
);
objective_struct!(
    TimerObjective, "mindustry.game.MapObjectives$TimerObjective",
    { text: Option<String> = None, duration: f32 = 60.0 * 30.0, countup: f32 = 0.0 }
);
objective_struct!(
    DestroyBlockObjective, "mindustry.game.MapObjectives$DestroyBlockObjective",
    { pos: Point2 = Point2::default(), team: &'static Team = Team::crux(), block: &'static Block = block_of(Blocks::router()) }
);
objective_struct!(
    DestroyBlocksObjective, "mindustry.game.MapObjectives$DestroyBlocksObjective",
    { positions: Vec<Point2> = Vec::new(), team: &'static Team = Team::crux(), block: &'static Block = block_of(Blocks::router()) }
);
objective_struct!(
    /// Command any unit to do anything. Always compete in headless mode.
    CommandModeObjective, "mindustry.game.MapObjectives$CommandModeObjective",
    {}
);
objective_struct!(
    /// Wait until a logic flag is set.
    FlagObjective, "mindustry.game.MapObjectives$FlagObjective",
    { flag: String = "flag".to_string(), text: Option<String> = None }
);
objective_struct!(
    /// Destroy all enemy core(s).
    DestroyCoreObjective, "mindustry.game.MapObjectives$DestroyCoreObjective",
    {}
);

fn content_name(c: &dyn ContentT) -> String {
    c.find_class::<crate::ctype::mappable_content::MappableContent>().map(|m| m.name.clone()).unwrap_or_default()
}

/// `content.emoji() + " "`
fn emoji_prefix(c: &dyn ContentT) -> String {
    c.emoji() + " "
}

fn localized(c: &dyn ContentT) -> String {
    c.find_class::<crate::ctype::unlockable_content::UnlockableContent>().map(|u| u.localized_name.borrow().clone()).unwrap_or_default()
}

impl MapObjectiveT for ResearchObjective {
    objective_base!(ResearchObjective);
    fn update(&mut self) -> bool {
        self.content.0.unlocked()
    }
    fn text(&mut self) -> Option<String> {
        Some(Core::bundle().format("objective.research", &[FmtArg::from(emoji_prefix(self.content.0)), FmtArg::from(localized(self.content.0))]))
    }
    fn java_to_string(&self) -> String {
        format!("research: {}", content_name(self.content.0))
    }
}

impl MapObjectiveT for ProduceObjective {
    objective_base!(ProduceObjective);
    fn update(&mut self) -> bool {
        self.content.0.unlocked()
    }
    fn text(&mut self) -> Option<String> {
        Some(Core::bundle().format("objective.produce", &[FmtArg::from(emoji_prefix(self.content.0)), FmtArg::from(localized(self.content.0))]))
    }
    fn java_to_string(&self) -> String {
        format!("produce: {}", content_name(self.content.0))
    }
}

impl MapObjectiveT for ItemObjective {
    objective_base!(ItemObjective);
    fn update(&mut self) -> bool {
        Vars::state().rules.default_team.items().has_amount(self.item, self.amount)
    }
    fn text(&mut self) -> Option<String> {
        let have = Vars::state().rules.default_team.items().get(self.item);
        Some(Core::bundle().format("objective.item", &[FmtArg::from(have), FmtArg::from(self.amount), FmtArg::from(emoji_prefix(self.item)), FmtArg::from(self.item.localized_name.borrow().clone())]))
    }
    fn java_to_string(&self) -> String {
        format!("item: {} x{}", self.item.name, self.amount)
    }
}

impl MapObjectiveT for CoreItemObjective {
    objective_base!(CoreItemObjective);
    fn update(&mut self) -> bool {
        Vars::state().stats.core_item_count.get(self.item, 0) >= self.amount
    }
    fn text(&mut self) -> Option<String> {
        let have = Vars::state().stats.core_item_count.get(self.item, 0);
        Some(Core::bundle().format("objective.coreitem", &[FmtArg::from(have), FmtArg::from(self.amount), FmtArg::from(emoji_prefix(self.item)), FmtArg::from(self.item.localized_name.borrow().clone())]))
    }
    fn java_to_string(&self) -> String {
        format!("coreItem: {} x{}", self.item.name, self.amount)
    }
}

impl MapObjectiveT for BuildCountObjective {
    objective_base!(BuildCountObjective);
    fn update(&mut self) -> bool {
        Vars::state().stats.placed_block_count.get(self.block.this(), 0) >= self.count
    }
    fn text(&mut self) -> Option<String> {
        let placed = Vars::state().stats.placed_block_count.get(self.block.this(), 0);
        Some(Core::bundle().format("objective.build", &[FmtArg::from(self.count - placed), FmtArg::from(emoji_prefix(self.block)), FmtArg::from(self.block.localized_name.borrow().clone())]))
    }
    fn java_to_string(&self) -> String {
        format!("buildCount: {} x{}", self.block.name, self.count)
    }
}

impl MapObjectiveT for UnitCountObjective {
    objective_base!(UnitCountObjective);
    fn update(&mut self) -> bool {
        Vars::state().rules.default_team.data().count_type(self.unit.this()) >= self.count
    }
    fn text(&mut self) -> Option<String> {
        let n = Vars::state().rules.default_team.data().count_type(self.unit.this());
        Some(Core::bundle().format("objective.buildunit", &[FmtArg::from(self.count - n), FmtArg::from(emoji_prefix(self.unit)), FmtArg::from(self.unit.localized_name.borrow().clone())]))
    }
    fn java_to_string(&self) -> String {
        format!("unitCount: {} x{}", self.unit.name, self.count)
    }
}

impl MapObjectiveT for DestroyUnitsObjective {
    objective_base!(DestroyUnitsObjective);
    fn update(&mut self) -> bool {
        Vars::state().stats.enemy_units_destroyed >= self.count
    }
    fn text(&mut self) -> Option<String> {
        Some(Core::bundle().format("objective.destroyunits", &[FmtArg::from(self.count - Vars::state().stats.enemy_units_destroyed)]))
    }
    fn java_to_string(&self) -> String {
        format!("destroyUnits: {}", self.count)
    }
}

impl MapObjectiveT for TimerObjective {
    objective_base!(TimerObjective);
    fn update(&mut self) -> bool {
        self.countup += Time::get().delta;
        self.countup >= self.duration * Vars::state().rules.objective_timer_multiplier
    }
    fn reset(&mut self) {
        self.countup = 0.0;
    }
    fn text(&mut self) -> Option<String> {
        let text = self.text.clone()?;
        let i = ((self.duration * Vars::state().rules.objective_timer_multiplier - self.countup) / 60.0) as i32;
        let mut time_string = String::new();
        let m = i / 60;
        let s = i % 60;
        if m > 0 {
            time_string.push_str(&m.to_string());
            time_string.push(':');
            if s < 10 {
                time_string.push('0');
            }
        }
        time_string.push_str(&s.to_string());

        if let Some(key) = text.strip_prefix('@') {
            let locales = &Vars::state().map_locales;
            if locales.contains_property(key) {
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| locales.get_formatted(key, &[&time_string]))) {
                    Ok(v) => return Some(v),
                    Err(_) => {
                        // illegal text.
                        self.text = Some(String::new());
                    }
                }
            }
            // the 'escelating' typo was fixed in the bundle+maps, but existing saves don't have that fix, so it has to be changed here
            let actual = if text == "@objective.enemyescelating" { "@objective.enemyescalating" } else { &text };
            Some(Core::bundle().format(&actual[1..], &[FmtArg::from(time_string)]))
        } else {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Core::bundle().format_string(&text, &[FmtArg::from(time_string.clone())]))) {
                Ok(v) => Some(v),
                Err(_) => {
                    // illegal text.
                    self.text = Some(String::new());
                    None
                }
            }
        }
    }
    fn java_to_string(&self) -> String {
        format!("timer: {}", arc_core::rt::java::float_to_string(self.duration))
    }
}

fn build_at(pos: &Point2) -> Option<Rc<dyn crate::gen_::Buildingc>> {
    Vars::world().build(pos.x, pos.y)
}

fn same_block(a: &dyn crate::world::block::BlockT, b: &'static Block) -> bool {
    std::ptr::addr_eq(a as *const dyn crate::world::block::BlockT, b.this() as *const dyn crate::world::block::BlockT)
}

impl MapObjectiveT for DestroyBlockObjective {
    objective_base!(DestroyBlockObjective);
    fn update(&mut self) -> bool {
        match build_at(&self.pos) {
            None => true,
            Some(b) => !std::ptr::eq(b.team(), self.team) || !same_block(b.block(), self.block),
        }
    }
    fn text(&mut self) -> Option<String> {
        Some(Core::bundle().format("objective.destroyblock", &[FmtArg::from(emoji_prefix(self.block)), FmtArg::from(self.block.localized_name.borrow().clone())]))
    }
    fn java_to_string(&self) -> String {
        format!("destroyBlock: {}:{} {}", self.block.name, self.team.name.borrow(), self.pos.java_to_string())
    }
}

impl DestroyBlocksObjective {
    pub fn progress(&self) -> i32 {
        let mut count = 0;
        for pos in &self.positions {
            match build_at(pos) {
                Some(b) if std::ptr::eq(b.team(), self.team) && same_block(b.block(), self.block) => {}
                _ => count += 1,
            }
        }
        count
    }
}

impl MapObjectiveT for DestroyBlocksObjective {
    objective_base!(DestroyBlocksObjective);
    fn update(&mut self) -> bool {
        self.progress() >= self.positions.len() as i32
    }
    fn text(&mut self) -> Option<String> {
        Some(Core::bundle().format(
            "objective.destroyblocks",
            &[FmtArg::from(self.progress()), FmtArg::from(self.positions.len() as i32), FmtArg::from(emoji_prefix(self.block)), FmtArg::from(self.block.localized_name.borrow().clone())],
        ))
    }
    fn java_to_string(&self) -> String {
        format!(
            "destroyBlocks: {}:{} [{}]",
            self.block.name,
            self.team.name.borrow(),
            self.positions.iter().map(|p| p.java_to_string()).collect::<Vec<_>>().join(", ")
        )
    }
}

impl MapObjectiveT for CommandModeObjective {
    objective_base!(CommandModeObjective);
    fn update(&mut self) -> bool {
        Vars::headless() || Vars::control().input().selected_units.borrow().iter().any(|u| u.is_commandable() && u.command().has_command())
    }
    fn text(&mut self) -> Option<String> {
        Some(Core::bundle().get("objective.command"))
    }
    fn java_to_string(&self) -> String {
        "commandMode".to_string()
    }
}

impl MapObjectiveT for FlagObjective {
    objective_base!(FlagObjective);
    fn update(&mut self) -> bool {
        Vars::state().rules.objective_flags.contains(&self.flag)
    }
    fn text(&mut self) -> Option<String> {
        let text = self.text.clone()?;
        if let Some(key) = text.strip_prefix('@') {
            let locales = &Vars::state().map_locales;
            if locales.contains_property(key) {
                return Some(locales.get_property(key));
            }
            Some(Core::bundle().get(key))
        } else {
            Some(text)
        }
    }
    fn java_to_string(&self) -> String {
        format!("flag: {}", self.flag)
    }
}

impl MapObjectiveT for DestroyCoreObjective {
    objective_base!(DestroyCoreObjective);
    fn update(&mut self) -> bool {
        Vars::state().rules.wave_team.cores().is_empty()
    }
    fn text(&mut self) -> Option<String> {
        Some(Core::bundle().get("objective.destroycore"))
    }
    fn java_to_string(&self) -> String {
        "destroyCore".to_string()
    }
}

macro_rules! dispatch {
    ($fname:ident, $trait:ident, $($t:ident),*) => {
        /// Runs `f` on the concrete objective/marker behind `obj` (`None`: not a known class).
        pub fn $fname<R>(obj: &Obj, f: impl FnOnce(&mut dyn $trait) -> R) -> Option<R> {
            let mut b = obj.borrow_mut();
            $(
                if let Some(o) = b.downcast_mut::<$t>() {
                    return Some(f(o));
                }
            )*
            None
        }
    };
}

dispatch!(
    with_objective, MapObjectiveT,
    ResearchObjective, ProduceObjective, ItemObjective, CoreItemObjective, BuildCountObjective, UnitCountObjective,
    DestroyUnitsObjective, TimerObjective, DestroyBlockObjective, DestroyBlocksObjective, CommandModeObjective,
    FlagObjective, DestroyCoreObjective
);

// ---------------------------------------------------------------------------------------------------------------
// markers
// ---------------------------------------------------------------------------------------------------------------

/// `WorldLabel.flagBackground` / `flagOutline`
pub const FLAG_BACKGROUND: i32 = 1;
pub const FLAG_OUTLINE: i32 = 2;

fn nz(p: f64) -> bool {
    !Mathf::equal(p as f32, 0.0)
}

/// The behavior shared by the marker classes (`ObjectiveMarker`).
pub trait ObjectiveMarkerT {
    /// Control marker with world processor code. Ignores NaN (null) values. The `world`/`minimap`/`light` cases are handled
    /// by [`control_marker`] (they need the marker list).
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, p3: f64);
    fn set_text(&mut self, _text: &str, _fetch: bool) {}
    fn set_texture(&mut self, _texture: Option<TextureValue>) {}

    fn world(&self) -> i32;
    fn set_world(&mut self, v: i32);
    fn minimap(&self) -> i32;
    fn set_minimap(&mut self, v: i32);
    fn light(&self) -> i32;
    fn set_light(&mut self, v: i32);
}

/// The value of a `TextureHolder` (`Object value`).
#[derive(Clone)]
pub enum TextureValue {
    Str(String),
    Content(&'static dyn ContentT),
    Building(Rc<dyn crate::gen_::Buildingc>),
}

/// `TextureHolder`
#[derive(Clone, Default, Reflect)]
#[java(class = "mindustry.game.MapObjectives$TextureHolder", serializable)]
pub struct TextureHolder {
    #[java(skip)]
    pub value: TextureValueBox,
}

/// `Clone + Default` wrapper of the texture value.
#[derive(Clone)]
pub struct TextureValueBox(pub TextureValue);

impl Default for TextureValueBox {
    fn default() -> Self {
        TextureValueBox(TextureValue::Str("white".to_string()))
    }
}

impl JsonSerializable for TextureHolder {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        match &self.value.0 {
            TextureValue::Str(s) => json.write_value_named("string", &Value::str(s)),
            TextureValue::Content(c) => json.write_value_named("content", &Value::str(&content_name(*c))),
            TextureValue::Building(b) => json.write_value_named("building", &Value::Int(b.pos())),
        }
    }

    fn read(&mut self, _json: &mut Json, json_data: &JsonValue) -> JResult<()> {
        self.value.0 = if let Some(v) = json_data.get("string") {
            TextureValue::Str(v.as_string().unwrap_or_default())
        } else if let Some(v) = json_data.get("content") {
            match v.as_string().and_then(|n| Vars::content().by_name(&n)) {
                Some(c) => TextureValue::Content(c),
                None => TextureValue::Str("white".to_string()),
            }
        } else if let Some(v) = json_data.get("building") {
            match Vars::world().build_pos(v.as_int()) {
                Some(b) => TextureValue::Building(b),
                None => TextureValue::Str("white".to_string()),
            }
        } else {
            TextureValue::Str("white".to_string())
        };
        Ok(())
    }
}

macro_rules! marker_struct {
    ($(#[$sm:meta])* $name:ident, $java:expr, [$($pos:ident)?], { $($(#[$fm:meta])* $f:ident : $t:ty = $d:expr),* $(,)? }) => {
        $(#[$sm])*
        #[derive(Clone, Reflect)]
        #[java(class = $java, serializable)]
        pub struct $name {
            /// Whether to display marker in the world. Do not modify directly if added, use control() instead.
            pub world: i32,
            /// Whether to display marker on the minimap. Do not modify directly if added, use control() instead.
            pub minimap: i32,
            /// Whether to use the marker as light. Do not modify directly if added, use control() instead.
            pub light: i32,
            /// Whether to scale marker corresponding to player's zoom level.
            pub autoscale: bool,
            /// On which z-sorting layer is marker drawn.
            pub draw_layer: f32,
            $(
                /// Position of marker, in world coordinates
                pub $pos: Vec2,
            )?
            $($(#[$fm])* pub $f: $t,)*
        }

        impl Default for $name {
            fn default() -> Self {
                #[allow(unused_mut)]
                let mut m = $name {
                    world: 1,
                    minimap: -1,
                    light: -1,
                    autoscale: false,
                    draw_layer: crate::graphics::layer::Layer::overlayUI,
                    $($pos: Vec2::default(),)?
                    $($f: $d,)*
                };
                m
            }
        }

        impl $name {
            /// the shared object
            pub fn into_obj(self) -> Obj {
                Rc::new(RefCell::new(self))
            }
        }

        impl JsonSerializable for $name {
            fn write(&mut self, json: &mut Json) -> JResult<()> {
                json.write_fields(&self.to_value())
            }

            fn read(&mut self, json: &mut Json, json_data: &JsonValue) -> JResult<()> {
                for name in ["world", "minimap", "light"] {
                    if let Some(value) = json_data.get(name) {
                        if value.type_() != arc_core::util::serialization::json_value::ValueType::longValue {
                            value.set_long(if value.as_boolean() { 1 } else { -1 }, None);
                        }
                    }
                }
                let me = self.to_value();
                json.read_fields(&me, json_data)?;
                *self = <$name as FromValue>::from_value(&me);
                if json_data.has("textureName") {
                    let t = json_data.get_string("textureName").unwrap_or_default();
                    ObjectiveMarkerT::set_texture(self, Some(TextureValue::Str(t)));
                }
                Ok(())
            }
        }
    };
}

macro_rules! marker_base {
    () => {
        fn world(&self) -> i32 {
            self.world
        }
        fn set_world(&mut self, v: i32) {
            self.world = v;
        }
        fn minimap(&self) -> i32 {
            self.minimap
        }
        fn set_minimap(&mut self, v: i32) {
            self.minimap = v;
        }
        fn light(&self) -> i32 {
            self.light
        }
        fn set_light(&mut self, v: i32) {
            self.light = v;
        }
    };
}

fn base_control(autoscale: &mut bool, draw_layer: &mut f32, type_: LMarkerControl, p1: f64) {
    if p1.is_nan() {
        return;
    }
    match type_ {
        LMarkerControl::autoscale => *autoscale = nz(p1),
        LMarkerControl::drawLayer => *draw_layer = p1 as f32,
        _ => {}
    }
}

fn pos_control(pos: &mut Vec2, type_: LMarkerControl, p1: f64, p2: f64) {
    let tilesize = Vars::tilesize as f32;
    if !p1.is_nan() && type_ == LMarkerControl::pos {
        pos.x = p1 as f32 * tilesize;
    }
    if !p2.is_nan() && type_ == LMarkerControl::pos {
        pos.y = p2 as f32 * tilesize;
    }
}

fn color_hex(hex: &str) -> Color {
    Color::value_of(hex)
}

fn label_flags(flags: &mut i8, type_: LMarkerControl, p1: f64, p2: f64) {
    use arc_core::util::pack::Pack;
    if !p1.is_nan() {
        match type_ {
            LMarkerControl::outline => *flags = Pack::bitmask(*flags as i32, FLAG_OUTLINE, nz(p1)) as i8,
            LMarkerControl::labelFlags => *flags = Pack::bitmask(*flags as i32, FLAG_BACKGROUND, nz(p1)) as i8,
            _ => {}
        }
    }
    if !p2.is_nan() && type_ == LMarkerControl::labelFlags {
        *flags = Pack::bitmask(*flags as i32, FLAG_OUTLINE, nz(p2)) as i8;
    }
}

const ALIGN_CENTER: i32 = arc_core::util::align::Align::center;

marker_struct!(
    /// Displays text above a shape.
    ShapeTextMarker, "mindustry.game.MapObjectives$ShapeTextMarker", [pos],
    {
        text: Option<String> = Some("frog".to_string()),
        #[java(skip)]
        fetched_text: Option<String> = None,
        font_size: f32 = 1.0,
        text_height: f32 = 7.0,
        flags: i8 = (FLAG_BACKGROUND | FLAG_OUTLINE) as i8,
        text_align: i32 = ALIGN_CENTER,
        line_align: i32 = ALIGN_CENTER,
        radius: f32 = 6.0,
        rotation: f32 = 0.0,
        sides: i32 = 4,
        color: Color = color_hex("ffd37f"),
    }
);
marker_struct!(
    /// Displays a circle in the world.
    PointMarker, "mindustry.game.MapObjectives$PointMarker", [pos],
    { radius: f32 = 5.0, stroke: f32 = 11.0, color: Color = color_hex("f25555") }
);
marker_struct!(
    /// Displays a shape with an outline and color.
    ShapeMarker, "mindustry.game.MapObjectives$ShapeMarker", [pos],
    {
        radius: f32 = 8.0,
        rotation: f32 = 0.0,
        stroke: f32 = 1.0,
        start_angle: f32 = 0.0,
        end_angle: f32 = 360.0,
        fill: bool = false,
        outline: bool = true,
        sides: i32 = 4,
        color: Color = color_hex("ffd37f"),
    }
);
marker_struct!(
    /// Displays text at a location.
    TextMarker, "mindustry.game.MapObjectives$TextMarker", [pos],
    {
        text: Option<String> = Some("uwu".to_string()),
        #[java(skip)]
        fetched_text: Option<String> = None,
        font_size: f32 = 1.0,
        flags: i8 = (FLAG_BACKGROUND | FLAG_OUTLINE) as i8,
        text_align: i32 = ALIGN_CENTER,
        line_align: i32 = ALIGN_CENTER,
    }
);
marker_struct!(
    /// Displays a line from pos1 to pos2.
    LineMarker, "mindustry.game.MapObjectives$LineMarker", [pos],
    {
        end_pos: Vec2 = Vec2::default(),
        stroke: f32 = 1.0,
        outline: bool = true,
        color1: Color = color_hex("ffd37f"),
        color2: Color = color_hex("ffd37f"),
    }
);
marker_struct!(
    /// Displays a texture with specified name.
    TextureMarker, "mindustry.game.MapObjectives$TextureMarker", [pos],
    {
        // Zero width/height scales marker to original texture's size
        rotation: f32 = 0.0,
        width: f32 = 0.0,
        height: f32 = 0.0,
        texture: TextureHolder = TextureHolder::default(),
        color: Color = Color::white,
        #[java(skip)]
        fetched_region: Option<TextureRegion> = None,
    }
);
marker_struct!(
    QuadMarker, "mindustry.game.MapObjectives$QuadMarker", [],
    {
        texture: TextureHolder = TextureHolder::default(),
        vertices: Vec<f32> = QuadMarker::initial_vertices(),
        map_region: bool = true,
        #[java(skip)]
        fetched_region: Option<TextureRegion> = None,
    }
);
marker_struct!(
    /// Displays a single point light.
    LightMarker, "mindustry.game.MapObjectives$LightMarker", [pos],
    { radius: f32 = 5.0, color: Color = color_hex("ffd37f") }
);

impl QuadMarker {
    fn initial_vertices() -> Vec<f32> {
        let mut v = vec![0.0f32; 24];
        for i in 0..4 {
            v[i * 6 + 2] = Color::white.to_float_bits();
            v[i * 6 + 5] = arc_core::graphics::color::clearFloatBits();
        }
        v
    }

    fn set_pos(&mut self, i: i32, x: f64, y: f64) {
        if (0..4).contains(&i) {
            let i = i as usize;
            if !x.is_nan() {
                self.vertices[i * 6] = x as f32 * Vars::tilesize as f32;
            }
            if !y.is_nan() {
                self.vertices[i * 6 + 1] = y as f32 * Vars::tilesize as f32;
            }
        }
    }

    fn set_color(&mut self, i: i32, c: f64) {
        if (0..4).contains(&i) {
            let mut col = Color::default();
            col.from_double(c);
            self.vertices[i as usize * 6 + 2] = col.to_float_bits();
        }
    }
}

impl ObjectiveMarkerT for ShapeTextMarker {
    marker_base!();
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, p3: f64) {
        let _ = p3;
        base_control(&mut self.autoscale, &mut self.draw_layer, type_, p1);
        pos_control(&mut self.pos, type_, p1, p2);
        if !p1.is_nan() {
            match type_ {
                LMarkerControl::fontSize => self.font_size = p1 as f32,
                LMarkerControl::textHeight => self.text_height = p1 as f32,
                LMarkerControl::textAlign => self.text_align = p1 as i32,
                LMarkerControl::lineAlign => self.line_align = p1 as i32,
                LMarkerControl::radius => self.radius = p1 as f32,
                LMarkerControl::rotation => self.rotation = p1 as f32,
                LMarkerControl::color => {
                    self.color.from_double(p1);
                }
                LMarkerControl::shape => self.sides = p1 as i32,
                _ => {}
            }
        }
        label_flags(&mut self.flags, type_, p1, p2);
    }
    fn set_text(&mut self, text: &str, fetch: bool) {
        self.text = Some(text.to_string());
        self.fetched_text = Some(if fetch { fetch_text(Some(text)) } else { text.to_string() });
    }
}

impl ObjectiveMarkerT for PointMarker {
    marker_base!();
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, _p3: f64) {
        base_control(&mut self.autoscale, &mut self.draw_layer, type_, p1);
        pos_control(&mut self.pos, type_, p1, p2);
        if !p1.is_nan() {
            match type_ {
                LMarkerControl::radius => self.radius = p1 as f32,
                LMarkerControl::stroke => self.stroke = p1 as f32,
                LMarkerControl::color => {
                    self.color.from_double(p1);
                }
                _ => {}
            }
        }
    }
}

impl ObjectiveMarkerT for ShapeMarker {
    marker_base!();
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, p3: f64) {
        base_control(&mut self.autoscale, &mut self.draw_layer, type_, p1);
        pos_control(&mut self.pos, type_, p1, p2);
        if !p1.is_nan() {
            match type_ {
                LMarkerControl::radius => self.radius = p1 as f32,
                LMarkerControl::stroke => self.stroke = p1 as f32,
                LMarkerControl::outline => self.outline = nz(p1),
                LMarkerControl::rotation => self.rotation = p1 as f32,
                LMarkerControl::color => {
                    self.color.from_double(p1);
                }
                LMarkerControl::shape => self.sides = p1 as i32,
                LMarkerControl::arc => self.start_angle = p1 as f32,
                _ => {}
            }
        }
        if !p2.is_nan() {
            match type_ {
                LMarkerControl::shape => self.fill = nz(p2),
                LMarkerControl::arc => self.end_angle = p2 as f32,
                _ => {}
            }
        }
        if !p3.is_nan() && type_ == LMarkerControl::shape {
            self.outline = nz(p3);
        }
    }
}

impl ObjectiveMarkerT for TextMarker {
    marker_base!();
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, _p3: f64) {
        base_control(&mut self.autoscale, &mut self.draw_layer, type_, p1);
        pos_control(&mut self.pos, type_, p1, p2);
        if !p1.is_nan() {
            match type_ {
                LMarkerControl::fontSize => self.font_size = p1 as f32,
                LMarkerControl::textAlign => self.text_align = p1 as i32,
                LMarkerControl::lineAlign => self.line_align = p1 as i32,
                _ => {}
            }
        }
        label_flags(&mut self.flags, type_, p1, p2);
    }
    fn set_text(&mut self, text: &str, fetch: bool) {
        self.text = Some(text.to_string());
        self.fetched_text = Some(if fetch { fetch_text(Some(text)) } else { text.to_string() });
    }
}

impl ObjectiveMarkerT for LineMarker {
    marker_base!();
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, p3: f64) {
        let tilesize = Vars::tilesize as f32;
        base_control(&mut self.autoscale, &mut self.draw_layer, type_, p1);
        pos_control(&mut self.pos, type_, p1, p2);
        if !p1.is_nan() {
            match type_ {
                LMarkerControl::endPos => self.end_pos.x = p1 as f32 * tilesize,
                LMarkerControl::stroke => self.stroke = p1 as f32,
                LMarkerControl::color => {
                    self.color2.from_double(p1);
                    self.color1 = self.color2;
                }
                LMarkerControl::outline => self.outline = nz(p1),
                _ => {}
            }
        }
        if !p2.is_nan() && type_ == LMarkerControl::endPos {
            self.end_pos.y = p2 as f32 * tilesize;
        }
        if !p1.is_nan() && !p2.is_nan() {
            match type_ {
                LMarkerControl::posi => match p1 as i32 {
                    0 => self.pos.x = p2 as f32 * tilesize,
                    1 => self.end_pos.x = p2 as f32 * tilesize,
                    _ => {}
                },
                LMarkerControl::colori => match p1 as i32 {
                    0 => {
                        self.color1.from_double(p2);
                    }
                    1 => {
                        self.color2.from_double(p2);
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if !p1.is_nan() && !p3.is_nan() && type_ == LMarkerControl::posi {
            match p1 as i32 {
                0 => self.pos.y = p3 as f32 * tilesize,
                1 => self.end_pos.y = p3 as f32 * tilesize,
                _ => {}
            }
        }
    }
}

impl ObjectiveMarkerT for TextureMarker {
    marker_base!();
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, _p3: f64) {
        base_control(&mut self.autoscale, &mut self.draw_layer, type_, p1);
        pos_control(&mut self.pos, type_, p1, p2);
        if !p1.is_nan() {
            match type_ {
                LMarkerControl::rotation => self.rotation = p1 as f32,
                LMarkerControl::textureSize => self.width = p1 as f32 * Vars::tilesize as f32,
                LMarkerControl::color => {
                    self.color.from_double(p1);
                }
                _ => {}
            }
        }
        if !p2.is_nan() && type_ == LMarkerControl::textureSize {
            self.height = p2 as f32 * Vars::tilesize as f32;
        }
    }
    fn set_texture(&mut self, texture: Option<TextureValue>) {
        if let Some(t) = texture {
            self.texture.value = TextureValueBox(t);
        }
        if Vars::headless() {
            return;
        }
        let mut region = self.fetched_region.take().unwrap_or_default();
        lookup_region(&self.texture.value.0, &mut region);
        self.fetched_region = Some(region);
    }
}

impl ObjectiveMarkerT for QuadMarker {
    marker_base!();
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, p3: f64) {
        base_control(&mut self.autoscale, &mut self.draw_layer, type_, p1);
        if !p1.is_nan() {
            match type_ {
                LMarkerControl::color => {
                    let mut c = Color::default();
                    c.from_double(p1);
                    let col = c.to_float_bits();
                    for i in 0..4 {
                        self.vertices[i * 6 + 2] = col;
                    }
                }
                LMarkerControl::pos => self.vertices[0] = p1 as f32 * Vars::tilesize as f32,
                LMarkerControl::posi => self.set_pos(p1 as i32, p2, p3),
                LMarkerControl::uvi => self.set_uv(p1 as i32, p2, p3),
                _ => {}
            }
        }
        if !p2.is_nan() && type_ == LMarkerControl::pos {
            // `vertices[1] = (float)p1 * tilesize` (Java uses p1 here)
            self.vertices[1] = p1 as f32 * Vars::tilesize as f32;
        }
        if !p1.is_nan() && !p2.is_nan() && type_ == LMarkerControl::colori {
            self.set_color(p1 as i32, p2);
        }
    }
    fn set_texture(&mut self, texture: Option<TextureValue>) {
        if let Some(t) = texture {
            self.texture.value = TextureValueBox(t);
        }
        if Vars::headless() {
            return;
        }
        let first_update = self.fetched_region.is_none();
        let prev = self.fetched_region.clone().unwrap_or_default();
        let mut region = prev.clone();
        lookup_region(&self.texture.value.0, &mut region);
        self.fetched_region = Some(region);

        let unmap = |x: f32, from: f32, to: f32| if Mathf::equal(from, to) { x } else { (x - from) / (to - from) };
        if first_update {
            if self.map_region {
                self.map_region = false;
                for i in 0..4 {
                    let (u, v) = (self.vertices[i * 6 + 3] as f64, self.vertices[i * 6 + 4] as f64);
                    self.set_uv(i as i32, u, v);
                }
            }
        } else {
            for i in 0..4 {
                let u = unmap(self.vertices[i * 6 + 3], prev.u, prev.u2);
                let v = 1.0 - unmap(self.vertices[i * 6 + 4], prev.v, prev.v2);
                self.set_uv(i as i32, u as f64, v as f64);
            }
        }
    }
}

impl ObjectiveMarkerT for LightMarker {
    marker_base!();
    fn control(&mut self, type_: LMarkerControl, p1: f64, p2: f64, _p3: f64) {
        base_control(&mut self.autoscale, &mut self.draw_layer, type_, p1);
        pos_control(&mut self.pos, type_, p1, p2);
        if !p1.is_nan() {
            match type_ {
                LMarkerControl::radius => self.radius = p1 as f32,
                LMarkerControl::color => {
                    self.color.from_double(p1);
                }
                _ => {}
            }
        }
    }
}

dispatch!(
    with_marker, ObjectiveMarkerT,
    ShapeTextMarker, PointMarker, ShapeMarker, TextMarker, LineMarker, TextureMarker, QuadMarker, LightMarker
);

/// `marker.control(type, p1, p2, p3)` on a shared marker, including the `world`/`minimap`/`light` cases that update the
/// marker lists of `state.markers`.
pub fn control_marker(marker: &Obj, type_: LMarkerControl, p1: f64, p2: f64, p3: f64) {
    if !p1.is_nan() {
        let visible = nz(p1);
        match type_ {
            LMarkerControl::world => Vars::state().markers.update_marker(MarkerList::World, marker, visible),
            LMarkerControl::minimap => Vars::state().markers.update_marker(MarkerList::Map, marker, visible),
            LMarkerControl::light => Vars::state().markers.update_marker(MarkerList::Light, marker, visible),
            _ => {}
        }
    }
    with_marker(marker, |m| m.control(type_, p1, p2, p3));
}

/// `ObjectiveMarker.fetchText(String text)`
pub fn fetch_text(text: Option<&str>) -> String {
    let Some(text) = text else { return String::new() };
    let out = if let Some(key) = text.strip_prefix('@') {
        let locales = &Vars::state().map_locales;
        let bundle = Core::bundle();
        if Vars::mobile() {
            if locales.contains_property(&format!("{key}.mobile")) {
                locales.get_property(&format!("{key}.mobile"))
            } else if locales.contains_property(key) {
                locales.get_property(key)
            } else {
                bundle.get_or(&format!("{key}.mobile"), &bundle.get(key))
            }
        } else if locales.contains_property(key) {
            locales.get_property(key)
        } else {
            bundle.get(key)
        }
    } else {
        text.to_string()
    };
    crate::core::ui::UI::format_icons(&out)
}

// ---------------------------------------------------------------------------------------------------------------
// drawing (client)
// ---------------------------------------------------------------------------------------------------------------

/// `lookupRegion(Object texture, TextureRegion out)`
fn lookup_region(texture: &TextureValue, out: &mut TextureRegion) {
    use crate::world::blocks::logic::canvas_block::CanvasBuild;
    use crate::world::blocks::logic::logic_display::LogicDisplayBuild;
    use arc_core::assets::asset_descriptor::AssetType;
    use arc_core::graphics::texture::Texture;

    match texture {
        TextureValue::Str(name) => {
            let region = Core::atlas().find(name);
            if region.found() {
                out.set_region(&region);
            } else if Core::assets().is_loaded_type(name, AssetType::of::<Texture>()) {
                let t = Core::assets().get_typed::<Texture>(name);
                out.set_texture(&t);
            } else {
                out.set_region(&Core::atlas().find("error"));
            }
        }
        TextureValue::Content(c) => match c.as_unlockable().and_then(|u| u.unlockable().full_icon.borrow().clone()) {
            Some(icon) => out.set_region(&icon),
            None => out.set_region(&Core::atlas().find("error")),
        },
        TextureValue::Building(b) => {
            if let (Some(d), true) = (b.find_class::<LogicDisplayBuild>(), b.is_added()) {
                let root = d.root();
                let rd = LogicDisplayBuild::of(&*root);
                rd.ensure_buffer();
                rd.get_buffer_region(out);
            } else if let (Some(_), true) = (b.find_class::<CanvasBuild>(), b.is_added()) {
                let c = CanvasBuild::of(&**b);
                c.update_texture();
                if let Some(t) = c.texture.borrow().as_ref() {
                    out.set_texture(t);
                }
            } else {
                out.set_region(&Core::atlas().find("error"));
            }
        }
    }
}

/// `prepareTexture(ObjectiveMarker marker, Object texture)`: returns whether the marker must switch to the "error" texture.
fn prepare_texture(texture: &TextureValue) -> bool {
    use crate::world::blocks::logic::canvas_block::CanvasBuild;
    use crate::world::blocks::logic::logic_display::LogicDisplayBuild;

    if let TextureValue::Building(b) = texture {
        if b.find_class::<LogicDisplayBuild>().is_some() && b.is_added() {
            let root = LogicDisplayBuild::of(&**b).root();
            let rd = LogicDisplayBuild::of(&*root);
            let missing = rd.buffer.borrow().as_ref().is_none_or(|f| f.get_texture().is_disposed());
            if missing {
                return true;
            }
            LogicDisplayBuild::process_commands(&root);
        } else if b.find_class::<CanvasBuild>().is_some() && b.is_added() {
            let c = CanvasBuild::of(&**b);
            let missing = c.texture.borrow().as_ref().is_none_or(|t| t.is_disposed());
            if missing {
                return true;
            }
            c.update_texture();
        }
    }
    false
}

fn marker_fetched_text(fetched: &mut Option<String>, text: Option<&str>) -> String {
    if fetched.is_none() {
        *fetched = Some(fetch_text(text));
    }
    fetched.clone().unwrap_or_default()
}

fn scale_of(autoscale: bool, scale_factor: f32) -> f32 {
    if autoscale { scale_factor } else { 1.0 }
}

impl ShapeTextMarker {
    fn draw(&mut self, sf: f32) {
        // in case some idiot decides to make 9999999 sides and freeze the game
        let sides = self.sides.min(300);
        Draw::z(self.draw_layer);
        Lines::stroke_color(3.0 * sf, &Pal::gray);
        Lines::poly_rot(self.pos.x, self.pos.y, sides, (self.radius + 1.0) * sf, self.rotation);
        Lines::stroke_color(sf, &self.color);
        Lines::poly_rot(self.pos.x, self.pos.y, sides, (self.radius + 1.0) * sf, self.rotation);
        Draw::reset();

        let text = marker_fetched_text(&mut self.fetched_text, self.text.as_deref());

        // font size cannot be 0
        if Mathf::equal(self.font_size, 0.0) {
            return;
        }
        WorldLabelComp::draw_at(&text, self.pos.x, self.pos.y + self.radius * sf + self.text_height * sf, self.draw_layer, self.flags as i32, self.font_size * sf, self.text_align, self.line_align);
    }
}

impl PointMarker {
    fn draw(&mut self, sf: f32) {
        let rad = self.radius * Vars::tilesize as f32 * sf;
        let fin = pow2Out.apply((Time::get().global_time / 100.0) % 1.0);
        Draw::z(self.draw_layer);
        Lines::stroke_color(Scl::scl((1.0 - fin) * self.stroke + 0.1), &self.color);
        Lines::circle(self.pos.x, self.pos.y, rad * fin);
    }

    fn draw_light(&mut self, sf: f32) {
        let rad = self.radius * Vars::tilesize as f32 * sf;
        Vars::renderer().lights.add_circle(self.pos.x, self.pos.y, rad, &self.color, self.color.a);
    }
}

impl ShapeMarker {
    fn draw(&mut self, sf: f32) {
        // in case some idiot decides to make 9999999 sides and freeze the game
        let sides = self.sides.min(200);
        Draw::z(self.draw_layer);
        if !self.fill {
            if self.outline {
                Lines::stroke_color((self.stroke + 2.0) * sf, &Pal::gray);
                Lines::poly_range(self.pos.x, self.pos.y, sides, (self.radius + 1.0) * sf, self.rotation + self.start_angle, self.rotation + self.end_angle);
            }
            Lines::stroke_color(self.stroke * sf, &self.color);
            Lines::poly_range(self.pos.x, self.pos.y, sides, (self.radius + 1.0) * sf, self.rotation + self.start_angle, self.rotation + self.end_angle);
        } else {
            Draw::color_c(&self.color);
            if self.start_angle < self.end_angle {
                Fill::arc_sides(self.pos.x, self.pos.y, self.radius * sf, (self.end_angle - self.start_angle) / 360.0, self.rotation + self.start_angle, sides);
            } else {
                Fill::arc_sides(self.pos.x, self.pos.y, self.radius * sf, (self.start_angle - self.end_angle) / 360.0, self.rotation + self.end_angle, sides);
            }
        }
    }
}

impl TextMarker {
    fn draw(&mut self, sf: f32) {
        // font size cannot be 0
        if Mathf::equal(self.font_size, 0.0) {
            return;
        }
        let text = marker_fetched_text(&mut self.fetched_text, self.text.as_deref());
        WorldLabelComp::draw_at(&text, self.pos.x, self.pos.y, self.draw_layer, self.flags as i32, self.font_size * sf, self.text_align, self.line_align);
    }
}

impl LineMarker {
    fn draw(&mut self, sf: f32) {
        Draw::z(self.draw_layer);
        if self.outline {
            Lines::stroke_color((self.stroke + 2.0) * sf, &Pal::gray);
            Lines::line(self.pos.x, self.pos.y, self.end_pos.x, self.end_pos.y);
        }
        Lines::stroke_color(self.stroke * sf, &Color::white);
        Lines::line_colors(self.pos.x, self.pos.y, &self.color1, self.end_pos.x, self.end_pos.y, &self.color2);
    }

    fn draw_light(&mut self, _sf: f32) {
        Vars::renderer().lights.line(self.pos.x, self.pos.y, self.end_pos.x, self.end_pos.y, self.stroke, &self.color1, self.color1.a);
    }
}

impl TextureMarker {
    fn draw(&mut self, sf: f32) {
        if self.fetched_region.is_none() {
            let v = self.texture.value.0.clone();
            ObjectiveMarkerT::set_texture(self, Some(v));
        }
        if prepare_texture(&self.texture.value.0) {
            ObjectiveMarkerT::set_texture(self, Some(TextureValue::Str("error".to_string())));
        }
        let Some(region) = self.fetched_region.as_ref() else { return };

        let (mut width, mut height) = (self.width, self.height);
        // Zero width/height scales marker to original texture's size
        if Mathf::equal(width, 0.0) {
            width = region.width as f32 * region.scl() * Draw::xscl();
        }
        if Mathf::equal(height, 0.0) {
            height = region.height as f32 * region.scl() * Draw::yscl();
        }

        Draw::z(self.draw_layer);
        Draw::color_c(&self.color);
        Draw::rect_rot_wh(region, self.pos.x, self.pos.y, width * sf, height * sf, self.rotation);
    }
}

impl QuadMarker {
    fn draw(&mut self, _sf: f32) {
        if self.fetched_region.is_none() {
            let v = self.texture.value.0.clone();
            ObjectiveMarkerT::set_texture(self, Some(v));
        }
        if prepare_texture(&self.texture.value.0) {
            ObjectiveMarkerT::set_texture(self, Some(TextureValue::Str("error".to_string())));
        }
        let Some(tex) = self.fetched_region.as_ref().and_then(|r| r.texture.clone()) else { return };
        Draw::z(self.draw_layer);
        Draw::vert(&tex, &self.vertices, 0, self.vertices.len() as i32);
    }

    /// `setUv(int i, double u, double v)`
    fn set_uv(&mut self, i: i32, u: f64, v: f64) {
        if Vars::headless() || !(0..4).contains(&i) {
            return;
        }
        if self.fetched_region.is_none() {
            let t = self.texture.value.0.clone();
            ObjectiveMarkerT::set_texture(self, Some(t));
        }
        let Some(region) = self.fetched_region.clone() else { return };
        let i = i as usize;
        let (uw, vw) = match region.texture.as_ref() {
            Some(t) => (t.get_u_wrap(), t.get_v_wrap()),
            None => return,
        };
        use arc_core::graphics::texture::TextureWrap;
        if !u.is_nan() {
            let clamp_u = uw != TextureWrap::mirroredRepeat && uw != TextureWrap::repeat;
            self.vertices[i * 6 + 3] = Mathf::map(if clamp_u { Mathf::clamp(u as f32, 0.0, 1.0) } else { u as f32 }, 0.0, 1.0, region.u, region.u2);
        }
        if !v.is_nan() {
            let clamp_v = vw != TextureWrap::mirroredRepeat && vw != TextureWrap::repeat;
            self.vertices[i * 6 + 4] = Mathf::map(if clamp_v { 1.0 - Mathf::clamp(v as f32, 0.0, 1.0) } else { 1.0 - v as f32 }, 0.0, 1.0, region.v, region.v2);
        }
    }
}

impl LightMarker {
    fn draw_light(&mut self, sf: f32) {
        let rad = self.radius * Vars::tilesize as f32 * sf;
        Vars::renderer().lights.add_circle(self.pos.x, self.pos.y, rad, &self.color, self.color.a);
    }
}

/// `marker.draw(scaleFactor)` (`light`: `marker.drawLight(scaleFactor)`) on a shared marker; `scale_factor` is the renderer's
/// `4 / displayScale`, applied only to `autoscale` markers. The default `drawLight` draws the marker itself.
pub fn draw_marker(marker: &Obj, scale_factor: f32, light: bool) {
    let mut b = marker.borrow_mut();
    macro_rules! go {
        ($t:ident, draw: $d:expr, light: $l:expr) => {
            if let Some(m) = b.downcast_mut::<$t>() {
                let sf = scale_of(m.autoscale, scale_factor);
                if light { $l(m, sf) } else { $d(m, sf) }
                return;
            }
        };
    }
    go!(ShapeTextMarker, draw: ShapeTextMarker::draw, light: ShapeTextMarker::draw);
    go!(PointMarker, draw: PointMarker::draw, light: PointMarker::draw_light);
    go!(ShapeMarker, draw: ShapeMarker::draw, light: ShapeMarker::draw);
    go!(TextMarker, draw: TextMarker::draw, light: TextMarker::draw);
    go!(LineMarker, draw: LineMarker::draw, light: LineMarker::draw_light);
    go!(TextureMarker, draw: TextureMarker::draw, light: TextureMarker::draw);
    go!(QuadMarker, draw: QuadMarker::draw, light: QuadMarker::draw);
    go!(LightMarker, draw: |_m: &mut LightMarker, _sf: f32| {}, light: LightMarker::draw_light);
}

/// The markers of the running objectives (`eachRunning`) followed by `list`, as the renderers draw them.
/// `which`: 0 = world, 1 = minimap, 2 = light (the per-objective flag that is tested, `!= -1`).
pub fn visible_markers(which: u8) -> Vec<Obj> {
    let state = Vars::state();
    let mut out = Vec::new();
    for obj in state.rules.objectives.running() {
        let markers: Vec<Obj> = match with_objective(&obj, |o| o.markers_field().iter().map(|m| m.0.clone()).collect::<Vec<_>>()) {
            Some(m) => m,
            None => continue,
        };
        for m in markers {
            let flag = with_marker(&m, |mk| match which {
                0 => mk.world(),
                1 => mk.minimap(),
                _ => mk.light(),
            });
            if flag.is_some_and(|f| f != -1) {
                out.push(m);
            }
        }
    }
    let list = match which {
        0 => &state.markers.world_markers,
        1 => &state.markers.map_markers,
        _ => &state.markers.light_markers,
    };
    out.extend(list.iter().cloned());
    out
}

/// Which marker list of `MapMarkers`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MarkerList {
    World,
    Map,
    Light,
}

// ---------------------------------------------------------------------------------------------------------------
// the executor
// ---------------------------------------------------------------------------------------------------------------

/// Handles and executes in-map objectives.
#[derive(Default, Clone)]
pub struct MapObjectives {
    /// All objectives the executor contains. Do not modify directly, ever!
    pub all: Vec<Obj>,
}

/// `mindustry.game.MapObjectives` for reflection.
pub static MAP_OBJECTIVES_CLASS: Class = Class {
    new_instance: Some(|| Value::obj(MapObjectives::default())),
    ..Class::plain("mindustry.game.MapObjectives", Some(&r::OBJECT))
};

impl Reflect for MapObjectives {
    fn get_class(&self) -> &'static Class {
        &MAP_OBJECTIVES_CLASS
    }

    fn get_field(&self, name: &str) -> Value {
        panic!("IllegalArgumentException: no field {name} in mindustry.game.MapObjectives")
    }

    fn set_field(&mut self, name: &str, _value: Value) {
        panic!("IllegalArgumentException: no field {name} in mindustry.game.MapObjectives")
    }
}

impl ClassOf for MapObjectives {
    const CLASS: &'static Class = &MAP_OBJECTIVES_CLASS;
}

impl HasClass for MapObjectives {
    fn class() -> &'static Class {
        &MAP_OBJECTIVES_CLASS
    }
}

impl ToValue for MapObjectives {
    fn to_value(&self) -> Value {
        Value::obj(self.clone())
    }
}

impl FromValue for MapObjectives {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Obj(o) => o.borrow().downcast_ref::<MapObjectives>().expect("ClassCastException: not a MapObjectives").clone(),
            _ => panic!("IllegalArgumentException: expected MapObjectives"),
        }
    }
}

impl PartialEq for MapObjectives {
    fn eq(&self, other: &Self) -> bool {
        self.all.len() == other.all.len() && self.all.iter().zip(other.all.iter()).all(|(a, b)| Rc::ptr_eq(a, b))
    }
}

impl MapObjectives {
    /// `MapObjectives()`
    pub fn new() -> MapObjectives {
        MapObjectives::default()
    }

    /// `MapObjectives(Seq<MapObjective> all)`
    pub fn with_all(all: Vec<Obj>) -> MapObjectives {
        MapObjectives { all }
    }

    /// Registers the class tags (`registerObjective`/`registerMarker`/`registerLegacyMarker`) in `json`.
    pub fn register_types(json: &mut Json) {
        fn tag(json: &mut Json, class: &'static Class, suffix: &str) {
            let simple = class.name.rsplit('$').next().unwrap_or(class.name);
            let name = simple.replace(suffix, "");
            json.add_class_tag(&Strings::camelize(&name), class);
            json.add_class_tag(&name, class);
        }
        for c in OBJECTIVE_CLASSES {
            tag(json, c, "Objective");
        }
        for c in MARKER_CLASSES {
            tag(json, c, "Marker");
        }
        // `registerLegacyMarker("Minimap", PointMarker::new)`
        json.add_class_tag(&Strings::camelize("Minimap"), &POINT_MARKER_CLASS);
        json.add_class_tag("Minimap", &POINT_MARKER_CLASS);
    }

    /// `allMarkerTypeNames`
    pub fn all_marker_type_names() -> Vec<String> {
        MARKER_CLASSES
            .iter()
            .map(|c| {
                let simple = c.name.rsplit('$').next().unwrap_or(c.name);
                Strings::camelize(&simple.replace("Marker", ""))
            })
            .collect()
    }

    /// `markerNameToType.get(name)`: a new marker of the registered type (also the camelized and legacy names).
    pub fn new_marker(name: &str) -> Option<Obj> {
        for class in MARKER_CLASSES {
            let simple = class.name.rsplit('$').next().unwrap_or(class.name).replace("Marker", "");
            if name == simple || name == Strings::camelize(&simple) {
                return match (class.new_instance?)() {
                    Value::Obj(o) => Some(o),
                    _ => None,
                };
            }
        }
        if name == "Minimap" || name == Strings::camelize("Minimap") {
            return match (POINT_MARKER_CLASS.new_instance?)() {
                Value::Obj(o) => Some(o),
                _ => None,
            };
        }
        None
    }

    /// Adds all given objectives to the executor as root objectives.
    pub fn add(&mut self, objectives: Vec<Obj>) {
        for objective in objectives {
            self.flatten(&objective);
        }
    }

    /// Recursively adds the objective and its children.
    fn flatten(&mut self, objective: &Obj) {
        let children: Vec<Obj> = with_objective(objective, |o| std::mem::take(o.children_mut())).unwrap_or_default();
        for child in &children {
            self.flatten(child);
        }
        self.all.push(objective.clone());
    }

    /// Updates all objectives this executor contains.
    pub fn update(&self) {
        let running = self.running();
        for obj in running {
            // objectives cannot get completed on the client, but they do try to update for timers and such
            let done = with_objective(&obj, |o| o.update()).unwrap_or(false);
            if done && !Vars::net().client() {
                let index = self.all.iter().position(|a| Rc::ptr_eq(a, &obj)).map_or(-1, |i| i as i32);
                crate::gen_::call::Call::complete_objective(index);
            }
        }
    }

    /// `get(int index)`
    pub fn get(&self, index: i32) -> Option<Obj> {
        if index < 0 || index as usize >= self.all.len() { None } else { Some(self.all[index as usize].clone()) }
    }

    /// @return Whether there are any qualified objectives at all.
    pub fn any(&self) -> bool {
        !self.running().is_empty()
    }

    /// `clear()`
    pub fn clear(&mut self) {
        self.all.clear();
    }

    /// All qualified in-map objectives (`eachRunning`).
    pub fn running(&self) -> Vec<Obj> {
        self.all.iter().filter(|o| with_objective(o, |o| o.qualified()).unwrap_or(false)).cloned().collect()
    }
}

macro_rules! class_list {
    ($name:ident, $( $stat:ident ),*) => {
        pub const $name: &[&'static Class] = &[$( &$stat ),*];
    };
}

// the class statics generated by the derives
use __CLASS_ResearchObjective as RESEARCH_CLASS;
use __CLASS_ProduceObjective as PRODUCE_CLASS;
use __CLASS_ItemObjective as ITEM_CLASS;
use __CLASS_CoreItemObjective as CORE_ITEM_CLASS;
use __CLASS_BuildCountObjective as BUILD_COUNT_CLASS;
use __CLASS_UnitCountObjective as UNIT_COUNT_CLASS;
use __CLASS_DestroyUnitsObjective as DESTROY_UNITS_CLASS;
use __CLASS_TimerObjective as TIMER_CLASS;
use __CLASS_DestroyBlockObjective as DESTROY_BLOCK_CLASS;
use __CLASS_DestroyBlocksObjective as DESTROY_BLOCKS_CLASS;
use __CLASS_CommandModeObjective as COMMAND_MODE_CLASS;
use __CLASS_FlagObjective as FLAG_CLASS;
use __CLASS_DestroyCoreObjective as DESTROY_CORE_CLASS;
use __CLASS_ShapeTextMarker as SHAPE_TEXT_MARKER_CLASS;
use __CLASS_PointMarker as POINT_MARKER_CLASS;
use __CLASS_ShapeMarker as SHAPE_MARKER_CLASS;
use __CLASS_TextMarker as TEXT_MARKER_CLASS;
use __CLASS_LineMarker as LINE_MARKER_CLASS;
use __CLASS_TextureMarker as TEXTURE_MARKER_CLASS;
use __CLASS_QuadMarker as QUAD_MARKER_CLASS;
use __CLASS_LightMarker as LIGHT_MARKER_CLASS;

class_list!(
    OBJECTIVE_CLASSES,
    RESEARCH_CLASS, PRODUCE_CLASS, ITEM_CLASS, CORE_ITEM_CLASS, BUILD_COUNT_CLASS, UNIT_COUNT_CLASS, DESTROY_UNITS_CLASS,
    TIMER_CLASS, DESTROY_BLOCK_CLASS, DESTROY_BLOCKS_CLASS, DESTROY_CORE_CLASS, COMMAND_MODE_CLASS, FLAG_CLASS
);
class_list!(
    MARKER_CLASSES,
    SHAPE_TEXT_MARKER_CLASS, POINT_MARKER_CLASS, SHAPE_MARKER_CLASS, TEXT_MARKER_CLASS, LINE_MARKER_CLASS, TEXTURE_MARKER_CLASS,
    QUAD_MARKER_CLASS, LIGHT_MARKER_CLASS
);

/// The `JsonIO` serializer of `MapObjectives` (write/read of the whole list with parents and editor positions).
pub fn objectives_serializer_write(json: &mut Json, exec: &MapObjectives) -> JResult<()> {
    json.write_array_start()?;
    for obj in &exec.all {
        let class = obj.borrow().get_class();
        json.write_object_start_typed(class, None)?;
        json.write_fields(&Value::Obj(obj.clone()))?;

        json.write_array_start_named("parents")?;
        let parents: Vec<Obj> = with_objective(obj, |o| o.parents().clone()).unwrap_or_default();
        for parent in &parents {
            let idx = exec.all.iter().position(|a| Rc::ptr_eq(a, parent)).map_or(-1, |i| i as i32);
            json.write_value(&Value::Int(idx))?;
        }
        json.write_array_end()?;

        let (ex, ey) = with_objective(obj, |o| {
            let (x, y) = o.editor();
            (*x, *y)
        })
        .unwrap_or((-999, -999));
        json.write_value_named("editorPos", &Value::Int(Point2::pack(ex, ey)))?;
        json.write_object_end()?;
    }
    json.write_array_end()
}

/// `read(Json json, JsonValue data, Class type)` of the `MapObjectives` serializer.
pub fn objectives_serializer_read(json: &mut Json, data: &JsonValue) -> JResult<MapObjectives> {
    let mut exec = MapObjectives::new();
    // First iteration to instantiate the objectives.
    for value in data.iter() {
        // glenn why did you implement this in the least backwards compatible way possible
        // the old objectives had lowercase class tags, now they're uppercase and either way I can't deserialize them without errors
        if let Some(class) = if value.has("class") { value.get_string("class") } else { None } {
            if class.chars().next().is_some_and(|c| c.is_lowercase()) {
                return Ok(MapObjectives::new());
            }
        }

        let v = json.read_value(Some(&MAP_OBJECTIVE_CLASS), Some(&value))?;
        let obj = match v {
            Value::Obj(o) => o,
            _ => continue,
        };

        if let Some(pos) = value.get("editorPos") {
            let pos = pos.as_int();
            with_objective(&obj, |o| {
                let (x, y) = o.editor();
                *x = Point2::x_of(pos) as i32;
                *y = Point2::y_of(pos) as i32;
            });
        }

        exec.all.push(obj.clone());
        with_objective(&obj, |o| o.validate());
    }

    // Second iteration to map the parents.
    for (i, value) in data.iter().enumerate() {
        if let Some(parents) = value.get("parents") {
            for parent in parents.iter() {
                let val = parent.as_int();
                if val >= 0 && (val as usize) < exec.all.len() {
                    let p = exec.all[val as usize].clone();
                    with_objective(&exec.all[i], |o| o.parents_mut().push(p));
                }
            }
        }
    }

    Ok(exec)
}

#[allow(dead_code)]
fn _unused(_: &Content) {}
