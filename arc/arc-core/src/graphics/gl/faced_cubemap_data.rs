// port of: Arc-160.8/arc-core/src/arc/graphics/gl/FacedCubemapData.java

//! A FacedCubemapData holds a cubemap data definition based on a `TextureData` per face.
//! @author Vincent Bousquet

use super::pixmap_texture_data::PixmapTextureData;
use crate::files::fi::Fi;
use crate::graphics::cubemap::CubemapSide;
use crate::graphics::cubemap_data::CubemapData;
use crate::graphics::gl20::{GL_TEXTURE_CUBE_MAP_POSITIVE_X, GL_UNPACK_ALIGNMENT};
use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::{Format, Pixmap};
use crate::graphics::texture_data::{self, TextureData};
use crate::rt::nio_typed::Buffer;

pub type TextureDataBox = Box<dyn TextureData>;

pub struct FacedCubemapData {
    pub data: [Option<TextureDataBox>; 6],
}

fn pixmap_data(p: Option<Pixmap>, use_mip_maps: bool) -> Option<TextureDataBox> {
    p.map(|p| Box::new(PixmapTextureData::new(p, use_mip_maps, false)) as TextureDataBox)
}

impl Default for FacedCubemapData {
    /// Construct an empty Cubemap. Use the load(...) methods to set the texture of each side. Every side of the cubemap must be set
    /// before it can be used.
    fn default() -> Self {
        FacedCubemapData { data: Default::default() }
    }
}

impl FacedCubemapData {
    /// Construct an empty Cubemap. Use the load(...) methods to set the texture of each side. Every side of the cubemap must be set
    /// before it can be used.
    pub fn new() -> Self {
        Self::default()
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
        Self::new_data(
            pixmap_data(positive_x, use_mip_maps),
            pixmap_data(negative_x, use_mip_maps),
            pixmap_data(positive_y, use_mip_maps),
            pixmap_data(negative_y, use_mip_maps),
            pixmap_data(positive_z, use_mip_maps),
            pixmap_data(negative_z, use_mip_maps),
        )
    }

    /// Construct a Cubemap with Pixmaps for each side of the specified size.
    pub fn new_size(width: i32, height: i32, depth: i32, _format: Format) -> Self {
        let d = |w, h| Some(Box::new(PixmapTextureData::new(Pixmap::new(w, h), false, true)) as TextureDataBox);
        Self::new_data(d(depth, height), d(depth, height), d(width, depth), d(width, depth), d(width, height), d(width, height))
    }

    /// Construct a Cubemap with the specified `TextureData`'s for the sides
    pub fn new_data(
        positive_x: Option<TextureDataBox>,
        negative_x: Option<TextureDataBox>,
        positive_y: Option<TextureDataBox>,
        negative_y: Option<TextureDataBox>,
        positive_z: Option<TextureDataBox>,
        negative_z: Option<TextureDataBox>,
    ) -> Self {
        FacedCubemapData { data: [positive_x, negative_x, positive_y, negative_y, positive_z, negative_z] }
    }

    /// Loads the texture specified using the `Fi` and sets it to specified side, overwriting any previous data set to
    /// that side. Note that you need to reload through `Cubemap#load(CubemapData)` any cubemap using this data for the change
    /// to be taken in account.
    /// @param side The `CubemapSide`
    /// @param file The texture `Fi`
    pub fn load_file(&mut self, side: CubemapSide, file: &Fi) {
        self.data[side.index() as usize] = Some(texture_data::load(file, false));
    }

    /// Sets the specified side of this cubemap to the specified `Pixmap`, overwriting any previous data set to that side.
    /// Note that you need to reload through `Cubemap#load(CubemapData)` any cubemap using this data for the change to be
    /// taken in account.
    /// @param side The `CubemapSide`
    /// @param pixmap The `Pixmap`
    pub fn load_pixmap(&mut self, side: CubemapSide, pixmap: Option<Pixmap>) {
        self.data[side.index() as usize] = pixmap_data(pixmap, false);
    }

    /// @return True if all sides of this cubemap are set, false otherwise.
    pub fn is_complete(&self) -> bool {
        self.data.iter().all(Option::is_some)
    }

    /// @return The `TextureData` for the specified side, can be null if the cubemap is incomplete.
    pub fn get_texture_data(&self, side: CubemapSide) -> Option<&dyn TextureData> {
        self.data[side.index() as usize].as_deref()
    }

    fn max_of(&self, sides: [CubemapSide; 4], f: impl Fn(&dyn TextureData) -> i32) -> i32 {
        let mut v = 0;
        for side in sides {
            if let Some(d) = &self.data[side.index() as usize] {
                let tmp = f(d.as_ref());
                if tmp > v {
                    v = tmp;
                }
            }
        }
        v
    }
}

impl CubemapData for FacedCubemapData {
    fn get_width(&self) -> i32 {
        self.max_of([CubemapSide::positiveZ, CubemapSide::negativeZ, CubemapSide::positiveY, CubemapSide::negativeY], |d| d.get_width())
    }

    fn get_height(&self) -> i32 {
        self.max_of([CubemapSide::positiveZ, CubemapSide::negativeZ, CubemapSide::positiveX, CubemapSide::negativeX], |d| d.get_height())
    }

    fn is_prepared(&self) -> bool {
        false
    }

    fn prepare(&mut self) {
        if !self.is_complete() {
            panic!("ArcRuntimeException: You need to complete your cubemap data before using it");
        }
        for datum in self.data.iter_mut().flatten() {
            if !datum.is_prepared() {
                datum.prepare();
            }
        }
    }

    fn consume_cubemap_data(&mut self) {
        for (i, d) in self.data.iter_mut().enumerate() {
            let d = d.as_mut().unwrap_or_else(|| panic!("NullPointerException: cubemap side {i} is null"));
            if d.is_custom() {
                d.consume_custom_data(GL_TEXTURE_CUBE_MAP_POSITIVE_X + i as i32);
            } else {
                let mut pixmap = d.consume_pixmap().unwrap_or_else(|| panic!("NullPointerException: no pixmap"));
                let dispose_pixmap = d.dispose_pixmap();
                Gl::pixel_storei(GL_UNPACK_ALIGNMENT, 1);
                Gl::tex_image2d(
                    GL_TEXTURE_CUBE_MAP_POSITIVE_X + i as i32,
                    0,
                    pixmap.get_gl_internal_format(),
                    pixmap.width,
                    pixmap.height,
                    0,
                    pixmap.get_gl_format(),
                    pixmap.get_gl_type(),
                    Some(&pixmap.pixels as &dyn Buffer),
                );
                if dispose_pixmap {
                    pixmap.dispose();
                }
            }
        }
    }
}
