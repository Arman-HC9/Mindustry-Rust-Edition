// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/DuctRouter.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::gen_::Teamc;
use crate::type_::item::Item;
use crate::world::edges::Edges;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::io::type_io::JObj;
use crate::world::block::ConfigKind;
use crate::vars::Vars;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `DuctRouter`
#[mindustry_attrs::loads]
pub struct DuctRouter {
    pub block: Block,
    pub speed: Cell<f32>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for DuctRouter {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(DuctRouter, block, DuctRouter::VT, unlockable);
crate::impl_block!(DuctRouter, DuctRouter::BVT);

impl DuctRouter {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.DuctRouter", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::draw_plan_region_vt,
 build_type: Some(DuctRouterBuild::create), rotated_output: |_, _, _| false,
        minimap_color: |_, tile| match tile.build() {
            Some(b) => DuctRouterBuild::of(&*b).sort_item.get().map_or(0, |i| i.color.get().rgba()),
            None => 0,
        },
        icons: Self::icons_vt,
        ..Block::BVT
    };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<DuctRouter>().expect("ClassCastException: not a DuctRouter");
        vec![this.block().region.borrow().clone(), b.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `DuctRouter(String name)`.
    pub fn new_part(name: &str) -> DuctRouter {
        let this = DuctRouter {
            block: Block::new_part(name),
            speed: Cell::new(5.0),
            top_region: RefCell::new(Default::default()),
        };
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.update.set(true);
        this.solid.set(false);
        this.has_items.set(true);
        this.unloadable.set(false);
        this.item_capacity.set(1);
        this.no_update_disabled.set(true);
        this.configurable.set(true);
        this.save_config.set(true);
        this.rotate.set(true);
        this.clear_on_double_tap.set(true);
        this.under_bullets.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.env_enabled.set(crate::world::meta::env::Env::space | crate::world::meta::env::Env::terrestrial | crate::world::meta::env::Env::underwater);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this.config(ConfigKind::Item, |tile, value| {
            if let JObj::Content(c) = value {
                DuctRouterBuild::of(&**tile).sort_item.set(c.find_class::<Item>());
            }
        });
        this.config_clear(|tile| DuctRouterBuild::of(&**tile).sort_item.set(None));
        this
    }

    /// `DuctRouter(String name)`
    pub fn new(name: &str) -> &'static DuctRouter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `DuctRouter.DuctRouterBuild`
pub struct DuctRouterBuild {
    pub building: Building,
    /// the outer block (`DuctRouter.this`)
    pub outer: &'static DuctRouter,
    pub sort_item: Cell<Option<&'static Item>>,
    pub progress: Cell<f32>,
    pub current: Cell<Option<&'static Item>>,
}

impl std::ops::Deref for DuctRouterBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(DuctRouterBuild, building, DuctRouterBuild::VT);

impl DuctRouterBuild {
    pub const VT: BuildingVt = BuildingVt {
        configured: |this, player, value| {
            (Building::VT.configured)(this, player, value);

            if !crate::vars::Vars::headless() {
                this.recache();
                crate::vars::Vars::renderer().minimap.update_tile(&this.tile());
            }
        },
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        update_tile: Self::update_tile,
        accept_item: Self::accept_item,
        remove_stack: Self::remove_stack,
        handle_stack: Self::handle_stack,
        handle_item: Self::handle_item,
        config: Self::config,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "DuctRouterBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        match me.sort_item.get() {
            Some(item) => {
                Draw::color_c(&item.color.get());
                Draw::rect_name("center", this.x(), this.y());
                Draw::color();
            }
            None => Draw::rect_rot(&me.outer.top_region.borrow(), this.x(), this.y(), this.rotdeg()),
        }
    }

    /// The fields of a new `DuctRouterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DuctRouterBuild {
        let c: &'static dyn ContentT = outer;
        DuctRouterBuild {
            building: Building::new_part(),
            outer: c.find_class::<DuctRouter>().expect("ClassCastException: not a DuctRouter"),
            sort_item: Cell::new(None),
            progress: Cell::new(0.0),
            current: Cell::new(None),
        }
    }

    /// `new DuctRouterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DuctRouterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DuctRouterBuild {
        this.find_class::<DuctRouterBuild>().expect("ClassCastException: not a DuctRouterBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let speed = me.outer.speed.get();
        me.progress.set(me.progress.get() + this.edelta() / speed * 2.0);

        if let Some(cur) = me.current.get() {
            if me.progress.get() >= (1.0 - 1.0 / speed) {
                if let (Some(target), Some(me_rc)) = (me.target(this), this.rc_buildingc()) {
                    target.handle_item(&me_rc, cur);
                    this.items().as_mut().expect("NullPointerException: items").remove(cur, 1);
                    me.current.set(None);
                    me.progress.set(me.progress.get() % (1.0 - 1.0 / speed));
                }
            }
        } else {
            me.progress.set(0.0);
        }

        if me.current.get().is_none() && this.items().as_ref().is_some_and(|i| i.total() > 0) {
            me.current.set(this.items().as_ref().and_then(|i| i.first()));
        }
    }

    /// `target()`
    pub fn target(&self, this: &dyn Buildingc) -> Option<Rc<dyn Buildingc>> {
        let current = self.current.get()?;
        let dump = this.cdump();
        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        let size = proximity.len() as i32;
        let me_rc = this.rc_buildingc()?;
        for i in 0..size {
            let other = proximity[((i + dump) % size) as usize].clone();
            let rel = this.relative_to_build(&*other) as i32;
            let sort_blocked = self.sort_item.get().is_some_and(|s| std::ptr::eq(current, s) != (rel == this.rotation()));
            if !sort_blocked && rel != (this.rotation() + 2) % 4 && std::ptr::eq(other.team(), this.team()) && other.accept_item(&me_rc, current) {
                this.increment_dump(size);
                return Some(other);
            }
            this.increment_dump(size);
        }
        None
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        let tile = this.tile();
        Self::of(this).current.get().is_none()
            && this.items().as_ref().is_some_and(|i| i.total() == 0)
            && Edges::get_facing_edge(&source.tile(), &tile).relative_to_tile(&tile) as i32 == this.rotation()
    }

    /// `removeStack(Item item, int amount)`
    pub fn remove_stack(this: &dyn Buildingc, item: &'static Item, amount: i32) -> i32 {
        let removed = (Building::VT.remove_stack)(this, item, amount);
        let me = Self::of(this);
        if me.current.get().is_some_and(|c| std::ptr::eq(c, item)) {
            me.current.set(None);
        }
        removed
    }

    /// `handleStack(Item item, int amount, Teamc source)`
    pub fn handle_stack(this: &dyn Buildingc, item: &'static Item, amount: i32, source: Option<&dyn Teamc>) {
        (Building::VT.handle_stack)(this, item, amount, source);
        Self::of(this).current.set(Some(item));
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, item: &'static Item) {
        let me = Self::of(this);
        me.current.set(Some(item));
        me.progress.set(-1.0);
        this.items().as_mut().expect("NullPointerException: items").add(item, 1);
        this.no_sleep();
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        Self::of(this).sort_item.get().map(|i| JObj::Content(i as &'static dyn ContentT))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.s(Self::of(this).sort_item.get().map_or(-1, |i| i.id.get() as i32));
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            Self::of(this).sort_item.set(Vars::content().item(read.s() as i32));
        }
    }
}

#[allow(unused_variables)]
impl DuctRouter {

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<DuctRouter>().expect("ClassCastException: not a DuctRouter");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&this_.top_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
    }

}

#[allow(unused_variables)]
impl DuctRouter {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<DuctRouter>().expect("ClassCastException: not a DuctRouter");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::itemsMoved(), 60.0 / a.speed.get() * a.item_capacity.get() as f32, StatUnit::itemsSecond());
    }

}

impl DuctRouterBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        crate::world::blocks::item_selection::ItemSelection::build_items(
            this.block().this(),
            table,
            this,
            std::rc::Rc::new(move || weak.as_ref().and_then(|w| w.upgrade()).and_then(|b| Self::of(&*b).sort_item.get())),
            5, 4,
        );
    }
}

#[allow(unused_variables, unused_imports)]
impl DuctRouterBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (crate::gen_::building::Building::VT.draw_select)(this);
        this.draw_item_selection(me.sort_item.get().map(|i| i.unlockable_part()));
    }
}
