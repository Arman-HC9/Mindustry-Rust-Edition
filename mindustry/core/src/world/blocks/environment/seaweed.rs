// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/Seaweed.java


use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::prop::Prop;

/// `Seaweed`
pub struct Seaweed {
    pub prop: Prop,

}

impl std::ops::Deref for Seaweed {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        &self.prop
    }
}

crate::impl_content!(Seaweed, prop, Seaweed::VT, unlockable);
crate::impl_block!(Seaweed, Seaweed::BVT);

impl Seaweed {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.Seaweed", ..Prop::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
 ..Prop::BVT };

    /// The fields and the constructor body of `Seaweed(String name)`.
    pub fn new_part(name: &str) -> Seaweed {
        let this = Seaweed {
            prop: Prop::new_part(name),
        };
        this.obstructs_light.set(false);
        this
    }

    /// `Seaweed(String name)`
    pub fn new(name: &str) -> &'static Seaweed {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl Seaweed {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        use arc_core::util::time::Time;
        let b = this.block();
        let region = if b.variants.get() > 0 { let vr = b.variant_regions.borrow(); vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize].clone() } else { b.region.borrow().clone() };
        let (x, y) = (tile.worldx(), tile.worldy());
        let (rotmag, rotscl) = (3.0f32, 0.5f32);
        let t = Time::get().time;
        let rot = Mathf::random_seed_range_sym(tile.pos() as i64, 20.0) - 45.0 + Mathf::sin_scl(t + x, 50.0 * rotscl, 0.5 * rotmag) + Mathf::sin_scl(t - y, 65.0 * rotscl, 0.9 * rotmag) + Mathf::sin_scl(t + y - x, 85.0 * rotscl, 0.9 * rotmag);
        let (w, h) = (region.width as f32 * region.scl(), region.height as f32 * region.scl());
        let (scl, mag) = (30.0f32, 0.3f32);

        Draw::rectv_rot(&region, x, y, w, h, rot, &|vec| {
            let t = Time::get().time;
            vec.add_xy(Mathf::sin_scl(vec.y * 3.0 + t, scl, mag) + Mathf::sin_scl(vec.x * 3.0 - t, 70.0, 0.8), Mathf::cos_scl(vec.x * 3.0 + t + 8.0, scl + 6.0, mag * 1.1) + Mathf::sin_scl(vec.y * 3.0 - t, 50.0, 0.2));
        });
    }

}
