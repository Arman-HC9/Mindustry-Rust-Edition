// port of: Mindustry-160.8/core/src/mindustry/mod/data/MusicAsset.java

use crate::mod_::data::data_asset::{DataAsset, DataAssetT};
use crate::mod_::data::data_asset_type::DataAssetType;

/// `MusicAsset`
pub struct MusicAsset {
    pub base: DataAsset,
}

impl Default for MusicAsset {
    fn default() -> Self {
        Self::new()
    }
}

impl MusicAsset {
    pub fn new() -> MusicAsset {
        MusicAsset { base: DataAsset::default() }
    }
}

impl DataAssetT for MusicAsset {
    crate::impl_data_asset!(MusicAsset, DataAssetType::music, "MusicAsset");
}
