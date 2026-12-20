// port of: Arc-160.8/arc-core/src/arc/graphics/gl/IndexBufferObjectSubData.java

//! IndexBufferObject wraps OpenGL's index buffer functionality to be used in conjunction with VBOs.
//!
//! You can also use this to store indices for vertex arrays. Do not call `bind()` or `unbind()` in this case but
//! rather use `buffer()` to use the buffer directly with glDrawElements. You must also create the IndexBufferObject with
//! the second constructor and specify isDirect as true as glDrawElements in conjunction with vertex arrays needs direct buffers.
//!
//! VertexBufferObjects must be disposed via the `dispose()` method when no longer needed
//! @author mzechner

use super::index_data::IndexData;
use crate::graphics::gl20::{GL_DYNAMIC_DRAW, GL_ELEMENT_ARRAY_BUFFER, GL_STATIC_DRAW};
use crate::graphics::gl_class::Gl;
use crate::rt::nio::ByteBuffer;
use crate::rt::nio_typed::{Buffer, ShortBuffer};
use crate::util::buffers::Buffers;
use crate::util::disposable::Disposable;

pub struct IndexBufferObjectSubData {
    buffer: ShortBuffer,
    byte_buffer: ByteBuffer,
    pub is_direct: bool,
    usage: i32,
    buffer_handle: i32,
    is_dirty: bool,
    is_bound: bool,
}

impl IndexBufferObjectSubData {
    /// Creates a new IndexBufferObject.
    /// @param isStatic whether the index buffer is static
    /// @param maxIndices the maximum number of indices this buffer can hold
    pub fn new_static(is_static: bool, max_indices: i32) -> Self {
        Self::make(if is_static { GL_STATIC_DRAW } else { GL_DYNAMIC_DRAW }, max_indices)
    }

    /// Creates a new IndexBufferObject to be used with vertex arrays.
    /// @param maxIndices the maximum number of indices this buffer can hold
    pub fn new(max_indices: i32) -> Self {
        Self::make(GL_STATIC_DRAW, max_indices)
    }

    fn make(usage: i32, max_indices: i32) -> Self {
        let mut byte_buffer = Buffers::new_byte_buffer(max_indices * 2);
        let mut buffer = byte_buffer.as_short_buffer();
        buffer.flip();
        byte_buffer.flip();
        let mut s = IndexBufferObjectSubData { buffer, byte_buffer, is_direct: true, usage, buffer_handle: 0, is_dirty: true, is_bound: false };
        s.buffer_handle = s.create_buffer_object();
        s
    }

    fn create_buffer_object(&self) -> i32 {
        let result = Gl::gen_buffer();
        Gl::bind_buffer(GL_ELEMENT_ARRAY_BUFFER, result);
        Gl::buffer_data(GL_ELEMENT_ARRAY_BUFFER, self.byte_buffer.capacity(), None, self.usage);
        Gl::bind_buffer(GL_ELEMENT_ARRAY_BUFFER, 0);
        result
    }

    fn upload(&self) {
        Gl::buffer_sub_data(GL_ELEMENT_ARRAY_BUFFER, 0, self.byte_buffer.limit(), Some(&self.byte_buffer as &dyn Buffer));
    }
}

impl Disposable for IndexBufferObjectSubData {
    /// Disposes this IndexBufferObject and all its associated OpenGL resources.
    fn dispose(&mut self) {
        Gl::bind_buffer(GL_ELEMENT_ARRAY_BUFFER, 0);
        Gl::delete_buffer(self.buffer_handle);
        self.buffer_handle = 0;
    }
}

impl IndexData for IndexBufferObjectSubData {
    /// @return the number of indices currently stored in this buffer
    fn size(&self) -> i32 {
        self.buffer.limit()
    }

    /// @return the maximum number of indices this IndexBufferObject can store.
    fn max(&self) -> i32 {
        self.buffer.capacity()
    }

    fn set(&mut self, indices: &[i16], offset: i32, count: i32) {
        self.is_dirty = true;
        self.buffer.clear();
        self.buffer.put_slice_range(indices, offset, count);
        self.buffer.flip();
        self.byte_buffer.set_position(0);
        self.byte_buffer.set_limit(count << 1);

        if self.is_bound {
            self.upload();
            self.is_dirty = false;
        }
    }

    fn set_buffer(&mut self, indices: &mut ShortBuffer) {
        let pos = indices.position();
        self.is_dirty = true;
        self.buffer.clear();
        self.buffer.put_buffer(indices);
        self.buffer.flip();
        indices.set_position(pos);
        self.byte_buffer.set_position(0);
        let l = self.buffer.limit() << 1;
        self.byte_buffer.set_limit(l);

        if self.is_bound {
            self.upload();
            self.is_dirty = false;
        }
    }

    fn update(&mut self, target_offset: i32, indices: &[i16], offset: i32, count: i32) {
        self.is_dirty = true;
        let pos = self.byte_buffer.position();
        self.byte_buffer.set_position(target_offset * 2);
        Buffers::copy_shorts(indices, offset, &mut self.byte_buffer, count);
        self.byte_buffer.set_position(pos);
        self.buffer.set_position(0);

        if self.is_bound {
            self.upload();
            self.is_dirty = false;
        }
    }

    /// Returns the underlying ShortBuffer. If you modify the buffer contents they wil be uploaded on the call to `bind()`.
    /// If you need immediate uploading use `set`.
    fn buffer(&mut self) -> &mut ShortBuffer {
        self.is_dirty = true;
        &mut self.buffer
    }

    /// Binds this IndexBufferObject for rendering with glDrawElements.
    fn bind(&mut self) {
        if self.buffer_handle == 0 {
            panic!("ArcRuntimeException: IndexBufferObject cannot be used after it has been disposed.");
        }

        Gl::bind_buffer(GL_ELEMENT_ARRAY_BUFFER, self.buffer_handle);
        if self.is_dirty {
            let l = self.buffer.limit() * 2;
            self.byte_buffer.set_limit(l);
            self.upload();
            self.is_dirty = false;
        }
        self.is_bound = true;
    }

    /// Unbinds this IndexBufferObject.
    fn unbind(&mut self) {
        Gl::bind_buffer(GL_ELEMENT_ARRAY_BUFFER, 0);
        self.is_bound = false;
    }
}
