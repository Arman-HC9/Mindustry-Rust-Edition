// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/ConsumeGenerator.java


#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::events::Events;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::game::event_type::GeneratorPressureExplodeEvent;
use crate::world::blocks::power::power_generator::GeneratorBuild;
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_generator::PowerGenerator;

/// `ConsumeGenerator`
pub struct ConsumeGenerator {
    pub power_generator: PowerGenerator,
    /// The time in number of ticks during which a single item will produce power.
    pub item_duration: Cell<f32>,
    pub warmup_speed: Cell<f32>,
    pub effect_chance: Cell<f32>,
    pub generate_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub consume_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub generate_effect_range: Cell<f32>,
    pub base_light_radius: Cell<f32>,
    /// If true, this block explodes when outputLiquid exceeds capacity.
    pub explode_on_full: Cell<bool>,
    pub item_duration_multipliers: RefCell<arc_core::struct_::object_float_map::ObjectFloatMap<&'static crate::type_::item::Item>>,
    pub output_liquid: RefCell<Option<crate::type_::liquid_stack::LiquidStack>>,
    pub filter_item: Cell<Option<&'static dyn crate::world::consumers::consume::ConsumeT>>,
    pub filter_liquid: Cell<Option<&'static dyn crate::world::consumers::consume::ConsumeT>>,
}

impl std::ops::Deref for ConsumeGenerator {
    type Target = PowerGenerator;

    fn deref(&self) -> &PowerGenerator {
        &self.power_generator
    }
}

crate::impl_content!(ConsumeGenerator, power_generator, ConsumeGenerator::VT, unlockable);
crate::impl_block!(ConsumeGenerator, ConsumeGenerator::BVT);

impl ConsumeGenerator {
    /// `afterPatch()`
    fn after_patch_generator(c: &dyn crate::ctype::content::ContentT) {
        (PowerGenerator::VT.after_patch)(c);
        let b = c.find_class::<ConsumeGenerator>().expect("ClassCastException: not a ConsumeGenerator");
        b.filter_item.set(b.find_consumer(|c| c.as_item_filter().is_some()));
        b.filter_liquid.set(b.find_consumer(|c| c.as_liquid_filter().is_some()));

        if let Some(eff) = b.filter_item.get().and_then(|f| f.as_item_filter()).and_then(|f| f.as_item_efficiency()) {
            *eff.item_duration_multipliers.borrow_mut() = Some(b.item_duration_multipliers.borrow().clone());
        }
    }

    pub const VT: ContentVt = ContentVt {
        after_patch: Self::after_patch_generator,
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.ConsumeGenerator", init: Self::init_content, ..PowerGenerator::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(ConsumeGeneratorBuild::create), ..PowerGenerator::BVT };

    /// The fields and the constructor body of `ConsumeGenerator(String name)`.
    pub fn new_part(name: &str) -> ConsumeGenerator {
        ConsumeGenerator {
            power_generator: PowerGenerator::new_part(name),
            item_duration: Cell::new(120.0),
            warmup_speed: Cell::new(0.05),
            effect_chance: Cell::new(0.01),
            generate_effect: Cell::new(crate::content::fx::Fx::none().this()),
            consume_effect: Cell::new(crate::content::fx::Fx::none().this()),
            generate_effect_range: Cell::new(3.0),
            base_light_radius: Cell::new(65.0),
            explode_on_full: Cell::new(false),
            item_duration_multipliers: RefCell::new(arc_core::struct_::object_float_map::ObjectFloatMap::new()),
            output_liquid: RefCell::new(None),
            filter_item: Cell::new(None),
            filter_liquid: Cell::new(None),
        }
    }

    /// `ConsumeGenerator(String name)`
    pub fn new(name: &str) -> &'static ConsumeGenerator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl ConsumeGenerator {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<ConsumeGenerator>().expect("ClassCastException: not a ConsumeGenerator");
        this.filter_item.set(this.find_consumer(|c| c.as_item_filter().is_some()));
        this.filter_liquid.set(this.find_consumer(|c| c.as_liquid_filter().is_some()));

        // pass along the duration multipliers to the consumer, so it can display them properly
        if let Some(eff) = this.filter_item.get().and_then(|f| f.as_item_filter()).and_then(|f| f.as_item_efficiency()) {
            *eff.item_duration_multipliers.borrow_mut() = Some(this.item_duration_multipliers.borrow().clone());
        }

        if this.output_liquid.borrow().is_some() {
            this.outputs_liquid.set(true);
            this.has_liquids.set(true);
        }

        if this.explode_on_full.get() && this.explosion_puddle_liquid.get().is_none() {
            if let Some(o) = this.output_liquid.borrow().as_ref() {
                this.explosion_puddle_liquid.set(Some(o.liquid));
            }
        }

        this.emit_light.set(true);
        this.light_radius.set(this.base_light_radius.get() * this.size.get() as f32);
        crate::world::block::Block::init_block(c);
    }
}

/// `ConsumeGenerator.ConsumeGeneratorBuild`
pub struct ConsumeGeneratorBuild {
    pub generator_build: GeneratorBuild,
    /// the outer block (`ConsumeGenerator.this`)
    pub outer: &'static ConsumeGenerator,
    pub warmup: Cell<f32>,
    pub total_time: Cell<f32>,
    pub efficiency_multiplier: Cell<f32>,
    pub item_duration_multiplier: Cell<f32>,
}

impl std::ops::Deref for ConsumeGeneratorBuild {
    type Target = GeneratorBuild;

    fn deref(&self) -> &GeneratorBuild {
        &self.generator_build
    }
}

crate::gen_::building::impl_building!(ConsumeGeneratorBuild, generator_build, ConsumeGeneratorBuild::VT);

impl ConsumeGeneratorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_light: Self::draw_light,
        update_efficiency_multiplier: Self::update_efficiency_multiplier,
        update_tile: Self::update_tile,
        consume_trigger_valid: Self::consume_trigger_valid,
        warmup: |this| Self::of(this).warmup.get(),
        total_progress: |this| Self::of(this).total_time.get(),
        simple_class_name: |_| "ConsumeGeneratorBuild".to_string(),
        ..GeneratorBuild::VT
    };

    /// `drawLight()`
    pub fn draw_light(this: &dyn Buildingc) {
        let me = Self::of(this);
        // ???
        let c: &'static dyn crate::ctype::content::ContentT = this.block().this();
        if let Some(g) = c.find_class::<crate::world::blocks::power::power_generator::PowerGenerator>() {
            g.drawer.get().draw_light(this);
        }
        // TODO hard coded
        Drawf::light(this.x(), this.y(), (60.0 + Mathf::absin_time(10.0, 5.0)) * this.block().size.get() as f32, &Color::orange, 0.5 * me.warmup.get());
    }

    /// The fields of a new `ConsumeGeneratorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ConsumeGeneratorBuild {
        let c: &'static dyn ContentT = outer;
        ConsumeGeneratorBuild {
            generator_build: GeneratorBuild::new_part(outer),
            outer: c.find_class::<ConsumeGenerator>().expect("ClassCastException: not a ConsumeGenerator"),
            warmup: Cell::new(0.0),
            total_time: Cell::new(0.0),
            efficiency_multiplier: Cell::new(1.0),
            item_duration_multiplier: Cell::new(1.0),
        }
    }

    /// `new ConsumeGeneratorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ConsumeGeneratorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ConsumeGeneratorBuild {
        this.find_class::<ConsumeGeneratorBuild>().expect("ClassCastException: not a ConsumeGeneratorBuild")
    }

    /// `updateEfficiencyMultiplier()`
    pub fn update_efficiency_multiplier(this: &dyn Buildingc) {
        let me = Self::of(this);
        if let Some(f) = me.outer.filter_item.get() {
            let m = f.efficiency_multiplier(this);
            if m > 0.0 {
                me.efficiency_multiplier.set(m);
            }
        } else if let Some(f) = me.outer.filter_liquid.get() {
            let m = f.efficiency_multiplier(this);
            if m > 0.0 {
                me.efficiency_multiplier.set(m);
            }
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let outer = me.outer;
        let g = GeneratorBuild::of(this);
        let valid = this.efficiency() > 0.0;

        me.warmup.set(Mathf::lerp_delta(me.warmup.get(), if valid { 1.0 } else { 0.0 }, outer.warmup_speed.get()));

        g.production_efficiency.set(this.efficiency() * me.efficiency_multiplier.get());
        me.total_time.set(me.total_time.get() + me.warmup.get() * Time::get().delta);

        // spawn effect
        if valid && Mathf::chance_delta(outer.effect_chance.get() as f64) {
            outer.generate_effect.get().at(this.x() + Mathf::range(outer.generate_effect_range.get()), this.y() + Mathf::range(outer.generate_effect_range.get()));
        }

        // take in items periodically
        if let Some(fi) = outer.filter_item.get() {
            let fi = fi.as_item_filter().unwrap();
            if valid && outer.item_duration_multipliers.borrow().size() > 0 {
                if let Some(consumed) = fi.filter_part().get_consumed(this) {
                    me.item_duration_multiplier.set(outer.item_duration_multipliers.borrow().get_or(&consumed, 1.0));
                }
            }
        }

        if this.block().has_items.get() && valid && g.generate_time.get() <= 0.0 {
            this.consume();
            outer.consume_effect.get().at(this.x() + Mathf::range(outer.generate_effect_range.get()), this.y() + Mathf::range(outer.generate_effect_range.get()));
            g.generate_time.set(1.0);
        }

        if let Some(out) = outer.output_liquid.borrow().as_ref() {
            let cap = this.block().liquid_capacity.get();
            let added = (g.production_efficiency.get() * this.delta() * out.amount).min(cap - this.liquids().as_ref().unwrap().get(out.liquid));
            this.liquids().as_mut().unwrap().add(out.liquid, added);
            this.dump_liquid(out.liquid);

            if outer.explode_on_full.get() && this.liquids().as_ref().unwrap().get(out.liquid) >= cap - 0.01 {
                this.kill();
                if let Some(rc) = this.rc_buildingc() {
                    Events::fire(&GeneratorPressureExplodeEvent { build: rc });
                }
            }
        }

        g.generate_time.set(g.generate_time.get() - this.delta() / (outer.item_duration.get() * me.item_duration_multiplier.get()));
    }

    /// `consumeTriggerValid()`
    pub fn consume_trigger_valid(this: &dyn Buildingc) -> bool {
        GeneratorBuild::of(this).generate_time.get() > 0.0
    }
}

#[allow(unused_variables)]
impl ConsumeGenerator {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ConsumeGenerator>().expect("ClassCastException: not a ConsumeGenerator");
        a.stats.borrow_mut().time_period = a.item_duration.get();
        (PowerGenerator::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        if a.has_items.get() {
            stats.add_num(Stat::productionTime(), a.item_duration.get() / 60.0, StatUnit::seconds());
        }
        if let Some(ol) = a.output_liquid.borrow().as_ref() {
            stats.add(Stat::output(), StatValues::liquid(ol.liquid, ol.amount * 60.0, true));
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PowerGenerator::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<ConsumeGenerator>().expect("ClassCastException: not a ConsumeGenerator");
        if let Some(ol) = a.output_liquid.borrow().as_ref() {
            a.add_liquid_bar(ol.liquid);
        }
    }

}
