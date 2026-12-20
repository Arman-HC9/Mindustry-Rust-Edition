// port of: Arc-160.8/extensions/arcnet/src/arc/net/TcpIdleSender.java

//! Sends objects while the connection is idle (a `NetListener`); [`IdleSource`] is the abstract part.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

use super::connection::Connection;
use super::net_listener::{NetListener, NetListenerRef};
use super::net_serializer::NetObject;

pub trait IdleSource: Send + Sync {
    /// Called once, before the first send. Subclasses can override this method to send something so the receiving side
    /// expects subsequent objects.
    fn start(&self) {}

    /// Returns the next object to send, or null if no more objects will be sent.
    fn next(&self) -> Option<NetObject>;
}

pub struct TcpIdleSender<S: IdleSource> {
    me: Weak<TcpIdleSender<S>>,
    started: AtomicBool,
    pub source: S,
}

impl<S: IdleSource + 'static> TcpIdleSender<S> {
    pub fn new(source: S) -> Arc<TcpIdleSender<S>> {
        Arc::new_cyclic(|me| TcpIdleSender { me: me.clone(), started: AtomicBool::new(false), source })
    }
}

impl<S: IdleSource + 'static> NetListener for TcpIdleSender<S> {
    fn idle(&self, connection: &Arc<Connection>) {
        if !self.started.swap(true, Ordering::SeqCst) {
            self.source.start();
        }
        loop {
            match self.source.next() {
                None => {
                    if let Some(me) = self.me.upgrade() {
                        let me: NetListenerRef = me;
                        connection.remove_listener(&me);
                    }
                    break;
                }
                Some(object) => {
                    connection.send_tcp(&*object);
                }
            }
            if !connection.is_idle() {
                break;
            }
        }
    }
}
