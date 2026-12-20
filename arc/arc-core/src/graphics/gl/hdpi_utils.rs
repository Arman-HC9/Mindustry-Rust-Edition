// port of: Arc-160.8/arc-core/src/arc/graphics/gl/HdpiUtils.java

//! To deal with HDPI monitors properly, use the glViewport and glScissor functions of this class instead of directly calling
//! OpenGL yourself. The logical coordinate system provided by the operating system may not have the same resolution as the
//! actual drawing surface to which OpenGL draws, also known as the backbuffer. This class will ensure, that you pass the
//! correct values to OpenGL for any function that expects backbuffer coordinates instead of logical coordinates.
//! @author badlogic

use std::cell::Cell;

use super::hdpi_mode::HdpiMode;
use crate::core::Core;
use crate::graphics::gl_class::Gl;

thread_local! {
    static MODE: Cell<HdpiMode> = const { Cell::new(HdpiMode::logical) };
}

pub struct HdpiUtils;

impl HdpiUtils {
    /// Allows applications to override HDPI coordinate conversion for glViewport and glScissor calls.
    ///
    /// This function can be used to ignore the default behavior, for example when rendering a UI stage
    /// to an off-screen framebuffer:
    ///
    /// ```text
    /// HdpiUtils.setMode(HdpiMode.pixels);
    /// fb.begin();
    /// stage.draw();
    /// fb.end();
    /// HdpiUtils.setMode(HdpiMode.logical);
    /// ```
    /// @param mode set to HdpiMode.Pixels to ignore HDPI conversion for glViewport and glScissor functions
    pub fn set_mode(mode: HdpiMode) {
        MODE.with(|m| m.set(mode));
    }

    fn scaled() -> bool {
        let g = Core::graphics();
        MODE.with(|m| m.get()) == HdpiMode::logical
            && (g.get_width() != g.get_back_buffer_width() || g.get_height() != g.get_back_buffer_height())
    }

    /// Calls `GL20#glScissor(int, int, int, int)`, expecting the coordinates and sizes given in logical coordinates and
    /// automatically converts them to backbuffer coordinates, which may be bigger on HDPI screens.
    pub fn gl_scissor(x: i32, y: i32, width: i32, height: i32) {
        if Self::scaled() {
            Gl::scissor(Self::to_back_buffer_x(x), Self::to_back_buffer_y(y), Self::to_back_buffer_x(width), Self::to_back_buffer_y(height));
        } else {
            Gl::scissor(x, y, width, height);
        }
    }

    /// Calls `GL20#glViewport(int, int, int, int)`, expecting the coordinates and sizes given in logical coordinates and
    /// automatically converts them to backbuffer coordinates, which may be bigger on HDPI screens.
    pub fn gl_viewport(x: i32, y: i32, width: i32, height: i32) {
        if Self::scaled() {
            Gl::viewport(Self::to_back_buffer_x(x), Self::to_back_buffer_y(y), Self::to_back_buffer_x(width), Self::to_back_buffer_y(height));
        } else {
            Gl::viewport(x, y, width, height);
        }
    }

    /// Converts an x-coordinate given in backbuffer coordinates to logical screen coordinates.
    pub fn to_logical_x(back_buffer_x: i32) -> i32 {
        let g = Core::graphics();
        (back_buffer_x.wrapping_mul(g.get_width()) as f32 / g.get_back_buffer_width() as f32) as i32
    }

    /// Convers an y-coordinate given in backbuffer coordinates to logical screen coordinates
    pub fn to_logical_y(back_buffer_y: i32) -> i32 {
        let g = Core::graphics();
        (back_buffer_y.wrapping_mul(g.get_height()) as f32 / g.get_back_buffer_height() as f32) as i32
    }

    /// Converts an x-coordinate given in logical screen coordinates to backbuffer coordinates.
    pub fn to_back_buffer_x(logical_x: i32) -> i32 {
        let g = Core::graphics();
        (logical_x.wrapping_mul(g.get_back_buffer_width()) as f32 / g.get_width() as f32) as i32
    }

    /// Convers an y-coordinate given in backbuffer coordinates to logical screen coordinates
    pub fn to_back_buffer_y(logical_y: i32) -> i32 {
        let g = Core::graphics();
        (logical_y.wrapping_mul(g.get_back_buffer_height()) as f32 / g.get_height() as f32) as i32
    }
}
