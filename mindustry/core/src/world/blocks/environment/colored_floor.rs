// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/ColoredFloor.java

// PORT-INCOMPLETE: skeleton (fields and constructors). Missing: methods buildEditorConfig, checkAutotileSame,
// drawBase, drawOverlay, editorPicked, floorChanged, getConfig, init, minimapColor, placeEnded,
// sample, showColorEdit.

use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::floor::Floor;

/// `ColoredFloor`
pub struct ColoredFloor {
    pub floor: Floor,
    pub default_color: Cell<Color>,
    pub default_color_rgba: Cell<i32>,
}

impl std::ops::Deref for ColoredFloor {
    type Target = Floor;

    fn deref(&self) -> &Floor {
        &self.floor
    }
}

crate::impl_content!(ColoredFloor, floor, ColoredFloor::VT, unlockable);
crate::impl_block!(ColoredFloor, ColoredFloor::BVT);

impl ColoredFloor {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.ColoredFloor", ..Floor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
 minimap_color: |_, tile| tile.extra_data.get() | 0xff, ..Floor::BVT };

    /// The fields and the constructor body of `ColoredFloor(String name)`.
    pub fn new_part(name: &str) -> ColoredFloor {
        let this = ColoredFloor {
            floor: Floor::new_part(name),
            default_color: Cell::new(Color::white),
            default_color_rgba: Cell::new(0),
        };
        this.save_data.set(true);
        this.editor_configurable.set(true);
        this.save_config.set(true);
        this
    }

    /// `ColoredFloor(String name)`
    pub fn new(name: &str) -> &'static ColoredFloor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl ColoredFloor {

    fn dpr(this: &dyn crate::world::block::BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        if let Some(crate::io::type_io::JObj::Int(i)) = &*plan.config.borrow() {
            arc_core::graphics::g2d::draw::Draw::tint(&arc_core::graphics::color::Color::from_rgba8888(*i | 0xff));
        }
        this.block().draw_default_plan_region(plan, list);
    }

}
