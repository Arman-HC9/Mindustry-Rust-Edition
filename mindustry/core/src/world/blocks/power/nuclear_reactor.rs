// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/NuclearReactor.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::events::Events;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::content::fx::Fx;
use crate::game::event_type::Trigger;
use crate::logic::l_access::LAccess;
use crate::vars::Vars;
use crate::world::blocks::heat::heat_block::HeatBlock;
use crate::world::blocks::power::power_generator::{GeneratorBuild, GeneratorBuildVt};
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_generator::PowerGenerator;

/// `NuclearReactor`
#[mindustry_attrs::loads]
pub struct NuclearReactor {
    pub power_generator: PowerGenerator,
    pub timer_fuel: Cell<i32>,
    pub light_color: Cell<Color>,
    pub cool_color: Cell<Color>,
    pub hot_color: Cell<Color>,
    /// ticks to consume 1 fuel
    pub item_duration: Cell<f32>,
    /// heating per frame * fullness
    pub heating: Cell<f32>,
    /// max heat this block can output per side
    pub heat_output: Cell<f32>,
    /// rate at which heat progress increases
    pub heat_warmup_rate: Cell<f32>,
    /// rate at which fuel consumption scales with heat
    pub heat_consume_rate: Cell<f32>,
    /// time taken to cool down if no fuel is inputted even if coolant is not present
    pub ambient_cooldown_time: Cell<f32>,
    /// threshold at which block starts smoking
    pub smoke_threshold: Cell<f32>,
    /// heat threshold at which lights start flashing
    pub flash_threshold: Cell<f32>,
    /// heat removed per unit of coolant
    pub coolant_power: Cell<f32>,
    pub fuel_item: Cell<Option<&'static crate::type_::item::Item>>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    #[load("@-lights")]
    pub lights_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for NuclearReactor {
    type Target = PowerGenerator;

    fn deref(&self) -> &PowerGenerator {
        &self.power_generator
    }
}

crate::impl_content!(NuclearReactor, power_generator, NuclearReactor::VT, unlockable);
crate::impl_block!(NuclearReactor, NuclearReactor::BVT);

impl NuclearReactor {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.NuclearReactor", ..PowerGenerator::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(NuclearReactorBuild::create), ..PowerGenerator::BVT };

    /// The fields and the constructor body of `NuclearReactor(String name)`.
    pub fn new_part(name: &str) -> NuclearReactor {
        let this = NuclearReactor {
            power_generator: PowerGenerator::new_part(name),
            timer_fuel: Cell::new(0),
            light_color: Cell::new(Color::value_of("7f19ea")),
            cool_color: Cell::new(Color::rgbaf(1.0, 1.0, 1.0, 0.0)),
            hot_color: Cell::new(Color::value_of("ff9575a3")),
            item_duration: Cell::new(120.0),
            heating: Cell::new(0.01),
            heat_output: Cell::new(8.0),
            heat_warmup_rate: Cell::new(1.0),
            heat_consume_rate: Cell::new(10.0),
            ambient_cooldown_time: Cell::new(60.0 * 20.0),
            smoke_threshold: Cell::new(0.3),
            flash_threshold: Cell::new(0.46),
            coolant_power: Cell::new(0.5),
            fuel_item: Cell::new(crate::content::items::Items::thorium_opt()),
            top_region: RefCell::new(Default::default()),
            lights_region: RefCell::new(Default::default()),
        };
        this.timer_fuel.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.item_capacity.set(30);
        this.liquid_capacity.set(30.0);
        this.has_items.set(true);
        this.has_liquids.set(true);
        this.rebuildable.set(false);
        this.emit_light.set(true);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::reactor, crate::world::meta::block_flag::BlockFlag::generator]);
        this.schematic_priority.set(-5);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.explosion_shake.set(6.0);
        this.explosion_shake_duration.set(16.0);
        this.explosion_radius.set(19);
        this.explosion_damage.set(1250 * 4);
        this.explode_effect.set(crate::content::fx::Fx::reactor_explosion().this());
        *this.explode_sound.borrow_mut() = crate::gen_::Sounds::explosionReactor();
        this
    }

    /// `NuclearReactor(String name)`
    pub fn new(name: &str) -> &'static NuclearReactor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `NuclearReactor.NuclearReactorBuild`
pub struct NuclearReactorBuild {
    pub generator_build: GeneratorBuild,
    /// the outer block (`NuclearReactor.this`)
    pub outer: &'static NuclearReactor,
    pub heat: Cell<f32>,
    pub heat_last_frame: Cell<f32>,
    pub heat_progress: Cell<f32>,
    pub flash: Cell<f32>,
    pub smooth_light: Cell<f32>,
}

impl std::ops::Deref for NuclearReactorBuild {
    type Target = GeneratorBuild;

    fn deref(&self) -> &GeneratorBuild {
        &self.generator_build
    }
}

crate::gen_::building::impl_building!(NuclearReactorBuild, generator_build, NuclearReactorBuild::VT);

impl NuclearReactorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_light: Self::draw_light,
        as_heat_block: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        sense: Self::sense,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "NuclearReactorBuild".to_string(),
        ..GeneratorBuild::VT
    };

    /// `drawLight()`
    pub fn draw_light(this: &dyn Buildingc) {
        let me = Self::of(this);
        let fract = me.generator_build.production_efficiency.get();
        me.smooth_light.set(Mathf::lerp_delta(me.smooth_light.get(), fract, 0.08));
        let mut c = me.outer.light_color.get();
        c.lerp(&Color::scarlet, me.heat.get());
        Drawf::light(this.x(), this.y(), (90.0 + Mathf::absin_time(5.0, 5.0)) * me.smooth_light.get(), &c, 0.6 * me.smooth_light.get());
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (GeneratorBuild::VT.draw)(this);

        let me = Self::of(this);
        let o = me.outer;
        let size = this.block().size.get() as f32 * Vars::tilesize as f32;
        Draw::color_lerp(&o.cool_color.get(), &o.hot_color.get(), me.heat.get());
        Fill::rect(this.x(), this.y(), size, size);

        let liquids = this.liquids();
        let liquids = liquids.as_ref().expect("liquids");
        Draw::color_c(&liquids.current().color.get());
        Draw::alpha(liquids.current_amount() / this.block().liquid_capacity.get());
        Draw::rect_region(&o.top_region.borrow(), this.x(), this.y());

        if me.heat.get() > o.flash_threshold.get() {
            me.flash.set(me.flash.get() + (1.0 + ((me.heat.get() - o.flash_threshold.get()) / (1.0 - o.flash_threshold.get())) * 5.4) * Time::get().delta);
            Draw::color_lerp(&Color::red, &Color::yellow, Mathf::absin(me.flash.get(), 9.0, 1.0));
            Draw::alpha(0.3);
            Draw::rect_region(&o.lights_region.borrow(), this.x(), this.y());
        }

        Draw::reset();
    }

    /// The fields of a new `NuclearReactorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> NuclearReactorBuild {
        let c: &'static dyn ContentT = outer;
        NuclearReactorBuild {
            generator_build: { let g = GeneratorBuild::new_part(outer); g.gvt.set(&NuclearReactorBuild::GVT); g },
            outer: c.find_class::<NuclearReactor>().expect("ClassCastException: not a NuclearReactor"),
            heat: Cell::new(0.0),
            heat_last_frame: Cell::new(0.0),
            heat_progress: Cell::new(0.0),
            flash: Cell::new(0.0),
            smooth_light: Cell::new(0.0),
        }
    }

    /// `new NuclearReactorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(NuclearReactorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &NuclearReactorBuild {
        this.find_class::<NuclearReactorBuild>().expect("ClassCastException: not a NuclearReactorBuild")
    }

    pub const GVT: GeneratorBuildVt = GeneratorBuildVt { should_explode: Self::should_explode, ..GeneratorBuild::GVT };

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let g = GeneratorBuild::of(this);
        let fuel_item = o.fuel_item.get().expect("NullPointerException: fuelItem");
        let fuel = this.items().as_ref().unwrap().get(fuel_item);
        let item_capacity = this.block().item_capacity.get();
        let fullness = fuel as f32 / item_capacity as f32;
        g.production_efficiency.set(fullness);

        if fuel > 0 && this.enabled() {
            me.heat_last_frame.set(fullness * o.heating.get() * this.delta().min(4.0));
            me.heat.set(me.heat.get() + me.heat_last_frame.get());

            let extra = if me.heat.get() > me.heat_last_frame.get() { 1.0 * me.heat.get() * o.heat_consume_rate.get() } else { 0.0 };
            if this.timer_index(o.timer_fuel.get(), o.item_duration.get() / (this.time_scale() + extra)) {
                this.consume();
            }
        } else {
            g.production_efficiency.set(0.0);
            me.heat.set(0.0f32.max(me.heat.get() - Time::get().delta / o.ambient_cooldown_time.get()));
        }

        if me.heat.get() > 0.0 {
            let (current, amount) = {
                let l = this.liquids();
                let l = l.as_ref().unwrap();
                (l.current(), l.current_amount())
            };
            let max_used = amount.min(me.heat.get() / o.coolant_power.get());
            me.heat.set(me.heat.get() - max_used * o.coolant_power.get());
            this.liquids().as_mut().unwrap().remove(current, max_used);
        }

        if me.heat.get() > o.smoke_threshold.get() {
            // ranges from 1.0 to 2.0
            let smoke = 1.0 + (me.heat.get() - o.smoke_threshold.get()) / (1.0 - o.smoke_threshold.get());
            if Mathf::chance((smoke / 20.0) as f64 * this.delta() as f64) {
                let half = o.size.get() as f32 * Vars::tilesize as f32 / 2.0;
                Fx::reactorsmoke().at(this.x() + Mathf::range(half), this.y() + Mathf::range(half));
            }
        }

        me.heat.set(Mathf::clamp01(me.heat.get()));

        let target = if o.heat_output.get() > 0.0 {
            Mathf::approach_delta(me.heat_progress.get(), me.heat.get() * o.heat_output.get() * (if this.enabled() && g.production_efficiency.get() > 0.0 { 1.0 } else { 0.0 }), o.heat_warmup_rate.get() * this.delta())
        } else {
            0.0
        };
        me.heat_progress.set(target);

        if me.heat.get() >= 0.999 {
            Events::fire_enum(Trigger::thoriumReactorOverheat);
            this.kill();
        }
    }

    /// `shouldExplode()`
    pub fn should_explode(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        GeneratorBuild::should_explode_base(this) && (this.items().as_ref().unwrap().get(me.outer.fuel_item.get().unwrap()) >= 5 || me.heat.get() >= 0.5)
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
        write.f(Self::of(this).heat.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (GeneratorBuild::VT.read_revision)(this, read, revision);
        Self::of(this).heat.set(read.f());
    }
}

impl HeatBlock for NuclearReactorBuild {
    /// `heat()`
    fn heat(&self) -> f32 {
        self.heat_progress.get()
    }

    /// `heatFrac()`
    fn heat_frac(&self) -> f32 {
        self.heat_progress.get() / self.outer.heat_output.get()
    }
}

#[allow(unused_variables)]
impl NuclearReactor {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<NuclearReactor>().expect("ClassCastException: not a NuclearReactor");
        a.stats.borrow_mut().time_period = a.item_duration.get();
        (PowerGenerator::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let (item_duration, heat_consume_rate, heating, item_capacity) = (a.item_duration.get(), a.heat_consume_rate.get(), a.heating.get(), a.item_capacity.get() as f32);
        stats.add(Stat::meltdownTime(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            use arc_core::util::strings::Strings;
            let avg = (item_duration / 60.0) / (1.0 + heat_consume_rate / 2.0);
            let val = 30.0 * heating * item_capacity * avg;
            let time = item_capacity * avg * (1.0 - arc_core::math::mathf::Mathf::sqrt(1.0 - 1.0 / val));
            if val > 1.0 {
                table.add_str(&format!("{} {} {}", Strings::auto_fixed(time, 2), StatUnit::seconds().localized(), arc_core::core::Core::bundle().format("bar.whenfull", &[])));
            } else {
                table.add_str(&arc_core::core::Core::bundle().format("bar.nevermelts", &[]));
            }
        }));
        if a.has_items.get() {
            stats.add_num(Stat::productionTime(), a.item_duration.get() / 60.0, StatUnit::seconds());
        }
        let planet = crate::vars::Vars::ui_opt().and_then(|ui| {
            let dialog = ui.planet.borrow().clone();
            let state = crate::vars::Vars::state();
            match dialog {
                Some(d) if d.dialog.is_shown() => Some(d.state.borrow().planet),
                _ if state.is_game() => state.get_planet(),
                _ => None,
            }
        });
        if a.heat_output.get() > 0.0 && planet.is_some_and(|p| std::ptr::eq(p, crate::content::planets::Planets::erekir())) {
            // using StatUnit.localized() strips the icon
            let ho = a.heat_output.get();
            stats.add(Stat::output(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
                table.add_str(&arc_core::core::Core::bundle().format("bar.upto", &[arc_core::rt::message_format::FmtArg::Str(format!("[red]{} []{} {}", char::from_u32(crate::gen_::Iconc::waves as u32).unwrap_or(char::REPLACEMENT_CHARACTER), arc_core::util::strings::Strings::fixed(ho, 0), arc_core::core::Core::bundle().get("unit.heatunitsperside")))]));
            }));
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PowerGenerator::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<NuclearReactor>().expect("ClassCastException: not a NuclearReactor");
        a.add_bar("heat", std::rc::Rc::new(move |entity| {
            let e = entity.clone();
            Some(crate::ui::bar::Bar::new("bar.heat", &crate::graphics::pal::Pal::lightOrange, std::rc::Rc::new(move || NuclearReactorBuild::of(&*e).heat.get())))
        }));
    }

}
