// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/ImpactReactor.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use arc_core::events::Events;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::game::event_type::Trigger;
use crate::world::blocks::power::power_generator::GeneratorBuild;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_generator::PowerGenerator;

/// `ImpactReactor`
pub struct ImpactReactor {
    pub power_generator: PowerGenerator,
    pub timer_use: Cell<i32>,
    pub warmup_speed: Cell<f32>,
    pub item_duration: Cell<f32>,
}

impl std::ops::Deref for ImpactReactor {
    type Target = PowerGenerator;

    fn deref(&self) -> &PowerGenerator {
        &self.power_generator
    }
}

crate::impl_content!(ImpactReactor, power_generator, ImpactReactor::VT, unlockable);
crate::impl_block!(ImpactReactor, ImpactReactor::BVT);

impl ImpactReactor {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.ImpactReactor", ..PowerGenerator::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(ImpactReactorBuild::create), ..PowerGenerator::BVT };

    /// The fields and the constructor body of `ImpactReactor(String name)`.
    pub fn new_part(name: &str) -> ImpactReactor {
        let this = ImpactReactor {
            power_generator: PowerGenerator::new_part(name),
            timer_use: Cell::new(0),
            warmup_speed: Cell::new(0.001),
            item_duration: Cell::new(60.0),
        };
        this.timer_use.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.has_power.set(true);
        this.has_liquids.set(true);
        this.liquid_capacity.set(30.0);
        this.has_items.set(true);
        this.outputs_power.set(true);
        this.consumes_power.set(true);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::reactor, crate::world::meta::block_flag::BlockFlag::generator]);
        this.light_radius.set(115.0);
        this.emit_light.set(true);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.drawer.set(crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![
            crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom") as &'static dyn crate::world::draw::draw_block::DrawBlockT,
            crate::world::draw::draw_plasma::DrawPlasma::new(),
            crate::world::draw::draw_default::DrawDefault::new(),
        ]));
        this.explosion_shake.set(6.0);
        this.explosion_shake_duration.set(16.0);
        this.explosion_damage.set(1900 * 4);
        this.explosion_min_warmup.set(0.3);
        this.explode_effect.set(crate::content::fx::Fx::impact_reactor_explosion().this());
        *this.explode_sound.borrow_mut() = crate::gen_::Sounds::explosionReactor2();
        this
    }

    /// `ImpactReactor(String name)`
    pub fn new(name: &str) -> &'static ImpactReactor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl ImpactReactor {
    /// `statWarmup(float progress)`
    pub fn stat_warmup(&self, progress: f32) -> f32 {
        -(arc_core::rt::fdlibm::log(progress as f64) as f32) / self.warmup_speed.get() / 60.0
    }
}

/// `ImpactReactor.ImpactReactorBuild`
pub struct ImpactReactorBuild {
    pub generator_build: GeneratorBuild,
    /// the outer block (`ImpactReactor.this`)
    pub outer: &'static ImpactReactor,
    pub warmup: Cell<f32>,
    pub total_progress: Cell<f32>,
}

impl std::ops::Deref for ImpactReactorBuild {
    type Target = GeneratorBuild;

    fn deref(&self) -> &GeneratorBuild {
        &self.generator_build
    }
}

crate::gen_::building::impl_building!(ImpactReactorBuild, generator_build, ImpactReactorBuild::VT);

impl ImpactReactorBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: Self::update_tile,
        warmup: |this| Self::of(this).warmup.get(),
        total_progress: |this| Self::of(this).total_progress.get(),
        ambient_volume: |this| Self::of(this).warmup.get(),
        sense: Self::sense,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ImpactReactorBuild".to_string(),
        ..GeneratorBuild::VT
    };

    /// The fields of a new `ImpactReactorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ImpactReactorBuild {
        let c: &'static dyn ContentT = outer;
        ImpactReactorBuild {
            generator_build: GeneratorBuild::new_part(outer),
            outer: c.find_class::<ImpactReactor>().expect("ClassCastException: not a ImpactReactor"),
            warmup: Cell::new(0.0),
            total_progress: Cell::new(0.0),
        }
    }

    /// `new ImpactReactorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ImpactReactorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ImpactReactorBuild {
        this.find_class::<ImpactReactorBuild>().expect("ClassCastException: not a ImpactReactorBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let g = GeneratorBuild::of(this);
        let status = this.power().as_ref().unwrap().status.get();
        if this.efficiency() >= 0.9999 && status >= 0.99 {
            let cons = this.block().cons_power.get();
            let prev_out = cons.is_some_and(|c| this.get_power_production() <= c.requested_power(this));
            me.warmup.set(Mathf::lerp_delta(me.warmup.get(), 1.0, o.warmup_speed.get() * this.time_scale()));
            if Mathf::equal_tol(me.warmup.get(), 1.0, 0.001) {
                me.warmup.set(1.0);
            }

            if !prev_out && cons.is_some_and(|c| this.get_power_production() > c.requested_power(this)) {
                Events::fire_enum(Trigger::impactPower);
            }

            if this.timer_index(o.timer_use.get(), o.item_duration.get() / this.time_scale()) {
                this.consume();
            }
        } else {
            me.warmup.set(Mathf::lerp_delta(me.warmup.get(), 0.0, 0.01));
        }

        me.total_progress.set(me.total_progress.get() + me.warmup.get() * Time::get().delta);

        // Power amount is delta'd by building class already.
        g.production_efficiency.set(Mathf::pow(me.warmup.get(), 5.0));
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::heat {
            return Self::of(this).warmup.get() as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (GeneratorBuild::VT.write)(this, write);
        write.f(Self::of(this).warmup.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (GeneratorBuild::VT.read_revision)(this, read, revision);
        Self::of(this).warmup.set(read.f());
    }
}

#[allow(unused_variables)]
impl ImpactReactor {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ImpactReactor>().expect("ClassCastException: not a ImpactReactor");
        a.stats.borrow_mut().time_period = a.item_duration.get();
        (PowerGenerator::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        if a.has_items.get() {
            stats.add_num(Stat::productionTime(), a.item_duration.get() / 60.0, StatUnit::seconds());
        }
        if let Some(cp) = a.cons_power.get() {
            let pg = this.find_class::<crate::world::blocks::power::power_generator::PowerGenerator>().expect("PowerGenerator");
            // exponential decay formula
            let max = a.stat_warmup(0.001);
            let (t90, t99) = (a.stat_warmup(0.1), a.stat_warmup(0.01));
            let equal = a.stat_warmup(1.0 - arc_core::math::mathf::Mathf::pow(cp.power_part().usage.get() / pg.power_production.get(), 1.0 / 5.0));
            stats.add(Stat::warmupTime(), std::rc::Rc::new(move |t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
                use arc_core::util::strings::Strings;
                t.add_str(&format!("{} {} ~ {} {} {}", Strings::auto_fixed(max, 2), StatUnit::seconds().localized(), Strings::auto_fixed(equal, 2), StatUnit::seconds().localized(), StatUnit::powerEquilibrium().localized()))
                    .tooltip(&arc_core::core::Core::bundle().format("bar.lerpwarmuptime", &[arc_core::rt::message_format::FmtArg::Str(Strings::auto_fixed(t90, 2)), arc_core::rt::message_format::FmtArg::Str(Strings::auto_fixed(t99, 2))]));
            }));
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PowerGenerator::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<ImpactReactor>().expect("ClassCastException: not a ImpactReactor");
        a.stats.borrow_mut().time_period = a.item_duration.get();
        let me: &'static ImpactReactor = crate::world::consumers::consume::static_ref(a);
        a.add_bar("power", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || {
                    let usage = me.cons_power.get().map_or(0.0, |c| c.power_part().usage.get());
                    arc_core::core::Core::bundle().format("bar.poweroutput", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::fixed((GeneratorBuild::get_power_production(&*e1) - usage).max(0.0) * 60.0 * e1.time_scale(), 1))])
                }),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::powerBar),
                std::rc::Rc::new(move || GeneratorBuild::of(&*e2).production_efficiency.get()),
            ))
        }));
    }

}
