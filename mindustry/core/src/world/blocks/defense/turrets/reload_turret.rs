// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/ReloadTurret.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::defense::turrets::base_turret::BaseTurretBuild;
use arc_core::math::mathf::Mathf;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::base_turret::BaseTurret;

/// `ReloadTurret`
pub struct ReloadTurret {
    pub base_turret: BaseTurret,
    pub reload: Cell<f32>,
}

impl std::ops::Deref for ReloadTurret {
    type Target = BaseTurret;

    fn deref(&self) -> &BaseTurret {
        &self.base_turret
    }
}

crate::impl_content!(ReloadTurret, base_turret, ReloadTurret::VT, unlockable);
crate::impl_block!(ReloadTurret, ReloadTurret::BVT);

impl ReloadTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.ReloadTurret", ..BaseTurret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ReloadTurretBuild::create), ..BaseTurret::BVT };

    /// The fields and the constructor body of `ReloadTurret(String name)`.
    pub fn new_part(name: &str) -> ReloadTurret {
        ReloadTurret {
            base_turret: BaseTurret::new_part(name),
            reload: Cell::new(10.0),
        }
    }

    /// `ReloadTurret(String name)`
    pub fn new(name: &str) -> &'static ReloadTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `ReloadTurret.ReloadTurretBuild`
/// The methods of `ReloadTurretBuild` that subclasses override.
pub struct ReloadTurretBuildVt {
    pub update_cooling: fn(&dyn Buildingc),
    pub ammo_reload_multiplier: fn(&dyn Buildingc) -> f32,
    pub base_reload_speed: fn(&dyn Buildingc) -> f32,
}

pub struct ReloadTurretBuild {
    pub base_turret_build: BaseTurretBuild,
    /// the outer block (`ReloadTurret.this`)
    pub outer: &'static ReloadTurret,
    pub reload_counter: Cell<f32>,
    pub rvt: Cell<&'static ReloadTurretBuildVt>,
}

impl std::ops::Deref for ReloadTurretBuild {
    type Target = BaseTurretBuild;

    fn deref(&self) -> &BaseTurretBuild {
        &self.base_turret_build
    }
}

crate::gen_::building::impl_building!(ReloadTurretBuild, base_turret_build, ReloadTurretBuild::VT);

impl ReloadTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        simple_class_name: |_| "ReloadTurretBuild".to_string(),
        ..BaseTurretBuild::VT
    };

    /// The fields of a new `ReloadTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ReloadTurretBuild {
        let c: &'static dyn ContentT = outer;
        ReloadTurretBuild {
            base_turret_build: BaseTurretBuild::new_part(outer),
            outer: c.find_class::<ReloadTurret>().expect("ClassCastException: not a ReloadTurret"),
            reload_counter: Cell::new(0.0),
            rvt: Cell::new(&Self::RVT),
        }
    }

    /// `new ReloadTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ReloadTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ReloadTurretBuild {
        this.find_class::<ReloadTurretBuild>().expect("ClassCastException: not a ReloadTurretBuild")
    }

    pub const RVT: ReloadTurretBuildVt = ReloadTurretBuildVt { update_cooling: Self::update_cooling_base, ammo_reload_multiplier: |_| 1.0, base_reload_speed: |this| this.efficiency() };

    /// `updateCooling()`
    pub fn update_cooling(this: &dyn Buildingc) {
        (Self::of(this).rvt.get().update_cooling)(this);
    }

    /// `updateCooling()` of `ReloadTurretBuild`
    pub fn update_cooling_base(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let Some(coolant) = o.coolant.get() else { return };
        if coolant.efficiency(this) > 0.0 && this.efficiency() > 0.0 {
            let base = coolant.as_liquid_base().expect("ConsumeLiquidBase");
            let capacity = match coolant.as_liquid_filter() {
                Some(filter) => filter.liquid_filter_part().get_consumed(this).expect("NullPointerException: consumed liquid").heat_capacity.get(),
                None => {
                    let current = this.liquids().as_ref().unwrap().current();
                    if base.consumes(current) { current.heat_capacity.get() } else { 0.4 }
                }
            };

            let amount = base.liquid_base().amount.get() * coolant.efficiency(this);
            coolant.update(this);
            me.reload_counter.set(me.reload_counter.get() + amount * this.edelta() * capacity * o.coolant_multiplier.get() * (me.rvt.get().ammo_reload_multiplier)(this));

            if Mathf::chance(0.06 * amount as f64) {
                let half = o.size.get() as f32 * crate::vars::Vars::tilesize as f32 / 2.0;
                o.cool_effect.get().at(this.x() + Mathf::range(half), this.y() + Mathf::range(half));
            }
        }
    }
}

#[allow(unused_variables)]
impl ReloadTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ReloadTurret>().expect("ClassCastException: not a ReloadTurret");
        (BaseTurret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        // `a.reload` is the ReloadTurret field; coolant/coolantMultiplier come from BaseTurret
        let base = this.find_class::<crate::world::blocks::defense::turrets::base_turret::BaseTurret>().expect("BaseTurret");
        if let Some(coolant) = base.coolant.get() {
            let cb = coolant.as_liquid_base().expect("ConsumeLiquidBase");
            stats.replace(Stat::booster(), StatValues::boosters(a.reload.get(), cb.liquid_base().amount.get(), base.coolant_multiplier.get(), true, std::rc::Rc::new(move |l| cb.consumes(l))));
        }
    }

}
