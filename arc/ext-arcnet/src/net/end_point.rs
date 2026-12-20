// port of: Arc-160.8/extensions/arcnet/src/arc/net/EndPoint.java

//! Represents the local end point of a connection.
//! @author Nathan Sweet <misc@n4te.com>

use std::io;
use std::thread::ThreadId;

use super::net_listener::NetListenerRef;

pub trait EndPoint: Send + Sync {
    /// Adds a listener to the endpoint. If the listener already exists, it is *not* added again.
    fn add_listener(&self, listener: NetListenerRef);

    fn remove_listener(&self, listener: &NetListenerRef);

    /// Continually updates this end point until `stop()` is called.
    fn run(&self);

    /// Starts a new thread that calls `run()`.
    fn start(&self);

    /// Closes this end point and causes `run()` to return.
    fn stop(&self);

    /// @see Client
    /// @see Server
    fn close(&self);

    /// @see Client#update(int)
    /// @see Server#update(int)
    fn update(&self, timeout: i32) -> io::Result<()>;

    /// Returns the last thread that called `update(int)` for this end point. This can be useful to detect when long
    /// running code will be run on the update thread.
    fn get_update_thread(&self) -> Option<ThreadId>;
}
