// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/BulletType.java

// PORT-INCOMPLETE: the homing towards allies of a healing bullet (`Units.closestTarget(null, ...)`: a null team), `Call.createBullet` (network
// broadcast: createNet runs locally), the shooter of `ControlBlock` for spawned missiles.

//! An extended BulletType for most ammo-based bullets shot from turrets and units.
//!
//! Port notes: bullet types have subclasses, so they are referenced as `&'static dyn BulletTypeT` (the outer
//! object); the constructor stores it in the `BulletType` part (`self_bullet`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use arc_core::rt::java::AnyObj;
use arc_core::util::time::Time;

use crate::content::status_effects::StatusEffects;
use crate::entities::damage::Damage;
use crate::entities::effect_class::Effect;
use crate::entities::fires::Fires;
use crate::entities::lightning::Lightning;
use crate::entities::mover::Mover;
use crate::entities::puddles::Puddles;
use crate::entities::units_class::Units;
use crate::game::event_type::{BulletCreateEvent, UnitBulletDestroyEvent, UnitDamageEvent};
use crate::game::team::Team;
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::blocks::construct_block::ConstructBlock;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, Content, ContentExt, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;

/// The methods subclasses override (`const BVT: BulletTypeVt = BulletTypeVt { update: Self::update, ..Parent::BVT }`);
/// the table of a class is stored in the `BulletType` part (`bvt`).
pub struct BulletTypeVt {
    /// `calculateRange()`
    pub calculate_range: fn(&dyn BulletTypeT) -> f32,
    /// `estimateDPS()`
    pub estimate_dps: fn(&dyn BulletTypeT) -> f32,
    /// `continuousDamage()`
    pub continuous_damage: fn(&dyn BulletTypeT) -> f32,
    /// `testCollision(Bullet bullet, Building tile)`
    pub test_collision: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>, &Rc<dyn Buildingc>) -> bool,
    /// `hitTile(Bullet b, Building build, float x, float y, float initialHealth, boolean direct)`
    pub hit_tile: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>, &Rc<dyn Buildingc>, f32, f32, f32, bool),
    /// `handlePierce(Bullet b, float initialHealth, float x, float y)`
    pub handle_pierce: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>, f32, f32, f32),
    /// `hit(Bullet b, float x, float y, boolean createFrags)`
    pub hit: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>, f32, f32, bool),
    /// `despawned(Bullet b)`
    pub despawned: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>),
    /// `init(Bullet b)`
    pub init_bullet: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>),
    /// `draw(Bullet b)`
    pub draw: fn(&dyn BulletTypeT, &dyn Bulletc),
    /// `drawLight(Bullet b)`
    pub draw_light: fn(&dyn BulletTypeT, &dyn Bulletc),
    /// `update(Bullet b)`
    pub update: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>),
    /// `updateBulletInterval(Bullet b)`
    pub update_bullet_interval: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>),
    /// `updateTrailEffects(Bullet b)`
    pub update_trail_effects: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>),
    /// `updateTrail(Bullet b)`
    pub update_trail: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>),
    /// `currentLength(Bullet b)` (ContinuousBulletType)
    pub current_length: fn(&dyn BulletTypeT, &Rc<dyn Bulletc>) -> f32,
    /// `create(Entityc owner, Entityc shooter, Team team, float x, float y, float angle, float damage, float velocityScl,
    /// float lifetimeScl, Object data, Mover mover, float aimX, float aimY, Teamc target)`
    pub create: fn(&dyn BulletTypeT, CreateArgs) -> Option<Rc<dyn Bulletc>>,
}

/// The arguments of the full `BulletType.create` overload.
pub struct CreateArgs {
    pub owner: Option<Rc<dyn Entityc>>,
    pub shooter: Option<Rc<dyn Entityc>>,
    pub team: &'static Team,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub damage: f32,
    pub velocity_scl: f32,
    pub lifetime_scl: f32,
    pub data: Option<AnyObj>,
    pub mover: Option<Mover>,
    pub aim_x: f32,
    pub aim_y: f32,
    pub target: Option<Rc<dyn Teamc>>,
}

/// A `BulletType` of any class.
pub trait BulletTypeT: ContentT {
    /// The `BulletType` part.
    fn bullet_type(&self) -> &BulletType;

    /// The class table of the class of this object.
    fn bvt(&self) -> &'static BulletTypeVt;

    /// `clone()` of the outer object (Java `Object.clone`: a shallow copy), leaked.
    fn clone_leak(&self) -> &'static dyn BulletTypeT;
}

impl std::ops::Deref for dyn BulletTypeT {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        self.bullet_type()
    }
}

/// Implements [`BulletTypeT`] for `BulletType` and its subclasses.
#[macro_export]
macro_rules! impl_bullet_type {
    ($ty:ty) => {
        impl $crate::entities::bullet::bullet_type::BulletTypeT for $ty {
            fn bullet_type(&self) -> &$crate::entities::bullet::bullet_type::BulletType {
                (self as &dyn $crate::ctype::content::ContentT).find_class::<$crate::entities::bullet::bullet_type::BulletType>().unwrap()
            }

            fn bvt(&self) -> &'static $crate::entities::bullet::bullet_type::BulletTypeVt {
                &<$ty>::BVT
            }

            fn clone_leak(&self) -> &'static dyn $crate::entities::bullet::bullet_type::BulletTypeT {
                $crate::ctype::content::leak(self.clone())
            }
        }
    };
}

/// `BulletType`
#[derive(Clone)]
pub struct BulletType {
    pub content: Content,
    /// Lifetime in ticks.
    pub lifetime: Cell<f32>,
    /// Min/max multipliers for lifetime applied to this bullet when spawned.
    pub life_scale_rand_min: Cell<f32>,
    /// Min/max multipliers for lifetime applied to this bullet when spawned.
    pub life_scale_rand_max: Cell<f32>,
    /// Speed in units/tick.
    pub speed: Cell<f32>,
    /// Min/max multipliers for velocity applied to this bullet when spawned.
    pub velocity_scale_rand_min: Cell<f32>,
    /// Min/max multipliers for velocity applied to this bullet when spawned.
    pub velocity_scale_rand_max: Cell<f32>,
    /// Direct damage dealt on hit.
    pub damage: Cell<f32>,
    /// Hitbox size.
    pub hit_size: Cell<f32>,
    /// Clipping hitbox.
    pub draw_size: Cell<f32>,
    /// Angle offset applied to bullet when spawned each time.
    pub angle_offset: Cell<f32>,
    /// Angle offset applied to bullet when spawned each time.
    pub random_angle_offset: Cell<f32>,
    /// Drag as fraction of velocity.
    pub drag: Cell<f32>,
    /// Acceleration per frame.
    pub accel: Cell<f32>,
    /// Whether to pierce units.
    pub pierce: Cell<bool>,
    /// Whether to pierce buildings.
    pub pierce_building: Cell<bool>,
    /// Maximum # of pierced objects.
    pub pierce_cap: Cell<i32>,
    /// Multiplier of damage decreased per health pierced.
    pub pierce_damage_factor: Cell<f32>,
    /// If positive, limits non-splash damage dealt to a fraction of the target's maximum health.
    pub max_damage_fraction: Cell<f32>,
    /// If false, this bullet isn't removed after pierceCap is exceeded. Expert usage only.
    pub remove_after_pierce: Cell<bool>,
    /// For piercing lasers, setting this to true makes it get absorbed by plastanium walls.
    pub laser_absorb: Cell<bool>,
    /// Whether this bullet is considered a laser bullet and thus absorbed by plastanium walls.
    pub laser_bullet: Cell<bool>,
    /// Life fraction at which this bullet has the best range/damage/etc. Used for lasers and continuous turrets.
    pub optimal_life_fract: Cell<f32>,
    /// Z layer to drawn on.
    pub layer: Cell<f32>,
    /// Effect shown on direct hit.
    pub hit_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Effect shown when bullet despawns.
    pub despawn_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Effect created when shooting.
    pub shoot_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Effect created when charging starts; only usable in single-shot weapons with a firstShotDelay / shotDelay.
    pub charge_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Extra smoke effect created when shooting.
    pub smoke_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Overrides the shoot sound in turrets if set. Does nothing in units, as they can't have multiple ammo types.
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// Sound made when hitting something or getting removed.
    pub hit_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// Sound made when hitting something or getting removed.
    pub despawn_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// Pitch of the sound made when hitting something
    pub hit_sound_pitch: Cell<f32>,
    /// Pitch of the sound made when hitting something
    pub hit_sound_pitch_range: Cell<f32>,
    /// Volume of the sound made when hitting something
    pub hit_sound_volume: Cell<f32>,
    /// Extra inaccuracy when firing.
    pub inaccuracy: Cell<f32>,
    /// How many bullets get created per ammo item/liquid.
    pub ammo_multiplier: Cell<f32>,
    /// Multiplied by turret reload speed to get final shoot speed.
    pub reload_multiplier: Cell<f32>,
    /// Multiplier of how much base damage is done to tiles.
    pub building_damage_multiplier: Cell<f32>,
    /// Multiplier of how much base damage is done to force shields.
    pub shield_damage_multiplier: Cell<f32>,
    /// Recoil from shooter entities.
    pub recoil: Cell<f32>,
    /// Whether to kill the shooter when this is shot. For suicide bombers.
    pub kill_shooter: Cell<bool>,
    /// Whether to instantly make the bullet disappear.
    pub instant_disappear: Cell<bool>,
    /// Damage dealt in splash. 0 to disable.
    pub splash_damage: Cell<f32>,
    /// If true, splash damage is "correctly" affected by unit hitbox size. Used for projectiles that do not collide / have splash as their main source of damage.
    pub scaled_splash_damage: Cell<bool>,
    /// Knockback in velocity.
    pub knockback: Cell<f32>,
    /// Should knockback follow the bullet's direction
    pub impact: Cell<bool>,
    /// Status effect applied on hit.
    pub status: Cell<Option<&'static crate::type_::status_effect::StatusEffect>>,
    /// Intensity of applied status effect in terms of duration.
    pub status_duration: Cell<f32>,
    /// Chance for this bullet to apply a status effect
    pub status_chance: Cell<f32>,
    /// Turret only. If false, blocks will not be targeted.
    pub target_blocks: Cell<bool>,
    /// Turret only. If false, missiles will not be targeted.
    pub target_missiles: Cell<bool>,
    /// Whether this bullet type collides with tiles.
    pub collides_tiles: Cell<bool>,
    /// Whether this bullet type collides with tiles that are of the same team.
    pub collides_team: Cell<bool>,
    /// Whether this bullet type collides with air/ground units.
    pub collides_air: Cell<bool>,
    /// Whether this bullet type collides with air/ground units.
    pub collides_ground: Cell<bool>,
    /// Whether this bullet types collides with anything at all.
    pub collides: Cell<bool>,
    /// If true, this projectile collides with non-surface floors.
    pub collide_floor: Cell<bool>,
    /// If true, this projectile collides with static walls
    pub collide_terrain: Cell<bool>,
    /// Whether velocity is inherited from the shooter.
    pub keep_velocity: Cell<bool>,
    /// If keepVelocity = true, whether to reduce lifetime proportionally to the added speed, making range consistent.
    pub scale_keep_velocity: Cell<bool>,
    /// Whether to scale lifetime (not actually velocity!) to disappear at the target position. Used for artillery.
    pub scale_life: Cell<bool>,
    /// Whether this bullet can be hit by point defense.
    pub hittable: Cell<bool>,
    /// Whether this bullet can be reflected.
    pub reflectable: Cell<bool>,
    /// Whether this projectile can be absorbed by shields.
    pub absorbable: Cell<bool>,
    /// If true, the angle param in create is ignored.
    pub ignore_spawn_angle: Cell<bool>,
    /// Chance for this bullet to be created.
    pub create_chance: Cell<f32>,
    /// Bullet range positive override.
    pub max_range: Cell<f32>,
    /// When > 0, overrides range even if smaller than base range.
    pub range_override: Cell<f32>,
    /// When used in a turret with multiple ammo types, this can be set to a non-zero value to influence range.
    pub range_change: Cell<f32>,
    /// When used in turrets with limitRange() applied, this adds extra range to the bullets that extends past targeting range. Only particularly relevant in vanilla.
    pub extra_range_margin: Cell<f32>,
    /// Range initialized in init().
    pub range: Cell<f32>,
    /// When used in a turret with multiple ammo types, this can be set to a non-zero value to influence minRange
    pub min_range_change: Cell<f32>,
    /// % of block health healed
    pub heal_percent: Cell<f32>,
    /// flat amount of block health healed
    pub heal_amount: Cell<f32>,
    /// sound played when a block is healed
    pub heal_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// volume of heal sound
    pub heal_sound_volume: Cell<f32>,
    /// Fraction of bullet damage that heals that shooter.
    pub lifesteal: Cell<f32>,
    /// Whether to make fire on impact
    pub make_fire: Cell<bool>,
    /// Whether this bullet will always hit blocks under it.
    pub hit_under: Cell<bool>,
    /// Whether to create hit effects on despawn. Forced to true if this bullet has any special effects like splash damage. Disable setDefaults to avoid override
    pub despawn_hit: Cell<bool>,
    /// If true, this bullet will create bullets when it hits anything
    pub frag_on_hit: Cell<bool>,
    /// If true, this bullet will create bullets when it despawns
    pub frag_on_despawn: Cell<bool>,
    /// If false, this bullet will not create frags when absorbed by a shield.
    pub frag_on_absorb: Cell<bool>,
    /// If true, unit armor is ignored in damage calculations.
    pub pierce_armor: Cell<bool>,
    /// Multiplies the unit/building armor used in damage calculations. Used for armor weakness, armor piercing, and anti-armor.
    pub armor_multiplier: Cell<f32>,
    /// Multiplies only the building armor used in damage calculations.
    pub block_armor_multiplier: Cell<f32>,
    /// If true, the bullet will "stick" to enemies and get deactivated on collision.
    pub sticky: Cell<bool>,
    /// Extra time added to bullet when it sticks to something.
    pub sticky_extra_lifetime: Cell<f32>,
    /// Whether status and despawnHit should automatically be set.
    pub set_defaults: Cell<bool>,
    /// Amount of shaking produced when this bullet hits something or despawns.
    pub hit_shake: Cell<f32>,
    /// Amount of shaking produced when this bullet hits something or despawns.
    pub despawn_shake: Cell<f32>,
    /// Bullet type that is created when this bullet expires.
    pub frag_bullet: Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    /// If true, frag bullets are delayed to the next frame. Fixes obscure bugs with piercing bullet types spawning frags immediately and screwing up the Damage temporary variables.
    pub delay_frags: Cell<bool>,
    /// Degree spread range of fragmentation bullets.
    pub frag_random_spread: Cell<f32>,
    /// Uniform spread between each frag bullet in degrees.
    pub frag_spread: Cell<f32>,
    /// Angle offset of fragmentation bullets.
    pub frag_angle: Cell<f32>,
    /// Number of fragmentation bullets created.
    pub frag_bullets: Cell<i32>,
    /// Random range of frag velocity as a multiplier.
    pub frag_velocity_min: Cell<f32>,
    /// Random range of frag velocity as a multiplier.
    pub frag_velocity_max: Cell<f32>,
    /// Random range of frag lifetime as a multiplier.
    pub frag_life_min: Cell<f32>,
    /// Random range of frag lifetime as a multiplier.
    pub frag_life_max: Cell<f32>,
    /// Random offset of frag bullets from the parent bullet.
    pub frag_offset_min: Cell<f32>,
    /// Random offset of frag bullets from the parent bullet.
    pub frag_offset_max: Cell<f32>,
    /// How many times this bullet can release frag bullets, if pierce = true.
    pub pierce_frag_cap: Cell<i32>,
    /// Bullet that is created at a fixed interval.
    pub interval_bullet: Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    /// Interval, in ticks, between which bullet spawn.
    pub bullet_interval: Cell<f32>,
    /// Number of bullet spawned per interval.
    pub interval_bullets: Cell<i32>,
    /// Random angle added to interval bullets.
    pub interval_random_spread: Cell<f32>,
    /// Angle spread between individual interval bullets.
    pub interval_spread: Cell<f32>,
    /// Angle offset for interval bullets.
    pub interval_angle: Cell<f32>,
    /// Use a negative value to disable interval bullet delay.
    pub interval_delay: Cell<f32>,
    /// If true, this bullet is rendered underwater. Highly experimental!
    pub underwater: Cell<bool>,
    /// Color used for hit/despawn effects.
    pub hit_color: Cell<Color>,
    /// Color used for block heal effects.
    pub heal_color: Cell<Color>,
    /// Effect emitted upon blocks that are healed.
    pub heal_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Whether to display the stats of the spawned bullet.
    pub show_stats: Cell<bool>,
    /// Random angle spread of spawn bullets.
    pub spawn_bullet_random_spread: Cell<f32>,
    /// The chance for despawn units to spawn.
    pub spawn_bullets: RefCell<Vec<&'static dyn BulletTypeT>>,
    pub spawn_unit: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
    pub despawn_unit: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
    pub despawn_unit_chance: Cell<f32>,
    /// Amount of units spawned when this bullet despawns.
    pub despawn_unit_count: Cell<i32>,
    /// Random offset distance from the original bullet despawn/hit coordinate.
    pub despawn_unit_radius: Cell<f32>,
    /// If true, units spawned when this bullet despawns face away from the bullet instead of the same direction as the bullet.
    pub face_outwards: Cell<bool>,
    /// Color of trail behind bullet.
    pub trail_color: Cell<Color>,
    /// Chance of trail effect spawning on bullet per tick.
    pub trail_chance: Cell<f32>,
    /// Uniform interval in which trail effect is spawned.
    pub trail_interval: Cell<f32>,
    /// Min velocity required for trail effect to spawn.
    pub trail_min_velocity: Cell<f32>,
    /// Trail effect that is spawned.
    pub trail_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Random offset of trail effect.
    pub trail_spread: Cell<f32>,
    /// Rotation/size parameter that is passed to trail. Usually, this controls size.
    pub trail_param: Cell<f32>,
    /// Whether the parameter passed to the trail is the bullet rotation, instead of a flat value.
    pub trail_rotation: Cell<bool>,
    /// Interpolation for trail width as function of bullet lifetime
    pub trail_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    /// Length of trail quads. Any value <= 0 disables the trail.
    pub trail_length: Cell<i32>,
    /// Width of trail, if trailLength > 0
    pub trail_width: Cell<f32>,
    /// If trailSinMag > 0, these values are applied as a sine curve to trail width.
    pub trail_sin_mag: Cell<f32>,
    /// If trailSinMag > 0, these values are applied as a sine curve to trail width.
    pub trail_sin_scl: Cell<f32>,
    /// If true, the bullet will attempt to circle around its shooting entity.
    pub circle_shooter: Cell<bool>,
    /// Radius that the bullet attempts to circle at.
    pub circle_shooter_radius: Cell<f32>,
    /// Smooth extra radius value for circling.
    pub circle_shooter_radius_smooth: Cell<f32>,
    /// Multiplier of speed that is used to adjust velocity when circling.
    pub circle_shooter_rotate_speed: Cell<f32>,
    /// Use a negative value to disable splash damage.
    pub splash_damage_radius: Cell<f32>,
    /// If true, splash damage pierces through tiles.
    pub splash_damage_pierce: Cell<bool>,
    /// Amount of fires attempted around bullet.
    pub incend_amount: Cell<i32>,
    /// Spread of fires around bullet.
    pub incend_spread: Cell<f32>,
    /// Chance of fire being created.
    pub incend_chance: Cell<f32>,
    /// Power of bullet ability. Usually a number between 0 and 1; try 0.1 as a starting point.
    pub homing_power: Cell<f32>,
    /// Range of homing effect around bullet.
    pub homing_range: Cell<f32>,
    /// Use a negative value to disable homing delay.
    pub homing_delay: Cell<f32>,
    /// Speed at which bullet rotates to follow cursor. <= 0 to disable.
    pub follow_aim_speed: Cell<f32>,
    /// Range of healing block suppression effect.
    pub suppression_range: Cell<f32>,
    /// Duration of healing block suppression effect.
    pub suppression_duration: Cell<f32>,
    /// Chance of suppression effect occurring on block, scaled down by number of blocks.
    pub suppression_effect_chance: Cell<f32>,
    /// Color used for the regenSuppressSeek effect.
    pub suppress_color: Cell<Color>,
    /// Color of lightning created by bullet.
    pub lightning_color: Cell<Color>,
    /// Number of separate lightning "roots".
    pub lightning: Cell<i32>,
    /// Length of each lightning strand.
    pub lightning_length: Cell<i32>,
    /// Extra random length added onto base length of lightning.
    pub lightning_length_rand: Cell<i32>,
    /// Use a negative value to use default bullet damage.
    pub lightning_damage: Cell<f32>,
    /// Spread of lightning, relative to bullet rotation.
    pub lightning_cone: Cell<f32>,
    /// Offset of lightning relative to bullet rotation.
    pub lightning_angle: Cell<f32>,
    /// The bullet created at lightning points.
    pub lightning_type: Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    /// Scale of bullet weave pattern. Higher -> less vibration.
    pub weave_scale: Cell<f32>,
    /// Intensity of bullet weaving. Note that this may make bullets inaccurate.
    pub weave_mag: Cell<f32>,
    /// If true, the bullet weave will randomly switch directions on spawn.
    pub weave_random: Cell<bool>,
    /// Rotation speed of the bullet velocity as it travels.
    pub rotate_speed: Cell<f32>,
    /// Number of individual puddles created.
    pub puddles: Cell<i32>,
    /// Range of puddles around bullet position.
    pub puddle_range: Cell<f32>,
    /// Liquid count of each puddle created.
    pub puddle_amount: Cell<f32>,
    /// Liquid that puddles created are made of.
    pub puddle_liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    /// Whether to display the ammo multiplayer for this bullet type in its stats.
    pub display_ammo_multiplier: Cell<bool>,
    /// If >0, this is displayed divided by the ammo multiplier.
    pub stat_liquid_consumed: Cell<f32>,
    /// Radius of light emitted by this bullet; <0 to use defaults.
    pub light_radius: Cell<f32>,
    /// Opacity of light color.
    pub light_opacity: Cell<f32>,
    /// Color of light emitted by this bullet.
    pub light_color: Cell<Color>,
    pub cached_dps: Cell<f32>,
    /// the outer object (`this`)
    pub self_bullet: Cell<Option<&'static dyn BulletTypeT>>,
    pub parts: RefCell<Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>>,
    /// Pattern used for bullets of this type, if not null (overrides the turret one).
    pub shoot_pattern: Cell<Option<&'static dyn crate::entities::pattern::shoot_pattern::ShootPatternT>>,
    /// Function for choosing which unit to target (when not closest).
    pub unit_sort: RefCell<crate::entities::units_class::Sortf>,
}

impl std::ops::Deref for BulletType {
    type Target = Content;

    fn deref(&self) -> &Content {
        &self.content
    }
}

crate::impl_content!(BulletType, content, BulletType::VT);
crate::impl_bullet_type!(BulletType);

impl BulletType {
    /// `load()`
    pub fn load_base(c: &dyn crate::ctype::content::ContentT) {
        let this = BulletType::of(c);
        for part in this.parts.borrow().iter() {
            part.turret_shading.set(false);
            part.load("");
        }
    }

    /// `draw(Bullet b)`
    pub fn draw_base(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        this.draw_trail(b);
        this.draw_parts(b);
    }

    /// `drawTrail(Bullet b)`
    pub fn draw_trail(&self, b: &dyn Bulletc) {
        use arc_core::graphics::g2d::draw::Draw;
        if self.trail_length.get() > 0 {
            if let Some(trail) = b.trail() {
                // draw below bullets
                let z = Draw::get_z();
                Draw::z(z - 0.0001);
                trail.borrow().draw(&self.trail_color.get(), self.trail_width.get());
                Draw::z(z);
            }
        }
    }

    /// `drawParts(Bullet b)`
    pub fn draw_parts(&self, b: &dyn Bulletc) {
        use crate::entities::part::draw_part::DrawPart;
        let parts = self.parts.borrow();
        if !parts.is_empty() {
            DrawPart::with_params(|params| {
                params.set(b.fin(), 0.0, 0.0, 0.0, 0.0, 0.0, b.x(), b.y(), b.rotation());
                params.life = b.fin();

                for part in parts.iter() {
                    part.draw(params);
                }
            });
        }
    }

    /// `drawLight(Bullet b)`
    pub fn draw_light_base(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        if this.light_opacity.get() <= 0.0 || this.light_radius.get() <= 0.0 {
            return;
        }
        crate::graphics::drawf::Drawf::light(b.x(), b.y(), this.light_radius.get(), &this.light_color.get(), this.light_opacity.get());
    }
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.entities.bullet.BulletType",
        get_content_type: |_| ContentType::bullet,
        load: BulletType::load_base,
        init: |c| BulletType::init_type(BulletType::of(c).this()),
        after_patch: |c| {
            let this = BulletType::of(c).this();
            this.range.set(this.calculate_range());
        },
        ..Content::VT
    };

    pub const BVT: BulletTypeVt = BulletTypeVt {
        calculate_range: BulletType::calculate_range_base,
        estimate_dps: BulletType::estimate_dps_base,
        continuous_damage: |_| -1.0,
        test_collision: BulletType::test_collision_base,
        hit_tile: BulletType::hit_tile_base,
        handle_pierce: BulletType::handle_pierce_base,
        hit: BulletType::hit_base,
        despawned: BulletType::despawned_base,
        init_bullet: BulletType::init_bullet_base,
        draw: BulletType::draw_base,
        draw_light: BulletType::draw_light_base,
        update: BulletType::update_base,
        update_bullet_interval: BulletType::update_bullet_interval_base,
        update_trail_effects: BulletType::update_trail_effects_base,
        update_trail: BulletType::update_trail_base,
        current_length: |_, _| 0.0,
        create: BulletType::create_base,
    };

    /// The fields of `BulletType()`.
    pub fn new_part() -> BulletType {
        BulletType {
            content: Content::new_part(),
            lifetime: Cell::new(40.0),
            life_scale_rand_min: Cell::new(1.0),
            life_scale_rand_max: Cell::new(1.0),
            speed: Cell::new(1.0),
            velocity_scale_rand_min: Cell::new(1.0),
            velocity_scale_rand_max: Cell::new(1.0),
            damage: Cell::new(1.0),
            hit_size: Cell::new(4.0),
            draw_size: Cell::new(40.0),
            angle_offset: Cell::new(0.0),
            random_angle_offset: Cell::new(0.0),
            drag: Cell::new(0.0),
            accel: Cell::new(0.0),
            pierce: Cell::new(false),
            pierce_building: Cell::new(false),
            pierce_cap: Cell::new(-1),
            pierce_damage_factor: Cell::new(0.0),
            max_damage_fraction: Cell::new(-1.0),
            remove_after_pierce: Cell::new(true),
            laser_absorb: Cell::new(true),
            laser_bullet: Cell::new(false),
            optimal_life_fract: Cell::new(0.0),
            layer: Cell::new(crate::graphics::layer::Layer::bullet),
            hit_effect: Cell::new(crate::content::fx::Fx::hit_bullet_small().this()),
            despawn_effect: Cell::new(crate::content::fx::Fx::hit_bullet_small().this()),
            shoot_effect: Cell::new(crate::content::fx::Fx::shoot_small().this()),
            charge_effect: Cell::new(crate::content::fx::Fx::none().this()),
            smoke_effect: Cell::new(crate::content::fx::Fx::shoot_small_smoke().this()),
            shoot_sound: RefCell::new(crate::gen_::Sounds::none()),
            hit_sound: RefCell::new(crate::gen_::Sounds::none()),
            despawn_sound: RefCell::new(crate::gen_::Sounds::none()),
            hit_sound_pitch: Cell::new(1.0),
            hit_sound_pitch_range: Cell::new(0.1),
            hit_sound_volume: Cell::new(1.0),
            inaccuracy: Cell::new(0.0),
            ammo_multiplier: Cell::new(2.0),
            reload_multiplier: Cell::new(1.0),
            building_damage_multiplier: Cell::new(1.0),
            shield_damage_multiplier: Cell::new(1.0),
            recoil: Cell::new(0.0),
            kill_shooter: Cell::new(false),
            instant_disappear: Cell::new(false),
            splash_damage: Cell::new(0.0),
            scaled_splash_damage: Cell::new(false),
            knockback: Cell::new(0.0),
            impact: Cell::new(false),
            status: Cell::new(crate::content::status_effects::StatusEffects::none_opt()),
            status_duration: Cell::new(60.0 * 8.0),
            status_chance: Cell::new(1.0),
            target_blocks: Cell::new(true),
            target_missiles: Cell::new(true),
            collides_tiles: Cell::new(true),
            collides_team: Cell::new(false),
            collides_air: Cell::new(true),
            collides_ground: Cell::new(true),
            collides: Cell::new(true),
            collide_floor: Cell::new(false),
            collide_terrain: Cell::new(false),
            keep_velocity: Cell::new(true),
            scale_keep_velocity: Cell::new(false),
            scale_life: Cell::new(false),
            hittable: Cell::new(true),
            reflectable: Cell::new(true),
            absorbable: Cell::new(true),
            ignore_spawn_angle: Cell::new(false),
            create_chance: Cell::new(1.0),
            max_range: Cell::new(-1.0),
            range_override: Cell::new(-1.0),
            range_change: Cell::new(0.0),
            extra_range_margin: Cell::new(0.0),
            range: Cell::new(0.0),
            min_range_change: Cell::new(0.0),
            heal_percent: Cell::new(0.0),
            heal_amount: Cell::new(0.0),
            heal_sound: RefCell::new(crate::gen_::Sounds::blockHeal()),
            heal_sound_volume: Cell::new(0.9),
            lifesteal: Cell::new(0.0),
            make_fire: Cell::new(false),
            hit_under: Cell::new(false),
            despawn_hit: Cell::new(false),
            frag_on_hit: Cell::new(true),
            frag_on_despawn: Cell::new(true),
            frag_on_absorb: Cell::new(true),
            pierce_armor: Cell::new(false),
            armor_multiplier: Cell::new(1.0),
            block_armor_multiplier: Cell::new(1.0),
            sticky: Cell::new(false),
            sticky_extra_lifetime: Cell::new(0.0),
            set_defaults: Cell::new(true),
            hit_shake: Cell::new(0.0),
            despawn_shake: Cell::new(0.0),
            frag_bullet: Cell::new(None),
            delay_frags: Cell::new(false),
            frag_random_spread: Cell::new(360.0),
            frag_spread: Cell::new(0.0),
            frag_angle: Cell::new(0.0),
            frag_bullets: Cell::new(9),
            frag_velocity_min: Cell::new(0.2),
            frag_velocity_max: Cell::new(1.0),
            frag_life_min: Cell::new(1.0),
            frag_life_max: Cell::new(1.0),
            frag_offset_min: Cell::new(1.0),
            frag_offset_max: Cell::new(7.0),
            pierce_frag_cap: Cell::new(-1),
            interval_bullet: Cell::new(None),
            bullet_interval: Cell::new(20.0),
            interval_bullets: Cell::new(1),
            interval_random_spread: Cell::new(360.0),
            interval_spread: Cell::new(0.0),
            interval_angle: Cell::new(0.0),
            interval_delay: Cell::new(-1.0),
            underwater: Cell::new(false),
            hit_color: Cell::new(Color::white),
            heal_color: Cell::new(crate::graphics::pal::Pal::heal),
            heal_effect: Cell::new(crate::content::fx::Fx::heal_block_full().this()),
            show_stats: Cell::new(false),
            spawn_bullet_random_spread: Cell::new(0.0),
            spawn_bullets: RefCell::new(Vec::new()),
            spawn_unit: Cell::new(None),
            despawn_unit: Cell::new(None),
            despawn_unit_chance: Cell::new(1.0),
            despawn_unit_count: Cell::new(1),
            despawn_unit_radius: Cell::new(0.1),
            face_outwards: Cell::new(false),
            trail_color: Cell::new(crate::graphics::pal::Pal::missileYellowBack),
            trail_chance: Cell::new(-0.0001),
            trail_interval: Cell::new(0.0),
            trail_min_velocity: Cell::new(0.0),
            trail_effect: Cell::new(crate::content::fx::Fx::missile_trail().this()),
            trail_spread: Cell::new(0.0),
            trail_param: Cell::new(2.0),
            trail_rotation: Cell::new(false),
            trail_interp: Cell::new(&arc_core::math::interp::one),
            trail_length: Cell::new(-1),
            trail_width: Cell::new(2.0),
            trail_sin_mag: Cell::new(0.0),
            trail_sin_scl: Cell::new(3.0),
            circle_shooter: Cell::new(false),
            circle_shooter_radius: Cell::new(13.0),
            circle_shooter_radius_smooth: Cell::new(10.0),
            circle_shooter_rotate_speed: Cell::new(0.3),
            splash_damage_radius: Cell::new(-1.0),
            splash_damage_pierce: Cell::new(false),
            incend_amount: Cell::new(0),
            incend_spread: Cell::new(8.0),
            incend_chance: Cell::new(1.0),
            homing_power: Cell::new(0.0),
            homing_range: Cell::new(50.0),
            homing_delay: Cell::new(-1.0),
            follow_aim_speed: Cell::new(0.0),
            suppression_range: Cell::new(-1.0),
            suppression_duration: Cell::new(60.0 * 8.0),
            suppression_effect_chance: Cell::new(50.0),
            suppress_color: Cell::new(crate::graphics::pal::Pal::sapBullet),
            lightning_color: Cell::new(crate::graphics::pal::Pal::surge),
            lightning: Cell::new(0),
            lightning_length: Cell::new(5),
            lightning_length_rand: Cell::new(0),
            lightning_damage: Cell::new(-1.0),
            lightning_cone: Cell::new(360.0),
            lightning_angle: Cell::new(0.0),
            lightning_type: Cell::new(None),
            weave_scale: Cell::new(1.0),
            weave_mag: Cell::new(0.0),
            weave_random: Cell::new(true),
            rotate_speed: Cell::new(0.0),
            puddles: Cell::new(0),
            puddle_range: Cell::new(0.0),
            puddle_amount: Cell::new(5.0),
            puddle_liquid: Cell::new(crate::content::liquids::Liquids::water_opt()),
            display_ammo_multiplier: Cell::new(true),
            stat_liquid_consumed: Cell::new(0.0),
            light_radius: Cell::new(-1.0),
            light_opacity: Cell::new(0.3),
            light_color: Cell::new(crate::graphics::pal::Pal::powerLight),
            cached_dps: Cell::new(-1.0),
            self_bullet: Cell::new(None),
            parts: RefCell::new(Vec::new()),
            shoot_pattern: Cell::new(None),
            unit_sort: RefCell::new(crate::entities::unit_sorts::UnitSorts::closest()),
        }
    }

    /// The fields and the constructor body of `BulletType(float speed, float damage)`.
    pub fn new_part_speed_damage(speed: f32, damage: f32) -> BulletType {
        let this = Self::new_part();
        this.speed.set(speed);
        this.damage.set(damage);
        this
    }

    /// The constructor body, for this class and its subclasses.
    pub fn init(this: &'static dyn BulletTypeT) {
        Content::init(this);
        this.bullet_type().self_bullet.set(Some(this));
    }

    /// `BulletType()`
    pub fn new() -> &'static BulletType {
        let b = leak(Self::new_part());
        Self::init(b);
        b
    }

    /// `BulletType(float speed, float damage)`
    pub fn new_speed_damage(speed: f32, damage: f32) -> &'static BulletType {
        let b = leak(Self::new_part_speed_damage(speed, damage));
        Self::init(b);
        b
    }

    /// `copy()`: a clone of this bullet type registered as new content.
    pub fn copy(&self) -> &'static dyn BulletTypeT {
        let copy = self.this().clone_leak();
        let content = crate::vars::Vars::content();
        copy.content().id.set(content.get_by(copy.get_content_type()).len() as i16);
        copy.content().self_ref.set(Some(copy));
        copy.bullet_type().self_bullet.set(Some(copy));
        content.handle_content(copy);
        copy
    }

    /// This bullet type as the outer object (`this`).
    pub fn this(&self) -> &'static dyn BulletTypeT {
        self.self_bullet.get().unwrap_or_else(|| panic!("bullet type used before its constructor ran"))
    }

    /// The bullet type of a content object (`(BulletType)content`).
    pub fn of(this: &dyn ContentT) -> &BulletType {
        this.find_class::<BulletType>().unwrap()
    }
}

impl dyn BulletTypeT {
    /// `draw(Bullet b)`
    pub fn draw(&self, b: &dyn Bulletc) {
        (self.bvt().draw)(self, b)
    }

    /// `drawLight(Bullet b)`
    pub fn draw_light(&self, b: &dyn Bulletc) {
        (self.bvt().draw_light)(self, b)
    }

    /// The `T` part of this object (`(T)this`), walking the embedded superclass parts.
    pub fn part<T: 'static>(&self) -> &T {
        (self as &dyn ContentT).find_class::<T>().unwrap_or_else(|| panic!("ClassCastException: {}", std::any::type_name::<T>()))
    }

    /// `calculateRange()`
    pub fn calculate_range(&self) -> f32 {
        (self.bvt().calculate_range)(self)
    }

    /// `estimateDPS()`
    pub fn estimate_dps(&self) -> f32 {
        (self.bvt().estimate_dps)(self)
    }

    /// `continuousDamage()`
    pub fn continuous_damage(&self) -> f32 {
        (self.bvt().continuous_damage)(self)
    }

    /// `heals()`
    pub fn heals(&self) -> bool {
        self.heal_percent.get() > 0.0 || self.heal_amount.get() > 0.0
    }

    /// `testCollision(Bullet bullet, Building tile)`
    pub fn test_collision(&self, bullet: &Rc<dyn Bulletc>, tile: &Rc<dyn Buildingc>) -> bool {
        (self.bvt().test_collision)(self, bullet, tile)
    }

    /// `hitTile(Bullet b, Building build, float x, float y, float initialHealth, boolean direct)`
    pub fn hit_tile(&self, b: &Rc<dyn Bulletc>, build: &Rc<dyn Buildingc>, x: f32, y: f32, initial_health: f32, direct: bool) {
        (self.bvt().hit_tile)(self, b, build, x, y, initial_health, direct)
    }

    /// `handlePierce(Bullet b, float initialHealth, float x, float y)`
    pub fn handle_pierce(&self, b: &Rc<dyn Bulletc>, initial_health: f32, x: f32, y: f32) {
        (self.bvt().handle_pierce)(self, b, initial_health, x, y)
    }

    /// `hit(Bullet b)`
    pub fn hit_bullet(&self, b: &Rc<dyn Bulletc>) {
        self.hit(b, b.x(), b.y(), true);
    }

    /// `hit(Bullet b, float x, float y)`
    pub fn hit_xy(&self, b: &Rc<dyn Bulletc>, x: f32, y: f32) {
        self.hit(b, x, y, true);
    }

    /// `hit(Bullet b, float x, float y, boolean createFrags)`
    pub fn hit(&self, b: &Rc<dyn Bulletc>, x: f32, y: f32, create_frags: bool) {
        (self.bvt().hit)(self, b, x, y, create_frags)
    }

    /// `despawned(Bullet b)`
    pub fn despawned(&self, b: &Rc<dyn Bulletc>) {
        (self.bvt().despawned)(self, b)
    }

    /// `init(Bullet b)`
    pub fn init_bullet(&self, b: &Rc<dyn Bulletc>) {
        (self.bvt().init_bullet)(self, b)
    }

    /// `currentLength(Bullet b)`
    pub fn current_length(&self, b: &Rc<dyn Bulletc>) -> f32 {
        (self.bvt().current_length)(self, b)
    }

    /// `update(Bullet b)`
    pub fn update(&self, b: &Rc<dyn Bulletc>) {
        (self.bvt().update)(self, b)
    }

    /// `updateBulletInterval(Bullet b)`
    pub fn update_bullet_interval(&self, b: &Rc<dyn Bulletc>) {
        (self.bvt().update_bullet_interval)(self, b)
    }

    /// `updateTrailEffects(Bullet b)`
    pub fn update_trail_effects(&self, b: &Rc<dyn Bulletc>) {
        (self.bvt().update_trail_effects)(self, b)
    }

    /// `updateTrail(Bullet b)`
    pub fn update_trail(&self, b: &Rc<dyn Bulletc>) {
        (self.bvt().update_trail)(self, b)
    }

    /// `create(Entityc owner, Entityc shooter, Team team, float x, float y, float angle, float damage, float velocityScl,
    /// float lifetimeScl, Object data, Mover mover, float aimX, float aimY, Teamc target)`
    pub fn create_full(&self, args: CreateArgs) -> Option<Rc<dyn Bulletc>> {
        (self.bvt().create)(self, args)
    }

    /// `create(Teamc owner, float x, float y, float angle)`
    pub fn create_teamc(&self, owner: &Rc<dyn Teamc>, x: f32, y: f32, angle: f32) -> Option<Rc<dyn Bulletc>> {
        self.create_angle(Some(owner.clone() as Rc<dyn Entityc>), owner.team(), x, y, angle)
    }

    /// `create(Entityc owner, Team team, float x, float y, float angle)`
    pub fn create_angle(&self, owner: Option<Rc<dyn Entityc>>, team: &'static Team, x: f32, y: f32, angle: f32) -> Option<Rc<dyn Bulletc>> {
        self.create_scl(owner, team, x, y, angle, 1.0)
    }

    /// `create(Entityc owner, Team team, float x, float y, float angle, float velocityScl)`
    pub fn create_scl(&self, owner: Option<Rc<dyn Entityc>>, team: &'static Team, x: f32, y: f32, angle: f32, velocity_scl: f32) -> Option<Rc<dyn Bulletc>> {
        self.create_data(owner, team, x, y, angle, -1.0, velocity_scl, 1.0, None)
    }

    /// `create(Entityc owner, Team team, float x, float y, float angle, float velocityScl, float lifetimeScl)`
    pub fn create_scl_life(&self, owner: Option<Rc<dyn Entityc>>, team: &'static Team, x: f32, y: f32, angle: f32, velocity_scl: f32, lifetime_scl: f32) -> Option<Rc<dyn Bulletc>> {
        self.create_data(owner, team, x, y, angle, -1.0, velocity_scl, lifetime_scl, None)
    }

    /// `create(Entityc owner, Team team, float x, float y, float angle, float velocityScl, float lifetimeScl, Mover mover)`
    #[allow(clippy::too_many_arguments)]
    pub fn create_scl_life_mover(&self, owner: Option<Rc<dyn Entityc>>, team: &'static Team, x: f32, y: f32, angle: f32, velocity_scl: f32, lifetime_scl: f32, mover: Option<Mover>) -> Option<Rc<dyn Bulletc>> {
        self.create_data_mover(owner, team, x, y, angle, -1.0, velocity_scl, lifetime_scl, None, mover)
    }

    /// `create(Bullet parent, float x, float y, float angle)`
    pub fn create_parent(&self, parent: &Rc<dyn Bulletc>, x: f32, y: f32, angle: f32) -> Option<Rc<dyn Bulletc>> {
        self.create_parent_scl_life(parent, x, y, angle, 1.0, 1.0)
    }

    /// `create(Bullet parent, float x, float y, float angle, float velocityScl, float lifeScale)`
    pub fn create_parent_scl_life(&self, parent: &Rc<dyn Bulletc>, x: f32, y: f32, angle: f32, velocity_scl: f32, life_scale: f32) -> Option<Rc<dyn Bulletc>> {
        self.create_full(CreateArgs {
            owner: parent.owner(),
            shooter: parent.shooter(),
            team: parent.team(),
            x,
            y,
            angle,
            damage: -1.0,
            velocity_scl,
            lifetime_scl: life_scale,
            data: None,
            mover: None,
            aim_x: -1.0,
            aim_y: -1.0,
            target: None,
        })
    }

    /// `create(Bullet parent, float x, float y, float angle, float velocityScl)`
    pub fn create_parent_scl(&self, parent: &Rc<dyn Bulletc>, x: f32, y: f32, angle: f32, velocity_scl: f32) -> Option<Rc<dyn Bulletc>> {
        self.create_parent_scl_life(parent, x, y, angle, velocity_scl, 1.0)
    }

    /// `create(Entityc owner, Team team, float x, float y, float angle, float damage, float velocityScl, float lifetimeScl, Object data)`
    #[allow(clippy::too_many_arguments)]
    pub fn create_data(&self, owner: Option<Rc<dyn Entityc>>, team: &'static Team, x: f32, y: f32, angle: f32, damage: f32, velocity_scl: f32, lifetime_scl: f32, data: Option<AnyObj>) -> Option<Rc<dyn Bulletc>> {
        self.create_data_mover(owner, team, x, y, angle, damage, velocity_scl, lifetime_scl, data, None)
    }

    /// `create(Entityc owner, Team team, float x, float y, float angle, float damage, float velocityScl, float lifetimeScl, Object data, Mover mover)`
    #[allow(clippy::too_many_arguments)]
    pub fn create_data_mover(&self, owner: Option<Rc<dyn Entityc>>, team: &'static Team, x: f32, y: f32, angle: f32, damage: f32, velocity_scl: f32, lifetime_scl: f32, data: Option<AnyObj>, mover: Option<Mover>) -> Option<Rc<dyn Bulletc>> {
        self.create_aim(owner, team, x, y, angle, damage, velocity_scl, lifetime_scl, data, mover, -1.0, -1.0)
    }

    /// `create(Entityc owner, Team team, float x, float y, float angle, float damage, float velocityScl, float lifetimeScl, Object data, Mover mover, float aimX, float aimY)`
    #[allow(clippy::too_many_arguments)]
    pub fn create_aim(&self, owner: Option<Rc<dyn Entityc>>, team: &'static Team, x: f32, y: f32, angle: f32, damage: f32, velocity_scl: f32, lifetime_scl: f32, data: Option<AnyObj>, mover: Option<Mover>, aim_x: f32, aim_y: f32) -> Option<Rc<dyn Bulletc>> {
        let shooter = owner.clone();
        self.create_shooter(owner, shooter, team, x, y, angle, damage, velocity_scl, lifetime_scl, data, mover, aim_x, aim_y)
    }

    /// `create(Entityc owner, Entityc shooter, Team team, float x, float y, float angle, float damage, float velocityScl, float lifetimeScl, Object data, Mover mover, float aimX, float aimY)`
    #[allow(clippy::too_many_arguments)]
    pub fn create_shooter(&self, owner: Option<Rc<dyn Entityc>>, shooter: Option<Rc<dyn Entityc>>, team: &'static Team, x: f32, y: f32, angle: f32, damage: f32, velocity_scl: f32, lifetime_scl: f32, data: Option<AnyObj>, mover: Option<Mover>, aim_x: f32, aim_y: f32) -> Option<Rc<dyn Bulletc>> {
        self.create_full(CreateArgs { owner, shooter, team, x, y, angle, damage, velocity_scl, lifetime_scl, data, mover, aim_x, aim_y, target: None })
    }

    /// `createNet(Team team, float x, float y, float angle, float damage, float velocityScl, float lifetimeScl)`
    pub fn create_net(&self, team: &'static Team, x: f32, y: f32, angle: f32, damage: f32, velocity_scl: f32, lifetime_scl: f32) {
        crate::gen_::call::Call::create_bullet(Some(self.this()), Some(team), x, y, angle, damage, velocity_scl, lifetime_scl);
    }

    /// `hitEntity(Bullet b, Hitboxc entity, float health)`
    pub fn hit_entity(&self, b: &Rc<dyn Bulletc>, entity: &Rc<dyn Hitboxc>, health: f32) {
        BulletType::hit_entity_base(self, b, entity, health)
    }

    /// `createFrags(Bullet b, float x, float y)`
    pub fn create_frags(&self, b: &Rc<dyn Bulletc>, x: f32, y: f32) {
        BulletType::create_frags_base(self, b, x, y)
    }
}

impl BulletType {
    /// `BulletType.init()`: the content init (`ContentVt.init`) body; subclasses reach it as `super.init()`.
    pub fn init_type(this: &dyn BulletTypeT) {
        if this.pierce_cap.get() >= 1 {
            this.pierce.set(true);
            // pierceBuilding is not enabled by default, because a bullet may want to *not* pierce buildings
        }

        if this.set_defaults.get() {
            if this.lightning.get() > 0 && this.status.get().is_none_or(|s| std::ptr::eq(s, StatusEffects::none())) {
                this.status.set(StatusEffects::shocked_opt());
            }

            if this.frag_bullet.get().is_some() || this.splash_damage_radius.get() > 0.0 || this.lightning.get() > 0 {
                this.despawn_hit.set(true);
            }
        }

        if let Some(frag) = this.frag_bullet.get() {
            frag.keep_velocity.set(false);
            frag.scale_keep_velocity.set(false);
        }

        if this.lightning_type.get().is_none() {
            this.lightning_type.set(Some(if !this.collides_air.get() {
                crate::content::bullets::Bullets::damage_lightning_ground()
            } else if !this.collides_ground.get() {
                crate::content::bullets::Bullets::damage_lightning_air()
            } else {
                crate::content::bullets::Bullets::damage_lightning()
            }));
        }

        if this.light_radius.get() <= -1.0 {
            this.light_radius.set(java_fmax(18.0, this.hit_size.get() * 5.0));
        }

        this.draw_size.set(java_fmax(this.draw_size.get(), this.trail_length.get() as f32 * this.speed.get() * 2.0));
        this.range.set(this.calculate_range());
    }

    /// `calculateRange()`
    pub fn calculate_range_base(this: &dyn BulletTypeT) -> f32 {
        if this.range_override.get() > 0.0 {
            return this.range_override.get();
        }
        if let Some(u) = this.spawn_unit.get() {
            return u.lifetime.get() * u.speed.get();
        }
        if let Some(u) = this.despawn_unit.get() {
            return u.lifetime.get() * u.speed.get();
        }
        let drag = this.drag.get();
        let speed = this.speed.get();
        let lifetime = this.lifetime.get();
        java_fmax(
            if Mathf::zero(drag) { speed * lifetime } else { speed * (1.0 - Mathf::pow(1.0 - drag, lifetime)) / drag },
            this.max_range.get(),
        )
    }

    /// `estimateDPS()`: estimated damage per shot. this can be very inaccurate.
    pub fn estimate_dps_base(this: &dyn BulletTypeT) -> f32 {
        if this.cached_dps.get() >= 0.0 {
            return this.cached_dps.get();
        }

        if let Some(u) = this.spawn_unit.get() {
            return u.estimate_dps();
        }
        if let Some(u) = this.despawn_unit.get() {
            return u.estimate_dps();
        }

        let pierce_mul = if this.pierce.get() {
            if this.pierce_cap.get() == -1 {
                2.0
            } else {
                Mathf::clamp(this.pierce_cap.get() as f32, 1.0, 2.0)
            }
        } else {
            1.0
        };
        let mut sum = (this.damage.get() + this.splash_damage.get() * 0.75) * pierce_mul;
        if let Some(frag) = this.frag_bullet.get() {
            if !std::ptr::addr_eq(frag as *const dyn BulletTypeT, this as *const dyn BulletTypeT) {
                sum += frag.estimate_dps() * this.frag_bullets.get() as f32 / 2.0;
            }
        }
        for other in this.spawn_bullets.borrow().iter() {
            sum += other.estimate_dps();
        }
        this.cached_dps.set(sum);
        sum
    }

    /// `testCollision(Bullet bullet, Building tile)`
    pub fn test_collision_base(this: &dyn BulletTypeT, bullet: &Rc<dyn Bulletc>, tile: &Rc<dyn Buildingc>) -> bool {
        !this.heals() || !std::ptr::eq(tile.team(), bullet.team()) || tile.healthf() < 1.0
    }

    /// If direct is false, this is an indirect hit and the tile was already damaged.
    /// `hitTile(Bullet b, Building build, float x, float y, float initialHealth, boolean direct)`
    pub fn hit_tile_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, build: &Rc<dyn Buildingc>, x: f32, y: f32, initial_health: f32, direct: bool) {
        if this.make_fire.get() && !std::ptr::eq(build.team(), b.team()) {
            Fires::create(Some(&build.tile()));
        }

        if this.heals() && std::ptr::eq(build.team(), b.team()) && (build.block() as &dyn ContentT).find_class::<ConstructBlock>().is_none() {
            this.heal_effect.get().at_full(build.x(), build.y(), 0.0, this.heal_color.get(), Some(Rc::new(build.block())));
            build.heal_amount(this.heal_percent.get() / 100.0 * build.max_health() + this.heal_amount.get());
            this.heal_sound.borrow().at_pos_volume(&**build, 1.0 + Mathf::range(0.1), this.heal_sound_volume.get());

            this.hit_bullet(b);
        } else if !std::ptr::eq(build.team(), b.team()) && direct {
            this.hit_bullet(b);

            if this.lifesteal.get() > 0.0 {
                if let Some(o) = b.owner().and_then(|o| o.rc_healthc()) {
                    let result = java_fmax(java_fmin(build.health(), this.damage.get()), 0.0);
                    o.heal_amount(result * this.lifesteal.get());
                }
            }
        }

        this.handle_pierce(b, initial_health, x, y);
    }

    /// `hitEntity(Bullet b, Hitboxc entity, float health)`
    pub fn hit_entity_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, entity: &Rc<dyn Hitboxc>, mut health: f32) {
        let was_dead = entity.rc_unitc().is_some_and(|u| u.dead());

        if let Some(h) = entity.rc_healthc() {
            let mut damage = b.damage();
            let shield = entity.rc_shieldc().map_or(0.0, |s| java_fmax(s.shield(), 0.0));
            if this.max_damage_fraction.get() > 0.0 {
                let cap = h.max_health() * this.max_damage_fraction.get() + shield;
                damage = java_fmin(damage, cap);
                // cap health to effective health for handlePierce to handle it properly
                health = java_fmin(health, cap);
            } else {
                health += shield;
            }
            if this.lifesteal.get() > 0.0 {
                if let Some(o) = b.owner().and_then(|o| o.rc_healthc()) {
                    let result = java_fmax(java_fmin(h.health(), damage), 0.0);
                    o.heal_amount(result * this.lifesteal.get());
                }
            }
            if this.pierce_armor.get() {
                h.damage_pierce(damage);
            } else if this.armor_multiplier.get() != 1.0 {
                h.damage_armor_mult(damage, this.armor_multiplier.get());
            } else {
                h.damage(damage);
            }
        }

        if let Some(unit) = entity.rc_unitc() {
            if unit.type_().knockback_multiplier.get() > 0.0 {
                let mut v3 = Vec2::new(unit.x() - b.x(), unit.y() - b.y());
                v3.nor().scl(this.knockback.get() * 80.0 * unit.type_().knockback_multiplier.get());
                if this.impact.get() {
                    v3.set_angle(b.rotation() + if this.knockback.get() < 0.0 { 180.0 } else { 0.0 });
                }
                unit.impulse_vec(v3);
            }

            if Mathf::chance(this.status_chance.get() as f64) {
                if let Some(status) = this.status.get() {
                    unit.apply_duration(status, this.status_duration.get());
                }
            }

            Events::fire(&UnitDamageEvent { unit: unit.clone(), bullet: b.clone() });
        }

        if !was_dead {
            if let Some(unit) = entity.rc_unitc() {
                if unit.dead() {
                    Events::fire(&UnitBulletDestroyEvent { unit: unit.clone(), bullet: b.clone() });
                }
            }
        }

        this.handle_pierce(b, health, entity.x(), entity.y());
    }

    /// `handlePierce(Bullet b, float initialHealth, float x, float y)`
    pub fn handle_pierce_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, initial_health: f32, _x: f32, _y: f32) {
        let factor = this.pierce_damage_factor.get();
        let sub = if Mathf::zero(factor) { 0.0 } else { java_fmax(initial_health * factor, 0.0) };
        // subtract health from each consecutive pierce
        b.set_damage(b.damage() - if sub.is_nan() { b.damage() } else { java_fmin(b.damage(), sub) });

        if this.remove_after_pierce.get() && b.damage() <= 0.0 {
            b.set_hit(true);
            b.remove();
        }
    }

    /// `damageMultiplier(Bullet b)`
    pub fn damage_multiplier<B: Bulletc + ?Sized>(b: &B) -> f32 {
        if let Some(owner) = b.owner() {
            if let Some(u) = owner.rc_unitc() {
                return u.damage_multiplier() * Vars::state().rules.unit_damage(b.team());
            }
            if owner.rc_buildingc().is_some() {
                return Vars::state().rules.block_damage(b.team());
            }
        }

        1.0
    }

    /// `hit(Bullet b, float x, float y, boolean createFrags)`
    pub fn hit_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, x: f32, y: f32, create_frags: bool) {
        this.hit_effect.get().at_rot_color(x, y, b.rotation(), this.hit_color.get());
        this.hit_sound.borrow().at_volume(x, y, this.hit_sound_pitch.get() + Mathf::range(this.hit_sound_pitch_range.get()), this.hit_sound_volume.get());

        Effect::shake(this.hit_shake.get(), this.hit_shake.get(), &**b);

        if create_frags && this.frag_on_hit.get() {
            let delayed = this.frag_bullet.get().is_some_and(|f| f.delay_frags.get());
            if this.delay_frags.get() && delayed {
                let b = b.clone();
                let this = this.this();
                Time::run(0.0, move || this.create_frags(&b, x, y));
            } else {
                this.create_frags(b, x, y);
            }
        }
        Self::create_puddles(this, b, x, y);
        Self::create_incend(this, b, x, y);
        Self::create_units(this, b, x, y);

        if this.suppression_range.get() > 0.0 {
            // bullets are pooled, require separate Vec2 instance
            Damage::apply_suppression(
                b.team(),
                b.x(),
                b.y(),
                this.suppression_range.get(),
                this.suppression_duration.get(),
                0.0,
                this.suppression_effect_chance.get(),
                Some(Rc::new(Vec2::new(b.x(), b.y()))),
                this.suppress_color.get(),
            );
        }

        Self::create_splash_damage(this, b, x, y);

        for _ in 0..this.lightning.get() {
            let ld = this.lightning_damage.get();
            Lightning::create_bullet(
                b,
                this.lightning_color.get(),
                if ld < 0.0 { this.damage.get() } else { ld },
                b.x(),
                b.y(),
                b.rotation() + Mathf::range(this.lightning_cone.get() / 2.0) + this.lightning_angle.get(),
                this.lightning_length.get() + Mathf::random_int(this.lightning_length_rand.get()),
            );
        }
    }

    /// `createIncend(Bullet b, float x, float y)`
    pub fn create_incend(this: &dyn BulletTypeT, _b: &Rc<dyn Bulletc>, x: f32, y: f32) {
        if this.incend_chance.get() > 0.0 && Mathf::chance(this.incend_chance.get() as f64) {
            Damage::create_incend(x, y, this.incend_spread.get(), this.incend_amount.get());
        }
    }

    /// `createPuddles(Bullet b, float x, float y)`
    pub fn create_puddles(this: &dyn BulletTypeT, _b: &Rc<dyn Bulletc>, x: f32, y: f32) {
        if let Some(liquid) = this.puddle_liquid.get() {
            if this.puddles.get() > 0 {
                for _ in 0..this.puddles.get() {
                    let tile = Vars::world().tile_world(x + Mathf::range(this.puddle_range.get()), y + Mathf::range(this.puddle_range.get()));
                    if let Some(tile) = tile {
                        Puddles::deposit(&tile, liquid, this.puddle_amount.get());
                    }
                }
            }
        }
    }

    /// `createSplashDamage(Bullet b, float x, float y)`
    pub fn create_splash_damage(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, x: f32, y: f32) {
        if this.splash_damage_radius.get() > 0.0 && !b.absorbed() {
            Damage::damage_armor(
                Some(b.team()),
                x,
                y,
                this.splash_damage_radius.get(),
                this.splash_damage.get() * b.damage_multiplier(),
                this.splash_damage_pierce.get(),
                this.collides_air.get(),
                this.collides_ground.get(),
                this.scaled_splash_damage.get(),
                Some(b),
                this.armor_multiplier.get(),
            );

            if let Some(status) = this.status.get() {
                if !std::ptr::eq(status, StatusEffects::none()) {
                    Damage::status_chance(
                        Some(b.team()),
                        x,
                        y,
                        this.splash_damage_radius.get(),
                        status,
                        this.status_duration.get(),
                        this.collides_air.get(),
                        this.collides_ground.get(),
                        this.status_chance.get(),
                    );
                }
            }

            if this.heals() {
                let team = b.team();
                let heal_effect = this.heal_effect.get();
                let heal_color = this.heal_color.get();
                let hp = this.heal_percent.get();
                let ha = this.heal_amount.get();
                Vars::indexer().each_block(Some(team), x, y, this.splash_damage_radius.get(), |other| other.damaged(), |other| {
                    heal_effect.at_full(other.x(), other.y(), 0.0, heal_color, Some(Rc::new(other.block())));
                    other.heal_amount(hp / 100.0 * other.max_health() + ha);
                });
            }

            if this.make_fire.get() {
                let team = b.team();
                Vars::indexer().each_block(None, x, y, this.splash_damage_radius.get(), |other| !std::ptr::eq(other.team(), team), |other| {
                    Fires::create(Some(&other.tile()));
                });
            }
        }
    }

    /// `createFrags(Bullet b, float x, float y)`
    pub fn create_frags_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, x: f32, y: f32) {
        if let Some(frag) = this.frag_bullet.get() {
            if (this.frag_on_absorb.get() || !b.absorbed()) && (this.pierce_frag_cap.get() < 0 || b.frags() < this.pierce_frag_cap.get()) {
                let n = this.frag_bullets.get();
                for i in 0..n {
                    let len = Mathf::random_range(this.frag_offset_min.get(), this.frag_offset_max.get());
                    let a = b.rotation() + Mathf::range(this.frag_random_spread.get() / 2.0) + this.frag_angle.get() + this.frag_spread.get() * i as f32
                        - (n - 1) as f32 * this.frag_spread.get() / 2.0;
                    frag.create_parent_scl_life(
                        b,
                        x + Angles::trnsx(a, len),
                        y + Angles::trnsy(a, len),
                        a,
                        Mathf::random_range(this.frag_velocity_min.get(), this.frag_velocity_max.get()),
                        Mathf::random_range(this.frag_life_min.get(), this.frag_life_max.get()),
                    );
                }
                b.set_frags(b.frags() + 1);
            }
        }
    }

    /// `createUnits(Bullet b, float x, float y)`
    pub fn create_units(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, x: f32, y: f32) {
        if !Vars::net().client() {
            if let Some(du) = this.despawn_unit.get() {
                if Mathf::chance(this.despawn_unit_chance.get() as f64) {
                    for _ in 0..this.despawn_unit_count.get() {
                        let mut v1 = Vec2::default();
                        v1.rnd(Mathf::random_f(this.despawn_unit_radius.get()));
                        let u = du.spawn(b.team(), x + v1.x, y + v1.y);
                        u.set_rotation(if this.face_outwards.get() { v1.angle() } else { b.rotation() });
                        Units::notify_unit_spawn(&u);
                    }
                }
            }
        }
    }

    /// Called when the bullet reaches the end of its lifetime or is destroyed by something external.
    /// `despawned(Bullet b)`
    pub fn despawned_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        if this.despawn_hit.get() {
            this.hit(b, b.x(), b.y(), false);
        } else {
            Self::create_units(this, b, b.x(), b.y());
        }

        this.despawn_effect.get().at_rot_color(b.x(), b.y(), b.rotation(), this.hit_color.get());
        this.despawn_sound.borrow().at_pos_pitch(&**b, 1.0 + Mathf::range(this.hit_sound_pitch_range.get()));

        Effect::shake(this.despawn_shake.get(), this.despawn_shake.get(), &**b);
    }

    /// Called when the bullet is removed for any reason.
    /// `removed(Bullet b)`
    pub fn removed(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        if this.trail_length.get() > 0 {
            if let Some(trail) = b.trail() {
                if trail.borrow().size() > 0 {
                    let copy = trail.borrow().copy();
                    crate::content::fx::Fx::trail_fade().at_full(b.x(), b.y(), this.trail_width.get(), this.trail_color.get(), Some(Rc::new(std::cell::RefCell::new(copy))));
                }
            }
        }

        if b.frags() == 0 && this.frag_on_despawn.get() {
            if this.frag_bullet.get().is_some() {
                this.create_frags(b, b.x(), b.y());
            }
        }
    }

    /// `buildingDamage(Bullet b)`
    pub fn building_damage(this: &dyn BulletTypeT, b: &dyn Bulletc) -> f32 {
        let _ = this;
        b.damage() * b.building_damage_multiplier()
    }

    /// `shieldDamage(Bullet b)`
    pub fn shield_damage(this: &dyn BulletTypeT, b: &dyn Bulletc) -> f32 {
        b.damage() * this.shield_damage_multiplier.get()
    }

    /// `init(Bullet b)`
    pub fn init_bullet_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        if this.kill_shooter.get() {
            if let Some(h) = b.owner().and_then(|o| o.rc_healthc()) {
                if !h.dead() {
                    h.kill();
                }
            }
        }

        if this.instant_disappear.get() {
            b.set_time(this.lifetime.get() + 1.0);
        }

        let spawn: Vec<&'static dyn BulletTypeT> = this.spawn_bullets.borrow().clone();
        for bullet in spawn {
            bullet.create_parent(b, b.x(), b.y(), b.rotation() + Mathf::range(this.spawn_bullet_random_spread.get()));
        }
    }

    /// `update(Bullet b)`
    pub fn update_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        this.update_trail(b);
        Self::update_homing(this, b);
        Self::update_weaving(this, b);
        this.update_trail_effects(b);
        this.update_bullet_interval(b);
    }

    /// `updateBulletInterval(Bullet b)`
    pub fn update_bullet_interval_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        if let Some(interval) = this.interval_bullet.get() {
            if b.time() >= this.interval_delay.get() && b.timer_index(2, this.bullet_interval.get()) {
                let ang = b.rotation();
                let n = this.interval_bullets.get();
                for i in 0..n {
                    interval.create_parent(
                        b,
                        b.x(),
                        b.y(),
                        ang + Mathf::range(this.interval_random_spread.get()) + this.interval_angle.get() + ((i as f32 - (n as f32 - 1.0) / 2.0) * this.interval_spread.get()),
                    );
                }
            }
        }
    }

    /// `updateHoming(Bullet b)`
    pub fn update_homing(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        let delta = Time::get().delta;
        if this.homing_power.get() > 0.0001 && b.time() >= this.homing_delay.get() {
            let real_aim_x = if b.aim_x() < 0.0 { b.x() } else { b.aim_x() };
            let real_aim_y = if b.aim_y() < 0.0 { b.y() } else { b.aim_y() };

            let team = b.team();
            let collides_air = this.collides_air.get();
            let collides_ground = this.collides_ground.get();
            let aim_build = b.aim_tile().and_then(|t| t.build());
            let target: Option<Rc<dyn Teamc>>;

            // home in on what the unit is aiming at
            if let Some(ab) = aim_build.as_ref().filter(|ab| !std::ptr::eq(ab.team(), team) && collides_ground && !b.has_collided(ab.id())) {
                target = Some(ab.clone() as Rc<dyn Teamc>);
            } else if this.heals() {
                // home in on allies if possible
                target = Units::closest_target_no_team(
                    real_aim_x,
                    real_aim_y,
                    this.homing_range.get(),
                    Some(team),
                    |e| e.check_target(collides_air, collides_ground) && !std::ptr::eq(e.team(), team) && !b.has_collided(e.id()),
                    |t| collides_ground && (!std::ptr::eq(t.team(), team) || t.damaged()) && !b.has_collided(t.id()),
                );
            } else {
                target = Units::closest_target(
                    team,
                    real_aim_x,
                    real_aim_y,
                    this.homing_range.get(),
                    |e| e.check_target(collides_air, collides_ground) && !b.has_collided(e.id()),
                    |t| collides_ground && !b.has_collided(t.id()),
                );
            }

            if let Some(target) = target {
                let ang = Angles::move_toward(b.rotation(), Angles::angle(b.x(), b.y(), target.x(), target.y()), this.homing_power.get() * delta * 50.0);
                b.vel().set_angle(ang);
            }
        }

        if this.follow_aim_speed.get() > 0.0 {
            if let Some(u) = b.shooter().and_then(|s| s.rc_unitc()) {
                let angle = Angles::angle(b.x(), b.y(), u.aim_x(), u.aim_y());
                let cur = b.vel().angle();
                b.vel().set_angle(Angles::move_toward(cur, angle, this.follow_aim_speed.get() * delta));
            }
        }
    }

    /// `updateWeaving(Bullet b)`
    pub fn update_weaving(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        let delta = Time::get().delta;
        if this.weave_mag.get() != 0.0 {
            let scale = this.weave_scale.get();
            let sign = if this.weave_random.get() {
                if Mathf::random_seed_int(b.id() as i64, 0, 1) == 1 { -1.0 } else { 1.0 }
            } else {
                1.0
            };
            let rad = arc_core::rt::fdlibm::sin((b.time() as f64 + std::f64::consts::PI * scale as f64 / 2.0) / scale as f64) as f32 * this.weave_mag.get() * sign * delta * arc_core::math::mathf::degRad;
            b.vel().rotate_rad_exact(rad);
        }

        if this.rotate_speed.get() != 0.0 {
            b.vel().rotate(this.rotate_speed.get() * delta);
        }

        if this.circle_shooter.get() {
            if let Some(h) = b.owner().and_then(|o| o.rc_healthc()) {
                if h.is_valid() {
                    let mut v1 = Vec2::new(h.x(), h.y());
                    v1.sub(&Vec2::new(b.x(), b.y()));
                    let len = v1.len();
                    v1.rotate(90.0 * Mathf::lerp(0.0, 1.0, 1.0 - Mathf::clamp((len - this.circle_shooter_radius.get()) / this.circle_shooter_radius_smooth.get(), 0.0, 1.0)));
                    let speed = this.speed.get();
                    let mut vel = b.vel();
                    vel.add(v1.limit(speed * this.circle_shooter_rotate_speed.get() * delta)).limit(speed);
                }
            }
        }
    }

    /// `updateTrailEffects(Bullet b)`
    pub fn update_trail_effects_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        let tmv = this.trail_min_velocity.get();
        let can_spawn = tmv <= 0.0 || b.vel().len2() >= tmv * tmv;

        if this.trail_chance.get() > 0.0 && can_spawn && Mathf::chance_delta(this.trail_chance.get() as f64) {
            let mut v1 = Vec2::default();
            if this.trail_spread.get() > 0.0 {
                v1.rnd(Mathf::random_f(this.trail_spread.get()));
            } else {
                v1.set_zero();
            }
            this.trail_effect.get().at_rot_color(b.x() + v1.x, b.y() + v1.y, if this.trail_rotation.get() { b.rotation() } else { this.trail_param.get() }, this.trail_color.get());
        }

        if this.trail_interval.get() > 0.0 && can_spawn && b.timer_index(0, this.trail_interval.get()) {
            let mut v1 = Vec2::default();
            if this.trail_spread.get() > 0.0 {
                v1.rnd(Mathf::random_f(this.trail_spread.get()));
            } else {
                v1.set_zero();
            }
            this.trail_effect.get().at_rot_color(b.x() + v1.x, b.y() + v1.y, if this.trail_rotation.get() { b.rotation() } else { this.trail_param.get() }, this.trail_color.get());
        }
    }

    /// `updateTrail(Bullet b)`
    pub fn update_trail_base(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        if !Vars::headless() && this.trail_length.get() > 0 {
            if b.trail().is_none() {
                b.set_trail(Some(Rc::new(std::cell::RefCell::new(crate::graphics::trail::Trail::new(this.trail_length.get())))));
            }
            let trail = b.trail().unwrap();
            let mut trail = trail.borrow_mut();
            trail.length = this.trail_length.get();
            let sin = if this.trail_sin_mag.get() > 0.0 { Mathf::absin(Time::get().time, this.trail_sin_scl.get(), this.trail_sin_mag.get()) } else { 0.0 };
            trail.update_width(b.x(), b.y(), this.trail_interp.get().apply(b.fin()) * (1.0 + sin));
        }
    }

    /// `create(...)` (the full overload)
    pub fn create_base(this: &dyn BulletTypeT, args: CreateArgs) -> Option<Rc<dyn Bulletc>> {
        let CreateArgs { owner, shooter, team, x, y, mut angle, damage, velocity_scl, lifetime_scl, data, mover, aim_x, aim_y, target } = args;
        angle += this.angle_offset.get() + Mathf::range(this.random_angle_offset.get());

        if !Mathf::chance(this.create_chance.get() as f64) {
            return None;
        }
        if this.ignore_spawn_angle.get() {
            angle = 0.0;
        }
        if let Some(spawn_unit) = this.spawn_unit.get() {
            // don't spawn units clientside!
            if !Vars::net().client() {
                let spawned = spawn_unit.create(team);
                spawned.set(x, y);
                spawned.set_rotation(angle);
                // immediately spawn at top speed, since it was launched
                if spawn_unit.missile_accel_time.get() <= 0.0 {
                    spawned.vel().trns(angle, spawn_unit.speed.get());
                }
                // assign unit owner
                if let Some(ai) = (*spawned.controller()).controller_any().downcast_ref::<crate::ai::types::missile_ai::MissileAI>() {
                    if let Some(unit) = shooter.as_ref().and_then(|s| s.rc_unitc()) {
                        *ai.shooter.borrow_mut() = Some(unit);
                    }
                    // PORT-INCOMPLETE: `shooter instanceof ControlBlock control` -> `ai.shooter = control.unit()`
                }
                spawned.add();
                Units::notify_unit_spawn(&spawned);
            }
            // Since bullet init is never called, handle killing shooter here
            if this.kill_shooter.get() {
                if let Some(h) = owner.as_ref().and_then(|o| o.rc_healthc()) {
                    if !h.dead() {
                        h.kill();
                    }
                }
            }

            // no bullet returned
            return None;
        }

        let bullet: Rc<dyn Bulletc> = Bullet::create();
        bullet.set_type_(Some(this.this()));
        bullet.set_owner(owner.clone());
        bullet.set_shooter(shooter.or_else(|| owner.clone()));
        bullet.set_team(team);
        bullet.set_time(0.0);
        bullet.set_origin_x(x);
        bullet.set_origin_y(y);
        if !(aim_x == -1.0 && aim_y == -1.0) {
            bullet.set_aim_tile(match target.as_ref().and_then(|t| t.rc_buildingc()) {
                Some(b) => Some(b.tile()),
                None => Vars::world().tile_world(aim_x, aim_y),
            });
        }
        bullet.set_aim_x(aim_x);
        bullet.set_aim_y(aim_y);

        let vscale = if this.velocity_scale_rand_min.get() != 1.0 || this.velocity_scale_rand_max.get() != 1.0 {
            Mathf::random_range(this.velocity_scale_rand_min.get(), this.velocity_scale_rand_max.get())
        } else {
            1.0
        };
        bullet.init_vel(angle, this.speed.get() * velocity_scl * vscale);
        bullet.set(x, y);
        bullet.set_last_x(x);
        bullet.set_last_y(y);
        let lscale = if this.life_scale_rand_min.get() != 1.0 || this.life_scale_rand_max.get() != 1.0 {
            Mathf::random_range(this.life_scale_rand_min.get(), this.life_scale_rand_max.get())
        } else {
            1.0
        };
        bullet.set_lifetime(this.lifetime.get() * lifetime_scl * lscale);
        bullet.set_data(data);
        bullet.set_hit_size(this.hit_size.get());
        bullet.set_mover(mover);
        bullet.set_damage((if damage < 0.0 { this.damage.get() } else { damage }) * bullet.damage_multiplier());
        bullet.set_building_damage_multiplier(this.building_damage_multiplier.get());
        // reset trail
        if let Some(trail) = bullet.trail() {
            trail.borrow_mut().clear();
        }
        bullet.add();

        if this.keep_velocity.get() {
            if let Some(v) = owner.as_ref().and_then(|o| o.rc_velc()) {
                let len = bullet.vel().len();
                let ov = *v.vel();
                bullet.vel().add(&ov);

                if this.scale_keep_velocity.get() {
                    let new_len = bullet.vel().len();
                    // only reduce lifetime, never add
                    if new_len > 0.0 {
                        bullet.set_lifetime(bullet.lifetime() * java_fmin(1.0, len / new_len));
                    }
                }
            }
        }
        Some(bullet)
    }

    /// `createBullet(BulletType type, Team team, float x, float y, float angle, float damage, float velocityScl, float lifetimeScl)`
    #[allow(clippy::too_many_arguments)]
    #[mindustry_attrs::remote(called = server, unreliable, packet = "CreateBulletCallPacket")]
    pub fn create_bullet(type_: Option<&'static dyn BulletTypeT>, team: Option<&'static Team>, x: f32, y: f32, angle: f32, damage: f32, velocity_scl: f32, lifetime_scl: f32) {
        let (Some(type_), Some(team)) = (type_, team) else { return };
        let bullet = type_.create_data(None, team, x, y, angle, damage, velocity_scl, lifetime_scl, None);
        Events::fire(&BulletCreateEvent { bullet });
    }
}
