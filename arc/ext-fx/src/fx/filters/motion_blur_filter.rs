// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/MotionBlurFilter.java

//! Motion blur filter that draws the last frame (motion filter included) with a lower opacity.
//! @author Toni Sagrista

use std::rc::Rc;

use arc_core::application::ApplicationType;
use arc_core::core::Core;
use arc_core::graphics::pixmap::Format;
use arc_core::graphics::texture::Texture;

use crate::fx::filters::copy_filter::CopyFilter;
use crate::fx::fx_filter::{classpath, compile_shader, FrameBufferRef, FxFilter, FxFilterBase, U_TEXTURE0, U_TEXTURE1};
use crate::fx::util::fx_buffer_queue::FxBufferQueue;

arc_core::java_enum! {
    /// Defines which function will be used to mix the two frames to produce motion blur effect.
    pub enum BlurFunction {
        MAX,
        MIX,
    }
}

impl BlurFunction {
    pub fn fragment_shader_name(self) -> &'static str {
        match self {
            BlurFunction::MAX => "motionblur-max",
            BlurFunction::MIX => "motionblur-mix",
        }
    }
}

pub struct MotionBlurFilter {
    pub base: FxFilterBase,
    copy_filter: CopyFilter,
    local_buffer: FxBufferQueue,
    pub blur_opacity: f32,
    pub last_frame_tex: Option<Rc<Texture>>,
}

impl MotionBlurFilter {
    pub fn new(blur_function: BlurFunction) -> Self {
        let base = FxFilterBase::new(Some(compile_shader(
            &classpath("vfxshaders/screenspace.vert"),
            &classpath(&format!("vfxshaders/{}.frag", blur_function.fragment_shader_name())),
        )));
        let copy_filter = CopyFilter::new();
        let local_buffer = FxBufferQueue::new(
            Format::rgba8888,
            // On WebGL (GWT) we cannot render from/into the same texture simultaneously.
            // Will use ping-pong approach to avoid "writing into itself".
            if Core::app_type() == Some(ApplicationType::web) { 2 } else { 1 },
        );
        let mut f = MotionBlurFilter { base, copy_filter, local_buffer, blur_opacity: 0.9, last_frame_tex: None };
        f.rebind();
        f
    }
}

impl FxFilter for MotionBlurFilter {
    crate::fx_base!();

    fn resize(&mut self, width: i32, height: i32) {
        self.copy_filter.resize(width, height);
        self.local_buffer.resize(width, height);
    }

    fn dispose(&mut self) {
        self.base.shader().dispose();
        self.copy_filter.dispose();
        self.local_buffer.dispose();
    }

    fn rebind(&mut self) {
        // super.rebind()
        if let Some(shader) = self.base.shader.clone() {
            shader.bind();
            self.set_params();
        }
        self.copy_filter.rebind();
        self.local_buffer.rebind();
    }

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        if self.last_frame_tex.is_some() {
            shader.set_uniformi("u_texture1", U_TEXTURE1);
        }
        shader.set_uniformf("u_blurOpacity", self.blur_opacity);
    }

    fn on_before_render(&mut self) {
        self.base.input_texture.as_ref().unwrap_or_else(|| panic!("NullPointerException: inputTexture is null")).bind_unit(U_TEXTURE0);
        if let Some(last) = &self.last_frame_tex {
            last.bind_unit(U_TEXTURE1);
        }
    }

    fn render_to(&mut self, src: &FrameBufferRef, dst: &FrameBufferRef) {
        let prev_frame = self.local_buffer.change_to_next();
        self.set_input(src);
        self.set_output(Some(prev_frame.clone()));
        self.render();
        self.last_frame_tex = Some(prev_frame.borrow().get_texture().clone());
        self.copy_filter.set_input(&prev_frame);
        self.copy_filter.set_output(Some(dst.clone()));
        self.copy_filter.render();
    }
}
