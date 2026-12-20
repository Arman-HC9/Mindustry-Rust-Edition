// port of: Arc-160.8/arc-core/src/arc/graphics/Cubemap.java

//! Wraps a standard OpenGL ES Cubemap. Must be disposed when it is no longer used.
//! @author Xoppa
//!
//! Port notes: like `Texture`, a `Cubemap` derefs to its `GLTexture` base and all methods take `&self`.

use std::cell::{RefCell, RefMut};
use std::ops::Deref;

use crate::core::Core;
use crate::files::fi::Fi;
use crate::graphics::cubemap_data::CubemapData;
use crate::graphics::gl::faced_cubemap_data::FacedCubemapData;
use crate::graphics::gl::pixmap_texture_data::PixmapTextureData;
use crate::graphics::gl20::*;
use crate::graphics::gl_class::Gl;
use crate::graphics::gl_texture::{GLTexture, GLTextureImpl};
use crate::graphics::pixmap::Pixmap;
use crate::graphics::texture::{TextureFilter, TextureWrap};
use crate::graphics::texture_data::{self, TextureData};
use crate::math::geom::vec3::Vec3;
use crate::math::geom::vector::Vector;

crate::java_enum! {
    /// Enum to identify each side of a Cubemap
    pub enum CubemapSide {
        /// The positive X and first side of the cubemap
        positiveX,
        /// The negative X and second side of the cubemap
        negativeX,
        /// The positive Y and third side of the cubemap
        positiveY,
        /// The negative Y and fourth side of the cubemap
        negativeY,
        /// The positive Z and fifth side of the cubemap
        positiveZ,
        /// The negative Z and sixth side of the cubemap
        negativeZ,
    }
}

impl CubemapSide {
    /// `CubemapSide.all`
    pub fn all() -> &'static [CubemapSide] {
        Self::values()
    }

    /// The zero based index of the side in the cubemap
    pub fn index(self) -> i32 {
        self.ordinal()
    }

    /// The OpenGL target (used for glTexImage2D) of the side.
    pub fn gl_enum(self) -> i32 {
        [
            GL_TEXTURE_CUBE_MAP_POSITIVE_X,
            GL_TEXTURE_CUBE_MAP_NEGATIVE_X,
            GL_TEXTURE_CUBE_MAP_POSITIVE_Y,
            GL_TEXTURE_CUBE_MAP_NEGATIVE_Y,
            GL_TEXTURE_CUBE_MAP_POSITIVE_Z,
            GL_TEXTURE_CUBE_MAP_NEGATIVE_Z,
        ][self.ordinal() as usize]
    }

    /// The up vector to target the side.
    pub fn up(self) -> Vec3 {
        let [x, y, z] = [[0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0]][self.ordinal() as usize];
        Vec3::new(x, y, z)
    }

    /// The direction vector to target the side.
    pub fn direction(self) -> Vec3 {
        let [x, y, z] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]][self.ordinal() as usize];
        Vec3::new(x, y, z)
    }

    /// @return The OpenGL target (used for glTexImage2D) of the side.
    pub fn get_gl_enum(self) -> i32 {
        self.gl_enum()
    }

    /// @return The up vector of the side.
    pub fn get_up(self, out: &mut Vec3) -> &mut Vec3 {
        out.set(&self.up())
    }

    /// @return The direction vector of the side.
    pub fn get_direction(self, out: &mut Vec3) -> &mut Vec3 {
        out.set(&self.direction())
    }
}

pub struct Cubemap {
    base: GLTexture,
    data: RefCell<Box<dyn CubemapData>>,
}

impl Deref for Cubemap {
    type Target = GLTexture;

    fn deref(&self) -> &GLTexture {
        &self.base
    }
}

impl GLTextureImpl for Cubemap {
    fn gl_texture(&self) -> &GLTexture {
        &self.base
    }

    fn get_depth(&self) -> i32 {
        0
    }
}

type TD = Box<dyn TextureData>;

impl Cubemap {
    /// Construct a Cubemap based on the given CubemapData.
    pub fn new(data: Box<dyn CubemapData>) -> Self {
        let c = Cubemap { base: GLTexture::new(GL_TEXTURE_CUBE_MAP), data: RefCell::new(data) };
        c.reload();
        c
    }

    /// Creates a cubemap from a base path: `base + "right.png"`, `left`, `top`, `bottom`, `front`, `back`.
    pub fn new_base(base: &str) -> Self {
        let f = |s: &str| Core::files().internal(&format!("{base}{s}.png"));
        Self::new_files(&f("right"), &f("left"), &f("top"), &f("bottom"), &f("front"), &f("back"))
    }

    /// Construct a Cubemap with the specified texture files for the sides, does not generate mipmaps.
    pub fn new_files(positive_x: &Fi, negative_x: &Fi, positive_y: &Fi, negative_y: &Fi, positive_z: &Fi, negative_z: &Fi) -> Self {
        Self::new_files_mipmaps(positive_x, negative_x, positive_y, negative_y, positive_z, negative_z, false)
    }

    /// Construct a Cubemap with the specified texture files for the sides, optionally generating mipmaps.
    #[allow(clippy::too_many_arguments)]
    pub fn new_files_mipmaps(
        positive_x: &Fi,
        negative_x: &Fi,
        positive_y: &Fi,
        negative_y: &Fi,
        positive_z: &Fi,
        negative_z: &Fi,
        use_mip_maps: bool,
    ) -> Self {
        Self::new_data(
            Some(texture_data::load(positive_x, use_mip_maps)),
            Some(texture_data::load(negative_x, use_mip_maps)),
            Some(texture_data::load(positive_y, use_mip_maps)),
            Some(texture_data::load(negative_y, use_mip_maps)),
            Some(texture_data::load(positive_z, use_mip_maps)),
            Some(texture_data::load(negative_z, use_mip_maps)),
        )
    }

    /// Construct a Cubemap with the specified `Pixmap`s for the sides, optionally generating mipmaps.
    #[allow(clippy::too_many_arguments)]
    pub fn new_pixmaps(
        positive_x: Option<Pixmap>,
        negative_x: Option<Pixmap>,
        positive_y: Option<Pixmap>,
        negative_y: Option<Pixmap>,
        positive_z: Option<Pixmap>,
        negative_z: Option<Pixmap>,
        use_mip_maps: bool,
    ) -> Self {
        let d = |p: Option<Pixmap>| p.map(|p| Box::new(PixmapTextureData::new(p, use_mip_maps, false)) as TD);
        Self::new_data(d(positive_x), d(negative_x), d(positive_y), d(negative_y), d(positive_z), d(negative_z))
    }

    /// Construct a Cubemap with `Pixmap`s for each side of the specified size.
    pub fn new_size(width: i32, height: i32, depth: i32) -> Self {
        let d = |w, h| Some(Box::new(PixmapTextureData::new(Pixmap::new(w, h), false, true)) as TD);
        Self::new_data(d(depth, height), d(depth, height), d(width, depth), d(width, depth), d(width, height), d(width, height))
    }

    /// Construct a Cubemap with the specified `TextureData`'s for the sides
    pub fn new_data(
        positive_x: Option<TD>,
        negative_x: Option<TD>,
        positive_y: Option<TD>,
        negative_y: Option<TD>,
        positive_z: Option<TD>,
        negative_z: Option<TD>,
    ) -> Self {
        let base = GLTexture::new(GL_TEXTURE_CUBE_MAP);
        base.min_filter.set(TextureFilter::nearest);
        base.mag_filter.set(TextureFilter::nearest);
        base.u_wrap.set(TextureWrap::clampToEdge);
        base.v_wrap.set(TextureWrap::clampToEdge);
        let data = FacedCubemapData::new_data(positive_x, negative_x, positive_y, negative_y, positive_z, negative_z);
        let c = Cubemap { base, data: RefCell::new(Box::new(data)) };
        c.reload();
        c
    }

    fn reload(&self) {
        let mut data = self.data.borrow_mut();
        if !data.is_prepared() {
            data.prepare();
        }
        self.base.width.set(data.get_width());
        self.base.height.set(data.get_height());
        self.bind();
        self.unsafe_set_filter_force(Some(self.min_filter.get()), Some(self.mag_filter.get()), true);
        self.unsafe_set_wrap_force(Some(self.u_wrap.get()), Some(self.v_wrap.get()), true);
        data.consume_cubemap_data();
        Gl::bind_texture(self.gl_target, 0);
    }

    /// Sets the sides of this cubemap to the specified `CubemapData`.
    pub fn load(&self, data: Box<dyn CubemapData>) {
        *self.data.borrow_mut() = data;
        self.reload();
    }

    pub fn get_cubemap_data(&self) -> RefMut<'_, Box<dyn CubemapData>> {
        self.data.borrow_mut()
    }

    pub fn get_depth(&self) -> i32 {
        0
    }
}
