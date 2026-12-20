// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/Sorter.java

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
use arc_core::math::mathf::Mathf;
use crate::type_::item::Item;
use crate::io::type_io::JObj;
use crate::world::block::ConfigKind;
use crate::vars::Vars;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Sorter`
#[mindustry_attrs::loads]
pub struct Sorter {
    pub block: Block,
    #[load("@-cross", fallback = "cross-full")]
    pub cross: RefCell<TextureRegion>,
    pub invert: Cell<bool>,
}

impl std::ops::Deref for Sorter {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Sorter, block, Sorter::VT, unlockable);
crate::impl_block!(Sorter, Sorter::BVT);

impl Sorter {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.distribution.Sorter", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        minimap_color: |_, tile| match tile.build() {
            Some(b) => SorterBuild::of(&*b).sort_item.get().map_or(0, |i| i.color.get().rgba()),
            None => 0,
        },
        draw_plan_config: Self::draw_plan_config_vt,
 build_type: Some(SorterBuild::create), outputs_items: |_| true, icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let _b = c.find_class::<Sorter>().expect("ClassCastException: not a Sorter");
        vec![arc_core::core::Core::atlas().find("source-bottom"), this.block().region.borrow().clone()]
    }

    /// The fields and the constructor body of `Sorter(String name)`.
    pub fn new_part(name: &str) -> Sorter {
        let this = Sorter {
            block: Block::new_part(name),
            cross: RefCell::new(Default::default()),
            invert: Cell::new(false),
        };
        this.update.set(false);
        this.destructible.set(true);
        this.under_bullets.set(true);
        this.instant_transfer.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.configurable.set(true);
        this.unloadable.set(false);
        this.save_config.set(true);
        this.clear_on_double_tap.set(true);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this.config(ConfigKind::Item, |tile, value| {
            if let JObj::Content(c) = value {
                SorterBuild::of(&**tile).sort_item.set(c.find_class::<Item>());
            }
        });
        this.config_clear(|tile| SorterBuild::of(&**tile).sort_item.set(None));
        this
    }

    /// `Sorter(String name)`
    pub fn new(name: &str) -> &'static Sorter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Sorter.SorterBuild`
pub struct SorterBuild {
    pub building: Building,
    /// the outer block (`Sorter.this`)
    pub outer: &'static Sorter,
    pub sort_item: Cell<Option<&'static Item>>,
}

impl std::ops::Deref for SorterBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(SorterBuild, building, SorterBuild::VT);

impl SorterBuild {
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
        accept_item: Self::accept_item,
        handle_item: Self::handle_item,
        config: Self::config,
        version: |_| 2,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "SorterBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        match me.sort_item.get() {
            None => Draw::rect_region(&me.outer.cross.borrow(), this.x(), this.y()),
            Some(item) => {
                Draw::color_c(&item.color.get());
                Fill::square(this.x(), this.y(), Vars::tilesize as f32 / 2.0 - 0.00001);
                Draw::color();
            }
        }

        (Building::VT.draw)(this);
    }

    /// The fields of a new `SorterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> SorterBuild {
        let c: &'static dyn ContentT = outer;
        SorterBuild {
            building: Building::new_part(),
            outer: c.find_class::<Sorter>().expect("ClassCastException: not a Sorter"),
            sort_item: Cell::new(None),
        }
    }

    /// `new SorterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(SorterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &SorterBuild {
        this.find_class::<SorterBuild>().expect("ClassCastException: not a SorterBuild")
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let to = Self::get_tile_target(this, item, source, false);
        let Some(me) = this.rc_buildingc() else { return false };
        to.is_some_and(|to| to.accept_item(&me, item) && std::ptr::eq(to.team(), this.team()))
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        if let (Some(t), Some(me)) = (Self::get_tile_target(this, item, source, true), this.rc_buildingc()) {
            t.handle_item(&me, item);
        }
    }

    /// `isSame(Building other)`
    pub fn is_same(other: Option<&Rc<dyn Buildingc>>) -> bool {
        other.is_some_and(|o| o.block().instant_transfer.get())
    }

    /// `getTileTarget(Item item, Building source, boolean flip)`
    pub fn get_tile_target(this: &dyn Buildingc, item: &'static Item, source: &Rc<dyn Buildingc>, flip: bool) -> Option<Rc<dyn Buildingc>> {
        let me = Self::of(this);
        let t = this.tile();
        let dir = source.relative_to(t.x.get() as i32, t.y.get() as i32) as i32;
        if dir == -1 {
            return None;
        }
        let owner = this.rc_buildingc()?;
        let to;

        let same_item = me.sort_item.get().is_some_and(|s| std::ptr::eq(s, item));
        if (same_item != me.outer.invert.get()) == this.enabled() {
            // prevent 3-chains of sorters/gates
            if Self::is_same(Some(source)) && Self::is_same(this.nearby(dir).as_ref()) {
                return None;
            }
            to = this.nearby(dir);
        } else {
            let a = this.nearby(Mathf::mod_int(dir - 1, 4));
            let b = this.nearby(Mathf::mod_int(dir + 1, 4));
            let ac = a.as_ref().is_some_and(|a| !(a.block().instant_transfer.get() && source.block().instant_transfer.get()) && a.accept_item(&owner, item));
            let bc = b.as_ref().is_some_and(|b| !(b.block().instant_transfer.get() && source.block().instant_transfer.get()) && b.accept_item(&owner, item));

            if ac && !bc {
                to = a;
            } else if bc && !ac {
                to = b;
            } else if !bc {
                return None;
            } else {
                to = if (this.rotation() & (1 << dir)) == 0 { a } else { b };
                if flip {
                    this.set_rotation(this.rotation() ^ (1 << dir));
                }
            }
        }

        to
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
        Self::of(this).sort_item.set(Vars::content().item(read.s() as i32));
        if revision == 1 {
            crate::world::directional_item_buffer::DirectionalItemBuffer::new(20).read(read);
        }
    }
}

#[allow(unused_variables)]
impl Sorter {

    fn draw_plan_config_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        this.block().draw_plan_config_center_cross(plan, plan.config.borrow().as_ref(), "center", true);
    }

}

impl SorterBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        crate::world::blocks::item_selection::ItemSelection::build_items(
            this.block().this(),
            table,
            this,
            std::rc::Rc::new(move || weak.as_ref().and_then(|w| w.upgrade()).and_then(|b| Self::of(&*b).sort_item.get())),
            this.block().selection_rows.get(), this.block().selection_columns.get(),
        );
    }
}

#[allow(unused_variables, unused_imports)]
impl SorterBuild {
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
