// port of: Arc-160.8/arc-core/unsafe/UnsafeBuffers.java

//! Raw memory copies between direct buffers (Java: `sun.misc.Unsafe.copyMemory` on the buffers' addresses).
//!
//! Port notes: Rust can always copy the backing storage directly, so initialization never fails.

use std::sync::atomic::{AtomicBool, Ordering};

use super::java16_buffers::Java16Buffers;
use crate::rt::nio::ByteBuffer;

static FAILED: AtomicBool = AtomicBool::new(false);
static INITIALIZED: AtomicBool = AtomicBool::new(false);

pub struct UnsafeBuffers;

impl UnsafeBuffers {
    /// `UnsafeBuffers.failed`
    pub fn failed() -> bool {
        FAILED.load(Ordering::Relaxed)
    }

    /// `UnsafeBuffers.initialized`
    pub fn initialized() -> bool {
        INITIALIZED.load(Ordering::Relaxed)
    }

    pub fn check_init() {
        if INITIALIZED.swap(true, Ordering::Relaxed) {
            return;
        }
        FAILED.store(false, Ordering::Relaxed);
    }

    /// Copies `length` bytes from `src` at `srcPos` to `dst` at `dstPos`, ignoring positions and limits.
    pub fn copy(src: &ByteBuffer, src_pos: i32, dst: &ByteBuffer, dst_pos: i32, length: i32) {
        Java16Buffers::copy(src, src_pos, dst, dst_pos, length);
    }
}
