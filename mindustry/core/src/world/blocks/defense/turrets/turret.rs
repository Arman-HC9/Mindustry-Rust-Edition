// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/Turret.java


use crate::audio::sound_loop::SoundLoop;
use crate::content::unit_types::UnitTypes;
use crate::core::world::World;
use crate::ctype::content::ContentT;
use crate::entities::bullet::bullet_type::{BulletTypeT, CreateArgs};
use crate::entities::comp::block_unit_comp::BlockUnitComp;
use crate::entities::effect_class::Effect;
use crate::entities::mover::Mover;
use crate::entities::predict::Predict;
use crate::entities::units_class::Units;
use crate::game::event_type::Trigger;
use crate::game::team::Team;
use crate::gen_::Buildingc;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{BlockUnitc, Bulletc, Entityc, Posc, Teamc, Unitc};
use crate::logic::l_access::LAccess;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::control_block::ControlBlock;
use crate::world::blocks::defense::turrets::base_turret::{BaseTurretBuild, BaseTurretBuildVt};
use crate::world::blocks::defense::turrets::reload_turret::{
    ReloadTurretBuild, ReloadTurretBuildVt,
};
use crate::world::blocks::heat::heat_consumer::HeatConsumer;
use crate::world::meta::block_status::BlockStatus;
use crate::world::tile::Tile;
use arc_core::events::Events;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::time::Time;
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;

use crate::ctype::content::{ContentVt, leak};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::reload_turret::ReloadTurret;

/// `Turret`
pub struct Turret {
    pub reload_turret: ReloadTurret,
    pub timer_target: Cell<i32>,
    /// Ticks between attempt at finding a target.
    pub target_interval: Cell<f32>,
    /// Target interval for when this turret already has a valid target. -1 = targetInterval
    pub new_target_interval: Cell<f32>,
    /// Maximum ammo units stored.
    pub max_ammo: Cell<i32>,
    /// Ammo units used per shot.
    pub ammo_per_shot: Cell<i32>,
    /// If true, ammo is only consumed once per shot regardless of bullet count.
    pub consume_ammo_once: Cell<bool>,
    /// Minimum input heat required to fire.
    pub heat_requirement: Cell<f32>,
    /// Maximum efficiency possible, if this turret uses heat.
    pub max_heat_efficiency: Cell<f32>,
    /// Bullet angle randomness in degrees.
    pub inaccuracy: Cell<f32>,
    /// Fraction of bullet velocity that is random.
    pub velocity_rnd: Cell<f32>,
    /// extra velocity that is added as a fraction
    pub extra_velocity: Cell<f32>,
    /// fraction of lifetime that is random
    pub life_rnd: Cell<f32>,
    /// extra lifetime that is added as a fraction
    pub extra_life: Cell<f32>,
    /// Fraction of lifetime that is added to bullets with lifeScale.
    pub scale_lifetime_offset: Cell<f32>,
    /// Maximum angle difference in degrees at which turret will still try to shoot.
    pub shoot_cone: Cell<f32>,
    /// Turret shoot point.
    pub shoot_x: Cell<f32>,
    /// Turret shoot point.
    pub shoot_y: Cell<f32>,
    /// Random spread on the X axis.
    pub x_rand: Cell<f32>,
    /// If true, a range ring is also drawn for minRange.
    pub draw_min_range: Cell<bool>,
    /// Range at which it finds and locks on to the target, but does not shoot.
    pub tracking_range: Cell<f32>,
    /// Minimum bullet range. Used for artillery only.
    pub min_range: Cell<f32>,
    /// Minimum warmup needed to fire.
    pub min_warmup: Cell<f32>,
    /// If true, this turret will accurately target moving targets with respect to shoot.firstShotDelay.
    pub accurate_delay: Cell<bool>,
    /// If false, this turret can't move while charging.
    pub move_while_charging: Cell<bool>,
    /// If false, this turret can't reload while charging
    pub reload_while_charging: Cell<bool>,
    /// How long warmup is maintained even if this turret isn't shooting.
    pub warmup_maintain_time: Cell<f32>,
    /// pattern used for bullets
    pub shoot: Cell<&'static dyn crate::entities::pattern::shoot_pattern::ShootPatternT>,
    /// If true, this block targets air units.
    pub target_air: Cell<bool>,
    /// If true, this block targets ground units and structures.
    pub target_ground: Cell<bool>,
    /// If true, this block targets blocks.
    pub target_blocks: Cell<bool>,
    /// If true, this block targets friend blocks, to heal them.
    pub target_healing: Cell<bool>,
    /// If true, this turret can be controlled by players.
    pub player_controllable: Cell<bool>,
    /// If true, this block will display ammo multipliers in its stats (irrelevant for certain types of turrets).
    pub display_ammo_multiplier: Cell<bool>,
    /// If false, 'under' blocks like conveyors are not targeted.
    pub target_under_blocks: Cell<bool>,
    /// If true, the turret will always shoot when it has ammo, regardless of targets in range or any control.
    pub always_shooting: Cell<bool>,
    /// Whether this turret predicts unit movement.
    pub predict_target: Cell<bool>,
    /// Color of heat region drawn on top (if found)
    pub heat_color: Cell<Color>,
    /// Optional override for all shoot effects.
    pub shoot_effect: Cell<Option<&'static dyn crate::entities::effect_class::EffectT>>,
    /// Optional override for all smoke effects.
    pub smoke_effect: Cell<Option<&'static dyn crate::entities::effect_class::EffectT>>,
    /// Effect created when ammo is used. Not optional.
    pub ammo_use_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Sound emitted when a single bullet is shot.
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// Volume of shooting sound.
    pub shoot_sound_volume: Cell<f32>,
    /// Sound emitted when shoot.firstShotDelay is >0 and shooting begins.
    pub charge_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// The sound that this block makes while active. One sound loop. Do not overuse.
    pub loop_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// Active sound base volume.
    pub loop_sound_volume: Cell<f32>,
    /// Range for pitch of shoot sound.
    pub sound_pitch_min: Cell<f32>,
    /// Range for pitch of shoot sound.
    pub sound_pitch_max: Cell<f32>,
    /// Backwards Y offset of ammo eject effect.
    pub ammo_eject_back: Cell<f32>,
    /// Lerp speed of turret warmup.
    pub shoot_warmup_speed: Cell<f32>,
    /// If true, turret warmup is linear instead of a curve.
    pub linear_warmup: Cell<bool>,
    /// Visual amount by which the turret recoils back per shot.
    pub recoil: Cell<f32>,
    /// Number of additional counters for recoil.
    pub recoils: Cell<i32>,
    /// ticks taken for turret to return to starting position in ticks. uses reload time by default
    pub recoil_time: Cell<f32>,
    /// power curve applied to visual recoil
    pub recoil_pow: Cell<f32>,
    /// ticks to cool down the heat region
    pub cooldown_time: Cell<f32>,
    /// Visual elevation of turret shadow, -1 to use defaults.
    pub elevation: Cell<f32>,
    /// How much the screen shakes per shot.
    pub shake: Cell<f32>,
    pub drawer: Cell<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
    /// Function for choosing which unit to target.
    pub unit_sort: RefCell<crate::entities::units_class::Sortf>,
    /// Filter for types of units to attack.
    pub unit_filter: RefCell<std::rc::Rc<dyn Fn(&dyn crate::gen_::Unitc) -> bool>>,
    /// Filter for types of buildings to attack (default: `targetUnderBlocks || !b.block.underBullets`, evaluated by `building_filter_default`).
    pub building_filter: RefCell<Option<std::rc::Rc<dyn Fn(&dyn crate::gen_::Buildingc) -> bool>>>,
}

impl std::ops::Deref for Turret {
    type Target = ReloadTurret;

    fn deref(&self) -> &ReloadTurret {
        &self.reload_turret
    }
}

crate::impl_content!(Turret, reload_turret, Turret::VT, unlockable);
crate::impl_block!(Turret, Turret::BVT);

impl Turret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,

        class_name: "mindustry.world.blocks.defense.turrets.Turret",
        init: Self::init_content,
        load: Self::load_drawer,
        ..ReloadTurret::VT
    };

    /// `load()`
    pub fn load_drawer(this: &dyn crate::ctype::content::ContentT) {
        (ReloadTurret::VT.load)(this);
        let b = this.find_class::<Turret>().expect("ClassCastException: not a Turret");
        b.drawer.get().load(b.this());
    }
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
        draw_plan_region: Self::draw_plan_region_vt,

        build_type: Some(TurretBuild::create),
        outputs_items: |_| false,
        rotated_output: |_, _, _| false,
        place_ended: Self::place_ended_vt,
        icons: Self::icons_vt,
        get_regions_to_outline: |this, out| {
            let c: &dyn crate::ctype::content::ContentT = this;
            c.find_class::<Turret>().expect("ClassCastException: not a Turret").drawer.get().get_regions_to_outline(this, out)
        },
        ..ReloadTurret::BVT
    };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<Turret>().expect("ClassCastException: not a Turret");
        b.drawer.get().final_icons(this)
    }

    /// The fields and the constructor body of `Turret(String name)`.
    pub fn new_part(name: &str) -> Turret {
        let this = Turret {
            reload_turret: ReloadTurret::new_part(name),
            timer_target: Cell::new(0),
            target_interval: Cell::new(20.0),
            new_target_interval: Cell::new(-1.0),
            max_ammo: Cell::new(30),
            ammo_per_shot: Cell::new(1),
            consume_ammo_once: Cell::new(true),
            heat_requirement: Cell::new(-1.0),
            max_heat_efficiency: Cell::new(3.0),
            inaccuracy: Cell::new(0.0),
            velocity_rnd: Cell::new(0.0),
            extra_velocity: Cell::new(0.0),
            life_rnd: Cell::new(0.0),
            extra_life: Cell::new(0.0),
            scale_lifetime_offset: Cell::new(0.0),
            shoot_cone: Cell::new(8.0),
            shoot_x: Cell::new(0.0),
            shoot_y: Cell::new(f32::NEG_INFINITY),
            x_rand: Cell::new(0.0),
            draw_min_range: Cell::new(false),
            tracking_range: Cell::new(0.0),
            min_range: Cell::new(0.0),
            min_warmup: Cell::new(0.0),
            accurate_delay: Cell::new(true),
            move_while_charging: Cell::new(true),
            reload_while_charging: Cell::new(true),
            warmup_maintain_time: Cell::new(0.0),
            shoot: Cell::new(crate::entities::pattern::shoot_pattern::ShootPattern::new()),
            target_air: Cell::new(true),
            target_ground: Cell::new(true),
            target_blocks: Cell::new(true),
            target_healing: Cell::new(false),
            player_controllable: Cell::new(true),
            display_ammo_multiplier: Cell::new(true),
            target_under_blocks: Cell::new(true),
            always_shooting: Cell::new(false),
            predict_target: Cell::new(true),
            heat_color: Cell::new(crate::graphics::pal::Pal::turretHeat),
            shoot_effect: Cell::new(None),
            smoke_effect: Cell::new(None),
            ammo_use_effect: Cell::new(crate::content::fx::Fx::none().this()),
            shoot_sound: RefCell::new(crate::gen_::Sounds::shootDuo()),
            shoot_sound_volume: Cell::new(1.0),
            charge_sound: RefCell::new(crate::gen_::Sounds::none()),
            loop_sound: RefCell::new(crate::gen_::Sounds::none()),
            loop_sound_volume: Cell::new(0.5),
            sound_pitch_min: Cell::new(0.9),
            sound_pitch_max: Cell::new(1.1),
            ammo_eject_back: Cell::new(1.0),
            shoot_warmup_speed: Cell::new(0.1),
            linear_warmup: Cell::new(false),
            recoil: Cell::new(1.0),
            recoils: Cell::new(-1),
            recoil_time: Cell::new(-1.0),
            recoil_pow: Cell::new(1.8),
            cooldown_time: Cell::new(20.0),
            elevation: Cell::new(-1.0),
            shake: Cell::new(0.0),
            drawer: Cell::new(crate::world::draw::draw_turret::DrawTurret::new()),
            unit_sort: RefCell::new(crate::entities::unit_sorts::UnitSorts::closest()),
            unit_filter: RefCell::new(std::rc::Rc::new(|_| true)),
            building_filter: RefCell::new(None),
        };
        this.timer_target.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.liquid_capacity.set(20.0);
        this.outlined_icon.set(1);
        this.draw_liquid_light.set(false);
        this.sync.set(true);
        this.rotate.set(true);
        this.quick_rotate.set(false);
        this.draw_arrow.set(false);
        this.ignore_line_rotation.set(true);
        this.rotate_draw_editor.set(false);
        this.visual_rotation_offset.set(-90.0);
        this.region_rotated1.set(1);
        this.region_rotated2.set(2);
        this
    }

    /// `Turret(String name)`
    pub fn new(name: &str) -> &'static Turret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `limitRange(BulletType bullet, float margin)`
    pub fn limit_range_bullet(
        &self,
        bullet: &dyn crate::entities::bullet::bullet_type::BulletTypeT,
        margin: f32,
    ) {
        let real_range = bullet.range_change.get() + self.range.get();
        // doesn't handle drag
        bullet.lifetime.set(
            (real_range + margin + bullet.extra_range_margin.get() + 10.0) / bullet.speed.get(),
        );
    }
}

/// `Turret.AmmoEntry`
pub trait AmmoEntry {
    /// `amount`
    fn amount(&self) -> i32;

    /// `amount = value`
    fn set_amount(&self, value: i32);

    /// `type()`
    fn type_(&self) -> &'static dyn BulletTypeT;

    fn as_any(&self) -> &dyn Any;
}

/// `Turret.BulletEntry`
pub struct BulletEntry {
    pub bullet: Rc<dyn Bulletc>,
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub life: std::cell::Cell<f32>,
}

impl BulletEntry {
    /// `BulletEntry(Bullet bullet, float x, float y, float rotation, float life)`
    pub fn new(bullet: Rc<dyn Bulletc>, x: f32, y: f32, rotation: f32, life: f32) -> BulletEntry {
        BulletEntry {
            bullet,
            x,
            y,
            rotation,
            life: std::cell::Cell::new(life),
        }
    }
}

impl Turret {
    /// `logicControlCooldown`
    pub const logicControlCooldown: f32 = 60.0 * 2.0;

    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<Turret>().expect("Turret");
        if this.shoot_y.get() == f32::NEG_INFINITY {
            this.shoot_y
                .set(this.size.get() as f32 * crate::vars::Vars::tilesize as f32 / 2.0);
        }
        if this.elevation.get() < 0.0 {
            this.elevation.set(this.size.get() as f32 / 2.0);
        }
        if this.recoil_time.get() < 0.0 {
            this.recoil_time.set(this.reload.get());
        }
        if this.cooldown_time.get() < 0.0 {
            this.cooldown_time.set(this.reload.get());
        }
        if this.new_target_interval.get() <= 0.0 {
            this.new_target_interval.set(this.target_interval.get());
        }
        if !this.target_ground.get() {
            this.disable_overlap_check.set(true);
        }

        crate::world::blocks::defense::turrets::base_turret::BaseTurret::init_base(this);
        crate::world::block::Block::init_block(c);

        this.tracking_range.set(arc_core::math::mathf::java_fmax(
            this.range.get(),
            this.tracking_range.get(),
        ));
    }

    /// `buildingFilter.get(b)`: `targetUnderBlocks || !b.block.underBullets` unless overridden
    pub fn building_filter_get(&self, b: &dyn Buildingc) -> bool {
        match self.building_filter.borrow().as_ref() {
            Some(f) => f(b),
            None => self.target_under_blocks.get() || !b.block().under_bullets.get(),
        }
    }

    /// `placeEnded(Tile tile, Unit builder, int rotation, Object config)`
    pub fn place_ended_vt(
        this: &dyn BlockT,
        tile: &Rc<Tile>,
        builder: Option<&Rc<dyn Unitc>>,
        rotation: i32,
        config: Option<&crate::io::type_io::JObj>,
    ) {
        let _ = (builder, rotation, config);
        if this.rotate.get() {
            if let Some(turret) = tile
                .build()
                .and_then(|b| b.find_class::<TurretBuild>().map(|_| b.clone()))
            {
                TurretBuild::of(&*turret)
                    .base_rotation()
                    .set(turret.rotdeg());
            }
        }
    }
}

/// The methods of `TurretBuild` that subclasses override.
pub struct TurretBuildVt {
    pub get_ammo_content: fn(&dyn Buildingc) -> Option<&'static dyn ContentT>,
    pub get_ammo_fraction: fn(&dyn Buildingc) -> f32,
    pub use_ammo: fn(&dyn Buildingc) -> Option<&'static dyn BulletTypeT>,
    pub peek_ammo: fn(&dyn Buildingc) -> Option<&'static dyn BulletTypeT>,
    pub has_ammo: fn(&dyn Buildingc) -> bool,
    pub find_target: fn(&dyn Buildingc),
    pub turn_to_target: fn(&dyn Buildingc, f32),
    pub update_reload: fn(&dyn Buildingc),
    pub update_shooting: fn(&dyn Buildingc),
    pub handle_bullet: fn(&dyn Buildingc, Option<&Rc<dyn Bulletc>>, f32, f32, f32),
    pub active_sound_volume: fn(&dyn Buildingc) -> f32,
    pub should_active_sound: fn(&dyn Buildingc) -> bool,
}

/// `Turret.TurretBuild`
pub struct TurretBuild {
    pub reload_turret_build: ReloadTurretBuild,
    /// the outer block (`Turret.this`)
    pub outer: &'static Turret,
    pub recoil_offset: RefCell<Vec2>,
    pub ammo: RefCell<Vec<Rc<dyn AmmoEntry>>>,
    pub total_ammo: Cell<i32>,
    pub cur_recoil: Cell<f32>,
    pub heat: Cell<f32>,
    pub logic_control_time: Cell<f32>,
    pub cur_recoils: RefCell<Option<Vec<f32>>>,
    pub shoot_warmup: Cell<f32>,
    pub charge: Cell<f32>,
    pub warmup_hold: Cell<f32>,
    pub total_shots: Cell<i32>,
    pub barrel_counter: Cell<i32>,
    pub logic_shooting: Cell<bool>,
    pub target: RefCell<Option<Rc<dyn Posc>>>,
    pub target_pos: RefCell<Vec2>,
    pub unit: Rc<dyn Unitc>,
    pub was_shooting: Cell<bool>,
    pub is_shooting: Cell<bool>,
    pub queued_bullets: Cell<i32>,
    pub heat_req: Cell<f32>,
    pub side_heat: RefCell<Vec<f32>>,
    pub sound_loop: RefCell<Option<SoundLoop>>,
    pub last_range_change: Cell<f32>,
    pub tvt: Cell<&'static TurretBuildVt>,
}

impl std::ops::Deref for TurretBuild {
    type Target = ReloadTurretBuild;

    fn deref(&self) -> &ReloadTurretBuild {
        &self.reload_turret_build
    }
}

crate::gen_::building::impl_building!(TurretBuild, reload_turret_build, TurretBuild::VT);

impl crate::logic::ranged::Ranged for TurretBuild {
    /// `range()`: with what the current ammo changes
    fn range(&self) -> f32 {
        let this = self.building.self_ref.borrow().upgrade().expect("building");
        TurretBuild::range_of(&*this)
    }
}

impl TurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        control: Self::control_vt,
        control_obj: Self::control_obj_vt,
        as_control_block: |this| Some(Self::of(this)),
        as_ranged: |this| Some(Self::of(this)),
        as_heat_consumer: |this| Some(Self::of(this)),
        remove: Self::remove,
        drawrot: |this| Self::of(this).base_rotation().get() - 90.0,
        draw: |this| Self::of(this).outer.drawer.get().draw(this),
        on_destroyed: Self::on_destroyed,
        warmup: |this| Self::of(this).shoot_warmup.get(),
        should_consume: |this| {
            Self::of(this).is_shooting.get()
                || ReloadTurretBuild::of(this).reload_counter.get()
                    < Self::of(this).outer.reload.get()
        },
        status: Self::status,
        sense: Self::sense,
        fog_radius: Self::fog_radius,
        progress: Self::progress,
        update_tile: Self::update_tile,
        handle_liquid: Self::handle_liquid,
        can_consume: Self::can_consume,
        update_efficiency_multiplier: Self::update_efficiency_multiplier,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        read_sync: Self::read_sync,
        simple_class_name: |_| "TurretBuild".to_string(),
        ..ReloadTurretBuild::VT
    };

    /// The fields of a new `TurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> TurretBuild {
        let c: &'static dyn ContentT = outer;
        TurretBuild {
            reload_turret_build: {
                let r = ReloadTurretBuild::new_part(outer);
                r.rvt.set(&TurretBuild::RVT);
                r.base_turret_build.btvt.set(&TurretBuild::BTVT);
                r
            },
            outer: c
                .find_class::<Turret>()
                .expect("ClassCastException: not a Turret"),
            recoil_offset: RefCell::new(Vec2::new(0.0, 0.0)),
            ammo: RefCell::new(Vec::new()),
            total_ammo: Cell::new(0),
            cur_recoil: Cell::new(0.0),
            heat: Cell::new(0.0),
            logic_control_time: Cell::new(-1.0),
            cur_recoils: RefCell::new(None),
            shoot_warmup: Cell::new(0.0),
            charge: Cell::new(0.0),
            warmup_hold: Cell::new(0.0),
            total_shots: Cell::new(0),
            barrel_counter: Cell::new(0),
            logic_shooting: Cell::new(false),
            target: RefCell::new(None),
            target_pos: RefCell::new(Vec2::new(0.0, 0.0)),
            unit: UnitTypes::block().create(Team::derelict()),
            was_shooting: Cell::new(false),
            is_shooting: Cell::new(false),
            queued_bullets: Cell::new(0),
            heat_req: Cell::new(0.0),
            side_heat: RefCell::new(vec![0.0; 4]),
            sound_loop: RefCell::new({
                let t = c.find_class::<Turret>().expect("Turret");
                if std::sync::Arc::ptr_eq(&*t.loop_sound.borrow(), &crate::gen_::Sounds::none()) {
                    None
                } else {
                    Some(SoundLoop::new(
                        t.loop_sound.borrow().clone(),
                        t.loop_sound_volume.get(),
                    ))
                }
            }),
            last_range_change: Cell::new(0.0),
            tvt: Cell::new(&Self::TVT),
        }
    }

    /// `new TurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(TurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &TurretBuild {
        this.find_class::<TurretBuild>()
            .expect("ClassCastException: not a TurretBuild")
    }

    pub const RVT: ReloadTurretBuildVt = ReloadTurretBuildVt {
        ammo_reload_multiplier: Self::ammo_reload_multiplier,
        ..ReloadTurretBuild::RVT
    };
    pub const BTVT: BaseTurretBuildVt = BaseTurretBuildVt {
        estimate_dps: Self::estimate_dps,
    };
    pub const TVT: TurretBuildVt = TurretBuildVt {
        get_ammo_content: |_| None,
        get_ammo_fraction: |_| 1.0,
        use_ammo: Self::use_ammo_base,
        peek_ammo: Self::peek_ammo_base,
        has_ammo: Self::has_ammo_base,
        find_target: Self::find_target_base,
        turn_to_target: Self::turn_to_target_base,
        update_reload: Self::update_reload_base,
        update_shooting: Self::update_shooting_base,
        handle_bullet: |_, _, _, _, _| {},
        active_sound_volume: |this| Self::of(this).shoot_warmup.get(),
        should_active_sound: |this| {
            Self::of(this).shoot_warmup.get() > 0.01
                && !std::sync::Arc::ptr_eq(
                    &*Self::of(this).outer.loop_sound.borrow(),
                    &crate::gen_::Sounds::none(),
                )
        },
    };

    /// the reload counter (field of `ReloadTurretBuild`)
    pub fn reload_counter(&self) -> &Cell<f32> {
        &self.reload_turret_build.reload_counter
    }

    /// the turret angle (`BaseTurretBuild.rotation`)
    pub fn base_rotation(&self) -> &Cell<f32> {
        &self.reload_turret_build.base_turret_build.turret_rotation
    }

    /// `(BlockUnitc)unit`
    pub fn block_unit(&self) -> &dyn BlockUnitc {
        self.unit.as_block_unitc().expect("BlockUnitc")
    }

    /// `remove()`
    pub fn remove(this: &dyn Buildingc) {
        (Building::VT.remove)(this);
        if let Some(l) = Self::of(this).sound_loop.borrow_mut().as_mut() {
            l.stop();
        }
    }

    /// `onDestroyed()`
    pub fn on_destroyed(this: &dyn Buildingc) {
        (Building::VT.on_destroyed)(this);
        if let Some(l) = Self::of(this).sound_loop.borrow_mut().as_mut() {
            l.stop();
        }
    }

    /// `estimateDps()`
    pub fn estimate_dps(this: &dyn Buildingc) -> f32 {
        if !Self::has_ammo(this) {
            return 0.0;
        }
        let me = Self::of(this);
        let dps = Self::peek_ammo(this).map_or(0.0, |a| a.estimate_dps());
        me.outer.shoot.get().pattern().shots.get() as f32 / me.outer.reload.get()
            * 60.0
            * dps
            * this.potential_efficiency()
            * this.time_scale()
    }

    /// `minRange()`
    pub fn min_range(this: &dyn Buildingc) -> f32 {
        let o = Self::of(this).outer;
        match Self::peek_ammo(this) {
            Some(a) => o.min_range.get() + a.min_range_change.get(),
            None => o.min_range.get(),
        }
    }

    /// `range()`
    pub fn range_of(this: &dyn Buildingc) -> f32 {
        let o = Self::of(this).outer;
        match Self::peek_ammo(this) {
            Some(a) => o.range.get() + a.range_change.get(),
            None => o.range.get(),
        }
    }

    /// `trackingRange()`
    pub fn tracking_range(this: &dyn Buildingc) -> f32 {
        let o = Self::of(this).outer;
        Self::range_of(this) + o.tracking_range.get() - o.range.get()
    }

    /// `ammoReloadMultiplier()`
    pub fn ammo_reload_multiplier(this: &dyn Buildingc) -> f32 {
        if Self::has_ammo(this) {
            Self::peek_ammo(this).map_or(1.0, |a| a.reload_multiplier.get())
        } else {
            1.0
        }
    }

    /// `status()`
    pub fn status(this: &dyn Buildingc) -> BlockStatus {
        if this.enabled() && !Self::has_ammo(this) {
            return BlockStatus::noInput;
        }
        (BaseTurretBuild::VT.status)(this)
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        match sensor {
            LAccess::ammo => me.total_ammo.get() as f64,
            LAccess::ammoCapacity => me.outer.max_ammo.get() as f64,
            LAccess::rotation => me.base_rotation().get() as f64,
            LAccess::shootX => World::conv(me.target_pos.borrow().x) as f64,
            LAccess::shootY => World::conv(me.target_pos.borrow().y) as f64,
            LAccess::shooting => {
                if me.is_shooting.get() {
                    1.0
                } else {
                    0.0
                }
            }
            LAccess::progress => this.progress() as f64,
            _ => (BaseTurretBuild::VT.sense)(this, sensor),
        }
    }

    /// `fogRadius()`
    pub fn fog_radius(this: &dyn Buildingc) -> f32 {
        let o = Self::of(this).outer;
        let extra = if Self::has_ammo(this) {
            Self::peek_ammo(this).map_or(0.0, |a| a.range_change.get())
        } else {
            0.0
        };
        (o.range.get() + extra) / crate::vars::Vars::tilesize as f32 * o.fog_radius_multiplier.get()
    }

    /// `progress()`
    pub fn progress(this: &dyn Buildingc) -> f32 {
        let me = Self::of(this);
        Mathf::clamp01(me.reload_counter().get() / me.outer.reload.get())
    }

    /// `isActive()`
    pub fn is_active(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        (me.target.borrow().is_some() || me.was_shooting.get())
            && this.enabled()
            && BaseTurretBuild::of(this).activation_timer.get() <= 0.0
    }

    /// `controlled()`
    pub fn controlled(&self) -> bool {
        self.unit.is_player()
    }

    /// `logicControlled()`
    pub fn logic_controlled(&self) -> bool {
        self.logic_control_time.get() > 0.0
    }

    /// `control(LAccess type, double p1, double p2, double p3, double p4)`
    fn control_vt(this: &dyn Buildingc, type_: LAccess, p1: f64, p2: f64, p3: f64, p4: f64) {
        let me = Self::of(this);
        if type_ == LAccess::shoot && !me.unit.is_player() {
            me.target_pos.borrow_mut().set_xy(World::unconv(p1 as f32), World::unconv(p2 as f32));
            me.logic_control_time.set(Turret::logicControlCooldown);
            me.logic_shooting.set(!Mathf::zero(p3 as f32));
        }

        (Building::VT.control)(this, type_, p1, p2, p3, p4);
    }

    /// `control(LAccess type, Object p1, double p2, double p3, double p4)`
    fn control_obj_vt(this: &dyn Buildingc, type_: LAccess, p1: Option<crate::logic::l_var::LObj>, p2: f64, p3: f64, p4: f64) {
        use crate::logic::l_var::LObj;
        let me = Self::of(this);
        if type_ == LAccess::shootp && !me.unit.is_player() {
            me.logic_control_time.set(Turret::logicControlCooldown);
            me.logic_shooting.set(!Mathf::zero(p2 as f32));

            let pos = match &p1 {
                Some(LObj::Building(b)) => b.rc_posc(),
                Some(LObj::Entity(e)) => e.rc_posc(),
                _ => None,
            };
            if let Some(pos) = pos {
                Self::target_position(this, Some(&pos));
            }
        }

        (Building::VT.control_obj)(this, type_, p1, p2, p3, p4);
    }

    /// `targetPosition(Posc pos)`
    pub fn target_position(this: &dyn Buildingc, pos: Option<&Rc<dyn Posc>>) {
        let me = Self::of(this);
        let (Some(pos), true) = (pos, Self::has_ammo(this)) else {
            return;
        };
        let Some(bullet) = Self::peek_ammo(this) else {
            return;
        };
        let mut offset = Vec2::new(0.0, 0.0);

        if me.outer.accurate_delay.get() && !me.outer.move_while_charging.get() {
            if let Some(h) = pos.as_hitboxc() {
                offset
                    .set_xy(h.delta_x(), h.delta_y())
                    .scl(me.outer.shoot.get().pattern().first_shot_delay.get() / Time::get().delta);
            }
        }

        if me.outer.predict_target.get() && bullet.speed.get() >= 0.01 {
            let p = Predict::intercept_offset(this, &**pos, offset.x, offset.y, bullet.speed.get());
            me.target_pos.borrow_mut().set_xy(p.x, p.y);
        } else {
            me.target_pos.borrow_mut().set_xy(pos.x(), pos.y());
        }

        if me.target_pos.borrow().is_zero() {
            me.target_pos.borrow_mut().set_xy(pos.x(), pos.y());
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let delta = Time::get().delta;
        if !Self::validate_target(this) {
            *me.target.borrow_mut() = None;
        }

        let logic_controlled = me.logic_controlled();
        me.is_shooting.set(
            o.always_shooting.get()
                || if me.unit.is_player() {
                    me.unit.is_shooting()
                } else if logic_controlled {
                    me.logic_shooting.get()
                } else {
                    me.target.borrow().is_some()
                },
        );

        // there's no reason to update this when a player isn't controlling it
        if me.unit.is_player() {
            me.block_unit()
                .set_ammo((me.tvt.get().get_ammo_fraction)(this));
        }

        if let Some(l) = me.sound_loop.borrow_mut().as_mut() {
            l.update_scl(
                this.x(),
                this.y(),
                (me.tvt.get().should_active_sound)(this),
                (me.tvt.get().active_sound_volume)(this),
            );
        }

        let mut warmup_target =
            if (me.is_shooting.get() && this.can_consume()) || Self::charging(this) {
                1.0
            } else {
                0.0
            };

        if warmup_target > 0.0 && !me.controlled() {
            me.warmup_hold.set(1.0);
        }

        if me.warmup_hold.get() > 0.0 {
            me.warmup_hold
                .set(me.warmup_hold.get() - delta / o.warmup_maintain_time.get());
            warmup_target = 1.0;
        }

        let rate = o.shoot_warmup_speed.get()
            * (if warmup_target > 0.0 {
                this.efficiency()
            } else {
                1.0
            });
        if o.linear_warmup.get() {
            me.shoot_warmup.set(Mathf::approach_delta(
                me.shoot_warmup.get(),
                warmup_target,
                rate,
            ));
        } else {
            me.shoot_warmup.set(Mathf::lerp_delta(
                me.shoot_warmup.get(),
                warmup_target,
                rate,
            ));
        }

        me.was_shooting.set(false);

        me.cur_recoil.set(Mathf::approach_delta(
            me.cur_recoil.get(),
            0.0,
            1.0 / o.recoil_time.get(),
        ));
        if o.recoils.get() > 0 {
            let mut cr = me.cur_recoils.borrow_mut();
            let c = cr.get_or_insert_with(|| vec![0.0; o.recoils.get() as usize]);
            for i in 0..o.recoils.get() as usize {
                c[i] = Mathf::approach_delta(c[i], 0.0, 1.0 / o.recoil_time.get());
            }
        }
        me.heat.set(Mathf::approach_delta(
            me.heat.get(),
            0.0,
            1.0 / o.cooldown_time.get(),
        ));
        me.charge.set(if Self::charging(this) {
            Mathf::approach_delta(
                me.charge.get(),
                1.0,
                1.0 / o.shoot.get().pattern().first_shot_delay.get(),
            )
        } else {
            0.0
        });

        let rotation = me.base_rotation().get();
        if let Some(rc) = this.rc_buildingc() {
            BlockUnitComp::tile_building(me.block_unit(), &rc);
        }
        me.unit.set_rotation(rotation);
        me.unit.set_team(this.team());
        {
            let mut ro = me.recoil_offset.borrow_mut();
            ro.trns(
                rotation,
                -Mathf::pow(me.cur_recoil.get(), o.recoil_pow.get()) * o.recoil.get(),
            );
        }

        if me.logic_control_time.get() > 0.0 {
            me.logic_control_time
                .set(me.logic_control_time.get() - delta);
        }

        if o.heat_requirement.get() > 0.0 {
            let mut side = me.side_heat.borrow().clone();
            me.heat_req.set(this.calculate_heat(&mut side));
            *me.side_heat.borrow_mut() = side;
        }

        // turret always reaches target rotation
        if this.block().rotate.get() {
            this.set_rotation(Mathf::mod_int(
                Mathf::round(me.base_rotation().get() / 90.0),
                4,
            ));
        }

        Self::handle_reload(this);

        if Vars::state().rules.fog {
            let new_range = if Self::has_ammo(this) {
                Self::peek_ammo(this).map_or(0.0, |a| a.range_change.get())
            } else {
                0.0
            };
            let me = TurretBuild::of(this);
            if new_range != me.last_range_change.get() {
                me.last_range_change.set(new_range);
                Vars::fog_control().force_update(this.team(), this);
            }
        }

        let activation = BaseTurretBuild::of(this).activation_timer.get();
        if activation > 0.0 {
            BaseTurretBuild::of(this)
                .activation_timer
                .set(activation - delta);
            return;
        }

        if Self::has_ammo(this) {
            if me.reload_counter().get().is_nan() {
                me.reload_counter().set(0.0);
            }

            let interval = if me.target.borrow().is_some() {
                o.new_target_interval.get()
            } else {
                o.target_interval.get()
            };
            if this.timer_index(o.timer_target.get(), interval) {
                (me.tvt.get().find_target)(this);
            }

            if Self::validate_target(this) {
                let can_shoot;

                if me.controlled() {
                    // player behavior
                    me.target_pos
                        .borrow_mut()
                        .set_xy(me.unit.aim_x(), me.unit.aim_y());
                    can_shoot = me.unit.is_shooting();
                } else if me.logic_controlled() {
                    // logic behavior
                    can_shoot = me.logic_shooting.get();
                } else {
                    // default AI behavior
                    let t = me.target.borrow().clone();
                    Self::target_position(this, t.as_ref());
                    if me.base_rotation().get().is_nan() {
                        me.base_rotation().set(0.0);
                    }
                    let t = t.expect("target");
                    // (`Sized`: the units and the buildings)
                    let extra = t.as_hitboxc().map(|h| h.hit_size()).or_else(|| t.as_buildingc().map(|b| b.hit_size())).map_or(0.0, |s| s / 1.9);
                    can_shoot = this.within_pos(&*t, Self::range_of(this) + extra);
                }

                if !me.controlled() {
                    let tp = *me.target_pos.borrow();
                    me.unit.set_aim_x(tp.x);
                    me.unit.set_aim_y(tp.y);
                }

                let target_rot = this.angle_to(&*me.target_pos.borrow());

                if Self::should_turn(this) {
                    (me.tvt.get().turn_to_target)(this, target_rot);
                }

                if !o.always_shooting.get()
                    && Angles::angle_dist(me.base_rotation().get(), target_rot) < o.shoot_cone.get()
                    && can_shoot
                {
                    me.was_shooting.set(true);
                    (me.tvt.get().update_shooting)(this);
                }
            } else {
                *me.target.borrow_mut() = None;
            }

            if o.always_shooting.get() {
                me.was_shooting.set(true);
                (me.tvt.get().update_shooting)(this);
            }
        }
    }

    /// `handleLiquid(Building source, Liquid liquid, float amount)`
    pub fn handle_liquid(
        this: &dyn Buildingc,
        source: &Rc<dyn Buildingc>,
        liquid: &'static dyn LiquidT,
        amount: f32,
    ) {
        if Self::of(this).outer.coolant.get().is_some()
            && this.liquids().as_ref().unwrap().current_amount() <= 0.001
        {
            Events::fire_enum(Trigger::turretCool);
        }

        (Building::VT.handle_liquid)(this, source, liquid, amount);
    }

    /// `canConsume()`
    pub fn can_consume(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        if me.outer.heat_requirement.get() > 0.0 && me.heat_req.get() <= 0.0 {
            return false;
        }
        (Building::VT.can_consume)(this)
    }

    /// `validateTarget()`
    pub fn validate_target(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        let team = if Self::can_heal(this) {
            Team::derelict()
        } else {
            this.team()
        };
        let t = me.target.borrow().clone();
        !Units::invalidate_target(t.as_deref(), team, this.x(), this.y(), f32::MAX)
            || me.controlled()
            || me.logic_controlled()
    }

    /// `canHeal()`
    pub fn can_heal(this: &dyn Buildingc) -> bool {
        Self::of(this).outer.target_healing.get()
            && Self::has_ammo(this)
            && Self::peek_ammo(this).is_some_and(|a| a.collides_team.get() && a.heals())
    }

    /// `findEnemy(float range)`
    pub fn find_enemy(this: &dyn Buildingc, range: f32) -> Option<Rc<dyn Posc>> {
        let me = Self::of(this);
        let o = me.outer;
        let ammo = Self::peek_ammo(this);
        let sort = match ammo {
            Some(a)
                if !Rc::ptr_eq(
                    &*a.unit_sort.borrow(),
                    &crate::entities::unit_sorts::UnitSorts::closest(),
                ) =>
            {
                a.unit_sort.borrow().clone()
            }
            _ => o.unit_sort.borrow().clone(),
        };
        let filter = o.unit_filter.borrow().clone();
        let (x, y) = (this.x(), this.y());

        if o.target_air.get() && !o.target_ground.get() {
            Units::best_enemy(
                this.team(),
                x,
                y,
                range,
                |e| !e.dead() && !e.is_grounded() && filter(&**e),
                &*sort,
            )
            .map(|u| u as Rc<dyn Posc>)
        } else {
            let buildings = o.target_ground.get()
                && o.target_blocks.get()
                && ammo.is_none_or(|a| a.target_blocks.get());
            let missiles = ammo.is_none_or(|a| a.target_missiles.get());
            Units::best_target(
                this.team(),
                x,
                y,
                range,
                |e| {
                    !e.dead()
                        && filter(&**e)
                        && (e.is_grounded() || o.target_air.get())
                        && (!e.is_grounded() || o.target_ground.get())
                        && (missiles || e.as_timed_killc().is_none())
                },
                |b| buildings && o.building_filter_get(&**b),
                &*sort,
            )
            .map(|t| t as Rc<dyn Posc>)
        }
    }

    /// `findTarget()`
    pub fn find_target_base(this: &dyn Buildingc) {
        let me = Self::of(this);
        let track_range = Self::tracking_range(this);
        let range = Self::range_of(this);

        let mut t = Self::find_enemy(this, range);
        if !Mathf::equal(track_range, range) && t.is_none() {
            t = Self::find_enemy(this, track_range);
        }

        if t.is_none() && Self::can_heal(this) {
            t = Units::find_ally_tile(this.team(), this.x(), this.y(), range, |b| {
                b.damaged() && !std::ptr::addr_eq(Rc::as_ptr(b), this as *const dyn Buildingc)
            })
            .map(|b| b as Rc<dyn Posc>);
        }
        *me.target.borrow_mut() = t;
    }

    /// `turnToTarget(float targetRot)`
    pub fn turn_to_target_base(this: &dyn Buildingc, target_rot: f32) {
        let me = Self::of(this);
        me.base_rotation().set(Angles::move_toward(
            me.base_rotation().get(),
            target_rot,
            me.outer.rotate_speed.get() * this.delta() * this.potential_efficiency(),
        ));
    }

    /// `shouldTurn()`
    pub fn should_turn(this: &dyn Buildingc) -> bool {
        Self::of(this).outer.move_while_charging.get() || !Self::charging(this)
    }

    /// `updateEfficiencyMultiplier()`
    pub fn update_efficiency_multiplier(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if o.heat_requirement.get() > 0.0 {
            this.set_efficiency(
                this.efficiency()
                    * (me.heat_req.get() / o.heat_requirement.get())
                        .max(if this.cheating() { 1.0 } else { 0.0 })
                        .min(o.max_heat_efficiency.get()),
            );
        }
    }

    /// Consume ammo and return a type.
    /// `useAmmo()`
    pub fn use_ammo(this: &dyn Buildingc) -> Option<&'static dyn BulletTypeT> {
        (Self::of(this).tvt.get().use_ammo)(this)
    }

    /// `useAmmo()` of `TurretBuild`
    pub fn use_ammo_base(this: &dyn Buildingc) -> Option<&'static dyn BulletTypeT> {
        if this.cheating() {
            return Self::peek_ammo(this);
        }

        let me = Self::of(this);
        let entry = me
            .ammo
            .borrow()
            .last()
            .cloned()
            .expect("NullPointerException: ammo entry");
        entry.set_amount(entry.amount() - me.outer.ammo_per_shot.get());
        if entry.amount() <= 0 {
            me.ammo.borrow_mut().pop();
        }

        me.total_ammo
            .set(me.total_ammo.get() - me.outer.ammo_per_shot.get());
        me.total_ammo.set(std::cmp::max(me.total_ammo.get(), 0));
        Some(entry.type_())
    }

    /// @return the ammo type that will be returned if useAmmo is called.
    /// `peekAmmo()`
    pub fn peek_ammo(this: &dyn Buildingc) -> Option<&'static dyn BulletTypeT> {
        (Self::of(this).tvt.get().peek_ammo)(this)
    }

    /// `peekAmmo()` of `TurretBuild`
    pub fn peek_ammo_base(this: &dyn Buildingc) -> Option<&'static dyn BulletTypeT> {
        Self::of(this).ammo.borrow().last().map(|e| e.type_())
    }

    /// @return whether the turret has ammo.
    /// `hasAmmo()`
    pub fn has_ammo(this: &dyn Buildingc) -> bool {
        (Self::of(this).tvt.get().has_ammo)(this)
    }

    /// `hasAmmo()` of `TurretBuild`
    pub fn has_ammo_base(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        let per_shot = me.outer.ammo_per_shot.get();
        // make sure the last ammo entry is valid
        {
            let mut ammo = me.ammo.borrow_mut();
            if ammo.len() >= 2 && ammo.last().unwrap().amount() < per_shot {
                for i in 0..ammo.len() {
                    if ammo[i].amount() >= per_shot {
                        let last = ammo.len() - 1;
                        ammo.swap(last, i);
                        break;
                    }
                }
            }
        }

        if !this.can_consume() {
            return false;
        }

        let ammo = me.ammo.borrow();
        !ammo.is_empty() && (ammo.last().unwrap().amount() >= per_shot || this.cheating())
    }

    /// `charging()`
    pub fn charging(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        me.queued_bullets.get() > 0 && me.outer.shoot.get().pattern().first_shot_delay.get() > 0.0
    }

    /// `handleReload()`
    pub fn handle_reload(this: &dyn Buildingc) {
        let me = Self::of(this);
        if (me.outer.reload_while_charging.get() || !Self::charging(this))
            && me.reload_counter().get() < me.outer.reload.get()
        {
            (me.tvt.get().update_reload)(this);
            ReloadTurretBuild::update_cooling(this);
        }
    }

    /// `updateReload()`
    pub fn update_reload_base(this: &dyn Buildingc) {
        let me = Self::of(this);
        let rv = ReloadTurretBuild::of(this).rvt.get();
        me.reload_counter().set(
            me.reload_counter().get()
                + this.delta() * (rv.ammo_reload_multiplier)(this) * (rv.base_reload_speed)(this),
        );
    }

    /// `updateShooting()`
    pub fn update_shooting_base(this: &dyn Buildingc) {
        let me = Self::of(this);
        if me.reload_counter().get() >= me.outer.reload.get()
            && !Self::charging(this)
            && me.shoot_warmup.get() >= me.outer.min_warmup.get()
        {
            let ty = Self::peek_ammo(this).expect("NullPointerException: ammo");
            Self::shoot(this, ty);

            me.reload_counter()
                .set(me.reload_counter().get() % me.outer.reload.get());
        }
    }

    /// `shoot(BulletType type)`
    pub fn shoot(this: &dyn Buildingc, ty: &'static dyn BulletTypeT) {
        let me = Self::of(this);
        let o = me.outer;
        let rotation = me.base_rotation().get();
        let bullet_x =
            this.x() + Angles::trnsx_xy(rotation - 90.0, o.shoot_x.get(), o.shoot_y.get());
        let bullet_y =
            this.y() + Angles::trnsy_xy(rotation - 90.0, o.shoot_x.get(), o.shoot_y.get());

        if o.shoot.get().pattern().first_shot_delay.get() > 0.0 {
            o.charge_sound.borrow().at_pitch(
                bullet_x,
                bullet_y,
                Mathf::random_range(o.sound_pitch_min.get(), o.sound_pitch_max.get()),
            );
            ty.charge_effect.get().at_rot(bullet_x, bullet_y, rotation);
        }

        let pattern = ty.shoot_pattern.get().unwrap_or(o.shoot.get());
        let Some(me_rc) = this.rc_buildingc() else {
            return;
        };
        let me_rc2 = me_rc.clone();
        let mut handler =
            move |x_offset: f32, y_offset: f32, angle: f32, delay: f32, mover: Option<Mover>| {
                let t = TurretBuild::of(&*me_rc2);
                t.queued_bullets.set(t.queued_bullets.get() + 1);
                let barrel = t.barrel_counter.get();
                if delay > 0.0 {
                    let rc = me_rc2.clone();
                    Time::run(delay, move || {
                        let t = TurretBuild::of(&*rc);
                        // hack: make sure the barrel is the same as what it was when the bullet was queued to fire
                        let prev = t.barrel_counter.get();
                        t.barrel_counter.set(barrel);
                        TurretBuild::bullet(&*rc, ty, x_offset, y_offset, angle, mover.clone());
                        t.barrel_counter.set(prev);
                    });
                } else {
                    TurretBuild::bullet(&*me_rc2, ty, x_offset, y_offset, angle, mover);
                }
            };
        let rc3 = me_rc.clone();
        pattern.shoot_barrel(
            me.barrel_counter.get(),
            &mut handler,
            Some(&mut || {
                let t = TurretBuild::of(&*rc3);
                t.barrel_counter.set(t.barrel_counter.get() + 1);
            }),
        );

        if o.consume_ammo_once.get() {
            Self::use_ammo(this);
        }
    }

    /// `bullet(BulletType type, float xOffset, float yOffset, float angleOffset, Mover mover)`
    pub fn bullet(
        this: &dyn Buildingc,
        ty: &'static dyn BulletTypeT,
        x_offset: f32,
        y_offset: f32,
        angle_offset: f32,
        mover: Option<Mover>,
    ) {
        let me = Self::of(this);
        let o = me.outer;
        me.queued_bullets.set(me.queued_bullets.get() - 1);

        if this.dead() || (!o.consume_ammo_once.get() && !Self::has_ammo(this)) {
            return;
        }

        let rotation = me.base_rotation().get();
        let x_spread = Mathf::range(o.x_rand.get());
        let bullet_x = this.x()
            + Angles::trnsx_xy(
                rotation - 90.0,
                o.shoot_x.get() + x_offset + x_spread,
                o.shoot_y.get() + y_offset,
            );
        let bullet_y = this.y()
            + Angles::trnsy_xy(
                rotation - 90.0,
                o.shoot_x.get() + x_offset + x_spread,
                o.shoot_y.get() + y_offset,
            );
        let shoot_angle =
            rotation + angle_offset + Mathf::range(o.inaccuracy.get() + ty.inaccuracy.get());
        let base_life =
            (1.0 - o.life_rnd.get()) + Mathf::random_f(o.life_rnd.get()) + o.extra_life.get();
        let tp = *me.target_pos.borrow();
        let life_scl = if ty.scale_life.get() {
            Mathf::clamp(
                (base_life + o.scale_lifetime_offset.get())
                    * Mathf::dst(bullet_x, bullet_y, tp.x, tp.y)
                    / ty.range.get(),
                Self::min_range(this) / ty.range.get(),
                Self::range_of(this) / ty.range.get(),
            )
        } else {
            base_life
        };

        // TODO aimX / aimY for multi shot turrets?
        let owner = this.rc_buildingc().map(|b| b as Rc<dyn Entityc>);
        let b = ty.create_full(CreateArgs {
            owner: owner.clone(),
            shooter: owner,
            team: this.team(),
            x: bullet_x,
            y: bullet_y,
            angle: shoot_angle,
            damage: -1.0,
            velocity_scl: (1.0 - o.velocity_rnd.get())
                + Mathf::random_f(o.velocity_rnd.get())
                + o.extra_velocity.get(),
            lifetime_scl: life_scl,
            data: None,
            mover,
            aim_x: tp.x,
            aim_y: tp.y,
            target: None,
        });
        (me.tvt.get().handle_bullet)(this, b.as_ref(), x_offset, y_offset, shoot_angle - rotation);

        (o.shoot_effect.get().unwrap_or(ty.shoot_effect.get())).at_rot_color(
            bullet_x,
            bullet_y,
            rotation + angle_offset,
            ty.hit_color.get(),
        );
        (o.smoke_effect.get().unwrap_or(ty.smoke_effect.get())).at_rot_color(
            bullet_x,
            bullet_y,
            rotation + angle_offset,
            ty.hit_color.get(),
        );
        let sound =
            if !std::sync::Arc::ptr_eq(&*ty.shoot_sound.borrow(), &crate::gen_::Sounds::none()) {
                ty.shoot_sound.borrow().clone()
            } else {
                o.shoot_sound.borrow().clone()
            };
        sound.at_volume(
            bullet_x,
            bullet_y,
            Mathf::random_range(o.sound_pitch_min.get(), o.sound_pitch_max.get()),
            o.shoot_sound_volume.get(),
        );

        o.ammo_use_effect.get().at_rot(
            this.x() - Angles::trnsx(rotation, o.ammo_eject_back.get()),
            this.y() - Angles::trnsy(rotation, o.ammo_eject_back.get()),
            rotation * Mathf::sign(x_offset) as f32,
        );

        if o.shake.get() > 0.0 {
            Effect::shake(o.shake.get(), o.shake.get(), this);
        }

        me.cur_recoil.set(1.0);
        if o.recoils.get() > 0 {
            if let Some(c) = me.cur_recoils.borrow_mut().as_mut() {
                let n = c.len() as i32;
                c[(me.barrel_counter.get() % n) as usize] = 1.0;
            }
        }
        me.heat.set(1.0);
        me.total_shots.set(me.total_shots.get() + 1);

        if !o.consume_ammo_once.get() {
            Self::use_ammo(this);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (BaseTurretBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.reload_counter().get());
        write.f(me.base_rotation().get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (BaseTurretBuild::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            let me = Self::of(this);
            me.reload_counter().set(read.f());
            me.base_rotation().set(read.f());
        }
    }

    /// `readSync(Reads read, byte revision)`
    pub fn read_sync(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        let me = Self::of(this);
        let old_rot = me.base_rotation().get();
        let old_reload = me.reload_counter().get();

        this.read_all(read, revision);

        me.base_rotation().set(old_rot);
        me.reload_counter().set(old_reload);
    }
}

impl ControlBlock for TurretBuild {
    /// `unit()`
    fn unit(&self) -> Rc<dyn Unitc> {
        if let Some(rc) = Entityc::rc_buildingc(self) {
            BlockUnitComp::tile_building(self.block_unit(), &rc);
        }
        self.unit.set_team(Teamc::team(self));
        self.unit.clone()
    }

    /// `canControl()`
    fn can_control(&self) -> bool {
        self.outer.player_controllable.get()
    }
}

impl HeatConsumer for TurretBuild {
    /// `sideHeat()`
    fn side_heat(&self) -> std::cell::RefMut<'_, Vec<f32>> {
        self.side_heat.borrow_mut()
    }

    /// `heatRequirement()`
    fn heat_requirement(&self) -> f32 {
        self.outer.heat_requirement.get()
    }
}

#[allow(unused_variables)]
impl Turret {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (ReloadTurret::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Turret>().expect("ClassCastException: not a Turret");
        if this_.draw_min_range.get() {
            let ts = crate::vars::Vars::tilesize as f32;
            crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get(), this_.min_range.get(), crate::graphics::pal::Pal::placing);
        }
    }

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Turret>().expect("ClassCastException: not a Turret");
        this_.drawer.get().draw_plan(this, plan, list);
    }

}

#[allow(unused_variables)]
impl Turret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Turret>().expect("ClassCastException: not a Turret");
        (ReloadTurret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_float_unit(Stat::inaccuracy(), a.inaccuracy.get() as i32 as f32, StatUnit::degrees());
        let pattern = a.shoot.get().pattern();
        stats.add_float_unit(Stat::reload(), 60.0 / (a.reload.get() + if !a.reload_while_charging.get() { pattern.first_shot_delay.get() } else { 0.0 }) * pattern.shots.get() as f32, StatUnit::perSecond());
        stats.add_bool(Stat::targetsAir(), a.target_air.get());
        stats.add_bool(Stat::targetsGround(), a.target_ground.get());
        if a.ammo_per_shot.get() != 1 {
            stats.add_float_unit(Stat::ammoUse(), a.ammo_per_shot.get() as f32, StatUnit::perShot());
        }
        if a.heat_requirement.get() > 0.0 {
            stats.add_float_unit(Stat::input(), a.heat_requirement.get(), StatUnit::heatUnits());
        }
        if a.heat_requirement.get() > 0.0 && a.max_heat_efficiency.get() > 0.0 {
            stats.add_float_unit(Stat::maxEfficiency(), (a.max_heat_efficiency.get() * 100.0) as i32 as f32, StatUnit::percent());
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (ReloadTurret::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<Turret>().expect("ClassCastException: not a Turret");
        if a.heat_requirement.get() > 0.0 {
            let (hr, mhe) = (a.heat_requirement.get(), a.max_heat_efficiency.get());
            a.add_bar("heat", std::rc::Rc::new(move |entity| {
                let (e1, e2) = (entity.clone(), entity.clone());
                Some(crate::ui::bar::Bar::new_prov(
                    std::rc::Rc::new(move || {
                        let h = TurretBuild::of(&*e1).heat_req.get();
                        arc_core::core::Core::bundle().format("bar.heatpercent", &[arc_core::rt::message_format::FmtArg::Long(h as i32 as i64), arc_core::rt::message_format::FmtArg::Long(((h / hr).min(mhe) * 100.0) as i32 as i64)])
                    }),
                    std::rc::Rc::new(|| crate::graphics::pal::Pal::lightOrange),
                    std::rc::Rc::new(move || TurretBuild::of(&*e2).heat_req.get() / hr),
                ))
            }));
        }
    }

}

#[allow(unused_variables, unused_imports)]
impl TurretBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (BaseTurretBuild::VT.draw_select)(this);

        if me.outer.draw_min_range.get() {
            Drawf::dash_circle(x, y, Self::min_range(this), Teamc::team(this).color.get());
        }
    }
}
