// port of: Arc-160.8/arc-core/src/arc/graphics/gl/IndexData.java

//! An IndexData instance holds index data. Can be either a plain short buffer or an OpenGL buffer object.
//! @author mzechner

use crate::rt::nio_typed::ShortBuffer;
use crate::util::disposable::Disposable;

pub trait IndexData: Disposable {
    /// @return the number of indices currently stored in this buffer
    fn size(&self) -> i32;

    /// @return the maximum number of indices this IndexBufferObject can store.
    fn max(&self) -> i32;

    /// Sets the indices of this IndexBufferObject, discarding the old indices. The count must equal the number of indices to be
    /// copied to this IndexBufferObject.
    ///
    /// This can be called in between calls to `bind()` and `unbind()`. The index data will be updated instantly.
    /// @param indices the index data
    /// @param offset the offset to start copying the data from
    /// @param count the number of shorts to copy
    fn set(&mut self, indices: &[i16], offset: i32, count: i32);

    /// Copies the specified indices to the indices of this IndexBufferObject, discarding the old indices. Copying start at the
    /// current `ShortBuffer#position()` of the specified buffer and copied the `ShortBuffer#remaining()` amount of
    /// indices. This can be called in between calls to `bind()` and `unbind()`. The index data will be updated
    /// instantly.
    /// Java: `set(ShortBuffer indices)`
    fn set_buffer(&mut self, indices: &mut ShortBuffer);

    /// Update (a portion of) the indices.
    /// @param targetOffset offset in indices buffer
    /// @param indices the index data
    /// @param offset the offset to start copying the data from
    /// @param count the number of shorts to copy
    fn update(&mut self, target_offset: i32, indices: &[i16], offset: i32, count: i32);

    /// Returns the underlying ShortBuffer. If you modify the buffer contents they wil be uploaded on the call to `bind()`.
    /// If you need immediate uploading use `set`.
    /// @return the underlying short buffer.
    fn buffer(&mut self) -> &mut ShortBuffer;

    /// Binds this IndexBufferObject for rendering with glDrawElements.
    fn bind(&mut self);

    /// Unbinds this IndexBufferObject.
    fn unbind(&mut self);
}
