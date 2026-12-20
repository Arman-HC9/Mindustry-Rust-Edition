// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/ItemIncinerator.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::Mathf;
use crate::type_::item::Item;
use crate::world::meta::block_status::BlockStatus;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `ItemIncinerator`
#[mindustry_attrs::loads]
pub struct ItemIncinerator {
    pub block: Block,
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub effect_chance: Cell<f32>,
    #[load("@-liquid")]
    pub liquid_region: RefCell<TextureRegion>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for ItemIncinerator {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(ItemIncinerator, block, ItemIncinerator::VT, unlockable);
crate::impl_block!(ItemIncinerator, ItemIncinerator::BVT);

impl ItemIncinerator {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.production.ItemIncinerator", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ItemIncineratorBuild::create), icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<TextureRegion> {
        let c: &dyn ContentT = this;
        let b = c.find_class::<ItemIncinerator>().expect("ClassCastException: not a ItemIncinerator");
        vec![this.block().region.borrow().clone(), b.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `ItemIncinerator(String name)`.
    pub fn new_part(name: &str) -> ItemIncinerator {
        let this = ItemIncinerator {
            block: Block::new_part(name),
            effect: Cell::new(crate::content::fx::Fx::incinerate_slag().this()),
            effect_chance: Cell::new(0.2),
            liquid_region: RefCell::new(Default::default()),
            top_region: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this.solid.set(true);
        this
    }

    /// `ItemIncinerator(String name)`
    pub fn new(name: &str) -> &'static ItemIncinerator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `ItemIncinerator.ItemIncineratorBuild`
pub struct ItemIncineratorBuild {
    pub building: Building,
    /// the outer block (`ItemIncinerator.this`)
    pub outer: &'static ItemIncinerator,
}

impl std::ops::Deref for ItemIncineratorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ItemIncineratorBuild, building, ItemIncineratorBuild::VT);

impl ItemIncineratorBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: |_| {},
        draw: Self::draw,
        status: |this| if !this.enabled() { BlockStatus::logicDisable } else if this.efficiency() > 0.0 { BlockStatus::active } else { BlockStatus::noInput },
        handle_item: Self::handle_item,
        accept_item: |this, _source, _item| this.efficiency() > 0.0,
        simple_class_name: |_| "ItemIncineratorBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `ItemIncineratorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ItemIncineratorBuild {
        let c: &'static dyn ContentT = outer;
        ItemIncineratorBuild {
            building: Building::new_part(),
            outer: c.find_class::<ItemIncinerator>().expect("ClassCastException: not a ItemIncinerator"),
        }
    }

    /// `new ItemIncineratorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ItemIncineratorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ItemIncineratorBuild {
        this.find_class::<ItemIncineratorBuild>().expect("ClassCastException: not a ItemIncineratorBuild")
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use arc_core::graphics::g2d::draw::Draw;
        let o = Self::of(this).outer;
        (Building::VT.draw)(this);

        if o.liquid_region.borrow().found() {
            let liquids = this.liquids();
            let liquids = liquids.as_ref().expect("NullPointerException: liquids");
            crate::graphics::drawf::Drawf::liquid(&o.liquid_region.borrow(), this.x(), this.y(), liquids.current_amount() / this.block().liquid_capacity.get(), liquids.current().color.get());
        }
        if o.top_region.borrow().found() {
            Draw::rect_region(&o.top_region.borrow(), this.x(), this.y());
        }
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, _item: &'static Item) {
        let o = Self::of(this).outer;
        if Mathf::chance(o.effect_chance.get() as f64) {
            o.effect.get().at(this.x(), this.y());
        }
    }
}
