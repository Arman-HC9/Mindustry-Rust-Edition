// port of: Arc-160.8/extensions/tiled/src/arc/maps/loaders/ImageResolver.java

//! Resolves an image by a string, wrapper around a Map or AssetManager to load maps either directly or via
//! AssetManager.
//! @author mzechner

use std::rc::Rc;

use arc_core::assets::asset_manager::AssetManager;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::texture::Texture;
use arc_core::struct_::object_map::ObjectMap;

pub trait ImageResolver {
    /// @param name of the image
    /// @return the Texture storing the image or null
    fn get_image(&self, name: &str) -> TextureRegion;
}

pub struct DirectImageResolver {
    images: ObjectMap<String, Rc<Texture>>,
}

impl DirectImageResolver {
    pub fn new(images: ObjectMap<String, Rc<Texture>>) -> Self {
        DirectImageResolver { images }
    }
}

impl ImageResolver for DirectImageResolver {
    fn get_image(&self, name: &str) -> TextureRegion {
        let texture = self.images.get(&name.to_string()).unwrap_or_else(|| panic!("NullPointerException: no image {name}"));
        TextureRegion::new_texture(texture)
    }
}

pub struct AssetManagerImageResolver<'a> {
    asset_manager: &'a AssetManager,
}

impl<'a> AssetManagerImageResolver<'a> {
    pub fn new(asset_manager: &'a AssetManager) -> Self {
        AssetManagerImageResolver { asset_manager }
    }
}

impl ImageResolver for AssetManagerImageResolver<'_> {
    fn get_image(&self, name: &str) -> TextureRegion {
        TextureRegion::new_texture(&self.asset_manager.get_typed::<Texture>(name))
    }
}

pub struct TextureAtlasImageResolver {
    atlas: Rc<TextureAtlas>,
}

impl TextureAtlasImageResolver {
    pub fn new(atlas: Rc<TextureAtlas>) -> Self {
        TextureAtlasImageResolver { atlas }
    }
}

impl ImageResolver for TextureAtlasImageResolver {
    fn get_image(&self, name: &str) -> TextureRegion {
        self.atlas.find(name)
    }
}
