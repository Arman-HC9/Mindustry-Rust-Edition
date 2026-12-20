// port of: Arc-160.8/arc-core/src/arc/assets/loaders/TextureAtlasLoader.java

//! `AssetLoader` to load `TextureAtlas` instances. Passing a `TextureAtlasParameter` to
//! `AssetManager#load(String, Class, AssetLoaderParameters)` allows to specify whether the atlas regions should be flipped
//! on the y-axis or not.
//! @author mzechner

use std::any::Any;
use std::rc::Rc;

use super::asset_loader::AssetLoader;
use super::file_handle_resolver::FileHandleResolver;
use super::synchronous_asset_loader::SynchronousAssetLoader;
use super::texture_loader::TextureParameter;
use crate::assets::asset_descriptor::{Asset, AssetDescriptor, AssetDescriptorRef, AssetRef, AssetType};
use crate::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, LoadedCallback, ParamsRef};
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;
use crate::graphics::g2d::texture_atlas::{TextureAtlas, TextureAtlasData};
use crate::graphics::texture::Texture;
use crate::struct_::seq::Seq;

impl Asset for TextureAtlas {
    const NAME: &'static str = "arc.graphics.g2d.TextureAtlas";
    const SIMPLE_NAME: &'static str = "TextureAtlas";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<TextureAtlas>().unwrap().dispose())
    }
}

#[derive(Default)]
pub struct TextureAtlasParameter {
    pub base: AssetLoaderParameters,
    /// whether to flip the texture atlas vertically
    pub flip: bool,
}

impl TextureAtlasParameter {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TextureAtlasParameter(boolean flip)`
    pub fn new_flip(flip: bool) -> Self {
        TextureAtlasParameter { base: AssetLoaderParameters::new(), flip }
    }

    /// `TextureAtlasParameter(LoadedCallback loadedCallback)`
    pub fn new_callback(loaded_callback: LoadedCallback) -> Self {
        TextureAtlasParameter { base: AssetLoaderParameters::with_callback(loaded_callback), flip: false }
    }
}

impl AssetParams for TextureAtlasParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct TextureAtlasLoader {
    resolver: FileHandleResolver,
    data: Option<TextureAtlasData>,
}

impl TextureAtlasLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        TextureAtlasLoader { resolver, data: None }
    }
}

impl AssetLoader for TextureAtlasLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, atlas_file: &Fi, parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        let img_dir = atlas_file.parent();

        let flip = parameter.and_then(|p| p.as_any().downcast_ref::<TextureAtlasParameter>()).is_some_and(|p| p.flip);
        let data = TextureAtlasData::new(atlas_file, &img_dir, flip);

        let mut dependencies = Seq::new();
        for page in data.get_pages().iter() {
            let params = TextureParameter {
                gen_mip_maps: page.use_mip_maps,
                min_filter: page.min_filter,
                mag_filter: page.mag_filter,
                ..TextureParameter::default()
            };
            dependencies.add(
                AssetDescriptor::from_file_params(page.texture_file.clone(), AssetType::of::<Texture>(), Some(Rc::new(params) as ParamsRef)).into_ref(),
            );
        }
        self.data = Some(data);
        Some(dependencies)
    }

    fn as_sync(&mut self) -> Option<&mut dyn SynchronousAssetLoader> {
        Some(self)
    }
}

impl SynchronousAssetLoader for TextureAtlasLoader {
    fn load(&mut self, asset_manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        let mut data = self.data.take().unwrap_or_else(|| panic!("NullPointerException: no atlas data"));
        for page in data.pages.items.iter_mut() {
            page.texture = Some(asset_manager.get_typed::<Texture>(&page.texture_file.path()));
        }

        Rc::new(TextureAtlas::new_data(Some(data)))
    }
}
