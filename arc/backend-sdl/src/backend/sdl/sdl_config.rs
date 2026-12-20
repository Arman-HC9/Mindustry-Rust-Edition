// port of: Arc-160.8/backends/backend-sdl/src/arc/backend/sdl/SdlConfig.java

//! The window and GL context settings of an `SdlApplication`.

use arc_core::files_class::FileType;
use arc_core::graphics::color::Color;
use arc_core::graphics::gl::hdpi_mode::HdpiMode;

#[derive(Clone, Debug)]
pub struct SdlConfig {
    pub r: i32,
    pub g: i32,
    pub b: i32,
    pub a: i32,
    pub depth: i32,
    pub stencil: i32,
    pub samples: i32,
    pub hdpi_mode: HdpiMode,
    pub width: i32,
    pub height: i32,
    pub resizable: bool,
    pub decorated: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    pub disable_audio: bool,
    /// For MacOS, this is always forced to 'true'.
    pub core_profile: bool,
    /// Requested OpenGL versions, in order of priority.
    pub gl_versions: Vec<[i32; 2]>,
    /// If false, a GL30 context is not created, even if it is supported.
    pub allow_gl30: bool,
    pub title: String,
    pub initial_background_color: Color,
    pub initial_visible: bool,
    pub v_sync_enabled: bool,
    pub window_icon_file_type: Option<FileType>,
    pub window_icon_paths: Option<Vec<String>>,
}

impl Default for SdlConfig {
    fn default() -> Self {
        SdlConfig {
            r: 8,
            g: 8,
            b: 8,
            a: 8,
            depth: 0,
            stencil: 0,
            samples: 0,
            hdpi_mode: HdpiMode::logical,
            width: 640,
            height: 480,
            resizable: true,
            decorated: true,
            maximized: false,
            fullscreen: false,
            disable_audio: false,
            core_profile: false,
            gl_versions: vec![[2, 0]],
            allow_gl30: true,
            title: "Arc Application".into(),
            initial_background_color: Color::black,
            initial_visible: true,
            v_sync_enabled: true,
            window_icon_file_type: None,
            window_icon_paths: None,
        }
    }
}

impl SdlConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_window_icon(&mut self, file_type: FileType, file_paths: &[&str]) {
        self.window_icon_file_type = Some(file_type);
        self.window_icon_paths = Some(file_paths.iter().map(|s| s.to_string()).collect());
    }
}
