// port of: Arc-160.8/arc-core/src/arc/graphics/gl/FileTextureData.java


use crate::files::fi::Fi;
use crate::graphics::pixmap::{Format, Pixmap};
use crate::graphics::texture_data::TextureData;

pub struct FileTextureData {
    file: Fi,
    width: i32,
    height: i32,
    pixmap: Option<Pixmap>,
    use_mip_maps: bool,
    is_prepared: bool,
}

impl FileTextureData {
    pub fn new(file: Fi, preloaded_pixmap: Option<Pixmap>, use_mip_maps: bool) -> Self {
        let (mut width, mut height) = (0, 0);
        if let Some(p) = &preloaded_pixmap {
            width = p.width;
            height = p.height;
        }
        FileTextureData { file, width, height, pixmap: preloaded_pixmap, use_mip_maps, is_prepared: false }
    }

    /// `getFileHandle()`
    pub fn get_file_handle(&self) -> &Fi {
        &self.file
    }
}

impl TextureData for FileTextureData {
    fn is_prepared(&self) -> bool {
        self.is_prepared
    }

    fn prepare(&mut self) {
        if self.is_prepared {
            panic!("ArcRuntimeException: Already prepared");
        }
        if self.pixmap.is_none() {
            let p = Pixmap::new_file(&self.file);
            self.width = p.width;
            self.height = p.height;
            self.pixmap = Some(p);
        }
        self.is_prepared = true;
    }

    fn consume_pixmap(&mut self) -> Option<Pixmap> {
        if !self.is_prepared {
            panic!("ArcRuntimeException: Call prepare() before calling getPixmap()");
        }
        self.is_prepared = false;
        self.pixmap.take()
    }

    fn dispose_pixmap(&self) -> bool {
        true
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
        self.use_mip_maps
    }

    fn is_custom(&self) -> bool {
        false
    }

    fn consume_custom_data(&mut self, _target: i32) {
        panic!("ArcRuntimeException: This TextureData implementation does not upload data itself");
    }

    fn file_description(&self) -> Option<String> {
        Some(self.file.to_string())
    }
}

impl std::fmt::Display for FileTextureData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.file)
    }
}
