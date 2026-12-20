// port of: Arc-160.8/arc-core/unsafe/Java16Buffers.java

//! Buffer copies with the Java 16 bulk `put(int, ByteBuffer, int, int)` API (compiled separately in Java because of its
//! target level).

use crate::rt::nio::ByteBuffer;

pub struct Java16Buffers;

impl Java16Buffers {
    /// `dst.put(dstPos, src, srcPos, len)`: an absolute bulk copy that leaves both buffers' positions and limits unchanged.
    pub fn copy(src: &ByteBuffer, src_pos: i32, dst: &ByteBuffer, dst_pos: i32, len: i32) {
        if len == 0 {
            return;
        }
        if len < 0 || src_pos < 0 || dst_pos < 0 {
            panic!("IndexOutOfBoundsException: copy of {len} bytes from {src_pos} to {dst_pos}");
        }
        let (so, d, l) = (src_pos as usize, dst_pos as usize, len as usize);
        if so + l > src.capacity() as usize || d + l > dst.capacity() as usize {
            panic!("IndexOutOfBoundsException: copy of {len} bytes from {src_pos} to {dst_pos}");
        }
        if src.shares_storage(dst) {
            // same storage: copy through a temporary (Java's buffer copy is memmove-like)
            let tmp = src.as_slice()[so..so + l].to_vec();
            dst.as_mut_slice()[d..d + l].copy_from_slice(&tmp);
        } else {
            dst.as_mut_slice()[d..d + l].copy_from_slice(&src.as_slice()[so..so + l]);
        }
    }
}
