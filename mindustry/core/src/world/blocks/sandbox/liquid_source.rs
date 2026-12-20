// port of: Mindustry-160.8/core/src/mindustry/world/blocks/sandbox/LiquidSource.java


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
use crate::world::block::ConfigKind;
use std::cell::{Cell, RefCell};
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `LiquidSource`
#[mindustry_attrs::loads]
pub struct LiquidSource {
    pub block: Block,
    #[load("cross")]
    pub cross_region: RefCell<TextureRegion>,
    #[load("source-bottom")]
    pub bottom_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for LiquidSource {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LiquidSource, block, LiquidSource::VT, unlockable);
crate::impl_block!(LiquidSource, LiquidSource::BVT);

impl LiquidSource {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.sandbox.LiquidSource", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,

        draw_plan_config: Self::dpc,
 build_type: Some(LiquidSourceBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `LiquidSource(String name)`.
    pub fn new_part(name: &str) -> LiquidSource {
        let this = LiquidSource {
            block: Block::new_part(name),
            cross_region: RefCell::new(Default::default()),
            bottom_region: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.has_liquids.set(true);
        this.liquid_capacity.set(10000.0);
        this.configurable.set(true);
        this.outputs_liquid.set(true);
        this.save_config.set(true);
        this.no_update_disabled.set(true);
        this.display_flow.set(false);
        this.group.set(crate::world::meta::block_group::BlockGroup::liquids);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.clear_on_double_tap.set(true);
        this.config(ConfigKind::Liquid, |tile, value| {
            if let JObj::Content(c) = value {
                if let Some(l) = Vars::content().liquid(c.id.get() as i32) {
                    LiquidSourceBuild::of(&**tile).source.set(if l.removed.get() { None } else { Some(l) });
                }
            }
        });
        this.config_clear(|tile| LiquidSourceBuild::of(&**tile).source.set(None));
        this
    }

    /// `LiquidSource(String name)`
    pub fn new(name: &str) -> &'static LiquidSource {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LiquidSource.LiquidSourceBuild`
pub struct LiquidSourceBuild {
    pub building: Building,
    /// the outer block (`LiquidSource.this`)
    pub outer: &'static LiquidSource,
    pub source: Cell<Option<&'static dyn LiquidT>>,
}

impl std::ops::Deref for LiquidSourceBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LiquidSourceBuild, building, LiquidSourceBuild::VT);

impl LiquidSourceBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        update_tile: Self::update_tile,
        config: |this| Self::of(this).source.get().map(|l| JObj::Content(l as &'static dyn ContentT)),
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "LiquidSourceBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        (Building::VT.draw)(this);

        Draw::rect_region(&o.bottom_region.borrow(), this.x(), this.y());

        match me.source.get() {
            None => Draw::rect_region(&o.cross_region.borrow(), this.x(), this.y()),
            Some(source) => crate::world::blocks::liquid::liquid_block::LiquidBlock::draw_tiled_frames(this.block().size.get(), this.x(), this.y(), 0.0, source, 1.0),
        }

        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `LiquidSourceBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LiquidSourceBuild {
        let c: &'static dyn ContentT = outer;
        LiquidSourceBuild {
            building: Building::new_part(),
            outer: c.find_class::<LiquidSource>().expect("ClassCastException: not a LiquidSource"),
            source: Cell::new(None),
        }
    }

    /// `new LiquidSourceBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LiquidSourceBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LiquidSourceBuild {
        this.find_class::<LiquidSourceBuild>().expect("ClassCastException: not a LiquidSourceBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        match Self::of(this).source.get() {
            None => this.liquids().as_mut().unwrap().clear(),
            Some(source) => {
                this.liquids().as_mut().unwrap().set(source, this.block().liquid_capacity.get());
                this.dump_liquid(source);
            }
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.s(Self::of(this).source.get().map_or(-1, |l| l.id.get() as i32));
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let id = if revision == 1 { read.s() as i32 } else { read.b() as i32 };
        Self::of(this).source.set(if id == -1 { None } else { Vars::content().liquid(id) });
    }
}

#[allow(unused_variables)]
impl LiquidSource {

    fn dpc(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        this.block().draw_plan_config_center_cross(plan, plan.config.borrow().as_ref(), "center", true);
    }

}

#[allow(unused_variables)]
impl LiquidSource {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<LiquidSource>().expect("ClassCastException: not a LiquidSource");
        this.block().remove_bar("liquid");
    }

}

impl LiquidSourceBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        crate::world::blocks::item_selection::ItemSelection::build_liquids(
            this.block().this(),
            table,
            this,
            std::rc::Rc::new(move || weak.as_ref().and_then(|w| w.upgrade()).and_then(|b| Self::of(&*b).source.get())),
            this.block().selection_rows.get(), this.block().selection_columns.get(),
        );
    }
}

#[allow(unused_variables, unused_imports)]
impl LiquidSourceBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (crate::gen_::building::Building::VT.draw_select)(this);
        this.draw_item_selection(me.source.get().map(|l| l.unlockable_part()));
    }
}

impl LiquidSource {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<LiquidSource>().expect("LiquidSource");
        vec![a.bottom_region.borrow().clone(), a.region.borrow().clone()]
    }
}
