// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/ShallowLiquid.java

// PORT-INCOMPLETE: skeleton. Missing: method createIcons (drawing).

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::environment::floor::Floor;

/// `ShallowLiquid`
pub struct ShallowLiquid {
    pub floor: Floor,
    pub liquid_opacity: Cell<f32>,
    pub liquid_base: Cell<Option<&'static dyn BlockT>>,
    pub floor_base: Cell<Option<&'static dyn BlockT>>,
}

impl std::ops::Deref for ShallowLiquid {
    type Target = Floor;

    fn deref(&self) -> &Floor {
        &self.floor
    }
}

crate::impl_content!(ShallowLiquid, floor, ShallowLiquid::VT, unlockable);
crate::impl_block!(ShallowLiquid, ShallowLiquid::BVT);

impl ShallowLiquid {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.ShallowLiquid", ..Floor::VT };
    pub const BVT: BlockVt = BlockVt { ..Floor::BVT };

    /// The fields and the constructor body of `ShallowLiquid(String name)`.
    pub fn new_part(name: &str) -> ShallowLiquid {
        
        ShallowLiquid {
            floor: Floor::new_part(name),
            liquid_opacity: Cell::new(0.35),
            liquid_base: Cell::new(None),
            floor_base: Cell::new(None),
        }
    }

    /// `ShallowLiquid(String name)`
    pub fn new(name: &str) -> &'static ShallowLiquid {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `(ShallowLiquid)content`
    pub fn of(this: &dyn crate::ctype::content::ContentT) -> &ShallowLiquid {
        this.find_class::<ShallowLiquid>().unwrap_or_else(|| panic!("ClassCastException: not a ShallowLiquid"))
    }

    /// `set(Block liquid, Block floor)`
    pub fn set(&self, liquid: &'static dyn BlockT, floor: &'static dyn BlockT) {
        self.liquid_base.set(Some(liquid));
        self.floor_base.set(Some(floor));
        let (liquid_base, floor_base) = (Floor::of(liquid), Floor::of(floor));

        self.is_liquid.set(true);
        self.variants.set(floor_base.variants.get());
        self.status.set(liquid_base.status.get());
        self.liquid_drop.set(liquid_base.liquid_drop.get());
        self.cache_layer.set(liquid_base.cache_layer.get());
        self.shallow.set(true);
    }
}
