// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/ZoomFilter.java

use arc_core::util::align::Align;

use crate::fx::fx_filter::{FxFilter, FxFilterBase, U_TEXTURE0};

pub struct ZoomFilter {
    pub base: FxFilterBase,
    pub origin_x: f32,
    pub origin_y: f32,
    pub zoom: f32,
}

impl ZoomFilter {
    pub fn new() -> Self {
        let mut f = ZoomFilter { base: FxFilterBase::new_named("zoom", "zoom"), origin_x: 0.5, origin_y: 0.5, zoom: 1.0 };
        f.rebind();
        f
    }

    /// Specify the zoom origin in `Align` bits.
    /// @see Align
    pub fn set_origin(&mut self, align: i32) {
        let origin_x = if (align & Align::left) != 0 {
            0.0
        } else if (align & Align::right) != 0 {
            1.0
        } else {
            0.5
        };

        let origin_y = if (align & Align::bottom) != 0 {
            0.0
        } else if (align & Align::top) != 0 {
            1.0
        } else {
            0.5
        };

        self.origin_x = origin_x;
        self.origin_y = origin_y;
    }
}

impl Default for ZoomFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for ZoomFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("u_offsetX", self.origin_x);
        shader.set_uniformf("u_offsetY", self.origin_y);
        shader.set_uniformf("u_zoom", self.zoom);
    }
}
