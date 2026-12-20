// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/WobbleProp.java


use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::prop::Prop;

/// `WobbleProp`
pub struct WobbleProp {
    pub prop: Prop,
    pub wscl: Cell<f32>,
    pub wmag: Cell<f32>,
    pub wtscl: Cell<f32>,
    pub wmag2: Cell<f32>,
}

impl std::ops::Deref for WobbleProp {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        &self.prop
    }
}

crate::impl_content!(WobbleProp, prop, WobbleProp::VT, unlockable);
crate::impl_block!(WobbleProp, WobbleProp::BVT);

impl WobbleProp {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.WobbleProp", ..Prop::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
 ..Prop::BVT };

    /// The fields and the constructor body of `WobbleProp(String name)`.
    pub fn new_part(name: &str) -> WobbleProp {
        let this = WobbleProp {
            prop: Prop::new_part(name),
            wscl: Cell::new(25.0),
            wmag: Cell::new(0.4),
            wtscl: Cell::new(1.0),
            wmag2: Cell::new(1.0),
        };
        *this.break_sound.borrow_mut() = crate::gen_::Sounds::plantBreak();
        this
    }

    /// `WobbleProp(String name)`
    pub fn new(name: &str) -> &'static WobbleProp {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl WobbleProp {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        use arc_core::util::time::Time;
        let b = this.block();
        let w = (this as &dyn crate::ctype::content::ContentT).find_class::<WobbleProp>().expect("WobbleProp");
        let region = if b.variants.get() > 0 { let vr = b.variant_regions.borrow(); vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize].clone() } else { b.region.borrow().clone() };
        let (wscl, wmag, wtscl, wmag2) = (w.wscl.get(), w.wmag.get(), w.wtscl.get(), w.wmag2.get());
        Draw::rectv(&region, tile.worldx(), tile.worldy(), region.width as f32 * region.scl(), region.height as f32 * region.scl(), &|vec| {
            let t = Time::get().time;
            vec.add_xy(Mathf::sin_scl(vec.y * 3.0 + t, wscl, wmag) + Mathf::sin_scl(vec.x * 3.0 - t, 70.0 * wtscl, 0.8 * wmag2), Mathf::cos_scl(vec.x * 3.0 + t + 8.0, wscl + 6.0, wmag * 1.1) + Mathf::sin_scl(vec.y * 3.0 - t, 50.0 * wtscl, 0.2 * wmag2));
        });
    }

}
