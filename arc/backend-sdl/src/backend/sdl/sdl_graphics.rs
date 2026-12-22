// port of: Arc-160.8/backends/backend-sdl/src/arc/backend/sdl/SdlGraphics.java

//! Graphics of the SDL backend: the GL context's functions (`SdlGL20`/`SdlGL30`), frame timing, window size and cursors.
//!
//! Port notes: the graphics keeps the window handle and the configuration values it needs (Java reads them through
//! `app.config`). The GL implementation is installed with `Core::set_gl` (`Core.gl = Core.gl20 = …`). System cursors are
//! cached by ordinal (Java's `ObjectMap`; only the dispose order differs). A custom cursor owns a copy of the pixmap's
//! pixels, which its SDL surface points to (Java points to the pixmap's buffer).

use std::any::Any;
use std::rc::Rc;

use arc_core::application::ApplicationType;
use arc_core::core::Core;
use arc_core::graphics::gl::gl_version::GLVersion;
use arc_core::graphics::gl::hdpi_mode::HdpiMode;
use arc_core::graphics::gl20::{GL20, GL_RENDERER, GL_VENDOR, GL_VERSION};
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics_class::{BufferFormat, Cursor, Graphics, SystemCursor};
use arc_core::rt::nio_typed::Buffer;
use arc_core::rt::java::nano_time;

use super::jni::sdl::*;
use super::jni::sdlgl::SDLGL;
use super::sdl_config::SdlConfig;
use super::sdl_gl20::SdlGL20;
use super::sdl_gl30::SdlGL30;

pub struct SdlGraphics {
    window: i64,
    hdpi_mode: HdpiMode,
    gl30: bool,
    gl_version: GLVersion,
    buffer_format: BufferFormat,
    cursors: [Option<Rc<SdlCursor>>; 6],
    last_frame_time: i64,
    delta_time: f32,
    fixed_delta: Option<f32>,
    frame_id: i64,
    frame_counter_start: i64,
    frames: i32,
    fps: i32,
    wh: [i32; 2],
    pub(crate) back_buffer_width: i32,
    pub(crate) back_buffer_height: i32,
    pub(crate) logical_width: i32,
    pub(crate) logical_height: i32,
}

impl SdlGraphics {
    /// `SdlGraphics(SdlApplication app)`: after the window and its GL context are created.
    pub(crate) fn new(window: i64, config: &SdlConfig) -> SdlGraphics {
        if let Some(error_message) = SDLGL::init() {
            panic!("ArcRuntimeException: GLEW failed to initialize: {error_message}");
        }

        let mut gl20 = SdlGL20;
        let version_string = gl20.gl_get_string(GL_VERSION).unwrap_or_default();
        let vendor_string = gl20.gl_get_string(GL_VENDOR).unwrap_or_default();
        let renderer_string = gl20.gl_get_string(GL_RENDERER).unwrap_or_default();
        Core::set_gl(Box::new(gl20));

        let gl_version = GLVersion::new(ApplicationType::desktop, &version_string, &vendor_string, &renderer_string);
        let buffer_format = BufferFormat::new(config.r, config.g, config.b, config.a, config.depth, config.stencil, config.samples, false);

        let mut g = SdlGraphics {
            window,
            hdpi_mode: config.hdpi_mode,
            gl30: false,
            gl_version,
            buffer_format,
            cursors: Default::default(),
            last_frame_time: -1,
            delta_time: 0.0,
            fixed_delta: std::env::var("ARC_FIXED_DELTA").ok().and_then(|d| d.parse().ok()),
            frame_id: 0,
            frame_counter_start: 0,
            frames: 0,
            fps: 0,
            wh: [0; 2],
            back_buffer_width: 0,
            back_buffer_height: 0,
            logical_width: 0,
            logical_height: 0,
        };

        if !g.gl_version.at_least(2, 0) || !g.supports_fbo() {
            panic!("ArcRuntimeException: OpenGL 2.0 or higher with the FBO extension is required. OpenGL version: {version_string}");
        }

        //use GL30 version if possible
        if g.gl_version.at_least(3, 0) && config.allow_gl30 {
            Core::set_gl(Box::new(SdlGL30));
            g.gl30 = true;
        }

        g.clear_color(&config.initial_background_color);
        SDL::SDL_GL_SwapWindow(window);
        g
    }

    fn supports_fbo(&self) -> bool {
        self.gl_version.at_least(3, 0) || SDL::SDL_GL_ExtensionSupported("GL_EXT_framebuffer_object")
    }

    pub(crate) fn update(&mut self) {
        let time = nano_time();
        if self.last_frame_time == -1 {
            self.last_frame_time = time;
        }
        self.delta_time = (time - self.last_frame_time) as f32 / 1000000000.0;
        self.last_frame_time = time;
        // `ARC_FIXED_DELTA=<seconds>` (test hook, no Java equivalent): every frame lasts that long for the game
        if let Some(d) = self.fixed_delta {
            self.delta_time = d;
        }

        if time - self.frame_counter_start >= 1000000000 {
            self.fps = self.frames;
            self.frames = 0;
            self.frame_counter_start = time;
        }
        self.frames += 1;
        self.frame_id += 1;
    }

    /// The actual size of the window, for window managers that change it without a size event (`None` if unchanged).
    pub(crate) fn poll_window_size(&self) -> Option<(i32, i32)> {
        let mut wh = [0i32; 2];
        SDL::SDL_GetWindowSize(self.window, &mut wh);
        (wh[0] > 0 && wh[1] > 0 && (wh[0] != self.logical_width || wh[1] != self.logical_height)).then_some((wh[0], wh[1]))
    }

    pub(crate) fn update_size(&mut self, width: i32, height: i32) {
        self.logical_width = width;
        self.logical_height = height;
        SDL::SDL_GL_GetDrawableSize(self.window, &mut self.wh);
        self.back_buffer_width = self.wh[0];
        self.back_buffer_height = self.wh[1];
        Core::gl20().gl_viewport(0, 0, self.back_buffer_width, self.back_buffer_height);
    }

    fn map_cursor(cursor: SystemCursor) -> i32 {
        match cursor {
            SystemCursor::arrow => SDL_SYSTEM_CURSOR_ARROW,
            SystemCursor::ibeam => SDL_SYSTEM_CURSOR_IBEAM,
            SystemCursor::crosshair => SDL_SYSTEM_CURSOR_CROSSHAIR,
            SystemCursor::hand => SDL_SYSTEM_CURSOR_HAND,
            SystemCursor::horizontalResize => SDL_SYSTEM_CURSOR_SIZEWE,
            SystemCursor::verticalResize => SDL_SYSTEM_CURSOR_SIZENS,
        }
    }
}

impl Graphics for SdlGraphics {
    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn is_gl30_available(&self) -> bool {
        self.gl30
    }

    fn get_gl_version(&self) -> &GLVersion {
        &self.gl_version
    }

    fn get_buffer_format(&self) -> Option<BufferFormat> {
        Some(self.buffer_format)
    }

    fn get_width(&self) -> i32 {
        if self.hdpi_mode == HdpiMode::pixels { self.back_buffer_width } else { self.logical_width }
    }

    fn get_height(&self) -> i32 {
        if self.hdpi_mode == HdpiMode::pixels { self.back_buffer_height } else { self.logical_height }
    }

    fn get_back_buffer_width(&self) -> i32 {
        self.back_buffer_width
    }

    fn get_back_buffer_height(&self) -> i32 {
        self.back_buffer_height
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

    fn set_fullscreen(&mut self, fullscreen: bool) -> bool {
        SDL::SDL_SetWindowFullscreen(self.window, if fullscreen { SDL_WINDOW_FULLSCREEN_DESKTOP } else { 0 }) == 0
    }

    fn set_title(&mut self, title: &str) {
        SDL::SDL_SetWindowTitle(self.window, title);
    }

    fn set_window_position(&mut self, x: i32, y: i32) {
        SDL::SDL_SetWindowPosition(self.window, x, y);
    }

    fn set_window_size(&mut self, width: i32, height: i32) {
        SDL::SDL_SetWindowSize(self.window, width, height);
    }

    fn set_vsync(&mut self, vsync: bool) {
        // `ARC_NO_VSYNC=1` (test hook, no Java equivalent): never wait for the display (e.g. screen off)
        SDL::SDL_GL_SetSwapInterval(if vsync && std::env::var_os("ARC_NO_VSYNC").is_none() { 1 } else { 0 });
    }

    fn supports_extension(&self, extension: &str) -> bool {
        SDL::SDL_GL_ExtensionSupported(extension)
    }

    fn is_continuous_rendering(&self) -> bool {
        true
    }

    fn set_continuous_rendering(&mut self, _is_continuous: bool) {}

    fn request_rendering(&mut self) {}

    fn is_fullscreen(&self) -> bool {
        (SDL::SDL_GetWindowFlags(self.window) & SDL_WINDOW_FULLSCREEN) == SDL_WINDOW_FULLSCREEN
    }

    fn new_cursor(&mut self, pixmap: &Pixmap, x_hotspot: i32, y_hotspot: i32) -> Option<Rc<dyn Cursor>> {
        let mut pixels: Box<[u8]> = pixmap.pixels.bytes().into();
        let surface = SDL::SDL_CreateRGBSurfaceFrom(&mut pixels, pixmap.width, pixmap.height);
        let cursor = SDL::SDL_CreateColorCursor(surface, x_hotspot, y_hotspot);
        Some(Rc::new(SdlCursor { surface_handle: surface, cursor_handle: cursor, _pixels: Some(pixels) }))
    }

    fn set_cursor(&mut self, cursor: &Rc<dyn Cursor>) {
        let c = cursor.as_any().and_then(|a| a.downcast_ref::<SdlCursor>()).unwrap_or_else(|| panic!("ClassCastException: not an SdlCursor"));
        SDL::SDL_SetCursor(c.cursor_handle);
    }

    fn set_system_cursor(&mut self, cursor: SystemCursor) {
        let i = cursor.ordinal() as usize;
        if self.cursors[i].is_none() {
            let handle = SDL::SDL_CreateSystemCursor(Self::map_cursor(cursor));
            self.cursors[i] = Some(Rc::new(SdlCursor { surface_handle: 0, cursor_handle: handle, _pixels: None }));
        }
        SDL::SDL_SetCursor(self.cursors[i].as_ref().unwrap().cursor_handle);
    }

    fn dispose(&mut self) {
        for cursor in SystemCursor::values() {
            cursor.dispose();
        }
        for c in self.cursors.iter().flatten() {
            c.dispose();
        }
    }
}

/// `SdlGraphics.SdlCursor`
pub struct SdlCursor {
    surface_handle: i64,
    cursor_handle: i64,
    /// The pixels the surface points to.
    _pixels: Option<Box<[u8]>>,
}

impl Cursor for SdlCursor {
    fn dispose(&self) {
        if self.cursor_handle != 0 {
            SDL::SDL_FreeCursor(self.cursor_handle);
        }
        if self.surface_handle != 0 {
            SDL::SDL_FreeSurface(self.surface_handle);
        }
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}
