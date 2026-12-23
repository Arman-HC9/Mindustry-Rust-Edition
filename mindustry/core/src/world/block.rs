// port of: Mindustry-160.8/core/src/mindustry/world/Block.java


//! Port notes: blocks have hundreds of subclasses, so they are referenced as `&'static dyn BlockT` (the outer
//! object, whose class table `BlockVt` holds the overridden methods, like `ContentVt` for content methods); the
//! constructor stores it in the `Block` part (`self_block`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::func::prov::Prov;

use crate::gen_::Buildingc;
use crate::gen_::building::Building;
use crate::world::consumers::consume::{ConsumeT, leak as consume_leak, same_consume};
use crate::world::consumers::consume_coolant::ConsumeCoolant;
use crate::world::consumers::consume_items::ConsumeItems;
use crate::world::consumers::consume_liquid::ConsumeLiquid;
use crate::world::consumers::consume_liquids::ConsumeLiquids;
use crate::world::consumers::consume_power::{ConsumePower, ConsumePowerT};
use crate::world::consumers::consume_power_condition::ConsumePowerCondition;
use crate::world::consumers::consume_power_dynamic::ConsumePowerDynamic;
use crate::world::tile::Tile;
use std::sync::Arc;
use arc_core::util::eachable::Eachable;
use crate::ui::bar::Bar;
use arc_core::math::geom::point2::Point2;
use arc_core::struct_::seq::Seq;
use crate::entities::units::build_plan::BuildPlan;

use arc_core::audio::sound::Sound;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::rect::Rect;
use arc_core::struct_::enum_set::EnumSet;
use arc_core::struct_::object_float_map::ObjectFloatMap;

use crate::content::fx::Fx;
use crate::ctype::content::{ContentT, ContentVt, leak};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableExt, UnlockableT};
use crate::logic::l_access::LAccess;
use crate::logic::l_var::LObj;
use crate::logic::senseable::{Senseable, Sensed};
use crate::entities::effect_class::EffectT;
use crate::entities::target_priority::TargetPriority;
use crate::game::team::Team;
use crate::gen_::Sounds;
use crate::graphics::building_cache_layer::BuildingCacheLayer;
use crate::type_::category::Category;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::blocks::attributes::Attributes;
use crate::world::meta::block_flag::BlockFlag;
use crate::world::meta::block_group::BlockGroup;
use crate::world::meta::build_visibility::BuildVisibility;
use crate::world::meta::env::Env;

/// A block (the outer object of a block subclass).
pub trait BlockT: UnlockableT {
    /// The `Block` part.
    fn block(&self) -> &Block;
    /// The class table of the outer object's class.
    fn block_vt(&self) -> &'static BlockVt;
}

impl std::ops::Deref for dyn BlockT {
    type Target = Block;

    fn deref(&self) -> &Block {
        self.block()
    }
}

/// `impl BlockT` for a block class: its `Block` part is found through the content class chain.
#[macro_export]
macro_rules! impl_block {
    ($ty:ty, $vt:expr) => {
        impl $crate::world::block::BlockT for $ty {
            fn block(&self) -> &$crate::world::block::Block {
                (self as &dyn $crate::ctype::content::ContentT)
                    .find_class::<$crate::world::block::Block>()
                    .unwrap()
            }

            fn block_vt(&self) -> &'static $crate::world::block::BlockVt {
                &$vt
            }
        }
    };
}

/// The constructor of a block's building class (`BlockVt.build_type`).
pub type BuildType = fn(&'static dyn BlockT) -> Rc<dyn Buildingc>;

/// The overridable methods of `Block` (Java virtual methods), called with the outer object.
pub struct BlockVt {
    /// `outputsItems()`
    pub outputs_items: fn(&dyn BlockT) -> bool,
    /// `rotatedOutput(int x, int y)`
    /// `getDisplayIcon(Tile tile)`
    pub get_display_icon: fn(&dyn BlockT, &crate::world::tile::Tile) -> Option<arc_core::graphics::g2d::texture_region::TextureRegion>,
    /// `getDisplayName(Tile tile)`
    pub get_display_name: fn(&dyn BlockT, &crate::world::tile::Tile) -> String,
    /// `minimapColor(Tile tile)`: a custom minimap color for this or 0 to use default colors.
    pub minimap_color: fn(&dyn BlockT, &crate::world::tile::Tile) -> i32,
    pub rotated_output: fn(&dyn BlockT, i32, i32) -> bool,
    /// `isAccessible()`
    pub is_accessible: fn(&dyn BlockT) -> bool,
    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub can_place_on: fn(&dyn BlockT, &Rc<Tile>, &'static Team, i32) -> bool,
    /// `canBreak(Tile tile)`
    pub can_break: fn(&dyn BlockT, &Rc<Tile>) -> bool,
    /// `placeBegan(Tile tile, Block previous, Unit builder)`
    pub place_began: fn(
        &dyn BlockT,
        &Rc<Tile>,
        Option<&'static dyn BlockT>,
        Option<&Rc<dyn crate::gen_::Unitc>>,
    ),
    /// `placeEnded(Tile tile, Unit builder, int rotation, Object config)`
    /// `editorPicked(Tile tile)`: called when pick blocked in the editor.
    pub editor_picked: fn(&dyn BlockT, &Rc<Tile>),
    /// `LegacyBlock.removeSelf(Tile tile)`: removes this block from the world, or replaces it with something else (only legacy blocks).
    pub remove_self: Option<fn(&dyn BlockT, &Rc<Tile>)>,
    /// `reinitializeConsumers()`
    pub reinitialize_consumers: fn(&dyn BlockT),
    /// `checkContentArrayCapacity(int items, int liquids)`
    pub check_content_array_capacity: fn(&dyn BlockT, i32, i32),
    /// `getPlanConfigs(Seq<UnlockableContent> options)`: fills the list with the configuration options this block has (plans only).
    pub get_plan_configs: fn(&dyn BlockT, &mut Vec<&'static dyn crate::ctype::unlockable_content::UnlockableT>),
    /// `buildEditorConfig(Table table)`: sets up the configuration UI in the editor (`editorConfigurable` must be true).
    /// The config value is assigned to `lastConfig`.
    pub build_editor_config: fn(&dyn BlockT, &Rc<arc_core::scene::ui::layout::table::Table>),
    /// `onPicked(Tile tile)`: called when the block is picked (middle click). Clientside only!
    pub on_picked: fn(&dyn BlockT, &Rc<Tile>),
    /// `getConfig(Tile tile)`: the config value returned when this block is picked on a certain tile (non-buildings only).
    pub get_config: fn(&dyn BlockT, &Rc<Tile>) -> Option<crate::io::type_io::JObj>,
    pub place_ended: fn(
        &dyn BlockT,
        &Rc<Tile>,
        Option<&Rc<dyn crate::gen_::Unitc>>,
        i32,
        Option<&crate::io::type_io::JObj>,
    ),
    /// `beforePlaceBegan(Tile tile, Block previous)`
    pub before_place_began: fn(&dyn BlockT, &Rc<Tile>, Option<&'static dyn BlockT>),
    /// `Autotiler.blends(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)` (false for blocks that are not Autotilers)
    pub blends: fn(&dyn BlockT, &Rc<Tile>, i32, i32, i32, i32, &'static dyn BlockT) -> bool,
    /// `rotatedOutput(int fromX, int fromY, Tile destination)`
    pub rotated_output_dest: fn(&dyn BlockT, i32, i32, &crate::world::tile::Tile) -> bool,
    /// `synthetic()`
    pub synthetic: fn(&dyn BlockT) -> bool,
    /// `canReplace(Block other)`
    pub can_replace: fn(&dyn BlockT, &dyn BlockT) -> bool,
    /// `hasBuilding()`
    pub has_building: fn(&dyn BlockT) -> bool,
    /// `isFloor()`
    pub is_floor: fn(&dyn BlockT) -> bool,
    /// `checkForceDark(Tile tile)`
    pub check_force_dark: fn(&dyn BlockT, &Rc<Tile>) -> bool,
    /// `isDarkened(Tile tile)`
    pub is_darkened: fn(&dyn BlockT, &Rc<Tile>) -> bool,
    /// `blockChanged(Tile tile)`
    pub block_changed: fn(&dyn BlockT, &Rc<Tile>),
    /// `Floor.floorChanged(Tile tile)` (in the block table: floors are blocks)
    pub floor_changed: fn(&dyn BlockT, &Rc<Tile>),
    /// `drawBase(Tile tile)`
    pub draw_base: fn(&dyn BlockT, &Rc<Tile>),
    /// `drawBaseCached(Tile tile)`
    pub draw_base_cached: fn(&dyn BlockT, &Rc<Tile>),
    /// `icons()`
    pub icons: fn(&dyn BlockT) -> Vec<TextureRegion>,
    /// `getRegionsToOutline(Seq<TextureRegion> out)`
    pub get_regions_to_outline: fn(&dyn BlockT, &mut Vec<TextureRegion>),
    /// `drawShadow(Tile tile)`
    pub draw_shadow: fn(&dyn BlockT, &Rc<Tile>),
    /// `drawEnvironmentLight(Tile tile)`
    pub draw_environment_light: fn(&dyn BlockT, &Rc<Tile>),
    /// `drawOverlay(float x, float y, int rotation)`: drawn when placing and when hovering over.
    pub draw_overlay: fn(&dyn BlockT, f32, f32, i32),
    /// `setBars()`
    pub set_bars: fn(&dyn BlockT),
    /// `drawPlace(int x, int y, int rotation, boolean valid)`: drawn when you are placing a block.
    pub draw_place: fn(&dyn BlockT, i32, i32, i32, bool),
    /// `drawPlan(BuildPlan plan, Eachable<BuildPlan> list, boolean valid, float alpha)`
    pub draw_plan: fn(&dyn BlockT, &Rc<BuildPlan>, &dyn Eachable<Rc<BuildPlan>>, bool, f32),
    /// `drawPlanRegion(BuildPlan plan, Eachable<BuildPlan> list)`
    pub draw_plan_region: fn(&dyn BlockT, &Rc<BuildPlan>, &dyn Eachable<Rc<BuildPlan>>),
    /// `drawDefaultPlanRegion(BuildPlan plan, Eachable<BuildPlan> list)`
    pub draw_default_plan_region: fn(&dyn BlockT, &Rc<BuildPlan>, &dyn Eachable<Rc<BuildPlan>>),
    /// `getPlanRegion(BuildPlan plan, Eachable<BuildPlan> list)`
    pub get_plan_region: fn(&dyn BlockT, &Rc<BuildPlan>, &dyn Eachable<Rc<BuildPlan>>) -> TextureRegion,
    /// `drawPlanConfig(BuildPlan plan, Eachable<BuildPlan> list)`
    pub draw_plan_config: fn(&dyn BlockT, &Rc<BuildPlan>, &dyn Eachable<Rc<BuildPlan>>),
    /// `drawPlanConfigTop(BuildPlan plan, Eachable<BuildPlan> list)`
    pub draw_plan_config_top: fn(&dyn BlockT, &Rc<BuildPlan>, &dyn Eachable<Rc<BuildPlan>>),
    /// `planConfigClipSize()`
    pub plan_config_clip_size: fn(&dyn BlockT) -> f32,
    /// `getReplacement(BuildPlan req, Seq<BuildPlan> plans)`: a possible replacement for this block when placed in a line by the player.
    pub get_replacement: fn(&dyn BlockT, &Rc<BuildPlan>, &Seq<Rc<BuildPlan>>) -> &'static dyn BlockT,
    /// `handlePlacementLine(Seq<BuildPlan> plans)`: mutates the given list of plans used during line placement.
    pub handle_placement_line: fn(&dyn BlockT, &mut Seq<Rc<BuildPlan>>),
    /// `changePlacementPath(Seq<Point2> points, int rotation)`
    pub change_placement_path: fn(&dyn BlockT, &mut Seq<Point2>, i32),
    /// `changePlacementPath(Seq<Point2> points, int rotation, boolean diagonalOn)`
    pub change_placement_path_diagonal: fn(&dyn BlockT, &mut Seq<Point2>, i32, bool),
    /// `displayShadow(Tile tile)`
    pub display_shadow: fn(&dyn BlockT, &Rc<Tile>) -> bool,
    /// `Floor.drawNonLayer(Tile tile, CacheLayer layer)` (nothing for blocks that are not floors)
    pub draw_non_layer:
        fn(&dyn BlockT, &Rc<Tile>, &'static dyn crate::graphics::cache_layer::CacheLayerT),
    /// `isOverlay()`: `this instanceof OverlayFloor`
    pub is_overlay: fn(&dyn BlockT) -> bool,
    /// `shouldIndex(Tile tile)`
    pub should_index: fn(&dyn BlockT, &Rc<Tile>) -> bool,
    /// `pointConfig(Object config, Cons<Point2> transformer)`
    pub point_config: fn(
        &dyn BlockT,
        Option<crate::io::type_io::JObj>,
        &mut dyn FnMut(&mut arc_core::math::geom::point2::Point2),
    ) -> Option<crate::io::type_io::JObj>,
    /// The building class declared by the block class (or the nearest superclass that declares one): what
    /// `initBuilding()` finds by reflection. `None` = `Building::create`.
    pub build_type: Option<BuildType>,
}

/// The class of a configuration value, key of `Block.configurations` (`void.class` is `Void`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConfigKind {
    Void,
    Item,
    Block,
    Liquid,
    UnitType,
    UnlockableContent,
    Int,
    Bool,
    Str,
    Point2,
    Point2Array,
    Bytes,
    Ints,
    UnitCommand,
    Char,
    Vec2,
    Team,
    LAccess,
    Float,
    Long,
    Double,
    Other,
}

impl ConfigKind {
    /// Whether `UnlockableContent.class.isAssignableFrom(key)`.
    pub fn is_unlockable_content(self) -> bool {
        matches!(
            self,
            ConfigKind::Item
                | ConfigKind::Block
                | ConfigKind::Liquid
                | ConfigKind::UnitType
                | ConfigKind::UnlockableContent
        )
    }
}

/// A configuration handler (`Cons2<Building, Object>`).
pub type ConfigFn =
    std::rc::Rc<dyn Fn(&std::rc::Rc<dyn crate::gen_::Buildingc>, &crate::io::type_io::JObj)>;

#[mindustry_attrs::loads]
pub struct Block {
    pub unlockable: UnlockableContent,

    /// If true, buildings have an ItemModule.
    pub has_items: Cell<bool>,
    /// If true, buildings have a LiquidModule.
    pub has_liquids: Cell<bool>,
    /// If true, buildings have a PowerModule.
    pub has_power: Cell<bool>,
    /// Flag for determining whether this block outputs liquid somewhere; used for connections.
    pub outputs_liquid: Cell<bool>,
    /// Used by certain power blocks (nodes) to flag as non-consuming of power. True by default, even if this block has no power.
    pub consumes_power: Cell<bool>,
    /// If true, this block is a generator that can produce power.
    pub outputs_power: Cell<bool>,
    /// If false, power nodes cannot connect to this block.
    pub connected_power: Cell<bool>,
    /// If true, this block can conduct power like a cable.
    pub conductive_power: Cell<bool>,
    /// If true, this block can output payloads; affects blending.
    pub outputs_payload: Cell<bool>,
    /// If true, this block can input payloads. Affects unit payload enter and pathfinding behaviors.
    pub accepts_unit_payloads: Cell<bool>,
    /// If true, payloads will attempt to move into this block.
    pub accepts_payload: Cell<bool>,
    /// Visual flag use for blending of certain transportation blocks.
    pub accepts_items: Cell<bool>,
    /// If true, this block won't be affected by the onlyDepositCore rule.
    pub always_allow_deposit: Cell<bool>,
    /// If false, this block cannot be placed in payloads.
    pub allowed_in_payloads: Cell<bool>,
    /// Cooldown, in seconds, applied to player item depositing when any item is deposited to this block. Overrides the itemDepositCooldown if non-negative.
    pub deposit_cooldown: Cell<f32>,
    /// If true, all item capacities of this block are separate instead of pooled as one number.
    pub separate_item_capacity: Cell<bool>,
    /// maximum items this block can carry (usually, this is per-type of item)
    pub item_capacity: Cell<i32>,
    /// maximum total liquids this block can carry if hasLiquids = true. Default value is 10, scales with max liquid consumption in ConsumeLiquid
    pub liquid_capacity: Cell<f32>,
    /// higher numbers increase liquid output speed; TODO remove and replace with better liquids system
    pub liquid_pressure: Cell<f32>,
    /// If true, this block outputs to its facing direction, when applicable.
    /// Used for blending calculations.
    pub output_facing: Cell<bool>,
    /// if true, this block does not accept input from the sides (used for armored conveyors)
    pub no_side_blend: Cell<bool>,
    /// whether to display flow rate
    pub display_flow: Cell<bool>,
    /// whether this block is visible in the editor
    pub in_editor: Cell<bool>,
    /// if true, {@link #buildEditorConfig(Table)} will be called for configuring this block in the editor.
    pub editor_configurable: Cell<bool>,
    /// whether to save the last config and apply it to newly placed blocks
    pub save_config: Cell<bool>,
    /// whether to allow copying the config through middle click
    pub copy_config: Cell<bool>,
    /// if true, double-tapping this configurable block clears configuration.
    pub clear_on_double_tap: Cell<bool>,
    pub update: Cell<bool>,
    /// whether this block has health and can be destroyed. note that setting this to false does nothing if update = true!
    pub destructible: Cell<bool>,
    /// whether unloaders work on this block
    pub unloadable: Cell<bool>,
    /// if true, this block acts a duct and will connect to armored ducts from the side.
    pub is_duct: Cell<bool>,
    /// whether units can resupply by taking items from this block
    pub allow_resupply: Cell<bool>,
    /// whether this is solid
    pub solid: Cell<bool>,
    /// whether this block CAN be solid.
    pub solidifes: Cell<bool>,
    /// if true, this counts as a non-solid block to this team.
    pub team_passable: Cell<bool>,
    /// if true, this block cannot be hit by bullets unless explicitly targeted.
    pub under_bullets: Cell<bool>,
    /// whether this is rotatable
    pub rotate: Cell<bool>,
    /// if rotate is true and this is false, the region won't rotate when drawing
    pub rotate_draw: Cell<bool>,
    /// if rotate is true and this is false, the region won't rotate when drawing in the editor
    pub rotate_draw_editor: Cell<bool>,
    /// visual rotation offset used in broken plan rendering
    pub visual_rotation_offset: Cell<f32>,
    /// if rotate = false and this is true, rotation will be locked at 0 when placing (default); advanced use only
    pub lock_rotation: Cell<bool>,
    /// if true, this block won't face the line drag direction
    pub ignore_line_rotation: Cell<bool>,
    /// if true, schematic flips with this block are inverted.
    pub invert_flip: Cell<bool>,
    /// number of different variant regions to use
    pub variants: Cell<i32>,
    /// whether to draw a rotation arrow - this does not apply to lines of blocks
    pub draw_arrow: Cell<bool>,
    /// whether to draw the team corner by default
    pub draw_team_overlay: Cell<bool>,
    /// for static blocks only: if true, tile data() is saved in world data.
    pub save_data: Cell<bool>,
    /// whether you can break this with rightclick
    pub breakable: Cell<bool>,
    /// if true, this block will be broken by certain units stepping/moving over it
    pub unit_move_breakable: Cell<bool>,
    /// whether to add this block to brokenblocks
    pub rebuildable: Cell<bool>,
    /// if true, this logic-related block can only be used with privileged processors (or is one itself)
    pub privileged: Cell<bool>,
    /// whether this block can only be placed on water
    pub requires_water: Cell<bool>,
    /// whether this block can be placed on any liquids, anywhere
    pub placeable_liquid: Cell<bool>,
    /// whether this block can be placed directly by the player via PlacementFragment
    pub placeable_player: Cell<bool>,
    /// whether this floor can be placed on.
    pub placeable_on: Cell<bool>,
    /// whether this block has insulating properties.
    pub insulated: Cell<bool>,
    /// whether the sprite is a full square.
    pub square_sprite: Cell<bool>,
    /// whether this block absorbs laser attacks.
    pub absorb_lasers: Cell<bool>,
    /// if false, the status is never drawn
    pub enable_draw_status: Cell<bool>,
    /// whether to draw disabled status
    pub draw_disabled: Cell<bool>,
    /// whether to automatically reset enabled status after a logic block has not interacted for a while.
    pub auto_reset_enabled: Cell<bool>,
    /// if true, the block stops updating when disabled
    pub no_update_disabled: Cell<bool>,
    /// if true, this block updates when it's a payload in a unit.
    pub update_in_units: Cell<bool>,
    /// if true, this block updates in payloads in units regardless of the experimental game rule
    pub always_update_in_units: Cell<bool>,
    pub can_pickup: Cell<bool>,
    /// if false, only incinerable liquids are dropped when deconstructing; otherwise, all liquids are dropped.
    pub deconstruct_drop_all_liquid: Cell<bool>,
    /// Whether to use this block's color in the minimap. Only used for overlays.
    pub use_color: Cell<bool>,
    /// item that drops from this block, used for drills
    pub item_drop: Cell<Option<&'static Item>>,
    /// if true, this block cannot be mined by players. useful for annoying things like sand.
    pub player_unmineable: Cell<bool>,
    /// Health per square tile that this block occupies; essentially, this is multiplied by size * size. Overridden if health is > 0. If <0, the default is 40.
    pub scaled_health: Cell<f32>,
    /// building health; -1 to use scaledHealth
    pub health: Cell<i32>,
    /// damage absorption, similar to unit armor
    pub armor: Cell<f32>,
    /// base block explosiveness
    pub base_explosiveness: Cell<f32>,
    /// scaling of explosiveness based on items/liquids
    pub explosiveness_scale: Cell<f32>,
    /// scaling of explosion flammability based on items/liquids
    pub flammability_scale: Cell<f32>,
    /// base value for screen shake upon destruction
    pub base_shake: Cell<f32>,
    /// Bullet created when this block is destroyed.
    pub destroy_bullet:
        Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    /// if true, destroyBullet is spawned on the block's team instead of Derelict team
    pub destroy_bullet_same_team: Cell<bool>,
    /// liquid used for lighting
    pub light_liquid: Cell<Option<&'static dyn LiquidT>>,
    /// whether cracks are drawn when this block is damaged
    pub draw_cracks: Cell<bool>,
    /// whether rubble is created when this block is destroyed
    pub create_rubble: Cell<bool>,
    /// whether this block can be placed on edges of liquids.
    pub floating: Cell<bool>,
    pub size: Cell<i32>,
    /// multiblock offset
    pub offset: Cell<f32>,
    /// offset for iteration (internal use only)
    pub size_offset: Cell<i32>,
    /// Clipping size of this block. Should be as large as the block will draw.
    pub clip_size: Cell<f32>,
    /// Clipping size for lights only.
    pub light_clip_size: Cell<f32>,
    /// When placeRangeCheck is enabled, this is the range checked for enemy blocks.
    pub place_overlap_range: Cell<f32>,
    /// Multiplier of damage dealt to this block by tanks. Does not apply to crawlers.
    pub crush_damage_multiplier: Cell<f32>,
    /// If true, this block is instantly destroyed by tanks with crushFragile set to true.
    pub crush_fragile: Cell<bool>,
    /// Max of timers used.
    pub timers: Cell<i32>,
    /// If true, draw() will be called on the building.
    pub draw_dynamic: Cell<bool>,
    /// If enabled, drawCached() will be called on the building.
    pub draw_cached: Cell<bool>,
    /// Special flag; if false, floor will be drawn under this block even if it is cached.
    pub fills_tile: Cell<bool>,
    /// If true, this block can be covered by darkness / fog even if synthetic.
    pub force_dark: Cell<bool>,
    /// whether this block can be replaced in all cases
    pub always_replace: Cell<bool>,
    /// if false, this block can never be replaced.
    pub replaceable: Cell<bool>,
    /// Targeting priority of this block, as seen by enemies.
    pub priority: Cell<f32>,
    /// How much this block affects the unit cap by.
    /// The block flags must contain unitModifier in order for this to work.
    pub unit_cap_modifier: Cell<i32>,
    /// Whether the block can be tapped and selected to configure.
    pub configurable: Cell<bool>,
    /// If true, this block does not have pointConfig with a transform called on map resize.
    pub ignore_resize_config: Cell<bool>,
    /// If true, this building can be selected like a unit when commanding.
    pub commandable: Cell<bool>,
    /// If true, the building inventory can be shown with the config.
    pub allow_config_inventory: Cell<bool>,
    /// If true, the building inventory will be placed diagonally on the top right.
    pub diagonal_config_inventory: Cell<bool>,
    /// Defines how large selection menus, such as that of sorters, should be.
    pub selection_rows: Cell<i32>,
    /// Defines how large selection menus, such as that of sorters, should be.
    pub selection_columns: Cell<i32>,
    /// If true, this block can be configured by logic.
    pub logic_configurable: Cell<bool>,
    /// If true, configuration is delayed when playing the landing block buildup animation. This may be removed in the future!
    pub delay_landing_config: Cell<bool>,
    /// Whether this block consumes touchDown events when tapped.
    pub consumes_tap: Cell<bool>,
    /// Whether to draw the glow of the liquid for this block, if it has one.
    pub draw_liquid_light: Cell<bool>,
    /// Environmental flags that are *all* required for this block to function. 0 = any environment
    pub env_required: Cell<i32>,
    /// The environment flags that this block can function in. If the env matches any of these, it will be enabled.
    pub env_enabled: Cell<i32>,
    /// The environment flags that this block *cannot* function in. If the env matches any of these, it will be *disabled*.
    pub env_disabled: Cell<i32>,
    /// Whether to periodically sync this block across the network.
    pub sync: Cell<bool>,
    /// Whether this block uses conveyor-type placement mode.
    pub conveyor_placement: Cell<bool>,
    /// If false, diagonal placement (ctrl) for this block is not allowed.
    pub allow_diagonal: Cell<bool>,
    /// Whether to swap the diagonal placement modes.
    pub swap_diagonal_placement: Cell<bool>,
    /// Whether to allow rectangular placement, as opposed to a line.
    pub allow_rectangle_placement: Cell<bool>,
    /// Build queue priority in schematics.
    pub schematic_priority: Cell<i32>,
    /// The color of this block when displayed on the minimap or map preview.
    /// Do not set manually! This is overridden when loading for most blocks.
    pub map_color: Cell<Color>,
    /// Whether this block has a minimap color.
    pub has_color: Cell<bool>,
    /// Whether units target this block.
    pub targetable: Cell<bool>,
    /// If true, this block attacks and is considered a turret in the indexer. Building must implement Ranged.
    pub attacks: Cell<bool>,
    /// If true, this block is mending-related and can be suppressed with special units/missiles.
    pub suppressable: Cell<bool>,
    /// Whether the overdrive core has any effect on this block.
    pub can_overdrive: Cell<bool>,
    /// Outlined icon color.
    pub outline_color: Cell<Color>,
    /// Whether any icon region has an outline added.
    pub outline_icon: Cell<bool>,
    /// Outline icon radius.
    pub outline_radius: Cell<i32>,
    /// Which of the icon regions gets the outline added. Uses last icon if <= 0.
    pub outlined_icon: Cell<i32>,
    /// Whether this block has a shadow under it.
    pub has_shadow: Cell<bool>,
    /// If true, a custom shadow (name-shadow) is drawn under this block.
    pub custom_shadow: Cell<bool>,
    /// Should the sound made when this block is built change in pitch.
    pub place_pitch_change: Cell<bool>,
    /// Should the sound made when this block is deconstructed change in pitch.
    pub break_pitch_change: Cell<bool>,
    /// Volume of destruction sound.
    pub destroy_sound_volume: Cell<f32>,
    /// Range of destroy sound.
    pub destroy_pitch_min: Cell<f32>,
    /// Range of destroy sound.
    pub destroy_pitch_max: Cell<f32>,
    /// How reflective this block is.
    pub albedo: Cell<f32>,
    /// Environmental passive light color.
    pub light_color: Cell<Color>,
    /// If true, drawLight() will be called for this block.
    pub emit_light: Cell<bool>,
    /// If true, this block obstructs light emitted by other blocks.
    pub obstructs_light: Cell<bool>,
    /// Radius of the light emitted by this block.
    pub light_radius: Cell<f32>,
    /// How much fog this block uncovers, in tiles. Cannot be dynamic. <= 0 to disable.
    pub fog_radius: Cell<i32>,
    /// Idle sound base volume.
    pub ambient_sound_volume: Cell<f32>,
    /// Time to build this block in ticks. If this value is <0, it is calculated dynamically.
    pub build_time: Cell<f32>,
    /// Multiplier for speed of building this block.
    pub build_cost_multiplier: Cell<f32>,
    /// Build completion at which deconstruction finishes.
    pub deconstruct_threshold: Cell<f32>,
    /// If true, this block deconstructs immediately. Instant deconstruction implies no resource refund.
    pub instant_deconstruct: Cell<bool>,
    /// If true, this block constructs immediately. This implies no resource requirement, and ignores configs - do not use, this is for performance only!
    pub instant_build: Cell<bool>,
    /// If true, this block can be placed even in "dark" areas. Only used for editor static walls.
    pub ignore_build_darkness: Cell<bool>,
    /// Multiplier for cost of research in tech tree.
    pub research_cost_multiplier: Cell<f32>,
    /// If set, all blocks will be forced to be this team.
    pub force_team: Cell<Option<&'static Team>>,
    /// Whether this block has instant transfer.
    pub instant_transfer: Cell<bool>,
    /// Maximum number of instantTransfer consecutive blocks.
    pub max_consecutive: Cell<i32>,
    /// Whether you can rotate this block after it is placed.
    pub quick_rotate: Cell<bool>,
    /// If true, this derelict block can be repair by clicking it.
    pub allow_derelict_repair: Cell<bool>,
    /// Scroll position for certain blocks.
    pub select_scroll: Cell<f32>,
    pub has_consumers: Cell<bool>,
    /// Regions indexes from icons() that are rotated. If either of these is not -1, other regions won't be rotated in ConstructBlocks.
    pub region_rotated1: Cell<i32>,
    /// Regions indexes from icons() that are rotated. If either of these is not -1, other regions won't be rotated in ConstructBlocks.
    pub region_rotated2: Cell<i32>,
    pub region: RefCell<TextureRegion>,
    #[load("@-shadow")]
    pub custom_shadow_region: RefCell<TextureRegion>,
    #[load("@-team")]
    pub team_region: RefCell<TextureRegion>,
    /// Dump timer ID.
    pub timer_dump: Cell<i32>,
    /// How often to try dumping items in ticks, e.g. 5 = 12 times/sec
    pub dump_time: Cell<i32>,
    /// Last config value applied to this block.
    pub last_config: RefCell<Option<crate::io::type_io::JObj>>,
    /// The configuration handlers by class of the config value (`configurations`)
    pub configurations: RefCell<Vec<(ConfigKind, ConfigFn)>>,
    /// Extra attributes of this block (environment).
    pub attributes: RefCell<Attributes>,
    /// Layer of cached building draws.
    pub building_cache_layer: Cell<BuildingCacheLayer>,
    /// Main subclass. Non-anonymous. (the Java class, as its binary name)
    pub subclass: Cell<Option<&'static str>>,
    /// `buildType`: creates the building of this block.
    pub build_type: RefCell<Option<Prov<Rc<dyn Buildingc>>>>,
    /// `cacheLayer` (null when CacheLayer.init() has not run, as in Java)
    pub cache_layer: Cell<Option<&'static dyn crate::graphics::cache_layer::CacheLayerT>>,
    /// Special flags for the block group.
    pub group: Cell<BlockGroup>,
    /// List of block flags. Used for AI indexing.
    pub flags: RefCell<EnumSet<BlockFlag>>,
    /// Sound made when this block is configured.
    pub configure_sound: RefCell<Arc<Sound>>,
    /// Sound made when this block is built.
    pub place_sound: RefCell<Arc<Sound>>,
    /// Sound made when this block is deconstructed.
    pub break_sound: RefCell<Arc<Sound>>,
    /// Sounds made when this block is destroyed.
    pub destroy_sound: RefCell<Arc<Sound>>,
    /// Sound that this block makes while active. One sound loop. Do not overuse.
    pub ambient_sound: RefCell<Arc<Sound>>,
    /// Cost of constructing this block.
    pub requirements: RefCell<Vec<ItemStack>>,
    /// Category in place menu.
    pub category: Cell<Category>,
    /// Determines when this block is visible in the build menu.
    pub build_visibility: Cell<&'static BuildVisibility>,
    /// Effect for placing the block. Passes size as rotation.
    pub place_effect: Cell<&'static dyn EffectT>,
    /// Effect for breaking the block. Passes size as rotation.
    pub break_effect: Cell<&'static dyn EffectT>,
    /// Effect for destroying the block.
    pub destroy_effect: Cell<&'static dyn EffectT>,
    /// Multipliers for research cost of specific items.
    pub research_cost_multipliers: RefCell<ObjectFloatMap<&'static Item>>,
    /// Override for research cost. Uses multipliers above and building requirements if not set.
    pub research_cost: RefCell<Option<Vec<ItemStack>>>,
    /// Filters of the items/liquids consumed (indexed by id).
    pub item_filter: RefCell<Vec<bool>>,
    /// Array of consumers used by this block. Only populated after init().
    pub consumers: RefCell<Vec<&'static dyn ConsumeT>>,
    pub optional_consumers: RefCell<Vec<&'static dyn ConsumeT>>,
    pub non_optional_consumers: RefCell<Vec<&'static dyn ConsumeT>>,
    pub update_consumers: RefCell<Vec<&'static dyn ConsumeT>>,
    /// The single power consumer, if applicable.
    pub cons_power: Cell<Option<&'static dyn ConsumePowerT>>,
    /// `barMap`
    pub bar_map: RefCell<arc_core::struct_::ordered_map::OrderedMap<String, BarFunc>>,
    /// List for building up consumption before init().
    pub consume_builder: RefCell<Vec<&'static dyn ConsumeT>>,
    pub liquid_filter: RefCell<Vec<bool>>,
    /// Generated icons (`generatedIcons`).
    pub generated_icons: RefCell<Option<Vec<TextureRegion>>>,
    pub team_regions: RefCell<Vec<TextureRegion>>,
    pub variant_regions: RefCell<Vec<TextureRegion>>,
    pub variant_shadow_regions: RefCell<Vec<TextureRegion>>,
    /// The outer object.
    self_block: Cell<Option<&'static dyn BlockT>>,
}

impl std::ops::Deref for Block {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(Block, unlockable, Block::VT, unlockable);
crate::impl_block!(Block, Block::BVT);

fn effect(e: &'static crate::entities::effect_class::Effect) -> &'static dyn EffectT {
    e.this()
}

impl Block {
    /// `afterPatch()`
    fn after_patch_block(c: &dyn crate::ctype::content::ContentT) {
        (UnlockableContent::VT.after_patch)(c);
        let b = c.find_class::<Block>().expect("ClassCastException: not a Block");
        b.bar_map.borrow_mut().clear();
        b.set_bars();
        let size = b.size.get();
        b.offset.set(((size + 1) % 2) as f32 * Vars::tilesize as f32 / 2.0);
        b.size_offset.set(-((size - 1) / 2));

        *b.item_filter.borrow_mut() = vec![false; Vars::content().items().len()];
        *b.liquid_filter.borrow_mut() = vec![false; Vars::content().liquids().len()];

        let builder = b.consume_builder.borrow().clone();
        for consume in builder {
            consume.apply(b.this());
        }
    }

    pub const VT: ContentVt = ContentVt {
        after_patch: Self::after_patch_block,
        class_name: "mindustry.world.Block",
        get_content_type: |_| ContentType::block,
        init: Self::init_block,
        is_hidden: Self::is_hidden_block,
        logic_visible: |this| !std::ptr::eq(Block::of(this).build_visibility.get(), BuildVisibility::hidden()),
        is_banned: Self::is_banned_block,
        research_requirements: Self::research_requirements_block,
        get_dependencies: Self::get_dependencies_block,
        post_init: Self::post_init_block,
        load: Self::load_block,
        create_icons: Self::create_icons_block,
        set_stats: Self::set_stats_block,
        ..UnlockableContent::VT
    };

    pub const BVT: BlockVt = BlockVt {
        outputs_items: |this| this.has_items.get(),
        get_display_icon: |this, tile| match tile.build() {
            None => this.ui_icon.borrow().clone(),
            Some(b) => b.get_display_icon(),
        },
        get_display_name: |this, tile| match tile.build() {
            None => this.localized_name.borrow().clone(),
            Some(b) => b.get_display_name(),
        },
        minimap_color: |_, _| 0,
        rotated_output: |this, _x, _y| this.rotate.get(),
        is_accessible: |this| this.has_items.get() && this.item_capacity.get() > 0,
        can_place_on: |_, _, _, _| true,
        can_break: |_, _| true,
        place_began: |_, _, _, _| {},
        editor_picked: |_, _| {},
        remove_self: None,
        reinitialize_consumers: |this| this.block().reinitialize_consumers_base(),
        check_content_array_capacity: |this, items, liquids| this.block().check_content_array_capacity_base(items, liquids),
        get_plan_configs: |this, options| {
            use crate::ctype::content_type::ContentType;
            let b = this.block();
            if b.configurations.borrow().iter().any(|(k, _)| matches!(k, ConfigKind::Item)) {
                options.extend(Vars::content().get_by(ContentType::item).iter().filter_map(|c| c.as_unlockable()));
            }
            if b.configurations.borrow().iter().any(|(k, _)| matches!(k, ConfigKind::Liquid)) {
                options.extend(Vars::content().get_by(ContentType::liquid).iter().filter_map(|c| c.as_unlockable()));
            }
        },
        build_editor_config: |_, _| {},
        on_picked: |_, _| {},
        get_config: |_, _| None,
        place_ended: |_, _, _, _, _| {},
        before_place_began: |_, _, _| {},
        blends: |_, _, _, _, _, _, _| false,
        rotated_output_dest: |this, x, y, _dest| this.rotated_output(x, y),
        synthetic: |this| this.update.get() || this.destructible.get(),
        can_replace: Self::can_replace_base,
        has_building: |this| this.destructible.get() || this.update.get(),
        is_floor: |_| false,
        check_force_dark: |this, _tile| this.force_dark.get(),
        is_darkened: |this, tile| {
            this.solid.get()
                && ((!this.synthetic() && this.fills_tile.get()) || this.check_force_dark(tile))
        },
        block_changed: |_, _| {},
        floor_changed: |_, _| {},
        draw_base: Self::draw_base_block,
        draw_base_cached: Self::draw_base_cached_block,
        icons: Self::icons_base,
        get_regions_to_outline: |_, _| {},
        draw_shadow: Self::draw_shadow_block,
        draw_environment_light: |this, tile| {
            let b = this.block();
            crate::graphics::drawf::Drawf::light(
                tile.worldx(),
                tile.worldy(),
                b.light_radius.get(),
                &b.light_color.get(),
                b.light_color.get().a,
            );
        },
        draw_overlay: |_, _, _, _| {},
        set_bars: Self::set_bars_base,
        draw_place: Self::draw_place_base,
        draw_plan: Self::draw_plan_base,
        draw_plan_region: |this, plan, list| this.block().draw_default_plan_region(plan, list),
        draw_default_plan_region: Self::draw_default_plan_region_base,
        get_plan_region: |this, _, _| this.full_icon.borrow().clone().unwrap_or_default(),
        draw_plan_config: |_, _, _| {},
        draw_plan_config_top: |_, _, _| {},
        plan_config_clip_size: |this| this.clip_size.get(),
        get_replacement: |this, _, _| this.this(),
        handle_placement_line: |_, _| {},
        change_placement_path: |_, _, _| {},
        change_placement_path_diagonal: |this, points, rotation, _| this.block().change_placement_path(points, rotation),
        display_shadow: |this, _| this.has_shadow.get(),
        draw_non_layer: |_, _, _| {},
        is_overlay: |_| false,
        should_index: |_, _| true,
        point_config: |_, config, _| config,
        build_type: None,
    };

    pub fn new_part(name: &str) -> Block {
        let unlockable = UnlockableContent::new_part(name);
        unlockable.selection_size.set(28.0);
        Block {
            unlockable,
            has_items: Cell::new(false),
            has_liquids: Cell::new(false),
            has_power: Cell::new(false),
            outputs_liquid: Cell::new(false),
            consumes_power: Cell::new(true),
            outputs_power: Cell::new(false),
            connected_power: Cell::new(true),
            conductive_power: Cell::new(false),
            outputs_payload: Cell::new(false),
            accepts_unit_payloads: Cell::new(false),
            accepts_payload: Cell::new(false),
            accepts_items: Cell::new(false),
            always_allow_deposit: Cell::new(false),
            allowed_in_payloads: Cell::new(true),
            deposit_cooldown: Cell::new(-1.0),
            separate_item_capacity: Cell::new(false),
            item_capacity: Cell::new(10),
            liquid_capacity: Cell::new(-1.0),
            liquid_pressure: Cell::new(1.0),
            output_facing: Cell::new(true),
            no_side_blend: Cell::new(false),
            display_flow: Cell::new(true),
            in_editor: Cell::new(true),
            editor_configurable: Cell::new(false),
            save_config: Cell::new(false),
            copy_config: Cell::new(true),
            clear_on_double_tap: Cell::new(false),
            update: Cell::new(false),
            destructible: Cell::new(false),
            unloadable: Cell::new(true),
            is_duct: Cell::new(false),
            allow_resupply: Cell::new(false),
            solid: Cell::new(false),
            solidifes: Cell::new(false),
            team_passable: Cell::new(false),
            under_bullets: Cell::new(false),
            rotate: Cell::new(false),
            rotate_draw: Cell::new(true),
            rotate_draw_editor: Cell::new(true),
            visual_rotation_offset: Cell::new(0.0),
            lock_rotation: Cell::new(true),
            ignore_line_rotation: Cell::new(false),
            invert_flip: Cell::new(false),
            variants: Cell::new(0),
            draw_arrow: Cell::new(true),
            draw_team_overlay: Cell::new(true),
            save_data: Cell::new(false),
            breakable: Cell::new(false),
            unit_move_breakable: Cell::new(false),
            rebuildable: Cell::new(true),
            privileged: Cell::new(false),
            requires_water: Cell::new(false),
            placeable_liquid: Cell::new(false),
            placeable_player: Cell::new(true),
            placeable_on: Cell::new(true),
            insulated: Cell::new(false),
            square_sprite: Cell::new(true),
            absorb_lasers: Cell::new(false),
            enable_draw_status: Cell::new(true),
            draw_disabled: Cell::new(true),
            auto_reset_enabled: Cell::new(true),
            no_update_disabled: Cell::new(false),
            update_in_units: Cell::new(true),
            always_update_in_units: Cell::new(false),
            can_pickup: Cell::new(true),
            deconstruct_drop_all_liquid: Cell::new(false),
            use_color: Cell::new(true),
            item_drop: Cell::new(None),
            player_unmineable: Cell::new(false),
            scaled_health: Cell::new(-1.0),
            health: Cell::new(-1),
            armor: Cell::new(0.0),
            base_explosiveness: Cell::new(0.0),
            explosiveness_scale: Cell::new(1.0),
            flammability_scale: Cell::new(1.0),
            base_shake: Cell::new(3.0),
            destroy_bullet: Cell::new(None),
            destroy_bullet_same_team: Cell::new(false),
            light_liquid: Cell::new(None),
            draw_cracks: Cell::new(true),
            create_rubble: Cell::new(true),
            floating: Cell::new(false),
            size: Cell::new(1),
            offset: Cell::new(0.0),
            size_offset: Cell::new(0),
            clip_size: Cell::new(-1.0),
            light_clip_size: Cell::new(0.0),
            place_overlap_range: Cell::new(50.0),
            crush_damage_multiplier: Cell::new(1.0),
            crush_fragile: Cell::new(false),
            timers: Cell::new(1),
            draw_dynamic: Cell::new(true),
            draw_cached: Cell::new(false),
            fills_tile: Cell::new(true),
            force_dark: Cell::new(false),
            always_replace: Cell::new(false),
            replaceable: Cell::new(true),
            priority: Cell::new(TargetPriority::base),
            unit_cap_modifier: Cell::new(0),
            configurable: Cell::new(false),
            ignore_resize_config: Cell::new(false),
            commandable: Cell::new(false),
            allow_config_inventory: Cell::new(true),
            diagonal_config_inventory: Cell::new(false),
            selection_rows: Cell::new(5),
            selection_columns: Cell::new(4),
            logic_configurable: Cell::new(false),
            delay_landing_config: Cell::new(false),
            consumes_tap: Cell::new(false),
            draw_liquid_light: Cell::new(true),
            env_required: Cell::new(0),
            env_enabled: Cell::new(Env::terrestrial),
            env_disabled: Cell::new(0),
            sync: Cell::new(false),
            conveyor_placement: Cell::new(false),
            allow_diagonal: Cell::new(true),
            swap_diagonal_placement: Cell::new(false),
            allow_rectangle_placement: Cell::new(false),
            schematic_priority: Cell::new(0),
            map_color: Cell::new(Color::rgbaf(0.0, 0.0, 0.0, 1.0)),
            has_color: Cell::new(false),
            targetable: Cell::new(true),
            attacks: Cell::new(false),
            suppressable: Cell::new(false),
            can_overdrive: Cell::new(true),
            outline_color: Cell::new(Color::value_of("404049")),
            outline_icon: Cell::new(false),
            outline_radius: Cell::new(4),
            outlined_icon: Cell::new(-1),
            has_shadow: Cell::new(true),
            custom_shadow: Cell::new(false),
            place_pitch_change: Cell::new(true),
            break_pitch_change: Cell::new(true),
            destroy_sound_volume: Cell::new(1.0),
            destroy_pitch_min: Cell::new(1.0),
            destroy_pitch_max: Cell::new(1.0),
            albedo: Cell::new(0.0),
            light_color: Cell::new(Color::white),
            emit_light: Cell::new(false),
            obstructs_light: Cell::new(true),
            light_radius: Cell::new(60.0),
            fog_radius: Cell::new(-1),
            ambient_sound_volume: Cell::new(0.05),
            build_time: Cell::new(-1.0),
            build_cost_multiplier: Cell::new(1.0),
            deconstruct_threshold: Cell::new(0.0),
            instant_deconstruct: Cell::new(false),
            instant_build: Cell::new(false),
            ignore_build_darkness: Cell::new(false),
            research_cost_multiplier: Cell::new(1.0),
            force_team: Cell::new(None),
            instant_transfer: Cell::new(false),
            max_consecutive: Cell::new(2),
            quick_rotate: Cell::new(true),
            allow_derelict_repair: Cell::new(true),
            select_scroll: Cell::new(0.0),
            has_consumers: Cell::new(false),
            region_rotated1: Cell::new(-1),
            region_rotated2: Cell::new(-1),
            region: RefCell::new(Default::default()),
            custom_shadow_region: RefCell::new(Default::default()),
            team_region: RefCell::new(Default::default()),
            timer_dump: Cell::new(0),
            dump_time: Cell::new(5),
            // ---- manual
            last_config: RefCell::new(None),
            configurations: RefCell::new(Vec::new()),
            attributes: RefCell::new(Attributes::new()),
            building_cache_layer: Cell::new(BuildingCacheLayer::normal),
            subclass: Cell::new(None),
            build_type: RefCell::new(None),
            cache_layer: Cell::new(crate::graphics::cache_layer::CacheLayer::normal_opt()),
            group: Cell::new(BlockGroup::none),
            flags: RefCell::new(EnumSet::of(&[])),
            configure_sound: RefCell::new(Sounds::click()),
            place_sound: RefCell::new(Sounds::unset()),
            break_sound: RefCell::new(Sounds::unset()),
            destroy_sound: RefCell::new(Sounds::unset()),
            ambient_sound: RefCell::new(Sounds::none()),
            requirements: RefCell::new(Vec::new()),
            category: Cell::new(Category::distribution),
            build_visibility: Cell::new(BuildVisibility::hidden()),
            place_effect: Cell::new(effect(Fx::place_block())),
            break_effect: Cell::new(effect(Fx::break_block())),
            destroy_effect: Cell::new(effect(Fx::dynamic_explosion())),
            research_cost_multipliers: RefCell::new(ObjectFloatMap::new()),
            research_cost: RefCell::new(None),
            item_filter: RefCell::new(Vec::new()),
            consumers: RefCell::new(Vec::new()),
            optional_consumers: RefCell::new(Vec::new()),
            non_optional_consumers: RefCell::new(Vec::new()),
            update_consumers: RefCell::new(Vec::new()),
            cons_power: Cell::new(None),
            bar_map: RefCell::new(arc_core::struct_::ordered_map::OrderedMap::new()),
            consume_builder: RefCell::new(Vec::new()),
            liquid_filter: RefCell::new(Vec::new()),
            generated_icons: RefCell::new(None),
            team_regions: RefCell::new(Vec::new()),
            variant_regions: RefCell::new(Vec::new()),
            variant_shadow_regions: RefCell::new(Vec::new()),
            self_block: Cell::new(None),
        }
    }

    /// The constructor body, for this class and its subclasses.
    pub fn init(this: &'static dyn BlockT) {
        UnlockableContent::init(this);
        this.block().self_block.set(Some(this));
        Self::init_building(this);
    }

    /// `initBuilding()`: the building class is the one declared by the block's class table (`BlockVt.build_type`,
    /// inherited by the subclasses that do not declare one), like the Java scan of the declared classes.
    pub fn init_building(this: &'static dyn BlockT) {
        // a Rust class is never anonymous: its own class is the main subclass
        this.subclass.set(Some(this.vt().class_name));
        if this.build_type.borrow().is_none() {
            let prov: Prov<Rc<dyn Buildingc>> = match this.block_vt().build_type {
                Some(f) => Rc::new(move || f(this)),
                // assign default value
                None => Rc::new(|| Building::create_new() as Rc<dyn Buildingc>),
            };
            *this.build_type.borrow_mut() = Some(prov);
        }
    }

    /// `newBuilding()`
    pub fn new_building(&self) -> Rc<dyn Buildingc> {
        let prov = self
            .build_type
            .borrow()
            .clone()
            .expect("NullPointerException: buildType");
        prov()
    }

    /// `checkForceDark(Tile tile)`
    pub fn check_force_dark(&self, tile: &Rc<Tile>) -> bool {
        (self.this().block_vt().check_force_dark)(self.this(), tile)
    }

    /// `isDarkened(Tile tile)`
    pub fn is_darkened(&self, tile: &Rc<Tile>) -> bool {
        (self.this().block_vt().is_darkened)(self.this(), tile)
    }

    /// `blockChanged(Tile tile)`
    pub fn block_changed(&self, tile: &Rc<Tile>) {
        (self.this().block_vt().block_changed)(self.this(), tile)
    }

    /// `drawBase(Tile tile)`
    pub fn draw_base(&self, tile: &Rc<Tile>) {
        (self.this().block_vt().draw_base)(self.this(), tile)
    }

    /// `icons()`
    pub fn icons(&self) -> Vec<TextureRegion> {
        (self.this().block_vt().icons)(self.this())
    }

    /// `getRegionsToOutline(Seq<TextureRegion> out)`
    pub fn get_regions_to_outline(&self, out: &mut Vec<TextureRegion>) {
        (self.this().block_vt().get_regions_to_outline)(self.this(), out)
    }

    /// `makeIconRegions()`: special icons to outline and save with an -outline variant (vanilla only; nothing overrides it).
    pub fn make_icon_regions(&self) -> Vec<TextureRegion> {
        Vec::new()
    }

    /// `getGeneratedIcons()`
    pub fn get_generated_icons(&self) -> Vec<TextureRegion> {
        if self.generated_icons.borrow().is_none() {
            let icons = self.icons();
            *self.generated_icons.borrow_mut() = Some(icons);
        }
        self.generated_icons.borrow().clone().unwrap()
    }

    /// `variantRegions()`
    pub fn get_variant_regions(&self) -> Vec<TextureRegion> {
        if self.variant_regions.borrow().is_empty() {
            // (`AirBlock.variantRegions()`)
            let region = if (self.this() as &dyn ContentT).find_class::<crate::world::blocks::environment::air_block::AirBlock>().is_some() {
                arc_core::core::Core::atlas().find("clear")
            } else {
                self.full_icon.borrow().clone().expect("NullPointerException: fullIcon")
            };
            *self.variant_regions.borrow_mut() = vec![region];
        }
        self.variant_regions.borrow().clone()
    }

    /// `resetGeneratedIcons()`
    pub fn reset_generated_icons(&self) {
        *self.generated_icons.borrow_mut() = None;
    }

    /// `icons()` of `Block`
    pub fn icons_base(this: &dyn BlockT) -> Vec<TextureRegion> {
        use arc_core::core::Core;
        let b = this.block();
        // use team region in vanilla team blocks
        let r = if b.variants.get() > 0 { Core::atlas().find(&format!("{}1", b.name)) } else { b.region.borrow().clone() };
        let team_region = b.team_region.borrow();
        if team_region.found() && b.minfo.borrow().mod_.is_none() {
            vec![r, b.team_regions.borrow()[Team::sharded().id as usize].clone()]
        } else {
            vec![r]
        }
    }

    /// `drawShadow(Tile tile)`
    pub fn draw_shadow(&self, tile: &Rc<Tile>) {
        (self.this().block_vt().draw_shadow)(self.this(), tile)
    }

    /// `drawEnvironmentLight(Tile tile)`
    pub fn draw_environment_light(&self, tile: &Rc<Tile>) {
        (self.this().block_vt().draw_environment_light)(self.this(), tile)
    }

    /// `drawOverlay(float x, float y, int rotation)`
    pub fn draw_overlay(&self, x: f32, y: f32, rotation: i32) {
        (self.this().block_vt().draw_overlay)(self.this(), x, y, rotation)
    }

    /// `drawPlace(int x, int y, int rotation, boolean valid)`: drawn when you are placing a block.
    pub fn draw_place(&self, x: i32, y: i32, rotation: i32, valid: bool) {
        (self.this().block_vt().draw_place)(self.this(), x, y, rotation, valid)
    }

    /// `drawPlace` of `Block`
    pub fn draw_place_base(this: &dyn BlockT, x: i32, y: i32, rotation: i32, _valid: bool) {
        let b = this.block();
        b.draw_potential_links(x, y);
        let ts = Vars::tilesize as f32;
        let offset = b.offset.get();
        b.draw_overlay(x as f32 * ts + offset, y as f32 * ts + offset, rotation);
    }

    /// Draws a region to overlay a specific side of this block. This method makes sure it is placed at the edge of the side.
    /// `drawSideRegion(TextureRegion region, float x, float y, int rotation)`
    pub fn draw_side_region(&self, region: &TextureRegion, x: f32, y: f32, rotation: i32) {
        use arc_core::graphics::g2d::draw::Draw;
        let p = arc_core::math::geom::geometry::d4[arc_core::math::mathf::Mathf::mod_int(rotation, 4) as usize];
        let ts = Vars::tilesize as f32;
        let s = self.size.get() as f32 * ts / 2.0;

        Draw::rect_rot(
            region,
            x + p.x as f32 * (s - region.width as f32 / 2.0 * region.scl()),
            y + p.y as f32 * (s - region.width as f32 / 2.0 * region.scl()),
            rotation as f32 * 90.0,
        );
    }

    /// `drawPotentialLinks(int x, int y)`
    pub fn draw_potential_links(&self, x: i32, y: i32) {
        use crate::graphics::pal::Pal;
        use arc_core::graphics::g2d::draw::Draw;
        if (self.consumes_power.get() || self.outputs_power.get()) && self.has_power.get() && self.connected_power.get() {
            let Some(tile) = Vars::world().tile(x, y) else { return };
            let ts = Vars::tilesize as f32;
            let offset = self.offset.get();
            let size = self.size.get();
            let team = Vars::player().team();
            let this = self.this();
            crate::world::blocks::power::power_node::PowerNode::get_node_links(&tile, this, team, |other| {
                let ob = other.block();
                let node = (ob as &dyn ContentT).find_class::<crate::world::blocks::power::power_node::PowerNode>().expect("PowerNode");
                Draw::color_ca(&node.laser_color1.get(), crate::core::renderer::Renderer::laser_opacity() * 0.5);
                node.draw_laser(x as f32 * ts + offset, y as f32 * ts + offset, other.x(), other.y(), size, ob.block().size.get());

                crate::graphics::drawf::Drawf::square_color(other.x(), other.y(), ob.block().size.get() as f32 * ts / 2.0 + 2.0, Pal::place);
            });

            crate::world::blocks::power::beam_node::BeamNode::get_node_links(&tile, this, team, |other| {
                let ob = other.block();
                let node = (ob as &dyn ContentT).find_class::<crate::world::blocks::power::beam_node::BeamNode>().expect("BeamNode");
                Draw::color_ca(&node.laser_color1.get(), crate::core::renderer::Renderer::laser_opacity() * 0.5);
                node.draw_laser(other.x(), other.y(), x as f32 * ts + offset, y as f32 * ts + offset, size, ob.block().size.get());

                crate::graphics::drawf::Drawf::square_color(other.x(), other.y(), ob.block().size.get() as f32 * ts / 2.0 + 2.0, Pal::place);
            });
        }
    }

    /// `drawPlaceText(String text, int x, int y, boolean valid)`
    pub fn draw_place_text(&self, text: &str, x: i32, y: i32, valid: bool) -> f32 {
        use crate::graphics::pal::Pal;
        self.draw_place_text_color(text, x, y, if valid { &Pal::accent } else { &Pal::remove }, true)
    }

    /// `drawPlaceText(String text, int x, int y, Color color, boolean drawLine)`
    pub fn draw_place_text_color(&self, text: &str, x: i32, y: i32, color: &Color, draw_line: bool) -> f32 {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::scene::ui::layout::scl::Scl;
        use arc_core::util::align::Align;
        if Vars::renderer().pixelate.get() {
            return 0.0;
        }

        let font = crate::ui::fonts::Fonts::outline();
        let mut layout = GlyphLayout::new();
        let ints = font.uses_integer_positions();
        font.set_use_integer_positions(false);
        font.get_data().set_scale(1.0 / 4.0 / Scl::scl1());
        layout.set_text(&font, text);

        let width = layout.width;

        font.set_color(color);
        let ts = Vars::tilesize as f32;
        let dx = x as f32 * ts + self.offset.get();
        let mut dy = y as f32 * ts + self.offset.get() + self.size.get() as f32 * ts / 2.0 + 3.0;
        font.draw_align(text, dx, dy + layout.height + 1.0, Align::center);
        dy -= 1.0;
        if draw_line {
            Lines::stroke_color(2.0, &Color::darkGray);
            Lines::line(dx - layout.width / 2.0 - 2.0, dy, dx + layout.width / 2.0 + 1.5, dy);
            Lines::stroke_color(1.0, color);
            Lines::line(dx - layout.width / 2.0 - 2.0, dy, dx + layout.width / 2.0 + 1.5, dy);
        }

        font.set_use_integer_positions(ints);
        font.set_color(&Color::white);
        font.get_data().set_scale(1.0);
        Draw::reset();

        width
    }

    /// `drawPlan(BuildPlan plan, Eachable<BuildPlan> list, boolean valid)`
    pub fn draw_plan(&self, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>, valid: bool) {
        self.draw_plan_alpha(plan, list, valid, 1.0);
    }

    /// `drawPlan(BuildPlan plan, Eachable<BuildPlan> list, boolean valid, float alpha)`
    pub fn draw_plan_alpha(&self, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>, valid: bool, alpha: f32) {
        (self.this().block_vt().draw_plan)(self.this(), plan, list, valid, alpha)
    }

    /// `drawPlan(BuildPlan plan, Eachable<BuildPlan> list, boolean valid, float alpha)` of `Block`
    pub fn draw_plan_base(this: &dyn BlockT, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>, valid: bool, alpha: f32) {
        use crate::graphics::pal::Pal;
        use arc_core::graphics::g2d::draw::Draw;
        Draw::reset();
        Draw::mixcol_a(
            if !valid { &Pal::breakInvalid } else { &Color::white },
            (if !valid { 0.4 } else { 0.24 }) + arc_core::math::mathf::Mathf::absin(arc_core::util::time::Time::get().global_time, 6.0, 0.28),
        );
        Draw::alpha(alpha);
        let prev_scale = Draw::scl();
        Draw::set_scl(Draw::scl() * plan.anim_scale.get());
        this.block().draw_plan_region(plan, list);
        Draw::set_scl(prev_scale);
        Draw::reset();
    }

    /// `drawOtherPlayerPlan(BuildPlan plan, Eachable<BuildPlan> list, float alpha)`
    pub fn draw_other_player_plan(&self, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>, alpha: f32) {
        use arc_core::graphics::g2d::draw::Draw;
        Draw::mixcol_a(&Color::white, arc_core::math::mathf::Mathf::absin(arc_core::util::time::Time::get().global_time, 6.0, 0.15));
        Draw::alpha(alpha);
        let prev_scale = Draw::scl();
        Draw::set_scl(Draw::scl() * plan.anim_scale.get());
        self.draw_plan_region(plan, list);
        Draw::set_scl(prev_scale);
        Draw::reset();
    }

    /// `drawPlanRegion(BuildPlan plan, Eachable<BuildPlan> list)`
    pub fn draw_plan_region(&self, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>) {
        (self.this().block_vt().draw_plan_region)(self.this(), plan, list)
    }

    /// this is a different method so subclasses can call it even after overriding the base
    /// `drawDefaultPlanRegion(BuildPlan plan, Eachable<BuildPlan> list)`
    pub fn draw_default_plan_region(&self, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>) {
        (self.this().block_vt().draw_default_plan_region)(self.this(), plan, list)
    }

    /// `drawDefaultPlanRegion` of `Block`
    pub fn draw_default_plan_region_base(this: &dyn BlockT, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>) {
        use arc_core::graphics::g2d::draw::Draw;
        let b = this.block();
        let reg = b.get_plan_region(plan, list);
        let a = Draw::get_color_alpha();
        Draw::rect_rot(
            &reg,
            plan.drawx(),
            plan.drawy(),
            if !b.rotate.get() || !b.rotate_draw.get() { 0.0 } else { plan.rotation.get() as f32 * 90.0 },
        );

        let team_region = b.team_region.borrow().clone();
        if let Some(player) = Vars::player_opt() {
            if plan.world_context.get() && team_region.found() {
                let team = player.team();
                let team_regions = b.team_regions.borrow();
                let tr = &team_regions[team.id as usize];
                if same_region(tr, &team_region) {
                    Draw::color_ca(&team.color.get(), a);
                }
                Draw::rect_region(tr, plan.drawx(), plan.drawy());
                Draw::color_rgba(1.0, 1.0, 1.0, a);
            }
        }

        b.draw_plan_config(plan, list);
    }

    /// `findPlan(Eachable<BuildPlan> list, int x, int y, Boolf<BuildPlan> predicate)`
    pub fn find_plan(list: &dyn Eachable<Rc<BuildPlan>>, x: i32, y: i32, predicate: &mut dyn FnMut(&Rc<BuildPlan>) -> bool) -> Option<Rc<BuildPlan>> {
        Self::find_plan_size(list, x, y, 1, predicate)
    }

    /// `findPlan(Eachable<BuildPlan> list, int x, int y, int size, Boolf<BuildPlan> predicate)`
    pub fn find_plan_size(list: &dyn Eachable<Rc<BuildPlan>>, x: i32, y: i32, size: i32, predicate: &mut dyn FnMut(&Rc<BuildPlan>) -> bool) -> Option<Rc<BuildPlan>> {
        if let Some(q) = list.as_any().and_then(|a| a.downcast_ref::<crate::input::input_handler::QueryEachable>()) {
            return q.find_size(x, y, size, predicate);
        }
        None
    }

    /// `getPlanRegion(BuildPlan plan, Eachable<BuildPlan> list)`
    pub fn get_plan_region(&self, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>) -> TextureRegion {
        (self.this().block_vt().get_plan_region)(self.this(), plan, list)
    }

    /// `drawPlanConfig(BuildPlan plan, Eachable<BuildPlan> list)`
    pub fn draw_plan_config(&self, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>) {
        (self.this().block_vt().draw_plan_config)(self.this(), plan, list)
    }

    /// `drawPlanConfigCenter(BuildPlan plan, Object content, String region, boolean cross)`
    pub fn draw_plan_config_center_cross(&self, plan: &Rc<BuildPlan>, content: Option<&crate::io::type_io::JObj>, region: &str, cross: bool) {
        use arc_core::graphics::g2d::draw::Draw;
        let Some(content) = content else {
            if cross {
                Draw::rect_name("cross", plan.drawx(), plan.drawy());
            }
            return;
        };
        let color = match content {
            crate::io::type_io::JObj::Content(c) => {
                if let Some(i) = c.find_class::<Item>() {
                    Some(i.color.get())
                } else {
                    c.find_class::<crate::type_::liquid::Liquid>().map(|l| l.color.get())
                }
            }
            _ => None,
        };
        let Some(color) = color else { return };

        Draw::color_ca(&color, Draw::get_color_alpha());
        Draw::rect_name(region, plan.drawx(), plan.drawy());
        Draw::color();
    }

    /// `drawPlanConfigCenter(BuildPlan plan, Object content, String region)`
    pub fn draw_plan_config_center(&self, plan: &Rc<BuildPlan>, content: Option<&crate::io::type_io::JObj>, region: &str) {
        self.draw_plan_config_center_cross(plan, content, region, false);
    }

    /// `drawPlanConfigTop(BuildPlan plan, Eachable<BuildPlan> list)`
    pub fn draw_plan_config_top(&self, plan: &Rc<BuildPlan>, list: &dyn Eachable<Rc<BuildPlan>>) {
        (self.this().block_vt().draw_plan_config_top)(self.this(), plan, list)
    }

    /// `getReplacement(BuildPlan req, Seq<BuildPlan> plans)`
    pub fn get_replacement(&self, req: &Rc<BuildPlan>, plans: &Seq<Rc<BuildPlan>>) -> &'static dyn BlockT {
        (self.this().block_vt().get_replacement)(self.this(), req, plans)
    }

    /// `handlePlacementLine(Seq<BuildPlan> plans)`
    pub fn handle_placement_line(&self, plans: &mut Seq<Rc<BuildPlan>>) {
        (self.this().block_vt().handle_placement_line)(self.this(), plans)
    }

    /// `changePlacementPath(Seq<Point2> points, int rotation)`: lets a block change the path of a dragged line of placements.
    pub fn change_placement_path(&self, points: &mut Seq<Point2>, rotation: i32) {
        (self.this().block_vt().change_placement_path)(self.this(), points, rotation)
    }

    /// `changePlacementPath(Seq<Point2> points, int rotation, boolean diagonalOn)`
    pub fn change_placement_path_diagonal(&self, points: &mut Seq<Point2>, rotation: i32, diagonal_on: bool) {
        (self.this().block_vt().change_placement_path_diagonal)(self.this(), points, rotation, diagonal_on)
    }

    /// `planConfigClipSize()`
    pub fn plan_config_clip_size(&self) -> f32 {
        (self.this().block_vt().plan_config_clip_size)(self.this())
    }


    /// `addBar(String name, Func<T, Bar> sup)`
    pub fn add_bar(&self, name: &str, sup: BarFunc) {
        self.bar_map.borrow_mut().put(name.to_string(), sup);
    }

    /// `removeBar(String name)`
    pub fn remove_bar(&self, name: &str) {
        self.bar_map.borrow_mut().remove(&name.to_string());
    }

    /// `listBars()`
    pub fn list_bars(&self) -> Vec<BarFunc> {
        self.bar_map.borrow().values().cloned().collect()
    }

    /// `addLiquidBar(Liquid liq)`
    pub fn add_liquid_bar(&self, liq: &'static dyn LiquidT) {
        let this = self.this();
        self.add_bar(
            &format!("liquid-{}", crate::ctype::unlockable_content::UnlockableExt::unlockable_part(liq).name),
            Rc::new(move |entity| {
                if !crate::ctype::unlockable_content::UnlockableExt::unlocked_now(liq) {
                    return None;
                }
                let e = entity.clone();
                let cap = this.block().liquid_capacity.get();
                Some(Bar::new_prov(
                    Rc::new(move || crate::ctype::unlockable_content::UnlockableExt::unlockable_part(liq).localized_name.borrow().clone()),
                    Rc::new(move || liq.liquid().bar_color()),
                    Rc::new(move || e.liquids().as_ref().map_or(0.0, |l| l.get(liq)) / cap),
                ))
            }),
        );
    }

    /// Adds a liquid bar that dynamically displays a liquid type.
    /// `addLiquidBar(Func<T, Liquid> current)`
    pub fn add_liquid_bar_dynamic(&self, current: Rc<dyn Fn(&Rc<dyn Buildingc>) -> Option<&'static dyn LiquidT>>) {
        let this = self.this();
        self.add_bar(
            "liquid",
            Rc::new(move |entity| {
                let (e1, e2, e3) = (entity.clone(), entity.clone(), entity.clone());
                let (c1, c2, c3) = (current.clone(), current.clone(), current.clone());
                let cap = this.block().liquid_capacity.get();
                Some(Bar::new_prov(
                    Rc::new(move || match c1(&e1) {
                        Some(l) if e1.liquids().as_ref().map_or(0.0, |m| m.get(l)) > 0.001 => crate::ctype::unlockable_content::UnlockableExt::unlockable_part(l).localized_name.borrow().clone(),
                        _ => arc_core::core::Core::bundle().get("bar.liquid"),
                    }),
                    Rc::new(move || c2(&e2).map_or(Color::clear, |l| l.liquid().bar_color())),
                    Rc::new(move || c3(&e3).map_or(0.0, |l| e3.liquids().as_ref().map_or(0.0, |m| m.get(l)) / cap)),
                ))
            }),
        );
    }

    /// `setStats()` of `Block`
    pub fn set_stats_block(this: &dyn ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        UnlockableContent::set_stats(this);
        let b = this.find_class::<Block>().expect("ClassCastException: not a Block");
        let mut stats = b.stats.borrow_mut();

        stats.use_categories = true;

        stats.add_string(Stat::size(), "@x@", &[&b.size.get(), &b.size.get()]);

        if b.synthetic() {
            stats.add_float_unit(Stat::health(), b.health.get() as f32, StatUnit::none());
            if b.armor.get() > 0.0 {
                stats.add_float_unit(Stat::armor(), b.armor.get(), StatUnit::none());
            }
        }

        if b.can_be_built() && !b.requirements.borrow().is_empty() {
            stats.add_float_unit(Stat::buildTime(), b.build_time.get() / 60.0, StatUnit::seconds());
            stats.add(Stat::buildCost(), StatValues::items(false, b.requirements.borrow().clone()));
        }

        if b.instant_transfer.get() {
            stats.add_string(Stat::itemsMoved(), &StatUnit::instant().localized(), &[]);
            stats.add_float_unit(Stat::maxConsecutive(), b.max_consecutive.get() as f32, StatUnit::none());
        }

        for c in b.consumers.borrow().iter() {
            c.display(&mut stats);
        }

        // Note: Power stats are added by the consumers.
        if b.has_liquids.get() {
            stats.add_float_unit(Stat::liquidCapacity(), b.liquid_capacity.get(), StatUnit::liquidUnits());
        }
        if b.has_items.get() {
            if b.item_capacity.get() > 0 {
                stats.add_float_unit(Stat::itemCapacity(), b.item_capacity.get() as f32, StatUnit::items());
            } else if b.instant_transfer.get() || b.item_capacity.get() == 0 {
                let bundle = arc_core::core::Core::bundle();
                stats.add_string(Stat::itemCapacity(), &format!("{}. {}", bundle.get("none"), bundle.get("unabletoclog")), &[]);
            }
        }
    }

    /// `setBars()`
    pub fn set_bars(&self) {
        (self.this().block_vt().set_bars)(self.this())
    }

    /// `setBars()` of `Block`
    pub fn set_bars_base(this: &dyn BlockT) {
        use crate::graphics::pal::Pal;
        let b = this.block();
        b.add_bar(
            "health",
            Rc::new(|entity| {
                let e = entity.clone();
                let bar = Bar::new("stat.health", &Pal::health, Rc::new(move || e.healthf()));
                bar.blink(&Color::white);
                Some(bar)
            }),
        );

        if let Some(cons_power) = b.cons_power.get() {
            let buffered = cons_power.power_part().buffered.get();
            let capacity = cons_power.power_part().capacity.get();

            b.add_bar(
                "power",
                Rc::new(move |entity| {
                    let (e1, e2) = (entity.clone(), entity.clone());
                    Some(Bar::new_prov(
                        Rc::new(move || {
                            if buffered {
                                let st = e1.power().as_ref().expect("NullPointerException: power").status.get() * capacity;
                                arc_core::core::Core::bundle().format(
                                    "bar.poweramount",
                                    &[arc_core::rt::message_format::FmtArg::Str(if st.is_nan() { "<ERROR>".to_string() } else { crate::core::ui::UI::format_amount(st as i32 as i64) })],
                                )
                            } else {
                                arc_core::core::Core::bundle().get("bar.power")
                            }
                        }),
                        Rc::new(|| Pal::powerBar),
                        Rc::new(move || {
                            let p = e2.power().expect("NullPointerException: power");
                            if arc_core::math::mathf::Mathf::zero(cons_power.requested_power(&*e2)) && p.graph().get_power_produced() + p.graph().get_battery_stored() > 0.0 { 1.0 } else { p.status.get() }
                        }),
                    ))
                }),
            );
        }

        if b.has_items.get() && b.configurable.get() {
            let cap = b.item_capacity.get();
            b.add_bar(
                "items",
                Rc::new(move |entity| {
                    let (e1, e2) = (entity.clone(), entity.clone());
                    Some(Bar::new_prov(
                        Rc::new(move || arc_core::core::Core::bundle().format("bar.items", &[arc_core::rt::message_format::FmtArg::Long(e1.items().as_ref().map_or(0, |i| i.total()) as i64)])),
                        Rc::new(|| Pal::items),
                        Rc::new(move || e2.items().as_ref().map_or(0, |i| i.total()) as f32 / cap as f32),
                    ))
                }),
            );
        }

        if b.unit_cap_modifier.get() != 0 {
            let m = b.unit_cap_modifier.get();
            b.stats.borrow_mut().add_string(
                crate::world::meta::stat::Stat::maxUnits(),
                &format!("{}{}", if m < 0 { "-" } else { "+" }, m.abs()),
                &[],
            );
        }

        // liquids added last
        if b.has_liquids.get() {
            let mut added = false;

            // add bars for *specific* consumed liquids
            for consl in b.consumers.borrow().iter() {
                if let Some(liq) = consl.as_liquid() {
                    added = true;
                    b.add_liquid_bar(liq.liquid());
                } else if let Some(multi) = consl.as_any().downcast_ref::<crate::world::consumers::consume_liquids::ConsumeLiquids>() {
                    added = true;
                    for stack in multi.liquids.borrow().iter() {
                        b.add_liquid_bar(stack.liquid);
                    }
                }
            }

            // nothing was added, so it's safe to add a dynamic liquid bar (probably?)
            if !added && b.liquid_capacity.get() > 0.0 {
                b.add_liquid_bar_dynamic(Rc::new(|build| build.liquids().as_ref().map(|l| l.current())));
            }
        }
    }

    /// `displayShadow(Tile tile)`
    pub fn display_shadow(&self, tile: &Rc<Tile>) -> bool {
        (self.this().block_vt().display_shadow)(self.this(), tile)
    }

    /// `drawBaseCached(Tile tile)`
    pub fn draw_base_cached(&self, tile: &Rc<Tile>) {
        (self.this().block_vt().draw_base_cached)(self.this(), tile)
    }

    /// `Floor.drawNonLayer(Tile tile, CacheLayer layer)`
    pub fn draw_non_layer(
        &self,
        tile: &Rc<Tile>,
        layer: &'static dyn crate::graphics::cache_layer::CacheLayerT,
    ) {
        (self.this().block_vt().draw_non_layer)(self.this(), tile, layer)
    }

    /// `Floor.floorChanged(Tile tile)`
    pub fn floor_changed(&self, tile: &Rc<Tile>) {
        (self.this().block_vt().floor_changed)(self.this(), tile)
    }

    /// `isOverlay()`
    pub fn is_overlay(&self) -> bool {
        (self.this().block_vt().is_overlay)(self.this())
    }

    /// `Block(String name)`
    pub fn new(name: &str) -> &'static Block {
        let b = leak(Block::new_part(name));
        Block::init(b);
        b
    }

    /// This block as the outer object (`this`).
    pub fn this(&self) -> &'static dyn BlockT {
        self.self_block
            .get()
            .unwrap_or_else(|| panic!("block used before its constructor ran"))
    }

    /// The block of a content object (`(Block)content`).
    pub fn of(this: &dyn ContentT) -> &Block {
        this.find_class::<Block>().unwrap()
    }

    /// `outputsItems()`
    pub fn outputs_items(&self) -> bool {
        (self.this().block_vt().outputs_items)(self.this())
    }

    /// Configure when a null value is passed.
    /// `configClear(Cons<E> cons)`
    pub fn config_clear(&self, cons: impl Fn(&std::rc::Rc<dyn crate::gen_::Buildingc>) + 'static) {
        self.put_config(ConfigKind::Void, std::rc::Rc::new(move |b, _| cons(b)));
    }

    /// Listen for a config by class type.
    /// `config(Class<T> type, Cons2<E, T> config)`
    pub fn config(
        &self,
        kind: ConfigKind,
        config: impl Fn(&std::rc::Rc<dyn crate::gen_::Buildingc>, &crate::io::type_io::JObj) + 'static,
    ) {
        self.put_config(kind, std::rc::Rc::new(config));
    }

    fn put_config(&self, kind: ConfigKind, f: ConfigFn) {
        let mut c = self.configurations.borrow_mut();
        if let Some(e) = c.iter_mut().find(|(k, _)| *k == kind) {
            e.1 = f;
        } else {
            c.push((kind, f));
        }
    }

    /// `configSenseable()`
    pub fn config_senseable(&self) -> bool {
        self.configurations.borrow().iter().any(|(k, _)| {
            matches!(
                k,
                ConfigKind::Item
                    | ConfigKind::Liquid
                    | ConfigKind::UnlockableContent
                    | ConfigKind::Block
                    | ConfigKind::UnitType
            )
        })
    }

    /// @return whether this block can be placed on the specified tile.
    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on(&self, tile: &Rc<Tile>, team: &'static Team, rotation: i32) -> bool {
        (self.this().block_vt().can_place_on)(self.this(), tile, team, rotation)
    }

    /// sets `out` to the index-th side outside of this block, using the given rotation.
    /// `nearbySide(int x, int y, int rotation, int index, Point2 out)`
    pub fn nearby_side(
        &self,
        x: i32,
        y: i32,
        rotation: i32,
        index: i32,
        out: &mut arc_core::math::geom::point2::Point2,
    ) {
        let size = self.size.get();
        let corner_x = x - (size - 1) / 2;
        let corner_y = y - (size - 1) / 2;
        let s = size;
        match rotation {
            0 => {
                out.set(corner_x + s, corner_y + index);
            }
            1 => {
                out.set(corner_x + index, corner_y + s);
            }
            2 => {
                out.set(corner_x - 1, corner_y + index);
            }
            3 => {
                out.set(corner_x + index, corner_y - 1);
            }
            _ => {}
        }
    }

    /// `isHidden()` of `Block`
    pub fn is_hidden_block(this: &dyn ContentT) -> bool {
        let b = this.find_class::<Block>().expect("Block");
        !b.build_visibility.get().visible()
            && !Vars::state()
                .rules
                .revealed_blocks
                .contains(b.id.get() as i32)
    }

    /// `isBanned()` of `Block`
    /// `getDependencies(Cons<UnlockableContent> cons)`
    pub fn get_dependencies_block(
        this: &dyn ContentT,
        cons: &mut dyn FnMut(&'static dyn crate::ctype::unlockable_content::UnlockableT),
    ) {
        use crate::world::consumers::consume_items::ConsumeItems;
        let b = this.find_class::<Block>().unwrap();
        // just requires items
        for stack in b.requirements.borrow().iter() {
            cons(stack.item);
        }

        // also requires inputs
        for c in b.consume_builder.borrow().iter() {
            if c.consume().optional.get() {
                continue;
            }

            if let Some(i) = (*c as &dyn std::any::Any).downcast_ref::<ConsumeItems>() {
                for stack in i.items.borrow().iter() {
                    cons(stack.item);
                }
            }
            // TODO: requiring liquid dependencies is usually a bad idea, because there is no reason to pump/produce something until you actually need it.
        }
    }

    /// `teamRegions`: the generated sprite of each team that has a palette, else the plain team region
    fn load_team_regions(&self) {
        use arc_core::core::Core;
        let team_region = self.team_region.borrow().clone();
        let found = team_region.found();
        *self.team_regions.borrow_mut() = Team::all()
            .iter()
            .map(|team| match team {
                Some(team) if found && team.has_palette.get() => Core::atlas().find_or(&format!("{}-team-{}", self.name, team.name.borrow()), &team_region),
                _ => team_region.clone(),
            })
            .collect();
    }

    /// `createIcons(MultiPacker packer)`
    fn create_icons_block(this: &dyn ContentT, packer: &mut crate::graphics::multi_packer::MultiPacker) {
        use crate::graphics::drawf::Drawf;
        use crate::graphics::multi_packer::PageType;
        use arc_core::core::Core;
        use arc_core::graphics::color::Color;
        use arc_core::graphics::pixmap::Pixmap;
        use arc_core::graphics::pixmaps::Pixmaps;

        (UnlockableContent::VT.create_icons)(this, packer);
        let b = this.find_class::<Block>().unwrap();

        if !b.synthetic() {
            let icon = b.full_icon.borrow().clone().expect("NullPointerException: fullIcon");
            let image = packer.get_region(&icon);
            let mut color = Color::new();
            color.set_int(image.get(image.width / 2, image.height / 2));
            b.map_color.set(color);
        }

        // generate paletted team regions
        let team_region = b.team_region.borrow().clone();
        if team_region.found() {
            for team in Team::all().iter().flatten() {
                let name = format!("{}-team-{}", b.name, team.name.borrow());
                // if there's an override, don't generate anything
                if team.has_palette.get() && !Core::atlas().has(&name) {
                    let base = packer.get_region(&team_region);
                    let mut out = Pixmap::new(base.width, base.height);

                    for x in 0..base.width {
                        for y in 0..base.height {
                            let color = base.get(x, y);
                            let index = match color as u32 {
                                0xffffffff => Some(0usize),
                                0xdcc6c6ff | 0xdbc5c5ff => Some(1),
                                0x9d7f7fff | 0x9e8080ff => Some(2),
                                _ => None,
                            };
                            out.set_raw(x, y, index.map_or(color, |i| team.palettei[i].get()));
                        }
                    }

                    Drawf::check_bleed(&mut out);

                    packer.add_pixmap(PageType::main, &name, &out);
                    out.dispose();
                }
            }

            b.load_team_regions();
        }

        let mut last: Option<Pixmap> = None;

        let icons = b.icons();

        if b.outline_icon.get() {
            let region = &icons[if b.outlined_icon.get() >= 0 { (b.outlined_icon.get() as usize).min(icons.len() - 1) } else { icons.len() - 1 }];
            if region.found() {
                let mut out = Pixmaps::outline_region(&packer.get_region(region), &b.outline_color.get(), b.outline_radius.get());
                Drawf::check_bleed(&mut out);
                packer.add_pixmap(PageType::main, &region.as_atlas().name, &out);
                last = Some(out);
            }
        }

        let mut to_outline: Vec<TextureRegion> = Vec::new();
        b.get_regions_to_outline(&mut to_outline);

        for region in &to_outline {
            if region.atlas.is_some() && region.found() {
                let mut outlined = Pixmaps::outline_region(&packer.get_region(region), &b.outline_color.get(), b.outline_radius.get());

                Drawf::check_bleed(&mut outlined);

                packer.add_pixmap(PageType::main, &format!("{}-outline", region.as_atlas().name), &outlined);
                outlined.dispose();
            }
        }

        if icons.first().is_some_and(|r| r.found()) {
            let mut base = packer.get_region(&icons[0]).crop();
            for (i, region) in icons.iter().enumerate().skip(1) {
                match &last {
                    Some(last) if i == icons.len() - 1 => base.draw_at_blend(last, 0, 0, true),
                    _ => base.draw_region_blend(&packer.get_region(region), true),
                }
            }
            packer.add_pixmap(PageType::main, &format!("block-{}-full", b.name), &base);
            base.dispose();
        }

        if let Some(mut last) = last {
            last.dispose();
        }
    }

    /// `load()`
    pub fn load_block(this: &dyn ContentT) {
        use arc_core::core::Core;
        let b = this.find_class::<Block>().unwrap();
        *b.region.borrow_mut() = Core::atlas().find(&b.name);

        crate::gen_::ContentRegions::load_regions(this);

        // load specific team regions
        b.load_team_regions();

        if b.variants.get() != 0 {
            let variants = b.variants.get();
            *b.variant_regions.borrow_mut() = (0..variants)
                .map(|i| Core::atlas().find(&format!("{}{}", b.name, i + 1)))
                .collect();
            *b.region.borrow_mut() = b.variant_regions.borrow()[0].clone();

            if b.custom_shadow.get() {
                *b.variant_shadow_regions.borrow_mut() = (0..variants)
                    .map(|i| Core::atlas().find(&format!("{}-shadow{}", b.name, i + 1)))
                    .collect();
            }
        }
    }

    /// `drawBase(Tile tile)`
    pub fn draw_base_block(this: &dyn BlockT, tile: &Rc<Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        // delegates to building unless it is null
        if let Some(build) = tile.build() {
            build.draw();
        } else {
            let b = this.block();
            let variants = b.variant_regions.borrow();
            let region = if b.variants.get() == 0 {
                b.region.borrow().clone()
            } else {
                variants[arc_core::math::mathf::Mathf::random_seed_int(
                    tile.pos() as i64,
                    0,
                    0.max(variants.len() as i32 - 1),
                ) as usize]
                    .clone()
            };
            Draw::rect_region(&region, tile.drawx(), tile.drawy());
        }
    }

    /// `drawShadow(Tile tile)`
    pub fn draw_shadow_block(this: &dyn BlockT, tile: &Rc<Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        let b = this.block();
        Draw::color_rgba(
            0.0,
            0.0,
            0.0,
            crate::graphics::block_renderer::BlockRenderer::shadow_color().a,
        );
        let region = if b.variants.get() == 0 {
            b.custom_shadow_region.borrow().clone()
        } else {
            let v = b.variant_shadow_regions.borrow();
            v[arc_core::math::mathf::Mathf::random_seed_int(
                tile.pos() as i64,
                0,
                0.max(v.len() as i32 - 1),
            ) as usize]
                .clone()
        };
        Draw::rect_region(&region, tile.drawx(), tile.drawy());
        Draw::color();
    }

    /// `drawBaseCached(Tile tile)`
    pub fn draw_base_cached_block(this: &dyn BlockT, tile: &Rc<Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        // delegates to building unless it is null
        if let Some(build) = tile.build() {
            build.draw_cached();
        } else {
            let b = this.block();
            let variants = b.variant_regions.borrow();
            let region = if b.variants.get() == 0 {
                b.region.borrow().clone()
            } else {
                variants[arc_core::math::mathf::Mathf::random_seed_int(
                    tile.pos() as i64,
                    0,
                    0.max(variants.len() as i32 - 1),
                ) as usize]
                    .clone()
            };
            Draw::rect_region(&region, tile.drawx(), tile.drawy());
        }
    }

    /// `postInit()`
    pub fn post_init_block(this: &dyn ContentT) {
        use crate::ctype::unlockable_content::UnlockableExt;
        let b = this.find_class::<Block>().unwrap();
        // usually, an empty set of planets is a configuration error. auto-assign based on requirements
        if !b.requirements.borrow().is_empty() && b.shown_planets.borrow().is_empty() {
            for planet in Vars::content().planets() {
                if planet.is_landable()
                    && !b
                        .requirements
                        .borrow()
                        .iter()
                        .any(|s| !s.item.is_on_planet(Some(planet)))
                {
                    b.shown_planets.borrow_mut().push(planet);
                }
            }
        }

        if b.database_tag.borrow().as_deref().is_none_or(str::is_empty) {
            *b.database_tag.borrow_mut() = Some(b.category.get().name().to_string());
        }

        (UnlockableContent::VT.post_init)(this);
    }

    /// `researchRequirements()`
    pub fn research_requirements_block(this: &dyn ContentT) -> Vec<ItemStack> {
        let b = this.find_class::<Block>().unwrap();
        if let Some(rc) = b.research_cost.borrow().as_ref() {
            return rc.clone();
        }
        if b.research_cost_multiplier.get() <= 0.0 {
            return Vec::new();
        }
        let requirements = b.requirements.borrow();
        let mult = b.research_cost_multiplier.get();
        requirements
            .iter()
            .map(|r| {
                let quantity = arc_core::math::mathf::Mathf::round_step_int(
                    60.0 * mult
                        + arc_core::math::mathf::Mathf::pow(r.amount as f32, 1.11)
                            * 20.0
                            * mult
                            * b.research_cost_multipliers.borrow().get_or(&r.item, 1.0),
                    10,
                );
                ItemStack::new(r.item, crate::core::ui::UI::round_amount(quantity))
            })
            .collect()
    }

    pub fn is_banned_block(this: &dyn ContentT) -> bool {
        Vars::state()
            .rules
            .is_banned_block(this.find_class::<Block>().expect("Block"))
    }

    /// `isVisible()`
    pub fn is_visible(&self) -> bool {
        use crate::ctype::unlockable_content::UnlockableExt;
        !self.is_hidden()
            && (Vars::state().rules.editor
                || (!Vars::state().rules.hide_banned_blocks || !self.is_banned()))
    }

    /// `isPlaceable()`
    pub fn is_placeable(&self) -> bool {
        use crate::ctype::unlockable_content::UnlockableExt;
        self.is_visible()
            && (!self.is_banned() || Vars::state().rules.editor)
            && self.supports_env(Vars::state().rules.env)
    }

    /// `isOverPlacementLimit(Team team)`
    pub fn is_over_placement_limit(&self, team: &'static Team) -> bool {
        let rules = &Vars::state().rules;
        if !rules.editor && !team.is_ai() {
            let limit = rules.block_limits.get_or(self.id.get() as i32, 0);
            return limit > 0 && team.data().get_buildings(self.this()).len() as i32 >= limit;
        }
        false
    }

    /// `environmentBuildable()`
    pub fn environment_buildable(&self) -> bool {
        use crate::ctype::unlockable_content::UnlockableExt;
        self.this().is_on_planet(Vars::state().get_planet())
    }

    /// `iterateTaken(int x, int y, Intc2 placer)`
    pub fn iterate_taken(&self, x: i32, y: i32, mut placer: impl FnMut(i32, i32)) {
        if self.is_multiblock() {
            let size = self.size.get();
            let offsetx = -(size - 1) / 2;
            let offsety = -(size - 1) / 2;

            for dx in 0..size {
                for dy in 0..size {
                    placer(dx + offsetx + x, dy + offsety + y);
                }
            }
        } else {
            placer(x, y);
        }
    }

    /// `sumAttribute(Attribute attr, int x, int y)`
    /// `percentSolid(int x, int y)`
    pub fn percent_solid(&self, x: i32, y: i32) -> f32 {
        let Some(tile) = Vars::world().tile(x, y) else { return 0.0 };
        let mut sum = 0.0f32;
        tile.get_linked_tiles_as(self.this(), |other| {
            sum += if !other.floor().is_liquid.get() { 1.0 } else { 0.0 };
        });
        sum / self.size.get() as f32 / self.size.get() as f32
    }

    pub fn sum_attribute(
        &self,
        attr: Option<&crate::world::meta::attribute::Attribute>,
        x: i32,
        y: i32,
    ) -> f32 {
        let Some(attr) = attr else { return 0.0 };
        let Some(tile) = Vars::world().tile(x, y) else {
            return 0.0;
        };
        let mut temp = arc_core::struct_::seq::Seq::new();
        let mut sum = 0.0;
        let floating = self.floating.get();
        let placeable_liquid = self.placeable_liquid.get();
        tile.get_linked_tiles_as_seq(self.this(), &mut temp)
            .each(|other| {
                sum += if !floating && !placeable_liquid && other.floor().is_deep() {
                    0.0
                } else {
                    other.floor().attributes.borrow_mut().get(attr)
                };
            });
        sum
    }

    /// @return whether this block can be broken on the specified tile.
    /// `canBreak(Tile tile)`
    pub fn can_break(&self, tile: &Rc<Tile>) -> bool {
        (self.this().block_vt().can_break)(self.this(), tile)
    }

    /// Called when building of this block begins.
    /// `placeBegan(Tile tile, Block previous, Unit builder)`
    pub fn place_began(
        &self,
        tile: &Rc<Tile>,
        previous: Option<&'static dyn BlockT>,
        builder: Option<&Rc<dyn crate::gen_::Unitc>>,
    ) {
        (self.this().block_vt().place_began)(self.this(), tile, previous, builder)
    }

    /// `block instanceof LegacyBlock l` then `l.removeSelf(tile)`: returns whether the block was a legacy block (and was removed).
    pub fn remove_self_if_legacy(&self, tile: &Rc<Tile>) -> bool {
        match self.this().block_vt().remove_self {
            Some(f) => {
                f(self.this(), tile);
                true
            }
            None => false,
        }
    }

    /// `buildEditorConfig(Table table)`
    pub fn build_editor_config(&self, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        (self.this().block_vt().build_editor_config)(self.this(), table)
    }

    /// `onPicked(Tile tile)`
    pub fn on_picked(&self, tile: &Rc<Tile>) {
        (self.this().block_vt().on_picked)(self.this(), tile)
    }

    /// `getConfig(Tile tile)`
    pub fn get_config(&self, tile: &Rc<Tile>) -> Option<crate::io::type_io::JObj> {
        (self.this().block_vt().get_config)(self.this(), tile)
    }

    /// Called when pick blocked in the editor.
    /// `editorPicked(Tile tile)`
    pub fn editor_picked(&self, tile: &Rc<Tile>) {
        (self.this().block_vt().editor_picked)(self.this(), tile)
    }

    /// Called when building of this block ends.
    /// `placeEnded(Tile tile, Unit builder, int rotation, Object config)`
    pub fn place_ended(
        &self,
        tile: &Rc<Tile>,
        builder: Option<&Rc<dyn crate::gen_::Unitc>>,
        rotation: i32,
        config: Option<&crate::io::type_io::JObj>,
    ) {
        (self.this().block_vt().place_ended)(self.this(), tile, builder, rotation, config)
    }

    /// Called right before building of this block begins.
    /// `beforePlaceBegan(Tile tile, Block previous)`
    pub fn before_place_began(&self, tile: &Rc<Tile>, previous: Option<&'static dyn BlockT>) {
        (self.this().block_vt().before_place_began)(self.this(), tile, previous)
    }

    /// `isAccessible()`
    pub fn is_accessible(&self) -> bool {
        (self.this().block_vt().is_accessible)(self.this())
    }

    /// `rotatedOutput(int fromX, int fromY, Tile destination)`
    pub fn rotated_output_dest(
        &self,
        from_x: i32,
        from_y: i32,
        destination: &crate::world::tile::Tile,
    ) -> bool {
        (self.this().block_vt().rotated_output_dest)(self.this(), from_x, from_y, destination)
    }

    /// `getDisplayIcon(Tile tile)`
    pub fn get_display_icon(&self, tile: &crate::world::tile::Tile) -> Option<arc_core::graphics::g2d::texture_region::TextureRegion> {
        (self.this().block_vt().get_display_icon)(self.this(), tile)
    }

    /// `getDisplayName(Tile tile)`
    pub fn get_display_name(&self, tile: &crate::world::tile::Tile) -> String {
        (self.this().block_vt().get_display_name)(self.this(), tile)
    }

    /// @return a custom minimap color for this or 0 to use default colors.
    /// `minimapColor(Tile tile)`
    pub fn minimap_color(&self, tile: &crate::world::tile::Tile) -> i32 {
        (self.this().block_vt().minimap_color)(self.this(), tile)
    }

    /// `rotatedOutput(int x, int y)`
    pub fn rotated_output(&self, x: i32, y: i32) -> bool {
        (self.this().block_vt().rotated_output)(self.this(), x, y)
    }

    /// Transforms the internal position of this config using the specified function, and return the result.
    /// `pointConfig(Object config, Cons<Point2> transformer)`
    pub fn point_config(
        &self,
        config: Option<crate::io::type_io::JObj>,
        transformer: &mut dyn FnMut(&mut arc_core::math::geom::point2::Point2),
    ) -> Option<crate::io::type_io::JObj> {
        (self.this().block_vt().point_config)(self.this(), config, transformer)
    }

    /// `planRotation(int rot)`
    /// Fills the specified array with the list of configuration options this block has. Only used for plans.
    /// `getPlanConfigs(Seq<UnlockableContent> options)`
    pub fn get_plan_configs(&self, options: &mut Vec<&'static dyn crate::ctype::unlockable_content::UnlockableT>) {
        (self.this().block_vt().get_plan_configs)(self.this(), options)
    }

    /// `nextConfig()`
    pub fn next_config(&self) -> Option<crate::io::type_io::JObj> {
        if self.save_config.get() {
            return self.last_config.borrow().clone();
        }
        None
    }

    /// Called when a new build plan is created in the player's queue. Blocks can maintain a reference to this plan and add configs to it later.
    /// `onNewPlan(BuildPlan plan)`
    pub fn on_new_plan(&self, _plan: &Rc<BuildPlan>) {}

    /// `flipRotation(BuildPlan req, boolean x)`
    pub fn flip_rotation(&self, req: &BuildPlan, x: bool) {
        if (x == (req.rotation.get() % 2 == 0)) != self.invert_flip.get() {
            req.rotation.set(self.plan_rotation(arc_core::math::mathf::Mathf::mod_int(req.rotation.get() + 2, 4)));
        }
    }

    pub fn plan_rotation(&self, rot: i32) -> i32 {
        if !self.rotate.get() && self.lock_rotation.get() {
            0
        } else {
            rot
        }
    }

    /// `synthetic()`
    pub fn synthetic(&self) -> bool {
        (self.this().block_vt().synthetic)(self.this())
    }

    /// `canReplace(Block other)`
    pub fn can_replace(&self, other: &dyn BlockT) -> bool {
        (self.this().block_vt().can_replace)(self.this(), other)
    }

    pub fn can_replace_base(this: &dyn BlockT, other: &dyn BlockT) -> bool {
        if other.always_replace.get() {
            return true;
        }
        if other.privileged.get() {
            return false;
        }
        let same = std::ptr::addr_eq(this.block() as *const Block, other.block() as *const Block);
        other.replaceable.get()
            && (!same || (this.rotate.get() && this.quick_rotate.get()))
            && ((this.group.get() != BlockGroup::none && other.group.get() == this.group.get())
                || same)
            && (this.size.get() == other.size.get()
                || (this.size.get() >= other.size.get()
                    && ((this.subclass.get().is_some()
                        && this.subclass.get() == other.subclass.get())
                        || this.group.get().any_replace())))
    }

    /// `hasBuilding()`
    pub fn has_building(&self) -> bool {
        (self.this().block_vt().has_building)(self.this())
    }

    /// `updateClipRadius(float radiusInWorldUnits)`
    pub fn update_clip_radius(&self, radius_in_world_units: f32) {
        self.clip_size.set(arc_core::math::mathf::java_fmax(
            self.clip_size.get(),
            (self.size.get() * Vars::tilesize) as f32 + radius_in_world_units * 2.0,
        ));
    }

    /// `bounds(int x, int y, Rect rect)`
    pub fn bounds<'a>(&self, x: i32, y: i32, rect: &'a mut Rect) -> &'a mut Rect {
        rect.set_size_xy((self.size.get() * Vars::tilesize) as f32)
            .set_center(
                (x * Vars::tilesize) as f32 + self.offset.get(),
                (y * Vars::tilesize) as f32 + self.offset.get(),
            )
    }

    /// `setupRequirements(Category cat, ItemStack[] stacks)`
    pub fn setup_requirements(
        &self,
        cat: crate::type_::category::Category,
        stacks: Vec<ItemStack>,
    ) {
        self.requirements(cat, stacks);
    }

    /// `setupRequirements(Category cat, BuildVisibility visible, ItemStack[] stacks)`
    pub fn setup_requirements_visible(
        &self,
        cat: crate::type_::category::Category,
        visible: &'static BuildVisibility,
        stacks: Vec<ItemStack>,
    ) {
        self.requirements_visible(cat, visible, stacks);
    }

    /// `requirements(Category cat, ItemStack[] stacks, boolean unlocked)`
    pub fn requirements_unlocked(
        &self,
        cat: crate::type_::category::Category,
        stacks: Vec<ItemStack>,
        unlocked: bool,
    ) {
        self.requirements_visible(cat, BuildVisibility::shown(), stacks);
        self.always_unlocked.set(unlocked);
    }

    /// `requirements(Category cat, ItemStack[] stacks)`
    pub fn requirements(&self, cat: crate::type_::category::Category, stacks: Vec<ItemStack>) {
        self.requirements_visible(cat, BuildVisibility::shown(), stacks);
    }

    /// Sets up requirements. Use only this method to set up requirements.
    /// `requirements(Category cat, BuildVisibility visible, ItemStack[] stacks)`
    pub fn requirements_visible(
        &self,
        cat: crate::type_::category::Category,
        visible: &'static BuildVisibility,
        mut stacks: Vec<ItemStack>,
    ) {
        self.category.set(cat);
        // Arrays.sort(requirements, comparingInt(i -> i.item.id)) (a stable sort)
        stacks.sort_by_key(|i| i.item.id.get());
        *self.requirements.borrow_mut() = stacks;
        self.build_visibility.set(visible);
    }

    /// `consumesItem(Item item)`
    pub fn consumes_item(&self, item: &crate::type_::item::Item) -> bool {
        self.item_filter.borrow()[item.id.get() as usize]
    }

    /// `consumesLiquid(Liquid liq)`
    pub fn consumes_liquid(&self, liq: &dyn LiquidT) -> bool {
        self.liquid_filter.borrow()[liq.id.get() as usize]
    }

    /// `getEdges()`
    pub fn get_edges(&self) -> &'static [arc_core::math::geom::point2::Point2] {
        crate::world::edges::Edges::get_edges(self.size.get())
    }

    /// `getInsideEdges()`
    pub fn get_inside_edges(&self) -> &'static [arc_core::math::geom::point2::Point2] {
        crate::world::edges::Edges::get_inside_edges(self.size.get())
    }

    /// `init()`
    pub fn init_block(this: &dyn ContentT) {
        (UnlockableContent::VT.init)(this);
        let this = Block::of(this).this();
        let b: &Block = this.block();

        if Arc::ptr_eq(&b.destroy_sound.borrow(), &Sounds::unset()) {
            let s = b.size.get();
            *b.destroy_sound.borrow_mut() = if s >= 3 {
                Sounds::blockExplode3()
            } else if s >= 2 {
                Arc::new(arc_core::audio::random_sound::RandomSound::new(vec![
                    Sounds::blockExplode2(),
                    Sounds::blockExplode2Alt(),
                ]))
            } else {
                Arc::new(arc_core::audio::random_sound::RandomSound::new(vec![
                    Sounds::blockExplode1(),
                    Sounds::blockExplode1Alt(),
                ]))
            };
        }

        if Arc::ptr_eq(&b.place_sound.borrow(), &Sounds::unset()) {
            let s = b.size.get();
            *b.place_sound.borrow_mut() = if s >= 3 {
                Sounds::blockPlace3()
            } else if s >= 2 {
                Sounds::blockPlace2()
            } else {
                Sounds::blockPlace1()
            };
        }

        if Arc::ptr_eq(&b.break_sound.borrow(), &Sounds::unset()) {
            let s = b.size.get();
            *b.break_sound.borrow_mut() = if s >= 3 {
                Sounds::blockBreak3()
            } else if s >= 2 {
                Sounds::blockBreak2()
            } else {
                Sounds::blockBreak1()
            };
        }

        // disable standard shadow
        if b.custom_shadow.get() {
            b.has_shadow.set(false);
        }

        if b.under_bullets.get() {
            b.priority.set(TargetPriority::under);
        }

        if b.fog_radius.get() > 0 {
            let f = b.flags.borrow().with(BlockFlag::hasFogRadius);
            *b.flags.borrow_mut() = f;
        }

        if b.sync.get() {
            let f = b.flags.borrow().with(BlockFlag::synced);
            *b.flags.borrow_mut() = f;
        }

        // initialize default health based on size
        if b.health.get() == -1 {
            let mut round = false;
            if b.scaled_health.get() < 0.0 {
                b.scaled_health.set(40.0);

                let mut scaling = 1.0f32;
                for stack in b.requirements.borrow().iter() {
                    scaling += stack.item.health_scaling.get();
                }

                b.scaled_health.set(b.scaled_health.get() * scaling);
                round = true;
            }

            let size = b.size.get();
            b.health.set(if round {
                arc_core::math::mathf::Mathf::round_step_int(
                    (size * size) as f32 * b.scaled_health.get(),
                    5,
                )
            } else {
                ((size * size) as f32 * b.scaled_health.get()) as i32
            });
        }

        b.clip_size.set(arc_core::math::mathf::java_fmax(
            b.clip_size.get(),
            (b.size.get() * Vars::tilesize) as f32,
        ));

        b.light_clip_size.set(arc_core::math::mathf::java_fmax(
            b.light_clip_size.get(),
            b.clip_size.get(),
        ));

        if b.has_liquids.get() && b.draw_liquid_light.get() {
            b.emit_light.set(true);
            b.light_clip_size.set(arc_core::math::mathf::java_fmax(
                b.light_clip_size.get(),
                b.size.get() as f32 * 30.0 * 2.0,
            ));
        }

        // some blocks don't have hasLiquids, but have liquid consumers/liquid capacity
        if b.liquid_capacity.get() < 0.0 {
            let mut consume_amount = 1.0f32;
            for cons in b.consume_builder.borrow().iter() {
                let any = cons.as_any();
                if let Some(liq) = cons.as_liquid_base() {
                    consume_amount = arc_core::math::mathf::java_fmax(
                        consume_amount,
                        liq.liquid_base().amount.get() * 60.0,
                    );
                } else if let Some(liq) =
                    any.downcast_ref::<crate::world::consumers::consume_liquids::ConsumeLiquids>()
                {
                    for stack in liq.liquids.borrow().iter() {
                        consume_amount =
                            arc_core::math::mathf::java_fmax(consume_amount, stack.amount * 60.0);
                    }
                }
            }
            b.liquid_capacity
                .set(arc_core::math::mathf::Mathf::round(10.0 * consume_amount) as f32);
        }

        if b.emit_light.get() {
            b.light_clip_size.set(arc_core::math::mathf::java_fmax(
                b.light_clip_size.get(),
                b.light_radius.get() * 2.0,
            ));
        }

        if b.group.get() == BlockGroup::transportation
            || b.category.get() == crate::type_::category::Category::distribution
        {
            b.accepts_items.set(true);
        }

        let size = b.size.get();
        b.offset
            .set((((size + 1) % 2) * Vars::tilesize) as f32 / 2.0);
        b.size_offset.set(-((size - 1) / 2));

        if !b.requirements.borrow().is_empty() && b.build_time.get() < 0.0 {
            b.build_time.set(0.0);
            for stack in b.requirements.borrow().iter() {
                b.build_time
                    .set(b.build_time.get() + stack.amount as f32 * stack.item.cost.get());
            }
        }

        if b.build_time.get() < 0.0 {
            b.build_time.set(20.0);
        }

        b.build_time
            .set(b.build_time.get() * b.build_cost_multiplier.get());

        Self::assign_consumers(this);

        this.block().set_bars();

        if !b.logic_configurable.get()
            && b.configurations
                .borrow()
                .iter()
                .any(|(k, _)| k.is_unlockable_content())
        {
            b.logic_configurable.set(true);
        }

        if !b.outputs_power.get() {
            if let Some(cp) = b.cons_power.get() {
                if cp.buffered.get() {
                    arc_core::util::log::Log::warn(
                        "Consumer using buffered power: @. Disabling buffered power.",
                        &[&b.name],
                    );
                    cp.buffered.set(false);
                }
            }
        }

        if std::ptr::eq(b.build_visibility.get(), BuildVisibility::sandboxOnly()) {
            b.hide_details.set(false);
        }
    }

    /// The consumer arrays and filters of `init()`.
    fn assign_consumers(this: &'static dyn BlockT) {
        let b: &Block = this.block();
        let builder = b.consume_builder.borrow().clone();
        *b.consumers.borrow_mut() = builder.clone();
        *b.optional_consumers.borrow_mut() = builder
            .iter()
            .copied()
            .filter(|c| c.consume().optional.get() && !c.ignore())
            .collect();
        *b.non_optional_consumers.borrow_mut() = builder
            .iter()
            .copied()
            .filter(|c| !c.consume().optional.get() && !c.ignore())
            .collect();
        *b.update_consumers.borrow_mut() = builder
            .iter()
            .copied()
            .filter(|c| c.consume().update.get() && !c.ignore())
            .collect();
        b.has_consumers.set(!builder.is_empty());
        *b.item_filter.borrow_mut() = vec![false; Vars::content().items().len()];
        *b.liquid_filter.borrow_mut() = vec![false; Vars::content().liquids().len()];

        for cons in builder {
            cons.apply(this);
        }
    }

    /// `reinitializeConsumers()`
    pub fn reinitialize_consumers(&self) {
        (self.this().block_vt().reinitialize_consumers)(self.this())
    }

    /// `reinitializeConsumers()` of `Block`
    pub fn reinitialize_consumers_base(&self) {
        let this = self.this();
        let builder = self.consume_builder.borrow().clone();
        self.cons_power
            .set(builder.iter().copied().find_map(|c| c.as_power()));
        let _ = this;
        let outputs = self.outputs_power.get();
        // consumers, the filtered arrays, hasConsumers and the filters, then `if(outputsPower) hasPower = true` before
        // applying the consumers (the Java order)
        *self.consumers.borrow_mut() = builder.clone();
        *self.optional_consumers.borrow_mut() = builder
            .iter()
            .copied()
            .filter(|c| c.consume().optional.get() && !c.ignore())
            .collect();
        *self.non_optional_consumers.borrow_mut() = builder
            .iter()
            .copied()
            .filter(|c| !c.consume().optional.get() && !c.ignore())
            .collect();
        *self.update_consumers.borrow_mut() = builder
            .iter()
            .copied()
            .filter(|c| c.consume().update.get() && !c.ignore())
            .collect();
        self.has_consumers.set(!builder.is_empty());
        *self.item_filter.borrow_mut() = vec![false; Vars::content().items().len()];
        *self.liquid_filter.borrow_mut() = vec![false; Vars::content().liquids().len()];
        if outputs {
            self.has_power.set(true);
        }

        for cons in builder {
            cons.apply(self.this());
        }
    }

    /// `checkContentArrayCapacity(int items, int liquids)`
    pub fn check_content_array_capacity(&self, items: i32, liquids: i32) {
        (self.this().block_vt().check_content_array_capacity)(self.this(), items, liquids)
    }

    /// `checkContentArrayCapacity(int items, int liquids)` of `Block`
    pub fn check_content_array_capacity_base(&self, items: i32, liquids: i32) {
        let mut lf = self.liquid_filter.borrow_mut();
        if lf.len() as i32 != liquids {
            lf.resize(liquids as usize, false);
        }
        let mut itf = self.item_filter.borrow_mut();
        if itf.len() as i32 != items {
            itf.resize(items as usize, false);
        }
    }

    /// `findConsumer(Boolf<Consume> filter)`
    pub fn find_consumer(
        &self,
        filter: impl Fn(&'static dyn ConsumeT) -> bool,
    ) -> Option<&'static dyn ConsumeT> {
        if self.consumers.borrow().is_empty() {
            self.consume_builder
                .borrow()
                .iter()
                .copied()
                .find(|c| filter(*c))
        } else {
            self.consumers.borrow().iter().copied().find(|c| filter(*c))
        }
    }

    /// `hasConsumer(Consume cons)`
    pub fn has_consumer(&self, cons: &dyn ConsumeT) -> bool {
        self.consume_builder
            .borrow()
            .iter()
            .any(|c| same_consume(*c, cons))
    }

    /// `removeConsumer(Consume cons)`
    pub fn remove_consumer(&self, cons: &dyn ConsumeT) {
        if !self.consumers.borrow().is_empty() {
            panic!(
                "IllegalStateException: You can only remove consumers before init(). After init(), all consumers have already been initialized."
            );
        }
        let mut b = self.consume_builder.borrow_mut();
        if let Some(i) = b.iter().position(|c| same_consume(*c, cons)) {
            b.remove(i);
        }
    }

    /// `removeConsumers(Boolf<Consume> b)`
    pub fn remove_consumers(&self, b: impl Fn(&'static dyn ConsumeT) -> bool) {
        self.consume_builder.borrow_mut().retain(|c| !b(*c));
        // the power was removed, unassign it
        if !self
            .consume_builder
            .borrow()
            .iter()
            .any(|c| c.as_power().is_some())
        {
            self.cons_power.set(None);
        }
    }

    /// `consume(T consume)`
    pub fn consume<T: ConsumeT>(&self, consume: &'static T) -> &'static T {
        if let Some(p) = consume.as_power() {
            // there can only be one power consumer
            self.consume_builder
                .borrow_mut()
                .retain(|b| b.as_power().is_none());
            self.cons_power.set(Some(p));
        }
        self.consume_builder.borrow_mut().push(consume);
        consume
    }

    /// `consume(T consume)` for a consumer known only as `dyn ConsumeT`.
    pub fn consume_dyn(&self, consume: &'static dyn ConsumeT) -> &'static dyn ConsumeT {
        if let Some(p) = consume.as_power() {
            self.consume_builder
                .borrow_mut()
                .retain(|b| b.as_power().is_none());
            self.cons_power.set(Some(p));
        }
        self.consume_builder.borrow_mut().push(consume);
        consume
    }

    /// `consumeLiquid(Liquid liquid, float amount)`
    pub fn consume_liquid(
        &self,
        liquid: &'static dyn LiquidT,
        amount: f32,
    ) -> &'static ConsumeLiquid {
        self.consume(consume_leak(ConsumeLiquid::new(liquid, amount)))
    }

    /// `consumeLiquids(LiquidStack... stacks)`
    pub fn consume_liquids(
        &self,
        stacks: Vec<crate::type_::liquid_stack::LiquidStack>,
    ) -> &'static ConsumeLiquids {
        self.consume(consume_leak(ConsumeLiquids::new(stacks)))
    }

    /// Creates a consumer which directly uses power without buffering it.
    /// `consumePower(float powerPerTick)`
    pub fn consume_power(&self, power_per_tick: f32) -> &'static ConsumePower {
        self.consume(consume_leak(ConsumePower::new(power_per_tick, 0.0, false)))
    }

    /// Creates a consumer which only consumes power when the condition is met.
    /// `consumePowerCond(float usage, Boolf<T> cons)`
    pub fn consume_power_cond(
        &self,
        usage: f32,
        cons: Rc<dyn Fn(&dyn Buildingc) -> bool>,
    ) -> &'static ConsumePowerCondition {
        self.consume(consume_leak(ConsumePowerCondition::new(usage, cons)))
    }

    /// Creates a consumer that consumes a dynamic amount of power.
    /// `consumePowerDynamic(Floatf<T> usage)`
    pub fn consume_power_dynamic(
        &self,
        usage: Rc<dyn Fn(&dyn Buildingc) -> f32>,
    ) -> &'static ConsumePowerDynamic {
        self.consume(consume_leak(ConsumePowerDynamic::new(usage)))
    }

    /// Creates a consumer that consumes a dynamic amount of power.
    /// `consumePowerDynamic(float displayed, Floatf<T> usage)`
    pub fn consume_power_dynamic_displayed(
        &self,
        displayed: f32,
        usage: Rc<dyn Fn(&dyn Buildingc) -> f32>,
    ) -> &'static ConsumePowerDynamic {
        self.consume(consume_leak(ConsumePowerDynamic::new_displayed(
            displayed, usage,
        )))
    }

    /// Creates a consumer which stores power.
    /// `consumePowerBuffered(float powerCapacity)`
    pub fn consume_power_buffered(&self, power_capacity: f32) -> &'static ConsumePower {
        self.consume(consume_leak(ConsumePower::new(0.0, power_capacity, true)))
    }

    /// `consumeItem(Item item)`
    pub fn consume_item(&self, item: &'static crate::type_::item::Item) -> &'static ConsumeItems {
        self.consume_item_amount(item, 1)
    }

    /// `consumeItem(Item item, int amount)`
    pub fn consume_item_amount(
        &self,
        item: &'static crate::type_::item::Item,
        amount: i32,
    ) -> &'static ConsumeItems {
        self.consume(consume_leak(ConsumeItems::new(vec![ItemStack::new(
            item, amount,
        )])))
    }

    /// `consumeItems(ItemStack... items)`
    pub fn consume_items(&self, items: Vec<ItemStack>) -> &'static ConsumeItems {
        self.consume(consume_leak(ConsumeItems::new(items)))
    }

    /// `consumeCoolant(float amount)`
    pub fn consume_coolant(&self, amount: f32) -> &'static ConsumeCoolant {
        self.consume(ConsumeCoolant::new(amount))
    }

    /// `consumeCoolant(float amount, boolean allowLiquid, boolean allowGas)`
    pub fn consume_coolant_with(
        &self,
        amount: f32,
        allow_liquid: bool,
        allow_gas: bool,
    ) -> &'static ConsumeCoolant {
        self.consume(ConsumeCoolant::new_with(amount, allow_liquid, allow_gas))
    }

    /// `isMultiblock()`
    pub fn is_multiblock(&self) -> bool {
        self.size.get() > 1
    }

    /// @return whether this block supports a specific environment.
    /// `supportsEnv(int env)`
    pub fn supports_env(&self, env: i32) -> bool {
        (self.env_enabled.get() & env) != 0
            && (self.env_disabled.get() & env) == 0
            && (self.env_required.get() == 0
                || (self.env_required.get() & env) == self.env_required.get())
    }

    /// `isStatic()`
    pub fn is_static(&self) -> bool {
        match (
            self.cache_layer.get(),
            crate::graphics::cache_layer::CacheLayer::walls_opt(),
        ) {
            (Some(a), Some(b)) => crate::graphics::cache_layer::CacheLayer::same(a, b),
            (None, None) => true,
            _ => false,
        }
    }

    /// `isFloor()`
    pub fn is_floor(&self) -> bool {
        (self.this().block_vt().is_floor)(self.this())
    }

    /// `shouldIndex(Tile tile)`
    pub fn should_index(&self, tile: &Rc<Tile>) -> bool {
        (self.this().block_vt().should_index)(self.this(), tile)
    }

    /// `isAir()`
    pub fn is_air(&self) -> bool {
        self.id.get() == 0
    }

    /// `canBeBuilt()`
    pub fn can_be_built(&self) -> bool {
        let v = self.build_visibility.get();
        !std::ptr::eq(v, BuildVisibility::hidden())
            && !std::ptr::eq(v, BuildVisibility::debugOnly())
    }

    /// `checkForceDark(Tile tile)` without the tile (the base implementation ignores it).
    pub fn check_force_dark_base(&self) -> bool {
        self.force_dark.get()
    }
}

/// `mindustry.world.Block` for reflection.
pub static BLOCK_CLASS: arc_core::rt::reflect::Class = arc_core::rt::reflect::Class::plain(
    "mindustry.world.Block",
    Some(&crate::ctype::content::UNLOCKABLE_CONTENT_CLASS),
);
crate::content_value!(Block, &BLOCK_CLASS);

/// `Func<Building, Bar>` (a bar of a building; `null` in Java when the bar does not apply)
pub type BarFunc = Rc<dyn Fn(&Rc<dyn Buildingc>) -> Option<Rc<Bar>>>;

/// The "units" bar of unit factories, reconstructors, assemblers and cargo loaders.
pub fn unit_cap_bar(unit: Rc<dyn Fn(&Rc<dyn Buildingc>) -> Option<&'static dyn crate::type_::unit_type::UnitTypeT>>) -> BarFunc {
    Rc::new(move |e| {
        let (e1, e2) = (e.clone(), e.clone());
        let (u1, u2) = (unit.clone(), unit.clone());
        Some(Bar::new_prov(
            Rc::new(move || match u1(&e1) {
                None => format!("[lightgray]{}", char::from_u32(crate::gen_::Iconc::cancel as u32).unwrap_or(char::REPLACEMENT_CHARACTER)),
                Some(u) => {
                    let ut = (u as &dyn ContentT).find_class::<crate::type_::unit_type::UnitType>().expect("UnitType");
                    arc_core::core::Core::bundle().format(
                        "bar.unitcap",
                        &[
                            arc_core::rt::message_format::FmtArg::Str(crate::ui::fonts::Fonts::get_unicode_str(&ut.name)),
                            arc_core::rt::message_format::FmtArg::Long(e1.team().data().count_type(u) as i64),
                            arc_core::rt::message_format::FmtArg::Str(if ut.use_unit_cap.get() { crate::entities::units_class::Units::get_string_cap(e1.team()) } else { "∞".to_string() }),
                        ],
                    )
                }
            }),
            Rc::new(|| crate::graphics::pal::Pal::power),
            Rc::new(move || match u2(&e2) {
                None => 0.0,
                Some(u) => {
                    let ut = (u as &dyn ContentT).find_class::<crate::type_::unit_type::UnitType>().expect("UnitType");
                    if ut.use_unit_cap.get() { e2.team().data().count_type(u) as f32 / crate::entities::units_class::Units::get_cap(e2.team()) as f32 } else { 1.0 }
                }
            }),
        ))
    })
}

/// Identity of two regions (`==` in Java): the same atlas region, or the same texture window for plain regions.
fn same_region(a: &TextureRegion, b: &TextureRegion) -> bool {
    match (&a.atlas, &b.atlas) {
        (Some(x), Some(y)) => Rc::ptr_eq(x, y),
        (None, None) => {
            let same_tex = match (&a.texture, &b.texture) {
                (Some(x), Some(y)) => Rc::ptr_eq(x, y),
                (None, None) => true,
                _ => false,
            };
            same_tex && a.u == b.u && a.v == b.v && a.u2 == b.u2 && a.v2 == b.v2
        }
        _ => false,
    }
}

impl Senseable for Block {
    /// `sense(LAccess sensor)`
    fn sense(&self, sensor: LAccess) -> f64 {
        match sensor {
            LAccess::color => self.map_color.get().to_double_bits(),
            LAccess::health | LAccess::maxHealth => self.health.get() as f64,
            LAccess::armor => self.armor.get() as f64,
            LAccess::solid => self.solid.get() as i32 as f64,
            LAccess::size => self.size.get() as f64,
            LAccess::itemCapacity => self.item_capacity.get() as f64,
            LAccess::liquidCapacity => self.liquid_capacity.get() as f64,
            LAccess::powerCapacity => self.cons_power.get().map(|c| c.power_part()).filter(|c| c.buffered.get()).map_or(0.0, |c| c.capacity.get() as f64),
            LAccess::id => self.get_logic_id() as f64,
            // (`MemoryBlock.sense`)
            LAccess::memoryCapacity => (self.this() as &dyn ContentT).find_class::<crate::world::blocks::logic::memory_block::MemoryBlock>().map_or(f64::NAN, |m| m.memory_capacity.get() as f64),
            _ => f64::NAN,
        }
    }

    /// `sense(Content content)`
    fn sense_content(&self, content: &'static dyn ContentT) -> f64 {
        let Some(item) = content.find_class::<Item>() else { return f64::NAN };
        let rules = &Vars::state().rules;
        if rules.infinite_resources {
            return 0.0;
        }
        self.requirements.borrow().iter().find(|r| std::ptr::eq(r.item, item)).map_or(0.0, |r| arc_core::rt::java::math_round_f(r.amount as f32 * rules.build_cost_multiplier) as f64)
    }

    /// `senseObject(LAccess sensor)`
    fn sense_object(&self, sensor: LAccess) -> Sensed {
        if sensor == LAccess::name { Sensed::Value(Some(LObj::Str(self.name.as_str().into()))) } else { Sensed::NoSensed }
    }
}
