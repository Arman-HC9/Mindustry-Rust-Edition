// port of: Mindustry-160.8/core/src/mindustry/graphics/Lod.java

use arc_core::core::Core;
use arc_core::math::mathf::Mathf;
use arc_core::rt::global::Global;

const THRESHOLD1: f32 = 1.4;
const THRESHOLD2: f32 = 0.8;
const FADE: f32 = 0.2;

/// The static fields of `Lod`.
pub struct LodState {
    pub disable: bool,
    pub l1: bool,
    pub alpha1: f32,
    pub l2: bool,
    pub alpha2: f32,
}

pub static STATE: Global<LodState> = Global::lazy(|| LodState { disable: false, l1: true, alpha1: 1.0, l2: true, alpha2: 1.0 });

/// `Lod`
pub struct Lod;

impl Lod {
    /// `Lod.disable = value`
    pub fn set_disable(value: bool) {
        STATE.get().disable = value;
    }

    /// `Lod.update()`
    pub fn update() {
        let st = STATE.get();
        if st.disable {
            st.l1 = true;
            st.l2 = true;
            st.alpha2 = 1.0;
            st.alpha1 = 1.0;
            return;
        }

        let scale = Core::graphics().get_width() as f32 / Core::camera().width;
        st.alpha1 = Mathf::clamp01((scale - THRESHOLD1) / FADE);
        st.alpha2 = Mathf::clamp01((scale - THRESHOLD2) / FADE);
        st.l1 = st.alpha1 >= 1.0 / 255.0;
        st.l2 = st.alpha2 >= 1.0 / 255.0;
    }
}
