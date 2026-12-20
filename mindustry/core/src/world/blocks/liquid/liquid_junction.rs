// port of: Mindustry-160.8/core/src/mindustry/world/blocks/liquid/LiquidJunction.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::type_::liquid::LiquidT;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::liquid::liquid_block::LiquidBlock;

/// `LiquidJunction`
pub struct LiquidJunction {
    pub liquid_block: LiquidBlock,

}

impl std::ops::Deref for LiquidJunction {
    type Target = LiquidBlock;

    fn deref(&self) -> &LiquidBlock {
        &self.liquid_block
    }
}

crate::impl_content!(LiquidJunction, liquid_block, LiquidJunction::VT, unlockable);
crate::impl_block!(LiquidJunction, LiquidJunction::BVT);

impl LiquidJunction {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.liquid.LiquidJunction", ..LiquidBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,
 build_type: Some(LiquidJunctionBuild::create), ..LiquidBlock::BVT };

    /// The fields and the constructor body of `LiquidJunction(String name)`.
    pub fn new_part(name: &str) -> LiquidJunction {
        let this = LiquidJunction {
            liquid_block: LiquidBlock::new_part(name),
        };
        this.floating.set(true);
        this.destructible.set(true);
        this.update.set(false);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this
    }

    /// `LiquidJunction(String name)`
    pub fn new(name: &str) -> &'static LiquidJunction {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LiquidJunction.LiquidJunctionBuild`
pub struct LiquidJunctionBuild {
    pub building: Building,
    /// the outer block (`LiquidJunction.this`)
    pub outer: &'static LiquidJunction,
}

impl std::ops::Deref for LiquidJunctionBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LiquidJunctionBuild, building, LiquidJunctionBuild::VT);

impl LiquidJunctionBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        get_liquid_destination: Self::get_liquid_destination,
        simple_class_name: |_| "LiquidJunctionBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `LiquidJunctionBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LiquidJunctionBuild {
        let c: &'static dyn ContentT = outer;
        LiquidJunctionBuild {
            building: Building::new_part(),
            outer: c.find_class::<LiquidJunction>().expect("ClassCastException: not a LiquidJunction"),
        }
    }

    /// `new LiquidJunctionBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LiquidJunctionBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LiquidJunctionBuild {
        this.find_class::<LiquidJunctionBuild>().expect("ClassCastException: not a LiquidJunctionBuild")
    }

    /// `getLiquidDestination(Building source, Liquid liquid)`
    pub fn get_liquid_destination(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, liquid: &'static dyn LiquidT) -> Rc<dyn Buildingc> {
        let me = this.rc_buildingc().expect("building");
        if !this.enabled() {
            return me;
        }
        let t = this.tile();
        let dir = (source.relative_to(t.x.get() as i32, t.y.get() as i32) as i32 + 4) % 4;
        let next = this.nearby(dir);
        match next {
            Some(next) if next.accept_liquid(&me, liquid) || (next.block() as &dyn ContentT).find_class::<LiquidJunction>().is_some() => next.get_liquid_destination(&me, liquid),
            _ => me,
        }
    }
}

#[allow(unused_variables)]
impl LiquidJunction {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<LiquidJunction>().expect("ClassCastException: not a LiquidJunction");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.remove(Stat::liquidCapacity());
    }

}

impl LiquidJunction {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        this.block().remove_bar("liquid");
    }
}

impl LiquidJunction {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<LiquidJunction>().expect("LiquidJunction");
        vec![a.region.borrow().clone()]
    }
}
