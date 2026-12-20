// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/Battery.java

// PORT-INCOMPLETE: drawer (DrawBlock: DrawMulti, DrawDefault, DrawPower, DrawRegion) and the methods using it (init's checkDrawDefault, load, icons, getRegionsToOutline, BatteryBuild.draw/drawLight).

use std::cell::Cell;
use std::rc::Rc;

use arc_core::math::mathf::Mathf;
use arc_core::struct_::seq::Seq;

use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::meta::block_status::BlockStatus;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_distributor::PowerDistributor;

/// `Battery`
pub struct Battery {
    pub power_distributor: PowerDistributor,
    pub empty_light_color: Cell<Color>,
    pub full_light_color: Cell<Color>,
    pub drawer: Cell<Option<&'static dyn crate::world::draw::draw_block::DrawBlockT>>,
}

impl std::ops::Deref for Battery {
    type Target = PowerDistributor;

    fn deref(&self) -> &PowerDistributor {
        &self.power_distributor
    }
}

crate::impl_content!(Battery, power_distributor, Battery::VT, unlockable);
crate::impl_block!(Battery, Battery::BVT);

impl Battery {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.power.Battery", ..PowerDistributor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
 build_type: Some(BatteryBuild::create), ..PowerDistributor::BVT };

    /// The fields and the constructor body of `Battery(String name)`.
    pub fn new_part(name: &str) -> Battery {
        let this = Battery {
            power_distributor: PowerDistributor::new_part(name),
            empty_light_color: Cell::new(Color::value_of("f8c266")),
            full_light_color: Cell::new(Color::value_of("fb9567")),
            drawer: Cell::new(None),
        };
        this.outputs_power.set(true);
        this.consumes_power.set(true);
        this.can_overdrive.set(false);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::battery]);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this.destructible.set(true);
        this.update.set(false);
        this
    }

    /// `Battery(String name)`
    pub fn new(name: &str) -> &'static Battery {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Battery.BatteryBuild`
pub struct BatteryBuild {
    pub building: Building,
    /// the outer block (`Battery.this`)
    pub outer: &'static Battery,
}

impl std::ops::Deref for BatteryBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(BatteryBuild, building, BatteryBuild::VT);

impl BatteryBuild {
    pub const VT: BuildingVt = BuildingVt {
        warmup: Self::warmup,
        overwrote: Self::overwrote,
        status: Self::status,
        simple_class_name: |_| "BatteryBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `BatteryBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> BatteryBuild {
        let c: &'static dyn crate::ctype::content::ContentT = outer;
        BatteryBuild { building: Building::new_part(), outer: c.find_class::<Battery>().expect("ClassCastException: not a Battery") }
    }

    /// `new BatteryBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    fn power_status(this: &dyn Buildingc) -> f32 {
        this.power().as_ref().expect("NullPointerException: power").status
    }

    /// `warmup()`
    pub fn warmup(this: &dyn Buildingc) -> f32 {
        Self::power_status(this)
    }

    /// `overwrote(Seq<Building> previous)`
    pub fn overwrote(this: &dyn Buildingc, previous: &Seq<Rc<dyn Buildingc>>) {
        for other in previous.iter() {
            let ocons = other.block().cons_power.get();
            if other.power().is_some() && ocons.is_some_and(|c| c.buffered.get()) {
                let amount = ocons.unwrap().capacity.get() * Self::power_status(&**other);
                // consPower: the outer block's power consumer
                let cap = this.block().cons_power.get().expect("NullPointerException: consPower").capacity.get();
                let s = Self::power_status(this);
                this.power().as_mut().unwrap().status = Mathf::clamp01(s + amount / cap);
            }
        }
    }

    /// `status()`
    pub fn status(this: &dyn Buildingc) -> BlockStatus {
        let s = Self::power_status(this);
        if Mathf::equal_tol(s, 0.0, 0.001) {
            return BlockStatus::noInput;
        }
        if Mathf::equal_tol(s, 1.0, 0.001) {
            return BlockStatus::active;
        }
        BlockStatus::noOutput
    }
}

#[allow(unused_variables)]
impl Battery {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Battery>().expect("ClassCastException: not a Battery");
        this_.drawer.get().expect("NullPointerException: drawer").draw_plan(this, plan, list);
    }

}
