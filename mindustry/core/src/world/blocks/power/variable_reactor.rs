// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/VariableReactor.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::world::blocks::heat::heat_consumer::HeatConsumer;
use crate::world::blocks::power::power_generator::{GeneratorBuild, GeneratorBuildVt};
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_generator::PowerGenerator;

/// `VariableReactor`
#[mindustry_attrs::loads]
pub struct VariableReactor {
    pub power_generator: PowerGenerator,
    pub max_heat: Cell<f32>,
    /// How quickly instability moves towards 1, per frame.
    pub unstable_speed: Cell<f32>,
    pub warmup_speed: Cell<f32>,
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub effect_chance: Cell<f32>,
    pub effect_color: Cell<Color>,
    pub flash_threshold: Cell<f32>,
    pub flash_alpha: Cell<f32>,
    pub flash_speed: Cell<f32>,
    pub flash_color1: Cell<Color>,
    pub flash_color2: Cell<Color>,
    #[load("@-lights")]
    pub lights_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for VariableReactor {
    type Target = PowerGenerator;

    fn deref(&self) -> &PowerGenerator {
        &self.power_generator
    }
}

crate::impl_content!(VariableReactor, power_generator, VariableReactor::VT, unlockable);
crate::impl_block!(VariableReactor, VariableReactor::BVT);

impl VariableReactor {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.VariableReactor", ..PowerGenerator::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(VariableReactorBuild::create), ..PowerGenerator::BVT };

    /// The fields and the constructor body of `VariableReactor(String name)`.
    pub fn new_part(name: &str) -> VariableReactor {
        let this = VariableReactor {
            power_generator: PowerGenerator::new_part(name),
            max_heat: Cell::new(100.0),
            unstable_speed: Cell::new(1.0 / 60.0 / 3.0),
            warmup_speed: Cell::new(0.1),
            effect: Cell::new(crate::content::fx::Fx::flux_vapor().this()),
            effect_chance: Cell::new(0.05),
            effect_color: Cell::new(Color::value_of("ffdf9d")),
            flash_threshold: Cell::new(0.01),
            flash_alpha: Cell::new(0.4),
            flash_speed: Cell::new(7.0),
            flash_color1: Cell::new(Color::red),
            flash_color2: Cell::new(Color::value_of("89e8b6")),
            lights_region: RefCell::new(Default::default()),
        };
        this.power_production.set(20.0);
        this.rebuildable.set(false);
        this.explosion_radius.set(16);
        this.explosion_damage.set(1500);
        this.explode_effect.set(crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![
            crate::content::fx::Fx::big_shockwave().this(),
            crate::entities::effect::wrap_effect::WrapEffect::new_effect_color(crate::content::fx::Fx::titan_smoke().this(), Color::value_of("e3ae6f")),
        ]));
        *this.explode_sound.borrow_mut() = crate::gen_::Sounds::explosionReactor2();
        this.explosion_puddles.set(70);
        this.explosion_puddle_range.set((crate::vars::Vars::tilesize as f32) * 6.0);
        this.explosion_puddle_liquid.set(crate::content::liquids::Liquids::slag_opt());
        this.explosion_puddle_amount.set(100.0);
        this
    }

    /// `VariableReactor(String name)`
    pub fn new(name: &str) -> &'static VariableReactor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `VariableReactor.VariableReactorBuild`
pub struct VariableReactorBuild {
    pub generator_build: GeneratorBuild,
    /// the outer block (`VariableReactor.this`)
    pub outer: &'static VariableReactor,
    pub side_heat: RefCell<Vec<f32>>,
    pub heat: Cell<f32>,
    pub instability: Cell<f32>,
    pub total_progress: Cell<f32>,
    pub warmup: Cell<f32>,
    pub flash: Cell<f32>,
}

impl std::ops::Deref for VariableReactorBuild {
    type Target = GeneratorBuild;

    fn deref(&self) -> &GeneratorBuild {
        &self.generator_build
    }
}

crate::gen_::building::impl_building!(VariableReactorBuild, generator_build, VariableReactorBuild::VT);

impl VariableReactorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        as_heat_consumer: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
                total_progress: |this| Self::of(this).total_progress.get(),
        warmup: |this| Self::of(this).warmup.get(),
        update_efficiency_multiplier: Self::update_efficiency_multiplier,
        sense: Self::sense,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "VariableReactorBuild".to_string(),
        ..GeneratorBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (GeneratorBuild::VT.draw)(this);

        let me = Self::of(this);
        let o = me.outer;
        if me.instability.get() > o.flash_threshold.get() {
            if !Vars::state().is_paused() {
                me.flash.set(me.flash.get() + (1.0 + ((me.instability.get() - o.flash_threshold.get()) / (1.0 - o.flash_threshold.get())) * o.flash_speed.get()) * Time::get().delta);
            }
            Draw::z(Layer::blockAdditive);
            Draw::blend(Blending::additive);
            Draw::color_lerp(&o.flash_color1.get(), &o.flash_color2.get(), Mathf::absin(me.flash.get(), 8.0, 1.0));
            Draw::alpha(o.flash_alpha.get() * Mathf::clamp01((me.instability.get() - o.flash_threshold.get()) / (1.0 - o.flash_threshold.get()) * 4.0));
            Draw::rect_region(&o.lights_region.borrow(), this.x(), this.y());
            Draw::blend_reset();
        }
    }

    /// The fields of a new `VariableReactorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> VariableReactorBuild {
        let c: &'static dyn ContentT = outer;
        let gb = GeneratorBuild::new_part(outer);
        gb.gvt.set(&Self::GVT);
        VariableReactorBuild {
            generator_build: gb,
            outer: c.find_class::<VariableReactor>().expect("ClassCastException: not a VariableReactor"),
            side_heat: RefCell::new(vec![0.0; 4]),
            heat: Cell::new(0.0),
            instability: Cell::new(0.0),
            total_progress: Cell::new(0.0),
            warmup: Cell::new(0.0),
            flash: Cell::new(0.0),
        }
    }

    /// `new VariableReactorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(VariableReactorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &VariableReactorBuild {
        this.find_class::<VariableReactorBuild>().expect("ClassCastException: not a VariableReactorBuild")
    }

    pub const GVT: GeneratorBuildVt = GeneratorBuildVt { should_explode: |this| Self::of(this).heat.get() > 0.0, ..GeneratorBuild::GVT };

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let outer = me.outer;
        let g = GeneratorBuild::of(this);
        let mut side = me.side_heat.borrow().clone();
        me.heat.set(this.calculate_heat(&mut side));
        *me.side_heat.borrow_mut() = side;

        g.production_efficiency.set(this.efficiency());
        me.warmup.set(Mathf::lerp_delta(me.warmup.get(), if g.production_efficiency.get() > 0.0 { 1.0 } else { 0.0 }, outer.warmup_speed.get()));

        if me.instability.get() >= 1.0 {
            this.kill();
        }

        me.total_progress.set(me.total_progress.get() + g.production_efficiency.get() * Time::get().delta);

        if Mathf::chance_delta((outer.effect_chance.get() * me.warmup.get()) as f64) {
            outer.effect.get().at_color(this.x(), this.y(), outer.effect_color.get());
        }
    }

    /// `updateEfficiencyMultiplier()`
    pub fn update_efficiency_multiplier(this: &dyn Buildingc) {
        let me = Self::of(this);
        let outer = me.outer;
        let target = Mathf::clamp01(me.heat.get() / outer.max_heat.get());
        let efficiency_met = Mathf::clamp01(if Mathf::zero(target) { 1.0 } else { this.efficiency() / target });
        let met = efficiency_met >= 0.99999;
        me.instability.set(Mathf::approach_delta(me.instability.get(), if met { 0.0 } else { 1.0 }, if met { 0.5 } else { outer.unstable_speed.get() * (1.0 - efficiency_met) }));
        this.set_efficiency(this.efficiency() * target);
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::heat {
            return Self::of(this).heat.get() as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (GeneratorBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.heat.get());
        write.f(me.instability.get());
        write.f(me.warmup.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (GeneratorBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.heat.set(read.f());
        me.instability.set(read.f());
        me.warmup.set(read.f());
    }
}

impl HeatConsumer for VariableReactorBuild {
    /// `sideHeat()`
    fn side_heat(&self) -> std::cell::RefMut<'_, Vec<f32>> {
        self.side_heat.borrow_mut()
    }

    /// `heatRequirement()`
    fn heat_requirement(&self) -> f32 {
        self.outer.max_heat.get()
    }
}

#[allow(unused_variables)]
impl VariableReactor {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<VariableReactor>().expect("ClassCastException: not a VariableReactor");
        (PowerGenerator::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::input(), a.max_heat.get(), StatUnit::heatUnits());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PowerGenerator::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<VariableReactor>().expect("ClassCastException: not a VariableReactor");
        let max_heat = a.max_heat.get();
        a.add_bar("instability", std::rc::Rc::new(move |entity| {
            let e = entity.clone();
            Some(crate::ui::bar::Bar::new("bar.instability", &crate::graphics::pal::Pal::sap, std::rc::Rc::new(move || VariableReactorBuild::of(&*e).instability.get())))
        }));
        a.add_bar("heat", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || { let h = VariableReactorBuild::of(&*e1).heat.get(); arc_core::core::Core::bundle().format("bar.heatpercent", &[arc_core::rt::message_format::FmtArg::Long(h as i32 as i64), arc_core::rt::message_format::FmtArg::Long((arc_core::math::mathf::Mathf::clamp01(h / max_heat) * 100.0) as i32 as i64)]) }),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::lightOrange),
                std::rc::Rc::new(move || VariableReactorBuild::of(&*e2).heat.get() / max_heat),
            ))
        }));
    }

}
