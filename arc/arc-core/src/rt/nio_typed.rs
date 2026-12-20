//! Typed `java.nio` buffers (`FloatBuffer`, `ShortBuffer`, `IntBuffer`) and the common
//! `java.nio.Buffer` interface.
//!
//! As in Java, a typed buffer obtained with `ByteBuffer::as_float_buffer()` (etc.) is a *view*:
//! it shares the bytes of the byte buffer from its position to its limit, uses the byte buffer's
//! order at creation time, and has its own position/limit/mark counted in elements.
//! `FloatBuffer::allocate(n)` (Java heap buffer) is backed by a native-order byte storage.
//!
//! `Buffer` is what GL calls receive (`java.nio.Buffer`): the backend reads the bytes between
//! position and limit (`bytes()`), or writes into them (`bytes_mut()`).

use crate::rt::nio::{ByteBuffer, ByteOrder};

/// `java.nio.Buffer`: the type-independent part of every buffer.
pub trait Buffer {
    fn capacity(&self) -> i32;
    fn position(&self) -> i32;
    fn set_position_dyn(&mut self, new_position: i32);
    fn limit(&self) -> i32;
    fn set_limit_dyn(&mut self, new_limit: i32);
    /// Size of one element in bytes (1 for `ByteBuffer`).
    fn element_size(&self) -> i32;
    /// The bytes between position and limit (what native code sees at `GetDirectBufferAddress + position`).
    fn bytes(&self) -> &[u8];
    /// Mutable bytes from position to limit.
    #[allow(clippy::mut_from_ref)]
    fn bytes_mut(&self) -> &mut [u8];
    /// The byte order of the elements.
    fn byte_order(&self) -> ByteOrder;

    fn remaining(&self) -> i32 {
        self.limit() - self.position()
    }
    fn has_remaining(&self) -> bool {
        self.position() < self.limit()
    }
}

impl Buffer for ByteBuffer {
    fn capacity(&self) -> i32 {
        ByteBuffer::capacity(self)
    }
    fn position(&self) -> i32 {
        ByteBuffer::position(self)
    }
    fn set_position_dyn(&mut self, p: i32) {
        self.set_position(p);
    }
    fn limit(&self) -> i32 {
        ByteBuffer::limit(self)
    }
    fn set_limit_dyn(&mut self, l: i32) {
        self.set_limit(l);
    }
    fn element_size(&self) -> i32 {
        1
    }
    fn bytes(&self) -> &[u8] {
        &self.as_slice()[ByteBuffer::position(self) as usize..ByteBuffer::limit(self) as usize]
    }
    fn bytes_mut(&self) -> &mut [u8] {
        let (p, l) = (ByteBuffer::position(self) as usize, ByteBuffer::limit(self) as usize);
        &mut self.as_mut_slice()[p..l]
    }
    fn byte_order(&self) -> ByteOrder {
        self.order()
    }
}

/// A primitive stored in a typed buffer.
pub trait BufferElement: Copy + Default + PartialEq + std::fmt::Debug {
    const SIZE: usize;
    fn read(b: &[u8], order: ByteOrder) -> Self;
    fn write(self, b: &mut [u8], order: ByteOrder);
}

macro_rules! element {
    ($t:ty, $n:expr) => {
        impl BufferElement for $t {
            const SIZE: usize = $n;
            #[inline]
            fn read(b: &[u8], order: ByteOrder) -> Self {
                let mut a = [0u8; $n];
                a.copy_from_slice(&b[..$n]);
                match order {
                    ByteOrder::BigEndian => <$t>::from_be_bytes(a),
                    ByteOrder::LittleEndian => <$t>::from_le_bytes(a),
                }
            }
            #[inline]
            fn write(self, b: &mut [u8], order: ByteOrder) {
                let a = match order {
                    ByteOrder::BigEndian => self.to_be_bytes(),
                    ByteOrder::LittleEndian => self.to_le_bytes(),
                };
                b[..$n].copy_from_slice(&a);
            }
        }
    };
}

element!(f32, 4);
element!(i16, 2);
element!(i32, 4);
element!(i64, 8);
element!(f64, 8);

/// A typed view over shared byte storage, with Java `XxxBuffer` semantics.
#[derive(Clone)]
pub struct TypedBuffer<T: BufferElement> {
    /// Byte storage starting at element 0 of this buffer.
    bytes: ByteBuffer,
    order: ByteOrder,
    capacity: i32,
    position: i32,
    limit: i32,
    mark: i32,
    _t: std::marker::PhantomData<T>,
}

/// `java.nio.FloatBuffer`
pub type FloatBuffer = TypedBuffer<f32>;
/// `java.nio.ShortBuffer`
pub type ShortBuffer = TypedBuffer<i16>;
/// `java.nio.IntBuffer`
pub type IntBuffer = TypedBuffer<i32>;
/// `java.nio.LongBuffer`
pub type LongBuffer = TypedBuffer<i64>;
/// `java.nio.DoubleBuffer`
pub type DoubleBuffer = TypedBuffer<f64>;

impl<T: BufferElement> std::fmt::Debug for TypedBuffer<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "java.nio.Buffer[pos={} lim={} cap={}]", self.position, self.limit, self.capacity)
    }
}

impl<T: BufferElement> TypedBuffer<T> {
    /// View over `bb` from its position to its limit (`ByteBuffer.asXxxBuffer()`).
    pub fn view_of(bb: &ByteBuffer) -> Self {
        let order = bb.order();
        let cap = bb.remaining() / T::SIZE as i32;
        TypedBuffer { bytes: bb.slice(), order, capacity: cap, position: 0, limit: cap, mark: -1, _t: Default::default() }
    }

    /// `XxxBuffer.allocate(capacity)` (native order storage).
    pub fn allocate(capacity: i32) -> Self {
        if capacity < 0 {
            panic!("IllegalArgumentException: capacity < 0: ({capacity} < 0)");
        }
        let mut bb = ByteBuffer::allocate_direct(capacity * T::SIZE as i32);
        bb.set_order(ByteOrder::native_order());
        Self::view_of(&bb)
    }

    /// `XxxBuffer.wrap(array)`
    pub fn wrap(array: &[T]) -> Self {
        let mut b = Self::allocate(array.len() as i32);
        b.put_slice(array);
        b.clear();
        b
    }

    pub fn capacity(&self) -> i32 {
        self.capacity
    }
    pub fn position(&self) -> i32 {
        self.position
    }
    /// `position(int)`
    pub fn set_position(&mut self, p: i32) -> &mut Self {
        if p > self.limit || p < 0 {
            panic!("IllegalArgumentException: newPosition > limit: ({p} > {})", self.limit);
        }
        if self.mark > p {
            self.mark = -1;
        }
        self.position = p;
        self
    }
    pub fn limit(&self) -> i32 {
        self.limit
    }
    /// `limit(int)`
    pub fn set_limit(&mut self, l: i32) -> &mut Self {
        if l > self.capacity || l < 0 {
            panic!("IllegalArgumentException: newLimit > capacity: ({l} > {})", self.capacity);
        }
        self.limit = l;
        if self.position > l {
            self.position = l;
        }
        if self.mark > l {
            self.mark = -1;
        }
        self
    }
    pub fn mark(&mut self) -> &mut Self {
        self.mark = self.position;
        self
    }
    pub fn reset(&mut self) -> &mut Self {
        if self.mark < 0 {
            panic!("InvalidMarkException");
        }
        self.position = self.mark;
        self
    }
    pub fn clear(&mut self) -> &mut Self {
        self.position = 0;
        self.limit = self.capacity;
        self.mark = -1;
        self
    }
    pub fn flip(&mut self) -> &mut Self {
        self.limit = self.position;
        self.position = 0;
        self.mark = -1;
        self
    }
    pub fn rewind(&mut self) -> &mut Self {
        self.position = 0;
        self.mark = -1;
        self
    }
    pub fn remaining(&self) -> i32 {
        self.limit - self.position
    }
    pub fn has_remaining(&self) -> bool {
        self.position < self.limit
    }
    pub fn order(&self) -> ByteOrder {
        self.order
    }
    pub fn is_direct(&self) -> bool {
        self.bytes.is_direct()
    }

    /// Whether both buffers share storage.
    pub fn shares_storage(&self, other: &Self) -> bool {
        self.bytes.shares_storage(&other.bytes)
    }

    #[inline]
    fn raw(&self) -> &mut [u8] {
        self.bytes.as_mut_slice()
    }

    #[inline]
    fn check_index(&self, index: i32) -> usize {
        if index < 0 || index >= self.limit {
            panic!("IndexOutOfBoundsException: Index {index} out of bounds for length {}", self.limit);
        }
        index as usize * T::SIZE
    }

    /// `get(int)`
    #[inline]
    pub fn get_at(&self, index: i32) -> T {
        let i = self.check_index(index);
        T::read(&self.raw()[i..], self.order)
    }

    /// `put(int, x)`
    #[inline]
    pub fn put_at(&mut self, index: i32, v: T) -> &mut Self {
        let i = self.check_index(index);
        v.write(&mut self.raw()[i..], self.order);
        self
    }

    /// `get()`
    #[inline]
    pub fn get(&mut self) -> T {
        if self.position >= self.limit {
            panic!("BufferUnderflowException");
        }
        let p = self.position;
        self.position += 1;
        self.get_at(p)
    }

    /// `put(x)`
    #[inline]
    pub fn put(&mut self, v: T) -> &mut Self {
        if self.position >= self.limit {
            panic!("BufferOverflowException");
        }
        let p = self.position;
        self.position += 1;
        self.put_at(p, v)
    }

    /// `put(T[] src)`
    pub fn put_slice(&mut self, src: &[T]) -> &mut Self {
        self.put_slice_range(src, 0, src.len() as i32)
    }

    /// `put(T[] src, int offset, int length)`
    pub fn put_slice_range(&mut self, src: &[T], offset: i32, length: i32) -> &mut Self {
        if length > self.remaining() {
            panic!("BufferOverflowException");
        }
        let start = self.position as usize * T::SIZE;
        let raw = self.raw();
        let order = self.order;
        for (k, v) in src[offset as usize..(offset + length) as usize].iter().enumerate() {
            v.write(&mut raw[start + k * T::SIZE..], order);
        }
        self.position += length;
        self
    }

    /// `get(T[] dst)`
    pub fn get_slice(&mut self, dst: &mut [T]) -> &mut Self {
        let n = dst.len() as i32;
        self.get_slice_range(dst, 0, n)
    }

    /// `get(T[] dst, int offset, int length)`
    pub fn get_slice_range(&mut self, dst: &mut [T], offset: i32, length: i32) -> &mut Self {
        if length > self.remaining() {
            panic!("BufferUnderflowException");
        }
        let start = self.position as usize * T::SIZE;
        let raw = self.raw();
        for k in 0..length as usize {
            dst[offset as usize + k] = T::read(&raw[start + k * T::SIZE..], self.order);
        }
        self.position += length;
        self
    }

    /// `put(XxxBuffer src)`: copies the remaining elements of `src`.
    pub fn put_buffer(&mut self, src: &mut Self) -> &mut Self {
        let n = src.remaining();
        if n > self.remaining() {
            panic!("BufferOverflowException");
        }
        for _ in 0..n {
            let v = src.get();
            self.put(v);
        }
        self
    }

    /// `slice()`
    pub fn slice(&self) -> Self {
        let rem = self.remaining();
        let mut bb = self.bytes.duplicate();
        bb.set_limit((self.limit as usize * T::SIZE) as i32);
        bb.set_position((self.position as usize * T::SIZE) as i32);
        TypedBuffer { bytes: bb.slice(), order: self.order, capacity: rem, position: 0, limit: rem, mark: -1, _t: Default::default() }
    }

    /// `duplicate()`
    pub fn duplicate(&self) -> Self {
        self.clone()
    }

    /// `compact()`
    pub fn compact(&mut self) -> &mut Self {
        let rem = self.remaining() as usize;
        let p = self.position as usize * T::SIZE;
        self.raw().copy_within(p..p + rem * T::SIZE, 0);
        self.position = rem as i32;
        self.limit = self.capacity;
        self.mark = -1;
        self
    }

    /// The remaining elements, copied out.
    pub fn to_vec(&self) -> Vec<T> {
        (self.position..self.limit).map(|i| self.get_at(i)).collect()
    }
}

impl<T: BufferElement> Buffer for TypedBuffer<T> {
    fn capacity(&self) -> i32 {
        self.capacity
    }
    fn position(&self) -> i32 {
        self.position
    }
    fn set_position_dyn(&mut self, p: i32) {
        self.set_position(p);
    }
    fn limit(&self) -> i32 {
        self.limit
    }
    fn set_limit_dyn(&mut self, l: i32) {
        self.set_limit(l);
    }
    fn element_size(&self) -> i32 {
        T::SIZE as i32
    }
    fn bytes(&self) -> &[u8] {
        &self.raw()[self.position as usize * T::SIZE..self.limit as usize * T::SIZE]
    }
    fn bytes_mut(&self) -> &mut [u8] {
        &mut self.raw()[self.position as usize * T::SIZE..self.limit as usize * T::SIZE]
    }
    fn byte_order(&self) -> ByteOrder {
        self.order
    }
}

impl ByteBuffer {
    /// `asFloatBuffer()`
    pub fn as_float_buffer(&self) -> FloatBuffer {
        FloatBuffer::view_of(self)
    }
    /// `asShortBuffer()`
    pub fn as_short_buffer(&self) -> ShortBuffer {
        ShortBuffer::view_of(self)
    }
    /// `asIntBuffer()`
    pub fn as_int_buffer(&self) -> IntBuffer {
        IntBuffer::view_of(self)
    }
    /// `asLongBuffer()`
    pub fn as_long_buffer(&self) -> LongBuffer {
        LongBuffer::view_of(self)
    }
    /// `asDoubleBuffer()`
    pub fn as_double_buffer(&self) -> DoubleBuffer {
        DoubleBuffer::view_of(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_share_bytes() {
        let mut bb = ByteBuffer::allocate_direct(16);
        bb.set_order(ByteOrder::LittleEndian);
        let mut fb = bb.as_float_buffer();
        fb.put(1.5).put(-2.0);
        assert_eq!(bb.get_float_at(4), -2.0);
        fb.flip();
        assert_eq!(fb.remaining(), 2);
        assert_eq!(Buffer::bytes(&fb).len(), 8);
        let mut sb = bb.as_short_buffer();
        sb.put_at(7, 5);
        assert_eq!(bb.get_short_at(14), 5);
        let mut ib = IntBuffer::allocate(3);
        ib.put_slice(&[1, 2, 3]);
        ib.set_position(1);
        let s = ib.slice();
        assert_eq!(s.to_vec(), vec![2, 3]);
    }
}
