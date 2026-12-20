// port of: Mindustry-160.8/core/src/mindustry/mod/data/PatchAsset.java

use std::io;

use arc_core::files::fi::Fi;
use arc_core::rt::jio::{DataInput, DataOutput};
use arc_core::util::serialization::json_value::{JsonValue, ValueType};
use arc_core::util::serialization::json_writer::OutputType;
use arc_core::util::serialization::jval::{Jformat, Jval};

use crate::mod_::data::data_asset::{DataAsset, DataAssetT};
use crate::mod_::data::data_asset_type::DataAssetType;

/// `PatchAsset`
pub struct PatchAsset {
    pub base: DataAsset,
    /// Raw string value, containing original formatting.
    pub patch: String,
    /// Parsed JSON value. Can be an empty error value if parsing failed.
    pub json: JsonValue,
    /// True if an error was encountered.
    pub error: bool,
    /// Warnings encountered during patching.
    pub warnings: Vec<String>,
}

impl PatchAsset {
    /// `PatchAsset(String patch)`
    pub fn new(patch: &str) -> PatchAsset {
        let mut a = PatchAsset::new_empty();
        // patches don't have a path by default, so make it something random when reading.
        a.base.set_path(&format!("patch-{}.json", random_uuid()));
        a.patch = patch.to_string();
        a
    }

    /// `PatchAsset()`
    pub fn new_empty() -> PatchAsset {
        PatchAsset { base: DataAsset::default(), patch: String::new(), json: JsonValue::from_string(Some("error")), error: false, warnings: Vec::new() }
    }
}

impl DataAssetT for PatchAsset {
    crate::impl_data_asset!(PatchAsset, DataAssetType::patch, "PatchAsset");

    fn get_data(&self) -> Vec<u8> {
        self.patch.as_bytes().to_vec()
    }

    fn read_from_zip(&mut self, path: &str, file: &Fi) {
        self.base.set_path(path);
        self.patch = file.read_string();
    }

    fn read_override(&mut self, path: &str, file: &Fi) -> io::Result<()> {
        self.base.set_path(path);
        self.patch = Jval::read(&file.read_string()).to_string_format(Jformat::plain);
        Ok(())
    }

    fn read(&mut self, stream: &mut dyn DataInput) -> io::Result<()> {
        let len = stream.read_int()?;
        let mut bytes = vec![0u8; len as usize];
        stream.read_fully(&mut bytes)?;
        self.patch = String::from_utf8_lossy(&bytes).into_owned();
        Ok(())
    }

    fn write(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        let bytes = self.patch.as_bytes();
        stream.write_int(bytes.len() as i32)?;
        stream.write_bytes(bytes)
    }

    fn to_string_(&self) -> String {
        // the json can be a single 'error' value if it failed to parse
        if !self.json.is_object() {
            self.patch.clone()
        } else {
            self.json.pretty_print(OutputType::minimal, 2)
        }
    }
}

#[allow(dead_code)]
fn _unused(_: ValueType) {}

/// `UUID.randomUUID().toString()` (version 4 layout, seeded from the clock and a process-wide counter).
fn random_uuid() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let mut x = nanos ^ COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    let mut next = || {
        // splitmix64
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let (a, b) = (next(), next());
    let hi = (a & 0xFFFF_FFFF_FFFF_0FFF) | 0x4000;
    let lo = (b & 0x3FFF_FFFF_FFFF_FFFF) | 0x8000_0000_0000_0000;
    format!("{:08x}-{:04x}-{:04x}-{:04x}-{:012x}", hi >> 32, (hi >> 16) & 0xFFFF, hi & 0xFFFF, lo >> 48, lo & 0xFFFF_FFFF_FFFF)
}
