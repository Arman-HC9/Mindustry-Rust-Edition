// port of: Arc-160.8/arc-core/src/arc/graphics/TextureArray.java

//! Open GLES wrapper for TextureArray
//! @author Tomski

use std::cell::RefCell;
use std::ops::Deref;

use crate::core::Core;
use crate::files::fi::Fi;
use crate::graphics::gl::file_texture_array_data::FileTextureArrayData;
use crate::graphics::gl30::GL_TEXTURE_2D_ARRAY;
use crate::graphics::gl_class::Gl;
use crate::graphics::gl_texture::{GLTexture, GLTextureImpl};
use crate::graphics::texture_array_data::TextureArrayData;

pub struct TextureArray {
    base: GLTexture,
    data: RefCell<Box<dyn TextureArrayData>>,
}

impl Deref for TextureArray {
    type Target = GLTexture;

    fn deref(&self) -> &GLTexture {
        &self.base
    }
}

impl GLTextureImpl for TextureArray {
    fn gl_texture(&self) -> &GLTexture {
        &self.base
    }

    fn get_depth(&self) -> i32 {
        self.data.borrow().get_depth()
    }
}

impl TextureArray {
    /// `TextureArray(String... internalPaths)`
    pub fn new_internal(internal_paths: &[&str]) -> Self {
        Self::new_files(&Self::get_internal_handles(internal_paths))
    }

    /// `TextureArray(Fi... files)`
    pub fn new_files(files: &[Fi]) -> Self {
        Self::new_files_mipmaps(false, files)
    }

    /// `TextureArray(boolean useMipMaps, Fi... files)`
    pub fn new_files_mipmaps(use_mip_maps: bool, files: &[Fi]) -> Self {
        Self::new(Box::new(FileTextureArrayData::new(use_mip_maps, files)))
    }

    pub fn new(data: Box<dyn TextureArrayData>) -> Self {
        let base = GLTexture::with_handle(GL_TEXTURE_2D_ARRAY, Gl::gen_texture());

        if Core::gl30().is_none() {
            panic!("ArcRuntimeException: TextureArray requires a device running with GLES 3.0 compatibilty");
        }

        let t = TextureArray { base, data: RefCell::new(data) };
        t.load();
        t
    }

    fn get_internal_handles(internal_paths: &[&str]) -> Vec<Fi> {
        internal_paths.iter().map(|p| Core::files().internal(p)).collect()
    }

    fn load(&self) {
        let mut data = self.data.borrow_mut();
        self.base.width.set(data.get_width());
        self.base.height.set(data.get_height());
        self.bind();
        Core::gl30().unwrap().gl_tex_image3d(
            GL_TEXTURE_2D_ARRAY,
            0,
            data.get_internal_format(),
            data.get_width(),
            data.get_height(),
            data.get_depth(),
            0,
            data.get_internal_format(),
            data.get_gl_type(),
            None,
        );

        if !data.is_prepared() {
            data.prepare();
        }

        data.consume_texture_array_data();

        self.set_filter_min_mag(self.min_filter.get(), self.mag_filter.get());
        self.set_wrap_uv(self.u_wrap.get(), self.v_wrap.get());
        Gl::bind_texture(self.gl_target, 0);
    }

    pub fn get_depth(&self) -> i32 {
        self.data.borrow().get_depth()
    }
}
