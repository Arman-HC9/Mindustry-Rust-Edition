// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/Fracker.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::Mathf;
use crate::world::blocks::production::solid_pump::SolidPumpBuild;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::production::solid_pump::SolidPump;

/// `Fracker`
pub struct Fracker {
    pub solid_pump: SolidPump,
    pub item_use_time: Cell<f32>,
}

impl std::ops::Deref for Fracker {
    type Target = SolidPump;

    fn deref(&self) -> &SolidPump {
        &self.solid_pump
    }
}

crate::impl_content!(Fracker, solid_pump, Fracker::VT, unlockable);
crate::impl_block!(Fracker, Fracker::BVT);

impl Fracker {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.Fracker", ..SolidPump::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(FrackerBuild::create), ..SolidPump::BVT };

    /// The fields and the constructor body of `Fracker(String name)`.
    pub fn new_part(name: &str) -> Fracker {
        let this = Fracker {
            solid_pump: SolidPump::new_part(name),
            item_use_time: Cell::new(100.0),
        };
        this.has_items.set(true);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopDrill();
        this.ambient_sound_volume.set(0.03);
        this.env_required.set(this.env_required.get() | crate::world::meta::env::Env::groundOil);
        this
    }

    /// `Fracker(String name)`
    pub fn new(name: &str) -> &'static Fracker {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Fracker.FrackerBuild`
pub struct FrackerBuild {
    pub solid_pump_build: SolidPumpBuild,
    /// the outer block (`Fracker.this`)
    pub outer: &'static Fracker,
    pub accumulator: Cell<f32>,
}

impl std::ops::Deref for FrackerBuild {
    type Target = SolidPumpBuild;

    fn deref(&self) -> &SolidPumpBuild {
        &self.solid_pump_build
    }
}

crate::gen_::building::impl_building!(FrackerBuild, solid_pump_build, FrackerBuild::VT);

impl FrackerBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: Self::update_tile,
        simple_class_name: |_| "FrackerBuild".to_string(),
        ..SolidPumpBuild::VT
    };

    /// The fields of a new `FrackerBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> FrackerBuild {
        let c: &'static dyn ContentT = outer;
        FrackerBuild {
            solid_pump_build: SolidPumpBuild::new_part(outer),
            outer: c.find_class::<Fracker>().expect("ClassCastException: not a Fracker"),
            accumulator: Cell::new(0.0),
        }
    }

    /// `new FrackerBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(FrackerBuild)build`
    pub fn of(this: &dyn Buildingc) -> &FrackerBuild {
        this.find_class::<FrackerBuild>().expect("ClassCastException: not a FrackerBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let sp = SolidPumpBuild::of(this);
        if this.efficiency() > 0.0 {
            if me.accumulator.get() >= o.item_use_time.get() {
                this.consume();
                me.accumulator.set(me.accumulator.get() - o.item_use_time.get());
            }

            (SolidPumpBuild::VT.update_tile)(this);
            me.accumulator.set(me.accumulator.get() + this.delta() * this.efficiency());
        } else {
            sp.warmup.set(Mathf::lerp_delta(sp.warmup.get(), 0.0, 0.02));
            sp.last_pump.set(0.0);
            this.dump_liquid(o.result.get().expect("NullPointerException: result"));
        }
    }
}

#[allow(unused_variables)]
impl Fracker {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Fracker>().expect("ClassCastException: not a Fracker");
        a.stats.borrow_mut().time_period = a.item_use_time.get();
        (SolidPump::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::productionTime(), a.item_use_time.get() / 60.0, StatUnit::seconds());
    }

}
