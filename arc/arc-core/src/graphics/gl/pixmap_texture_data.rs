// port of: Arc-160.8/arc-core/src/arc/graphics/gl/PixmapTextureData.java

use crate::graphics::pixmap::{Format, Pixmap};
use crate::graphics::texture_data::TextureData;

pub struct PixmapTextureData {
    pixmap: Pixmap,
    use_mip_maps: bool,
    dispose_pixmap: bool,
}

impl PixmapTextureData {
    pub fn new(pixmap: Pixmap, use_mip_maps: bool, dispose_pixmap: bool) -> Self {
        PixmapTextureData { pixmap, use_mip_maps, dispose_pixmap }
    }
}

impl TextureData for PixmapTextureData {
    fn dispose_pixmap(&self) -> bool {
        self.dispose_pixmap
    }

    fn consume_pixmap(&mut self) -> Option<Pixmap> {
        Some(self.pixmap.share())
    }

    fn get_width(&self) -> i32 {
        self.pixmap.width
    }

    fn get_height(&self) -> i32 {
        self.pixmap.height
    }

    fn get_format(&self) -> Format {
        Format::rgba8888
    }

    fn use_mip_maps(&self) -> bool {
        self.use_mip_maps
    }

    fn is_custom(&self) -> bool {
        false
    }

    fn consume_custom_data(&mut self, _target: i32) {
        panic!("ArcRuntimeException: This TextureData implementation does not upload data itself");
    }

    fn is_prepared(&self) -> bool {
        true
    }

    fn prepare(&mut self) {
        panic!("ArcRuntimeException: prepare() must not be called on a PixmapTextureData instance as it is already prepared.");
    }
}
