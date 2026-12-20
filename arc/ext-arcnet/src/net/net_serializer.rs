// port of: Arc-160.8/extensions/arcnet/src/arc/net/NetSerializer.java

//! Controls how objects are transmitted over the network.
//!
//! Every client connection on the server uses a separate instance for TCP transmissions and the *same* instance for UDP
//! ones. Therefore all implementing classes have to be synchronized or made thread-safe otherwise.

use std::any::Any;
use std::sync::Arc;

use arc_core::rt::nio::ByteBuffer;

/// A transmitted object (Java `Object`).
pub type NetObject = Arc<dyn Any + Send + Sync>;

pub trait NetSerializer: Send + Sync {
    /// Writes `object` (panics like a Java exception on failure).
    fn write(&self, buffer: &mut ByteBuffer, object: &(dyn Any + Send + Sync));

    /// Reads an object (`null` → `None`).
    fn read(&self, buffer: &mut ByteBuffer) -> Option<NetObject>;

    /// The fixed number of bytes that will be written by `writeLength(ByteBuffer, int)` and read by
    /// `readLength(ByteBuffer)`.
    fn get_length_length(&self) -> i32 {
        2
    }

    fn write_length(&self, buffer: &mut ByteBuffer, length: i32) {
        buffer.put_short(length as i16);
    }

    fn read_length(&self, buffer: &mut ByteBuffer) -> i32 {
        buffer.get_short() as i32 & 0xffff //convert to unsigned short for a higher max packet size
    }
}
