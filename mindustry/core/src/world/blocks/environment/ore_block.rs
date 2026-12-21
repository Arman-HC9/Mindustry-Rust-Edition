// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/OreBlock.java
// PORT-INCOMPLETE: createIcons (MultiPacker: the sprite pipeline of mindustry.tools).

use arc_core::core::Core;

use crate::ctype::content::{leak, ContentVt};
use crate::type_::item::Item;
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::overlay_floor::OverlayFloor;

/// `OreBlock`
pub struct OreBlock {
    pub overlay_floor: OverlayFloor,
}

impl std::ops::Deref for OreBlock {
    type Target = OverlayFloor;

    fn deref(&self) -> &OverlayFloor {
        &self.overlay_floor
    }
}

crate::impl_content!(OreBlock, overlay_floor, OreBlock::VT, unlockable);
crate::impl_block!(OreBlock, OreBlock::BVT);

impl OreBlock {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.world.blocks.environment.OreBlock",
        // `@OverrideCallSuper`: no super call
        create_icons: |this, packer| {
            use crate::graphics::multi_packer::PageType;
            let o = this.find_class::<OreBlock>().expect("OreBlock");
            let atlas = arc_core::core::Core::atlas();
            for i in 0..o.variants.get() {
                // use name (e.g. "ore-copper1"), fallback to "copper1" as per the old naming system
                let shadow = if atlas.has(&format!("{}{}", o.name, i + 1)) {
                    packer.get(&format!("{}{}", o.name, i + 1))
                } else {
                    packer.get(&format!("{}{}", o.item_drop.get().expect("itemDrop").name, i + 1))
                };

                let mut image = shadow.crop();

                let offset = image.width / crate::vars::Vars::tilesize - 1;
                let shadow_color = arc_core::graphics::color::Color::rgba8888_f(0.0, 0.0, 0.0, 0.3);

                for x in 0..image.width {
                    for y in offset..image.height {
                        if shadow.get_a(x, y) == 0 && shadow.get_a(x, y - offset) != 0 {
                            image.set_raw(x, y, shadow_color);
                        }
                    }
                }

                packer.add_pixmap(PageType::environment, &format!("{}{}", o.name, i + 1), &image);

                if i == 0 {
                    packer.add_pixmap(PageType::main, &format!("block-{}-full", o.name), &image);
                }

                image.dispose();
            }
        },
        init: |this| {
            (OverlayFloor::VT.init)(this);

            let o = this.find_class::<OreBlock>().expect("OreBlock");
            match o.item_drop.get() {
                Some(item) => o.setup(item),
                None => panic!("IllegalArgumentException: {} must have an item drop!", o.name),
            }
        },
        ..OverlayFloor::VT
    };
    pub const BVT: BlockVt = BlockVt { get_display_name: |this, _| this.item_drop.get().map(|i| i.localized_name.borrow().clone()).unwrap_or_default(), ..OverlayFloor::BVT };

    /// The fields and the constructor body of `OreBlock(String name, Item ore)`.
    pub fn new_part_ore(name: &str, ore: &'static Item) -> OreBlock {
        let this = OreBlock { overlay_floor: OverlayFloor::new_part(name) };
        *this.localized_name.borrow_mut() = ore.localized_name.borrow().clone();
        this.item_drop.set(Some(ore));
        this.variants.set(3);
        let mut c = this.map_color.get();
        c.set_color(&ore.color.get());
        this.map_color.set(c);
        this.use_color.set(true);
        this
    }

    /// `OreBlock(String name, Item ore)`
    pub fn new_ore(name: &str, ore: &'static Item) -> &'static OreBlock {
        let b = leak(Self::new_part_ore(name, ore));
        Block::init(b);
        b
    }

    /// `OreBlock(Item ore)`
    pub fn new_item(ore: &'static Item) -> &'static OreBlock {
        Self::new_ore(&format!("ore-{}", ore.name), ore)
    }

    /// For mod use only!
    /// The fields and the constructor body of `OreBlock(String name)`.
    pub fn new_part(name: &str) -> OreBlock {
        let this = OreBlock { overlay_floor: OverlayFloor::new_part(name) };
        this.use_color.set(true);
        this.variants.set(3);
        this
    }

    /// For mod use only! (`OreBlock(String name)`)
    pub fn new(name: &str) -> &'static OreBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `setup(Item ore)`
    pub fn setup(&self, ore: &'static Item) {
        let suffix = if self.wall_ore.get() { format!(" {}", Core::bundle().get("wallore")) } else { String::new() };
        *self.localized_name.borrow_mut() = format!("{}{suffix}", ore.localized_name.borrow());
        self.item_drop.set(Some(ore));
        let mut c = self.map_color.get();
        c.set_color(&ore.color.get());
        self.map_color.set(c);
    }
}
