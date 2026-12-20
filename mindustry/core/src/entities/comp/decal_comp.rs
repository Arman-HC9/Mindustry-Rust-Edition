// port of: Mindustry-160.8/core/src/mindustry/entities/comp/DecalComp.java

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::mathf::Mathf;
use mindustry_attrs::*;

use crate::gen_::*;
use crate::graphics::layer::Layer;

#[entity_def(Decalc; pooled = true, serialize = false)]
#[implements(Drawc, Timedc, Rotc, Posc)]
#[component(base = true)]
pub struct DecalComp {
    #[init(Color::rgbaf(1.0, 1.0, 1.0, 1.0))]
    color: Color,
    region: Option<TextureRegion>,
}

impl DecalComp {
    /// `draw()`
    pub fn draw<E: Decalc + ?Sized>(this: &E) {
        Draw::z(Layer::scorch);

        let color = *this.color();
        Draw::mixcol_a(&color, color.a);
        Draw::alpha(1.0 - Mathf::curve(this.fin(), 0.98));
        Draw::rect_rot(this.region().as_ref().expect("NullPointerException: region"), this.x(), this.y(), this.rotation());
        Draw::reset();
    }

    /// `clipSize()`
    #[replace]
    pub fn clip_size<E: Decalc + ?Sized>(this: &E) -> f32 {
        (this.region().as_ref().expect("NullPointerException: region").width * 2) as f32
    }
}
