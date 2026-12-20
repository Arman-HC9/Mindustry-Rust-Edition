// port of: Arc-160.8/arc-core/src/arc/assets/loaders/AsynchronousAssetLoader.java

//! Base class for asynchronous [`AssetLoader`] instances. Such loaders try to load parts of an OpenGL resource, like the
//! Pixmap, on a separate thread to then load the actual resource on the thread the OpenGL context is active on.
//!
//! Port note: the "asynchronous" part runs when the `AssetManager` submits it to its executor, which the port runs
//! in place (see `asset_loading_task.rs`). Implementors return `Some(self)` from [`AssetLoader::as_async`].
//!
//! @author mzechner

use super::asset_loader::AssetLoader;
use crate::assets::asset_descriptor::AssetRef;
use crate::assets::asset_loader_parameters::ParamsRef;
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;

pub trait AsynchronousAssetLoader: AssetLoader {
    /// Loads the non-OpenGL part of the asset and injects any dependencies of the asset into the AssetManager.
    fn load_async(&mut self, manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>);

    /// Loads the OpenGL part of the asset.
    fn load_sync(&mut self, manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef;
}
