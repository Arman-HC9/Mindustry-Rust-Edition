// port of: Arc-160.8/arc-core/src/arc/graphics/Texture.java

//! A Texture wraps a standard OpenGL ES texture.
//!
//! A Texture can be managed. If the OpenGL context is lost all managed textures get invalidated. This happens when a user
//! switches to another application or receives an incoming call. Managed textures get reloaded automatically.
//!
//! A Texture has to be bound via the `bind()` method in order for it to be applied to geometry.
//!
//! A Texture must be disposed when it is no longer used.
//!
//! Port notes: a Java `Texture` reference is an `Rc<Texture>`; all methods take `&self`. Constructors taking a
//! `Pixmap` keep a shared reference to it (`Pixmap::share()`), like the Java object reference.

use std::cell::{RefCell, RefMut};
use std::ops::Deref;

use crate::core::Core;
use crate::files::fi::Fi;
use crate::graphics::gl::pixmap_texture_data::PixmapTextureData;
use crate::graphics::gl20::*;
use crate::graphics::gl_class::Gl;
use crate::graphics::gl_texture::{GLTexture, GLTextureImpl};
use crate::graphics::pixmap::Pixmap;
use crate::graphics::texture_data::{self, TextureData};
use crate::rt::nio_typed::Buffer;

crate::java_enum! {
    pub enum TextureFilter {
        nearest,
        linear,
        mipMap,
        mipMapNearestNearest,
        mipMapLinearNearest,
        mipMapNearestLinear,
        mipMapLinearLinear,
    }
}

impl TextureFilter {
    /// `TextureFilter.all`
    pub fn all() -> &'static [TextureFilter] {
        Self::values()
    }

    /// `glEnum`
    pub fn gl_enum(self) -> i32 {
        match self {
            TextureFilter::nearest => GL_NEAREST,
            TextureFilter::linear => GL_LINEAR,
            TextureFilter::mipMap => GL_LINEAR_MIPMAP_LINEAR,
            TextureFilter::mipMapNearestNearest => GL_NEAREST_MIPMAP_NEAREST,
            TextureFilter::mipMapLinearNearest => GL_LINEAR_MIPMAP_NEAREST,
            TextureFilter::mipMapNearestLinear => GL_NEAREST_MIPMAP_LINEAR,
            TextureFilter::mipMapLinearLinear => GL_LINEAR_MIPMAP_LINEAR,
        }
    }

    pub fn is_mip_map(self) -> bool {
        self.gl_enum() != GL_NEAREST && self.gl_enum() != GL_LINEAR
    }
}

crate::java_enum! {
    pub enum TextureWrap {
        mirroredRepeat,
        clampToEdge,
        repeat,
    }
}

impl TextureWrap {
    /// `TextureWrap.all`
    pub fn all() -> &'static [TextureWrap] {
        Self::values()
    }

    pub fn get_gl_enum(self) -> i32 {
        match self {
            TextureWrap::mirroredRepeat => GL_MIRRORED_REPEAT,
            TextureWrap::clampToEdge => GL_CLAMP_TO_EDGE,
            TextureWrap::repeat => GL_REPEAT,
        }
    }
}

pub struct Texture {
    pub base: GLTexture,
    data: RefCell<Option<Box<dyn TextureData>>>,
}

impl Deref for Texture {
    type Target = GLTexture;
    fn deref(&self) -> &GLTexture {
        &self.base
    }
}

impl std::fmt::Debug for Texture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string_java())
    }
}

impl Texture {
    /// `Texture(Pixmap pixmap)`
    /// `Texture(String internalPath)`
    pub fn new_path(internal_path: &str) -> Self {
        Self::new_file(&Core::files().internal(internal_path))
    }

    /// `Texture(Fi file)`
    pub fn new_file(file: &Fi) -> Self {
        Self::new_file_mipmaps(file, false)
    }

    /// `Texture(Fi file, boolean useMipMaps)`
    pub fn new_file_mipmaps(file: &Fi, use_mip_maps: bool) -> Self {
        Self::new_data(texture_data::load(file, use_mip_maps))
    }

    pub fn new_pixmap(pixmap: &Pixmap) -> Self {
        Self::new_data(Box::new(PixmapTextureData::new(pixmap.share(), false, false)))
    }

    /// `Texture(Pixmap pixmap, boolean useMipMaps)`
    pub fn new_pixmap_mipmaps(pixmap: &Pixmap, use_mip_maps: bool) -> Self {
        Self::new_data(Box::new(PixmapTextureData::new(pixmap.share(), use_mip_maps, false)))
    }

    /// `Texture(int width, int height)`
    pub fn new_size(width: i32, height: i32) -> Self {
        Self::new_data(Box::new(PixmapTextureData::new(Pixmap::new(width, height), false, true)))
    }

    /// `Texture(TextureData data)`
    pub fn new_data(data: Box<dyn TextureData>) -> Self {
        Self::new_target(GL_TEXTURE_2D, Gl::gen_texture(), data)
    }

    /// `protected Texture()`
    fn new_empty() -> Self {
        Texture { base: GLTexture::with_handle(0, 0), data: RefCell::new(None) }
    }

    /// `protected Texture(int glTarget, int glHandle, TextureData data)`
    pub fn new_target(gl_target: i32, gl_handle: i32, data: Box<dyn TextureData>) -> Self {
        let t = Texture { base: GLTexture::with_handle(gl_target, gl_handle), data: RefCell::new(None) };
        t.load(data);
        t
    }

    /// Creates a texture without uploading anything (no GL handle).
    pub fn create_empty(data: Option<Box<dyn TextureData>>) -> Self {
        let tex = Self::new_empty();
        *tex.data.borrow_mut() = data;
        tex
    }

    pub fn load(&self, data: Box<dyn TextureData>) {
        self.base.width.set(data.get_width());
        self.base.height.set(data.get_height());
        let mut slot = self.data.borrow_mut();
        *slot = Some(data);
        let data = slot.as_mut().unwrap();

        if !data.is_prepared() {
            data.prepare();
        }

        self.bind();
        GLTexture::upload_image_data(Gl::texture2d, Some(data.as_mut()));

        self.unsafe_set_filter_force(Some(self.min_filter.get()), Some(self.mag_filter.get()), true);
        self.unsafe_set_wrap_force(Some(self.u_wrap.get()), Some(self.v_wrap.get()), true);
        Gl::bind_texture(self.gl_target, 0);
    }

    /// Draws the given `Pixmap` to the texture at position x, y. No clipping is performed so you have to make sure that you
    /// draw only inside the texture region. Note that this will only draw to mipmap level 0!
    pub fn draw(&self, pixmap: &Pixmap) {
        self.draw_at(pixmap, 0, 0);
    }

    /// `draw(Pixmap pixmap, int x, int y)`
    pub fn draw_at(&self, pixmap: &Pixmap, x: i32, y: i32) {
        self.bind();
        Gl::tex_sub_image2d(self.gl_target, 0, x, y, pixmap.width, pixmap.height, pixmap.get_gl_format(), pixmap.get_gl_type(), Some(&pixmap.pixels as &dyn Buffer));
    }

    pub fn get_depth(&self) -> i32 {
        0
    }

    /// `getTextureData()`
    pub fn get_texture_data(&self) -> RefMut<'_, Option<Box<dyn TextureData>>> {
        self.data.borrow_mut()
    }

    pub fn is_disposed(&self) -> bool {
        self.gl_handle.get() == 0
    }

    /// Java `toString()`: the file name for file-backed textures, `Object.toString()` otherwise.
    pub fn to_string_java(&self) -> String {
        if let Some(d) = self.data.borrow().as_ref() {
            if let Some(s) = d.file_description() {
                return s;
            }
        }
        format!("arc.graphics.Texture@{:x}", self as *const Texture as usize as u32)
    }
}

impl GLTextureImpl for Texture {
    fn gl_texture(&self) -> &GLTexture {
        &self.base
    }

    fn get_depth(&self) -> i32 {
        0
    }
}

impl crate::util::disposable::Disposable for Texture {
    fn dispose(&mut self) {
        self.base.dispose();
    }

    fn is_disposed(&self) -> bool {
        Texture::is_disposed(self)
    }
}
