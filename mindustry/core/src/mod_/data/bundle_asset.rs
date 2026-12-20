// port of: Mindustry-160.8/core/src/mindustry/mod/data/BundleAsset.java

use arc_core::struct_::ordered_map::OrderedMap;
use arc_core::util::io::properties_utils::PropertiesUtils;
use arc_core::util::log::Log;

use crate::mod_::data::data_asset::{DataAsset, DataAssetT};
use crate::mod_::data::data_asset_type::DataAssetType;

/// `BundleAsset`
pub struct BundleAsset {
    pub base: DataAsset,
    pub cached_bundle: Option<OrderedMap<String, String>>,
}

impl Default for BundleAsset {
    fn default() -> Self {
        Self::new()
    }
}

impl BundleAsset {
    /// `BundleAsset()`
    pub fn new() -> BundleAsset {
        BundleAsset { base: DataAsset::default(), cached_bundle: None }
    }

    /// `tryLoadCache()`
    pub fn try_load_cache(&mut self) {
        if self.cached_bundle.is_some() {
            return;
        }
        let mut bundle = OrderedMap::new();
        if let Some(file) = self.base.get_cache_file() {
            let mut props = arc_core::struct_::object_map::ObjectMap::new();
            PropertiesUtils::load(&mut props, &file.read_string());
            for (k, v) in props.entries() {
                bundle.put(k.clone(), v.clone());
            }
        }
        self.cached_bundle = Some(bundle);
        let _ = Log::level();
    }
}

impl DataAssetT for BundleAsset {
    crate::impl_data_asset!(BundleAsset, DataAssetType::bundle, "BundleAsset");

    fn update_data(&mut self, data: &[u8]) {
        let hash = crate::vars::Vars::asset_cache().add(data);
        self.base.set_hash(&hash);
        self.cached_bundle = None;
    }
}
