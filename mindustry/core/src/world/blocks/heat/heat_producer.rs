// port of: Mindustry-160.8/core/src/mindustry/world/blocks/heat/HeatProducer.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use crate::world::blocks::production::generic_crafter::GenericCrafterBuild;
use arc_core::math::mathf::Mathf;
use crate::world::blocks::heat::heat_block::HeatBlock;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::production::generic_crafter::GenericCrafter;

/// `HeatProducer`
pub struct HeatProducer {
    pub generic_crafter: GenericCrafter,
    pub heat_output: Cell<f32>,
    pub warmup_rate: Cell<f32>,
}

impl std::ops::Deref for HeatProducer {
    type Target = GenericCrafter;

    fn deref(&self) -> &GenericCrafter {
        &self.generic_crafter
    }
}

crate::impl_content!(HeatProducer, generic_crafter, HeatProducer::VT, unlockable);
crate::impl_block!(HeatProducer, HeatProducer::BVT);

impl HeatProducer {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.heat.HeatProducer", ..GenericCrafter::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(HeatProducerBuild::create), ..GenericCrafter::BVT };

    /// The fields and the constructor body of `HeatProducer(String name)`.
    pub fn new_part(name: &str) -> HeatProducer {
        let this = HeatProducer {
            generic_crafter: GenericCrafter::new_part(name),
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
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[]);
        this
    }

    /// `HeatProducer(String name)`
    pub fn new(name: &str) -> &'static HeatProducer {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `HeatProducer.HeatProducerBuild`
pub struct HeatProducerBuild {
    pub generic_crafter_build: GenericCrafterBuild,
    /// the outer block (`HeatProducer.this`)
    pub outer: &'static HeatProducer,
    pub heat: Cell<f32>,
}

impl std::ops::Deref for HeatProducerBuild {
    type Target = GenericCrafterBuild;

    fn deref(&self) -> &GenericCrafterBuild {
        &self.generic_crafter_build
    }
}

crate::gen_::building::impl_building!(HeatProducerBuild, generic_crafter_build, HeatProducerBuild::VT);

impl HeatProducerBuild {
    pub const VT: BuildingVt = BuildingVt {
        as_heat_block: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        sense: Self::sense,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "HeatProducerBuild".to_string(),
        ..GenericCrafterBuild::VT
    };

    /// The fields of a new `HeatProducerBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> HeatProducerBuild {
        let c: &'static dyn ContentT = outer;
        HeatProducerBuild {
            generic_crafter_build: GenericCrafterBuild::new_part(outer),
            outer: c.find_class::<HeatProducer>().expect("ClassCastException: not a HeatProducer"),
            heat: Cell::new(0.0),
        }
    }

    /// `new HeatProducerBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(HeatProducerBuild)build`
    pub fn of(this: &dyn Buildingc) -> &HeatProducerBuild {
        this.find_class::<HeatProducerBuild>().expect("ClassCastException: not a HeatProducerBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (GenericCrafterBuild::VT.update_tile)(this);

        // heat approaches target at the same speed regardless of efficiency
        let me = Self::of(this);
        me.heat.set(Mathf::approach_delta(me.heat.get(), me.outer.heat_output.get() * this.efficiency(), me.outer.warmup_rate.get() * this.delta()));
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::heat {
            return Self::of(this).heat.get() as f64;
        }
        (GenericCrafterBuild::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (GenericCrafterBuild::VT.write)(this, write);
        write.f(Self::of(this).heat.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (GenericCrafterBuild::VT.read_revision)(this, read, revision);
        Self::of(this).heat.set(read.f());
    }
}

impl HeatBlock for HeatProducerBuild {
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
impl HeatProducer {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<HeatProducer>().expect("ClassCastException: not a HeatProducer");
        (GenericCrafter::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::output(), a.heat_output.get(), StatUnit::heatUnits());
    }

}

impl HeatProducer {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (GenericCrafter::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<HeatProducer>().expect("HeatProducer");
        let ho = a.heat_output.get();
        a.add_bar("heat", std::rc::Rc::new(move |entity| {
            let e = entity.clone();
            Some(crate::ui::bar::Bar::new("bar.heat", &crate::graphics::pal::Pal::lightOrange, std::rc::Rc::new(move || HeatProducerBuild::of(&*e).heat.get() / ho)))
        }));
    }
}
