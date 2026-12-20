// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/HeatCrafter.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::logic::l_access::LAccess;
use crate::world::blocks::production::generic_crafter::{GenericCrafterBuild, GenericCrafterBuildVt};
use std::cell::RefCell;
use arc_core::math::mathf::Mathf;
use crate::world::blocks::heat::heat_consumer::HeatConsumer;
use crate::world::meta::block_status::BlockStatus;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::production::generic_crafter::GenericCrafter;

/// `HeatCrafter`
pub struct HeatCrafter {
    pub generic_crafter: GenericCrafter,
    /// Base heat requirement for 100% efficiency.
    pub heat_requirement: Cell<f32>,
    /// After heat meets this requirement, excess heat will be scaled by this number.
    pub overheat_scale: Cell<f32>,
    /// Maximum possible efficiency after overheat.
    pub max_efficiency: Cell<f32>,
}

impl std::ops::Deref for HeatCrafter {
    type Target = GenericCrafter;

    fn deref(&self) -> &GenericCrafter {
        &self.generic_crafter
    }
}

crate::impl_content!(HeatCrafter, generic_crafter, HeatCrafter::VT, unlockable);
crate::impl_block!(HeatCrafter, HeatCrafter::BVT);

impl HeatCrafter {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.HeatCrafter", ..GenericCrafter::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(HeatCrafterBuild::create), ..GenericCrafter::BVT };

    /// The fields and the constructor body of `HeatCrafter(String name)`.
    pub fn new_part(name: &str) -> HeatCrafter {
        HeatCrafter {
            generic_crafter: GenericCrafter::new_part(name),
            heat_requirement: Cell::new(10.0),
            overheat_scale: Cell::new(1.0),
            max_efficiency: Cell::new(4.0),
        }
    }

    /// `HeatCrafter(String name)`
    pub fn new(name: &str) -> &'static HeatCrafter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `HeatCrafter.HeatCrafterBuild`
pub struct HeatCrafterBuild {
    pub generic_crafter_build: GenericCrafterBuild,
    /// the outer block (`HeatCrafter.this`)
    pub outer: &'static HeatCrafter,
    pub side_heat: RefCell<Vec<f32>>,
    pub heat: Cell<f32>,
}

impl std::ops::Deref for HeatCrafterBuild {
    type Target = GenericCrafterBuild;

    fn deref(&self) -> &GenericCrafterBuild {
        &self.generic_crafter_build
    }
}

crate::gen_::building::impl_building!(HeatCrafterBuild, generic_crafter_build, HeatCrafterBuild::VT);

impl HeatCrafterBuild {
    pub const VT: BuildingVt = BuildingVt {
        as_heat_consumer: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        status: Self::status,
        should_consume: Self::should_consume,
        sense: Self::sense,
        efficiency_scale: Self::efficiency_scale,
        simple_class_name: |_| "HeatCrafterBuild".to_string(),
        ..GenericCrafterBuild::VT
    };

    /// The fields of a new `HeatCrafterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> HeatCrafterBuild {
        let c: &'static dyn ContentT = outer;
        HeatCrafterBuild {
            generic_crafter_build: { let g = GenericCrafterBuild::new_part(outer); g.gcvt.set(&HeatCrafterBuild::GCVT); g },
            outer: c.find_class::<HeatCrafter>().expect("ClassCastException: not a HeatCrafter"),
            side_heat: RefCell::new(vec![0.0; 4]),
            heat: Cell::new(0.0),
        }
    }

    /// `new HeatCrafterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(HeatCrafterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &HeatCrafterBuild {
        this.find_class::<HeatCrafterBuild>().expect("ClassCastException: not a HeatCrafterBuild")
    }

    pub const GCVT: GenericCrafterBuildVt = GenericCrafterBuildVt { warmup_target: Self::warmup_target, ..GenericCrafterBuild::GCVT };

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let mut side = me.side_heat.borrow().clone();
        me.heat.set(this.calculate_heat(&mut side));
        *me.side_heat.borrow_mut() = side;
        (GenericCrafterBuild::VT.update_tile)(this);
    }

    /// `status()`
    pub fn status(this: &dyn Buildingc) -> BlockStatus {
        let me = Self::of(this);
        if me.outer.heat_requirement.get() > 0.0 && me.heat.get() <= 0.0 && this.enabled() {
            return BlockStatus::noInput;
        }
        (Building::VT.status)(this)
    }

    /// `shouldConsume()`
    pub fn should_consume(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        (me.outer.heat_requirement.get() <= 0.0 || me.heat.get() > 0.0) && (GenericCrafterBuild::VT.should_consume)(this)
    }

    /// `warmupTarget()`
    pub fn warmup_target(this: &dyn Buildingc) -> f32 {
        let me = Self::of(this);
        Mathf::clamp01(me.heat.get() / me.outer.heat_requirement.get())
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::heat {
            return Self::of(this).heat.get() as f64;
        }
        (GenericCrafterBuild::VT.sense)(this, sensor)
    }

    /// `efficiencyScale()`
    pub fn efficiency_scale(this: &dyn Buildingc) -> f32 {
        let me = Self::of(this);
        let o = me.outer;
        let over = (me.heat.get() - o.heat_requirement.get()).max(0.0);
        (Mathf::clamp01(me.heat.get() / o.heat_requirement.get()) + over / o.heat_requirement.get() * o.overheat_scale.get()).min(o.max_efficiency.get())
    }
}

impl HeatConsumer for HeatCrafterBuild {
    /// `sideHeat()`
    fn side_heat(&self) -> std::cell::RefMut<'_, Vec<f32>> {
        self.side_heat.borrow_mut()
    }

    /// `heatRequirement()`
    fn heat_requirement(&self) -> f32 {
        self.outer.heat_requirement.get()
    }
}

#[allow(unused_variables)]
impl HeatCrafter {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<HeatCrafter>().expect("ClassCastException: not a HeatCrafter");
        (GenericCrafter::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::input(), a.heat_requirement.get(), StatUnit::heatUnits());
        stats.add_num(Stat::maxEfficiency(), (a.max_efficiency.get() * 100.0) as i32, StatUnit::percent());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (GenericCrafter::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<HeatCrafter>().expect("ClassCastException: not a HeatCrafter");
        let hr = a.heat_requirement.get();
        a.add_bar("heat", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.heatpercent", &[arc_core::rt::message_format::FmtArg::Long((HeatCrafterBuild::of(&*e1).heat.get() + 0.01) as i32 as i64), arc_core::rt::message_format::FmtArg::Long((e1.efficiency_scale() * 100.0 + 0.01) as i32 as i64)])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::lightOrange),
                std::rc::Rc::new(move || HeatCrafterBuild::of(&*e2).heat.get() / hr),
            ))
        }));
    }

}
