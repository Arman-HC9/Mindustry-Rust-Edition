// port of: Mindustry-160.8/core/src/mindustry/world/blocks/sandbox/ItemSource.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::io::type_io::JObj;
use crate::world::block::ConfigKind;
use crate::type_::item::Item;
use crate::vars::Vars;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `ItemSource`
pub struct ItemSource {
    pub block: Block,
    pub items_per_second: Cell<i32>,
}

impl std::ops::Deref for ItemSource {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(ItemSource, block, ItemSource::VT, unlockable);
crate::impl_block!(ItemSource, ItemSource::BVT);

impl ItemSource {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.sandbox.ItemSource", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,

        draw_plan_config: Self::dpc,
 build_type: Some(ItemSourceBuild::create), outputs_items: |_| true, ..Block::BVT };

    /// The fields and the constructor body of `ItemSource(String name)`.
    pub fn new_part(name: &str) -> ItemSource {
        let this = ItemSource {
            block: Block::new_part(name),
            items_per_second: Cell::new(100),
        };
        this.has_items.set(true);
        this.update.set(true);
        this.solid.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.configurable.set(true);
        this.save_config.set(true);
        this.no_update_disabled.set(true);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.clear_on_double_tap.set(true);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this.config(ConfigKind::Item, |tile, value| {
            if let JObj::Content(c) = value {
                if let Some(item) = c.find_class::<crate::type_::item::Item>() {
                    ItemSourceBuild::of(&**tile).output_item.set(if item.removed.get() { None } else { Some(item) });
                }
            }
        });
        this.config_clear(|tile| ItemSourceBuild::of(&**tile).output_item.set(None));
        this
    }

    /// `ItemSource(String name)`
    pub fn new(name: &str) -> &'static ItemSource {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `ItemSource.ItemSourceBuild`
pub struct ItemSourceBuild {
    pub building: Building,
    /// the outer block (`ItemSource.this`)
    pub outer: &'static ItemSource,
    pub counter: Cell<f32>,
    pub output_item: Cell<Option<&'static Item>>,
}

impl std::ops::Deref for ItemSourceBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ItemSourceBuild, building, ItemSourceBuild::VT);

impl ItemSourceBuild {
    pub const VT: BuildingVt = BuildingVt {
        configured: |this, player, value| {
            (Building::VT.configured)(this, player, value);

            if !crate::vars::Vars::headless() {
                this.recache();
            }
        },
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        update_tile: Self::update_tile,
        accept_item: |_, _, _| false,
        config: |this| Self::of(this).output_item.get().map(|i| JObj::Content(i as &'static dyn ContentT)),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ItemSourceBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        match me.output_item.get() {
            None => Draw::rect_name("cross-full", this.x(), this.y()),
            Some(item) => {
                Draw::color_c(&item.color.get());
                Fill::square(this.x(), this.y(), Vars::tilesize as f32 / 2.0 - 0.00001);
                Draw::color();
            }
        }

        (Building::VT.draw)(this);
    }

    /// The fields of a new `ItemSourceBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ItemSourceBuild {
        let c: &'static dyn ContentT = outer;
        ItemSourceBuild {
            building: Building::new_part(),
            outer: c.find_class::<ItemSource>().expect("ClassCastException: not a ItemSource"),
            counter: Cell::new(0.0),
            output_item: Cell::new(None),
        }
    }

    /// `new ItemSourceBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ItemSourceBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ItemSourceBuild {
        this.find_class::<ItemSourceBuild>().expect("ClassCastException: not a ItemSourceBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let Some(output) = me.output_item.get() else { return };
        me.counter.set(me.counter.get() + this.edelta());
        let limit = 60.0 / me.outer.items_per_second.get() as f32;

        while me.counter.get() >= limit {
            this.items().as_mut().unwrap().set(output, 1);
            this.dump_item(Some(output));
            this.produced_one(output);
            this.items().as_mut().unwrap().set(output, 0);
            me.counter.set(me.counter.get() - limit);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.s(Self::of(this).output_item.get().map_or(-1, |i| i.id.get() as i32));
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        Self::of(this).output_item.set(Vars::content().item(read.s() as i32));
    }
}

#[allow(unused_variables)]
impl ItemSource {

    fn dpc(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        this.block().draw_plan_config_center_cross(plan, plan.config.borrow().as_ref(), "center", true);
    }

}

#[allow(unused_variables)]
impl ItemSource {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ItemSource>().expect("ClassCastException: not a ItemSource");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::output(), a.items_per_second.get(), StatUnit::itemsSecond());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<ItemSource>().expect("ClassCastException: not a ItemSource");
        this.block().remove_bar("items");
    }

}

impl ItemSourceBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        crate::world::blocks::item_selection::ItemSelection::build_items(
            this.block().this(),
            table,
            this,
            std::rc::Rc::new(move || weak.as_ref().and_then(|w| w.upgrade()).and_then(|b| Self::of(&*b).output_item.get())),
            this.block().selection_rows.get(), this.block().selection_columns.get(),
        );
    }
}

#[allow(unused_variables, unused_imports)]
impl ItemSourceBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (crate::gen_::building::Building::VT.draw_select)(this);
        this.draw_item_selection(me.output_item.get().map(|i| i.unlockable_part()));
    }
}

impl ItemSource {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<ItemSource>().expect("ItemSource");
        vec![arc_core::core::Core::atlas().find("source-bottom"), a.region.borrow().clone()]
    }
}
