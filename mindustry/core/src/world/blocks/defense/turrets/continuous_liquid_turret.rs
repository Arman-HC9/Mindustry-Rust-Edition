// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/ContinuousLiquidTurret.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::logic::l_access::LAccess;
use crate::world::blocks::defense::turrets::turret::{TurretBuild, TurretBuildVt};
use crate::world::blocks::defense::turrets::continuous_turret::ContinuousTurretBuild;
use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::type_::liquid::LiquidT;
use crate::logic::l_var::LObj;
use crate::logic::senseable::Sensed;
use crate::world::consumers::consume::{leak as leak_consume, ConsumeT};
use crate::world::consumers::consume_liquid_filter::{ConsumeLiquidFilter, ConsumeLiquidFilterT};
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::continuous_turret::ContinuousTurret;

/// `ContinuousLiquidTurret`
pub struct ContinuousLiquidTurret {
    pub continuous_turret: ContinuousTurret,
    /// `ammoTypes` (insertion order)
    pub ammo_types: std::cell::RefCell<Vec<(&'static dyn crate::type_::liquid::LiquidT, &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)>>,
    pub liquid_consumed: Cell<f32>,
}

impl std::ops::Deref for ContinuousLiquidTurret {
    type Target = ContinuousTurret;

    fn deref(&self) -> &ContinuousTurret {
        &self.continuous_turret
    }
}

crate::impl_content!(ContinuousLiquidTurret, continuous_turret, ContinuousLiquidTurret::VT, unlockable);
crate::impl_block!(ContinuousLiquidTurret, ContinuousLiquidTurret::BVT);

impl ContinuousLiquidTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.ContinuousLiquidTurret", init: Self::init_content, ..ContinuousTurret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ContinuousLiquidTurretBuild::create), ..ContinuousTurret::BVT };

    /// The fields and the constructor body of `ContinuousLiquidTurret(String name)`.
    pub fn new_part(name: &str) -> ContinuousLiquidTurret {
        let this = ContinuousLiquidTurret {
            continuous_turret: ContinuousTurret::new_part(name),
            ammo_types: std::cell::RefCell::new(Vec::new()),
            liquid_consumed: Cell::new(1.0 / 60.0),
        };
        this.has_liquids.set(true);
        *this.loop_sound.borrow_mut() = crate::gen_::Sounds::loopMineBeam();
        *this.shoot_sound.borrow_mut() = crate::gen_::Sounds::none();
        this.smoke_effect.set(Some(crate::content::fx::Fx::none().this()));
        this.shoot_effect.set(Some(crate::content::fx::Fx::none().this()));
        this
    }

    /// `ContinuousLiquidTurret(String name)`
    pub fn new(name: &str) -> &'static ContinuousLiquidTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// Initializes accepted ammo map. Format: [liquid1, bullet1, liquid2, bullet2...]
    /// `ammo(Object... objects)`
    pub fn ammo(&self, objects: Vec<(&'static dyn crate::type_::liquid::LiquidT, &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)>) {
        *self.ammo_types.borrow_mut() = objects;
    }

}

impl ContinuousLiquidTurret {
    /// `ammoTypes.get(liquid)`
    pub fn ammo_type(&self, liquid: &dyn LiquidT) -> Option<&'static dyn BulletTypeT> {
        self.ammo_types.borrow().iter().find(|(l, _)| std::ptr::addr_eq(*l as *const dyn LiquidT, liquid as *const dyn LiquidT)).map(|(_, b)| *b)
    }

    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<ContinuousLiquidTurret>().expect("ContinuousLiquidTurret");
        // SAFETY: content objects are leaked (`'static`)
        let this: &'static ContinuousLiquidTurret = unsafe { &*(this as *const ContinuousLiquidTurret) };
        let filter = ConsumeLiquidFilter::new(Rc::new(move |l: &'static dyn LiquidT| this.ammo_type(l).is_some()), this.liquid_consumed.get());
        *filter.consume_liquid_base.consume.multiplier.borrow_mut() = Rc::new(move |b: &dyn Buildingc| {
            let ammo = this.ammo_type(b.liquids().as_ref().unwrap().current());
            match ammo {
                None => 1.0,
                Some(a) => 1.0 / a.ammo_multiplier.get(),
            }
        });
        this.consume_dyn(leak_consume(ContinuousLiquidConsumer { filter }));

        if this.target_ground.get() {
            for (_, ty) in this.ammo_types.borrow().iter() {
                this.place_overlap_range.set(arc_core::math::mathf::java_fmax(this.place_overlap_range.get(), this.range.get() + ty.range_change.get() + this.place_overlap_margin.get()));
            }
        }

        (crate::world::blocks::defense::turrets::turret::Turret::VT.init)(c);
    }
}

/// The anonymous `ConsumeLiquidFilter` of `ContinuousLiquidTurret.init()`.
pub struct ContinuousLiquidConsumer {
    pub filter: ConsumeLiquidFilter,
}

impl ConsumeT for ContinuousLiquidConsumer {
    /// `display(Stats stats)`: nothing is displayed
    fn display(&self, _stats: &mut crate::world::meta::stats::Stats) {}

    crate::consume_liquid_filter_methods!(no_display);
}

crate::consume_liquid_filter_base!(ContinuousLiquidConsumer);

impl ConsumeLiquidFilterT for ContinuousLiquidConsumer {
    fn liquid_filter_part(&self) -> &ConsumeLiquidFilter {
        &self.filter
    }
}

/// `ContinuousLiquidTurret.ContinuousLiquidTurretBuild`
pub struct ContinuousLiquidTurretBuild {
    pub continuous_turret_build: ContinuousTurretBuild,
    /// the outer block (`ContinuousLiquidTurret.this`)
    pub outer: &'static ContinuousLiquidTurret,
    pub activated: Cell<bool>,
}

impl std::ops::Deref for ContinuousLiquidTurretBuild {
    type Target = ContinuousTurretBuild;

    fn deref(&self) -> &ContinuousTurretBuild {
        &self.continuous_turret_build
    }
}

crate::gen_::building::impl_building!(ContinuousLiquidTurretBuild, continuous_turret_build, ContinuousLiquidTurretBuild::VT);

impl ContinuousLiquidTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: Self::update_tile,
        sense_object: Self::sense_object,
        can_consume: |this| Self::has_correct_ammo(this) && (ContinuousTurretBuild::VT.can_consume)(this),
        should_consume: |this| (ContinuousTurretBuild::VT.should_consume)(this) && Self::of(this).activated.get(),
        accept_item: |_, _, _| false,
        accept_liquid: Self::accept_liquid,
        simple_class_name: |_| "ContinuousLiquidTurretBuild".to_string(),
        ..ContinuousTurretBuild::VT
    };

    /// The fields of a new `ContinuousLiquidTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ContinuousLiquidTurretBuild {
        let c: &'static dyn ContentT = outer;
        ContinuousLiquidTurretBuild {
            continuous_turret_build: { let t = ContinuousTurretBuild::new_part(outer); t.turret_build.tvt.set(&ContinuousLiquidTurretBuild::TVT); t },
            outer: c.find_class::<ContinuousLiquidTurret>().expect("ClassCastException: not a ContinuousLiquidTurret"),
            activated: Cell::new(false),
        }
    }

    /// `new ContinuousLiquidTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ContinuousLiquidTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ContinuousLiquidTurretBuild {
        this.find_class::<ContinuousLiquidTurretBuild>().expect("ClassCastException: not a ContinuousLiquidTurretBuild")
    }

    pub const TVT: TurretBuildVt = TurretBuildVt {
        should_active_sound: |this| TurretBuild::of(this).was_shooting.get() && this.enabled(),
        get_ammo_content: |this| { let l = this.liquids(); let l = l.as_ref()?; if l.current_amount() > 0.0 { Some(l.current() as &'static dyn ContentT) } else { None } },
        get_ammo_fraction: |this| this.liquids().as_ref().unwrap().current_amount() / this.block().liquid_capacity.get(),
        use_ammo: |this| Self::peek_ammo(this),
        peek_ammo: Self::peek_ammo,
        has_ammo: Self::has_ammo,
        ..ContinuousTurretBuild::TVT
    };

    /// `peekAmmo()`
    pub fn peek_ammo(this: &dyn Buildingc) -> Option<&'static dyn BulletTypeT> {
        Self::of(this).outer.ammo_type(this.liquids().as_ref().unwrap().current())
    }

    /// `hasCorrectAmmo()`
    pub fn has_correct_ammo(this: &dyn Buildingc) -> bool {
        let bullets = ContinuousTurretBuild::of(this).bullets.borrow();
        match bullets.first() {
            None => true,
            Some(b) => match (b.bullet.type_opt(), Self::peek_ammo(this)) {
                (Some(a), Some(c)) => std::ptr::addr_eq(a as *const dyn BulletTypeT, c as *const dyn BulletTypeT),
                (None, None) => true,
                _ => false,
            },
        }
    }

    /// `hasAmmo()`
    pub fn has_ammo(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        let l = this.liquids();
        Self::has_correct_ammo(this) && me.outer.ammo_type(l.as_ref().unwrap().current()).is_some() && l.as_ref().unwrap().current_amount() > 0.0 && me.activated.get()
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (ContinuousTurretBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let consumed = me.outer.liquid_consumed.get();
        let amount = this.liquids().as_ref().unwrap().current_amount();
        if amount >= consumed * 4.0 {
            me.activated.set(true);
        } else if amount < consumed {
            me.activated.set(false);
        }
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: LAccess) -> Sensed {
        match sensor {
            LAccess::currentAmmoType => Sensed::Value(Some(LObj::Content(this.liquids().as_ref().unwrap().current()))),
            _ => (ContinuousTurretBuild::VT.sense_object)(this, sensor),
        }
    }

    /// `acceptLiquid(Building source, Liquid liquid)`
    pub fn accept_liquid(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, liquid: &'static dyn LiquidT) -> bool {
        let o = Self::of(this).outer;
        if o.ammo_type(liquid).is_none() {
            return false;
        }
        let l = this.liquids();
        let l = l.as_ref().unwrap();
        let current = l.current();
        std::ptr::addr_eq(current as *const dyn LiquidT, liquid as *const dyn LiquidT)
            || match o.ammo_type(current) {
                None => true,
                Some(t) => l.get(current) <= 1.0 / t.ammo_multiplier.get() + 0.001,
            }
    }
}

#[allow(unused_variables)]
impl ContinuousLiquidTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ContinuousLiquidTurret>().expect("ClassCastException: not a ContinuousLiquidTurret");
        (ContinuousTurret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        // mirror stats onto each bullet (purely visual)
        for (_, b) in a.ammo_types.borrow().iter() {
            b.bullet_type().stat_liquid_consumed.set(a.liquid_consumed.get());
        }

        stats.remove(Stat::ammo());
        stats.add(Stat::ammo(), StatValues::ammo(a.ammo_types.borrow().iter().map(|(k, v)| (*k as &'static dyn crate::ctype::unlockable_content::UnlockableT, *v)).collect(), false, false, None));
    }

}
