// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/RemoveWall.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `RemoveWall`
pub struct RemoveWall {
    pub block: Block,

}

impl std::ops::Deref for RemoveWall {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(RemoveWall, block, RemoveWall::VT, unlockable);
crate::impl_block!(RemoveWall, RemoveWall::BVT);

impl RemoveWall {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.RemoveWall", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan: Self::dp,
        can_place_on: |_, tile, _, _| !tile.block().is_air(),
        can_replace: |_, other| !other.is_air() && !other.synthetic(),
        place_ended: |_, tile, _, _, _| {
            tile.set_block(crate::content::blocks::Blocks::air());
            if tile.overlay().wall_ore.get() {
                tile.set_overlay(crate::content::blocks::Blocks::air());
            }
        },
 ..Block::BVT };

    /// The fields and the constructor body of `RemoveWall(String name)`.
    pub fn new_part(name: &str) -> RemoveWall {
        let this = RemoveWall {
            block: Block::new_part(name),
        };
        this.allow_rectangle_placement.set(true);
        this.place_effect.set(crate::content::fx::Fx::rotate_block().this());
        this.instant_build.set(true);
        this.ignore_build_darkness.set(true);
        this.placeable_liquid.set(true);
        this.in_editor.set(false);
        this
    }

    /// `RemoveWall(String name)`
    pub fn new(name: &str) -> &'static RemoveWall {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl RemoveWall {

    fn dp(this: &dyn crate::world::block::BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>, valid: bool, alpha: f32) {
        use arc_core::graphics::g2d::draw::Draw;
        Draw::reset();
        Draw::alpha(alpha * if valid { 1.0 } else { 0.2 });
        let prev_scale = Draw::scl();
        Draw::set_scl(Draw::scl() * plan.anim_scale.get());
        this.block().draw_plan_region(plan, list);
        Draw::set_scl(prev_scale);
        Draw::reset();
    }

}
