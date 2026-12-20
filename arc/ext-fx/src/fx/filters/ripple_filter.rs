// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/RippleFilter.java

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct RippleFilter {
    pub base: FxFilterBase,
    pub amount: f32,
    pub speed: f32,
}

impl RippleFilter {
    pub fn new(amount: f32, speed: f32) -> Self {
        let mut f = RippleFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/ripple.frag")))),
            amount,
            speed,
        };
        f.rebind();
        f
    }
}

impl FxFilter for RippleFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("u_amount", self.amount);
        shader.set_uniformf("u_speed", self.speed);
        shader.set_uniformf("u_time", self.base.time);
    }
}
