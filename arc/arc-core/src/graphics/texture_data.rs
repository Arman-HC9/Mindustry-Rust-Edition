// port of: Arc-160.8/arc-core/src/arc/graphics/TextureData.java

//! Used by a `Texture` to load the pixel data. A TextureData can either return a `Pixmap` or upload the pixel data itself.
//! It signals it's type via `is_custom()` to the Texture that's using it. The Texture will then either invoke
//! `consume_pixmap()` or `consume_custom_data(int)`. These are the first methods to be called by Texture. After that
//! the Texture will invoke the other methods to find out about the size of the image data, the format, whether mipmaps should
//! be generated and whether the TextureData is able to manage the pixel data if the OpenGL ES context is lost.
//!
//! Before a call to either `consume_pixmap()` or `consume_custom_data(int)`, Texture will bind the OpenGL ES
//! texture.
//!
//! Look at `FileTextureData` for example implementations of this interface.
//!
//! Port notes: Java exceptions thrown by implementations become panics. `consume_pixmap` returns a
//! shared reference (`Pixmap::share()`) to the data's pixmap, as Java returns the object itself.

use crate::files::fi::Fi;
use crate::graphics::gl::file_texture_data::FileTextureData;
use crate::graphics::pixmap::{Format, Pixmap};

pub trait TextureData {
    /// @return whether the TextureData is custom (it uploads its data itself with `consume_custom_data`) or not.
    fn is_custom(&self) -> bool;

    /// @return whether the TextureData is prepared or not.
    fn is_prepared(&self) -> bool;

    /// Prepares the TextureData for a call to `consume_pixmap()` or `consume_custom_data(int)`. This method can be
    /// called from a non OpenGL thread and should thus not interact with OpenGL.
    fn prepare(&mut self);

    /// Returns the `Pixmap` for upload by Texture.
    /// A call to `prepare()` must precede a call to this method. Any internal data structures created in `prepare()`
    /// should be disposed of here.
    fn consume_pixmap(&mut self) -> Option<Pixmap>;

    /// Prepares (if needed) and returns the pixmap.
    fn get_pixmap(&mut self) -> Option<Pixmap> {
        if !self.is_prepared() {
            self.prepare();
        }
        self.consume_pixmap()
    }

    /// @return whether the caller of `consume_pixmap()` should dispose the Pixmap returned by `consume_pixmap()`
    fn dispose_pixmap(&self) -> bool;

    /// Uploads the pixel data to the OpenGL ES texture. The caller must bind an OpenGL ES texture. A call to `prepare()`
    /// must preceed a call to this method. Any internal data structures created in `prepare()` should be disposed of here.
    fn consume_custom_data(&mut self, target: i32);

    /// @return the width of the pixel data
    fn get_width(&self) -> i32;

    /// @return the height of the pixel data
    fn get_height(&self) -> i32;

    /// @return the `Format` of the pixel data
    fn get_format(&self) -> Format;

    /// @return whether to generate mipmaps or not.
    fn use_mip_maps(&self) -> bool;

    /// Port helper (Java: `instanceof FileTextureData` + `toString()` in `Texture.toString`): the file name
    /// for file-backed data.
    fn file_description(&self) -> Option<String> {
        None
    }
}

/// `TextureData.load(Fi file, boolean useMipMaps)`
pub fn load(file: &Fi, use_mip_maps: bool) -> Box<dyn TextureData> {
    Box::new(FileTextureData::new(file.clone(), Some(Pixmap::new_file(file)), use_mip_maps))
}
