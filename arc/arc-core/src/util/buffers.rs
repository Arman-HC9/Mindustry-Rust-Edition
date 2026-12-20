// port of: Arc-160.8/arc-core/src/arc/util/Buffers.java

//! Class with static helper methods to increase the speed of array/direct buffer and direct buffer/direct buffer transfers.
//! @author mzechner, xoppa
//!
//! Port notes: the JNI `memcpy`s write raw native-endian bytes into the destination's storage at the computed byte offset,
//! regardless of the buffer's byte order, exactly like the C code. Direct buffers are [`crate::rt::nio`] /
//! [`crate::rt::nio_typed`] buffers; "unsafe"
//! buffers are ordinary direct buffers tracked in a list (`freeMemory` just forgets them, the storage is freed when the last
//! view is dropped).

use std::any::TypeId;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, Ordering};

use crate::rt::nio::{ByteBuffer, ByteOrder};
use crate::rt::nio_typed::{Buffer, FloatBuffer, IntBuffer, ShortBuffer};

static UNSAFE_BUFFERS: Mutex<Vec<ByteBuffer>> = Mutex::new(Vec::new());
static ALLOCATED_UNSAFE: AtomicI32 = AtomicI32::new(0);

pub struct Buffers;

/// Runs `f` on the bytes of `buf` from its element 0 to its capacity (the native address of a direct buffer), keeping its
/// position and limit.
fn with_raw<R>(buf: &mut dyn Buffer, f: impl FnOnce(&mut [u8]) -> R) -> R {
    let (pos, lim) = (buf.position(), buf.limit());
    let cap = buf.capacity();
    buf.set_limit_dyn(cap);
    buf.set_position_dyn(0);
    let r = f(buf.bytes_mut());
    buf.set_limit_dyn(lim);
    buf.set_position_dyn(pos);
    r
}

/// `memcpy(dst + dst_offset, src_bytes, n)`
fn memcpy_to(dst: &mut dyn Buffer, dst_offset: i32, src: &[u8]) {
    let o = dst_offset as usize;
    with_raw(dst, |raw| raw[o..o + src.len()].copy_from_slice(src));
}

fn ne_bytes_f32(src: &[f32]) -> Vec<u8> {
    src.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

fn ne_bytes_i16(src: &[i16]) -> Vec<u8> {
    src.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

fn ne_bytes_i32(src: &[i32]) -> Vec<u8> {
    src.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

/// Same identity as Java's `==` on buffer objects: same storage, same start.
fn same_buffer(a: &ByteBuffer, b: &ByteBuffer) -> bool {
    a.shares_storage(b) && a.array_offset() == b.array_offset() && a.capacity() == b.capacity()
}

impl Buffers {
    /// `copy(float[] src, Buffer dst, int numFloats, int offset)`: copies `num_floats` floats from `src` starting at `offset`
    /// to `dst`. The position and limit of the buffer are ignored, the copy is placed at position 0 in the buffer. After the
    /// copying process the position of the buffer is set to 0 and its limit is set to `num_floats * 4` if it is a ByteBuffer
    /// and `num_floats` if it is a FloatBuffer. In case the Buffer is neither a ByteBuffer nor a FloatBuffer the limit is not
    /// set. This is an expert method, use at your own risk.
    pub fn copy_floats<B: Buffer + 'static>(src: &[f32], dst: &mut B, num_floats: i32, offset: i32) {
        if TypeId::of::<B>() == TypeId::of::<ByteBuffer>() {
            dst.set_limit_dyn(num_floats << 2);
        } else if TypeId::of::<B>() == TypeId::of::<FloatBuffer>() {
            dst.set_limit_dyn(num_floats);
        }

        Self::copy_jni_floats(src, dst, num_floats, offset);
        dst.set_position_dyn(0);
    }

    /// `copy(byte[] src, int srcOffset, Buffer dst, int numElements)`: copies the contents of `src` to `dst`, starting from
    /// `src[src_offset]`, copying `num_elements` elements. The buffer's position is used to define the offset into the buffer
    /// itself. The position will stay the same, the limit will be set to position + numElements.
    pub fn copy_bytes(src: &[u8], src_offset: i32, dst: &mut dyn Buffer, num_elements: i32) {
        let l = dst.position() + Self::bytes_to_elements(&*dst, num_elements);
        dst.set_limit_dyn(l);
        let o = src_offset as usize;
        let at = Self::position_in_bytes(&*dst);
        memcpy_to(dst, at, &src[o..o + num_elements as usize]);
    }

    /// `copy(short[] src, int srcOffset, Buffer dst, int numElements)`
    pub fn copy_shorts(src: &[i16], src_offset: i32, dst: &mut dyn Buffer, num_elements: i32) {
        let l = dst.position() + Self::bytes_to_elements(&*dst, num_elements << 1);
        dst.set_limit_dyn(l);
        let o = src_offset as usize;
        let at = Self::position_in_bytes(&*dst);
        memcpy_to(dst, at, &ne_bytes_i16(&src[o..o + num_elements as usize]));
    }

    /// `copy(float[] src, int srcOffset, int numElements, Buffer dst)`: the position and limit stay the same.
    pub fn copy_floats_keep_limit(src: &[f32], src_offset: i32, num_elements: i32, dst: &mut dyn Buffer) {
        let o = src_offset as usize;
        let at = Self::position_in_bytes(&*dst);
        memcpy_to(dst, at, &ne_bytes_f32(&src[o..o + num_elements as usize]));
    }

    /// `copy(int[] src, int srcOffset, Buffer dst, int numElements)`
    pub fn copy_ints(src: &[i32], src_offset: i32, dst: &mut dyn Buffer, num_elements: i32) {
        let l = dst.position() + Self::bytes_to_elements(&*dst, num_elements << 2);
        dst.set_limit_dyn(l);
        let o = src_offset as usize;
        let at = Self::position_in_bytes(&*dst);
        memcpy_to(dst, at, &ne_bytes_i32(&src[o..o + num_elements as usize]));
    }

    /// `copy(float[] src, int srcOffset, Buffer dst, int numElements)`
    pub fn copy_floats_at(src: &[f32], src_offset: i32, dst: &mut dyn Buffer, num_elements: i32) {
        let l = dst.position() + Self::bytes_to_elements(&*dst, num_elements << 2);
        dst.set_limit_dyn(l);
        let o = src_offset as usize;
        let at = Self::position_in_bytes(&*dst);
        memcpy_to(dst, at, &ne_bytes_f32(&src[o..o + num_elements as usize]));
    }

    /// `copy(Buffer src, Buffer dst, int numElements)`: copies the contents of `src` to `dst`, starting from the current position
    /// of `src`, copying `num_elements` elements (using the data type of src, no matter the datatype of dst). The dst position
    /// is used as the writing offset. The position of both Buffers will stay the same. The limit of the src Buffer will stay the
    /// same. The limit of the dst Buffer will be set to dst.position() + numElements, where numElements are translated to the
    /// number of elements appropriate for the dst Buffer data type.
    pub fn copy_buffer(src: &mut dyn Buffer, dst: &mut dyn Buffer, num_elements: i32) {
        let num_bytes = Self::elements_to_bytes(src, num_elements);
        let l = dst.position() + Self::bytes_to_elements(&*dst, num_bytes);
        dst.set_limit_dyn(l);
        let (so, dof) = (Self::position_in_bytes(src), Self::position_in_bytes(&*dst));
        Self::copy_jni(src, so, dst, dof, num_bytes);
    }

    fn position_in_bytes(dst: &dyn Buffer) -> i32 {
        dst.position() << Self::element_shift(dst)
    }

    fn bytes_to_elements(dst: &dyn Buffer, bytes: i32) -> i32 {
        crate::rt::java::ushr(bytes, Self::element_shift(dst))
    }

    fn elements_to_bytes(dst: &dyn Buffer, elements: i32) -> i32 {
        elements << Self::element_shift(dst)
    }

    fn element_shift(dst: &dyn Buffer) -> i32 {
        match dst.element_size() {
            1 => 0,
            2 => 1,
            4 => 2,
            8 => 3,
            n => panic!("ArcRuntimeException: Can't copy to a buffer of {n}-byte elements"),
        }
    }

    /// `newFloatBuffer(int numFloats)`: a direct buffer in native order.
    pub fn new_float_buffer(num_floats: i32) -> FloatBuffer {
        Self::new_byte_buffer(num_floats * 4).as_float_buffer()
    }

    /// `newShortBuffer(int numShorts)`
    pub fn new_short_buffer(num_shorts: i32) -> ShortBuffer {
        Self::new_byte_buffer(num_shorts * 2).as_short_buffer()
    }

    /// `newByteBuffer(int numBytes)`
    pub fn new_byte_buffer(num_bytes: i32) -> ByteBuffer {
        let mut buffer = ByteBuffer::allocate_direct(num_bytes);
        buffer.set_order(ByteOrder::native_order());
        buffer
    }

    /// `newIntBuffer(int numInts)`
    pub fn new_int_buffer(num_ints: i32) -> IntBuffer {
        Self::new_byte_buffer(num_ints * 4).as_int_buffer()
    }

    /// `disposeUnsafeByteBuffer(ByteBuffer buffer)`
    pub fn dispose_unsafe_byte_buffer(buffer: &ByteBuffer) {
        let size = buffer.capacity();
        {
            let mut list = UNSAFE_BUFFERS.lock().unwrap();
            match list.iter().position(|b| same_buffer(b, buffer)) {
                Some(i) => {
                    list.remove(i);
                }
                None => panic!("IllegalArgumentException: buffer not allocated with newUnsafeByteBuffer or already disposed"),
            }
        }
        ALLOCATED_UNSAFE.fetch_sub(size, Ordering::SeqCst);
        // freeMemory(buffer): the storage is released with its last view.
    }

    /// `isUnsafeByteBuffer(ByteBuffer buffer)`
    pub fn is_unsafe_byte_buffer(buffer: &ByteBuffer) -> bool {
        UNSAFE_BUFFERS.lock().unwrap().iter().any(|b| same_buffer(b, buffer))
    }

    /// `newUnsafeByteBuffer(int numBytes)`: allocates a new direct ByteBuffer using the native byte order. Needs to be disposed
    /// with `dispose_unsafe_byte_buffer`.
    pub fn new_unsafe_byte_buffer(num_bytes: i32) -> ByteBuffer {
        let mut buffer = ByteBuffer::allocate_direct(num_bytes);
        buffer.set_order(ByteOrder::native_order());
        ALLOCATED_UNSAFE.fetch_add(num_bytes, Ordering::SeqCst);
        UNSAFE_BUFFERS.lock().unwrap().push(buffer.clone());
        buffer
    }

    /// `getUnsafeBufferAddress(Buffer buffer)`: the address of the buffer plus its position (as in Java, the position is
    /// added in elements).
    pub fn get_unsafe_buffer_address(buffer: &dyn Buffer) -> i64 {
        Self::get_buffer_address(buffer) + buffer.position() as i64
    }

    /// `getBufferAddress(Buffer buffer)`: the address of element 0.
    fn get_buffer_address(buffer: &dyn Buffer) -> i64 {
        buffer.bytes().as_ptr() as i64 - (buffer.position() * buffer.element_size()) as i64
    }

    /// `newUnsafeByteBuffer(ByteBuffer buffer)`: registers the given ByteBuffer as an unsafe ByteBuffer. Needs to be disposed
    /// with `dispose_unsafe_byte_buffer`.
    pub fn register_unsafe_byte_buffer(buffer: ByteBuffer) -> ByteBuffer {
        ALLOCATED_UNSAFE.fetch_add(buffer.capacity(), Ordering::SeqCst);
        UNSAFE_BUFFERS.lock().unwrap().push(buffer.clone());
        buffer
    }

    /// Returns the number of bytes allocated with `new_unsafe_byte_buffer`.
    pub fn get_allocated_bytes_unsafe() -> i32 {
        ALLOCATED_UNSAFE.load(Ordering::SeqCst)
    }

    /// Writes the specified number of zeros to the buffer. This is generally faster than reallocating a new buffer.
    fn clear(buffer: &ByteBuffer, num_bytes: i32) {
        buffer.as_mut_slice()[..num_bytes as usize].fill(0);
    }

    /// `copyJni(float[] src, Buffer dst, int numFloats, int offset)`: `memcpy(dst, src + offset, numFloats << 2)`.
    fn copy_jni_floats(src: &[f32], dst: &mut dyn Buffer, num_floats: i32, offset: i32) {
        let o = offset as usize;
        memcpy_to(dst, 0, &ne_bytes_f32(&src[o..o + num_floats as usize]));
    }

    /// `copyJni(Buffer src, int srcOffset, Buffer dst, int dstOffset, int numBytes)`: `memcpy(dst + dstOffset, src + srcOffset,
    /// numBytes)` (overlapping copies behave like `memmove`).
    pub fn copy_jni(src: &mut dyn Buffer, src_offset: i32, dst: &mut dyn Buffer, dst_offset: i32, num_bytes: i32) {
        let bytes = with_raw(src, |raw| raw[src_offset as usize..(src_offset + num_bytes) as usize].to_vec());
        memcpy_to(dst, dst_offset, &bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies() {
        let mut fb = Buffers::new_float_buffer(8);
        Buffers::copy_floats(&[9.0, 1.0, 2.0, 3.0], &mut fb, 3, 1);
        assert_eq!((fb.position(), fb.limit()), (0, 3));
        assert_eq!((fb.get_at(0), fb.get_at(2)), (1.0, 3.0));

        let mut bb = Buffers::new_byte_buffer(16);
        bb.set_position(4);
        Buffers::copy_shorts(&[7, 8, 9], 1, &mut bb, 2);
        assert_eq!((bb.position(), bb.limit()), (4, 8));
        assert_eq!((bb.get_short_at(4), bb.get_short_at(6)), (8, 9));

        let mut sb = Buffers::new_short_buffer(4);
        sb.set_position(1);
        bb.set_position(4);
        Buffers::copy_buffer(&mut bb, &mut sb, 4);
        assert_eq!((sb.position(), sb.limit()), (1, 3));
        assert_eq!((sb.get_at(1), sb.get_at(2)), (8, 9));

        let u = Buffers::new_unsafe_byte_buffer(32);
        assert!(Buffers::is_unsafe_byte_buffer(&u));
        assert!(Buffers::get_allocated_bytes_unsafe() >= 32);
        Buffers::dispose_unsafe_byte_buffer(&u);
        assert!(!Buffers::is_unsafe_byte_buffer(&u));
        Buffers::clear(&u, 4);
    }
}
