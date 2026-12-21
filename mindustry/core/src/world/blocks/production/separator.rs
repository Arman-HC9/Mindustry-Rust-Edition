// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/Separator.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use arc_core::math::mathf::Mathf;
use crate::type_::item::Item;
use crate::world::consumers::consume_items::ConsumeItems;
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Separator`
pub struct Separator {
    pub block: Block,
    pub craft_time: Cell<f32>,
    pub results: RefCell<Option<Vec<crate::type_::item_stack::ItemStack>>>,
    pub drawer: Cell<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
}

impl std::ops::Deref for Separator {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Separator, block, Separator::VT, unlockable);
crate::impl_block!(Separator, Separator::BVT);

impl Separator {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.Separator", load: Self::load_drawer, ..Block::VT };
    /// `load()`: the parent's, then `drawer.load(this)`
    pub fn load_drawer(this: &dyn crate::ctype::content::ContentT) {
        (Block::VT.load)(this);
        let b = this.find_class::<Separator>().expect("ClassCastException: not a Separator");
        b.drawer.get().load(b.this());
    }

    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
 build_type: Some(SeparatorBuild::create), icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<Separator>().expect("ClassCastException: not a Separator");
        b.drawer.get().final_icons(this)
    }

    /// The fields and the constructor body of `Separator(String name)`.
    pub fn new_part(name: &str) -> Separator {
        let this = Separator {
            block: Block::new_part(name),
            craft_time: Cell::new(0.0),
            results: RefCell::new(None),
            drawer: Cell::new(crate::world::draw::draw_default::DrawDefault::new()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.has_items.set(true);
        this.has_liquids.set(true);
        this.sync.set(true);
        this
    }

    /// `Separator(String name)`
    pub fn new(name: &str) -> &'static Separator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Separator.SeparatorBuild`
pub struct SeparatorBuild {
    pub building: Building,
    /// the outer block (`Separator.this`)
    pub outer: &'static Separator,
    pub progress: Cell<f32>,
    pub total_progress: Cell<f32>,
    pub warmup: Cell<f32>,
    pub seed: Cell<i32>,
}

impl std::ops::Deref for SeparatorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(SeparatorBuild, building, SeparatorBuild::VT);

impl SeparatorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: |this| Self::of(this).outer.drawer.get().draw(this),
        draw_light: |this| { (Building::VT.draw_light)(this); Self::of(this).outer.drawer.get().draw_light(this); },
        created: Self::created,
        should_ambient_sound: |this| this.efficiency() > 0.0,
        should_consume: Self::should_consume,
        warmup: |this| Self::of(this).warmup.get(),
        progress: |this| Self::of(this).progress.get(),
        total_progress: |this| Self::of(this).total_progress.get(),
        update_tile: Self::update_tile,
        sense: Self::sense,
        can_dump: |this, _to, item| !this.block().consumes_item(item),
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "SeparatorBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `SeparatorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> SeparatorBuild {
        let c: &'static dyn ContentT = outer;
        SeparatorBuild {
            building: Building::new_part(),
            outer: c.find_class::<Separator>().expect("ClassCastException: not a Separator"),
            progress: Cell::new(0.0),
            total_progress: Cell::new(0.0),
            warmup: Cell::new(0.0),
            seed: Cell::new(0),
        }
    }

    /// `new SeparatorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(SeparatorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &SeparatorBuild {
        this.find_class::<SeparatorBuild>().expect("ClassCastException: not a SeparatorBuild")
    }

    /// `created()`
    pub fn created(this: &dyn Buildingc) {
        Self::of(this).seed.set(Mathf::random_seed_int(this.tile().pos() as i64, 0, i32::MAX - 1));
    }

    /// `shouldConsume()`
    pub fn should_consume(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        let mut total = this.items().as_ref().unwrap().total();
        if let Some(c) = me.outer.find_consumer(|c| c.as_any().is::<ConsumeItems>()) {
            let ci = c.as_any().downcast_ref::<ConsumeItems>().unwrap();
            for stack in ci.items.borrow().iter() {
                total -= this.items().as_ref().unwrap().get(stack.item);
            }
        }
        total < this.block().item_capacity.get() && this.enabled()
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        me.total_progress.set(me.total_progress.get() + me.warmup.get() * this.delta());

        if this.efficiency() > 0.0 {
            me.progress.set(me.progress.get() + this.get_progress_increase(o.craft_time.get()));
            me.warmup.set(Mathf::lerp_delta(me.warmup.get(), 1.0, 0.02));
        } else {
            me.warmup.set(Mathf::lerp_delta(me.warmup.get(), 0.0, 0.02));
        }

        if me.progress.get() >= 1.0 {
            me.progress.set(me.progress.get() % 1.0);
            let results = o.results.borrow();
            let results = results.as_ref().expect("NullPointerException: results");
            let mut sum = 0;
            for stack in results.iter() {
                sum += stack.amount;
            }

            let seed = me.seed.get();
            me.seed.set(seed.wrapping_add(1));
            let i = Mathf::random_seed_int(seed as i64, 0, sum - 1);
            let mut count = 0;
            let mut item: Option<&'static Item> = None;

            for stack in results.iter() {
                if i >= count && i < count + stack.amount {
                    item = Some(stack.item);
                    break;
                }
                count += stack.amount;
            }

            this.consume();

            if let Some(item) = item {
                if this.items().as_ref().unwrap().get(item) < this.block().item_capacity.get() {
                    this.offload(item);
                }
            }
        }

        if this.timer_index(this.block().timer_dump.get(), this.block().dump_time.get() as f32 / this.time_scale()) {
            this.dump();
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::progress {
            return Self::of(this).progress.get() as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.progress.get());
        write.f(me.warmup.get());
        write.i(me.seed.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.progress.set(read.f());
        me.warmup.set(read.f());
        if revision == 1 {
            me.seed.set(read.i());
        }
    }
}

#[allow(unused_variables)]
impl Separator {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Separator>().expect("ClassCastException: not a Separator");
        this_.drawer.get().draw_plan(this, plan, list);
    }

}

#[allow(unused_variables)]
impl Separator {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Separator>().expect("ClassCastException: not a Separator");
        a.stats.borrow_mut().time_period = a.craft_time.get();
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let results = a.results.borrow().clone().unwrap_or_default();
        let sum: i32 = results.iter().map(|r| r.amount).sum();
        stats.add(Stat::output(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            for stack in &results {
                table.add(StatValues::display_item_percent(stack.item, (stack.amount as f32 / sum as f32 * 100.0) as i32, true)).pad_right(5.0);
            }
        }));
        stats.add_num(Stat::productionTime(), a.craft_time.get() / 60.0, StatUnit::seconds());
    }

}
