// port of: Arc-160.8/arc-core/src/arc/assets/loaders/CustomLoader.java

//! A loader for a one-time 'asset' that knows how to load itself (`AssetManager.loadRun`).
//!
//! Port notes: the abstract `loadAsync` and the overriding `loadSync` of the anonymous subclasses are the
//! `load_async_fn`/`load_sync_fn` closures (`loadSync` runs `load_sync_fn`, then the base behavior). The asset that
//! `loadSync` returns is the loader itself in Java; here it is a [`CustomLoaded`] marker.

use std::any::Any;
use std::rc::Rc;

use super::asset_loader::AssetLoader;
use super::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::file_handle_resolver::{FileHandleResolver, internal_resolver};
use crate::assets::asset_descriptor::{AssetDescriptorRef, AssetRef};
use crate::assets::asset_loader_parameters::ParamsRef;
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;
use crate::struct_::seq::Seq;

/// The asset produced by a [`CustomLoader`] (Java: the loader object).
pub struct CustomLoaded;

pub struct CustomLoader {
    resolver: FileHandleResolver,
    pub loaded: Rc<dyn Fn()>,
    pub load_async_fn: Box<dyn FnMut()>,
    pub load_sync_fn: Box<dyn FnMut()>,
}

impl CustomLoader {
    /// `new CustomLoader(){ loadAsync(...){ load_async } }` (resolves with `Core.files::internal`).
    pub fn new(load_async: impl FnMut() + 'static) -> Self {
        CustomLoader { resolver: internal_resolver(), loaded: Rc::new(|| {}), load_async_fn: Box::new(load_async), load_sync_fn: Box::new(|| {}) }
    }
}

impl AssetLoader for CustomLoader {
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

impl AsynchronousAssetLoader for CustomLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) {
        (self.load_async_fn)();
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        (self.load_sync_fn)();
        (self.loaded)();
        Rc::new(CustomLoaded) as Rc<dyn Any>
    }
}
