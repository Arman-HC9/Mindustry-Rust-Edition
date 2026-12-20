// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/PayloadAmmoTurret.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::world::blocks::defense::turrets::turret::{TurretBuild, TurretBuildVt};
use crate::entities::bullet::bullet_type::BulletTypeT;
use std::any::Any;
use crate::ctype::unlockable_content::UnlockableT;
use crate::type_::payload_seq::PayloadSeq;
use crate::world::consumers::consume::{leak as leak_consume, Consume, ConsumeT};
use crate::world::consumers::consume_payload_filter::ConsumePayloadFilter;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::turret::Turret;

/// `PayloadAmmoTurret`
pub struct PayloadAmmoTurret {
    pub turret: Turret,
    /// `ammoTypes` (insertion order)
    pub ammo_types: std::cell::RefCell<Vec<(&'static dyn crate::ctype::unlockable_content::UnlockableT, &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)>>,

    pub ammo_keys: std::cell::RefCell<Vec<&'static dyn crate::ctype::unlockable_content::UnlockableT>>,
}

impl std::ops::Deref for PayloadAmmoTurret {
    type Target = Turret;

    fn deref(&self) -> &Turret {
        &self.turret
    }
}

crate::impl_content!(PayloadAmmoTurret, turret, PayloadAmmoTurret::VT, unlockable);
crate::impl_block!(PayloadAmmoTurret, PayloadAmmoTurret::BVT);

impl PayloadAmmoTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.PayloadAmmoTurret", init: Self::init_content, ..Turret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(PayloadTurretBuild::create), ..Turret::BVT };

    /// The fields and the constructor body of `PayloadAmmoTurret(String name)`.
    pub fn new_part(name: &str) -> PayloadAmmoTurret {
        let this = PayloadAmmoTurret {
            turret: Turret::new_part(name),
            ammo_types: std::cell::RefCell::new(Vec::new()),
            ammo_keys: std::cell::RefCell::new(Vec::new()),
        };
        this.max_ammo.set(3);
        this.accepts_payload.set(true);
        this
    }

    /// `PayloadAmmoTurret(String name)`
    pub fn new(name: &str) -> &'static PayloadAmmoTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// Initializes accepted ammo map. Format: [content1, bullet1, content2, bullet2...]
    /// `ammo(Object... objects)`
    pub fn ammo(&self, objects: Vec<(&'static dyn crate::ctype::unlockable_content::UnlockableT, &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)>) {
        *self.ammo_types.borrow_mut() = objects;
    }

    /// Makes copies of all bullets and limits their range.
    /// `limitRange()`
    pub fn limit_range(&self) {
        self.limit_range_margin(1.0);
    }

    /// Makes copies of all bullets and limits their range.
    /// `limitRange(float margin)`
    pub fn limit_range_margin(&self, margin: f32) {
        let entries = self.ammo_types.borrow().clone();
        for (_, b) in entries {
            b.lifetime.set((self.range.get() + margin) / b.speed.get());
        }
    }

}

fn same_content(a: &dyn UnlockableT, b: &dyn UnlockableT) -> bool {
    std::ptr::addr_eq(a as *const dyn UnlockableT, b as *const dyn UnlockableT)
}

impl PayloadAmmoTurret {
    /// `ammoTypes.get(content)`
    pub fn ammo_type(&self, content: &dyn UnlockableT) -> Option<&'static dyn BulletTypeT> {
        self.ammo_types.borrow().iter().find(|(c, _)| same_content(*c, content)).map(|(_, b)| *b)
    }

    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<PayloadAmmoTurret>().expect("PayloadAmmoTurret");
        // SAFETY: content objects are leaked (`'static`)
        let this: &'static PayloadAmmoTurret = unsafe { &*(this as *const PayloadAmmoTurret) };
        this.consume_dyn(leak_consume(PayloadAmmoConsumer { filter: ConsumePayloadFilter::new(Rc::new(move |i: &'static dyn UnlockableT| this.ammo_type(i).is_some())) }));

        *this.ammo_keys.borrow_mut() = this.ammo_types.borrow().iter().map(|(k, _)| *k).collect();
        (crate::world::blocks::defense::turrets::turret::Turret::VT.init)(c);
    }
}

/// The anonymous `ConsumePayloadFilter` of `PayloadAmmoTurret.init()`.
pub struct PayloadAmmoConsumer {
    pub filter: ConsumePayloadFilter,
}

impl ConsumeT for PayloadAmmoConsumer {
    fn consume(&self) -> &Consume {
        &self.filter.consume
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    /// `efficiency(Building build)`
    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        match build.find_class::<PayloadTurretBuild>() {
            Some(it) if it.payloads.any() => 1.0,
            _ => 0.0,
        }
    }

    /// `build(Building build, Table table)`
    fn build(&self, build: &Rc<dyn Buildingc>, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ctype::unlockable_content::UnlockableExt;
        use crate::ui::{multi_req_image::MultiReqImage, req_image::ReqImage};
        use crate::world::meta::stat_values::StatValues;
        let image = MultiReqImage::new();

        let filter = self.filter.filter.clone();
        let mut contents: Vec<&'static dyn crate::ctype::unlockable_content::UnlockableT> = Vec::new();
        contents.extend(crate::vars::Vars::content().blocks().iter().map(|b| *b as &'static dyn crate::ctype::unlockable_content::UnlockableT));
        contents.extend(crate::vars::Vars::content().units().iter().map(|u| *u as &'static dyn crate::ctype::unlockable_content::UnlockableT));
        for content in contents {
            if filter(content) && content.unlocked_now() {
                let b2 = build.clone();
                image.add_display(ReqImage::new(
                    StatValues::stack_content(content, 1),
                    Rc::new(move || {
                        b2.find_class::<PayloadTurretBuild>().is_some_and(|it| !it.payloads.is_empty() && PayloadTurretBuild::current_ammo(&*b2).is_some_and(|c| crate::ctype::content::same(c, content)))
                    }),
                ));
            }
        }

        table.add(image).size(8.0 * 4.0);
    }

    /// `display(Stats stats)`: don't display
    fn display(&self, _stats: &mut crate::world::meta::stats::Stats) {}

    fn trigger(&self, build: &dyn Buildingc) {
        self.filter.trigger(build);
    }
}

/// `PayloadAmmoTurret.PayloadTurretBuild`
pub struct PayloadTurretBuild {
    pub turret_build: TurretBuild,
    /// the outer block (`PayloadAmmoTurret.this`)
    pub outer: &'static PayloadAmmoTurret,
    pub payloads: Rc<PayloadSeq>,
}

impl std::ops::Deref for PayloadTurretBuild {
    type Target = TurretBuild;

    fn deref(&self) -> &TurretBuild {
        &self.turret_build
    }
}

crate::gen_::building::impl_building!(PayloadTurretBuild, turret_build, PayloadTurretBuild::VT);

impl PayloadTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        display_bars: Self::display_bars,
        accept_payload: |this, _, payload| { let me = Self::of(this); me.payloads.total() < me.outer.max_ammo.get() && me.outer.ammo_type(payload.content()).is_some() },
        handle_payload: |this, _, payload| Self::of(this).payloads.add(payload.content()),
        get_payloads: |this| Some(Self::of(this).payloads.clone()),
        update_tile: Self::update_tile,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "PayloadTurretBuild".to_string(),
        ..TurretBuild::VT
    };

    /// The fields of a new `PayloadTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadTurretBuild {
        let c: &'static dyn ContentT = outer;
        PayloadTurretBuild {
            turret_build: { let t = TurretBuild::new_part(outer); t.tvt.set(&PayloadTurretBuild::TVT); t },
            outer: c.find_class::<PayloadAmmoTurret>().expect("ClassCastException: not a PayloadAmmoTurret"),
            payloads: Rc::new(PayloadSeq::new()),
        }
    }

    /// `new PayloadTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadTurretBuild {
        this.find_class::<PayloadTurretBuild>().expect("ClassCastException: not a PayloadTurretBuild")
    }

    pub const TVT: TurretBuildVt = TurretBuildVt {
        has_ammo: |this| Self::of(this).payloads.total() > 0,
        use_ammo: Self::use_ammo,
        peek_ammo: Self::peek_ammo,
        get_ammo_content: |this| Self::current_ammo(this).map(|c| c as &'static dyn ContentT),
        get_ammo_fraction: |this| TurretBuild::of(this).total_ammo.get() as f32 / Self::of(this).outer.max_ammo.get() as f32,
        ..TurretBuild::TVT
    };

    /// `displayBars(Table bars)`
    pub fn display_bars(this: &dyn Buildingc, bars: &Rc<arc_core::scene::ui::layout::table::Table>) {
        (TurretBuild::VT.display_bars)(this, bars);

        let b = this.rc_buildingc().expect("building");
        bars.add(crate::ui::bar::Bar::new("stat.ammo", &crate::graphics::pal::Pal::ammo, Rc::new(move || TurretBuild::of(&*b).total_ammo.get() as f32 / PayloadTurretBuild::of(&*b).outer.max_ammo.get() as f32))).grow_x();
        bars.row();
    }

    /// `currentAmmo()`
    pub fn current_ammo(this: &dyn Buildingc) -> Option<&'static dyn UnlockableT> {
        let me = Self::of(this);
        let keys = me.outer.ammo_keys.borrow();
        keys.iter().copied().find(|c| me.payloads.contains(*c))
    }

    /// `useAmmo()`
    pub fn use_ammo(this: &dyn Buildingc) -> Option<&'static dyn BulletTypeT> {
        let me = Self::of(this);
        let content = Self::current_ammo(this)?;
        me.payloads.remove(content);
        me.outer.ammo_type(content)
    }

    /// `peekAmmo()`
    pub fn peek_ammo(this: &dyn Buildingc) -> Option<&'static dyn BulletTypeT> {
        let content = Self::current_ammo(this)?;
        Self::of(this).outer.ammo_type(content)
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        TurretBuild::of(this).total_ammo.set(Self::of(this).payloads.total());
        (TurretBuild::VT.update_tile)(this);
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (TurretBuild::VT.write)(this, write);
        Self::of(this).payloads.write(write);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (TurretBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.payloads.read(read);
        me.payloads.remove_all(|u| me.outer.ammo_type(u).is_none());
    }
}

#[allow(unused_variables)]
impl PayloadAmmoTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<PayloadAmmoTurret>().expect("ClassCastException: not a PayloadAmmoTurret");
        (Turret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.remove(Stat::itemCapacity());
        stats.add(Stat::ammo(), StatValues::ammo(a.ammo_types.borrow().clone(), false, true, None));
    }

}
