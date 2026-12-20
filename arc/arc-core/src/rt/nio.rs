//! `java.nio` buffers: `ByteBuffer` with Java's position/limit/mark/order semantics.
//!
//! Storage is shared like Java's: `duplicate()`, `slice()` (and later typed views) see the same
//! bytes. As in Java, concurrent access to the same storage must be synchronized by the caller
//! (the storage is `Send + Sync` so buffers can live inside mutex-guarded connections).
//! A Java *variable* referring to a buffer (same position for all users) is an
//! `Rc<RefCell<ByteBuffer>>` / `Arc<Mutex<ByteBuffer>>` at the use site.
//!
//! Java exceptions become panics: `BufferUnderflowException`, `BufferOverflowException`,
//! `IndexOutOfBoundsException`, `IllegalArgumentException`, `InvalidMarkException`.

use std::cell::UnsafeCell;
use std::sync::Arc;

/// `java.nio.ByteOrder`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ByteOrder {
    BigEndian,
    LittleEndian,
}

impl ByteOrder {
    /// `ByteOrder.nativeOrder()`
    pub fn native_order() -> ByteOrder {
        if cfg!(target_endian = "little") { ByteOrder::LittleEndian } else { ByteOrder::BigEndian }
    }
}

/// Fixed-size shared byte storage.
pub struct Storage {
    bytes: UnsafeCell<Box<[u8]>>,
}

// SAFETY: like Java heap/direct buffers, data races are prevented by the callers' synchronization;
// no reference into the storage outlives a single buffer method call.
unsafe impl Send for Storage {}
unsafe impl Sync for Storage {}

impl Storage {
    fn new(bytes: Box<[u8]>) -> Arc<Storage> {
        Arc::new(Storage { bytes: UnsafeCell::new(bytes) })
    }

    #[allow(clippy::mut_from_ref)]
    #[inline]
    fn slice_mut(&self) -> &mut [u8] {
        // SAFETY: see the type-level comment; the borrow ends within the calling method.
        unsafe { &mut *self.bytes.get() }
    }

    #[inline]
    fn slice(&self) -> &[u8] {
        // SAFETY: as above.
        unsafe { &*self.bytes.get() }
    }
}

#[derive(Clone)]
pub struct ByteBuffer {
    storage: Arc<Storage>,
    /// Start of this buffer in the storage (for slices).
    offset: usize,
    capacity: i32,
    position: i32,
    limit: i32,
    mark: i32,
    order: ByteOrder,
    direct: bool,
    read_only: bool,
}

impl std::fmt::Debug for ByteBuffer {
    /// Same text as Java's `toString()`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "java.nio.{}[pos={} lim={} cap={}]",
            if self.direct { "DirectByteBuffer" } else { "HeapByteBuffer" },
            self.position,
            self.limit,
            self.capacity
        )
    }
}

impl std::fmt::Display for ByteBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

macro_rules! prim_access {
    ($get:ident, $get_at:ident, $put:ident, $put_at:ident, $t:ty, $n:expr) => {
        pub fn $get(&mut self) -> $t {
            let i = self.next_get($n);
            self.$get_at(i)
        }

        pub fn $get_at(&self, index: i32) -> $t {
            let i = self.check_index(index, $n);
            let mut b = [0u8; $n];
            b.copy_from_slice(&self.storage.slice()[i..i + $n]);
            match self.order {
                ByteOrder::BigEndian => <$t>::from_be_bytes(b),
                ByteOrder::LittleEndian => <$t>::from_le_bytes(b),
            }
        }

        pub fn $put(&mut self, value: $t) -> &mut Self {
            let i = self.next_put($n);
            self.$put_at(i, value)
        }

        pub fn $put_at(&mut self, index: i32, value: $t) -> &mut Self {
            self.check_writable();
            let i = self.check_index(index, $n);
            let b = match self.order {
                ByteOrder::BigEndian => value.to_be_bytes(),
                ByteOrder::LittleEndian => value.to_le_bytes(),
            };
            self.storage.slice_mut()[i..i + $n].copy_from_slice(&b);
            self
        }
    };
}

impl ByteBuffer {
    fn from_storage(storage: Arc<Storage>, capacity: i32, direct: bool) -> Self {
        ByteBuffer {
            storage,
            offset: 0,
            capacity,
            position: 0,
            limit: capacity,
            mark: -1,
            order: ByteOrder::BigEndian,
            direct,
            read_only: false,
        }
    }

    /// `ByteBuffer.allocate(capacity)`: zero-filled, big-endian.
    pub fn allocate(capacity: i32) -> Self {
        if capacity < 0 {
            panic!("IllegalArgumentException: capacity < 0: ({capacity} < 0)");
        }
        Self::from_storage(Storage::new(vec![0u8; capacity as usize].into_boxed_slice()), capacity, false)
    }

    /// `ByteBuffer.allocateDirect(capacity)`
    pub fn allocate_direct(capacity: i32) -> Self {
        let mut b = Self::allocate(capacity);
        b.direct = true;
        b
    }

    /// `ByteBuffer.wrap(byte[] array)`: the buffer owns the bytes (get them back with `to_vec`/`array`).
    pub fn wrap(array: Vec<u8>) -> Self {
        let cap = array.len() as i32;
        Self::from_storage(Storage::new(array.into_boxed_slice()), cap, false)
    }

    /// `ByteBuffer.wrap(byte[] array, int offset, int length)`
    pub fn wrap_range(array: Vec<u8>, offset: i32, length: i32) -> Self {
        let mut b = Self::wrap(array);
        b.set_limit(offset + length);
        b.set_position(offset);
        b
    }

    pub fn capacity(&self) -> i32 {
        self.capacity
    }

    pub fn position(&self) -> i32 {
        self.position
    }

    /// `position(int newPosition)`
    pub fn set_position(&mut self, new_position: i32) -> &mut Self {
        if new_position > self.limit || new_position < 0 {
            panic!("IllegalArgumentException: newPosition > limit: ({new_position} > {})", self.limit);
        }
        if self.mark > new_position {
            self.mark = -1;
        }
        self.position = new_position;
        self
    }

    pub fn limit(&self) -> i32 {
        self.limit
    }

    /// `limit(int newLimit)`
    pub fn set_limit(&mut self, new_limit: i32) -> &mut Self {
        if new_limit > self.capacity || new_limit < 0 {
            panic!("IllegalArgumentException: newLimit > capacity: ({new_limit} > {})", self.capacity);
        }
        self.limit = new_limit;
        if self.position > new_limit {
            self.position = new_limit;
        }
        if self.mark > new_limit {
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
        let rem = self.limit - self.position;
        if rem > 0 { rem } else { 0 }
    }

    pub fn has_remaining(&self) -> bool {
        self.position < self.limit
    }

    pub fn is_direct(&self) -> bool {
        self.direct
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    pub fn has_array(&self) -> bool {
        !self.direct && !self.read_only
    }

    /// `arrayOffset()`
    pub fn array_offset(&self) -> i32 {
        self.offset as i32
    }

    pub fn order(&self) -> ByteOrder {
        self.order
    }

    /// `order(ByteOrder bo)`
    pub fn set_order(&mut self, order: ByteOrder) -> &mut Self {
        self.order = order;
        self
    }

    /// `duplicate()`: shares the content, independent position/limit/mark (order is reset to
    /// big-endian, as in Java).
    pub fn duplicate(&self) -> ByteBuffer {
        let mut b = self.clone();
        b.order = ByteOrder::BigEndian;
        b
    }

    /// `slice()`: shares the content from the position to the limit.
    pub fn slice(&self) -> ByteBuffer {
        let rem = self.remaining();
        ByteBuffer {
            storage: self.storage.clone(),
            offset: self.offset + self.position as usize,
            capacity: rem,
            position: 0,
            limit: rem,
            mark: -1,
            order: ByteOrder::BigEndian,
            direct: self.direct,
            read_only: self.read_only,
        }
    }

    /// `asReadOnlyBuffer()`
    pub fn as_read_only_buffer(&self) -> ByteBuffer {
        let mut b = self.duplicate();
        b.read_only = true;
        b
    }

    /// Whether the two buffers share their storage (Java reference/view identity of the content).
    pub fn shares_storage(&self, other: &ByteBuffer) -> bool {
        Arc::ptr_eq(&self.storage, &other.storage)
    }

    fn check_writable(&self) {
        if self.read_only {
            panic!("ReadOnlyBufferException");
        }
    }

    #[inline]
    fn next_get(&mut self, n: i32) -> i32 {
        let p = self.position;
        if self.limit - p < n {
            panic!("BufferUnderflowException");
        }
        self.position = p + n;
        p
    }

    #[inline]
    fn next_put(&mut self, n: i32) -> i32 {
        let p = self.position;
        if self.limit - p < n {
            panic!("BufferOverflowException");
        }
        self.position = p + n;
        p
    }

    /// Absolute index check; returns the storage index.
    #[inline]
    fn check_index(&self, index: i32, n: i32) -> usize {
        if index < 0 || n > self.limit - index {
            panic!("IndexOutOfBoundsException: Index {index} out of bounds for length {}", self.limit);
        }
        self.offset + index as usize
    }

    /// `get()`
    pub fn get(&mut self) -> i8 {
        let i = self.next_get(1);
        self.get_at(i)
    }

    /// `get(int index)`
    pub fn get_at(&self, index: i32) -> i8 {
        let i = self.check_index(index, 1);
        self.storage.slice()[i] as i8
    }

    /// `put(byte b)`
    pub fn put(&mut self, b: i8) -> &mut Self {
        let i = self.next_put(1);
        self.put_at(i, b)
    }

    /// `put(int index, byte b)`
    pub fn put_at(&mut self, index: i32, b: i8) -> &mut Self {
        self.check_writable();
        let i = self.check_index(index, 1);
        self.storage.slice_mut()[i] = b as u8;
        self
    }

    /// `get(byte[] dst)`
    pub fn get_bytes(&mut self, dst: &mut [u8]) -> &mut Self {
        let len = dst.len() as i32;
        self.get_bytes_range(dst, 0, len)
    }

    /// `get(byte[] dst, int offset, int length)`
    pub fn get_bytes_range(&mut self, dst: &mut [u8], offset: i32, length: i32) -> &mut Self {
        if offset < 0 || length < 0 || offset as usize + length as usize > dst.len() {
            panic!("IndexOutOfBoundsException");
        }
        if length > self.remaining() {
            panic!("BufferUnderflowException");
        }
        let p = self.offset + self.position as usize;
        dst[offset as usize..(offset + length) as usize].copy_from_slice(&self.storage.slice()[p..p + length as usize]);
        self.position += length;
        self
    }

    /// `put(byte[] src)`
    pub fn put_bytes(&mut self, src: &[u8]) -> &mut Self {
        self.put_bytes_range(src, 0, src.len() as i32)
    }

    /// `put(byte[] src, int offset, int length)`
    pub fn put_bytes_range(&mut self, src: &[u8], offset: i32, length: i32) -> &mut Self {
        self.check_writable();
        if offset < 0 || length < 0 || offset as usize + length as usize > src.len() {
            panic!("IndexOutOfBoundsException");
        }
        if length > self.remaining() {
            panic!("BufferOverflowException");
        }
        let p = self.offset + self.position as usize;
        self.storage.slice_mut()[p..p + length as usize].copy_from_slice(&src[offset as usize..(offset + length) as usize]);
        self.position += length;
        self
    }

    /// `put(ByteBuffer src)`: copies the remaining bytes of `src` (advancing both positions).
    pub fn put_buffer(&mut self, src: &mut ByteBuffer) -> &mut Self {
        if Arc::ptr_eq(&self.storage, &src.storage) && self.offset == src.offset && std::ptr::eq(self, src) {
            panic!("IllegalArgumentException: The source buffer is this buffer");
        }
        self.check_writable();
        let n = src.remaining();
        if n > self.remaining() {
            panic!("BufferOverflowException");
        }
        let sp = src.offset + src.position as usize;
        let dp = self.offset + self.position as usize;
        if Arc::ptr_eq(&self.storage, &src.storage) {
            self.storage.slice_mut().copy_within(sp..sp + n as usize, dp);
        } else {
            self.storage.slice_mut()[dp..dp + n as usize].copy_from_slice(&src.storage.slice()[sp..sp + n as usize]);
        }
        src.position += n;
        self.position += n;
        self
    }

    /// `compact()`: moves the remaining bytes to the start; position = remaining, limit = capacity.
    pub fn compact(&mut self) -> &mut Self {
        self.check_writable();
        let rem = self.remaining();
        let p = self.offset + self.position as usize;
        let o = self.offset;
        self.storage.slice_mut().copy_within(p..p + rem as usize, o);
        self.position = rem;
        self.limit = self.capacity;
        self.mark = -1;
        self
    }

    /// The backing bytes of this buffer (from its offset, `capacity` bytes) — Java `array()` view.
    /// The slice must not be kept across other operations on buffers sharing the storage.
    pub fn as_slice(&self) -> &[u8] {
        &self.storage.slice()[self.offset..self.offset + self.capacity as usize]
    }

    /// Mutable view of the backing bytes (see `as_slice`).
    #[allow(clippy::mut_from_ref)]
    pub fn as_mut_slice(&self) -> &mut [u8] {
        &mut self.storage.slice_mut()[self.offset..self.offset + self.capacity as usize]
    }

    /// A copy of the backing bytes (the content of Java's `array()`).
    pub fn to_vec(&self) -> Vec<u8> {
        self.as_slice().to_vec()
    }

    prim_access!(get_short, get_short_at, put_short, put_short_at, i16, 2);
    prim_access!(get_int, get_int_at, put_int, put_int_at, i32, 4);
    prim_access!(get_long, get_long_at, put_long, put_long_at, i64, 8);

    pub fn get_char(&mut self) -> u16 {
        self.get_short() as u16
    }

    pub fn get_char_at(&self, index: i32) -> u16 {
        self.get_short_at(index) as u16
    }

    pub fn put_char(&mut self, c: u16) -> &mut Self {
        self.put_short(c as i16)
    }

    pub fn put_char_at(&mut self, index: i32, c: u16) -> &mut Self {
        self.put_short_at(index, c as i16)
    }

    /// Floats are stored with their raw bits (Java `putFloat` uses `floatToRawIntBits`).
    pub fn get_float(&mut self) -> f32 {
        f32::from_bits(self.get_int() as u32)
    }

    pub fn get_float_at(&self, index: i32) -> f32 {
        f32::from_bits(self.get_int_at(index) as u32)
    }

    pub fn put_float(&mut self, f: f32) -> &mut Self {
        self.put_int(f.to_bits() as i32)
    }

    pub fn put_float_at(&mut self, index: i32, f: f32) -> &mut Self {
        self.put_int_at(index, f.to_bits() as i32)
    }

    pub fn get_double(&mut self) -> f64 {
        f64::from_bits(self.get_long() as u64)
    }

    pub fn get_double_at(&self, index: i32) -> f64 {
        f64::from_bits(self.get_long_at(index) as u64)
    }

    pub fn put_double(&mut self, d: f64) -> &mut Self {
        self.put_long(d.to_bits() as i64)
    }

    pub fn put_double_at(&mut self, index: i32, d: f64) -> &mut Self {
        self.put_long_at(index, d.to_bits() as i64)
    }
}

impl PartialEq for ByteBuffer {
    /// Java `equals`: same remaining content.
    fn eq(&self, other: &Self) -> bool {
        let a = &self.storage.slice()[self.offset + self.position as usize..self.offset + self.limit as usize];
        let b = &other.storage.slice()[other.offset + other.position as usize..other.offset + other.limit as usize];
        a == b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        let mut b = ByteBuffer::allocate(16);
        b.put_int(0x01020304).put_short(-2).put(7);
        assert_eq!(b.position(), 7);
        b.flip();
        assert_eq!(b.get_int(), 0x01020304);
        assert_eq!(b.get_short(), -2);
        assert_eq!(b.get(), 7);
        assert!(!b.has_remaining());
        b.clear();
        b.set_order(ByteOrder::LittleEndian);
        assert_eq!(b.get_int_at(0), 0x04030201);
        let mut s = b.slice();
        s.put_at(0, 9);
        assert_eq!(b.get_at(0), 9);
        b.set_position(2);
        b.compact();
        assert_eq!(b.position(), 14);
        assert_eq!(b.get_at(0), 3);
        assert_eq!(format!("{b}"), "java.nio.HeapByteBuffer[pos=14 lim=16 cap=16]");
    }
}
