// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/CrtFilter.java

use arc_core::core::Core;
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string;
use arc_core::util::tmp::Tmp;

use crate::fx::fx_filter::{classpath, compile_shader_defines, FxFilter, FxFilterBase, U_TEXTURE0};

arc_core::java_enum! {
    /// Shader resolution parameter source.
    pub enum SizeSource {
        /// Resolution will be defined by the application internal viewport.
        VIEWPORT,
        /// Resolution will be defined by the application window size.
        SCREEN,
    }
}

arc_core::java_enum! {
    pub enum LineStyle {
        CROSSLINE_HARD,
        VERTICAL_HARD,
        HORIZONTAL_HARD,
        VERTICAL_SMOOTH,
        HORIZONTAL_SMOOTH,
    }
}

pub struct CrtFilter {
    pub base: FxFilterBase,
    pub viewport_size: Vec2,
    pub size_source: SizeSource,
}

impl CrtFilter {
    pub fn new() -> Self {
        Self::new_style(LineStyle::HORIZONTAL_HARD, 1.3, 0.5)
    }

    /// Brightness is a value between [0..2] (default is 1.0).
    /// (`CrtFilter(LineStyle lineStyle, float brightnessMin, float brightnessMax)`)
    pub fn new_style(line_style: LineStyle, brightness_min: f32, brightness_max: f32) -> Self {
        let mut f = CrtFilter {
            base: FxFilterBase::new(Some(compile_shader_defines(
                &classpath("vfxshaders/screenspace.vert"),
                &classpath("vfxshaders/crt.frag"),
                &format!(
                    "#define SL_BRIGHTNESS_MIN {}\n#define SL_BRIGHTNESS_MAX {}\n#define LINE_TYPE {}",
                    float_to_string(brightness_min),
                    float_to_string(brightness_max),
                    line_style.ordinal()
                ),
            ))),
            viewport_size: Vec2::default(),
            size_source: SizeSource::VIEWPORT,
        };
        f.rebind();
        f
    }
}

impl Default for CrtFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for CrtFilter {
    crate::fx_base!();

    fn resize(&mut self, width: i32, height: i32) {
        self.viewport_size.set_xy(width as f32, height as f32);
        self.rebind();
    }

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        if self.size_source == SizeSource::SCREEN {
            let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
            let v1 = Tmp::v1();
            v1.set_xy(w as f32, h as f32);
            shader.set_uniformf_vec2("u_resolution", v1);
        } else {
            shader.set_uniformf_vec2("u_resolution", &self.viewport_size);
        }
    }
}
