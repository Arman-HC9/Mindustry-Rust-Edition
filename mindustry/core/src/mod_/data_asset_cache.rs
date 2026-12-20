// port of: Mindustry-160.8/core/src/mindustry/mod/DataAssetCache.java

use std::cell::RefCell;

use arc_core::files::fi::Fi;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::io::streams::Streams;

use crate::vars::Vars;

const BASE32_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// `DataAssetCache`
pub struct DataAssetCache {
    hash_to_file: RefCell<ObjectMap<String, Fi>>,
}

impl Default for DataAssetCache {
    fn default() -> Self {
        Self::new()
    }
}

impl DataAssetCache {
    /// `DataAssetCache()`
    pub fn new() -> DataAssetCache {
        DataAssetCache { hash_to_file: RefCell::new(ObjectMap::new()) }
    }

    /// `load()`
    pub fn load(&self) {
        // TODO: is this necessary? you could just resolve the file on the filesystem instead...
        for file in Vars::asset_cache_directory().list() {
            self.hash_to_file.borrow_mut().put(file.name(), file);
        }
    }

    /// `addOverride(String hash, Fi source)`
    pub fn add_override(&self, hash: &str, source: Fi) {
        self.hash_to_file.borrow_mut().put(hash.to_string(), source);
    }

    /// @return the hash
    /// `add(byte[] bytes)`
    pub fn add(&self, bytes: &[u8]) -> Vec<u8> {
        let hash = Streams::sha256(bytes);
        let name = Self::encode_hash(&hash);
        let file = Vars::asset_cache_directory().child(&name);
        // avoid unnecessary disk writes when adding an asset that already exists.
        if file.length() != bytes.len() as i64 {
            file.write_bytes(bytes);
        }
        self.hash_to_file.borrow_mut().put(name, file);
        hash
    }

    /// `has(String hash)`
    pub fn has(&self, hash: &str) -> bool {
        self.get(Some(hash)).is_some()
    }

    /// `get(String shaHash)`
    pub fn get(&self, sha_hash: Option<&str>) -> Option<Fi> {
        let sha_hash = sha_hash?;
        self.hash_to_file.borrow().get(&sha_hash.to_string()).cloned()
    }

    /// `get(byte[] shaHash)`
    pub fn get_bytes(&self, sha_hash: &[u8]) -> Option<Fi> {
        self.get(Some(&Self::encode_hash(sha_hash)))
    }

    /// base32 without padding; data must be exactly 32 bytes
    /// `encodeHash(byte[] data)`
    pub fn encode_hash(data: &[u8]) -> String {
        if data.len() != 32 {
            panic!("IllegalArgumentException: Data must be exactly 32 bytes (length: {})", data.len());
        }
        let mut out = String::with_capacity(52);
        let mut di = 0usize;

        for _ in 0..6 {
            let mut bits: i64 = 0;
            for shift in [32, 24, 16, 8, 0] {
                bits |= (data[di] as i64) << shift;
                di += 1;
            }

            for shift in [35, 30, 25, 20, 15, 10, 5, 0] {
                out.push(BASE32_ALPHABET[((bits >> shift) & 0x1F) as usize] as char);
            }
        }

        let b0 = data[di] as i32;
        let b1 = data[di + 1] as i32;

        out.push(BASE32_ALPHABET[((b0 >> 3) & 0x1F) as usize] as char);
        out.push(BASE32_ALPHABET[(((b0 << 2) & 0x1C) | ((b1 >> 6) & 0x03)) as usize] as char);
        out.push(BASE32_ALPHABET[((b1 >> 1) & 0x1F) as usize] as char);
        out.push(BASE32_ALPHABET[((b1 << 4) & 0x1F) as usize] as char);

        out
    }
}
