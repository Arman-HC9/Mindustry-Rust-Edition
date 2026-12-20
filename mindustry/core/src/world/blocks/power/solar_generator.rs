// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/SolarGenerator.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::meta::attribute::Attribute;
use crate::vars::Vars;
use crate::world::blocks::power::power_generator::GeneratorBuild;
use arc_core::math::mathf::Mathf;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_generator::PowerGenerator;

/// `SolarGenerator`
pub struct SolarGenerator {
    pub power_generator: PowerGenerator,

}

impl std::ops::Deref for SolarGenerator {
    type Target = PowerGenerator;

    fn deref(&self) -> &PowerGenerator {
        &self.power_generator
    }
}

crate::impl_content!(SolarGenerator, power_generator, SolarGenerator::VT, unlockable);
crate::impl_block!(SolarGenerator, SolarGenerator::BVT);

impl SolarGenerator {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.SolarGenerator", ..PowerGenerator::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(SolarGeneratorBuild::create), ..PowerGenerator::BVT };

    /// The fields and the constructor body of `SolarGenerator(String name)`.
    pub fn new_part(name: &str) -> SolarGenerator {
        let this = SolarGenerator {
            power_generator: PowerGenerator::new_part(name),
        };
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[]);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this
    }

    /// `SolarGenerator(String name)`
    pub fn new(name: &str) -> &'static SolarGenerator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `SolarGenerator.SolarGeneratorBuild`
pub struct SolarGeneratorBuild {
    pub generator_build: GeneratorBuild,
    /// the outer block (`SolarGenerator.this`)
    pub outer: &'static SolarGenerator,
}

impl std::ops::Deref for SolarGeneratorBuild {
    type Target = GeneratorBuild;

    fn deref(&self) -> &GeneratorBuild {
        &self.generator_build
    }
}

crate::gen_::building::impl_building!(SolarGeneratorBuild, generator_build, SolarGeneratorBuild::VT);

impl SolarGeneratorBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: Self::update_tile,
        simple_class_name: |_| "SolarGeneratorBuild".to_string(),
        ..GeneratorBuild::VT
    };

    /// The fields of a new `SolarGeneratorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> SolarGeneratorBuild {
        let c: &'static dyn ContentT = outer;
        SolarGeneratorBuild {
            generator_build: GeneratorBuild::new_part(outer),
            outer: c.find_class::<SolarGenerator>().expect("ClassCastException: not a SolarGenerator"),
        }
    }

    /// `new SolarGeneratorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(SolarGeneratorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &SolarGeneratorBuild {
        this.find_class::<SolarGeneratorBuild>().expect("ClassCastException: not a SolarGeneratorBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let g = GeneratorBuild::of(this);
        let rules = &Vars::state().rules;
        g.production_efficiency.set(if this.enabled() {
            rules.solar_multiplier
                * Mathf::max_zero(Attribute::light().env() + (if rules.lighting { 1.0 - rules.ambient_light.a } else { 1.0 }))
        } else {
            0.0
        });
    }
}

#[allow(unused_variables)]
impl SolarGenerator {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<SolarGenerator>().expect("ClassCastException: not a SolarGenerator");
        (PowerGenerator::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let pg = this.find_class::<crate::world::blocks::power::power_generator::PowerGenerator>().expect("PowerGenerator");
        stats.remove(pg.generation_type.get());
        stats.add_num(pg.generation_type.get(), pg.power_production.get() * 60.0, StatUnit::powerSecond());
    }

}
