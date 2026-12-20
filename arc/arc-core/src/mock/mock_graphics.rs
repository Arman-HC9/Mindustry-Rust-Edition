// port of: Arc-160.8/arc-core/src/arc/mock/MockGraphics.java

//! The headless backend does its best to mock elements. This is intended to make code-sharing between
//! server and client as simple as possible.
//!
//! Port notes: getGL20/setGL20, getGL30/setGL30 are the `Core::gl()` slot (see `graphics_class`).

use crate::application::ApplicationType;
use crate::graphics::gl::gl_version::GLVersion;
use crate::graphics_class::{BufferFormat, Graphics};
use crate::rt::java::nano_time;

pub struct MockGraphics {
    pub frame_id: i64,
    pub delta_time: f32,
    pub frame_start: i64,
    pub frames: i32,
    pub fps: i32,
    pub last_time: i64,
    /// `new GLVersion(Application.ApplicationType.headless, "", "", "")` (headless → `GlType.NONE`)
    pub gl_version: GLVersion,
}

impl Default for MockGraphics {
    fn default() -> Self {
        Self::new()
    }
}

impl MockGraphics {
    pub fn new() -> Self {
        MockGraphics { frame_id: -1, delta_time: 0.0, frame_start: 0, frames: 0, fps: 0, last_time: nano_time(), gl_version: GLVersion::new(ApplicationType::headless, "", "", "") }
    }

    pub fn update_time(&mut self) {
        let time = nano_time();
        self.delta_time = (time - self.last_time) as f32 / 1000000000.0f32;
        self.last_time = time;

        if time - self.frame_start >= 1000000000 {
            self.fps = self.frames;
            self.frames = 0;
            self.frame_start = time;
        }
        self.frames += 1;
    }

    pub fn increment_frame_id(&mut self) {
        self.frame_id += 1;
    }
}

impl Graphics for MockGraphics {
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn is_gl30_available(&self) -> bool {
        false
    }

    fn get_gl_version(&self) -> &GLVersion {
        &self.gl_version
    }

    fn get_buffer_format(&self) -> Option<BufferFormat> {
        None
    }

    fn get_width(&self) -> i32 {
        0
    }

    fn get_height(&self) -> i32 {
        0
    }

    fn get_back_buffer_width(&self) -> i32 {
        0
    }

    fn get_back_buffer_height(&self) -> i32 {
        0
    }

    fn get_frame_id(&self) -> i64 {
        self.frame_id
    }

    fn get_delta_time(&self) -> f32 {
        self.delta_time
    }

    fn get_frames_per_second(&self) -> i32 {
        self.fps
    }

    fn get_ppi_x(&self) -> f32 {
        0.0
    }

    fn get_ppi_y(&self) -> f32 {
        0.0
    }

    fn get_ppc_x(&self) -> f32 {
        0.0
    }

    fn get_ppc_y(&self) -> f32 {
        0.0
    }

    fn get_density(&self) -> f32 {
        0.0
    }

    fn set_title(&mut self, _title: &str) {}

    fn set_vsync(&mut self, _vsync: bool) {}

    fn supports_extension(&self, _extension: &str) -> bool {
        false
    }

    fn is_continuous_rendering(&self) -> bool {
        false
    }

    fn set_continuous_rendering(&mut self, _is_continuous: bool) {}

    fn request_rendering(&mut self) {}

    fn is_fullscreen(&self) -> bool {
        false
    }

    fn new_cursor(&mut self, _pixmap: &crate::graphics::pixmap::Pixmap, _x_hotspot: i32, _y_hotspot: i32) -> Option<std::rc::Rc<dyn crate::graphics_class::Cursor>> {
        None
    }

    fn set_cursor(&mut self, _cursor: &std::rc::Rc<dyn crate::graphics_class::Cursor>) {}

    fn set_system_cursor(&mut self, _system_cursor: crate::graphics_class::SystemCursor) {}
}
