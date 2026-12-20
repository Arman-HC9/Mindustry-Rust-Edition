// port of: Arc-160.8/arc-core/src/arc/util/Disposable.java

/// Interface for disposable resources.
/// @author mzechner
pub trait Disposable {
    /// Releases all resources of this object.
    fn dispose(&mut self);

    fn is_disposed(&self) -> bool {
        false
    }
}
