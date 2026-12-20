// port of: Mindustry-160.8/core/src/mindustry/mod/DataImagePacker.java

// PORT-INCOMPLETE: `pack`, `unload`, `addTexture`, `removeTexture`, `removeTextureQueued`, `printStats` (need DataPatcher.maxImageSize,
// PixmapPacker page access and the server texture streamer thread); only the region name prefixes exist so far.

/// Manages data patch images.
pub struct DataImagePacker;

impl DataImagePacker {
    /// `regionPrefix`
    pub const regionPrefix: &'static str = "dp-";
    /// Prefix for images pushed dynamically by the server via `addTexture(String, byte[])`, as opposed to map/mod data patches.
    /// `serverRegionPrefix`
    pub const serverRegionPrefix: &'static str = "net-";
}
