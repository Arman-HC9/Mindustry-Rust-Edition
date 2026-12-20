// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/HeaterGenerator.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use arc_core::math::mathf::Mathf;
use crate::world::blocks::heat::heat_block::HeatBlock;
use crate::world::blocks::power::consume_generator::ConsumeGeneratorBuild;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::consume_generator::ConsumeGenerator;

/// `HeaterGenerator`
pub struct HeaterGenerator {
    pub consume_generator: ConsumeGenerator,
    pub heat_output: Cell<f32>,
    pub warmup_rate: Cell<f32>,
}

impl std::ops::Deref for HeaterGenerator {
    type Target = ConsumeGenerator;

    fn deref(&self) -> &ConsumeGenerator {
        &self.consume_generator
    }
}

crate::impl_content!(HeaterGenerator, consume_generator, HeaterGenerator::VT, unlockable);
crate::impl_block!(HeaterGenerator, HeaterGenerator::BVT);

impl HeaterGenerator {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.HeaterGenerator", ..ConsumeGenerator::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(HeaterGeneratorBuild::create), rotated_output: |_, _, _| false, ..ConsumeGenerator::BVT };

    /// The fields and the constructor body of `HeaterGenerator(String name)`.
    pub fn new_part(name: &str) -> HeaterGenerator {
        let this = HeaterGenerator {
            consume_generator: ConsumeGenerator::new_part(name),
            heat_output: Cell::new(10.0),
            warmup_rate: Cell::new(0.15),
        };
        this.drawer.set(crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![
            crate::world::draw::draw_default::DrawDefault::new() as &'static dyn crate::world::draw::draw_block::DrawBlockT,
            crate::world::draw::draw_heat_output::DrawHeatOutput::new(),
        ]));
        this.rotate_draw.set(false);
        this.rotate.set(true);
        this.can_overdrive.set(false);
        this.draw_arrow.set(true);
        this
    }

    /// `HeaterGenerator(String name)`
    pub fn new(name: &str) -> &'static HeaterGenerator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `HeaterGenerator.HeaterGeneratorBuild`
pub struct HeaterGeneratorBuild {
    pub consume_generator_build: ConsumeGeneratorBuild,
    /// the outer block (`HeaterGenerator.this`)
    pub outer: &'static HeaterGenerator,
    pub heat: Cell<f32>,
}

impl std::ops::Deref for HeaterGeneratorBuild {
    type Target = ConsumeGeneratorBuild;

    fn deref(&self) -> &ConsumeGeneratorBuild {
        &self.consume_generator_build
    }
}

crate::gen_::building::impl_building!(HeaterGeneratorBuild, consume_generator_build, HeaterGeneratorBuild::VT);

impl HeaterGeneratorBuild {
    pub const VT: BuildingVt = BuildingVt {
        as_heat_block: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        sense: Self::sense,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "HeaterGeneratorBuild".to_string(),
        ..ConsumeGeneratorBuild::VT
    };

    /// The fields of a new `HeaterGeneratorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> HeaterGeneratorBuild {
        let c: &'static dyn ContentT = outer;
        HeaterGeneratorBuild {
            consume_generator_build: ConsumeGeneratorBuild::new_part(outer),
            outer: c.find_class::<HeaterGenerator>().expect("ClassCastException: not a HeaterGenerator"),
            heat: Cell::new(0.0),
        }
    }

    /// `new HeaterGeneratorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(HeaterGeneratorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &HeaterGeneratorBuild {
        this.find_class::<HeaterGeneratorBuild>().expect("ClassCastException: not a HeaterGeneratorBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (ConsumeGeneratorBuild::VT.update_tile)(this);
        let me = Self::of(this);
        me.heat.set(Mathf::approach_delta(me.heat.get(), me.outer.heat_output.get() * this.efficiency(), me.outer.warmup_rate.get() * this.delta()));
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::heat {
            return Self::of(this).heat.get() as f64;
        }
        (ConsumeGeneratorBuild::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (ConsumeGeneratorBuild::VT.write)(this, write);
        write.f(Self::of(this).heat.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (ConsumeGeneratorBuild::VT.read_revision)(this, read, revision);
        Self::of(this).heat.set(read.f());
    }
}

impl HeatBlock for HeaterGeneratorBuild {
    /// `heat()`
    fn heat(&self) -> f32 {
        self.heat.get()
    }

    /// `heatFrac()`
    fn heat_frac(&self) -> f32 {
        self.heat.get() / self.outer.heat_output.get()
    }
}

#[allow(unused_variables)]
impl HeaterGenerator {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<HeaterGenerator>().expect("ClassCastException: not a HeaterGenerator");
        (ConsumeGenerator::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::output(), a.heat_output.get(), StatUnit::heatUnits());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (ConsumeGenerator::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<HeaterGenerator>().expect("ClassCastException: not a HeaterGenerator");
        let ho = a.heat_output.get();
        a.add_bar("heat", std::rc::Rc::new(move |entity| {
            let e = entity.clone();
            Some(crate::ui::bar::Bar::new("bar.heat", &crate::graphics::pal::Pal::lightOrange, std::rc::Rc::new(move || HeaterGeneratorBuild::of(&*e).heat.get() / ho)))
        }));
    }

}
