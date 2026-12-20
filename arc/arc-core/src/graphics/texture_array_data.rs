// port of: Arc-160.8/arc-core/src/arc/graphics/TextureArrayData.java

//! Used by a `TextureArray` to load the pixel data. The TextureArray will request the TextureArrayData to prepare itself
//! through `prepare()` and upload its data using `consumeTextureArrayData()`. These are the first methods to be called
//! by TextureArray. After that the TextureArray will invoke the other methods to find out about the size of the image data, the
//! format, whether the TextureArrayData is able to manage the pixel data if the OpenGL ES context is lost.
//!
//! Before a call to either `consumeTextureArrayData()`, TextureArray will bind the OpenGL ES texture.
//!
//! Look at `FileTextureArrayData` for example implementation of this interface.
//! @author Tomski
pub trait TextureArrayData {
    /// @return whether the TextureArrayData is prepared or not.
    fn is_prepared(&self) -> bool;

    /// Prepares the TextureArrayData for a call to `consumeTextureArrayData()`. This method can be called from a non
    /// OpenGL thread and should thus not interact with OpenGL.
    fn prepare(&mut self);

    /// Uploads the pixel data of the TextureArray layers of the TextureArray to the OpenGL ES texture. The caller must bind an
    /// OpenGL ES texture. A call to `prepare()` must preceed a call to this method. Any internal data structures created
    /// in `prepare()` should be disposed of here.
    fn consume_texture_array_data(&mut self);

    /// @return the width of this TextureArray
    fn get_width(&self) -> i32;

    /// @return the height of this TextureArray
    fn get_height(&self) -> i32;

    /// @return the layer count of this TextureArray
    fn get_depth(&self) -> i32;

    /// @return the internal format of this TextureArray
    fn get_internal_format(&self) -> i32;

    /// @return the GL type of this TextureArray
    fn get_gl_type(&self) -> i32;
}
