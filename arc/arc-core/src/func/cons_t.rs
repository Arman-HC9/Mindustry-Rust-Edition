// port of: Arc-160.8/arc-core/src/arc/func/ConsT.java

/// A cons that throws something.
pub type ConsT<T, E> = std::rc::Rc<dyn Fn(T) -> Result<(), E>>;
