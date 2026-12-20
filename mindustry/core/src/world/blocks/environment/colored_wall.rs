// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/ColoredWall.java

// PORT-INCOMPLETE: skeleton (fields and constructors). Missing: methods blockChanged, buildEditorConfig,
// checkAutotileSame, drawBase, editorPicked, getConfig, init, isDarkened, minimapColor, placeEnded.

use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::static_wall::StaticWall;

/// `ColoredWall`
pub struct ColoredWall {
    pub static_wall: StaticWall,
    pub default_color: Cell<Color>,
    pub default_color_rgba: Cell<i32>,
}

impl std::ops::Deref for ColoredWall {
    type Target = StaticWall;

    fn deref(&self) -> &StaticWall {
        &self.static_wall
    }
}

crate::impl_content!(ColoredWall, static_wall, ColoredWall::VT, unlockable);
crate::impl_block!(ColoredWall, ColoredWall::BVT);

impl ColoredWall {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.ColoredWall", ..StaticWall::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
 minimap_color: |_, tile| tile.extra_data.get() | 0xff, ..StaticWall::BVT };

    /// The fields and the constructor body of `ColoredWall(String name)`.
    pub fn new_part(name: &str) -> ColoredWall {
        let this = ColoredWall {
            static_wall: StaticWall::new_part(name),
            default_color: Cell::new(Color::white),
            default_color_rgba: Cell::new(0),
        };
        this.save_data.set(true);
        this.editor_configurable.set(true);
        this.save_config.set(true);
        this
    }

    /// `ColoredWall(String name)`
    pub fn new(name: &str) -> &'static ColoredWall {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl ColoredWall {

    fn dpr(this: &dyn crate::world::block::BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        if let Some(crate::io::type_io::JObj::Int(i)) = &*plan.config.borrow() {
            arc_core::graphics::g2d::draw::Draw::tint(&arc_core::graphics::color::Color::from_rgba8888(*i | 0xff));
        }
        this.block().draw_default_plan_region(plan, list);
    }

}
