// port of: Arc-160.8/arc-core/src/arc/assets/Loadable.java

//! A custom 'asset' that knows how to load itself (see `AssetManager::load_loadable`).

use super::asset_descriptor::AssetDescriptorRef;
use crate::struct_::seq::Seq;

pub trait Loadable {
    fn load_async(&self) {}

    fn load_sync(&self) {}

    /// `getClass().getSimpleName()` by default.
    fn get_name(&self) -> String;

    fn get_dependencies(&self) -> Option<Seq<AssetDescriptorRef>> {
        None
    }
}
