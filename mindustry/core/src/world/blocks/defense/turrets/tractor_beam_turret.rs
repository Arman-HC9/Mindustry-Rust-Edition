// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/TractorBeamTurret.java

// PORT-INCOMPLETE: the beam loop sound (`control.sound.loop`).

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::content::status_effects::StatusEffects;
use crate::entities::units_class::Units;
use crate::gen_::Unitc;
use crate::vars::Vars;
use crate::world::blocks::defense::turrets::base_turret::{BaseTurretBuild, BaseTurretBuildVt};
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::base_turret::BaseTurret;

/// `TractorBeamTurret`
#[mindustry_attrs::loads]
pub struct TractorBeamTurret {
    pub base_turret: BaseTurret,
    pub timer_target: Cell<i32>,
    pub retarget_time: Cell<f32>,
    pub shoot_cone: Cell<f32>,
    pub shoot_length: Cell<f32>,
    pub laser_width: Cell<f32>,
    pub force: Cell<f32>,
    pub scaled_force: Cell<f32>,
    pub damage: Cell<f32>,
    pub target_air: Cell<bool>,
    pub target_ground: Cell<bool>,
    pub laser_color: Cell<Color>,
    pub status: Cell<Option<&'static crate::type_::status_effect::StatusEffect>>,
    pub status_duration: Cell<f32>,
    pub status_chance: Cell<f32>,
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub shoot_sound_volume: Cell<f32>,
    #[load("@-base", fallback = "block-@size")]
    pub base_region: RefCell<TextureRegion>,
    #[load("@-laser")]
    pub laser: RefCell<TextureRegion>,
    #[load("@-laser-start", fallback = "@-laser-end")]
    pub laser_start: RefCell<TextureRegion>,
    #[load("@-laser-end")]
    pub laser_end: RefCell<TextureRegion>,
}

impl std::ops::Deref for TractorBeamTurret {
    type Target = BaseTurret;

    fn deref(&self) -> &BaseTurret {
        &self.base_turret
    }
}

crate::impl_content!(TractorBeamTurret, base_turret, TractorBeamTurret::VT, unlockable);
crate::impl_block!(TractorBeamTurret, TractorBeamTurret::BVT);

impl TractorBeamTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.TractorBeamTurret", init: Self::init_content, ..BaseTurret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(TractorBeamBuild::create),  icons: Self::icons_vt, ..BaseTurret::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<TractorBeamTurret>().expect("ClassCastException: not a TractorBeamTurret");
        vec![b.base_region.borrow().clone(), this.block().region.borrow().clone()]
    }

    /// The fields and the constructor body of `TractorBeamTurret(String name)`.
    pub fn new_part(name: &str) -> TractorBeamTurret {
        let this = TractorBeamTurret {
            base_turret: BaseTurret::new_part(name),
            timer_target: Cell::new(0),
            retarget_time: Cell::new(5.0),
            shoot_cone: Cell::new(6.0),
            shoot_length: Cell::new(5.0),
            laser_width: Cell::new(0.6),
            force: Cell::new(0.3),
            scaled_force: Cell::new(0.0),
            damage: Cell::new(0.0),
            target_air: Cell::new(true),
            target_ground: Cell::new(false),
            laser_color: Cell::new(Color::white),
            status: Cell::new(crate::content::status_effects::StatusEffects::none_opt()),
            status_duration: Cell::new(300.0),
            status_chance: Cell::new(1.0),
            shoot_sound: RefCell::new(crate::gen_::Sounds::beamParallax()),
            shoot_sound_volume: Cell::new(0.9),
            base_region: RefCell::new(Default::default()),
            laser: RefCell::new(Default::default()),
            laser_start: RefCell::new(Default::default()),
            laser_end: RefCell::new(Default::default()),
        };
        this.timer_target.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.rotate_speed.set(10.0);
        this.coolant_multiplier.set(1.0);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this
    }

    /// `TractorBeamTurret(String name)`
    pub fn new(name: &str) -> &'static TractorBeamTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl TractorBeamTurret {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::blocks::defense::turrets::base_turret::BaseTurret::init_content(c);
        let this = c.find_class::<TractorBeamTurret>().expect("TractorBeamTurret");
        this.update_clip_radius(this.range.get() + Vars::tilesize as f32);
    }
}

/// `TractorBeamTurret.TractorBeamBuild`
pub struct TractorBeamBuild {
    pub base_turret_build: BaseTurretBuild,
    /// the outer block (`TractorBeamTurret.this`)
    pub outer: &'static TractorBeamTurret,
    pub target: RefCell<Option<Rc<dyn Unitc>>>,
    pub last_x: Cell<f32>,
    pub last_y: Cell<f32>,
    pub strength: Cell<f32>,
    pub any: Cell<bool>,
    pub coolant_multiplier: Cell<f32>,
}

impl std::ops::Deref for TractorBeamBuild {
    type Target = BaseTurretBuild;

    fn deref(&self) -> &BaseTurretBuild {
        &self.base_turret_build
    }
}

crate::gen_::building::impl_building!(TractorBeamBuild, base_turret_build, TractorBeamBuild::VT);

impl TractorBeamBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        should_consume: |this| (BaseTurretBuild::VT.should_consume)(this) && Self::of(this).target.borrow().is_some(),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "TractorBeamBuild".to_string(),
        ..BaseTurretBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let size = this.block().size.get() as f32;
        let rotation = me.base_turret_build.turret_rotation.get();
        Draw::rect_region(&o.base_region.borrow(), this.x(), this.y());
        Drawf::shadow_region_rotation(&this.block().region.borrow(), this.x() - (size / 2.0), this.y() - (size / 2.0), rotation - 90.0);
        Draw::rect_rot(&this.block().region.borrow(), this.x(), this.y(), rotation - 90.0);

        // draw laser if applicable
        if me.any.get() && !this.is_payload() {
            Draw::z(Layer::bullet);
            let ang = this.angle_to_xy(me.last_x.get(), me.last_y.get());

            Draw::mixcol_a(&o.laser_color.get(), Mathf::absin_time(4.0, 0.6));

            Drawf::laser_scale(
                &o.laser.borrow(), &o.laser_start.borrow(), &o.laser_end.borrow(),
                this.x() + Angles::trnsx(ang, o.shoot_length.get()), this.y() + Angles::trnsy(ang, o.shoot_length.get()),
                me.last_x.get(), me.last_y.get(), me.strength.get() * this.efficiency() * o.laser_width.get(),
            );

            Draw::mixcol();
        }
    }

    /// The fields of a new `TractorBeamBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> TractorBeamBuild {
        let c: &'static dyn ContentT = outer;
        TractorBeamBuild {
            base_turret_build: { let b = BaseTurretBuild::new_part(outer); b.btvt.set(&TractorBeamBuild::BTVT); b },
            outer: c.find_class::<TractorBeamTurret>().expect("ClassCastException: not a TractorBeamTurret"),
            target: RefCell::new(None),
            last_x: Cell::new(0.0),
            last_y: Cell::new(0.0),
            strength: Cell::new(0.0),
            any: Cell::new(false),
            coolant_multiplier: Cell::new(1.0),
        }
    }

    /// `new TractorBeamBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(TractorBeamBuild)build`
    pub fn of(this: &dyn Buildingc) -> &TractorBeamBuild {
        this.find_class::<TractorBeamBuild>().expect("ClassCastException: not a TractorBeamBuild")
    }

    pub const BTVT: BaseTurretBuildVt = BaseTurretBuildVt { estimate_dps: Self::estimate_dps };

    /// `estimateDps()`
    pub fn estimate_dps(this: &dyn Buildingc) -> f32 {
        let me = Self::of(this);
        if !me.any.get() || me.outer.damage.get() <= 0.0 {
            return 0.0;
        }
        me.outer.damage.get() * 60.0 * this.efficiency() * me.coolant_multiplier.get()
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let b = BaseTurretBuild::of(this);
        let delta = Time::get().delta;

        // value is 0-1
        if b.activation_timer.get() > 0.0 {
            b.activation_timer.set(b.activation_timer.get() - delta);
            return;
        }

        let eff = this.efficiency() * me.coolant_multiplier.get();
        let edelta = eff * this.delta();
        let range = o.range.get();

        // retarget
        if this.timer_index(o.timer_target.get(), o.retarget_time.get()) {
            let (ta, tg) = (o.target_air.get(), o.target_ground.get());
            *me.target.borrow_mut() = Units::closest_enemy(this.team(), this.x(), this.y(), range, |u| u.check_target(ta, tg));
        }

        // consume coolant
        let target = me.target.borrow().clone();
        if let (Some(_), Some(coolant)) = (&target, o.coolant.get()) {
            let max_used = coolant.as_liquid_base().expect("ConsumeLiquidBase").liquid_base().amount.get();
            let (liquid, have) = {
                let l = this.liquids();
                let l = l.as_ref().unwrap();
                (l.current(), l.get(l.current()))
            };

            let used = have.min(max_used * delta).min((0.0f32).max((1.0 / me.coolant_multiplier.get()) / liquid.heat_capacity.get()));
            this.liquids().as_mut().unwrap().remove(liquid, used);

            if Mathf::chance(0.06 * used as f64) {
                let half = o.size.get() as f32 * Vars::tilesize as f32 / 2.0;
                o.cool_effect.get().at(this.x() + Mathf::range(half), this.y() + Mathf::range(half));
            }

            me.coolant_multiplier.set(1.0 + (used * liquid.heat_capacity.get() * me.coolant_multiplier.get()));
        }

        me.any.set(false);

        // look at target
        if let Some(target) = target.filter(|t| t.within_pos(this, range + t.hit_size() / 2.0) && !std::ptr::eq(t.team(), this.team()) && t.check_target(o.target_air.get(), o.target_ground.get()) && this.efficiency() > 0.02) {
            // PORT-INCOMPLETE: `control.sound.loop(shootSound, this, shootSoundVolume)` (client only)
            let dest = this.angle_to(&*target);
            b.turret_rotation.set(Angles::move_toward(b.turret_rotation.get(), dest, o.rotate_speed.get() * edelta));
            me.last_x.set(target.x());
            me.last_y.set(target.y());
            me.strength.set(Mathf::lerp_delta(me.strength.get(), 1.0, 0.1));

            if Angles::within(b.turret_rotation.get(), dest, o.shoot_cone.get()) {
                if o.damage.get() > 0.0 {
                    target.damage_continuous_pierce(o.damage.get() * eff * this.time_scale() * Vars::state().rules.block_damage(this.team()));
                }

                if let Some(status) = o.status.get() {
                    if !std::ptr::eq(status, StatusEffects::none()) && Mathf::chance(o.status_chance.get() as f64) {
                        target.apply_duration(status, o.status_duration.get());
                    }
                }

                me.any.set(true);
                let mut v = Vec2::new(this.x(), this.y());
                v.sub_xy(target.x(), target.y()).limit((o.force.get() + (1.0 - target.dst_pos(this) / range) * o.scaled_force.get()) * edelta);
                target.impulse_net(v);
            }
        } else {
            me.strength.set(Mathf::lerp_delta(me.strength.get(), 0.0, 0.1));
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (BaseTurretBuild::VT.write)(this, write);
        write.f(BaseTurretBuild::of(this).turret_rotation.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (BaseTurretBuild::VT.read_revision)(this, read, revision);
        BaseTurretBuild::of(this).turret_rotation.set(read.f());
    }
}

#[allow(unused_variables)]
impl TractorBeamTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<TractorBeamTurret>().expect("ClassCastException: not a TractorBeamTurret");
        (BaseTurret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_bool(Stat::targetsAir(), a.target_air.get());
        stats.add_bool(Stat::targetsGround(), a.target_ground.get());
        if a.damage.get() > 0.0 {
            stats.add_float_unit(Stat::damage(), a.damage.get() * 60.0, StatUnit::perSecond());
        }
        if let Some(status) = a.status.get() {
            if !std::ptr::eq(status, crate::content::status_effects::StatusEffects::none()) && a.status_chance.get() > 0.0 {
                stats.add_string(Stat::status(), &StatValues::status_text(status, a.status_duration.get(), a.status_chance.get()), &[]);
            }
        }
    }

}
