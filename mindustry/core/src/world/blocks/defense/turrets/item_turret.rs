// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/ItemTurret.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use crate::world::blocks::defense::turrets::turret::{AmmoEntry, TurretBuild, TurretBuildVt};
use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::gen_::Teamc;
use std::any::Any;
use std::cell::Cell;
use arc_core::events::Events;
use crate::game::event_type::Trigger;
use crate::content::items::Items;
use crate::logic::l_var::LObj;
use crate::logic::senseable::Sensed;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::consumers::consume::{leak as leak_consume, Consume, ConsumeT};
use crate::world::consumers::consume_item_filter::{ConsumeItemFilter, ConsumeItemFilterT};
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::turret::Turret;

/// `ItemTurret`
pub struct ItemTurret {
    pub turret: Turret,
    /// `ammoTypes` (insertion order)
    pub ammo_types: std::cell::RefCell<Vec<(&'static crate::type_::item::Item, &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)>>,

}

impl std::ops::Deref for ItemTurret {
    type Target = Turret;

    fn deref(&self) -> &Turret {
        &self.turret
    }
}

crate::impl_content!(ItemTurret, turret, ItemTurret::VT, unlockable);
crate::impl_block!(ItemTurret, ItemTurret::BVT);

impl ItemTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.ItemTurret", init: Self::init_content, ..Turret::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(ItemTurretBuild::create), ..Turret::BVT };

    /// The fields and the constructor body of `ItemTurret(String name)`.
    pub fn new_part(name: &str) -> ItemTurret {
        let this = ItemTurret {
            turret: Turret::new_part(name),
            ammo_types: std::cell::RefCell::new(Vec::new()),
        };
        this.has_items.set(true);
        this
    }

    /// `ItemTurret(String name)`
    pub fn new(name: &str) -> &'static ItemTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// Initializes accepted ammo map. Format: [item1, bullet1, item2, bullet2...]
    /// `ammo(Object... objects)`
    pub fn ammo(&self, objects: Vec<(&'static crate::type_::item::Item, &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)>) {
        *self.ammo_types.borrow_mut() = objects;
    }

    /// Limits bullet range to this turret's range value.
    /// `limitRange()`
    pub fn limit_range(&self) {
        self.limit_range_margin(9.0);
    }

    /// Limits bullet range to this turret's range value.
    /// `limitRange(float margin)`
    pub fn limit_range_margin(&self, margin: f32) {
        let entries = self.ammo_types.borrow().clone();
        for (_, b) in entries {
            self.limit_range_bullet(b, margin);
        }
    }

}

impl ItemTurret {
    /// `ammoTypes.get(item)`
    pub fn ammo_type(&self, item: &Item) -> Option<&'static dyn BulletTypeT> {
        self.ammo_types.borrow().iter().find(|(i, _)| std::ptr::eq(*i, item)).map(|(_, b)| *b)
    }

    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<ItemTurret>().expect("ItemTurret");
        // SAFETY: content objects are leaked (`'static`)
        let this: &'static ItemTurret = unsafe { &*(this as *const ItemTurret) };
        this.consume_dyn(leak_consume(ItemTurretConsumer { filter: ConsumeItemFilter::new(Rc::new(move |i: &'static Item| this.ammo_type(i).is_some())), turret: this }));

        if this.target_ground.get() {
            for (_, ty) in this.ammo_types.borrow().iter() {
                this.place_overlap_range.set(arc_core::math::mathf::java_fmax(this.place_overlap_range.get(), this.range.get() + ty.range_change.get() + this.place_overlap_margin.get()));
            }
        }

        (crate::world::blocks::defense::turrets::turret::Turret::VT.init)(c);
    }
}

/// The anonymous `ConsumeItemFilter` of `ItemTurret.init()`.
pub struct ItemTurretConsumer {
    pub filter: ConsumeItemFilter,
    pub turret: &'static ItemTurret,
}

impl ConsumeT for ItemTurretConsumer {
    fn consume(&self) -> &Consume {
        &self.filter.consume
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_item_filter(&self) -> Option<&dyn ConsumeItemFilterT> {
        Some(self)
    }

    fn apply(&'static self, block: &'static dyn BlockT) {
        self.filter.apply_base(block);
    }

    fn trigger(&self, build: &dyn Buildingc) {
        self.filter.trigger_base(build);
    }

    /// `efficiency(Building build)`
    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        match build.find_class::<ItemTurretBuild>() {
            Some(_) => {
                let tb = TurretBuild::of(build);
                let ok = tb.ammo.borrow().last().is_some_and(|a| a.amount() >= self.turret.ammo_per_shot.get() || build.cheating());
                if ok { 1.0 } else { 0.0 }
            }
            None => 0.0,
        }
    }

    fn efficiency_multiplier(&self, build: &dyn Buildingc) -> f32 {
        ConsumeItemFilter::efficiency_multiplier_base(self, build)
    }

    /// `build(Building build, Table table)`
    fn build(&self, build: &Rc<dyn Buildingc>, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ctype::unlockable_content::UnlockableExt;
        use crate::ui::{multi_req_image::MultiReqImage, req_image::ReqImage};
        let image = MultiReqImage::new();
        let filter = self.filter.filter.borrow().clone();
        for item in Vars::content().items() {
            if filter(item) && item.unlocked_now() {
                let b2 = build.clone();
                image.add_display(ReqImage::new(
                    arc_core::scene::ui::image::Image::new_region(&item.ui_icon.borrow().clone().unwrap_or_default()),
                    Rc::new(move || {
                        b2.find_class::<ItemTurretBuild>().is_some()
                            && TurretBuild::of(&*b2).ammo.borrow().last().is_some_and(|a| a.as_any().downcast_ref::<ItemEntry>().is_some_and(|e| std::ptr::eq(e.item, item)))
                    }),
                ));
            }
        }

        table.add(image).size(8.0 * 4.0);
    }

    /// `display(Stats stats)`: don't display
    fn display(&self, _stats: &mut crate::world::meta::stats::Stats) {}
}

impl ConsumeItemFilterT for ItemTurretConsumer {
    fn filter_part(&self) -> &ConsumeItemFilter {
        &self.filter
    }
}

/// `ItemTurret.ItemEntry`
pub struct ItemEntry {
    pub item: &'static Item,
    pub amount: Cell<i32>,
    pub turret: &'static ItemTurret,
}

impl AmmoEntry for ItemEntry {
    fn amount(&self) -> i32 {
        self.amount.get()
    }

    fn set_amount(&self, value: i32) {
        self.amount.set(value);
    }

    /// `type()`
    fn type_(&self) -> &'static dyn BulletTypeT {
        self.turret.ammo_type(self.item).expect("NullPointerException: ammo type")
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `ItemTurret.ItemTurretBuild`
pub struct ItemTurretBuild {
    pub turret_build: TurretBuild,
    /// the outer block (`ItemTurret.this`)
    pub outer: &'static ItemTurret,
}

impl std::ops::Deref for ItemTurretBuild {
    type Target = TurretBuild;

    fn deref(&self) -> &TurretBuild {
        &self.turret_build
    }
}

crate::gen_::building::impl_building!(ItemTurretBuild, turret_build, ItemTurretBuild::VT);

impl ItemTurretBuild {
    pub const VT: BuildingVt = BuildingVt {
        on_proximity_added: Self::on_proximity_added,
        sense_object: Self::sense_object,
        accept_stack: Self::accept_stack,
        handle_stack: Self::handle_stack,
        remove_stack: |_, _, _| 0,
        handle_item: Self::handle_item,
        accept_item: Self::accept_item,
        version: |_| 2,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ItemTurretBuild".to_string(),
        ..TurretBuild::VT
    };

    /// The fields of a new `ItemTurretBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ItemTurretBuild {
        let c: &'static dyn ContentT = outer;
        ItemTurretBuild {
            turret_build: { let t = TurretBuild::new_part(outer); t.tvt.set(&ItemTurretBuild::TVT); t },
            outer: c.find_class::<ItemTurret>().expect("ClassCastException: not a ItemTurret"),
        }
    }

    /// `new ItemTurretBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ItemTurretBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ItemTurretBuild {
        this.find_class::<ItemTurretBuild>().expect("ClassCastException: not a ItemTurretBuild")
    }

    pub const TVT: TurretBuildVt = TurretBuildVt { get_ammo_content: Self::get_ammo_content, get_ammo_fraction: Self::get_ammo_fraction, ..TurretBuild::TVT };

    /// the item of the last ammo entry
    fn last_item(this: &dyn Buildingc) -> Option<&'static Item> {
        TurretBuild::of(this).ammo.borrow().last().and_then(|e| e.as_any().downcast_ref::<ItemEntry>().map(|i| i.item))
    }

    /// `onProximityAdded()`
    pub fn on_proximity_added(this: &dyn Buildingc) {
        (TurretBuild::VT.on_proximity_added)(this);

        // add first ammo item to cheaty blocks so they can shoot properly
        let o = Self::of(this).outer;
        if !TurretBuild::has_ammo(this) && this.cheating() && !o.ammo_types.borrow().is_empty() {
            let first = o.ammo_types.borrow()[0].0;
            if let Some(me) = this.rc_buildingc() {
                this.handle_item(&me, first);
            }
        }
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: LAccess) -> Sensed {
        match sensor {
            LAccess::currentAmmoType => Sensed::Value(Self::last_item(this).map(|i| LObj::Content(i))),
            _ => (TurretBuild::VT.sense_object)(this, sensor),
        }
    }

    /// `getAmmoContent()`
    pub fn get_ammo_content(this: &dyn Buildingc) -> Option<&'static dyn ContentT> {
        Self::last_item(this).map(|i| i as &'static dyn ContentT)
    }

    /// `getAmmoFraction()`
    pub fn get_ammo_fraction(this: &dyn Buildingc) -> f32 {
        TurretBuild::of(this).total_ammo.get() as f32 / Self::of(this).outer.max_ammo.get() as f32
    }

    /// `acceptStack(Item item, int amount, Teamc source)`
    pub fn accept_stack(this: &dyn Buildingc, item: &'static Item, amount: i32, _source: Option<&dyn Teamc>) -> i32 {
        let o = Self::of(this).outer;
        let Some(ty) = o.ammo_type(item) else { return 0 };
        std::cmp::min(((o.max_ammo.get() - TurretBuild::of(this).total_ammo.get()) as f32 / ty.ammo_multiplier.get()) as i32, amount)
    }

    /// `handleStack(Item item, int amount, Teamc source)`
    pub fn handle_stack(this: &dyn Buildingc, item: &'static Item, amount: i32, _source: Option<&dyn Teamc>) {
        for _ in 0..amount {
            Self::handle_item_none(this, item);
        }
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, item: &'static Item) {
        Self::handle_item_none(this, item);
    }

    /// `handleItem(null, item)`
    pub fn handle_item_none(this: &dyn Buildingc, item: &'static Item) {
        let me = Self::of(this);
        let tb = TurretBuild::of(this);

        if std::ptr::eq(item, Items::pyratite()) {
            Events::fire_enum(Trigger::flameAmmo);
        }

        if tb.total_ammo.get() == 0 {
            Events::fire_enum(Trigger::resupplyTurret);
        }

        let Some(ty) = me.outer.ammo_type(item) else { return };

        tb.total_ammo.set(tb.total_ammo.get() + ty.ammo_multiplier.get() as i32);

        // find ammo entry by type
        let n = tb.ammo.borrow().len();
        for i in 0..n {
            let entry = tb.ammo.borrow()[i].clone();
            if let Some(ie) = entry.as_any().downcast_ref::<ItemEntry>() {
                // if found, put it to the right
                if std::ptr::eq(ie.item, item) {
                    ie.amount.set(ie.amount.get() + ty.ammo_multiplier.get() as i32);
                    tb.ammo.borrow_mut().swap(i, n - 1);
                    return;
                }
            }
        }

        // must not be found
        tb.ammo.borrow_mut().push(Rc::new(ItemEntry { item, amount: Cell::new(ty.ammo_multiplier.get() as i32), turret: me.outer }));
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let o = Self::of(this).outer;
        o.ammo_type(item).is_some_and(|t| TurretBuild::of(this).total_ammo.get() as f32 + t.ammo_multiplier.get() <= o.max_ammo.get() as f32)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (TurretBuild::VT.write)(this, write);
        let ammo = TurretBuild::of(this).ammo.borrow();
        write.b(ammo.len() as i32);

        for entry in ammo.iter() {
            let i = entry.as_any().downcast_ref::<ItemEntry>().expect("ItemEntry");
            write.s(i.item.id.get() as i32);
            write.s(i.amount.get());
        }
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (TurretBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        let tb = TurretBuild::of(this);

        tb.ammo.borrow_mut().clear();
        tb.total_ammo.set(0);
        let amount = read.ub();

        for _ in 0..amount {
            let id = if revision < 2 { read.ub() } else { read.s() as i32 };
            let item = Vars::content().item(id);
            let item_amount = std::cmp::min(read.s() as i32, me.outer.max_ammo.get());

            if let Some(item) = item {
                if me.outer.ammo_type(item).is_some() {
                    tb.total_ammo.set(tb.total_ammo.get() + item_amount);
                    tb.ammo.borrow_mut().push(Rc::new(ItemEntry { item, amount: Cell::new(item_amount), turret: me.outer }));
                }
            }
        }
    }
}

#[allow(unused_variables)]
impl ItemTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ItemTurret>().expect("ClassCastException: not a ItemTurret");
        (Turret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.remove(Stat::itemCapacity());
        stats.add(Stat::ammo(), StatValues::ammo(a.ammo_types.borrow().iter().map(|(k, v)| (*k as &'static dyn crate::ctype::unlockable_content::UnlockableT, *v)).collect(), false, false, Some(a.name.clone())));
        stats.add_float_unit(Stat::ammoCapacity(), (a.max_ammo.get() / a.ammo_per_shot.get().max(1)) as f32, StatUnit::shots());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Turret::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<ItemTurret>().expect("ClassCastException: not a ItemTurret");
        let max_ammo = a.max_ammo.get();
        a.add_bar("ammo", std::rc::Rc::new(move |entity| {
            let e = entity.clone();
            Some(crate::ui::bar::Bar::new("stat.ammo", &crate::graphics::pal::Pal::ammo, std::rc::Rc::new(move || ItemTurretBuild::of(&*e).total_ammo.get() as f32 / max_ammo as f32)))
        }));
    }

}
