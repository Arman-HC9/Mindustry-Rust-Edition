// port of: Mindustry-160.8/core/src/mindustry/mod/data/DataAsset.java

//! Port notes: Java's subclasses (`PatchAsset`, `ContentAsset`, ...) embed this base struct (`DataAsset`) and implement
//! the trait `DataAssetT`, whose default methods are the base-class behaviour. Assets are shared as
//! `DataAssetRef = Rc<RefCell<dyn DataAssetT>>`.

use std::any::Any;
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::rt::jio::{DataInput, DataOutput};
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;

use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data_asset_cache::DataAssetCache;
use crate::vars::Vars;

pub type DataAssetRef = Rc<RefCell<dyn DataAssetT>>;

/// Abstract class for a kind of asset used in a data asset modification (the fields of `DataAsset`).
#[derive(Default)]
pub struct DataAsset {
    /// set by the server to force content files to point to a specific folder
    pub override_cache_file: Option<Fi>,
    /// File path, including name and extension, but excluding base folder prefix.
    pub path: String,
    /// File name, excluding extension. This is taken from the path.
    pub name: String,
    /// sha256 of the internal data. this is null for non-external assets.
    pub byte_hash: Option<Vec<u8>>,
    pub string_hash: Option<String>,
}

/// `DataAsset` and its overridable methods.
pub trait DataAssetT: Any {
    fn base(&self) -> &DataAsset;
    fn base_mut(&mut self) -> &mut DataAsset;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// `getType()`
    fn get_type(&self) -> DataAssetType;

    /// Caches this asset in the asset folder, and updates its hash to correspond to the appropriate cache file.
    /// `updateData(byte[] data)`
    fn update_data(&mut self, data: &[u8]) {
        let hash = Vars::asset_cache().add(data);
        self.base_mut().set_hash(&hash);
    }

    /// `getFullPath()`
    fn get_full_path(&self) -> String {
        format!("{}/{}", self.get_type().folder(), self.base().path)
    }

    /// @return for embedded assets, the data. Not implemented for non-embedded assets (use the cache file).
    /// `getData()`
    fn get_data(&self) -> Vec<u8> {
        panic!("UnsupportedOperationException: Not implemented");
    }

    /// `isAlwaysEmbedded()`
    fn is_always_embedded(&self) -> bool {
        self.get_type().embedded()
    }

    /// `readFromZip(String path, Fi file)`
    fn read_from_zip(&mut self, path: &str, file: &Fi) {
        if self.is_always_embedded() {
            panic!("UnsupportedOperationException: Always-embedded assets need custom implementations for reading.");
        }
        self.base_mut().set_path(path);
        self.update_data(&file.read_bytes());
    }

    /// Reads this asset in from a file on disk, and makes its hash point to the specified file, instead of a new one in the cache folder. Only used on the server.
    /// `readOverride(String path, Fi file)`
    fn read_override(&mut self, path: &str, file: &Fi) -> io::Result<()> {
        let b = self.base_mut();
        b.set_path(path);
        b.set_hash(&file.sha256());
        b.override_cache_file = Some(file.clone());
        // manually make this asset's hash refer to its file in the folder instead of using a folder
        Vars::asset_cache().add_override(b.string_hash.as_deref().unwrap(), file.clone());
        Ok(())
    }

    /// `read(DataInput stream)`
    fn read(&mut self, stream: &mut dyn DataInput) -> io::Result<()> {
        let length = stream.read_int()?;
        if length == 0 {
            Log::err("Empty asset in save: @", &[&self.base().path]);
            return Ok(());
        }

        let mut data = vec![0u8; length as usize];
        stream.read_fully(&mut data)?;
        self.update_data(&data);
        Ok(())
    }

    /// `write(DataOutput stream)`
    fn write(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        let file = self.base().get_cache_file();
        match file {
            Some(file) if file.exists() => {
                let bytes = file.read_bytes();
                stream.write_int(bytes.len() as i32)?;
                stream.write_bytes(&bytes)
            }
            _ => {
                Log::err("Failed to embed asset in save: missing cache file: @", &[&self.base().path]);
                stream.write_int(0)
            }
        }
    }

    /// `toString()`
    fn to_string_(&self) -> String {
        format!("{}{{{}}}", self.class_simple_name(), self.base().path)
    }

    /// `getClass().getSimpleName()`
    fn class_simple_name(&self) -> &'static str;

    /// `compareTo(DataAsset asset)`
    fn compare_to(&self, asset: &dyn DataAssetT) -> i32 {
        let cmp = self.get_type().ordinal() - asset.get_type().ordinal();
        if cmp != 0 {
            return cmp;
        }
        arc_core::rt::java::string_compare_to(&self.base().path, &asset.base().path)
    }
}

impl DataAsset {
    /// `setHash(byte[] value)`
    pub fn set_hash(&mut self, value: &[u8]) {
        if value.len() != 32 {
            panic!("IllegalArgumentException: hash must be 32 bytes long: {}", value.len());
        }
        self.byte_hash = Some(value.to_vec());
        self.string_hash = Some(DataAssetCache::encode_hash(value));
    }

    /// `setPath(String path)`
    pub fn set_path(&mut self, path: &str) {
        self.path = path.replace('\\', "/");
        self.name = Strings::get_file_name_without_extension(path);
    }

    /// `isCached()`
    pub fn is_cached(&self) -> bool {
        self.override_cache_file.is_some() || self.string_hash.as_ref().is_some_and(|h| Vars::asset_cache().has(h))
    }

    /// `getCacheFileNoNull()`
    pub fn get_cache_file_no_null(&self) -> Fi {
        self.get_cache_file().unwrap_or_else(|| panic!("RuntimeException: Cache file for asset {} not found!", self.path))
    }

    /// `getCacheFile()`
    pub fn get_cache_file(&self) -> Option<Fi> {
        match &self.override_cache_file {
            Some(f) => Some(f.clone()),
            None => Vars::asset_cache().get(self.string_hash.as_deref()),
        }
    }

    /// `validPath(String path)`
    pub fn valid_path(path: &str) -> bool {
        for part in path.replace('\\', "/").split('/') {
            if part == ".." || part == "." {
                return false;
            }
        }
        true
    }
}

/// Implements the boilerplate of `DataAssetT` for a struct with a `base: DataAsset` field.
#[macro_export]
macro_rules! impl_data_asset {
    ($t:ty, $ty:expr, $name:expr) => {
        fn base(&self) -> &$crate::mod_::data::data_asset::DataAsset {
            &self.base
        }
        fn base_mut(&mut self) -> &mut $crate::mod_::data::data_asset::DataAsset {
            &mut self.base
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn get_type(&self) -> $crate::mod_::data::data_asset_type::DataAssetType {
            $ty
        }
        fn class_simple_name(&self) -> &'static str {
            $name
        }
    };
}
