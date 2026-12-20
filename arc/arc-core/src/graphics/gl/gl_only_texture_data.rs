// port of: Arc-160.8/arc-core/src/arc/graphics/gl/GLOnlyTextureData.java

//! A `TextureData` implementation which should be used to create gl only textures. This TextureData fits perfectly for
//! FrameBuffer. The data is not managed.

use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::{Format, Pixmap};
use crate::graphics::texture_data::TextureData;

pub struct GLOnlyTextureData {
    /// width and height
    width: i32,
    height: i32,
    is_prepared: bool,
    /// properties of opengl texture
    mip_level: i32,
    internal_format: i32,
    format: i32,
    type_: i32,
}

impl GLOnlyTextureData {
    /// @see "https://www.khronos.org/opengles/sdk/docs/man/xhtml/glTexImage2D.xml"
    /// @param internal_format Specifies the internal format of the texture. Must be one of the following symbolic constants:
    /// `GL_ALPHA`, `GL_LUMINANCE`, `GL_LUMINANCE_ALPHA`, `GL_RGB`, `GL_RGBA`.
    /// @param format Specifies the format of the texel data. Must match internalformat.
    /// @param type_ Specifies the data type of the texel data.
    pub fn new(width: i32, height: i32, mip_map_level: i32, internal_format: i32, format: i32, type_: i32) -> Self {
        GLOnlyTextureData { width, height, is_prepared: false, mip_level: mip_map_level, internal_format, format, type_ }
    }
}

impl TextureData for GLOnlyTextureData {
    fn is_custom(&self) -> bool {
        true
    }

    fn is_prepared(&self) -> bool {
        self.is_prepared
    }

    fn prepare(&mut self) {
        if self.is_prepared {
            panic!("ArcRuntimeException: Already prepared");
        }
        self.is_prepared = true;
    }

    fn consume_custom_data(&mut self, target: i32) {
        Gl::tex_image2d(target, self.mip_level, self.internal_format, self.width, self.height, 0, self.format, self.type_, None);
    }

    fn consume_pixmap(&mut self) -> Option<Pixmap> {
        panic!("ArcRuntimeException: This TextureData implementation does not return a Pixmap");
    }

    fn dispose_pixmap(&self) -> bool {
        panic!("ArcRuntimeException: This TextureData implementation does not return a Pixmap");
    }

    fn get_width(&self) -> i32 {
        self.width
    }

    fn get_height(&self) -> i32 {
        self.height
    }

    fn get_format(&self) -> Format {
        Format::rgba8888
    }

    fn use_mip_maps(&self) -> bool {
        false
    }
}
