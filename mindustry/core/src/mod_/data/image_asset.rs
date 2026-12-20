// port of: Mindustry-160.8/core/src/mindustry/mod/data/ImageAsset.java

use crate::mod_::data::data_asset::{DataAsset, DataAssetT};
use crate::mod_::data::data_asset_type::DataAssetType;

/// `ImageAsset`
pub struct ImageAsset {
    pub base: DataAsset,
}

impl ImageAsset {
    /// `ImageAsset()`
    pub fn new_empty() -> ImageAsset {
        ImageAsset { base: DataAsset::default() }
    }

    /// `ImageAsset(String path, byte[] hash)`
    pub fn new(path: &str, hash: &[u8]) -> ImageAsset {
        let mut a = ImageAsset::new_empty();
        a.base.set_path(path);
        a.base.set_hash(hash);
        a
    }

    /// `isGenerated()`
    pub fn is_generated(&self) -> bool {
        self.base.path.starts_with("generated/")
    }
}

impl DataAssetT for ImageAsset {
    crate::impl_data_asset!(ImageAsset, DataAssetType::image, "ImageAsset");
}
