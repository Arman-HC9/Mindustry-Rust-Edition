// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawGlowRegion.java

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

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawGlowRegion`
#[derive(Clone)]
pub struct DrawGlowRegion {
    pub draw_block: DrawBlock,
    pub blending: Cell<arc_core::graphics::blending::Blending>,
    pub suffix: RefCell<String>,
    pub alpha: Cell<f32>,
    pub glow_scale: Cell<f32>,
    pub glow_intensity: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub layer: Cell<f32>,
    pub rotate: Cell<bool>,
    pub color: Cell<Color>,
    pub region: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawGlowRegion {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawGlowRegion, draw_block, DrawGlowRegion::DVT);

impl DrawGlowRegion {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawGlowRegion",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawGlowRegion()`.
    pub fn new_part() -> DrawGlowRegion {
        DrawGlowRegion {
            draw_block: DrawBlock::new_part(),
            blending: Cell::new(arc_core::graphics::blending::Blending::additive),
            suffix: RefCell::new(String::from("-glow")),
            alpha: Cell::new(0.9),
            glow_scale: Cell::new(10.0),
            glow_intensity: Cell::new(0.5),
            rotate_speed: Cell::new(0.0),
            layer: Cell::new(crate::graphics::layer::Layer::blockAdditive),
            rotate: Cell::new(false),
            color: Cell::new(Color::red),
            region: RefCell::new(Default::default()),
        }
    }

    /// `DrawGlowRegion()`
    pub fn new() -> &'static DrawGlowRegion {
        leak(Self::new_part())
    }

    /// The fields and the constructor body of `DrawGlowRegion(float layer)`.
    pub fn new_part_layer(layer: f32) -> DrawGlowRegion {
        let this = DrawGlowRegion {
            draw_block: DrawBlock::new_part(),
            blending: Cell::new(arc_core::graphics::blending::Blending::additive),
            suffix: RefCell::new(String::from("-glow")),
            alpha: Cell::new(0.9),
            glow_scale: Cell::new(10.0),
            glow_intensity: Cell::new(0.5),
            rotate_speed: Cell::new(0.0),
            layer: Cell::new(crate::graphics::layer::Layer::blockAdditive),
            rotate: Cell::new(false),
            color: Cell::new(Color::red),
            region: RefCell::new(Default::default()),
        };
        this.layer.set(layer);
        this
    }

    /// `DrawGlowRegion(float layer)`
    pub fn new_layer(layer: f32) -> &'static DrawGlowRegion {
        leak(Self::new_part_layer(layer))
    }

    /// The fields and the constructor body of `DrawGlowRegion(boolean rotate)`.
    pub fn new_part_rotate(rotate: bool) -> DrawGlowRegion {
        let this = DrawGlowRegion {
            draw_block: DrawBlock::new_part(),
            blending: Cell::new(arc_core::graphics::blending::Blending::additive),
            suffix: RefCell::new(String::from("-glow")),
            alpha: Cell::new(0.9),
            glow_scale: Cell::new(10.0),
            glow_intensity: Cell::new(0.5),
            rotate_speed: Cell::new(0.0),
            layer: Cell::new(crate::graphics::layer::Layer::blockAdditive),
            rotate: Cell::new(false),
            color: Cell::new(Color::red),
            region: RefCell::new(Default::default()),
        };
        this.rotate.set(rotate);
        this
    }

    /// `DrawGlowRegion(boolean rotate)`
    pub fn new_rotate(rotate: bool) -> &'static DrawGlowRegion {
        leak(Self::new_part_rotate(rotate))
    }

    /// The fields and the constructor body of `DrawGlowRegion(String suffix)`.
    pub fn new_part_suffix(suffix: &str) -> DrawGlowRegion {
        let this = DrawGlowRegion {
            draw_block: DrawBlock::new_part(),
            blending: Cell::new(arc_core::graphics::blending::Blending::additive),
            suffix: RefCell::new(String::from("-glow")),
            alpha: Cell::new(0.9),
            glow_scale: Cell::new(10.0),
            glow_intensity: Cell::new(0.5),
            rotate_speed: Cell::new(0.0),
            layer: Cell::new(crate::graphics::layer::Layer::blockAdditive),
            rotate: Cell::new(false),
            color: Cell::new(Color::red),
            region: RefCell::new(Default::default()),
        };
        *this.suffix.borrow_mut() = suffix.to_string();
        this
    }

    /// `DrawGlowRegion(String suffix)`
    pub fn new_suffix(suffix: &str) -> &'static DrawGlowRegion {
        leak(Self::new_part_suffix(suffix))
    }
}

impl DrawGlowRegion {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawGlowRegion>()
            .expect("ClassCastException: DrawGlowRegion");
        if build.warmup() <= 0.001 {
            return;
        }
        let z = Draw::get_z();
        if d.layer.get() > 0.0 {
            Draw::z(d.layer.get());
        }
        Draw::blend(d.blending.get());
        Draw::color_c(&d.color.get());
        Draw::alpha(
            (Mathf::absin(build.total_progress(), d.glow_scale.get(), d.alpha.get())
                * d.glow_intensity.get()
                + 1.0
                - d.glow_intensity.get())
                * build.warmup()
                * d.alpha.get(),
        );
        Draw::rect_rot(
            &d.region.borrow(),
            build.x(),
            build.y(),
            build.total_progress() * d.rotate_speed.get()
                + if d.rotate.get() { build.rotdeg() } else { 0.0 },
        );
        Draw::reset();
        Draw::blend_reset();
        Draw::z(z);
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawGlowRegion>()
            .expect("ClassCastException: DrawGlowRegion");
        *d.region.borrow_mut() =
            Core::atlas().find(&format!("{}{}", block.block().name, d.suffix.borrow()));
    }
}
