// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawBlock.java


//! An implementation of custom rendering behavior for a crafter block. This is used mostly for mods.
//!
//! Port notes: drawers are configuration objects of blocks (leaked, `&'static dyn DrawBlockT`; every class derives
//! `Clone`). The overridable methods go through the class table [`DrawBlockVt`]
//! (`const DVT: DrawBlockVt = DrawBlockVt { draw: Self::draw, ..Parent::DVT }`). `DrawBlock.rand` is a
//! thread_local ([`DrawBlock::with_rand`]).

use std::any::Any;
use std::cell::RefCell;

use arc_core::core::Core;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::rand::Rand;

use crate::gen_::Buildingc;
use crate::world::block::BlockT;

/// The methods subclasses override.
pub struct DrawBlockVt {
    pub class_name: &'static str,
    /// `getRegionsToOutline(Block block, Seq<TextureRegion> out)`
    pub get_regions_to_outline: fn(&dyn DrawBlockT, &dyn BlockT, &mut Vec<TextureRegion>),
    /// Draws the block itself. `draw(Building build)`
    pub draw: fn(&dyn DrawBlockT, &dyn Buildingc),
    /// Draws the planned version of this block. `drawPlan(Block block, BuildPlan plan, Eachable<BuildPlan> list)`
    pub draw_plan: fn(&dyn DrawBlockT, &dyn BlockT, &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>),
    /// Draws any extra light for the block. `drawLight(Building build)`
    pub draw_light: fn(&dyn DrawBlockT, &dyn Buildingc),
    /// Load any relevant texture regions. `load(Block block)`
    pub load: fn(&dyn DrawBlockT, &dyn BlockT),
    /// The generated icons to be used for this block. `icons(Block block)`
    pub icons: fn(&dyn DrawBlockT, &dyn BlockT) -> Vec<TextureRegion>,
}

/// A `DrawBlock` of any class.
pub trait DrawBlockT: Any {
    fn draw_block(&self) -> &DrawBlock;

    fn vt(&self) -> &'static DrawBlockVt;

    fn as_any(&self) -> &dyn Any;

    fn super_(&self) -> Option<&dyn DrawBlockT>;

    /// `Object.clone()` (leaked).
    fn copy(&self) -> &'static dyn DrawBlockT;
}

impl dyn DrawBlockT {
    /// The `T` part of this object, walking the embedded superclass parts.
    pub fn find_class<T: Any>(&self) -> Option<&T> {
        let mut cur: &dyn DrawBlockT = self;
        loop {
            if let Some(t) = cur.as_any().downcast_ref::<T>() {
                return Some(t);
            }
            cur = cur.super_()?;
        }
    }

    /// `getRegionsToOutline(Block block, Seq<TextureRegion> out)`
    pub fn get_regions_to_outline(&self, block: &dyn BlockT, out: &mut Vec<TextureRegion>) {
        (self.vt().get_regions_to_outline)(self, block, out)
    }

    /// Draws the block itself.
    pub fn draw(&self, build: &dyn Buildingc) {
        (self.vt().draw)(self, build)
    }

    /// Draws the planned version of this block.
    pub fn draw_plan(&self, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        (self.vt().draw_plan)(self, block, plan, list)
    }

    /// Draws any extra light for the block.
    pub fn draw_light(&self, build: &dyn Buildingc) {
        (self.vt().draw_light)(self, build)
    }

    /// Load any relevant texture regions.
    pub fn load(&self, block: &dyn BlockT) {
        (self.vt().load)(self, block)
    }

    /// The generated icons to be used for this block.
    pub fn icons(&self, block: &dyn BlockT) -> Vec<TextureRegion> {
        (self.vt().icons)(self, block)
    }

    /// `finalIcons(Block block)`
    pub fn final_icons(&self, block: &dyn BlockT) -> Vec<TextureRegion> {
        if let Some(over) = self.draw_block().icon_override.borrow().as_ref() {
            let atlas = Core::atlas();
            return over
                .iter()
                .map(|o| atlas.find(&format!("{}{}", block.name, o)))
                .collect();
        }
        let icons = self.icons(block);
        if icons.is_empty() {
            vec![Core::atlas().find("error")]
        } else {
            icons
        }
    }
}

impl std::ops::Deref for dyn DrawBlockT {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        self.draw_block()
    }
}

pub fn leak<T: DrawBlockT>(a: T) -> &'static T {
    Box::leak(Box::new(a))
}

/// Implements [`DrawBlockT`] for a class embedding its superclass in `$parent`, with the class table `$vt`.
#[macro_export]
macro_rules! impl_draw_block {
    ($ty:ident, $parent:ident, $vt:expr) => {
        impl $crate::world::draw::draw_block::DrawBlockT for $ty {
            fn draw_block(&self) -> &$crate::world::draw::draw_block::DrawBlock {
                $crate::world::draw::draw_block::DrawBlockT::draw_block(&self.$parent)
            }

            fn vt(&self) -> &'static $crate::world::draw::draw_block::DrawBlockVt {
                &$vt
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn super_(&self) -> Option<&dyn $crate::world::draw::draw_block::DrawBlockT> {
                Some(&self.$parent)
            }

            fn copy(&self) -> &'static dyn $crate::world::draw::draw_block::DrawBlockT {
                $crate::world::draw::draw_block::leak(self.clone())
            }
        }
    };
}

thread_local! {
    static RAND: RefCell<Rand> = RefCell::new(Rand::new());
}

/// `DrawBlock`
#[derive(Clone)]
pub struct DrawBlock {
    /// If set, the icon is overridden to be these strings, in order. Each string is a suffix.
    pub icon_override: RefCell<Option<Vec<String>>>,
}

impl DrawBlockT for DrawBlock {
    fn draw_block(&self) -> &DrawBlock {
        self
    }

    fn vt(&self) -> &'static DrawBlockVt {
        &DrawBlock::DVT
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn super_(&self) -> Option<&dyn DrawBlockT> {
        None
    }

    fn copy(&self) -> &'static dyn DrawBlockT {
        leak(self.clone())
    }
}

impl DrawBlock {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawBlock",
        get_regions_to_outline: |_, _, _| {},
        draw: |_, _| {},
        draw_plan: |_, _, _, _| {},
        draw_light: |_, _| {},
        load: |_, _| {},
        icons: |_, _| Vec::new(),
    };

    /// `rand` (protected static)
    pub fn with_rand<R>(f: impl FnOnce(&mut Rand) -> R) -> R {
        RAND.with(|r| f(&mut r.borrow_mut()))
    }

    /// The fields and the constructor body of `DrawBlock()`.
    pub fn new_part() -> DrawBlock {
        DrawBlock {
            icon_override: RefCell::new(None),
        }
    }

    /// `expectCrafter(Block block)`
    pub fn expect_crafter(block: &dyn BlockT) -> &crate::world::blocks::production::generic_crafter::GenericCrafter {
        (block as &dyn crate::ctype::content::ContentT)
            .find_class()
            .unwrap_or_else(|| panic!("ClassCastException: This drawer requires the block to be a GenericCrafter. Use a different drawer."))
    }

    /// `DrawBlock()`
    pub fn new() -> &'static DrawBlock {
        leak(Self::new_part())
    }
}
