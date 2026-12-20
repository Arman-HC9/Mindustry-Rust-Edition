// port of: Mindustry-160.8/core/src/mindustry/entities/comp/EffectStateComp.java

use arc_core::graphics::color::Color;
use arc_core::rt::java::AnyObj;
use mindustry_attrs::*;

use crate::entities::effect_class::EffectT;
use crate::gen_::*;

#[entity_def(EffectStatec, Childc; pooled = true, serialize = false)]
#[implements(Posc, Drawc, Timedc, Rotc, Childc)]
#[component(base = true)]
pub struct EffectStateComp {
    #[init(Color::white)]
    color: Color,
    effect: Option<&'static dyn EffectT>,
    data: Option<AnyObj>,
}

impl EffectStateComp {
    /// `draw()`
    pub fn draw<E: EffectStatec + ?Sized>(this: &E) {
        let effect = this.effect().expect("NullPointerException: effect");
        let color = *this.color();
        this.set_lifetime(effect.render(this.id(), color, this.time(), this.lifetime(), this.rotation(), this.x(), this.y(), this.data()));
    }

    /// `clipSize()`
    #[replace]
    pub fn clip_size<E: EffectStatec + ?Sized>(this: &E) -> f32 {
        this.effect().expect("NullPointerException: effect").clip.get()
    }
}
