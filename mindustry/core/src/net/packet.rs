// port of: Mindustry-160.8/core/src/mindustry/net/Packet.java

// PORT-INCOMPLETE: NODATA, BAIS and READ (the shared streams of the generated Call packets: added with RemoteProcess).

//! Port notes: packets are read by the network thread and handled by the main thread, so `Packet` is `Send`;
//! a packet's class identity (the Java `getClass()` used for the packet ids) is its `TypeId`.

use std::any::Any;

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::net::net_connection::NetConnection;

/// Does not get handled unless client is connected.
pub const PRIORITY_LOW: i32 = 0;
/// Gets put in a queue and processed if not connected.
pub const PRIORITY_NORMAL: i32 = 1;
/// Gets handled immediately, regardless of connection status.
pub const PRIORITY_HIGH: i32 = 2;

/// `Packet` (abstract class): every method has the Java default.
pub trait Packet: Any + Send {
    /// `read(Reads read)`
    fn read(&mut self, _read: &mut Reads) {}

    /// `write(Writes write)`
    fn write(&self, _write: &mut Writes) {}

    /// `allow(boolean server)`
    fn allow(&self, _server: bool) -> bool {
        true
    }

    /// `read(Reads read, int length)`
    fn read_length(&mut self, read: &mut Reads, _length: i32) {
        self.read(read);
    }

    /// `handled()`
    fn handled(&mut self) {}

    /// `getPriority()`
    fn get_priority(&self) -> i32 {
        PRIORITY_NORMAL
    }

    /// `handleClient()`
    fn handle_client(&mut self) {}

    /// `handleServer(NetConnection con)`
    fn handle_server(&mut self, _con: &std::sync::Arc<dyn NetConnection>) {}

    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// `((Streamable)packet).incremental()`: `None` if this is not a stream packet.
    fn stream_incremental(&self) -> Option<bool> {
        None
    }

    /// `instanceof Streamable`
    fn as_streamable(&mut self) -> Option<&mut crate::net::streamable::Streamable> {
        None
    }
}

/// Implements the `as_any` methods of [`Packet`].
#[macro_export]
macro_rules! packet_any {
    () => {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    };
}
