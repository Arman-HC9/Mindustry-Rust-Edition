// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/ArmoredConveyor.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use crate::type_::item::Item;
use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
use crate::world::blocks::distribution::conveyor::ConveyorBuild;
use crate::world::edges::Edges;
use crate::world::tile::Tile;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::distribution::conveyor::Conveyor;

/// `ArmoredConveyor`
pub struct ArmoredConveyor {
    pub conveyor: Conveyor,

}

impl std::ops::Deref for ArmoredConveyor {
    type Target = Conveyor;

    fn deref(&self) -> &Conveyor {
        &self.conveyor
    }
}

crate::impl_content!(ArmoredConveyor, conveyor, ArmoredConveyor::VT, unlockable);
crate::impl_block!(ArmoredConveyor, ArmoredConveyor::BVT);

impl ArmoredConveyor {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.distribution.ArmoredConveyor", ..Conveyor::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ArmoredConveyorBuild::create), blends: Self::blends_vt, ..Conveyor::BVT };

    /// The fields and the constructor body of `ArmoredConveyor(String name)`.
    pub fn new_part(name: &str) -> ArmoredConveyor {
        let this = ArmoredConveyor {
            conveyor: Conveyor::new_part(name),
        };
        this.no_side_blend.set(true);
        this
    }

    /// `ArmoredConveyor(String name)`
    pub fn new(name: &str) -> &'static ArmoredConveyor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl ArmoredConveyor {
    /// `blends(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    pub fn blends_vt(this: &dyn BlockT, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let a = BlockAutotiler(this.this());
        (otherblock.outputs_items() && Self::blends_armored(tile, rotation, otherx, othery, otherrot, otherblock))
            || (a.looking_at(tile, rotation, otherx, othery, otherblock) && otherblock.has_items.get())
    }

    /// `blendsArmored(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    pub fn blends_armored(tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
        let d = Geometry::d4(rotation);
        let od = Geometry::d4(otherrot);
        Point2::equals4(tx + d.x, ty + d.y, otherx, othery)
            || ((!otherblock.rotated_output_dest(otherx, othery, tile)
                && Edges::get_facing_edge_block(otherblock, otherx, othery, tile).is_some_and(|e| e.relative_to_tile(tile) as i32 == rotation))
                || ((otherblock as &dyn ContentT).find_class::<Conveyor>().is_some()
                    && otherblock.rotated_output_dest(otherx, othery, tile)
                    && Point2::equals4(otherx + od.x, othery + od.y, tx, ty)))
    }
}

/// `ArmoredConveyor.ArmoredConveyorBuild`
pub struct ArmoredConveyorBuild {
    pub conveyor_build: ConveyorBuild,
    /// the outer block (`ArmoredConveyor.this`)
    pub outer: &'static ArmoredConveyor,
}

impl std::ops::Deref for ArmoredConveyorBuild {
    type Target = ConveyorBuild;

    fn deref(&self) -> &ConveyorBuild {
        &self.conveyor_build
    }
}

crate::gen_::building::impl_building!(ArmoredConveyorBuild, conveyor_build, ArmoredConveyorBuild::VT);

impl ArmoredConveyorBuild {
    pub const VT: BuildingVt = BuildingVt {
        accept_item: Self::accept_item,
        simple_class_name: |_| "ArmoredConveyorBuild".to_string(),
        ..ConveyorBuild::VT
    };

    /// The fields of a new `ArmoredConveyorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ArmoredConveyorBuild {
        let c: &'static dyn ContentT = outer;
        ArmoredConveyorBuild {
            conveyor_build: ConveyorBuild::new_part(outer),
            outer: c.find_class::<ArmoredConveyor>().expect("ClassCastException: not a ArmoredConveyor"),
        }
    }

    /// `new ArmoredConveyorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ArmoredConveyorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ArmoredConveyorBuild {
        this.find_class::<ArmoredConveyorBuild>().expect("ClassCastException: not a ArmoredConveyorBuild")
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let t = this.tile();
        (ConveyorBuild::VT.accept_item)(this, source, item)
            && ((source.block() as &dyn ContentT).find_class::<Conveyor>().is_some() || Edges::get_facing_edge(&source.tile(), &t).relative_to_tile(&t) as i32 == this.rotation())
    }
}
