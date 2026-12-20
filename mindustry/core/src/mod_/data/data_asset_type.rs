// port of: Mindustry-160.8/core/src/mindustry/mod/data/DataAssetType.java

use arc_core::core::Core;

use crate::mod_::data::data_asset::DataAssetT;

arc_core::java_enum! {
    /// `DataAssetType`
    pub enum DataAssetType {
        patch,
        content,
        bundle,
        image,
        sound,
        music,
    }
}

impl DataAssetType {
    /// `folder`
    pub fn folder(&self) -> &'static str {
        match self {
            DataAssetType::patch => "patches",
            DataAssetType::content => "content",
            DataAssetType::bundle => "bundles",
            DataAssetType::image => "sprites",
            DataAssetType::sound => "sounds",
            DataAssetType::music => "music",
        }
    }

    /// `extensions`
    pub fn extensions(&self) -> &'static [&'static str] {
        match self {
            DataAssetType::patch | DataAssetType::content => &["json", "hjson", "json5"],
            DataAssetType::bundle => &["properties"],
            DataAssetType::image => &["png"],
            DataAssetType::sound | DataAssetType::music => &["mp3", "ogg"],
        }
    }

    /// `embedded`
    pub fn embedded(&self) -> bool {
        matches!(self, DataAssetType::patch | DataAssetType::content)
    }

    /// `all`
    pub fn all() -> &'static [DataAssetType] {
        &[DataAssetType::patch, DataAssetType::content, DataAssetType::bundle, DataAssetType::image, DataAssetType::sound, DataAssetType::music]
    }

    /// `create()`
    pub fn create(&self) -> Box<dyn DataAssetT> {
        use crate::mod_::data::*;
        match self {
            DataAssetType::patch => Box::new(patch_asset::PatchAsset::new_empty()),
            DataAssetType::content => Box::new(content_asset::ContentAsset::new_empty()),
            DataAssetType::bundle => Box::new(bundle_asset::BundleAsset::new()),
            DataAssetType::image => Box::new(image_asset::ImageAsset::new_empty()),
            DataAssetType::sound => Box::new(sound_asset::SoundAsset::new()),
            DataAssetType::music => Box::new(music_asset::MusicAsset::new()),
        }
    }

    /// `localized()`
    pub fn localized(&self) -> String {
        Core::bundle().get(&format!("asset.{}", self.name()))
    }
}
