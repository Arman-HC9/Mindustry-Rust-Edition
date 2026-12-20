// port of: Mindustry-160.8/core/src/mindustry/io/SaveOptions.java

use arc_core::struct_::string_map::StringMap;

/// `SaveOptions`
#[derive(Default)]
pub struct SaveOptions {
    pub embed_assets: bool,
    pub extra_tags: Option<StringMap>,
}

impl SaveOptions {
    /// `SaveOptions()`
    pub fn new() -> SaveOptions {
        SaveOptions::default()
    }
}
