// port of: Arc-160.8/arc-core/src/arc/assets/loaders/TextureLoader.java

//! `AssetLoader` for `Texture` instances. The pixel data is loaded asynchronously. The texture is then created on the
//! rendering thread, synchronously. Passing a `TextureParameter` to
//! `AssetManager#load(String, Class, AssetLoaderParameters)` allows one to specify parameters as can be passed to the
//! various Texture constructors, e.g. filtering, whether to generate mipmaps and so on.
//! @author mzechner

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use super::asset_loader::AssetLoader;
use super::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::file_handle_resolver::FileHandleResolver;
use crate::assets::asset_descriptor::{Asset, AssetDescriptorRef, AssetRef};
use crate::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;
use crate::graphics::texture::{Texture, TextureFilter, TextureWrap};
use crate::graphics::texture_data::{self, TextureData};
use crate::struct_::seq::Seq;

impl Asset for Texture {
    const NAME: &'static str = "arc.graphics.Texture";
    const SIMPLE_NAME: &'static str = "Texture";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<Texture>().unwrap().dispose())
    }
}

#[derive(Default)]
pub struct TextureLoaderInfo {
    pub filename: String,
    pub data: Option<Box<dyn TextureData>>,
    pub texture: Option<Rc<Texture>>,
}

pub struct TextureParameter {
    pub base: AssetLoaderParameters,
    /// whether to generate mipmaps
    pub gen_mip_maps: bool,
    /// The texture to put the `TextureData` in, optional.
    pub texture: Option<Rc<Texture>>,
    /// TextureData for textures created on the fly, optional. When set, all format and genMipMaps are ignored
    /// (taken by the loader: parameters are shared)
    pub texture_data: RefCell<Option<Box<dyn TextureData>>>,
    pub min_filter: TextureFilter,
    pub mag_filter: TextureFilter,
    pub wrap_u: TextureWrap,
    pub wrap_v: TextureWrap,
}

impl Default for TextureParameter {
    fn default() -> Self {
        TextureParameter {
            base: AssetLoaderParameters::new(),
            gen_mip_maps: false,
            texture: None,
            texture_data: RefCell::new(None),
            min_filter: TextureFilter::nearest,
            mag_filter: TextureFilter::nearest,
            wrap_u: TextureWrap::clampToEdge,
            wrap_v: TextureWrap::clampToEdge,
        }
    }
}

impl TextureParameter {
    pub fn new() -> Self {
        Self::default()
    }
}

impl AssetParams for TextureParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_texture_parameter(&self) -> Option<&TextureParameter> {
        Some(self)
    }
}

pub struct TextureLoader {
    resolver: FileHandleResolver,
    pub info: TextureLoaderInfo,
}

impl TextureLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        TextureLoader { resolver, info: TextureLoaderInfo::default() }
    }

    fn param(parameter: Option<&ParamsRef>) -> Option<&TextureParameter> {
        parameter.and_then(|p| p.as_texture_parameter())
    }
}

impl AssetLoader for TextureLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        None
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for TextureLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) {
        self.info.filename = file_name.to_string();
        let param = Self::param(parameter);
        let custom = param.and_then(|p| p.texture_data.borrow_mut().take());
        match custom {
            None => {
                let mut gen_mip_maps = false;
                self.info.texture = None;

                if let Some(p) = param {
                    gen_mip_maps = p.gen_mip_maps;
                    self.info.texture = p.texture.clone();
                }

                self.info.data = Some(texture_data::load(file, gen_mip_maps));
            }
            Some(data) => {
                self.info.data = Some(data);
                self.info.texture = param.and_then(|p| p.texture.clone());
            }
        }
        let data = self.info.data.as_mut().unwrap();
        if !data.is_prepared() {
            data.prepare();
        }
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        let data = self.info.data.take().unwrap_or_else(|| panic!("NullPointerException: no texture data"));
        let texture = match self.info.texture.clone() {
            Some(texture) => {
                texture.load(data);
                texture
            }
            None => Rc::new(Texture::new_data(data)),
        };
        if let Some(p) = Self::param(parameter) {
            texture.set_filter_min_mag(p.min_filter, p.mag_filter);
            texture.set_wrap_uv(p.wrap_u, p.wrap_v);
        }
        texture
    }
}
