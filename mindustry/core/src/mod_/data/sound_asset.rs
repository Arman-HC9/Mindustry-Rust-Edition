// port of: Mindustry-160.8/core/src/mindustry/mod/data/SoundAsset.java

use crate::mod_::data::data_asset::{DataAsset, DataAssetT};
use crate::mod_::data::data_asset_type::DataAssetType;

/// `SoundAsset`
pub struct SoundAsset {
    pub base: DataAsset,
}

impl Default for SoundAsset {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundAsset {
    pub fn new() -> SoundAsset {
        SoundAsset { base: DataAsset::default() }
    }
}

impl DataAssetT for SoundAsset {
    crate::impl_data_asset!(SoundAsset, DataAssetType::sound, "SoundAsset");
}
