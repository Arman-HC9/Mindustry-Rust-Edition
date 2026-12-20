// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/UnitCargoUnloadPoint.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use std::rc::Rc;

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::time::Time;

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, Teamc};
use crate::io::type_io::JObj;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt, ConfigKind};

/// `UnitCargoUnloadPoint`
#[mindustry_attrs::loads]
pub struct UnitCargoUnloadPoint {
    pub block: Block,
    /// If a block is full for this amount of time, it will not be flown to anymore.
    pub stale_time_duration: Cell<f32>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for UnitCargoUnloadPoint {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(UnitCargoUnloadPoint, block, UnitCargoUnloadPoint::VT, unlockable);
crate::impl_block!(UnitCargoUnloadPoint, UnitCargoUnloadPoint::BVT);

impl UnitCargoUnloadPoint {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.units.UnitCargoUnloadPoint", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(UnitCargoUnloadPointBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `UnitCargoUnloadPoint(String name)`.
    pub fn new_part(name: &str) -> UnitCargoUnloadPoint {
        let this = UnitCargoUnloadPoint {
            block: Block::new_part(name),
            stale_time_duration: Cell::new(60.0 * 6.0),
            top_region: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.has_items.set(true);
        this.configurable.set(true);
        this.save_config.set(true);
        this.clear_on_double_tap.set(true);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::unitCargoUnloadPoint]);
        this.config(ConfigKind::Item, |tile, value| {
            if let JObj::Content(c) = value {
                if let Some(item) = c.find_class::<Item>() {
                    UnitCargoUnloadPointBuild::of(&**tile).item.set(Some(item));
                }
            }
        });
        this.config_clear(|tile| UnitCargoUnloadPointBuild::of(&**tile).item.set(None));
        this
    }

    /// `UnitCargoUnloadPoint(String name)`
    pub fn new(name: &str) -> &'static UnitCargoUnloadPoint {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `UnitCargoUnloadPoint.UnitCargoUnloadPointBuild`
pub struct UnitCargoUnloadPointBuild {
    pub building: Building,
    /// the outer block (`UnitCargoUnloadPoint.this`)
    pub outer: &'static UnitCargoUnloadPoint,
    pub item: Cell<Option<&'static Item>>,
    pub stale_timer: Cell<f32>,
    pub stale: Cell<bool>,
}

impl std::ops::Deref for UnitCargoUnloadPointBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(UnitCargoUnloadPointBuild, building, UnitCargoUnloadPointBuild::VT);

impl UnitCargoUnloadPointBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        update_tile: Self::update_tile,
        accept_stack: Self::accept_stack,
        config: |this| Self::of(this).item.get().map(|i| JObj::Content(i as &'static dyn ContentT)),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "UnitCargoUnloadPointBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        (Building::VT.draw)(this);

        if let Some(item) = me.item.get() {
            Draw::color_c(&item.color.get());
            Draw::rect_region(&me.outer.top_region.borrow(), this.x(), this.y());
            Draw::color();
        }
    }

    /// The fields of a new `UnitCargoUnloadPointBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> UnitCargoUnloadPointBuild {
        let c: &'static dyn ContentT = outer;
        UnitCargoUnloadPointBuild {
            building: Building::new_part(),
            outer: c.find_class::<UnitCargoUnloadPoint>().expect("ClassCastException: not a UnitCargoUnloadPoint"),
            item: Cell::new(None),
            stale_timer: Cell::new(0.0),
            stale: Cell::new(false),
        }
    }

    /// `new UnitCargoUnloadPointBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(UnitCargoUnloadPointBuild)build`
    pub fn of(this: &dyn Buildingc) -> &UnitCargoUnloadPointBuild {
        this.find_class::<UnitCargoUnloadPointBuild>().expect("ClassCastException: not a UnitCargoUnloadPointBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (Building::VT.update_tile)(this);
        let me = Self::of(this);
        let total = this.items().as_ref().unwrap().total();
        let cap = this.block().item_capacity.get();

        if total < cap {
            me.stale_timer.set(0.0);
            me.stale.set(false);
        }

        if this.dump_accumulate() {
            me.stale_timer.set(0.0);
            me.stale.set(false);
        } else if total >= cap && {
            me.stale_timer.set(me.stale_timer.get() + Time::get().delta);
            me.stale_timer.get() >= me.outer.stale_time_duration.get()
        } {
            me.stale.set(true);
        }
    }

    /// `acceptStack(Item item, int amount, Teamc source)`
    pub fn accept_stack(this: &dyn Buildingc, _item: &'static Item, amount: i32, _source: Option<&dyn Teamc>) -> i32 {
        (this.block().item_capacity.get() - this.items().as_ref().unwrap().total()).min(amount)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.s(me.item.get().map_or(-1, |i| i.id.get() as i32));
        write.bool(me.stale.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.item.set(Vars::content().item(read.s() as i32));
        me.stale.set(read.bool());
    }
}

impl UnitCargoUnloadPointBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        crate::world::blocks::item_selection::ItemSelection::build_items(
            this.block().this(),
            table,
            this,
            std::rc::Rc::new(move || weak.as_ref().and_then(|w| w.upgrade()).and_then(|b| Self::of(&*b).item.get())),
            5, 4,
        );
    }
}

#[allow(unused_variables, unused_imports)]
impl UnitCargoUnloadPointBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (crate::gen_::building::Building::VT.draw_select)(this);
        this.draw_item_selection(me.item.get().map(|i| i.unlockable_part()));
    }
}
