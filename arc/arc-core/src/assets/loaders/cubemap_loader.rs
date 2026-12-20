// port of: Arc-160.8/arc-core/src/arc/assets/loaders/CubemapLoader.java

//! `AssetLoader` for `Cubemap` instances. The pixel data is loaded asynchronously. The texture is then created on the
//! rendering thread, synchronously. Passing a `CubemapParameter` to
//! `AssetManager#load(String, Class, AssetLoaderParameters)` allows one to specify parameters as can be passed to the
//! various Cubemap constructors, e.g. filtering and so on.
//! @author mzechner, Vincent Bousquet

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
use crate::graphics::cubemap::Cubemap;
use crate::graphics::cubemap_data::CubemapData;
use crate::graphics::pixmap::Format;
use crate::graphics::texture::{TextureFilter, TextureWrap};
use crate::struct_::seq::Seq;

impl Asset for Cubemap {
    const NAME: &'static str = "arc.graphics.Cubemap";
    const SIMPLE_NAME: &'static str = "Cubemap";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<Cubemap>().unwrap().dispose())
    }
}

#[derive(Default)]
pub struct CubemapLoaderInfo {
    pub filename: String,
    pub data: Option<Box<dyn CubemapData>>,
    pub cubemap: Option<Rc<Cubemap>>,
}

pub struct CubemapParameter {
    pub base: AssetLoaderParameters,
    /// the format of the final Texture. Uses the source images format if null
    pub format: Option<Format>,
    /// The texture to put the `TextureData` in, optional.
    pub cubemap: Option<Rc<Cubemap>>,
    /// CubemapData for textures created on the fly, optional. When set, all format and genMipMaps are ignored
    /// (taken by the loader: parameters are shared)
    pub cubemap_data: RefCell<Option<Box<dyn CubemapData>>>,
    pub min_filter: TextureFilter,
    pub mag_filter: TextureFilter,
    pub wrap_u: TextureWrap,
    pub wrap_v: TextureWrap,
}

impl Default for CubemapParameter {
    fn default() -> Self {
        CubemapParameter {
            base: AssetLoaderParameters::new(),
            format: None,
            cubemap: None,
            cubemap_data: RefCell::new(None),
            min_filter: TextureFilter::nearest,
            mag_filter: TextureFilter::nearest,
            wrap_u: TextureWrap::clampToEdge,
            wrap_v: TextureWrap::clampToEdge,
        }
    }
}

impl AssetParams for CubemapParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct CubemapLoader {
    resolver: FileHandleResolver,
    pub info: CubemapLoaderInfo,
}

impl CubemapLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        CubemapLoader { resolver, info: CubemapLoaderInfo::default() }
    }

    fn param(parameter: Option<&ParamsRef>) -> Option<&CubemapParameter> {
        parameter.and_then(|p| p.as_any().downcast_ref::<CubemapParameter>())
    }
}

impl AssetLoader for CubemapLoader {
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

impl AsynchronousAssetLoader for CubemapLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, file_name: &str, _file: &Fi, parameter: Option<&ParamsRef>) {
        self.info.filename = file_name.to_string();
        let param = Self::param(parameter);
        let custom = param.and_then(|p| p.cubemap_data.borrow_mut().take());
        match custom {
            None => {
                // (Java leaves `info.data` as it was here: there is no file format for cubemap data)
                self.info.cubemap = None;
                if let Some(p) = param {
                    self.info.cubemap = p.cubemap.clone();
                }
            }
            Some(data) => {
                self.info.data = Some(data);
                self.info.cubemap = param.and_then(|p| p.cubemap.clone());
            }
        }
        let data = self.info.data.as_mut().unwrap_or_else(|| panic!("NullPointerException: no cubemap data"));
        if !data.is_prepared() {
            data.prepare();
        }
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        let data = self.info.data.take().unwrap_or_else(|| panic!("NullPointerException: no cubemap data"));
        let cubemap = match self.info.cubemap.clone() {
            Some(cubemap) => {
                cubemap.load(data);
                cubemap
            }
            None => Rc::new(Cubemap::new(data)),
        };
        if let Some(p) = Self::param(parameter) {
            cubemap.set_filter_min_mag(p.min_filter, p.mag_filter);
            cubemap.set_wrap_uv(p.wrap_u, p.wrap_v);
        }
        cubemap
    }
}
