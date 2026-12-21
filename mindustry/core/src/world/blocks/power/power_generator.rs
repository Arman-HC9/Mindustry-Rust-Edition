// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/PowerGenerator.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use arc_core::audio::sound::Sound;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::content::bullets::Bullets;
use crate::entities::damage::Damage;
use crate::entities::effect_class::Effect;
use crate::entities::fires::Fires;
use crate::entities::puddles::Puddles;
use crate::game::team::Team;
use crate::vars::Vars;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::entities::effect_class::EffectT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::type_::liquid::LiquidT;
use crate::world::block::BlockT;
use crate::world::meta::stat::Stat;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_distributor::PowerDistributor;

/// `PowerGenerator`
pub struct PowerGenerator {
    pub power_distributor: PowerDistributor,
    /// The amount of power produced per tick in case of an efficiency of 1.0, which represents 100%.
    pub power_production: Cell<f32>,
    pub generation_type: Cell<&'static Stat>,
    pub explode_effect: Cell<&'static dyn EffectT>,
    pub explode_sound: RefCell<Arc<Sound>>,
    pub explosion_radius: Cell<i32>,
    pub explosion_damage: Cell<i32>,
    pub explosion_puddles: Cell<i32>,
    pub explosion_puddle_range: Cell<f32>,
    pub explosion_puddle_amount: Cell<f32>,
    pub explosion_puddle_liquid: Cell<Option<&'static dyn LiquidT>>,
    pub explosion_min_warmup: Cell<f32>,
    pub explosion_shake: Cell<f32>,
    pub explosion_shake_duration: Cell<f32>,
    pub explosion_breaks_props: Cell<bool>,
    /// Size of scorch effect on the ground after explosion. Value from 1-9. < 1 to disable.
    pub explosion_scorch_size: Cell<i32>,
    /// Chance for each tile in the explosion radius to catch on fire.
    pub explosion_ignition_chance: Cell<f32>,
    /// If true, the ignition chance decreases with distance.
    pub explosion_scale_ignition_chance: Cell<bool>,
    /// The speed at which ignition spreads.
    pub explosion_speed: Cell<f32>,
    /// Extra number of fireballs spawned from explosions.
    pub explosion_fireballs: Cell<i32>,
    pub drawer: Cell<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
}

impl std::ops::Deref for PowerGenerator {
    type Target = PowerDistributor;

    fn deref(&self) -> &PowerDistributor {
        &self.power_distributor
    }
}

crate::impl_content!(PowerGenerator, power_distributor, PowerGenerator::VT, unlockable);
crate::impl_block!(PowerGenerator, PowerGenerator::BVT);

impl PowerGenerator {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.PowerGenerator", load: Self::load_drawer, ..PowerDistributor::VT };
    /// `load()`: the parent's, then `drawer.load(this)`
    pub fn load_drawer(this: &dyn crate::ctype::content::ContentT) {
        (PowerDistributor::VT.load)(this);
        let b = this.find_class::<PowerGenerator>().expect("ClassCastException: not a PowerGenerator");
        b.drawer.get().load(b.this());
    }

    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
 outputs_items: |_| false, build_type: Some(GeneratorBuild::create), icons: Self::icons_vt, ..PowerDistributor::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<PowerGenerator>().expect("ClassCastException: not a PowerGenerator");
        b.drawer.get().final_icons(this)
    }

    /// `getDisplayedPowerProduction()`
    pub fn get_displayed_power_production(&self) -> f32 {
        self.power_production.get()
    }

    /// The fields and the constructor body of `PowerGenerator(String name)`.
    pub fn new_part(name: &str) -> PowerGenerator {
        let this = PowerGenerator {
            power_distributor: PowerDistributor::new_part(name),
            power_production: Cell::new(0.0),
            generation_type: Cell::new(Stat::basePowerGeneration()),
            explode_effect: Cell::new(crate::content::fx::Fx::none().this()),
            explode_sound: RefCell::new(crate::gen_::Sounds::none()),
            explosion_radius: Cell::new(12),
            explosion_damage: Cell::new(0),
            explosion_puddles: Cell::new(10),
            explosion_puddle_range: Cell::new(crate::vars::Vars::tilesize as f32 * 2.0),
            explosion_puddle_amount: Cell::new(100.0),
            explosion_puddle_liquid: Cell::new(None),
            explosion_min_warmup: Cell::new(0.0),
            explosion_shake: Cell::new(0.0),
            explosion_shake_duration: Cell::new(6.0),
            explosion_breaks_props: Cell::new(true),
            explosion_scorch_size: Cell::new(0),
            explosion_ignition_chance: Cell::new(0.0),
            explosion_scale_ignition_chance: Cell::new(true),
            explosion_speed: Cell::new(0.4),
            explosion_fireballs: Cell::new(0),
            drawer: Cell::new(crate::world::draw::draw_default::DrawDefault::new()),
        };
        this.sync.set(true);
        this.base_explosiveness.set(5.0);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::generator]);
        this
    }

    /// `PowerGenerator(String name)`
    pub fn new(name: &str) -> &'static PowerGenerator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `PowerGenerator.GeneratorBuild`
pub struct GeneratorBuild {
    pub building: Building,
    /// the outer block (`PowerGenerator.this`)
    pub outer: &'static PowerGenerator,
    pub generate_time: Cell<f32>,
    /// The efficiency of the producer. An efficiency of 1.0 means 100%
    pub production_efficiency: Cell<f32>,
    /// the methods overridden by subclasses (`shouldExplode`, `createExplosion`, `onExplosion`)
    pub gvt: Cell<&'static GeneratorBuildVt>,
}

/// The methods of `GeneratorBuild` that subclasses override (reactors).
pub struct GeneratorBuildVt {
    pub should_explode: fn(&dyn Buildingc) -> bool,
    pub create_explosion: fn(&dyn Buildingc),
    pub on_explosion: fn(&dyn Buildingc),
}

impl std::ops::Deref for GeneratorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(GeneratorBuild, building, GeneratorBuild::VT);

impl GeneratorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: |this| Self::of(this).outer.drawer.get().draw(this),
        draw_light: |this| { (Building::VT.draw_light)(this); Self::of(this).outer.drawer.get().draw_light(this); },
        warmup: Self::warmup,
        on_destroyed: Self::on_destroyed,
        ambient_volume: Self::ambient_volume,
        get_power_production: Self::get_power_production,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "GeneratorBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `GeneratorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> GeneratorBuild {
        let c: &'static dyn crate::ctype::content::ContentT = outer;
        GeneratorBuild {
            building: Building::new_part(),
            outer: c.find_class::<PowerGenerator>().expect("ClassCastException: not a PowerGenerator"),
            generate_time: Cell::new(0.0),
            production_efficiency: Cell::new(0.0),
            gvt: Cell::new(&Self::GVT),
        }
    }

    /// `new GeneratorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(GeneratorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &GeneratorBuild {
        this.find_class::<GeneratorBuild>().expect("ClassCastException: not a GeneratorBuild")
    }

    /// `warmup()`
    pub fn warmup(this: &dyn Buildingc) -> f32 {
        if this.enabled() {
            Self::of(this).production_efficiency.get()
        } else {
            0.0
        }
    }

    pub const GVT: GeneratorBuildVt = GeneratorBuildVt { should_explode: Self::should_explode_base, create_explosion: Self::create_explosion_base, on_explosion: Self::on_explosion_base };

    /// `onDestroyed()`
    pub fn on_destroyed(this: &dyn Buildingc) {
        (Building::VT.on_destroyed)(this);

        if Vars::state().rules.reactor_explosions {
            (Self::of(this).gvt.get().create_explosion)(this);
        }
    }

    /// `shouldExplode()`
    pub fn should_explode_base(this: &dyn Buildingc) -> bool {
        this.warmup() >= Self::of(this).outer.explosion_min_warmup.get()
    }

    /// `createExplosion()`
    pub fn create_explosion_base(this: &dyn Buildingc) {
        let me = Self::of(this);
        if (me.gvt.get().should_explode)(this) {
            (me.gvt.get().on_explosion)(this);
        }
    }

    /// `onExplosion()`
    pub fn on_explosion_base(this: &dyn Buildingc) {
        let o = Self::of(this).outer;
        let ts = Vars::tilesize as f32;
        let (x, y) = (this.x(), this.y());

        if o.explosion_damage.get() > 0 {
            Damage::damage_team(None, x, y, o.explosion_radius.get() as f32 * ts, o.explosion_damage.get() as f32);
        }

        if o.explosion_ignition_chance.get() > 0.0 || o.explosion_breaks_props.get() {
            let (cx, cy) = (this.tile_x(), this.tile_y());
            let radius = o.explosion_radius.get();
            Geometry::circle(cx, cy, radius, |tx, ty| {
                let t = Vars::world().tile(tx, ty);
                let dst = Mathf::dst(cx as f32, cy as f32, tx as f32, ty as f32);

                // Create fires
                if o.explosion_ignition_chance.get() > 0.0
                    && Mathf::chance((o.explosion_ignition_chance.get() * (if o.explosion_scale_ignition_chance.get() { 1.0 - Mathf::sqrt(dst / radius as f32) } else { 1.0 })) as f64)
                {
                    let t2 = t.clone();
                    Time::run(dst / o.explosion_speed.get(), move || {
                        Fires::create(t2.as_ref());
                    });
                }

                // Break boulders
                if o.explosion_breaks_props.get() {
                    if let Some(t) = t.clone() {
                        if t.block().unit_move_breakable.get() {
                            // Probably a good enough indicator
                            let block = t.block();
                            crate::world::blocks::construct_block::ConstructBlock::deconstruct_finish(Some(t), Some(block), None);
                        }
                    }
                }
            });
        }

        if o.explosion_fireballs.get() > 0 {
            let amount = Mathf::random_int_range(1, o.explosion_fireballs.get());
            for _ in 0..amount {
                Bullets::fireball().create_net(Team::derelict(), x, y, Mathf::random_f(360.0), -1.0, Mathf::random_range(0.5, 1.0), 1.0);
            }
        }

        o.explode_effect.get().at_pos(this);
        o.explode_sound.borrow().at_pos(this);

        if let Some(liquid) = o.explosion_puddle_liquid.get() {
            for _ in 0..o.explosion_puddles.get() {
                let mut v = Vec2::new(0.0, 0.0);
                v.trns(Mathf::random_f(360.0), Mathf::random_f(o.explosion_puddle_range.get()));
                if let Some(tile) = Vars::world().tile_world(x + v.x, y + v.y) {
                    Puddles::deposit(&tile, liquid, o.explosion_puddle_amount.get());
                }
            }
        }

        if o.explosion_shake.get() > 0.0 {
            Effect::shake(o.explosion_shake.get(), o.explosion_shake_duration.get(), this);
        }

        if o.explosion_scorch_size.get() > 0 {
            Effect::scorch(x, y, o.explosion_scorch_size.get());
        }
    }

    /// `ambientVolume()`
    pub fn ambient_volume(this: &dyn Buildingc) -> f32 {
        Mathf::clamp01(Self::of(this).production_efficiency.get())
    }

    /// `getPowerProduction()`
    pub fn get_power_production(this: &dyn Buildingc) -> f32 {
        let s = Self::of(this);
        if this.enabled() {
            s.outer.power_production.get() * s.production_efficiency.get()
        } else {
            0.0
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let s = Self::of(this);
        write.f(s.production_efficiency.get());
        write.f(s.generate_time.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let s = Self::of(this);
        s.production_efficiency.set(read.f());
        if revision >= 1 {
            s.generate_time.set(read.f());
        }
    }
}

#[allow(unused_variables)]
impl PowerGenerator {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerGenerator>().expect("ClassCastException: not a PowerGenerator");
        this_.drawer.get().draw_plan(this, plan, list);
    }

}

#[allow(unused_variables)]
impl PowerGenerator {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<PowerGenerator>().expect("PowerGenerator");
        (PowerDistributor::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(a.generation_type.get(), a.power_production.get() * 60.0, StatUnit::powerSecond());
    }

    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        use std::rc::Rc;
        (PowerDistributor::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerGenerator>().expect("PowerGenerator");
        if a.has_power.get() && a.outputs_power.get() {
            a.add_bar("power", Rc::new(move |entity| {
                let (e1, e2) = (entity.clone(), entity.clone());
                Some(crate::ui::bar::Bar::new_prov(
                    Rc::new(move || arc_core::core::Core::bundle().format("bar.poweroutput", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::fixed(GeneratorBuild::get_power_production(&*e1) * 60.0 * e1.time_scale(), 1))])),
                    Rc::new(|| crate::graphics::pal::Pal::powerBar),
                    Rc::new(move || GeneratorBuild::of(&*e2).production_efficiency.get()),
                ))
            }));
        }
    }

}
