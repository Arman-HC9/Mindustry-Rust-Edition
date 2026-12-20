// port of: Arc-160.8/arc-core/src/arc/assets/loaders/AssetLoader.java

//! Abstract base class for asset loaders (the class of the asset and of the loading parameters are generic in Java).
//!
//! Port notes: a loader is either synchronous or asynchronous (`as_sync`/`as_async` play `instanceof`); loaders are
//! shared as [`LoaderRef`].
//! @author mzechner

use std::cell::RefCell;
use std::rc::Rc;

use super::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::file_handle_resolver::FileHandleResolver;
use super::synchronous_asset_loader::SynchronousAssetLoader;
use crate::assets::asset_descriptor::AssetDescriptorRef;
use crate::assets::asset_loader_parameters::ParamsRef;
use crate::files::fi::Fi;
use crate::struct_::seq::Seq;

pub type LoaderRef = Rc<RefCell<dyn AssetLoader>>;

pub trait AssetLoader {
    /// The [`FileHandleResolver`] used to map from plain asset names to [`Fi`] instances (set in the constructor).
    fn resolver(&self) -> &FileHandleResolver;

    /// Handle to the file, as resolved by the [`FileHandleResolver`] set on the loader.
    fn resolve(&self, file_name: &str) -> Fi {
        (self.resolver())(file_name)
    }

    /// Returns the assets this asset requires to be loaded first. This method may be called on a thread other than the GL thread.
    /// Returns other assets that the asset depends on and need to be loaded first or null if there are no dependencies.
    fn get_dependencies(&mut self, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>>;

    /// `this instanceof SynchronousAssetLoader`
    fn as_sync(&mut self) -> Option<&mut dyn SynchronousAssetLoader> {
        None
    }

    /// `this instanceof AsynchronousAssetLoader`
    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        None
    }
}
