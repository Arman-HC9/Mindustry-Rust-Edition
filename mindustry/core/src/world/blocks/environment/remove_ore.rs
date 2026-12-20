// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/RemoveOre.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::overlay_floor::OverlayFloor;

/// `RemoveOre`
pub struct RemoveOre {
    pub overlay_floor: OverlayFloor,

}

impl std::ops::Deref for RemoveOre {
    type Target = OverlayFloor;

    fn deref(&self) -> &OverlayFloor {
        &self.overlay_floor
    }
}

crate::impl_content!(RemoveOre, overlay_floor, RemoveOre::VT, unlockable);
crate::impl_block!(RemoveOre, RemoveOre::BVT);

impl RemoveOre {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.RemoveOre", ..OverlayFloor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan: Self::dp,
        can_place_on: |_, tile, _, _| !tile.overlay().is_air(),
        can_replace: |_, _| true,
        place_ended: |_, tile, _, _, _| tile.set_overlay(crate::content::blocks::Blocks::air()),
 ..OverlayFloor::BVT };

    /// The fields and the constructor body of `RemoveOre(String name)`.
    pub fn new_part(name: &str) -> RemoveOre {
        let this = RemoveOre {
            overlay_floor: OverlayFloor::new_part(name),
        };
        this.allow_rectangle_placement.set(true);
        this.place_effect.set(crate::content::fx::Fx::rotate_block().this());
        this.instant_build.set(true);
        this.ignore_build_darkness.set(true);
        this.placeable_liquid.set(true);
        this.in_editor.set(false);
        this.variants.set(0);
        this
    }

    /// `RemoveOre(String name)`
    pub fn new(name: &str) -> &'static RemoveOre {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl RemoveOre {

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
