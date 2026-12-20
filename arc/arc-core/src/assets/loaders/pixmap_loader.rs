// port of: Arc-160.8/arc-core/src/arc/assets/loaders/PixmapLoader.java

//! `AssetLoader` for `Pixmap` instances. The Pixmap is loaded asynchronously.
//! @author mzechner

use std::any::Any;
use std::rc::Rc;

use super::asset_loader::AssetLoader;
use super::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::file_handle_resolver::FileHandleResolver;
use crate::assets::asset_descriptor::{Asset, AssetDescriptorRef, AssetRef};
use crate::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;
use crate::graphics::pixmap::Pixmap;
use crate::struct_::seq::Seq;

impl Asset for Pixmap {
    const NAME: &'static str = "arc.graphics.Pixmap";
    const SIMPLE_NAME: &'static str = "Pixmap";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        // (the asset is shared: disposing a second reference releases the pixmap for all of them)
        Some(|a| a.downcast_ref::<Pixmap>().unwrap().share().dispose())
    }
}

#[derive(Default)]
pub struct PixmapParameter {
    pub base: AssetLoaderParameters,
}

impl AssetParams for PixmapParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct PixmapLoader {
    resolver: FileHandleResolver,
    pixmap: Option<Pixmap>,
}

impl PixmapLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        PixmapLoader { resolver, pixmap: None }
    }
}

impl AssetLoader for PixmapLoader {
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

impl AsynchronousAssetLoader for PixmapLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, file: &Fi, _parameter: Option<&ParamsRef>) {
        self.pixmap = None;
        self.pixmap = Some(Pixmap::new_file(file));
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        let pixmap = self.pixmap.take().unwrap_or_else(|| panic!("NullPointerException: no pixmap"));
        Rc::new(pixmap)
    }
}
