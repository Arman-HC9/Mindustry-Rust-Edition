// port of: Arc-160.8/arc-core/src/arc/graphics/gl/IndexArray.java

use super::index_data::IndexData;
use crate::rt::nio::ByteBuffer;
use crate::rt::nio_typed::ShortBuffer;
use crate::util::buffers::Buffers;
use crate::util::disposable::Disposable;

pub struct IndexArray {
    buffer: ShortBuffer,
    byte_buffer: ByteBuffer,
    // used to work around bug: https://android-review.googlesource.com/#/c/73175/
    empty: bool,
}

impl IndexArray {
    /// Creates a new IndexArray to be used with vertex arrays.
    /// @param maxIndices the maximum number of indices this buffer can hold
    pub fn new(mut max_indices: i32) -> Self {
        let empty = max_indices == 0;
        if empty {
            max_indices = 1; // avoid allocating a zero-sized buffer because of bug in Android's ART < Android 5.0
        }
        let mut byte_buffer = Buffers::new_unsafe_byte_buffer(max_indices * 2);
        let mut buffer = byte_buffer.as_short_buffer();
        buffer.flip();
        byte_buffer.flip();
        IndexArray { buffer, byte_buffer, empty }
    }
}

impl Disposable for IndexArray {
    /// Disposes this IndexArray and all its associated OpenGL resources.
    fn dispose(&mut self) {
        Buffers::dispose_unsafe_byte_buffer(&self.byte_buffer);
    }
}

impl IndexData for IndexArray {
    fn size(&self) -> i32 {
        if self.empty { 0 } else { self.buffer.limit() }
    }

    fn max(&self) -> i32 {
        if self.empty { 0 } else { self.buffer.capacity() }
    }

    fn set(&mut self, indices: &[i16], offset: i32, count: i32) {
        self.buffer.clear();
        self.buffer.put_slice_range(indices, offset, count);
        self.buffer.flip();
        self.byte_buffer.set_position(0);
        self.byte_buffer.set_limit(count << 1);
    }

    fn set_buffer(&mut self, indices: &mut ShortBuffer) {
        let pos = indices.position();
        self.buffer.clear();
        self.buffer.set_limit(indices.remaining());
        self.buffer.put_buffer(indices);
        self.buffer.flip();
        indices.set_position(pos);
        self.byte_buffer.set_position(0);
        let l = self.buffer.limit() << 1;
        self.byte_buffer.set_limit(l);
    }

    fn update(&mut self, target_offset: i32, indices: &[i16], offset: i32, count: i32) {
        let pos = self.byte_buffer.position();
        self.byte_buffer.set_position(target_offset * 2);
        Buffers::copy_shorts(indices, offset, &mut self.byte_buffer, count);
        self.byte_buffer.set_position(pos);
    }

    fn buffer(&mut self) -> &mut ShortBuffer {
        &mut self.buffer
    }

    fn bind(&mut self) {}

    fn unbind(&mut self) {}
}
