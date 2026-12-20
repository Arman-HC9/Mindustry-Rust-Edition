// port of: Arc-160.8/extensions/arcnet/src/arc/net/DcReason.java

arc_core::java_enum! {
    /// Why a connection was closed.
    pub enum DcReason {
        timeout,
        closed,
        error,
    }
}
