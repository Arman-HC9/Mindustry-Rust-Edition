// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/PowerTurret.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::logic::l_access::LAccess;
use crate::world::blocks::defense::turrets::turret::{TurretBuild, TurretBuildVt};
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::turret::Turret;

/// `PowerTurret`
pub struct PowerTurret {
    pub turret: Turret,
    pub shoot_type: Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
}

impl std::ops::Deref for PowerTurret {
    type Target = Turret;

    fn deref(&self) -> &Turret {
        &self.turret
    }
}

crate::impl_content!(PowerTurret, turret, PowerTurret::VT, unlockable);
crate::impl_block!(PowerTurret, PowerTurret::BVT);

impl PowerTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.PowerTurret", ..Turret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(PowerTurretBuild::create), ..Turret::BVT };

    /// The fields and the constructor body of `PowerTurret(String name)`.
    pub fn new_part(name: &str) -> PowerTurret {
        let this = PowerTurret {
            turret: Turret::new_part(name),
            shoot_type: Cell::new(None),
        };
        this.has_power.set(true);
        this
    }

    /// `PowerTurret(String name)`
    pub fn new(name: &str) -> &'static PowerTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `limitRange(float margin)`
    pub fn limit_range(&self, margin: f32) {
        if let Some(b) = self.shoot_type.get() {
            self.limit_range_bullet(b, margin);
        } else {
            panic!("NullPointerException: shootType");
        }
    }

}


/// `PowerTurret.PowerTurretBuild`
pub struct PowerTurretBuild {
    pub turret_build: TurretBuild,
    /// the outer block (`PowerTurret.this`)
    pub outer: &'static PowerTurret,
}

impl std::ops::Deref for PowerTurretBuild {
    type Target = TurretBuild;

    fn deref(&self) -> &TurretBuild {
        &self.turret_build
    }
}

crate::gen_::building::impl_building!(PowerTurretBuild, turret_build, PowerTurretBuild::VT);

impl PowerTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        sense: Self::sense,
        simple_class_name: |_| "PowerTurretBuild".to_string(),
        ..TurretBuild::VT
    };

    /// The fields of a new `PowerTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PowerTurretBuild {
        let c: &'static dyn ContentT = outer;
        PowerTurretBuild {
            turret_build: { let t = TurretBuild::new_part(outer); t.tvt.set(&PowerTurretBuild::TVT); t },
            outer: c.find_class::<PowerTurret>().expect("ClassCastException: not a PowerTurret"),
        }
    }

    /// `new PowerTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PowerTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PowerTurretBuild {
        this.find_class::<PowerTurretBuild>().expect("ClassCastException: not a PowerTurretBuild")
    }

    pub const TVT: TurretBuildVt = TurretBuildVt {
        get_ammo_fraction: |this| this.power().as_ref().map_or(0.0, |p| p.status.get()),
        use_ammo: |this| Self::of(this).outer.shoot_type.get(),
        has_ammo: |_| true,
        peek_ammo: |this| Self::of(this).outer.shoot_type.get(),
        ..TurretBuild::TVT
    };

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = TurretBuild::of(this);
        match sensor {
            LAccess::ammo => this.power().as_ref().map_or(0.0, |p| p.status.get()) as f64,
            LAccess::ammoCapacity => 1.0,
            LAccess::heat => if me.outer.heat_requirement.get() > 0.0 { me.heat_req.get() as f64 } else { f64::NAN },
            _ => (TurretBuild::VT.sense)(this, sensor),
        }
    }
}

#[allow(unused_variables)]
impl PowerTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<PowerTurret>().expect("ClassCastException: not a PowerTurret");
        (Turret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add(Stat::ammo(), StatValues::ammo(vec![(a.this() as &'static dyn crate::ctype::unlockable_content::UnlockableT, a.shoot_type.get().expect("shootType"))], false, false, None));
    }

}
