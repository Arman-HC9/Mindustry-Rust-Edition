// port of: Arc-160.8/arc-core/src/arc/graphics/gl/MipMapTextureData.java

//! This class will load each contained TextureData to the chosen mipmap level.
//! All the mipmap levels must be defined and cannot be null.

use crate::graphics::gl_texture::GLTexture;
use crate::graphics::pixmap::{Format, Pixmap};
use crate::graphics::texture_data::TextureData;

pub struct MipMapTextureData {
    mips: Vec<Box<dyn TextureData>>,
}

impl MipMapTextureData {
    /// @param mip_map_data must be != null and its length must be >= 1
    pub fn new(mip_map_data: Vec<Box<dyn TextureData>>) -> Self {
        MipMapTextureData { mips: mip_map_data }
    }
}

impl TextureData for MipMapTextureData {
    fn is_custom(&self) -> bool {
        true
    }

    fn is_prepared(&self) -> bool {
        true
    }

    fn prepare(&mut self) {}

    fn consume_pixmap(&mut self) -> Option<Pixmap> {
        panic!("ArcRuntimeException: It's compressed, use the compressed method");
    }

    fn dispose_pixmap(&self) -> bool {
        false
    }

    fn consume_custom_data(&mut self, target: i32) {
        for (i, m) in self.mips.iter_mut().enumerate() {
            GLTexture::upload_image_data_level(target, Some(m.as_mut()), i as i32);
        }
    }

    fn get_width(&self) -> i32 {
        self.mips[0].get_width()
    }

    fn get_height(&self) -> i32 {
        self.mips[0].get_height()
    }

    fn get_format(&self) -> Format {
        self.mips[0].get_format()
    }

    fn use_mip_maps(&self) -> bool {
        false
    }
}
