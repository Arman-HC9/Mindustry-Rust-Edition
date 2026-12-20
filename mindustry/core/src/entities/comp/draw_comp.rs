// port of: Mindustry-160.8/core/src/mindustry/entities/comp/DrawComp.java

use mindustry_attrs::*;

use crate::gen_::*;

#[implements(Posc)]
#[component]
pub struct DrawComp {}

impl DrawComp {
    /// `clipSize()`
    pub fn clip_size<E: Drawc + ?Sized>(_this: &E) -> f32 {
        f32::MAX
    }

    /// `draw()`
    pub fn draw<E: Drawc + ?Sized>(_this: &E) {}
}
