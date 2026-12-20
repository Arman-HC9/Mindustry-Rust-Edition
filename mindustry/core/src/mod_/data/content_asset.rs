// port of: Mindustry-160.8/core/src/mindustry/mod/data/ContentAsset.java

use std::io;

use arc_core::files::fi::Fi;
use arc_core::rt::jio::{DataInput, DataOutput};
use arc_core::util::strings::Strings;

use crate::ctype::content_type::ContentType;
use crate::mod_::data::data_asset::{DataAsset, DataAssetT};
use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data_asset_cache::DataAssetCache;

/// `ContentAsset`
pub struct ContentAsset {
    pub base: DataAsset,
    /// Content type to be parsed as.
    pub type_: ContentType,
    /// Raw string data to be parsed into JSON.
    pub data: String,
    /// Warnings encountered during deserialization.
    pub warnings: Vec<String>,
    /// Content that was loaded, if successful.
    pub content: Option<&'static dyn crate::ctype::content::ContentT>,
    /// If true, this asset failed to completely, and cannot be used.
    pub errored: bool,
}

impl ContentAsset {
    /// Note: sectors and planets can't be loaded at the moment, as custom campaigns aren't functional to begin with, and
    /// adding them would cause confusion
    pub const loadableContent: [ContentType; 6] =
        [ContentType::item, ContentType::block, ContentType::liquid, ContentType::status, ContentType::unit, ContentType::weather];

    /// `ContentAsset(String path, ContentType type, String data)`
    pub fn new(path: &str, type_: ContentType, data: &str) -> ContentAsset {
        let mut a = ContentAsset::new_empty();
        a.base.set_path(path);
        a.type_ = type_;
        a.data = data.to_string();
        a
    }

    /// `ContentAsset()`
    pub fn new_empty() -> ContentAsset {
        ContentAsset { base: DataAsset::default(), type_: ContentType::unit, data: String::new(), warnings: Vec::new(), content: None, errored: false }
    }

    /// `hashData()`
    pub fn hash_data(&self) -> String {
        format!("{}_{}", self.type_.name(), DataAssetCache::encode_hash(&Strings::sha256(&self.data)))
    }

    /// `readOverride(String path, Fi file, ContentType type)`
    pub fn read_override_type(&mut self, path: &str, file: &Fi, type_: ContentType) -> io::Result<()> {
        self.type_ = type_;
        self.base.set_path(path);
        self.data = file.read_string();
        Ok(())
    }
}

impl DataAssetT for ContentAsset {
    crate::impl_data_asset!(ContentAsset, DataAssetType::content, "ContentAsset");

    fn get_full_path(&self) -> String {
        format!("{}/{}/{}", self.get_type().folder(), self.type_.folder_name(), self.base.path)
    }

    fn get_data(&self) -> Vec<u8> {
        self.data.as_bytes().to_vec()
    }

    fn read(&mut self, stream: &mut dyn DataInput) -> io::Result<()> {
        self.type_ = ContentType::all[stream.read_short()? as usize];
        let len = stream.read_int()?;
        let mut bytes = vec![0u8; len as usize];
        stream.read_fully(&mut bytes)?;
        self.data = String::from_utf8_lossy(&bytes).into_owned();
        Ok(())
    }

    fn write(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        stream.write_short(self.type_.ordinal())?;
        let bytes = self.data.as_bytes();
        stream.write_int(bytes.len() as i32)?;
        stream.write_bytes(bytes)
    }

    fn compare_to(&self, asset: &dyn DataAssetT) -> i32 {
        if let Some(cont) = asset.as_any().downcast_ref::<ContentAsset>() {
            let cmp = self.type_.ordinal() - cont.type_.ordinal();
            if cmp != 0 {
                return cmp;
            }
        }
        let cmp = self.get_type().ordinal() - asset.get_type().ordinal();
        if cmp != 0 {
            return cmp;
        }
        arc_core::rt::java::string_compare_to(&self.base.path, &asset.base().path)
    }
}
