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
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.ShallowLiquid",
        // TODO might not be necessary at all, but I am not sure yet: `super.createIcons(packer)` is commented out in the Java
        create_icons: |this, packer| {
            use crate::graphics::multi_packer::PageType;
            let s = this.find_class::<ShallowLiquid>().expect("ClassCastException: not a ShallowLiquid");
            if let (Some(liquid_base), Some(floor_base)) = (s.liquid_base.get(), s.floor_base.get()) {
                let overlay = packer.get_region(&liquid_base.block().region.borrow());
                let fb = floor_base.block();
                let mut variants = fb.variant_regions.borrow().clone();
                if variants.is_empty() {
                    variants = vec![fb.full_icon.borrow().clone().expect("fullIcon")];
                }
                for (index, region) in variants.iter().enumerate() {
                    let mut res = packer.get_region(region).crop();
                    for x in 0..res.width {
                        for y in 0..res.height {
                            res.set_raw(x, y, arc_core::graphics::pixmap::Pixmap::blend((overlay.get_raw(x, y) & 0xffffff00u32 as i32) | (s.liquid_opacity.get() * 255.0) as i32, res.get_raw(x, y)));
                        }
                    }

                    packer.add_pixmap(PageType::environment, &format!("{}{}", s.name, index + 1), &res);
                    res.dispose();
                }
            }
        },
        ..Floor::VT };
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
