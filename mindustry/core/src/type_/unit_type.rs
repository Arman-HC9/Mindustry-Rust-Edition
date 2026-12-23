// port of: Mindustry-160.8/core/src/mindustry/type/UnitType.java

//! Port notes: unit types have subclasses (ErekirUnitType, TankUnitType...), so they are referenced as
//! `&'static dyn UnitTypeT` (the outer object, kept in `self_unit_type` by the constructor).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::vars::Vars;
use crate::world::meta::env::Env;
use arc_core::struct_::object_set::ObjectSet;

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableExt, UnlockableT};
use crate::logic::l_access::LAccess;
use crate::logic::l_var::LObj;
use crate::logic::senseable::{Senseable, Sensed};
use crate::ai::unit_command::UnitCommand;
use crate::ai::unit_stance::UnitStance;
use crate::content::status_effects::StatusEffects;
use crate::entities::abilities::ability::AbilityT;
use arc_core::math::mathf::Mathf;
use arc_core::math::mathf::{java_fmax, java_fmin};
use crate::gen_::entity_mapping::{EntityMapping, EntityProv};
use crate::type_::item::Item;
use crate::type_::status_effect::StatusEffect;
use crate::type_::weapon::WeaponT;
#[allow(unused_imports)]
use arc_core::math::geom::vector::Vector;

/// A `UnitType` of any class.
pub trait UnitTypeT: UnlockableT {
    /// The `UnitType` part.
    fn unit_type(&self) -> &UnitType;
}

impl std::ops::Deref for dyn UnitTypeT {
    type Target = UnitType;

    fn deref(&self) -> &UnitType {
        self.unit_type()
    }
}

/// Implements [`UnitTypeT`] for `UnitType` and its subclasses.
#[macro_export]
macro_rules! impl_unit_type {
    ($ty:ty) => {
        impl $crate::type_::unit_type::UnitTypeT for $ty {
            fn unit_type(&self) -> &$crate::type_::unit_type::UnitType {
                (self as &dyn $crate::ctype::content::ContentT).find_class::<$crate::type_::unit_type::UnitType>().unwrap()
            }
        }
    };
}

/// `UnitType`
pub struct UnitType {
    pub unlockable: UnlockableContent,
    /// Environmental flags that are *all* required for this unit to function. 0 = any environment
    pub env_required: Cell<i32>,
    /// The environment flags that this unit can function in. If the env matches any of these, it will be enabled.
    pub env_enabled: Cell<i32>,
    /// The environment flags that this unit *cannot* function in. If the env matches any of these, it will explode or be disabled.
    pub env_disabled: Cell<i32>,
    /// movement speed (world units/t)
    pub speed: Cell<f32>,
    /// multiplier for speed when boosting
    pub boost_multiplier: Cell<f32>,
    /// how affected this unit is by terrain
    pub floor_multiplier: Cell<f32>,
    /// body rotation speed in degrees/t
    pub rotate_speed: Cell<f32>,
    /// mech base rotation speed in degrees/t
    pub base_rotate_speed: Cell<f32>,
    /// movement drag as fraction
    pub drag: Cell<f32>,
    /// acceleration as fraction of speed
    pub accel: Cell<f32>,
    /// size of one side of the hitbox square
    pub hit_size: Cell<f32>,
    /// shake on unit death
    pub death_shake: Cell<f32>,
    /// shake on each step for leg/mech units
    pub step_shake: Cell<f32>,
    /// ripple / dust size for legged units
    pub ripple_scale: Cell<f32>,
    /// boosting rise speed as fraction
    pub rise_speed: Cell<f32>,
    /// boosting descent speed as fraction
    pub descent_speed: Cell<f32>,
    /// how fast this unit falls upon death
    pub fall_speed: Cell<f32>,
    /// how many ticks it takes this missile to accelerate to full speed
    pub missile_accel_time: Cell<f32>,
    /// raw health amount
    pub health: Cell<f32>,
    /// incoming damage is reduced by this amount
    pub armor: Cell<f32>,
    /// minimum range of any weapon; used for approaching targets. can be overridden by setting a value > 0.
    pub range: Cell<f32>,
    /// maximum range of any weapon
    pub max_range: Cell<f32>,
    /// range at which this unit can mine ores
    pub mine_range: Cell<f32>,
    /// range at which this unit can build
    pub build_range: Cell<f32>,
    /// radius for circleTarget, if true
    pub circle_target_radius: Cell<f32>,
    /// multiplier for damage this (flying) unit deals when crashing on enemy things
    pub crash_damage_multiplier: Cell<f32>,
    /// multiplier for health that this flying unit has for its wreck, based on its max health.
    pub wreck_health_multiplier: Cell<f32>,
    /// a VERY ROUGH estimate of unit DPS; initialized in init()
    pub dps_estimate: Cell<f32>,
    /// graphics clipping size; <0 to calculate automatically
    pub clip_size: Cell<f32>,
    /// multiplier for how slowly this unit drowns - higher numbers, slower drowning.
    pub drown_time_multiplier: Cell<f32>,
    /// fractional movement speed penalty for this unit when it is moving in the opposite direction that it is facing
    pub strafe_penalty: Cell<f32>,
    /// multiplier for cost of research in tech tree
    pub research_cost_multiplier: Cell<f32>,
    /// multiplier for knockback this unit receives
    pub knockback_multiplier: Cell<f32>,
    /// for ground units, the layer upon which this unit is drawn
    pub ground_layer: Cell<f32>,
    /// For units that fly, the layer upon which this unit is drawn. If no value is set, defaults to Layer.flyingUnitLow or Layer.flyingUnit depending on lowAltitude
    pub flying_layer: Cell<f32>,
    /// Payload capacity of this unit in world units^2
    pub payload_capacity: Cell<f32>,
    /// building speed multiplier; <0 to disable.
    pub build_speed: Cell<f32>,
    /// Minimum distance from this unit that weapons can target. Prevents units from firing "inside" the unit.
    pub aim_dst: Cell<f32>,
    /// Visual offset of the build beam from the front.
    pub build_beam_offset: Cell<f32>,
    /// Visual offset of the mining beam from the front. Defaults to half the hitsize.
    pub mine_beam_offset: Cell<f32>,
    /// WIP: Units of low priority will always be ignored in favor of those with higher priority, regardless of distance.
    pub target_priority: Cell<f32>,
    /// Elevation of shadow drawn under this (ground) unit. Visual only.
    pub shadow_elevation: Cell<f32>,
    /// Scale for length of shadow drawn under this unit. Does nothing if this unit has no shadow.
    pub shadow_elevation_scl: Cell<f32>,
    /// backwards engine offset from center of unit
    pub engine_offset: Cell<f32>,
    /// main engine radius
    pub engine_size: Cell<f32>,
    /// layer of all engines (<0 for default)
    pub engine_layer: Cell<f32>,
    /// visual backwards offset of items on unit
    pub item_offset_y: Cell<f32>,
    /// radius of light emitted, <0 for default
    pub light_radius: Cell<f32>,
    /// light color opacity
    pub light_opacity: Cell<f32>,
    /// scale of soft shadow - its size is calculated based off of region size
    pub soft_shadow_scl: Cell<f32>,
    /// fog view radius in tiles. <0 for automatic radius.
    pub fog_radius: Cell<f32>,
    /// horizontal offset of wave trail in naval units
    pub wave_trail_x: Cell<f32>,
    /// vertical offset of wave trail in naval units
    pub wave_trail_y: Cell<f32>,
    /// width of all trails (including naval ones)
    pub trail_scl: Cell<f32>,
    /// if true, this unit counts as an enemy in the wave counter (usually false for support-only units)
    pub is_enemy: Cell<bool>,
    /// if true, the unit is always at elevation 1
    pub flying: Cell<bool>,
    /// whether this flying unit should wobble around
    pub wobble: Cell<bool>,
    /// whether this unit tries to attack air units
    pub target_air: Cell<bool>,
    /// whether this unit tries to attack ground units
    pub target_ground: Cell<bool>,
    /// if true, this unit will attempt to face its target when shooting/aiming at it
    pub face_target: Cell<bool>,
    /// AI flag: if true, this flying unit circles around its target like a bomber
    pub circle_target: Cell<bool>,
    /// AI flag: if true, this unit will drop bombs under itself even when it is not next to its 'real' target. used for carpet bombers
    pub auto_drop_bombs: Cell<bool>,
    /// For the mobile version only: If false, this unit will not auto-target buildings to attach when a player controls it.
    pub target_buildings_mobile: Cell<bool>,
    /// if true, this unit can boost into the air if a player/processors controls it
    pub can_boost: Cell<bool>,
    /// if true, this unit will always boost when using builder AI
    pub boost_when_building: Cell<bool>,
    /// if true, this unit will always boost when using miner AI
    pub boost_when_mining: Cell<bool>,
    /// if false, logic processors cannot control this unit
    pub logic_controllable: Cell<bool>,
    /// if false, players cannot control this unit
    pub player_controllable: Cell<bool>,
    /// If true, the unit can be selected with the global selection hotkey (shift+g).
    pub control_select_global: Cell<bool>,
    /// if false, this unit cannot be moved into payloads
    pub allowed_in_payloads: Cell<bool>,
    /// if false, this unit cannot be hit by bullets or explosions
    pub hittable: Cell<bool>,
    /// if false, this unit does not take damage and cannot be kill() / destroy()-ed.
    pub killable: Cell<bool>,
    /// if false, this unit is not targeted by anything.
    pub targetable: Cell<bool>,
    /// if true, this unit can be hit/targeted when it has payloads (assuming hittable/targetable is false)
    pub vulnerable_with_payloads: Cell<bool>,
    /// if true, this payload unit can pick up units
    pub pickup_units: Cell<bool>,
    /// if false, this unit does not physically collide with others.
    pub physics: Cell<bool>,
    /// if true, this ground unit will drown in deep liquids.
    pub can_drown: Cell<bool>,
    /// if false, this unit ignores the unit cap and can be spawned infinitely
    pub use_unit_cap: Cell<bool>,
    /// if true, this core unit will "dock" to other units, making it re-appear when "undocking".
    pub core_unit_dock: Cell<bool>,
    /// if false, no falling "corpse" is created when this unit dies.
    pub create_wreck: Cell<bool>,
    /// if false, no scorch marks are created when this unit dies
    pub create_scorch: Cell<bool>,
    /// if true, this unit will be drawn under effects/bullets; this is a visual change only.
    pub low_altitude: Cell<bool>,
    /// if true, this unit will look at whatever it is building
    pub rotate_to_building: Cell<bool>,
    /// if true and this is a legged unit, this unit can walk over blocks.
    pub allow_leg_step: Cell<bool>,
    /// for legged units, setting this to false forces it to be on the ground physics layer.
    pub leg_physics_layer: Cell<bool>,
    /// if true, this unit will not be affected by the floor under it.
    pub hovering: Cell<bool>,
    /// if true, this unit can move in any direction regardless of rotation. if false, this unit can only move in the direction it is facing.
    pub omni_movement: Cell<bool>,
    /// if true, the unit faces its moving direction before actually moving.
    pub rotate_move_first: Cell<bool>,
    /// if true, this unit flashes when being healed
    pub heal_flash: Cell<bool>,
    /// whether the unit can heal blocks. Initialized in init()
    pub can_heal: Cell<bool>,
    /// if true, all weapons will attack the same target.
    pub single_target: Cell<bool>,
    /// if true, this unit will be able to have multiple targets, even if it only has one mirrored weapon.
    pub force_multi_target: Cell<bool>,
    /// if false, this unit has no weapons that can attack.
    pub can_attack: Cell<bool>,
    /// if true, this unit won't show up in the database or various other UIs.
    pub hidden: Cell<bool>,
    /// if true, this unit is for internal use only and does not have a sprite generated.
    pub internal: Cell<bool>,
    /// For certain units, generating sprites is still necessary, despite being internal.
    pub internal_generate_sprites: Cell<bool>,
    /// If false, this unit is not pushed away from map edges.
    pub bounded: Cell<bool>,
    /// if true, this unit is detected as naval - do NOT assign this manually! Initialized in init()
    pub naval: Cell<bool>,
    /// if false, RTS AI controlled units do not automatically attack things while moving.
    pub auto_find_target: Cell<bool>,
    /// If false, 'under' blocks like conveyors are not targeted.
    pub target_under_blocks: Cell<bool>,
    /// if true, this unit will always shoot while moving regardless of slowdown
    pub always_shoot_when_moving: Cell<bool>,
    /// whether this unit has a hover tooltip
    pub hoverable: Cell<bool>,
    /// if true, this modded unit always has a -outline region generated for its base. Normally, outlines are ignored if there are no top = false weapons.
    pub always_create_outline: Cell<bool>,
    /// for vanilla content only - if false, skips the full icon generation step.
    pub generate_full_icon: Cell<bool>,
    /// if true, this unit has a square shadow.
    pub square_shape: Cell<bool>,
    /// if true, this unit will draw its building beam towards blocks.
    pub draw_build_beam: Cell<bool>,
    /// if true, this unit will draw its mining beam towards blocks
    pub draw_mine_beam: Cell<bool>,
    /// if false, the team indicator/cell is not drawn.
    pub draw_cell: Cell<bool>,
    /// if false, carried items are not drawn.
    pub draw_items: Cell<bool>,
    /// if false, the unit shield (usually seen in waves) is not drawn.
    pub draw_shields: Cell<bool>,
    /// if false, the unit body is not drawn.
    pub draw_body: Cell<bool>,
    /// `drawBody(Unit unit)` overridden by an anonymous subclass (`UnitTypes.dummy`)
    pub draw_body_override: RefCell<Option<Rc<dyn Fn(&UnitType, &dyn crate::gen_::Unitc)>>>,
    /// if false, the soft shadow is not drawn.
    pub draw_soft_shadow: Cell<bool>,
    /// if false, the unit is not drawn on the minimap.
    pub draw_minimap: Cell<bool>,
    /// color that this unit flashes when getting healed (if healFlash is true)
    pub heal_color: Cell<Color>,
    /// Color of light that this unit produces when lighting is enabled in the map.
    pub light_color: Cell<Color>,
    /// override for unit shield colour.
    pub shield_color: Cell<Option<Color>>,
    /// sound played when this unit explodes (*not* when it is shot down)
    pub death_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of death sound
    pub death_sound_volume: Cell<f32>,
    /// sound played when the unit wreck is shot down
    pub wreck_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of wreck falling sound
    pub wreck_sound_volume: Cell<f32>,
    /// sound played on loop when this unit is around.
    pub loop_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of loop sound
    pub loop_sound_volume: Cell<f32>,
    /// sound played when this mech/insect unit does a step
    pub step_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of step sound
    pub step_sound_volume: Cell<f32>,
    /// base pitch of step sound
    pub step_sound_pitch: Cell<f32>,
    /// base pitch of step sound
    pub step_sound_pitch_range: Cell<f32>,
    /// sound looped when tank moves
    pub tank_move_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// sound looped when the unit moves; volume depends on velocity
    pub move_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of movement sound
    pub move_sound_volume: Cell<f32>,
    /// pitch of movement sound based on velocity
    pub move_sound_pitch_min: Cell<f32>,
    /// pitch of movement sound based on velocity
    pub move_sound_pitch_max: Cell<f32>,
    /// volume of tank move sfx
    pub tank_move_volume: Cell<f32>,
    /// effect that this unit emits when falling
    pub fall_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// effect created at engine when unit falls.
    pub fall_engine_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// effect created when this unit dies
    pub death_explosion_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// optional effect created when this tank moves
    pub tread_effect: Cell<Option<&'static dyn crate::entities::effect_class::EffectT>>,
    /// if false, the thruster is always displayed at its normal size regardless of elevation
    pub use_engine_elevation: Cell<bool>,
    /// override for all engine colors
    pub engine_color: Cell<Option<Color>>,
    /// color for inner portions of engines
    pub engine_color_inner: Cell<Color>,
    /// length of engine trail (if flying) or wave trail (if naval)
    pub trail_length: Cell<i32>,
    /// override for engine trail color
    pub trail_color: Cell<Option<Color>>,
    /// Cost type ID for flow field/enemy AI pathfinding.
    pub flowfield_path_type: Cell<i32>,
    /// ID for path cost, to be used in the control path finder. This is the value that actually matters; do not assign manually. Set in init().
    /// `pathCost` (`ControlPathfinder.PathCost`), set by `initPathType`
    pub path_cost: RefCell<Option<crate::ai::pathfinder::PathCost>>,
    pub path_cost_id: Cell<i32>,
    /// A value of false is used to hide command changing UI in unit factories.
    pub allow_change_commands: Cell<bool>,
    /// color for outline generated around sprites
    pub outline_color: Cell<Color>,
    /// thickness for sprite outline
    pub outline_radius: Cell<i32>,
    /// if false, no sprite outlines are generated
    pub outlines: Cell<bool>,
    /// amount of items this unit can carry; <0 to determine based on hitSize.
    pub item_capacity: Cell<i32>,
    pub ammo_capacity: Cell<i32>,
    /// max hardness of ore that this unit can mine (<0 to disable)
    pub mine_tier: Cell<i32>,
    /// mining speed in weird arbitrary units
    pub mine_speed: Cell<f32>,
    /// whether this unit can mine ores from floors/walls, respectively
    pub mine_walls: Cell<bool>,
    /// whether this unit can mine ores from floors/walls, respectively
    pub mine_floor: Cell<bool>,
    /// if true, harder materials will take longer to mine
    pub mine_hardness_scaling: Cell<bool>,
    /// continuous sound emitted when mining.
    pub mine_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of mining sound.
    pub mine_sound_volume: Cell<f32>,
    /// number of legs this unit has (must have the correct type to function!)
    pub leg_count: Cell<i32>,
    /// size of groups in which legs move. for example, insects (6 legs) usually move legs in groups of 3.
    pub leg_group_size: Cell<i32>,
    /// total length of a leg (both segments)
    pub leg_length: Cell<f32>,
    /// how fast individual legs move towards their destination (non-linear)
    pub leg_speed: Cell<f32>,
    /// scale for how far in front (relative to unit velocity) legs try to place themselves; if legs lag behind a unit, increase this number
    pub leg_forward_scl: Cell<f32>,
    /// leg offset from the center of the unit
    pub leg_base_offset: Cell<f32>,
    /// scaling for space between leg movements
    pub leg_move_space: Cell<f32>,
    /// for legs without "joints", this is how much the second leg sprite is moved "back" by, so it covers the joint region (it's hard to explain without an image)
    pub leg_extension: Cell<f32>,
    /// Higher values of this field make groups of legs move less in-sync with each other.
    pub leg_pair_offset: Cell<f32>,
    /// scaling for how far away legs *try* to be from the body (not their actual length); e.g. if set to 0.5, legs will appear somewhat folded
    pub leg_length_scl: Cell<f32>,
    /// if legStraightness > 0, this is the scale for how far away legs are from the body horizontally
    pub leg_straight_length: Cell<f32>,
    /// maximum length of an individual leg as fraction of real length
    pub leg_max_length: Cell<f32>,
    /// minimum length of an individual leg as fraction of real length
    pub leg_min_length: Cell<f32>,
    /// splash damage dealt when a leg touches the ground
    pub leg_splash_damage: Cell<f32>,
    /// splash damage radius of legs
    pub leg_splash_range: Cell<f32>,
    /// how straight the leg base/origin is (0 = circular, 1 = line)
    pub base_leg_straightness: Cell<f32>,
    /// how straight the leg outward angles are (0 = circular, 1 = horizontal line)
    pub leg_straightness: Cell<f32>,
    /// If true, the base (further away) leg region is drawn under instead of over.
    pub leg_base_under: Cell<bool>,
    /// If true, legs are locked to the base of the unit instead of being on an implicit rotating "mount".
    pub lock_leg_base: Cell<bool>,
    /// If true, legs always try to move around even when the unit is not moving (leads to more natural behavior)
    pub leg_continuous_move: Cell<bool>,
    /// TODO neither of these appear to do much
    pub flip_back_legs: Cell<bool>,
    /// TODO neither of these appear to do much
    pub flip_leg_side: Cell<bool>,
    /// Whether to emit a splashing noise in water.
    pub emit_walk_sound: Cell<bool>,
    /// Whether to emit a splashing effect in water (fasle implies emitWalkSound false).
    pub emit_walk_effect: Cell<bool>,
    /// screen shake amount for when this mech lands after boosting
    pub mech_land_shake: Cell<f32>,
    /// parameters for mech swaying animation
    pub mech_side_sway: Cell<f32>,
    /// parameters for mech swaying animation
    pub mech_front_sway: Cell<f32>,
    /// parameters for mech swaying animation
    pub mech_stride: Cell<f32>,
    /// whether particles are created when this mech takes a step
    pub mech_step_particles: Cell<bool>,
    /// color that legs change to when moving, to simulate depth
    pub mech_leg_color: Cell<Color>,
    /// number of frames of movement in a tread
    pub tread_frames: Cell<i32>,
    /// how much of a top part of a tread sprite is "cut off" relative to the pattern; this is corrected for
    pub tread_pull_offset: Cell<i32>,
    /// if true, 'fragile' blocks will instantly be crushed in a 1x1 area around the tank
    pub crush_fragile: Cell<bool>,
    /// number of independent segments
    pub segments: Cell<i32>,
    /// TODO wave support - for multi-unit segmented units, this is the number of independent units that are spawned
    pub segment_units: Cell<i32>,
    /// unit spawned in segments; if null, the same unit is used
    pub segment_unit: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
    /// unit spawned at the end; if null, the segment unit is used
    pub segment_end_unit: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
    /// true - parent segments are on higher layers; false - parent segments are on lower layers than head
    pub segment_layer_order: Cell<bool>,
    /// magnitude of sine offset between segments
    pub segment_mag: Cell<f32>,
    /// scale of sine offset between segments
    pub segment_scl: Cell<f32>,
    /// index multiplier of sine offset between segments
    pub segment_phase: Cell<f32>,
    /// how fast each segment moves towards the next one
    pub segment_rot_speed: Cell<f32>,
    /// maximum difference between segment angles
    pub segment_max_rot: Cell<f32>,
    /// spacing between separate unit segments (only used for multi-unit worms)
    pub segment_spacing: Cell<f32>,
    /// rotation between segments is clamped to this range
    pub segment_rotation_range: Cell<f32>,
    /// speed multiplier this unit will have when crawlSlowdownFrac is met.
    pub crawl_slowdown: Cell<f32>,
    /// damage dealt to blocks under this tank/crawler every frame.
    pub crush_damage: Cell<f32>,
    /// the fraction of solids under this block necessary for it to reach crawlSlowdown.
    pub crawl_slowdown_frac: Cell<f32>,
    /// lifetime of this missile.
    pub lifetime: Cell<f32>,
    /// ticks that must pass before this missile starts homing.
    pub homing_delay: Cell<f32>,
    pub base_region: RefCell<TextureRegion>,
    pub leg_region: RefCell<TextureRegion>,
    pub region: RefCell<TextureRegion>,
    pub preview_region: RefCell<TextureRegion>,
    pub shadow_region: RefCell<TextureRegion>,
    pub cell_region: RefCell<TextureRegion>,
    pub item_circle_region: RefCell<TextureRegion>,
    pub soft_shadow_region: RefCell<TextureRegion>,
    pub joint_region: RefCell<TextureRegion>,
    pub foot_region: RefCell<TextureRegion>,
    pub leg_base_region: RefCell<TextureRegion>,
    pub base_joint_region: RefCell<TextureRegion>,
    pub outline_region: RefCell<TextureRegion>,
    pub tread_region: RefCell<TextureRegion>,
    pub mine_laser_region: RefCell<TextureRegion>,
    pub mine_laser_end_region: RefCell<TextureRegion>,
    pub build_time: Cell<f32>,
    /// `constructor`: creates the units of this type (`Prov<? extends Unit>`)
    pub constructor: Cell<Option<EntityProv>>,
    /// A sample of the unit that this type creates. Do not modify!
    pub sample: RefCell<Option<Rc<dyn crate::gen_::Unitc>>>,
    pub abilities: RefCell<Vec<&'static dyn AbilityT>>,
    pub weapons: RefCell<Vec<&'static dyn WeaponT>>,
    pub immunities: RefCell<ObjectSet<&'static StatusEffect>>,
    pub mine_items: RefCell<Vec<&'static Item>>,
    /// the outer object (`this`)
    pub self_unit_type: Cell<Option<&'static dyn UnitTypeT>>,
    pub parts: RefCell<Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>>,
    /// Commands available to this unit through RTS controls. An empty array means commands will be assigned based on unit capabilities in init().
    pub commands: RefCell<Vec<&'static crate::ai::unit_command::UnitCommand>>,
    /// Command to assign to this unit upon creation. Null indicates the first command in the array.
    pub default_command: Cell<Option<&'static crate::ai::unit_command::UnitCommand>>,
    /// Stances this unit can have.  An empty array means stances will be assigned based on unit capabilities in init().
    pub stances: RefCell<Vec<&'static crate::ai::unit_stance::UnitStance>>,
    /// The default AI controller to assign on creation. Uses GroundAI/FlyingAI by default.
    pub ai_controller: RefCell<Rc<dyn Fn(&dyn UnitTypeT) -> Rc<dyn crate::entities::units::unit_controller::UnitController>>>,
    /// Function that initializes this unit's controller.
    pub controller: RefCell<Rc<dyn Fn(&dyn UnitTypeT, &dyn crate::gen_::Unitc) -> Rc<dyn crate::entities::units::unit_controller::UnitController>>>,
    /// AI target flags in priority order (`null` = closest enemy).
    pub target_flags: RefCell<Vec<Option<crate::world::meta::block_flag::BlockFlag>>>,
    pub total_requirements: RefCell<Option<Vec<crate::type_::item_stack::ItemStack>>>,
    pub cached_requirements: RefCell<Option<Vec<crate::type_::item_stack::ItemStack>>>,
    pub first_requirements: RefCell<Option<Option<Vec<crate::type_::item_stack::ItemStack>>>>,
    pub engines: RefCell<Vec<UnitEngine>>,
    pub tread_rects: RefCell<Vec<arc_core::math::geom::rect::Rect>>,
    pub tread_regions: RefCell<Vec<Vec<TextureRegion>>>,
    pub wreck_regions: RefCell<Vec<TextureRegion>>,
    pub segment_regions: RefCell<Vec<TextureRegion>>,
    pub segment_outline_regions: RefCell<Vec<TextureRegion>>,
    pub segment_cell_regions: RefCell<Vec<TextureRegion>>,
    pub xscl: Cell<f32>,
}

impl std::ops::Deref for UnitType {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(UnitType, unlockable, UnitType::VT, unlockable);
crate::impl_unit_type!(UnitType);

impl dyn UnitTypeT {
    /// Adds all available unit stances based on the unit's current state. This can change based on the command of the unit.
    /// `getUnitStances(Unit unit, Seq<UnitStance> out)`
    pub fn get_unit_stances(&self, unit: &dyn crate::gen_::Unitc, out: &mut Vec<&'static UnitStance>) {
        let controller = unit.controller();
        let Some(ai) = controller.controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>() else { return };

        let current = ai.current_command();

        // return mining stances based on present items
        if std::ptr::eq(current, UnitCommand::mine_command()) {
            out.push(UnitStance::mine_auto());
            let indexer = Vars::indexer();
            for item in indexer.get_all_present_ores().iter() {
                if unit.can_mine_item(Some(item))
                    && ((self.mine_floor.get() && indexer.has_ore(item)) || (self.mine_walls.get() && indexer.has_wall_ore(item)))
                {
                    if let Some(item_stance) = crate::ai::item_unit_stance::ItemUnitStance::get_by_item(Some(item)) {
                        out.push(&item_stance.stance);
                    }
                }
            }
        } else {
            for stance in self.stances.borrow().iter() {
                if stance.is_compatible(Some(current)) {
                    out.push(stance);
                }
            }
        }

        // there might be duplicates, but that shouldn't cause issues
        out.extend(current.extra_stances.borrow().iter().copied());
    }

    /// `allowStance(Unit unit, UnitStance stance)`
    pub fn allow_stance(&self, unit: &dyn crate::gen_::Unitc, stance: &'static UnitStance) -> bool {
        if std::ptr::eq(stance, UnitStance::stop()) {
            return true;
        }
        let mut tmp = Vec::new();
        self.get_unit_stances(unit, &mut tmp);
        tmp.iter().any(|s| std::ptr::eq(*s, stance))
    }

    /// `allowCommand(Unit unit, UnitCommand command)`
    pub fn allow_command(&self, _unit: &dyn crate::gen_::Unitc, command: &'static UnitCommand) -> bool {
        self.commands.borrow().iter().any(|c| std::ptr::eq(*c, command))
    }

    /// `estimateDps()`
    pub fn estimate_dps(&self) -> f32 {
        // calculate estimated DPS for one target based on weapons
        if self.dps_estimate.get() < 0.0 {
            let mut sum = 0.0;
            for w in self.weapons.borrow().iter() {
                sum += w.dps();
            }
            self.dps_estimate.set(sum);

            // suicide enemy
            if self.weapons.borrow().iter().any(|w| w.weapon().bullet.get().is_some_and(|b| b.kill_shooter.get())) {
                // scale down DPS to be insignificant
                self.dps_estimate.set(self.dps_estimate.get() / 15.0);
            }
        }

        self.dps_estimate.get()
    }
}

impl UnitType {
    /// `display(Unit unit, Table table)`: the info panel of a hovered unit.
    pub fn display(&self, unit: &Rc<dyn crate::gen_::Unitc>, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::core::Core;
        use arc_core::graphics::color::Color;
        use arc_core::scene::ui::image::Image;
        use arc_core::util::scaling::Scaling;

        let (icon, name, player_name) = (self.ui_icon.borrow().clone(), self.localized_name.borrow().clone(), unit.get_player().and_then(|c| (*c).controller_any().downcast_ref::<crate::gen_::Player>().map(|p| crate::gen_::Playerc::colored_name(p))));
        table
            .table_cons(move |t| {
                t.left();
                if let Some(icon) = &icon {
                    t.add(Image::new_region(icon)).size(Vars::iconMed).scaling(Scaling::fit);
                }
                t.label_wrap(&match &player_name {
                    Some(p) => format!("{p}\n[lightgray]{name}"),
                    None => name.clone(),
                })
                .left()
                .width(190.0)
                .pad_left(5.0);
            })
            .grow_x()
            .left();
        table.row();

        let u = unit.clone();
        let payload_capacity = self.payload_capacity.get();
        table
            .table_cons(move |bars| {
                bars.defaults().grow_x().height(20.0).pad(4.0);

                // TODO overlay shields
                let u2 = u.clone();
                let bar = crate::ui::bar::Bar::new("stat.health", &crate::graphics::pal::Pal::health, Rc::new(move || u2.healthf()));
                bar.blink(&Color::white);
                bars.add(bar).grow_x();
                bars.row();

                let abilities: Vec<Rc<dyn crate::entities::abilities::ability::AbilityT>> = crate::gen_::Unitc::abilities(&*u).clone();
                for ability in abilities {
                    ability.display_bars(&u, bars);
                }

                if payload_capacity > 0.0 {
                    if let Some(payload) = u.as_payloadc() {
                        let _ = payload;
                        let u2 = u.clone();
                        let bar = crate::ui::bar::Bar::new(
                            "stat.payloadcapacity",
                            &crate::graphics::pal::Pal::items,
                            Rc::new(move || u2.as_payloadc().map_or(0.0, |p| p.payload_used()) / payload_capacity),
                        );
                        bars.add(bar).grow_x();
                        bars.row();
                        let count = Rc::new(std::cell::Cell::new(-1.0f32));
                        let u3 = u.clone();
                        bars.table()
                            .update(move |t| {
                                if let Some(p) = u3.as_payloadc() {
                                    if count.get() != p.payload_used() {
                                        crate::entities::comp::payload_comp::PayloadComp::content_info(p, t, 8.0 * 2.0, 270.0);
                                        count.set(p.payload_used());
                                    }
                                }
                            })
                            .grow_x()
                            .left()
                            .height(0.0)
                            .pad(0.0);
                    }
                }
            })
            .grow_x();

        let controller = unit.controller_ref();
        if let Some(ai) = controller.as_ref().and_then(|c| (**c).controller_any().downcast_ref::<crate::ai::types::logic_ai::LogicAI>()) {
            table.row();
            table.add_str(&format!("{} {}", crate::ctype::unlockable_content::UnlockableExt::emoji(crate::content::blocks::Blocks::micro_processor()), Core::bundle().get("units.processorcontrol"))).grow_x().wrap().left();
            let ctrl = ai.controller.borrow().clone();
            if let Some(c) = &ctrl {
                if Core::settings().get_bool("mouseposition") || Core::settings().get_bool("position") {
                    table.row();
                    table.add_str(&format!("[lightgray]({}, {})", c.tile_x(), c.tile_y())).grow_x().wrap().left();
                }
            }
            table.row();
            let u2 = unit.clone();
            table.label(Rc::new(move || format!("{} {}", char::from_u32(crate::gen_::Iconc::settings as u32).unwrap_or(' '), u2.flag() as i64))).color(&Color::lightGray).grow_x().wrap().left();
            if Vars::net().active() {
                if let Some(last) = ctrl.as_ref().and_then(|c| c.last_accessed()) {
                    table.row();
                    table.add_str(&Core::bundle().format("lastaccessed", &[arc_core::rt::message_format::FmtArg::Str(last)])).width(260.0).wrap().left();
                }
            }
        } else if Vars::net().active() {
            if let Some(last) = unit.last_commanded() {
                table.row();
                table.add_str(&Core::bundle().format("lastcommanded", &[arc_core::rt::message_format::FmtArg::Str(last)])).width(260.0).wrap().left();
            }
        }

        table.row();
    }
}

impl UnitType {
    /// `update(Unit unit)`
    pub fn update_unit(_this: &dyn UnitTypeT, _unit: &Rc<dyn crate::gen_::Unitc>) {}

    /// `afterPatch()`
    fn after_patch_unit(c: &dyn crate::ctype::content::ContentT) {
        (UnlockableContent::VT.after_patch)(c);
        let u = c.find_class::<UnitType>().expect("ClassCastException: not a UnitType");
        *u.total_requirements.borrow_mut() = None;
        *u.cached_requirements.borrow_mut() = None;
        *u.first_requirements.borrow_mut() = None;

        // this will technically reset any assigned values, but in vanilla, they're not reassigned anyway
        u.flowfield_path_type.set(-1);
        *u.path_cost.borrow_mut() = None;
        u.path_cost_id.set(-1);
        u.init_path_type();
    }

    pub const VT: ContentVt = ContentVt {
        after_patch: Self::after_patch_unit,
        set_stats: Self::set_stats_vt,

        class_name: "mindustry.type.UnitType",
        get_content_type: |_| ContentType::unit,
        is_hidden: |this| UnitType::of(this).hidden.get(),
        is_banned: |this| UnitType::of(this).is_banned(),
        research_requirements: Self::research_requirements_unit,
        get_dependencies: Self::get_dependencies_unit,
        init: Self::init_unit_type,
        post_init: Self::post_init_unit_type,
        load: Self::load_unit_type,
        create_icons: Self::create_icons_unit,
        ..UnlockableContent::VT
    };

    /// `beforeParse()`
    pub fn before_parse(&self) {
        *self.total_requirements.borrow_mut() = None;
        *self.cached_requirements.borrow_mut() = None;
        *self.first_requirements.borrow_mut() = None;
    }

    /// `createIcons(MultiPacker packer)`
    fn create_icons_unit(this: &dyn ContentT, packer: &mut crate::graphics::multi_packer::MultiPacker) {
        use crate::ctype::unlockable_content::{make_outline, make_outline_named};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::multi_packer::PageType;
        use arc_core::core::Core;
        use arc_core::graphics::pixmap::Pixmap;
        use arc_core::graphics::pixmaps::Pixmaps;

        (UnlockableContent::VT.create_icons)(this, packer);
        let u = Self::of(this);

        let Some(constructor) = u.constructor.get() else {
            panic!("IllegalArgumentException: No constructor set up for unit '{}', add this argument to your units field: `constructor = UnitEntity::create`", u.name)
        };

        let sample = constructor().rc_unitc().expect("ClassCastException: not a Unit");
        *u.sample.borrow_mut() = Some(sample.clone());

        let (color, radius) = (u.outline_color.get(), u.outline_radius.get());

        let mut to_outline: Vec<TextureRegion> = Vec::new();
        u.get_regions_to_outline(&mut to_outline);

        for region in &to_outline {
            let Some(atlas) = &region.atlas else { continue };
            let name = format!("{}-outline", atlas.name);
            if !Core::atlas().has(&name) {
                let mut outlined = Pixmaps::outline_region(&packer.get_region(region), &color, radius);

                Drawf::check_bleed(&mut outlined);

                packer.add_pixmap(PageType::main, &name, &outlined);
                outlined.dispose();
            }
        }

        if u.outlines.get() {
            let mut outline_seq: Vec<TextureRegion> =
                [&u.region, &u.joint_region, &u.foot_region, &u.base_joint_region, &u.leg_region, &u.tread_region].iter().map(|r| r.borrow().clone()).collect();
            if Core::atlas().has(&format!("{}-leg-base", u.name)) {
                outline_seq.push(u.leg_base_region.borrow().clone());
            }

            // note that mods with these regions already outlined will have *two* outlines made, which is... undesirable
            for (i, target) in outline_seq.iter().enumerate() {
                if !target.found() {
                    continue;
                }

                make_outline(PageType::main, packer, target, u.always_create_outline.get() && i == 0, &color, radius, 0);
            }

            if sample.as_crawlc().is_some() {
                let regions = u.segment_regions.borrow().clone();
                for i in 0..u.segments.get() {
                    make_outline_named(packer, &regions[i as usize], &format!("{}-segment-outline{}", u.name, i), &color, radius);
                }
            }

            let mod_name = u.minfo.borrow().mod_.as_ref().map(|m| m.name.clone());
            let weapons: Vec<&'static dyn WeaponT> = u.weapons.borrow().clone();
            for weapon in weapons {
                let w = weapon.weapon();
                let name = w.name.borrow().clone();
                let under = w.parts.borrow().iter().any(|p| p.draw_part().under.get());
                if !name.is_empty() && mod_name.as_ref().is_none_or(|m| name.starts_with(m.as_str())) && (w.top.get() || !packer.is_outlined(&name) || under) {
                    let region = w.region.borrow().clone();
                    make_outline(PageType::main, packer, &region, !w.top.get() || under, &color, radius, 0);
                }
            }
        }

        if sample.as_tankc().is_some() {
            let tread_region = u.tread_region.borrow().clone();
            let pix = packer.get_region(&tread_region);

            let rects = u.tread_rects.borrow().clone();
            for (r, rect) in rects.iter().enumerate() {
                // slice is always 1 pixel wide
                let mut slice = pix.crop_area((rect.x + pix.width as f32 / 2.0) as i32, (rect.y + pix.height as f32 / 2.0) as i32, 1, rect.height as i32);
                for i in 0..u.tread_frames.get() {
                    let pull_offset = u.tread_pull_offset.get();
                    let mut frame = Pixmap::new(slice.width, slice.height);
                    for y in 0..slice.height {
                        let mut idx = y + i;
                        if idx >= slice.height {
                            idx -= slice.height;
                            idx += pull_offset;
                            idx = Mathf::mod_int(idx, slice.height);
                        }

                        frame.set_raw(0, y, slice.get_raw(0, idx));
                    }

                    packer.add_pixmap(PageType::main, &format!("{}-treads{}-{}", u.name, r, i), &frame);
                    frame.dispose();
                }
                slice.dispose();
            }
        }
    }

    /// `postInit()`
    fn post_init_unit_type(this: &dyn ContentT) {
        let u = Self::of(this);
        if u.database_tag.borrow().as_deref().is_none_or(str::is_empty) {
            let tag = if u.flying.get() {
                "unit-air"
            } else if u.naval.get() {
                "unit-naval"
            } else {
                "unit-ground"
            };
            *u.database_tag.borrow_mut() = Some(tag.to_string());
        }

        (UnlockableContent::VT.post_init)(this);
    }

    /// `initPathType()`
    pub fn init_path_type(&self) {
        use crate::ai::pathfinder::{costGround, costHover, costLegs, costNaval, costNone};
        if self.flowfield_path_type.get() == -1 {
            self.flowfield_path_type.set(if self.naval.get() {
                costNaval
            } else if self.allow_leg_step.get() {
                costLegs
            } else if self.flying.get() {
                costNone
            } else if self.hovering.get() {
                costHover
            } else {
                costGround
            });
        }

        if self.path_cost.borrow().is_none() {
            use crate::ai::control_pathfinder::{cost_type, costIdGround, costIdHover, costIdLegs, costIdNaval};
            *self.path_cost.borrow_mut() = Some(cost_type(if self.naval.get() {
                costIdNaval
            } else if self.allow_leg_step.get() {
                costIdLegs
            } else if self.hovering.get() {
                costIdHover
            } else {
                costIdGround
            }));
        }

        let id = crate::ai::control_pathfinder::cost_type_index(self.path_cost.borrow().as_ref().unwrap());
        self.path_cost_id.set(if id == -1 { 0 } else { id });
    }

    /// `init()` (the class table entry): `super.init()` then the body of `UnitType.init()`.
    pub fn init_unit_type(c: &dyn ContentT) {
        (UnlockableContent::VT.init)(c);
        let this = c.find_class::<UnitType>().expect("UnitType");
        let outer: &'static dyn UnitTypeT = this.self_unit_type.get().expect("NullPointerException: UnitType.selfUnitType");

        let Some(constructor) = this.constructor.get() else {
            panic!(
                "IllegalArgumentException: No constructor set up for unit '{}': Assign `constructor = [your unit constructor]`.",
                this.name
            );
        };
        let example = constructor().rc_unitc().expect("ClassCastException: UnitType.constructor did not return a Unitc");

        // `checkEntityMapping`: often modders improperly only set `constructor = ...` without mapping. Try to mitigate that.
        // In most cases, if the constructor is a Vanilla class, things should work just fine.
        if crate::gen_::EntityMapping::map_name(&this.name).is_none() {
            crate::gen_::EntityMapping::name_map_put(&this.name, constructor);
        }

        // Sanity checks; this is an EXTREMELY COMMON pitfall Java modders fall into.
        let class_id = example.class_id();
        let mapped = if (0..256).contains(&class_id) { crate::gen_::EntityMapping::map(class_id) } else { None };
        if mapped.is_none_or(|m| class_id != m().class_id()) {
            panic!(
                "IllegalArgumentException: Invalid class ID for `{0}` detected (found: {1}). Potential fixes:\n- Register with `EntityMapping.register(\"some-unique-name\", {0}::new)` to get an ID, and store it somewhere.\n- Override `{0}#classId()` to return that ID.",
                this.name, class_id
            );
        }

        this.allow_leg_step.set(example.as_legsc().is_some() || example.as_crawlc().is_some());

        // water preset
        if example.as_water_movec().is_some() {
            this.naval.set(true);
            this.can_drown.set(false);
            this.emit_walk_sound.set(false);
            this.omni_movement.set(false);
            this.immunities.borrow_mut().add(StatusEffects::wet());
            if this.shadow_elevation.get() < 0.0 {
                this.shadow_elevation.set(0.11);
            }
        }

        this.init_path_type();

        if this.flying.get() {
            this.env_enabled.set(this.env_enabled.get() | Env::space);
        }

        let hit_size = this.hit_size.get();
        if std::sync::Arc::ptr_eq(&this.death_sound.borrow(), &crate::gen_::Sounds::unset()) {
            *this.death_sound.borrow_mut() = if hit_size < 12.0 {
                crate::gen_::Sounds::unitExplode1()
            } else if hit_size < 22.0 {
                crate::gen_::Sounds::unitExplode2()
            } else {
                crate::gen_::Sounds::unitExplode3()
            };
        }

        if std::sync::Arc::ptr_eq(&this.wreck_sound.borrow(), &crate::gen_::Sounds::unset()) {
            *this.wreck_sound.borrow_mut() = if hit_size >= 22.0 { crate::gen_::Sounds::wreckFallBig() } else { crate::gen_::Sounds::wreckFall() };
        }

        if this.light_radius.get() == -1.0 {
            this.light_radius.set(java_fmax(60.0, hit_size * 2.3));
        }

        if this.flying_layer.get() < 0.0 {
            this.flying_layer.set(if this.low_altitude.get() { crate::graphics::layer::Layer::flyingUnitLow } else { crate::graphics::layer::Layer::flyingUnit });
        }
        this.clip_size.set(java_fmax(this.clip_size.get(), this.light_radius.get() * 1.1));
        let weapons_len = this.weapons.borrow().len();
        this.single_target.set(this.single_target.get() | (weapons_len <= 1 && !this.force_multi_target.get()));

        if this.item_capacity.get() < 0 {
            this.item_capacity.set(Mathf::round_int_step((hit_size * 4.0) as i32, 10).max(10));
        }

        // assume slight range margin
        let margin = 4.0;

        // set up default range
        if this.range.get() < 0.0 {
            this.range.set(f32::MAX);
            for weapon in this.weapons.borrow().iter() {
                if !weapon.use_attack_range.get() {
                    continue;
                }

                this.range.set(java_fmin(this.range.get(), weapon.range() - margin));
                this.max_range.set(java_fmax(this.max_range.get(), weapon.range() - margin));
            }
        }

        if this.max_range.get() < 0.0 {
            this.max_range.set(java_fmax(0.0, this.range.get()));

            for weapon in this.weapons.borrow().iter() {
                if !weapon.use_attack_range.get() {
                    continue;
                }

                this.max_range.set(java_fmax(this.max_range.get(), weapon.range() - margin));
            }
        }

        if this.fog_radius.get() < 0.0 {
            // TODO depend on range?
            this.fog_radius.set(java_fmax(58.0 * 3.0, hit_size * 2.0) / 8.0);
        }

        if !this.weapons.borrow().iter().any(|w| w.use_attack_range.get()) {
            if this.range.get() < 0.0 || this.range.get() == f32::MAX {
                this.range.set(this.mine_range.get());
            }
            if this.max_range.get() < 0.0 || this.max_range.get() == f32::MAX {
                this.max_range.set(this.mine_range.get());
            }
        }

        if this.mech_stride.get() < 0.0 {
            this.mech_stride.set(4.0 + (hit_size - 8.0) / 2.1);
        }

        if this.segment_spacing.get() < 0.0 {
            this.segment_spacing.set(hit_size);
        }

        if this.aim_dst.get() < 0.0 {
            let any_fixed = this.weapons.borrow().iter().any(|w| !w.rotate.get());
            this.aim_dst.set(if any_fixed { hit_size * 2.0 } else { hit_size / 2.0 });
        }

        if this.step_shake.get() < 0.0 {
            this.step_shake.set(Mathf::round((hit_size - 11.0) / 9.0) as f32);
            this.mech_step_particles.set(hit_size > 15.0);
        }

        if this.engine_size.get() > 0.0 {
            this.engines.borrow_mut().push(UnitEngine::new(0.0, -this.engine_offset.get(), this.engine_size.get(), -90.0));
        }
        if this.tread_effect.get().is_none() {
            let hs = this.hit_size.get();
            let eff = crate::entities::effect_class::Effect::new(50.0, move |e: &mut crate::entities::effect_class::EffectContainer| {
                use arc_core::graphics::g2d::{draw::Draw, fill::Fill};
                use arc_core::math::scaled::Scaled;
                use crate::content::fx::Fx;
                let mut c = e.color;
                c.mul_f(1.5);
                Draw::color_c(&c);
                Fx::rand().set_seed(e.id as i64);
                for _ in 0..3 {
                    let a = e.rotation + Fx::rand().range(40.0);
                    let l = Fx::rand().random(6.0 * e.finpow());
                    Fx::v().trns(a, l);
                    let ox = Fx::rand().range(4.0);
                    let oy = Fx::rand().range(4.0);
                    let r = Fx::rand().random_range(0.8, 1.1);
                    Fill::circle(e.x + Fx::v().x + ox, e.y + Fx::v().y + oy, java_fmin(e.fout(), e.fin() * e.lifetime / 8.0) * hs / 28.0 * 3.0 * r + 0.3);
                }
            });
            eff.layer(crate::graphics::layer::Layer::debris);
            this.tread_effect.set(Some(eff.this()));
        }

        if this.mine_beam_offset.get() == f32::NEG_INFINITY {
            this.mine_beam_offset.set(hit_size / 2.0);
        }

        let abilities: Vec<&'static dyn AbilityT> = this.abilities.borrow().clone();
        for ab in abilities {
            ab.init(outer);
        }

        // add mirrored weapon variants
        let mut mapped: Vec<&'static dyn WeaponT> = Vec::new();
        let originals: Vec<&'static dyn WeaponT> = this.weapons.borrow().clone();
        for w in originals {
            if w.recoil_time.get() < 0.0 {
                w.recoil_time.set(w.reload.get());
            }
            mapped.push(w);

            // mirrors are copies with X values negated
            if w.mirror.get() {
                let copy = w.copy();
                copy.flip();
                mapped.push(copy);

                // since there are now two weapons, the reload and recoil time must be doubled
                w.recoil_time.set(w.recoil_time.get() * 2.0);
                copy.recoil_time.set(copy.recoil_time.get() * 2.0);
                w.reload.set(w.reload.get() * 2.0);
                copy.reload.set(copy.reload.get() * 2.0);

                w.other_side.set(mapped.len() as i32 - 1);
                copy.other_side.set(mapped.len() as i32 - 2);
            }
        }
        *this.weapons.borrow_mut() = mapped;

        for w in this.weapons.borrow().iter() {
            w.init();
        }

        this.can_heal.set(this.weapons.borrow().iter().any(|w| w.bullet.get().is_some_and(|b| b.heals())));

        this.can_attack.set(this.weapons.borrow().iter().any(|w| !w.no_attack.get()));

        // assign default commands.
        if this.commands.borrow().is_empty() {
            let mut commands = this.commands.borrow_mut();
            commands.push(UnitCommand::move_command());

            if this.allowed_in_payloads.get() {
                commands.push(UnitCommand::enter_payload_command());
            }

            if this.can_boost.get() {
                if this.build_speed.get() > 0.0 {
                    commands.push(UnitCommand::rebuild_command());
                    commands.push(UnitCommand::assist_command());
                }
                if this.mine_tier.get() > 0 {
                    commands.push(UnitCommand::mine_command());
                }
            }

            // healing, mining and building is only supported for flying units; pathfinding to ambiguously reachable locations is hard.
            if this.flying.get() {
                if this.can_heal.get() {
                    commands.push(UnitCommand::repair_command());
                }

                if this.build_speed.get() > 0.0 {
                    commands.push(UnitCommand::rebuild_command());
                    commands.push(UnitCommand::assist_command());
                }

                if this.mine_tier.get() > 0 {
                    commands.push(UnitCommand::mine_command());
                }
                if example.as_payloadc().is_some() {
                    commands.push(UnitCommand::load_units_command());
                    commands.push(UnitCommand::load_blocks_command());
                    commands.push(UnitCommand::unload_payload_command());
                    commands.push(UnitCommand::loop_payload_command());
                }
            }
        }

        if this.default_command.get().is_none() && !this.commands.borrow().is_empty() {
            this.default_command.set(Some(this.commands.borrow()[0]));
        }

        if this.stances.borrow().is_empty() {
            let mut stances = this.stances.borrow_mut();
            if this.can_attack.get() {
                stances.push(UnitStance::stop());
                stances.push(UnitStance::hold_fire());
                stances.push(UnitStance::pursue_target());
                stances.push(UnitStance::patrol());
                if !this.flying.get() {
                    stances.push(UnitStance::ram());
                }
                if this.can_boost.get() {
                    stances.push(UnitStance::boost());
                }
            } else {
                stances.push(UnitStance::stop());
                stances.push(UnitStance::patrol());
            }
        }

        outer.estimate_dps();

        // only do this after everything else was initialized
        *outer.sample.borrow_mut() = outer.constructor.get().and_then(|c| c().rc_unitc());
    }

    /// The fields and the constructor body of `UnitType(String name)` (before the outer object exists).
    pub fn new_part(name: &str) -> UnitType {
        let this = UnitType {
            unlockable: UnlockableContent::new_part(name),
            env_required: Cell::new(0),
            env_enabled: Cell::new(Env::terrestrial),
            env_disabled: Cell::new(Env::scorching),
            speed: Cell::new(1.1),
            boost_multiplier: Cell::new(1.0),
            floor_multiplier: Cell::new(1.0),
            rotate_speed: Cell::new(5.0),
            base_rotate_speed: Cell::new(5.0),
            drag: Cell::new(0.3),
            accel: Cell::new(0.5),
            hit_size: Cell::new(6.0),
            death_shake: Cell::new(-1.0),
            step_shake: Cell::new(-1.0),
            ripple_scale: Cell::new(1.0),
            rise_speed: Cell::new(0.08),
            descent_speed: Cell::new(0.08),
            fall_speed: Cell::new(0.018),
            missile_accel_time: Cell::new(0.0),
            health: Cell::new(200.0),
            armor: Cell::new(0.0),
            range: Cell::new(-1.0),
            max_range: Cell::new(-1.0),
            mine_range: Cell::new(70.0),
            build_range: Cell::new(Vars::buildingRange),
            circle_target_radius: Cell::new(80.0),
            crash_damage_multiplier: Cell::new(1.0),
            wreck_health_multiplier: Cell::new(0.25),
            dps_estimate: Cell::new(-1.0),
            clip_size: Cell::new(-1.0),
            drown_time_multiplier: Cell::new(1.0),
            strafe_penalty: Cell::new(0.5),
            research_cost_multiplier: Cell::new(50.0),
            knockback_multiplier: Cell::new(1.0),
            ground_layer: Cell::new(crate::graphics::layer::Layer::groundUnit),
            flying_layer: Cell::new(-1.0),
            payload_capacity: Cell::new(8.0),
            build_speed: Cell::new(-1.0),
            aim_dst: Cell::new(-1.0),
            build_beam_offset: Cell::new(3.8),
            mine_beam_offset: Cell::new(f32::NEG_INFINITY),
            target_priority: Cell::new(0.0),
            shadow_elevation: Cell::new(-1.0),
            shadow_elevation_scl: Cell::new(1.0),
            engine_offset: Cell::new(5.0),
            engine_size: Cell::new(2.5),
            engine_layer: Cell::new(-1.0),
            item_offset_y: Cell::new(3.0),
            light_radius: Cell::new(-1.0),
            light_opacity: Cell::new(0.6),
            soft_shadow_scl: Cell::new(1.0),
            fog_radius: Cell::new(-1.0),
            wave_trail_x: Cell::new(4.0),
            wave_trail_y: Cell::new(-3.0),
            trail_scl: Cell::new(1.0),
            is_enemy: Cell::new(true),
            flying: Cell::new(false),
            wobble: Cell::new(true),
            target_air: Cell::new(true),
            target_ground: Cell::new(true),
            face_target: Cell::new(true),
            circle_target: Cell::new(false),
            auto_drop_bombs: Cell::new(false),
            target_buildings_mobile: Cell::new(true),
            can_boost: Cell::new(false),
            boost_when_building: Cell::new(true),
            boost_when_mining: Cell::new(true),
            logic_controllable: Cell::new(true),
            player_controllable: Cell::new(true),
            control_select_global: Cell::new(true),
            allowed_in_payloads: Cell::new(true),
            hittable: Cell::new(true),
            killable: Cell::new(true),
            targetable: Cell::new(true),
            vulnerable_with_payloads: Cell::new(false),
            pickup_units: Cell::new(true),
            physics: Cell::new(true),
            can_drown: Cell::new(true),
            use_unit_cap: Cell::new(true),
            core_unit_dock: Cell::new(false),
            create_wreck: Cell::new(true),
            create_scorch: Cell::new(true),
            low_altitude: Cell::new(false),
            rotate_to_building: Cell::new(true),
            allow_leg_step: Cell::new(false),
            leg_physics_layer: Cell::new(true),
            hovering: Cell::new(false),
            omni_movement: Cell::new(true),
            rotate_move_first: Cell::new(false),
            heal_flash: Cell::new(true),
            can_heal: Cell::new(false),
            single_target: Cell::new(false),
            force_multi_target: Cell::new(false),
            can_attack: Cell::new(true),
            hidden: Cell::new(false),
            internal: Cell::new(false),
            internal_generate_sprites: Cell::new(false),
            bounded: Cell::new(true),
            naval: Cell::new(false),
            auto_find_target: Cell::new(true),
            target_under_blocks: Cell::new(true),
            always_shoot_when_moving: Cell::new(false),
            hoverable: Cell::new(true),
            always_create_outline: Cell::new(false),
            generate_full_icon: Cell::new(true),
            square_shape: Cell::new(false),
            draw_build_beam: Cell::new(true),
            draw_mine_beam: Cell::new(true),
            draw_cell: Cell::new(true),
            draw_items: Cell::new(true),
            draw_shields: Cell::new(true),
            draw_body: Cell::new(true),
            draw_body_override: RefCell::new(None),
            draw_soft_shadow: Cell::new(true),
            draw_minimap: Cell::new(true),
            heal_color: Cell::new(crate::graphics::pal::Pal::heal),
            light_color: Cell::new(crate::graphics::pal::Pal::powerLight),
            shield_color: Cell::new(None),
            death_sound: RefCell::new(crate::gen_::Sounds::unset()),
            death_sound_volume: Cell::new(1.0),
            wreck_sound: RefCell::new(crate::gen_::Sounds::unset()),
            wreck_sound_volume: Cell::new(1.0),
            loop_sound: RefCell::new(crate::gen_::Sounds::none()),
            loop_sound_volume: Cell::new(0.5),
            step_sound: RefCell::new(crate::gen_::Sounds::mechStepSmall()),
            step_sound_volume: Cell::new(0.5),
            step_sound_pitch: Cell::new(1.0),
            step_sound_pitch_range: Cell::new(0.1),
            tank_move_sound: RefCell::new(crate::gen_::Sounds::tankMove()),
            move_sound: RefCell::new(crate::gen_::Sounds::none()),
            move_sound_volume: Cell::new(1.0),
            move_sound_pitch_min: Cell::new(1.0),
            move_sound_pitch_max: Cell::new(1.0),
            tank_move_volume: Cell::new(0.5),
            fall_effect: Cell::new(crate::content::fx::Fx::fall_smoke().this()),
            fall_engine_effect: Cell::new(crate::content::fx::Fx::fall_smoke().this()),
            death_explosion_effect: Cell::new(crate::content::fx::Fx::dynamic_explosion().this()),
            tread_effect: Cell::new(None),
            use_engine_elevation: Cell::new(true),
            engine_color: Cell::new(None),
            engine_color_inner: Cell::new(Color::white),
            trail_length: Cell::new(0),
            trail_color: Cell::new(None),
            flowfield_path_type: Cell::new(-1),
            path_cost: RefCell::new(None),
            path_cost_id: Cell::new(0),
            allow_change_commands: Cell::new(true),
            outline_color: Cell::new(crate::graphics::pal::Pal::darkerMetal),
            outline_radius: Cell::new(3),
            outlines: Cell::new(true),
            item_capacity: Cell::new(-1),
            ammo_capacity: Cell::new(1),
            mine_tier: Cell::new(-1),
            mine_speed: Cell::new(1.0),
            mine_walls: Cell::new(false),
            mine_floor: Cell::new(true),
            mine_hardness_scaling: Cell::new(true),
            mine_sound: RefCell::new(crate::gen_::Sounds::loopMineBeam()),
            mine_sound_volume: Cell::new(0.6),
            leg_count: Cell::new(4),
            leg_group_size: Cell::new(2),
            leg_length: Cell::new(10.0),
            leg_speed: Cell::new(0.1),
            leg_forward_scl: Cell::new(1.0),
            leg_base_offset: Cell::new(0.0),
            leg_move_space: Cell::new(1.0),
            leg_extension: Cell::new(0.0),
            leg_pair_offset: Cell::new(0.0),
            leg_length_scl: Cell::new(1.0),
            leg_straight_length: Cell::new(1.0),
            leg_max_length: Cell::new(1.75),
            leg_min_length: Cell::new(0.0),
            leg_splash_damage: Cell::new(0.0),
            leg_splash_range: Cell::new(5.0),
            base_leg_straightness: Cell::new(0.0),
            leg_straightness: Cell::new(0.0),
            leg_base_under: Cell::new(false),
            lock_leg_base: Cell::new(false),
            leg_continuous_move: Cell::new(false),
            flip_back_legs: Cell::new(true),
            flip_leg_side: Cell::new(false),
            emit_walk_sound: Cell::new(true),
            emit_walk_effect: Cell::new(true),
            mech_land_shake: Cell::new(0.0),
            mech_side_sway: Cell::new(0.54),
            mech_front_sway: Cell::new(0.1),
            mech_stride: Cell::new(-1.0),
            mech_step_particles: Cell::new(false),
            mech_leg_color: Cell::new(crate::graphics::pal::Pal::darkMetal),
            tread_frames: Cell::new(18),
            tread_pull_offset: Cell::new(0),
            crush_fragile: Cell::new(false),
            segments: Cell::new(0),
            segment_units: Cell::new(1),
            segment_unit: Cell::new(None),
            segment_end_unit: Cell::new(None),
            segment_layer_order: Cell::new(true),
            segment_mag: Cell::new(2.0),
            segment_scl: Cell::new(4.0),
            segment_phase: Cell::new(5.0),
            segment_rot_speed: Cell::new(1.0),
            segment_max_rot: Cell::new(30.0),
            segment_spacing: Cell::new(-1.0),
            segment_rotation_range: Cell::new(80.0),
            crawl_slowdown: Cell::new(0.5),
            crush_damage: Cell::new(0.0),
            crawl_slowdown_frac: Cell::new(0.55),
            lifetime: Cell::new(60.0 * 5.0),
            homing_delay: Cell::new(10.0),
            base_region: RefCell::new(Default::default()),
            leg_region: RefCell::new(Default::default()),
            region: RefCell::new(Default::default()),
            preview_region: RefCell::new(Default::default()),
            shadow_region: RefCell::new(Default::default()),
            cell_region: RefCell::new(Default::default()),
            item_circle_region: RefCell::new(Default::default()),
            soft_shadow_region: RefCell::new(Default::default()),
            joint_region: RefCell::new(Default::default()),
            foot_region: RefCell::new(Default::default()),
            leg_base_region: RefCell::new(Default::default()),
            base_joint_region: RefCell::new(Default::default()),
            outline_region: RefCell::new(Default::default()),
            tread_region: RefCell::new(Default::default()),
            mine_laser_region: RefCell::new(Default::default()),
            mine_laser_end_region: RefCell::new(Default::default()),
            build_time: Cell::new(-1.0),
            sample: RefCell::new(None),
            constructor: Cell::new(None),
            abilities: RefCell::new(Vec::new()),
            weapons: RefCell::new(Vec::new()),
            immunities: RefCell::new(ObjectSet::new()),
            mine_items: RefCell::new(
                [
                    crate::content::items::Items::copper_opt(),
                    crate::content::items::Items::lead_opt(),
                    crate::content::items::Items::titanium_opt(),
                    crate::content::items::Items::thorium_opt(),
                ]
                .into_iter()
                .flatten()
                .collect(),
            ),
            self_unit_type: Cell::new(None),
            parts: RefCell::new(Vec::new()),
            commands: RefCell::new(Vec::new()),
            default_command: Cell::new(None),
            stances: RefCell::new(Vec::new()),
            ai_controller: RefCell::new(Rc::new(|ty: &dyn UnitTypeT| {
                if !ty.unit_type().flying.get() {
                    crate::ai::types::ground_ai::GroundAI::new()
                } else {
                    crate::ai::types::flying_ai::FlyingAI::new()
                }
            })),
            controller: RefCell::new(Rc::new(|ty: &dyn UnitTypeT, u: &dyn crate::gen_::Unitc| {
                let ut = ty.unit_type();
                if !ut.player_controllable.get() || (u.team().is_ai() && !u.team().rules().rts_ai) {
                    (ut.ai_controller.borrow())(ty)
                } else {
                    crate::ai::types::command_ai::CommandAI::new()
                }
            })),
            target_flags: RefCell::new(vec![None]),
            total_requirements: RefCell::new(None),
            cached_requirements: RefCell::new(None),
            first_requirements: RefCell::new(None),
            engines: RefCell::new(Vec::new()),
            tread_rects: RefCell::new(Vec::new()),
            tread_regions: RefCell::new(Vec::new()),
            wreck_regions: RefCell::new(Vec::new()),
            segment_regions: RefCell::new(Vec::new()),
            segment_outline_regions: RefCell::new(Vec::new()),
            segment_cell_regions: RefCell::new(Vec::new()),
            xscl: Cell::new(1.0),
        };
        // Try to immediately resolve the Unit constructor based on EntityMapping entry, if it is set.
        // This is the default Vanilla behavior - it won't work properly for mods (see comment in `init()`)!
        this.constructor.set(EntityMapping::map_name(&this.name));
        if this.constructor.get().is_none() {
            this.constructor.set(Some(|| crate::gen_::UnitEntity::create() as Rc<dyn crate::gen_::Entityc>));
        }
        this.selection_size.set(30.0);
        this
    }

    /// The constructor body, for this class and its subclasses.
    pub fn init(this: &'static dyn UnitTypeT) {
        UnlockableContent::init(this);
        this.unit_type().self_unit_type.set(Some(this));
    }

    /// `UnitType(String name)`
    pub fn new(name: &str) -> &'static UnitType {
        let t = leak(Self::new_part(name));
        Self::init(t);
        t
    }

    /// `createController(Unit unit)`
    pub fn create_controller(&self, unit: &dyn crate::gen_::Unitc) -> Rc<dyn crate::entities::units::unit_controller::UnitController> {
        (self.controller.borrow())(self.this(), unit)
    }

    /// `create(Team team)`
    pub fn create(&self, team: &'static crate::game::team::Team) -> Rc<dyn crate::gen_::Unitc> {
        let prov = self.constructor.get().expect("NullPointerException: UnitType.constructor");
        let unit = prov().rc_unitc().expect("ClassCastException: UnitType.constructor did not return a Unitc");
        unit.set_team(team);
        unit.set_type(self.this());
        if let Some(ctrl) = unit.controller_opt() {
            if let Some(cmd) = (*ctrl).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>() {
                if let Some(def_cmd) = self.default_command.get() {
                    cmd.command.set(Some(def_cmd));
                }
            }
        }
        let abilities = unit.abilities().clone();
        for ability in abilities.iter() {
            ability.created(&unit);
        }
        unit.set_elevation(if self.flying.get() { 1.0 } else { 0.0 });
        unit.heal();
        if let Some(tk) = unit.as_timed_killc() {
            tk.set_lifetime(self.lifetime.get());
        }
        unit
    }

    /// `spawn(Team team, float x, float y, float rotation, Cons<Unit> cons)`
    /// @param cons Callback that gets called with every unit that is spawned. This is used for multi-unit segmented units.
    pub fn spawn_cons(
        &self,
        team: &'static crate::game::team::Team,
        x: f32,
        y: f32,
        rotation: f32,
        cons: Option<&dyn Fn(&Rc<dyn crate::gen_::Unitc>)>,
    ) -> Rc<dyn crate::gen_::Unitc> {
        use arc_core::math::geom::vec2::Vec2;
        let (mut offset_x, mut offset_y) = (0.0, 0.0);
        let segmented = self.segment_units.get() > 1 && self.sample.borrow().as_ref().is_some_and(|s| s.as_segmentc().is_some());
        if segmented {
            let mut v = Vec2::default();
            v.trns(rotation, self.segment_spacing.get() * self.segment_units.get() as f32 / 2.0);
            offset_x = v.x;
            offset_y = v.y;
        }

        let out = self.create(team);
        out.set_rotation(rotation);
        out.set(x + offset_x, y + offset_y);
        out.add();
        if let Some(cons) = cons {
            cons(&out);
        }

        if self.segment_units.get() > 1 && out.as_segmentc().is_some() {
            let mut last = out.clone();
            let seg_type: &dyn UnitTypeT = self.segment_unit.get().unwrap_or_else(|| self.self_unit_type.get().expect("selfUnitType"));
            for i in 0..self.segment_units.get() {
                let ty: &dyn UnitTypeT = if i == self.segment_units.get() - 1 { self.segment_end_unit.get().unwrap_or(seg_type) } else { seg_type };

                let next = ty.create(team);
                let mut v = Vec2::default();
                v.trns(rotation, self.segment_spacing.get() * (i + 1) as f32);
                next.set(x - v.x + offset_x, y - v.y + offset_y);
                next.set_rotation(rotation);
                next.add();
                if let Some(seg) = last.rc_segmentc() {
                    seg.add_child(next.clone());
                }

                if let Some(cons) = cons {
                    cons(&next);
                }
                last = next;
            }
        }
        out
    }

    /// `spawn(Team team, float x, float y, float rotation)`
    pub fn spawn_rot(&self, team: &'static crate::game::team::Team, x: f32, y: f32, rotation: f32) -> Rc<dyn crate::gen_::Unitc> {
        self.spawn_cons(team, x, y, rotation, None)
    }

    /// `spawn(Team team, float x, float y)`
    pub fn spawn(&self, team: &'static crate::game::team::Team, x: f32, y: f32) -> Rc<dyn crate::gen_::Unitc> {
        self.spawn_rot(team, x, y, 0.0)
    }

    /// `spawn(float x, float y)`
    pub fn spawn_default(&self, x: f32, y: f32) -> Rc<dyn crate::gen_::Unitc> {
        self.spawn(Vars::state().rules.default_team, x, y)
    }

    /// `spawn(Team team, Position pos)`
    pub fn spawn_pos(&self, team: &'static crate::game::team::Team, pos: &dyn arc_core::math::geom::position::Position) -> Rc<dyn crate::gen_::Unitc> {
        self.spawn(team, pos.get_x(), pos.get_y())
    }

    /// `spawn(Position pos)`
    pub fn spawn_at(&self, pos: &dyn arc_core::math::geom::position::Position) -> Rc<dyn crate::gen_::Unitc> {
        self.spawn_pos(Vars::state().rules.default_team, pos)
    }

    /// This unit type as the outer object (`this`).
    /// `hasWeapons()`
    pub fn has_weapons(&self) -> bool {
        !self.weapons.borrow().is_empty()
    }

    /// `targetable(Unit unit, Team targeter)`
    pub fn targetable_unit(&self, unit: &dyn crate::gen_::Unitc, _targeter: &'static crate::game::team::Team) -> bool {
        self.targetable.get() || (self.vulnerable_with_payloads.get() && unit.as_payloadc().is_some_and(|p| p.has_payload()))
    }

    /// `hittable(Unit unit)`
    pub fn hittable_unit(&self, unit: &dyn crate::gen_::Unitc) -> bool {
        self.hittable.get() || (self.vulnerable_with_payloads.get() && unit.as_payloadc().is_some_and(|p| p.has_payload()))
    }

    /// `killable(Unit unit)`
    pub fn killable_unit(&self, _unit: &dyn crate::gen_::Unitc) -> bool {
        self.killable.get()
    }

    /// `killed(Unit unit)`
    /// @return the time required to build this unit, as a value that takes into account reconstructors
    /// `getBuildTime()`
    pub fn get_build_time(&self) -> f32 {
        self.get_total_requirements();
        self.build_time.get()
    }

    /// @return all items needed to build this unit, including reconstructor steps.
    /// `getTotalRequirements()`
    pub fn get_total_requirements(&self) -> Vec<crate::type_::item_stack::ItemStack> {
        if self.total_requirements.borrow().is_none() {
            let mut prev: Option<&'static dyn UnitTypeT> = None;
            let mut time = 0.0f32;
            let result = self.get_requirements(Some(&mut prev), Some(&mut time));

            // prevents stack overflow if requirements are circular and result != null
            *self.total_requirements.borrow_mut() = Some(Vec::new());

            if let Some(result) = result {
                let mut total = crate::type_::item_seq::ItemSeq::new();

                total.add_stacks(&result);
                if let Some(p) = prev {
                    total.add_stacks(&UnitType::of(p).get_total_requirements());
                }
                *self.total_requirements.borrow_mut() = Some(total.to_array());
            }

            let stacks = self.total_requirements.borrow().clone().unwrap();
            for stack in stacks.iter() {
                self.build_time.set(self.build_time.get() + stack.item.cost.get() * stack.amount as f32);
            }
        }
        self.total_requirements.borrow().clone().unwrap()
    }

    /// `getDependencies(Cons<UnlockableContent> cons)`
    pub(crate) fn get_dependencies_unit(this: &dyn ContentT, cons: &mut dyn FnMut(&'static dyn crate::ctype::unlockable_content::UnlockableT)) {
        use crate::ctype::unlockable_content::UnlockableExt;
        use crate::world::blocks::units::reconstructor::Reconstructor;
        let me = UnitType::of(this);
        let me_ptr = this as *const dyn ContentT as *const ();
        // units require reconstructors being researched
        for block in Vars::content().blocks() {
            let c: &'static dyn ContentT = block;
            if let Some(r) = c.find_class::<Reconstructor>() {
                for recipe in r.upgrades.borrow().iter() {
                    // result of reconstruction is this, so it must be a dependency
                    if std::ptr::eq(recipe[1] as *const dyn UnitTypeT as *const (), me_ptr) {
                        cons(block);
                    }
                }
            }
        }

        for stack in this.research_requirements() {
            cons(stack.item);
        }
        let _ = me;
    }

    /// `researchRequirements()`
    pub(crate) fn research_requirements_unit(this: &dyn ContentT) -> Vec<crate::type_::item_stack::ItemStack> {
        use crate::type_::item_stack::ItemStack;
        let u = UnitType::of(this);
        if let Some(c) = u.cached_requirements.borrow().as_ref() {
            return c.clone();
        }

        if let Some(stacks) = u.get_requirements(None, None) {
            let out: Vec<ItemStack> = stacks
                .iter()
                .map(|s| ItemStack::new(s.item, crate::core::ui::UI::round_amount((s.amount as f32 * u.research_cost_multiplier.get()) as i32)))
                // remove zero-requirements for automatic unlocks
                .filter(|s| s.amount > 0)
                .collect();

            *u.cached_requirements.borrow_mut() = Some(out.clone());

            return out;
        }

        (UnlockableContent::VT.research_requirements)(this)
    }

    /// @return item requirements based on reconstructors or factories found; returns previous unit in array if provided
    /// `getRequirements(UnitType[] prevReturn, float[] timeReturn)`
    pub fn get_requirements(&self, prev_return: Option<&mut Option<&'static dyn UnitTypeT>>, time_return: Option<&mut f32>) -> Option<Vec<crate::type_::item_stack::ItemStack>> {
        use crate::ctype::content::ContentT;
        use crate::world::blocks::units::reconstructor::Reconstructor;
        use crate::world::blocks::units::unit_factory::UnitFactory;
        use crate::world::consumers::consume_items::ConsumeItems;

        let me = self.this();
        let same = |u: &dyn UnitTypeT| std::ptr::addr_eq(u as *const dyn UnitTypeT, me as *const dyn UnitTypeT);
        let blocks = crate::vars::Vars::content().blocks();

        // find reconstructor
        let rec = blocks.iter().find_map(|b| {
            let r = (*b as &dyn ContentT).find_class::<Reconstructor>()?;
            if r.upgrades.borrow().iter().any(|u| same(u[1])) { Some(r) } else { None }
        });

        if let Some(rec) = rec {
            if let Some(c) = rec.find_consumer(|i| i.as_any().is::<ConsumeItems>()) {
                if let Some(p) = prev_return {
                    *p = rec.upgrades.borrow().iter().find(|u| same(u[1])).map(|u| u[0]);
                }
                if let Some(t) = time_return {
                    *t = rec.construct_time.get();
                }
                return Some(c.as_any().downcast_ref::<ConsumeItems>().unwrap().items.borrow().clone());
            }
        }

        // find a factory
        let factory = blocks.iter().find_map(|b| {
            let f = (*b as &dyn ContentT).find_class::<UnitFactory>()?;
            if f.plans.borrow().iter().any(|p| p.unit.is_some_and(|u| same(u))) { Some(f) } else { None }
        });
        if let Some(factory) = factory {
            let plans = factory.plans.borrow();
            let plan = plans.iter().find(|p| p.unit.is_some_and(|u| same(u))).unwrap();
            if let Some(t) = time_return {
                *t = plan.time;
            }
            return Some(plan.requirements.clone());
        }

        // find an assembler
        use crate::world::blocks::units::unit_assembler::UnitAssembler;
        let assembler = blocks.iter().find_map(|b| {
            let a = (*b as &dyn ContentT).find_class::<UnitAssembler>()?;
            if a.plans.borrow().iter().any(|p| p.unit.is_some_and(|u| same(u))) { Some(a) } else { None }
        });
        if let Some(assembler) = assembler {
            let plans = assembler.plans.borrow();
            let plan = plans.iter().find(|p| p.unit.is_some_and(|u| same(u))).unwrap();

            if let Some(t) = time_return {
                *t = plan.time;
            }
            let mut reqs = crate::type_::item_seq::ItemSeq::new();
            for bstack in plan.requirements().iter() {
                let c: &'static dyn ContentT = bstack.item;
                if let Some(block) = c.find_class::<crate::world::block::Block>() {
                    for stack in block.requirements.borrow().iter() {
                        reqs.add_amount(stack.item, stack.amount * bstack.amount);
                    }
                } else if let Some(unit) = c.find_class::<UnitType>() {
                    for stack in unit.get_total_requirements().iter() {
                        reqs.add_amount(stack.item, stack.amount * bstack.amount);
                    }
                }
            }
            return Some(reqs.to_array());
        }
        None
    }

    /// `getFirstRequirements()`
    pub fn get_first_requirements(&self) -> Option<Vec<crate::type_::item_stack::ItemStack>> {
        if self.first_requirements.borrow().is_none() {
            *self.first_requirements.borrow_mut() = Some(self.get_requirements(None, None));
        }
        self.first_requirements.borrow().clone().unwrap()
    }

    /// `updatePayload(Unit unit, Unit unitHolder, Building buildingHolder)`
    pub fn update_payload(&self, _unit: &Rc<dyn crate::gen_::Unitc>, _unit_holder: Option<&Rc<dyn crate::gen_::Unitc>>, _building_holder: Option<&Rc<dyn crate::gen_::Buildingc>>) {}

    pub fn killed(&self, _unit: &dyn crate::gen_::Unitc) {}

    /// `landed(Unit unit)`
    pub fn landed(&self, _unit: &dyn crate::gen_::Unitc) {}

    /// `supportsEnv(int env)`
    pub fn supports_env(&self, env: i32) -> bool {
        (self.env_enabled.get() & env) != 0 && (self.env_disabled.get() & env) == 0 && (self.env_required.get() == 0 || (self.env_required.get() & env) == self.env_required.get())
    }

    /// `isBanned()`
    pub fn is_banned(&self) -> bool {
        Vars::state().rules.is_banned_unit(self)
    }

    /// `shieldColor(Unit unit)`
    pub fn shield_color(&self, unit: &dyn crate::gen_::Teamc) -> arc_core::graphics::color::Color {
        match self.shield_color.get() {
            None => unit.team().color.get(),
            Some(c) => c,
        }
    }

    pub fn this(&self) -> &'static dyn UnitTypeT {
        self.self_unit_type.get().unwrap_or_else(|| panic!("unit type used before its constructor ran"))
    }

    /// The unit type of a content object (`(UnitType)content`).
    pub fn of(this: &dyn ContentT) -> &UnitType {
        this.find_class::<UnitType>().unwrap()
    }
}

/// `mindustry.type.UnitType` for reflection.
pub static UNIT_TYPE_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.type.UnitType", Some(&crate::ctype::content::UNLOCKABLE_CONTENT_CLASS));
crate::content_value!(UnitType, &UNIT_TYPE_CLASS);

/// `UnitType.UnitEngine`
#[derive(Clone)]
pub struct UnitEngine {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub rotation: f32,
    pub color: Option<Color>,
}

impl UnitEngine {
    /// `UnitEngine(float x, float y, float radius, float rotation)`
    pub fn new(x: f32, y: f32, radius: f32, rotation: f32) -> UnitEngine {
        UnitEngine { x, y, radius, rotation, color: None }
    }

    /// `draw(Unit unit)`
    pub fn draw(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::math::angles::Angles;
        use arc_core::math::geom::vec2::Vec2;
        use arc_core::util::time::Time;
        let utype = unit.type_();
        let scale = if utype.use_engine_elevation.get() { unit.elevation() } else { 1.0 };

        if scale <= 0.0001 {
            return;
        }

        let rot = unit.rotation() - 90.0;
        let color = match self.color {
            Some(c) => c,
            None => match utype.engine_color.get() {
                Some(c) => c,
                None => unit.team().color.get(),
            },
        };

        let mut v1 = Vec2::new(self.x, self.y);
        v1.rotate(rot);
        let (ex, ey) = (v1.x, v1.y);
        let rad = (self.radius + Mathf::absin(Time::get().time, 2.0, self.radius / 4.0)) * scale;

        Draw::color_c(&color);
        Fill::circle(unit.x() + ex, unit.y() + ey, rad);
        Draw::color_c(&utype.engine_color_inner.get());
        Fill::circle(unit.x() + ex - Angles::trnsx(rot + self.rotation, rad / 4.0), unit.y() + ey - Angles::trnsy(rot + self.rotation, rad / 4.0), rad / 2.0);
    }
}

impl UnitType {
    pub const shadowTX: f32 = -12.0;
    pub const shadowTY: f32 = -13.0;

    /// `setEnginesMirror(UnitEngine... array)`: sets up engines, mirroring the contents of the specified array.
    pub fn set_engines_mirror(&self, array: &[UnitEngine]) {
        let mut engines = self.engines.borrow_mut();
        for base in array {
            engines.push(base.clone());

            let mut engine = base.clone();
            engine.x *= -1.0;
            engine.rotation = 180.0 - engine.rotation;
            if engine.rotation < 0.0 {
                engine.rotation += 360.0;
            }
            engines.push(engine);
        }
    }

    /// `getRegionsToOutline(Seq<TextureRegion> out)`
    pub fn get_regions_to_outline(&self, out: &mut Vec<TextureRegion>) {
        for weapon in self.weapons.borrow().iter() {
            for part in weapon.weapon().parts.borrow().iter() {
                part.get_outlines(out);
            }
        }
        for part in self.parts.borrow().iter() {
            part.get_outlines(out);
        }
    }

    /// `needsBodyOutline()`
    pub fn needs_body_outline(&self) -> bool {
        self.always_create_outline.get()
    }

    /// `load()`
    pub fn load_unit_type(this: &dyn ContentT) {
        use arc_core::core::Core;
        (UnlockableContent::VT.load)(this);
        let u = this.find_class::<UnitType>().expect("ClassCastException: not a UnitType");
        let name = u.name.clone();
        let atlas = Core::atlas();

        for part in u.parts.borrow().iter() {
            part.load(&name);
        }
        for w in u.weapons.borrow().iter() {
            w.load();
        }
        *u.region.borrow_mut() = atlas.find(&name);
        *u.preview_region.borrow_mut() = atlas.find_or(&format!("{name}-preview"), &atlas.find(&name));
        *u.leg_region.borrow_mut() = atlas.find(&format!("{name}-leg"));
        *u.joint_region.borrow_mut() = atlas.find(&format!("{name}-joint"));
        *u.base_joint_region.borrow_mut() = atlas.find(&format!("{name}-joint-base"));
        *u.foot_region.borrow_mut() = atlas.find(&format!("{name}-foot"));
        *u.tread_region.borrow_mut() = atlas.find(&format!("{name}-treads"));
        *u.item_circle_region.borrow_mut() = atlas.find("ring-item");

        if u.tread_region.borrow().found() {
            let rects = u.tread_rects.borrow().len();
            *u.tread_regions.borrow_mut() = (0..rects).map(|r| (0..u.tread_frames.get()).map(|i| atlas.find(&format!("{name}-treads{r}-{i}"))).collect()).collect();
        }
        *u.leg_base_region.borrow_mut() = atlas.find_or(&format!("{name}-leg-base"), &atlas.find(&format!("{name}-leg")));
        *u.base_region.borrow_mut() = atlas.find(&format!("{name}-base"));
        *u.cell_region.borrow_mut() = atlas.find_or(&format!("{name}-cell"), &atlas.find("power-cell"));

        *u.mine_laser_region.borrow_mut() = atlas.find("minelaser");
        *u.mine_laser_end_region.borrow_mut() = atlas.find("minelaser-end");
        // when linear filtering is on, it's acceptable to use the relatively low-res 'particle' region
        *u.soft_shadow_region.borrow_mut() = if u.square_shape.get() {
            atlas.find("square-shadow")
        } else if u.hit_size.get() <= 10.0 || Core::has_settings() && Core::settings().get_bool_or("linear", true) {
            atlas.find("particle")
        } else {
            atlas.find("circle-shadow")
        };

        *u.outline_region.borrow_mut() = atlas.find(&format!("{name}-outline"));
        *u.shadow_region.borrow_mut() = u.full_icon.borrow().clone().unwrap_or_default();

        *u.wreck_regions.borrow_mut() = (0..3).map(|i| atlas.find(&format!("{name}-wreck{i}"))).collect();

        let segments = u.segments.get();
        *u.segment_regions.borrow_mut() = (0..segments).map(|i| atlas.find(&format!("{name}-segment{i}"))).collect();
        *u.segment_outline_regions.borrow_mut() = (0..segments).map(|i| atlas.find(&format!("{name}-segment-outline{i}"))).collect();
        *u.segment_cell_regions.borrow_mut() = (0..segments).map(|i| atlas.find(&format!("{name}-segment-cell{i}"))).collect();

        u.clip_size.set(java_fmax(u.region.borrow().width as f32 * 2.0, u.clip_size.get()));
    }

    /// `applyOutlineColor(Unit unit)`
    pub fn apply_outline_color(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        if unit.drown_time() > 0.0 {
            if let Some(f) = unit.last_drown_floor() {
                let mut c = f.map_color.get();
                c.mul_f(0.8);
                Draw::color_lerp(&Color::white, &c, unit.drown_time() * 0.9);
            }
        }
    }

    /// `applyColor(Unit unit)`
    pub fn apply_color(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        Draw::color();
        let mut c1 = Color::white;
        if self.heal_flash.get() {
            c1.lerp(&self.heal_color.get(), Mathf::clamp01(unit.heal_time() - unit.hit_time()));
        }
        Draw::mixcol_a(&c1, java_fmax(unit.hit_time(), if !self.heal_flash.get() { 0.0 } else { Mathf::clamp01(unit.heal_time()) }));

        if unit.drown_time() > 0.0 {
            if let Some(f) = unit.last_drown_floor() {
                let mut c = f.map_color.get();
                c.mul_f(0.83);
                Draw::mixcol_a(&c, unit.drown_time() * 0.9);
            }
        }
        Vars::renderer().overlays.check_apply_selection(unit);
    }

    /// `cellColor(Unit unit)`
    pub fn cell_color(&self, unit: &dyn crate::gen_::Unitc) -> Color {
        use arc_core::util::time::Time;
        let f = Mathf::clamp01(unit.healthf());
        let mut c = Color::black;
        c.lerp(&unit.team().color.get(), f + Mathf::absin(Time::get().time, java_fmax(f * 5.0, 1.0), 1.0 - f));
        c
    }

    /// `draw(Unit unit)`
    pub fn draw(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::geom::vec2::Vec2;
        use crate::graphics::layer::Layer;
        let scl = Draw::xscl();
        if unit.in_fog_to(Vars::player().team()) {
            return;
        }

        let is_payload = !unit.is_added();

        if self.build_speed.get() > 0.0 && !is_payload {
            crate::entities::comp::builder_comp::BuilderComp::draw_building(unit);
        }

        if unit.mining() && !is_payload {
            self.draw_mining(unit);
        }

        let mech = unit.as_mechc();
        let z = if is_payload {
            Draw::get_z()
        } else if unit.elevation() > 0.5 || (self.flying.get() && unit.dead()) {
            // dead flying units are assumed to be falling, and to prevent weird clipping issue with the dark "fog", they always draw above it
            self.flying_layer.get()
        } else if let Some(seg) = unit.as_segmentc() {
            let order = self.segment_layer_order.get();
            self.ground_layer.get() + seg.segment_index() as f32 / 4000.0 * Mathf::sign_bool(order) as f32 + if order { 0.0 } else { 0.01 }
        } else {
            self.ground_layer.get() + Mathf::clamp(self.hit_size.get() / 4000.0, 0.0, 0.01)
        };

        if !is_payload && (unit.is_flying() || self.shadow_elevation.get() > 0.0) {
            Draw::z(java_fmin(Layer::darkness, z - 1.0));
            self.draw_shadow(unit);
        }

        Draw::z(z - 0.02);

        let mut leg_offset = Vec2::default();
        if let Some(mech) = mech {
            self.draw_mech(mech);

            // side
            leg_offset.trns_xy(mech.base_rotation(), 0.0, Mathf::lerp(Mathf::sin_scl(mech.walk_extend(true), 2.0 / std::f32::consts::PI, 1.0) * self.mech_side_sway.get(), 0.0, unit.elevation()));

            // front
            let mut v1 = Vec2::default();
            v1.trns_xy(mech.base_rotation() + 90.0, 0.0, Mathf::lerp(Mathf::sin_scl(mech.walk_extend(true), 1.0 / std::f32::consts::PI, 1.0) * self.mech_front_sway.get(), 0.0, unit.elevation()));
            leg_offset.add_xy(v1.x, v1.y);

            unit.trns(leg_offset.x, leg_offset.y);
        }

        if let Some(tank) = unit.as_tankc() {
            self.draw_tank(tank);
        }

        if let Some(legs) = unit.as_legsc() {
            if !is_payload {
                self.draw_legs(legs);
            }
        }

        Draw::z(java_fmin(z - 0.01, Layer::bullet - 1.0));

        if let Some(p) = unit.as_payloadc() {
            self.draw_payload(p);
        }

        if self.draw_soft_shadow.get() {
            self.draw_soft_shadow_unit(unit);
        }

        Draw::z(z);

        if let Some(c) = unit.as_crawlc() {
            if is_payload {
                c.set_segment_rot(c.rotation());
            }
            self.draw_crawl(c);
        }

        if self.draw_body.get() {
            self.draw_outline(unit);
        }
        self.draw_weapon_outlines(unit);
        if self.engine_layer.get() > 0.0 {
            Draw::z(self.engine_layer.get());
        }
        if self.trail_length.get() > 0 && !self.naval.get() && (unit.is_flying() || !self.use_engine_elevation.get()) {
            self.draw_trail(unit);
        }
        if !self.engines.borrow().is_empty() {
            self.draw_engines(unit);
        }
        Draw::z(z);
        if self.draw_body.get() {
            self.draw_body(unit);
        }
        if self.draw_cell.get() && unit.as_crawlc().is_none() {
            self.draw_cell_unit(unit);
        }
        Draw::scl_f(scl); // TODO this is a hack for neoplasm turrets
        self.draw_weapons(unit);
        if self.draw_items.get() {
            self.draw_items_unit(unit);
        }
        if !is_payload {
            self.draw_light(unit);
        }

        if unit.shield_alpha() > 0.0 && self.draw_shields.get() {
            self.draw_shield(unit);
        }

        // TODO how/where do I draw under?
        let parts: Vec<_> = self.parts.borrow().clone();
        if !parts.is_empty() {
            for part in parts.iter() {
                let mounts = unit.mounts();
                let mount = mounts.get(part.weapon_index.get() as usize).cloned();
                drop(mounts);
                crate::entities::part::draw_part::DrawPart::with_params(|params| {
                    match &mount {
                        Some(m) => {
                            let m = m.borrow();
                            params.set(m.warmup, m.reload / m.weapon.weapon().reload.get(), m.smooth_reload, m.heat, m.recoil, m.charge, unit.x(), unit.y(), unit.rotation());
                        }
                        None => {
                            params.set(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, unit.x(), unit.y(), unit.rotation());
                        }
                    }
                    // (`unit instanceof Scaled s`)
                    if let Some(s) = unit.as_timed_killc() {
                        params.life = arc_core::math::scaled::Scaled::fin(s);
                    } else if let Some(s) = unit.as_timedc() {
                        params.life = arc_core::math::scaled::Scaled::fin(s);
                    }
                    self.apply_color(unit);
                    part.draw(params);
                });
            }
        }

        if !is_payload {
            let abilities: Vec<_> = unit.abilities().clone();
            let me = unit.rc_unitc().expect("ClassCastException: not a Unit");
            for a in abilities {
                Draw::reset();
                a.draw(&me);
            }
        }

        if mech.is_some() {
            unit.trns(-leg_offset.x, -leg_offset.y);
        }

        Draw::reset();
    }

    /// `drawMining(Unit unit)`
    pub fn draw_mining(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::math::angles::Angles;
        use arc_core::util::time::Time;
        if self.draw_mine_beam.get() {
            let focus_len = self.mine_beam_offset.get() + Mathf::absin(Time::get().time, 1.1, 0.5);
            let px = unit.x() + Angles::trnsx(unit.rotation(), focus_len);
            let py = unit.y() + Angles::trnsy(unit.rotation(), focus_len);

            self.draw_mining_beam(unit, px, py);
        }
    }

    /// `drawMiningBeam(Unit unit, float px, float py)`
    pub fn draw_mining_beam(&self, unit: &dyn crate::gen_::Unitc, px: f32, py: f32) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::util::time::Time;
        use crate::graphics::drawf::Drawf;
        use crate::graphics::layer::Layer;
        use crate::graphics::pal::Pal;
        if !unit.mining() {
            return;
        }
        let (swing_scl, swing_mag) = (12.0, Vars::tilesize as f32 / 8.0);
        let flash_scl = 0.3;
        let Some(mine_tile) = unit.mine_tile() else { return };
        let time = Time::get().time;

        let ex = mine_tile.worldx() + Mathf::sin_scl(time + 48.0, swing_scl, swing_mag);
        let ey = mine_tile.worldy() + Mathf::sin_scl(time + 48.0, swing_scl + 2.0, swing_mag);

        Draw::z(Layer::flyingUnit + 0.1);

        Draw::color_lerp(&Color::lightGray, &Color::white, 1.0 - flash_scl + Mathf::absin(time, 0.5, flash_scl));

        Draw::alpha(crate::core::renderer::Renderer::unit_laser_opacity());
        Drawf::laser_edge_scale(&self.mine_laser_region.borrow(), &self.mine_laser_end_region.borrow(), px, py, ex, ey, 0.75);

        if unit.is_local() {
            Lines::stroke_color(1.0, &Pal::accent);
            Lines::poly_rot(mine_tile.worldx(), mine_tile.worldy(), 4, Vars::tilesize as f32 / 2.0 * std::f32::consts::SQRT_2, time);
        }

        Draw::color();
    }

    /// `drawPayload(T unit)`
    pub fn draw_payload(&self, unit: &dyn crate::gen_::Payloadc) {
        use arc_core::graphics::g2d::draw::Draw;
        if unit.has_payload() {
            let prev = Draw::get_z();
            Draw::z(prev - 0.02);
            let pay = unit.payloads().first().cloned();
            if let Some(pay) = pay {
                pay.set(unit.x(), unit.y(), unit.rotation());
                pay.draw();
            }
            Draw::z(prev);
        }
    }

    /// `drawShield(Unit unit)`
    pub fn draw_shield(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::graphics::g2d::lines::Lines;
        let alpha = unit.shield_alpha();
        let radius = unit.hit_size() * 1.3;
        let mut c2 = self.shield_color(unit);
        c2.lerp(&Color::white, Mathf::clamp01(unit.hit_time() / 2.0));
        c2.a = 0.7 * alpha;
        Fill::light(unit.x(), unit.y(), Lines::circle_vertices(radius), radius, &Color::clear, &c2);
    }

    /// `drawShadow(Unit unit)`
    pub fn draw_shadow(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        use crate::graphics::pal::Pal;
        let e = Mathf::clamp(unit.elevation(), self.shadow_elevation.get(), 1.0) * self.shadow_elevation_scl.get() * (1.0 - unit.drown_time());
        let x = unit.x() + Self::shadowTX * e;
        let y = unit.y() + Self::shadowTY * e;
        let floor = Vars::world().floor_world(x, y);

        let dest = if floor.can_shadow.get() { 1.0 } else { 0.0 };
        // yes, this updates state in draw()... which isn't a problem, because I don't want it to be obvious anyway
        unit.set_shadow_alpha(if unit.shadow_alpha() < 0.0 { dest } else { Mathf::approach_delta(unit.shadow_alpha(), dest, 0.11) });
        Draw::color_ca(&Pal::shadow, Pal::shadow.a * unit.shadow_alpha());

        Draw::rect_rot(&self.shadow_region.borrow(), unit.x() + Self::shadowTX * e, unit.y() + Self::shadowTY * e, unit.rotation() - 90.0);
        Draw::color();
    }

    /// `drawSoftShadow(Unit unit)`
    pub fn draw_soft_shadow_unit(&self, unit: &dyn crate::gen_::Unitc) {
        self.draw_soft_shadow_alpha(unit, 1.0);
    }

    /// `drawSoftShadow(Unit unit, float alpha)`
    pub fn draw_soft_shadow_alpha(&self, unit: &dyn crate::gen_::Unitc, alpha: f32) {
        self.draw_soft_shadow_at(unit.x(), unit.y(), unit.rotation(), alpha);
    }

    /// `drawSoftShadow(float x, float y, float rotation, float alpha)`
    pub fn draw_soft_shadow_at(&self, x: f32, y: f32, rotation: f32, alpha: f32) {
        use arc_core::graphics::g2d::draw::Draw;
        Draw::color_rgba(0.0, 0.0, 0.0, 0.4 * alpha);
        let rad = 1.6;
        let region = self.region.borrow();
        let size = java_fmax(region.width as f32, region.height as f32) * region.scl() * self.soft_shadow_scl.get();
        Draw::rect_rot_wh(&self.soft_shadow_region.borrow(), x, y, size * rad * Draw::xscl(), size * rad * Draw::yscl(), rotation - 90.0);
        Draw::color();
    }

    /// `drawItems(Unit unit)`
    pub fn draw_items_unit(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::angles::Angles;
        use arc_core::util::time::Time;
        use crate::graphics::pal::Pal;
        self.apply_color(unit);

        // draw back items
        if unit.stack().amount > 0 {
            let item = unit.item();
            if unit.item_time() > 0.01 {
                let sin = Mathf::absin(Time::get().time, 5.0, 1.0);
                let mut size = (Vars::itemSize + sin) * unit.item_time();
                let ox = Angles::trnsx(unit.rotation() + 180.0, self.item_offset_y.get());
                let oy = Angles::trnsy(unit.rotation() + 180.0, self.item_offset_y.get());

                Draw::mixcol_a(&Pal::accent, sin * 0.1);
                let icon = item.full_icon.borrow().clone().expect("fullIcon");
                Draw::rect_rot_wh(&icon, unit.x() + ox, unit.y() + oy, size, size, unit.rotation());
                Draw::mixcol();

                size = ((3.0 + sin) * unit.item_time() + 0.5) * 2.0;
                Draw::color_c(&Pal::accent);
                Draw::rect_wh(&self.item_circle_region.borrow(), unit.x() + ox, unit.y() + oy, size, size);

                if unit.is_local() && !Vars::renderer().pixelate.get() {
                    crate::ui::fonts::Fonts::outline().draw_scaled(
                        &unit.stack().amount.to_string(),
                        unit.x() + ox,
                        unit.y() + oy - 3.0,
                        &Pal::accent,
                        0.25 * unit.item_time() / arc_core::scene::ui::layout::scl::Scl::scl1(),
                        false,
                        arc_core::util::align::Align::center,
                    );
                }

                Draw::reset();
            }
        }
    }

    /// `drawTrail(Unit unit)`
    pub fn draw_trail(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::util::time::Time;
        if unit.trail().is_none() {
            *unit.trail() = Some(crate::graphics::trail::Trail::new(self.trail_length.get()));
        }
        let trail = unit.trail();
        let color = self.trail_color.get().unwrap_or_else(|| unit.team().color.get());
        trail.as_ref().unwrap().draw(&color, (self.engine_size.get() + Mathf::absin(Time::get().time, 2.0, self.engine_size.get() / 4.0) * if self.use_engine_elevation.get() { unit.elevation() } else { 1.0 }) * self.trail_scl.get());
    }

    /// `drawEngines(Unit unit)`
    pub fn draw_engines(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        if (if self.use_engine_elevation.get() { unit.elevation() } else { 1.0 }) <= 0.0001 {
            return;
        }

        for engine in self.engines.borrow().iter() {
            engine.draw(unit);
        }

        Draw::color();
    }

    /// `drawWeapons(Unit unit)`
    pub fn draw_weapons(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        self.apply_color(unit);

        let mounts: Vec<_> = unit.mounts().clone();
        for mount in mounts {
            let m = mount.borrow();
            m.weapon.draw(unit, &m);
        }

        Draw::reset();
    }

    /// `drawWeaponOutlines(Unit unit)`
    pub fn draw_weapon_outlines(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        self.apply_color(unit);
        self.apply_outline_color(unit);

        let mounts: Vec<_> = unit.mounts().clone();
        for mount in mounts {
            let m = mount.borrow();
            if !m.weapon.weapon().top.get() {
                // apply layer offset, roll it back at the end
                let z = Draw::get_z();
                Draw::z(z + m.weapon.weapon().layer_offset.get());

                m.weapon.draw_outline(unit, &m);

                Draw::z(z);
            }
        }

        Draw::reset();
    }

    /// `drawOutline(Unit unit)`
    pub fn draw_outline(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::core::Core;
        use arc_core::graphics::g2d::draw::Draw;
        Draw::reset();

        if self.outline_region.borrow().found() && Core::atlas().is_found(&self.outline_region.borrow()) {
            self.apply_color(unit);
            self.apply_outline_color(unit);
            Draw::rect_rot(&self.outline_region.borrow(), unit.x(), unit.y(), unit.rotation() - 90.0);
            Draw::reset();
        }
    }

    /// `drawBody(Unit unit)`
    pub fn draw_body(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        let over = self.draw_body_override.borrow().clone();
        if let Some(f) = over {
            f(self, unit);
            return;
        }
        self.apply_color(unit);

        if unit.as_underwater_movec().is_some() {
            Draw::alpha(1.0);
            let mut c = unit.floor_on().map_color.get();
            c.mul_f(0.9);
            Draw::mixcol_a(&c, 1.0);
        }

        Draw::rect_rot(&self.region.borrow(), unit.x(), unit.y(), unit.rotation() - 90.0);

        Draw::reset();
    }

    /// `drawCell(Unit unit)`
    pub fn draw_cell_unit(&self, unit: &dyn crate::gen_::Unitc) {
        use arc_core::graphics::g2d::draw::Draw;
        self.apply_color(unit);

        Draw::color_c(&self.cell_color(unit));
        Draw::rect_rot(&self.cell_region.borrow(), unit.x(), unit.y(), unit.rotation() - 90.0);
        Draw::reset();
    }

    /// `drawLight(Unit unit)`
    pub fn draw_light(&self, unit: &dyn crate::gen_::Unitc) {
        if self.light_radius.get() > 0.0 && Vars::state().rules.unit_light {
            crate::graphics::drawf::Drawf::light(unit.x(), unit.y(), self.light_radius.get(), &self.light_color.get(), self.light_opacity.get());
        }
    }

    /// `drawTank(T unit)`
    pub fn draw_tank(&self, tank: &dyn crate::gen_::Tankc) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::geom::vec2::Vec2;
        let unit: &dyn crate::gen_::Unitc = tank;
        self.apply_color(unit);
        Draw::rect_rot(&self.tread_region.borrow(), unit.x(), unit.y(), unit.rotation() - 90.0);

        if self.tread_region.borrow().found() {
            let frame = (tank.tread_time() as i32 % self.tread_frames.get()) as usize;
            let rects = self.tread_rects.borrow();
            let regions = self.tread_regions.borrow();
            for (i, tread_rect) in rects.iter().enumerate() {
                let region = &regions[i][frame];
                let x_offset = -(tread_rect.x + tread_rect.width / 2.0);
                let y_offset = -(tread_rect.y + tread_rect.height / 2.0);

                for side in [-1, 1] {
                    let mut v1 = Vec2::new(x_offset * side as f32, y_offset);
                    v1.rotate(unit.rotation() - 90.0);
                    Draw::rect_rot_wh(region, unit.x() + v1.x / 4.0, unit.y() + v1.y / 4.0, tread_rect.width / 4.0, region.height as f32 * region.scale / 4.0, unit.rotation() - 90.0);
                }
            }
        }
    }

    /// `drawLegs(T unit)`
    pub fn draw_legs(&self, legs_c: &dyn crate::gen_::Legsc) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::lines::Lines;
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let unit: &dyn crate::gen_::Unitc = legs_c;
        self.apply_color(unit);
        let c3 = Draw::get_mix_color();

        let legs = legs_c.legs().clone();

        let foot = self.foot_region.borrow().clone();
        let leg_region = self.leg_region.borrow().clone();
        let leg_base_region = self.leg_base_region.borrow().clone();
        let joint_region = self.joint_region.borrow().clone();
        let base_joint_region = self.base_joint_region.borrow().clone();
        let base_region = self.base_region.borrow().clone();

        let ssize = foot.width as f32 * foot.scl() * 1.5;
        let rotation = legs_c.base_rotation();
        let inv_drown = 1.0 - unit.drown_time();

        if foot.found() {
            for leg in legs.iter() {
                Drawf::shadow_alpha(leg.base.x, leg.base.y, ssize, inv_drown);
            }
        }

        // legs are drawn front first
        let n = legs.len() as i32;
        for j in (0..n).rev() {
            let i = if j % 2 == 0 { j / 2 } else { n - 1 - j / 2 };
            let leg = &legs[i as usize];
            let flip = i as f32 >= n as f32 / 2.0;
            let flips = Mathf::sign_bool(flip) as f32;

            let mut position = legs_c.leg_offset(i);
            position.add_xy(unit.x(), unit.y());

            let mut v1 = leg.base;
            v1.sub(&leg.joint);
            v1.inv();
            v1.set_length(self.leg_extension.get());

            if foot.found() && leg.moving && self.shadow_elevation.get() > 0.0 {
                let scl = self.shadow_elevation.get() * inv_drown;
                let elev = Mathf::slope(1.0 - leg.stage) * scl;
                Draw::color_c(&Pal::shadow);
                Draw::rect_rot(&foot, leg.base.x + Self::shadowTX * elev, leg.base.y + Self::shadowTY * elev, Mathf::angle(leg.base.x - position.x, leg.base.y - position.y));
                Draw::color();
            }

            Draw::mixcol_a(&c3, c3.a);

            if foot.found() {
                Draw::rect_rot(&foot, leg.base.x, leg.base.y, Mathf::angle(leg.base.x - position.x, leg.base.y - position.y));
            }

            if self.leg_base_under.get() {
                Lines::stroke(leg_base_region.height as f32 * leg_region.scl() * flips);
                Lines::line_region(&leg_base_region, leg.joint.x + v1.x, leg.joint.y + v1.y, leg.base.x, leg.base.y, false);

                Lines::stroke(leg_region.height as f32 * leg_region.scl() * flips);
                Lines::line_region(&leg_region, position.x, position.y, leg.joint.x, leg.joint.y, false);
            } else {
                Lines::stroke(leg_region.height as f32 * leg_region.scl() * flips);
                Lines::line_region(&leg_region, position.x, position.y, leg.joint.x, leg.joint.y, false);

                Lines::stroke(leg_base_region.height as f32 * leg_region.scl() * flips);
                Lines::line_region(&leg_base_region, leg.joint.x + v1.x, leg.joint.y + v1.y, leg.base.x, leg.base.y, false);
            }

            if joint_region.found() {
                Draw::rect_region(&joint_region, leg.joint.x, leg.joint.y);
            }
        }

        // base joints are drawn after everything else
        if base_joint_region.found() {
            for j in (0..n).rev() {
                // TODO does the index / draw order really matter?
                let mut position = legs_c.leg_offset(if j % 2 == 0 { j / 2 } else { n - 1 - j / 2 });
                position.add_xy(unit.x(), unit.y());
                Draw::rect_rot(&base_joint_region, position.x, position.y, rotation);
            }
        }

        if base_region.found() {
            Draw::rect_rot(&base_region, unit.x(), unit.y(), rotation - 90.0);
        }

        Draw::reset();
    }

    /// `drawCrawl(Crawlc crawl)`
    pub fn draw_crawl(&self, crawl: &dyn crate::gen_::Crawlc) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::angles::Angles;
        let unit: &dyn crate::gen_::Unitc = crawl;
        self.apply_color(unit);

        let crawl_time = match crawl.as_segmentc().and_then(|seg| seg.head_segment().and_then(|h| h.upgrade()).map(|h| (seg.segment_index(), h))) {
            Some((index, head)) if head.as_crawlc().is_some() => head.as_crawlc().unwrap().crawl_time() + index as f32 * self.segment_phase.get() * self.segments.get() as f32,
            _ => crawl.crawl_time(),
        };
        let segments = self.segments.get();

        for p in 0..2 {
            let regions = if p == 0 { self.segment_outline_regions.borrow() } else { self.segment_regions.borrow() };

            for i in 0..segments {
                let trns = Mathf::sin_scl(crawl_time + i as f32 * self.segment_phase.get(), self.segment_scl.get(), self.segment_mag.get());

                // at segment 0, rotation = segmentRot, but at the last segment it is rotation
                let rot = Mathf::slerp(crawl.segment_rot(), unit.rotation(), i as f32 / (segments - 1) as f32);
                let (tx, ty) = (Angles::trnsx(rot, trns), Angles::trnsy(rot, trns));

                // TODO merge outlines?
                Draw::rect_rot(&regions[i as usize], unit.x() + tx, unit.y() + ty, rot - 90.0);

                // Draws the cells
                let cells = self.segment_cell_regions.borrow();
                if self.draw_cell.get() && p != 0 && cells[i as usize].found() {
                    Draw::color_c(&self.cell_color(unit));
                    Draw::rect_rot(&cells[i as usize], unit.x() + tx, unit.y() + ty, rot - 90.0);
                    Draw::reset();
                }
            }
        }
    }

    /// `drawMech(Mechc mech)`
    pub fn draw_mech(&self, mech: &dyn crate::gen_::Mechc) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::angles::Angles;
        let unit: &dyn crate::gen_::Unitc = mech;

        Draw::reset();

        let e = unit.elevation();

        let sin = Mathf::lerp(Mathf::sin_scl(mech.walk_extend(true), 2.0 / std::f32::consts::PI, 1.0), 0.0, e);
        let extension = Mathf::lerp(mech.walk_extend(false), 0.0, e);
        let boost_trns = e * 2.0;

        let floor = if unit.is_flying() { Some(crate::world::blocks::environment::floor::Floor::of_block(crate::content::blocks::Blocks::air())) } else { Some(unit.floor_on()) };

        if let Some(floor) = floor {
            if floor.is_liquid.get() {
                Draw::color_lerp(&Color::white, &floor.map_color.get(), 0.5);
            }
        }

        let leg = self.leg_region.borrow().clone();
        for i in [-1, 1] {
            let fi = i as f32;
            let mut c1 = self.mech_leg_color.get();
            c1.lerp(&Color::white, Mathf::clamp01(unit.hit_time()));
            Draw::mixcol_a(&c1, java_fmax(java_fmax(0.0, fi * extension / self.mech_stride.get()), unit.hit_time()));

            Draw::rect_rot_wh(
                &leg,
                unit.x() + Angles::trnsx_xy(mech.base_rotation(), extension * fi - boost_trns, -boost_trns * fi),
                unit.y() + Angles::trnsy_xy(mech.base_rotation(), extension * fi - boost_trns, -boost_trns * fi),
                leg.width as f32 * leg.scl() * fi,
                leg.height as f32 * leg.scl() * (1.0 - java_fmax(-sin * fi, 0.0) * 0.5),
                mech.base_rotation() - 90.0 + 35.0 * fi * e,
            );
        }

        Draw::mixcol_a(&Color::white, unit.hit_time());

        if let Some(f) = unit.last_drown_floor() {
            let mut c = f.map_color.get();
            c.mul_f(0.83);
            Draw::color_lerp(&Color::white, &c, unit.drown_time() * 0.9);
        } else {
            Draw::color_c(&Color::white);
        }

        Draw::rect_rot(&self.base_region.borrow(), unit.x(), unit.y(), mech.base_rotation() - 90.0);

        Draw::mixcol();
    }
}

#[allow(unused_variables)]
impl UnitType {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        use arc_core::util::strings::Strings;
        let a = this.find_class::<UnitType>().expect("ClassCastException: not a UnitType");
        let mut stats = a.stats.borrow_mut();
        let ts = crate::vars::Vars::tilesize as f32;
        stats.add_float(Stat::health(), a.health.get());
        stats.add_float(Stat::armor(), a.armor.get());
        stats.add_num(Stat::speed(), a.speed.get() * 60.0 / ts, StatUnit::tilesSecond());
        stats.add(Stat::size(), StatValues::squared(a.hit_size.get() / ts, StatUnit::blocks()));
        stats.add_float(Stat::itemCapacity(), a.item_capacity.get() as f32);
        stats.add_string(Stat::range(), &Strings::auto_fixed(a.max_range.get() / ts, 1), &[]);
        if a.crush_damage.get() > 0.0 {
            stats.add_num(Stat::crushDamage(), a.crush_damage.get() * 60.0 * 5.0, StatUnit::perSecond());
        }
        if a.leg_splash_damage.get() > 0.0 && a.leg_splash_range.get() > 0.0 {
            let (d, r) = (a.leg_splash_damage.get(), a.leg_splash_range.get());
            stats.add(Stat::legSplashDamage(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
                table.add_str(&format!(
                    "{} {}",
                    arc_core::core::Core::bundle().format("bullet.splashdamage", &[arc_core::rt::message_format::FmtArg::Str(Strings::auto_fixed(d, 2)), arc_core::rt::message_format::FmtArg::Str(Strings::auto_fixed(r / ts, 2))]).replace("[stat]", "[white]"),
                    StatUnit::perLeg().localized()
                ));
            }));
        }
        stats.add_bool(Stat::targetsAir(), a.target_air.get());
        stats.add_bool(Stat::targetsGround(), a.target_ground.get());
        if a.abilities.borrow().iter().any(|ab| ab.ability().display.get()) {
            stats.add(Stat::abilities(), StatValues::abilities(a.abilities.borrow().clone()));
        }
        stats.add_bool(Stat::flying(), a.flying.get());
        if !a.flying.get() {
            stats.add_bool(Stat::canBoost(), a.can_boost.get());
            if a.can_boost.get() {
                stats.add_num(Stat::boostingSpeed(), a.boost_multiplier.get() * a.speed.get() * 60.0 / ts, StatUnit::tilesSecond());
            }
        }
        if a.mine_tier.get() >= 1 {
            stats.add_percent(Stat::mineSpeed(), a.mine_speed.get());
            let (mine_walls, mine_floor, mine_tier) = (a.mine_walls.get(), a.mine_floor.get(), a.mine_tier.get());
            stats.add(Stat::mineTier(), StatValues::drillables(a.mine_speed.get(), 1.0, 1.0, None, std::rc::Rc::new(move |b| {
                use crate::ctype::content::ContentT;
                let Some(d) = b.block().item_drop.get() else { return false };
                let ok_kind = if b.is_floor() {
                    let f = crate::world::blocks::environment::floor::Floor::of(b as &dyn ContentT);
                    (f.wall_ore.get() && mine_walls) || (!f.wall_ore.get() && mine_floor)
                } else {
                    mine_walls
                };
                ok_kind && d.hardness.get() <= mine_tier && (!b.block().player_unmineable.get() || arc_core::core::Core::settings().get_bool("doubletapmine"))
            })));
        }
        if a.build_speed.get() > 0.0 {
            stats.add_percent(Stat::buildSpeed(), a.build_speed.get());
        }
        if a.sample.borrow().as_ref().is_some_and(|s| s.as_payloadc().is_some()) {
            stats.add(Stat::payloadCapacity(), StatValues::squared(arc_core::math::mathf::Mathf::sqrt(a.payload_capacity.get() / (ts * ts)), StatUnit::blocks()));
        }
        if let Some(reqs) = a.get_first_requirements() {
            stats.add(Stat::buildCost(), StatValues::items(true, reqs));
        }
        if !a.weapons.borrow().is_empty() {
            stats.add(Stat::weapons(), StatValues::weapons(a.self_unit_type.get().expect("selfUnitType"), a.weapons.borrow().clone()));
        }
        if a.immunities.borrow().size() > 0 {
            let mut list: Vec<&'static crate::type_::status_effect::StatusEffect> = a.immunities.borrow().iter().copied().collect();
            list.sort_by_key(|s| crate::ctype::unlockable_content::UnlockableExt::unlockable_part(*s).id.get());
            stats.add(Stat::immunities(), StatValues::status_effects(list));
        }
    }
}

impl Senseable for UnitType {
    /// `sense(LAccess sensor)`
    fn sense(&self, sensor: LAccess) -> f64 {
        let tilesize = Vars::tilesize as f32;
        match sensor {
            LAccess::health | LAccess::maxHealth => self.health.get() as f64,
            LAccess::armor => self.armor.get() as f64,
            LAccess::range => crate::core::world::World::conv(self.max_range.get()) as f64,
            LAccess::size => (self.hit_size.get() / tilesize) as f64,
            LAccess::flying => self.flying.get() as i32 as f64,
            LAccess::itemCapacity => self.item_capacity.get() as f64,
            LAccess::speed => (self.speed.get() * 60.0 / tilesize) as f64,
            LAccess::payloadCapacity => {
                if self.sample.borrow().as_ref().is_some_and(|s| s.as_payloadc().is_some()) {
                    (self.payload_capacity.get() / Vars::tilePayload) as f64
                } else {
                    0.0
                }
            }
            LAccess::id => self.get_logic_id() as f64,
            _ => f64::NAN,
        }
    }

    /// `senseObject(LAccess sensor)`
    fn sense_object(&self, sensor: LAccess) -> Sensed {
        if sensor == LAccess::name { Sensed::Value(Some(LObj::Str(self.name.as_str().into()))) } else { Sensed::NoSensed }
    }
}
