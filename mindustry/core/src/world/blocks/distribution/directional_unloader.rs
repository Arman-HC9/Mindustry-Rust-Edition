// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/DirectionalUnloader.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::io::type_io::JObj;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::storage::core_block::CoreBuild;
use crate::world::blocks::storage::storage_block::StorageBuild;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `DirectionalUnloader`
#[mindustry_attrs::loads]
pub struct DirectionalUnloader {
    pub block: Block,
    #[load("@-center", fallback = "unloader-center")]
    pub center_region: RefCell<TextureRegion>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    #[load("@-arrow")]
    pub arrow_region: RefCell<TextureRegion>,
    pub speed: Cell<f32>,
    pub allow_core_unload: Cell<bool>,
}

impl std::ops::Deref for DirectionalUnloader {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(DirectionalUnloader, block, DirectionalUnloader::VT, unlockable);
crate::impl_block!(DirectionalUnloader, DirectionalUnloader::BVT);

impl DirectionalUnloader {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.DirectionalUnloader", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::draw_plan_region_vt,
        draw_plan_config: Self::draw_plan_config_vt,
 build_type: Some(DirectionalUnloaderBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `DirectionalUnloader(String name)`.
    pub fn new_part(name: &str) -> DirectionalUnloader {
        let this = DirectionalUnloader {
            block: Block::new_part(name),
            center_region: RefCell::new(Default::default()),
            top_region: RefCell::new(Default::default()),
            arrow_region: RefCell::new(Default::default()),
            speed: Cell::new(1.0),
            allow_core_unload: Cell::new(false),
        };
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.update.set(true);
        this.solid.set(true);
        this.has_items.set(true);
        this.configurable.set(true);
        this.save_config.set(true);
        this.rotate.set(true);
        this.item_capacity.set(0);
        this.no_update_disabled.set(true);
        this.unloadable.set(false);
        this.is_duct.set(true);
        this.env_disabled.set(crate::world::meta::env::Env::none);
        this.clear_on_double_tap.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this.config(ConfigKind::Item, |tile, value| {
            if let JObj::Content(c) = value {
                DirectionalUnloaderBuild::of(&**tile).unload_item.set(c.find_class::<Item>());
                tile.recache();
            }
        });
        this.config_clear(|tile| {
            DirectionalUnloaderBuild::of(&**tile).unload_item.set(None);
            tile.recache();
        });
        this
    }

    /// `DirectionalUnloader(String name)`
    pub fn new(name: &str) -> &'static DirectionalUnloader {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `DirectionalUnloader.DirectionalUnloaderBuild`
pub struct DirectionalUnloaderBuild {
    pub building: Building,
    /// the outer block (`DirectionalUnloader.this`)
    pub outer: &'static DirectionalUnloader,
    pub unload_timer: Cell<f32>,
    pub unload_item: Cell<Option<&'static Item>>,
    pub offset: Cell<i32>,
}

impl std::ops::Deref for DirectionalUnloaderBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(DirectionalUnloaderBuild, building, DirectionalUnloaderBuild::VT);

impl DirectionalUnloaderBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        update_tile: Self::update_tile,
        config: Self::config,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "DirectionalUnloaderBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());

        Draw::rect_rot(&o.top_region.borrow(), this.x(), this.y(), this.rotdeg());

        match me.unload_item.get() {
            Some(item) => {
                Draw::color_c(&item.color.get());
                Draw::rect_region(&o.center_region.borrow(), this.x(), this.y());
                Draw::color();
            }
            None => Draw::rect_rot(&o.arrow_region.borrow(), this.x(), this.y(), this.rotdeg()),
        }
    }

    /// The fields of a new `DirectionalUnloaderBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DirectionalUnloaderBuild {
        let c: &'static dyn ContentT = outer;
        DirectionalUnloaderBuild {
            building: Building::new_part(),
            outer: c.find_class::<DirectionalUnloader>().expect("ClassCastException: not a DirectionalUnloader"),
            unload_timer: Cell::new(0.0),
            unload_item: Cell::new(None),
            offset: Cell::new(0),
        }
    }

    /// `new DirectionalUnloaderBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DirectionalUnloaderBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DirectionalUnloaderBuild {
        this.find_class::<DirectionalUnloaderBuild>().expect("ClassCastException: not a DirectionalUnloaderBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let speed = me.outer.speed.get();
        me.unload_timer.set(me.unload_timer.get() + this.edelta());
        if me.unload_timer.get() >= speed {
            let front = this.front();
            let back = this.back();
            let Some(me_rc) = this.rc_buildingc() else { return };

            if let (Some(front), Some(back)) = (&front, &back) {
                let back_is_core = back.find_class::<CoreBuild>().is_some() || back.find_class::<StorageBuild>().is_some_and(|sb| sb.linked_core.borrow().is_some());
                if back.items().is_some()
                    && std::ptr::eq(front.team(), this.team())
                    && std::ptr::eq(back.team(), this.team())
                    && back.can_unload()
                    && (me.outer.allow_core_unload.get() || !back_is_core)
                {
                    if me.unload_item.get().is_none() {
                        let itemc = Vars::content().items_size();
                        for i in 0..itemc {
                            let item = Vars::content().item((i + me.offset.get()) % itemc).expect("NullPointerException: item");
                            if back.items().as_ref().unwrap().has(item) && front.accept_item(&me_rc, item) {
                                front.handle_item(&me_rc, item);
                                back.items().as_mut().unwrap().remove(item, 1);
                                back.item_taken(item);
                                me.offset.set(item.id.get() as i32 + 1);
                                break;
                            }
                        }
                    } else {
                        let item = me.unload_item.get().unwrap();
                        if back.items().as_ref().unwrap().has(item) && front.accept_item(&me_rc, item) {
                            front.handle_item(&me_rc, item);
                            back.items().as_mut().unwrap().remove(item, 1);
                            back.item_taken(item);
                        }
                    }
                }
            }

            me.unload_timer.set(me.unload_timer.get() % speed);
        }
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        Self::of(this).unload_item.get().map(|i| JObj::Content(i as &'static dyn ContentT))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.s(me.unload_item.get().map_or(-1, |i| i.id.get() as i32));
        write.s(me.offset.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        let id = read.s() as i32;
        me.unload_item.set(if id == -1 { None } else { Vars::content().item(id) });
        me.offset.set(read.s() as i32);
    }
}

#[allow(unused_variables)]
impl DirectionalUnloader {

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<DirectionalUnloader>().expect("ClassCastException: not a DirectionalUnloader");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&this_.top_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        this.block().draw_plan_config(plan, list);
    }

    fn draw_plan_config_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        this.block().draw_plan_config_center(plan, plan.config.borrow().as_ref(), "duct-unloader-center");
    }

}

#[allow(unused_variables)]
impl DirectionalUnloader {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<DirectionalUnloader>().expect("ClassCastException: not a DirectionalUnloader");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::speed(), 60.0 / a.speed.get(), StatUnit::itemsSecond());
    }

}

impl DirectionalUnloader {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        this.block().remove_bar("items");
    }
}

impl DirectionalUnloaderBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        crate::world::blocks::item_selection::ItemSelection::build_items(
            this.block().this(),
            table,
            this,
            std::rc::Rc::new(move || weak.as_ref().and_then(|w| w.upgrade()).and_then(|b| Self::of(&*b).unload_item.get())),
            5, 4,
        );
    }
}

#[allow(unused_variables, unused_imports)]
impl DirectionalUnloaderBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (crate::gen_::building::Building::VT.draw_select)(this);
        this.draw_item_selection(me.unload_item.get().map(|i| i.unlockable_part()));
    }
}

impl DirectionalUnloader {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<DirectionalUnloader>().expect("DirectionalUnloader");
        vec![a.region.borrow().clone(), a.top_region.borrow().clone(), a.arrow_region.borrow().clone()]
    }
}
