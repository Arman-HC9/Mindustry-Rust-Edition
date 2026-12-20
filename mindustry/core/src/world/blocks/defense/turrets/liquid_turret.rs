// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/LiquidTurret.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::logic::l_access::LAccess;
use crate::world::blocks::defense::turrets::turret::{TurretBuild, TurretBuildVt};
use crate::entities::bullet::bullet_type::BulletTypeT;
use std::any::Any;
use crate::entities::fires::Fires;
use crate::gen_::Posc;
use crate::logic::l_var::LObj;
use crate::logic::senseable::Sensed;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::consumers::consume::{leak as leak_consume, Consume, ConsumeT};
use crate::world::consumers::consume_liquid_filter::{ConsumeLiquidFilter, ConsumeLiquidFilterT};
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::turret::Turret;

/// `LiquidTurret`
pub struct LiquidTurret {
    pub turret: Turret,
    /// `ammoTypes` (insertion order)
    pub ammo_types: std::cell::RefCell<Vec<(&'static dyn crate::type_::liquid::LiquidT, &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)>>,
    pub extinguish: Cell<bool>,
}

impl std::ops::Deref for LiquidTurret {
    type Target = Turret;

    fn deref(&self) -> &Turret {
        &self.turret
    }
}

crate::impl_content!(LiquidTurret, turret, LiquidTurret::VT, unlockable);
crate::impl_block!(LiquidTurret, LiquidTurret::BVT);

impl LiquidTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.LiquidTurret", init: Self::init_content, ..Turret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(LiquidTurretBuild::create), ..Turret::BVT };

    /// The fields and the constructor body of `LiquidTurret(String name)`.
    pub fn new_part(name: &str) -> LiquidTurret {
        let this = LiquidTurret {
            turret: Turret::new_part(name),
            ammo_types: std::cell::RefCell::new(Vec::new()),
            extinguish: Cell::new(true),
        };
        this.has_liquids.set(true);
        *this.loop_sound.borrow_mut() = crate::gen_::Sounds::loopSpray();
        *this.shoot_sound.borrow_mut() = crate::gen_::Sounds::none();
        this.smoke_effect.set(Some(crate::content::fx::Fx::none().this()));
        this.shoot_effect.set(Some(crate::content::fx::Fx::none().this()));
        this
    }

    /// `LiquidTurret(String name)`
    pub fn new(name: &str) -> &'static LiquidTurret {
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

impl LiquidTurret {
    /// `ammoTypes.get(liquid)`
    pub fn ammo_type(&self, liquid: &dyn LiquidT) -> Option<&'static dyn BulletTypeT> {
        self.ammo_types.borrow().iter().find(|(l, _)| std::ptr::addr_eq(*l as *const dyn LiquidT, liquid as *const dyn LiquidT)).map(|(_, b)| *b)
    }

    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<LiquidTurret>().expect("LiquidTurret");
        // SAFETY: content objects are leaked (`'static`)
        let this: &'static LiquidTurret = unsafe { &*(this as *const LiquidTurret) };
        this.consume_dyn(leak_consume(LiquidTurretConsumer { filter: ConsumeLiquidFilter::new(Rc::new(move |l: &'static dyn LiquidT| this.ammo_type(l).is_some()), 1.0) }));

        if this.target_ground.get() {
            for (_, ty) in this.ammo_types.borrow().iter() {
                this.place_overlap_range.set(arc_core::math::mathf::java_fmax(this.place_overlap_range.get(), this.range.get() + ty.range_change.get() + this.place_overlap_margin.get()));
            }
        }

        (crate::world::blocks::defense::turrets::turret::Turret::VT.init)(c);
    }
}

/// The anonymous `ConsumeLiquidFilter` of `LiquidTurret.init()` (its `update` does nothing).
pub struct LiquidTurretConsumer {
    pub filter: ConsumeLiquidFilter,
}

impl ConsumeT for LiquidTurretConsumer {
    fn consume(&self) -> &Consume {
        &self.filter.consume_liquid_base.consume
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_liquid_base(&self) -> Option<&dyn crate::world::consumers::consume_liquid_base::ConsumeLiquidBaseT> {
        Some(self)
    }

    fn as_liquid_filter(&self) -> Option<&dyn ConsumeLiquidFilterT> {
        Some(self)
    }

    fn apply(&'static self, block: &'static dyn BlockT) {
        self.filter.apply_base(block);
    }

    /// `update(Building build)`
    fn update(&self, _build: &dyn Buildingc) {}

    /// `display(Stats stats)`: nothing is displayed
    fn display(&self, _stats: &mut crate::world::meta::stats::Stats) {}

    fn build(&self, build: &Rc<dyn Buildingc>, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        ConsumeLiquidFilterT::build_filter(self, build, table);
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        self.filter.efficiency_base(build)
    }

    fn efficiency_multiplier(&self, build: &dyn Buildingc) -> f32 {
        ConsumeLiquidFilter::efficiency_multiplier_base(self, build)
    }
}

crate::consume_liquid_filter_base!(LiquidTurretConsumer);

impl ConsumeLiquidFilterT for LiquidTurretConsumer {
    fn liquid_filter_part(&self) -> &ConsumeLiquidFilter {
        &self.filter
    }
}

/// `LiquidTurret.LiquidTurretBuild`
pub struct LiquidTurretBuild {
    pub turret_build: TurretBuild,
    /// the outer block (`LiquidTurret.this`)
    pub outer: &'static LiquidTurret,
}

impl std::ops::Deref for LiquidTurretBuild {
    type Target = TurretBuild;

    fn deref(&self) -> &TurretBuild {
        &self.turret_build
    }
}

crate::gen_::building::impl_building!(LiquidTurretBuild, turret_build, LiquidTurretBuild::VT);

impl LiquidTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        sense_object: Self::sense_object,
        accept_item: |_, _, _| false,
        accept_liquid: Self::accept_liquid,
        simple_class_name: |_| "LiquidTurretBuild".to_string(),
        ..TurretBuild::VT
    };

    /// The fields of a new `LiquidTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LiquidTurretBuild {
        let c: &'static dyn ContentT = outer;
        LiquidTurretBuild {
            turret_build: { let t = TurretBuild::new_part(outer); t.tvt.set(&LiquidTurretBuild::TVT); t },
            outer: c.find_class::<LiquidTurret>().expect("ClassCastException: not a LiquidTurret"),
        }
    }

    /// `new LiquidTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LiquidTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LiquidTurretBuild {
        this.find_class::<LiquidTurretBuild>().expect("ClassCastException: not a LiquidTurretBuild")
    }

    pub const TVT: TurretBuildVt = TurretBuildVt {
        should_active_sound: |this| TurretBuild::of(this).was_shooting.get() && this.enabled(),
        get_ammo_content: |this| { let l = this.liquids(); let l = l.as_ref()?; if l.current_amount() > 0.0 { Some(l.current() as &'static dyn ContentT) } else { None } },
        get_ammo_fraction: |this| this.liquids().as_ref().unwrap().current_amount() / this.block().liquid_capacity.get(),
        find_target: Self::find_target,
        use_ammo: Self::use_ammo,
        peek_ammo: |this| Self::of(this).outer.ammo_type(this.liquids().as_ref().unwrap().current()),
        has_ammo: Self::has_ammo,
        ..TurretBuild::TVT
    };

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: LAccess) -> Sensed {
        match sensor {
            LAccess::currentAmmoType => Sensed::Value(Some(LObj::Content(this.liquids().as_ref().unwrap().current()))),
            _ => (TurretBuild::VT.sense_object)(this, sensor),
        }
    }

    /// `findTarget()`
    pub fn find_target(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if o.extinguish.get() && this.liquids().as_ref().unwrap().current().can_extinguish() {
            let ts = Vars::tilesize as f32;
            let tx = crate::core::world::World::to_tile(this.x());
            let ty = crate::core::world::World::to_tile(this.y());
            let mut result: Option<Rc<dyn crate::gen_::Firec>> = None;
            let mut mindst = 0.0f32;
            let range = o.range.get();
            let tr = (range / ts) as i32;
            for x in -tr..=tr {
                for y in -tr..=tr {
                    let other = Vars::world().tile(x + tx, y + ty);
                    let fire = Fires::get_xy(x + tx, y + ty);
                    let dst = match &fire { None => 0.0, Some(f) => this.dst2_pos(&**f) };
                    if let (Some(other), Some(fire)) = (&other, &fire) {
                        let self_build = other.build().is_some_and(|b| std::ptr::addr_eq(Rc::as_ptr(&b), this as *const dyn Buildingc));
                        if !self_build
                            && Fires::has(other.x.get() as i32, other.y.get() as i32)
                            && dst <= range * range
                            && (result.is_none() || dst < mindst)
                            && (other.build().is_none() || std::ptr::eq(other.team(), this.team()))
                        {
                            result = Some(fire.clone());
                            mindst = dst;
                        }
                    }
                }
            }

            if let Some(r) = result {
                *TurretBuild::of(this).target.borrow_mut() = Some(r as Rc<dyn Posc>);
                return;
            }
        }

        // default target finding
        TurretBuild::find_target_base(this);
    }

    /// `useAmmo()`
    pub fn use_ammo(this: &dyn Buildingc) -> Option<&'static dyn BulletTypeT> {
        let o = Self::of(this).outer;
        let current = this.liquids().as_ref().unwrap().current();
        if this.cheating() {
            return o.ammo_type(current);
        }

        let ty = o.ammo_type(current).expect("NullPointerException: ammo type");
        this.liquids().as_mut().unwrap().remove(current, 1.0 / ty.ammo_multiplier.get());
        Some(ty)
    }

    /// `hasAmmo()`
    pub fn has_ammo(this: &dyn Buildingc) -> bool {
        let o = Self::of(this).outer;
        let (current, amount) = {
            let l = this.liquids();
            let l = l.as_ref().unwrap();
            (l.current(), l.current_amount())
        };
        o.ammo_type(current).is_some_and(|t| amount >= 1.0 / t.ammo_multiplier.get())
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
            || (match o.ammo_type(current) {
                None => true,
                Some(t) => l.get(current) <= 1.0 / t.ammo_multiplier.get() + 0.001,
            })
    }
}

#[allow(unused_variables)]
impl LiquidTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<LiquidTurret>().expect("ClassCastException: not a LiquidTurret");
        (Turret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add(Stat::ammo(), StatValues::ammo(a.ammo_types.borrow().iter().map(|(k, v)| (*k as &'static dyn crate::ctype::unlockable_content::UnlockableT, *v)).collect(), false, false, Some(a.name.clone())));
    }

}
