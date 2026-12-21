// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/ThermalGenerator.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::{java_fmin, Mathf};
use crate::game::team::Team;
use crate::world::blocks::power::power_generator::GeneratorBuild;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_generator::PowerGenerator;

/// `ThermalGenerator`
pub struct ThermalGenerator {
    pub power_generator: PowerGenerator,
    pub generate_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub effect_chance: Cell<f32>,
    pub min_efficiency: Cell<f32>,
    pub display_efficiency_scale: Cell<f32>,
    pub display_efficiency: Cell<bool>,
    pub output_liquid: RefCell<Option<crate::type_::liquid_stack::LiquidStack>>,
    pub attribute: Cell<&'static crate::world::meta::attribute::Attribute>,
}

impl std::ops::Deref for ThermalGenerator {
    type Target = PowerGenerator;

    fn deref(&self) -> &PowerGenerator {
        &self.power_generator
    }
}

crate::impl_content!(ThermalGenerator, power_generator, ThermalGenerator::VT, unlockable);
crate::impl_block!(ThermalGenerator, ThermalGenerator::BVT);

impl ThermalGenerator {
    /// `afterPatch()`
    fn after_patch_thermal(c: &dyn crate::ctype::content::ContentT) {
        (PowerGenerator::VT.after_patch)(c);
        let b = c.find_class::<ThermalGenerator>().expect("ClassCastException: not a ThermalGenerator");
        if b.output_liquid.borrow().is_some() {
            b.outputs_liquid.set(true);
            b.has_liquids.set(true);
        }
    }

    pub const VT: ContentVt = ContentVt {
        after_patch: Self::after_patch_thermal,
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.ThermalGenerator", init: Self::init_content, ..PowerGenerator::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
 build_type: Some(ThermalGeneratorBuild::create), can_place_on: Self::can_place_on_vt, ..PowerGenerator::BVT };

    /// The fields and the constructor body of `ThermalGenerator(String name)`.
    pub fn new_part(name: &str) -> ThermalGenerator {
        let this = ThermalGenerator {
            power_generator: PowerGenerator::new_part(name),
            generate_effect: Cell::new(crate::content::fx::Fx::none().this()),
            effect_chance: Cell::new(0.05),
            min_efficiency: Cell::new(0.0),
            display_efficiency_scale: Cell::new(1.0),
            display_efficiency: Cell::new(true),
            output_liquid: RefCell::new(None),
            attribute: Cell::new(crate::world::meta::attribute::Attribute::heat()),
        };
        this.no_update_disabled.set(true);
        this
    }

    /// `ThermalGenerator(String name)`
    pub fn new(name: &str) -> &'static ThermalGenerator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl ThermalGenerator {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<ThermalGenerator>().expect("ClassCastException: not a ThermalGenerator");
        if this.output_liquid.borrow().is_some() {
            this.outputs_liquid.set(true);
            this.has_liquids.set(true);
        }
        this.emit_light.set(true);
        crate::world::block::Block::init_block(c);
        this.light_clip_size.set(arc_core::math::mathf::java_fmax(this.light_clip_size.get(), 45.0 * this.size.get() as f32 * 2.0 * 2.0));
    }

    /// `getDisplayedPowerProduction()`
    pub fn get_displayed_power_production(&self) -> f32 {
        self.power_production.get() / self.display_efficiency_scale.get()
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_vt(this: &dyn BlockT, tile: &Rc<Tile>, _team: &'static Team, _rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<ThermalGenerator>().expect("ThermalGenerator");
        let mut temp = arc_core::struct_::seq::Seq::new();
        let mut sum = 0.0;
        let attr = me.attribute.get();
        tile.get_linked_tiles_as_seq(this, &mut temp).each(|other| sum += other.floor().attributes.borrow_mut().get(attr));
        sum > me.min_efficiency.get()
    }
}

/// `ThermalGenerator.ThermalGeneratorBuild`
pub struct ThermalGeneratorBuild {
    pub generator_build: GeneratorBuild,
    /// the outer block (`ThermalGenerator.this`)
    pub outer: &'static ThermalGenerator,
    pub sum: Cell<f32>,
}

impl std::ops::Deref for ThermalGeneratorBuild {
    type Target = GeneratorBuild;

    fn deref(&self) -> &GeneratorBuild {
        &self.generator_build
    }
}

crate::gen_::building::impl_building!(ThermalGeneratorBuild, generator_build, ThermalGeneratorBuild::VT);

impl ThermalGeneratorBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: Self::update_tile,
        after_picked_up: Self::after_picked_up,
        total_progress: Self::total_progress,
        draw_light: |this| crate::graphics::drawf::Drawf::light(
            this.x(),
            this.y(),
            (40.0 + Mathf::absin_time(10.0, 5.0)) * java_fmin(GeneratorBuild::of(this).production_efficiency.get(), 2.0) * this.block().size.get() as f32,
            &arc_core::graphics::color::Color::scarlet,
            0.4,
        ),
        on_proximity_added: Self::on_proximity_added,
        simple_class_name: |_| "ThermalGeneratorBuild".to_string(),
        ..GeneratorBuild::VT
    };

    /// The fields of a new `ThermalGeneratorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ThermalGeneratorBuild {
        let c: &'static dyn ContentT = outer;
        ThermalGeneratorBuild {
            generator_build: GeneratorBuild::new_part(outer),
            outer: c.find_class::<ThermalGenerator>().expect("ClassCastException: not a ThermalGenerator"),
            sum: Cell::new(0.0),
        }
    }

    /// `new ThermalGeneratorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ThermalGeneratorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ThermalGeneratorBuild {
        this.find_class::<ThermalGeneratorBuild>().expect("ClassCastException: not a ThermalGeneratorBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let outer = me.outer;
        let g = GeneratorBuild::of(this);
        g.production_efficiency.set(me.sum.get() + outer.attribute.get().env());

        if g.production_efficiency.get() > 0.1 && Mathf::chance_delta(outer.effect_chance.get() as f64) {
            outer.generate_effect.get().at(this.x() + Mathf::range(3.0), this.y() + Mathf::range(3.0));
        }

        if let Some(out) = outer.output_liquid.borrow().as_ref() {
            if this.block().has_liquids.get() {
                let cap = this.block().liquid_capacity.get();
                let added = (g.production_efficiency.get() * this.delta() * out.amount).min(cap - this.liquids().as_ref().unwrap().get(out.liquid));
                this.liquids().as_mut().unwrap().add(out.liquid, added);
                this.dump_liquid(out.liquid);
            }
        }
    }

    /// `afterPickedUp()`
    pub fn after_picked_up(this: &dyn Buildingc) {
        (Building::VT.after_picked_up)(this);
        Self::of(this).sum.set(0.0);
    }

    /// `totalProgress()`
    pub fn total_progress(this: &dyn Buildingc) -> f32 {
        if this.enabled() && Self::of(this).sum.get() > 0.0 {
            (Building::VT.total_progress)(this)
        } else {
            0.0
        }
    }

    /// `onProximityAdded()`
    pub fn on_proximity_added(this: &dyn Buildingc) {
        (Building::VT.on_proximity_added)(this);
        let me = Self::of(this);
        let t = this.tile();
        me.sum.set(me.outer.sum_attribute(Some(me.outer.attribute.get()), t.x.get() as i32, t.y.get() as i32));
    }
}

#[allow(unused_variables)]
impl ThermalGenerator {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (PowerGenerator::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<ThermalGenerator>().expect("ClassCastException: not a ThermalGenerator");
        if this_.display_efficiency.get() {
            let text = arc_core::core::Core::bundle().format_float("bar.efficiency", this_.sum_attribute(Some(this_.attribute.get()), x, y) * 100.0 * this_.display_efficiency_scale.get(), 1);
            this_.draw_place_text(&text, x, y, valid);
        }
    }

}

#[allow(unused_variables)]
impl ThermalGenerator {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ThermalGenerator>().expect("ClassCastException: not a ThermalGenerator");
        (PowerGenerator::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let pg = this.find_class::<crate::world::blocks::power::power_generator::PowerGenerator>().expect("PowerGenerator");
        let sz = a.size.get() as f32;
        stats.add(Stat::tiles(), StatValues::blocks_attr(a.attribute.get(), a.floating.get(), sz * sz * a.display_efficiency_scale.get(), !a.display_efficiency.get()));
        stats.remove(pg.generation_type.get());
        stats.add_num(pg.generation_type.get(), pg.power_production.get() * 60.0 / a.display_efficiency_scale.get(), StatUnit::powerSecond());
        if let Some(ol) = a.output_liquid.borrow().as_ref() {
            stats.add(Stat::output(), StatValues::liquid(ol.liquid, ol.amount * sz * sz * 60.0, true));
        }
    }

}
