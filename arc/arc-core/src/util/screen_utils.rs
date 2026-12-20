// port of: Arc-160.8/arc-core/src/arc/util/ScreenUtils.java

//! Class with static helper methods related to currently bound OpenGL frame buffer, including access to the current OpenGL
//! FrameBuffer. These methods can be used to get the entire screen content or a portion thereof.
//! @author espitz

use std::rc::Rc;

use crate::core::Core;
use crate::files::fi::Fi;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::Pixmap;
use crate::graphics::pixmap_io::PixmapIO;
use crate::graphics::texture::Texture;
use crate::math::mathf::Mathf;
use crate::rt::nio_typed::Buffer;
use crate::util::buffers::Buffers;

pub struct ScreenUtils;

impl ScreenUtils {
    /// `saveScreenshot(Fi file)`
    pub fn save_screenshot(file: &Fi) {
        let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
        Self::save_screenshot_area(file, 0, 0, w, h);
    }

    /// `saveScreenshot(Fi file, int x, int y, int width, int height)`
    pub fn save_screenshot_area(file: &Fi, x: i32, y: i32, width: i32, height: i32) {
        let mut pixmap = Self::get_frame_buffer_pixmap_flip(x, y, width, height, true);
        PixmapIO::write_png(file, &pixmap);
        pixmap.dispose();
    }

    /// Returns the default framebuffer contents as a `TextureRegion` with a width and height equal to the current screen
    /// size. The base `Texture` always has `Mathf#nextPowerOfTwo` dimensions and RGBA8888 `Format`.
    /// The texture is not managed and has to be reloaded manually on a context loss.
    /// The returned TextureRegion is flipped along the Y axis by default.
    pub fn get_frame_buffer_texture() -> TextureRegion {
        let w = Core::graphics().get_back_buffer_width();
        let h = Core::graphics().get_back_buffer_height();
        Self::get_frame_buffer_texture_area(0, 0, w, h)
    }

    /// Returns a portion of the default framebuffer contents specified by x, y, width and height as a `TextureRegion` with
    /// the same dimensions. The base `Texture` always has `Mathf#nextPowerOfTwo` dimensions and RGBA8888
    /// `Format`. This texture is not managed and has to be reloaded
    /// manually on a context loss. If the width and height specified are larger than the framebuffer dimensions, the Texture will
    /// be padded accordingly. Pixels that fall outside of the current screen will have RGBA values of 0.
    /// @param x the x position of the framebuffer contents to capture
    /// @param y the y position of the framebuffer contents to capture
    /// @param w the width of the framebuffer contents to capture
    /// @param h the height of the framebuffer contents to capture
    pub fn get_frame_buffer_texture_area(x: i32, y: i32, w: i32, h: i32) -> TextureRegion {
        let pot_w = Mathf::next_power_of_two(w);
        let pot_h = Mathf::next_power_of_two(h);

        let mut pixmap = Self::get_frame_buffer_pixmap(x, y, w, h);
        let mut pot_pixmap = Pixmap::new(pot_w, pot_h);
        pot_pixmap.draw_at(&pixmap, 0, 0);
        let texture = Rc::new(Texture::new_pixmap(&pot_pixmap));
        let texture_region = TextureRegion::new_texture_xywh(&texture, 0, h, w, -h);
        pot_pixmap.dispose();
        pixmap.dispose();

        texture_region
    }

    /// `getFrameBufferPixmap(int x, int y, int w, int h)`
    pub fn get_frame_buffer_pixmap(x: i32, y: i32, w: i32, h: i32) -> Pixmap {
        Gl::pixel_storei(Gl::packAlignment, 1);

        let pixmap = Pixmap::new(w, h);
        Gl::read_pixels(x, y, w, h, Gl::rgba, Gl::unsignedByte, Some(&pixmap.pixels as &dyn Buffer));
        pixmap
    }

    /// `getFrameBufferPixmap(int x, int y, int w, int h, boolean flip)`
    pub fn get_frame_buffer_pixmap_flip(x: i32, y: i32, w: i32, h: i32, flip: bool) -> Pixmap {
        let lines = Self::get_frame_buffer_pixels_area(x, y, w, h, flip);
        let mut pixmap = Pixmap::new(w, h);
        Buffers::copy_bytes(&lines, 0, &mut pixmap.pixels, lines.len() as i32);
        pixmap
    }

    /// Returns the default framebuffer contents as a byte[] array with a length equal to screen width * height * 4. The byte[] will
    /// always contain RGBA8888 data. Because of differences in screen and image origins the framebuffer contents should be flipped
    /// along the Y axis if you intend save them to disk as a bitmap. Flipping is not a cheap operation, so use this functionality
    /// wisely.
    /// @param flipY whether to flip pixels along Y axis
    pub fn get_frame_buffer_pixels(flip_y: bool) -> Vec<u8> {
        let w = Core::graphics().get_back_buffer_width();
        let h = Core::graphics().get_back_buffer_height();
        Self::get_frame_buffer_pixels_area(0, 0, w, h, flip_y)
    }

    /// Returns a portion of the default framebuffer contents specified by x, y, width and height, as a byte[] array with a length
    /// equal to the specified width * height * 4. The byte[] will always contain RGBA8888 data. If the width and height specified
    /// are larger than the framebuffer dimensions, the Texture will be padded accordingly. Pixels that fall outside of the current
    /// screen will have RGBA values of 0. Because of differences in screen and image origins the framebuffer contents should be
    /// flipped along the Y axis if you intend save them to disk as a bitmap. Flipping is not a cheap operation, so use this
    /// functionality wisely.
    /// @param flipY whether to flip pixels along Y axis
    pub fn get_frame_buffer_pixels_area(x: i32, y: i32, w: i32, h: i32, flip_y: bool) -> Vec<u8> {
        Gl::pixel_storei(Gl::packAlignment, 1);
        let mut pixels = Buffers::new_byte_buffer(w * h * 4);
        Gl::read_pixels(x, y, w, h, Gl::rgba, Gl::unsignedByte, Some(&pixels as &dyn Buffer));
        let num_bytes = (w * h * 4) as usize;
        let mut lines = vec![0u8; num_bytes];
        if flip_y {
            let num_bytes_per_line = w * 4;
            for i in 0..h {
                pixels.set_position((h - i - 1) * num_bytes_per_line);
                pixels.get_bytes_range(&mut lines, i * num_bytes_per_line, num_bytes_per_line);
            }
        } else {
            pixels.clear();
            pixels.get_bytes(&mut lines);
        }
        lines
    }
}
