// port of: Arc-160.8/arc-core/src/arc/graphics/gl/FileTextureArrayData.java

//! @author Tomski

use crate::core::Core;
use crate::files::fi::Fi;
use crate::graphics::gl30::GL_TEXTURE_2D_ARRAY;
use crate::graphics::gl_class::Gl;
use crate::graphics::texture_array_data::TextureArrayData;
use crate::graphics::texture_data::{self, TextureData};
use crate::rt::nio_typed::Buffer;

pub struct FileTextureArrayData {
    pub use_mip_maps: bool,
    texture_datas: Vec<Box<dyn TextureData>>,
    prepared: bool,
    depth: i32,
}

impl FileTextureArrayData {
    pub fn new(use_mip_maps: bool, files: &[Fi]) -> Self {
        FileTextureArrayData {
            use_mip_maps,
            depth: files.len() as i32,
            texture_datas: files.iter().map(|f| texture_data::load(f, use_mip_maps)).collect(),
            prepared: false,
        }
    }
}

impl TextureArrayData for FileTextureArrayData {
    fn is_prepared(&self) -> bool {
        self.prepared
    }

    fn prepare(&mut self) {
        let mut width = -1;
        let mut height = -1;
        for data in self.texture_datas.iter_mut() {
            data.prepare();
            if width == -1 {
                width = data.get_width();
                height = data.get_height();
                continue;
            }
            if width != data.get_width() || height != data.get_height() {
                panic!("ArcRuntimeException: Error whilst preparing TextureArray: TextureArray Textures must have equal dimensions.");
            }
        }
        self.prepared = true;
    }

    fn consume_texture_array_data(&mut self) {
        for (i, tex_data) in self.texture_datas.iter_mut().enumerate() {
            if tex_data.is_custom() {
                tex_data.consume_custom_data(GL_TEXTURE_2D_ARRAY);
            } else {
                let mut pixmap = tex_data.consume_pixmap().unwrap_or_else(|| panic!("NullPointerException: no pixmap"));
                let dispose_pixmap = tex_data.dispose_pixmap();
                Core::gl30().unwrap_or_else(|| panic!("NullPointerException: Core.gl30 is null")).gl_tex_sub_image3d(
                    GL_TEXTURE_2D_ARRAY,
                    0,
                    0,
                    0,
                    i as i32,
                    pixmap.width,
                    pixmap.height,
                    1,
                    pixmap.get_gl_internal_format(),
                    pixmap.get_gl_type(),
                    Some(&pixmap.pixels as &dyn Buffer),
                );
                if dispose_pixmap {
                    pixmap.dispose();
                }
            }
        }
    }

    fn get_width(&self) -> i32 {
        self.texture_datas[0].get_width()
    }

    fn get_height(&self) -> i32 {
        self.texture_datas[0].get_height()
    }

    fn get_depth(&self) -> i32 {
        self.depth
    }

    fn get_internal_format(&self) -> i32 {
        Gl::unsignedByte
    }

    fn get_gl_type(&self) -> i32 {
        Gl::rgba
    }
}
