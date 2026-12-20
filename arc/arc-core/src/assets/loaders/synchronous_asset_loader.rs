// port of: Arc-160.8/arc-core/src/arc/assets/loaders/SynchronousAssetLoader.java

use super::asset_loader::AssetLoader;
use crate::assets::asset_descriptor::AssetRef;
use crate::assets::asset_loader_parameters::ParamsRef;
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;

/// A loader that loads its asset at once on the main thread. Implementors return `Some(self)` from
/// [`AssetLoader::as_sync`].
pub trait SynchronousAssetLoader: AssetLoader {
    fn load(&mut self, asset_manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef;
}
