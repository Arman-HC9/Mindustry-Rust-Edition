// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawBlurSpin.java

#[allow(unused_imports)]
use crate::gen_::Buildingc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
#[allow(unused_imports)]
use crate::world::block::BlockT;
#[allow(unused_imports)]
use crate::world::draw::draw_block::DrawBlockT;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawBlurSpin`
#[derive(Clone)]
pub struct DrawBlurSpin {
    pub draw_block: DrawBlock,
    pub region: RefCell<TextureRegion>,
    pub blur_region: RefCell<TextureRegion>,
    pub suffix: RefCell<String>,
    pub rotate_speed: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub blur_thresh: Cell<f32>,
}

impl std::ops::Deref for DrawBlurSpin {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawBlurSpin, draw_block, DrawBlurSpin::DVT);

impl DrawBlurSpin {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawBlurSpin",
        draw: Self::draw_impl,
        icons: Self::icons_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawBlurSpin(String suffix, float speed)`.
    pub fn new_part_suffix_speed(suffix: &str, speed: f32) -> DrawBlurSpin {
        let this = DrawBlurSpin {
            draw_block: DrawBlock::new_part(),
            region: RefCell::new(Default::default()),
            blur_region: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("")),
            rotate_speed: Cell::new(1.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            blur_thresh: Cell::new(0.7),
        };
        *this.suffix.borrow_mut() = suffix.to_string();
        this.rotate_speed.set(speed);
        this
    }

    /// `DrawBlurSpin(String suffix, float speed)`
    pub fn new_suffix_speed(suffix: &str, speed: f32) -> &'static DrawBlurSpin {
        leak(Self::new_part_suffix_speed(suffix, speed))
    }

    /// The fields and the constructor body of `DrawBlurSpin()`.
    pub fn new_part() -> DrawBlurSpin {
        DrawBlurSpin {
            draw_block: DrawBlock::new_part(),
            region: RefCell::new(Default::default()),
            blur_region: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("")),
            rotate_speed: Cell::new(1.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            blur_thresh: Cell::new(0.7),
        }
    }

    /// `DrawBlurSpin()`
    pub fn new() -> &'static DrawBlurSpin {
        leak(Self::new_part())
    }
}

impl DrawBlurSpin {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawBlurSpin>()
            .expect("ClassCastException: DrawBlurSpin");
        let r = if build.warmup() > d.blur_thresh.get() {
            d.blur_region.borrow().clone()
        } else {
            d.region.borrow().clone()
        };
        Drawf::spin_sprite(
            &r,
            build.x() + d.x.get(),
            build.y() + d.y.get(),
            build.total_progress() * d.rotate_speed.get(),
        );
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawBlurSpin>()
            .expect("ClassCastException: DrawBlurSpin");
        vec![d.region.borrow().clone()]
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawBlurSpin>()
            .expect("ClassCastException: DrawBlurSpin");
        *d.region.borrow_mut() =
            Core::atlas().find(&format!("{}{}", block.block().name, d.suffix.borrow()));
        *d.blur_region.borrow_mut() =
            Core::atlas().find(&format!("{}{}-blur", block.block().name, d.suffix.borrow()));
    }
}
