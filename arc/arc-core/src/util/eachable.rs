// port of: Arc-160.8/arc-core/src/arc/util/Eachable.java

/// Something that can be iterated with a consumer.
pub trait Eachable<T> {
    fn each(&self, cons: &mut dyn FnMut(&T));

    /// `instanceof` support for subclasses/implementations that Java code tests with a pattern (Mindustry's `QueryEachable`).
    /// Port addition: the default is `None`.
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        None
    }
}
