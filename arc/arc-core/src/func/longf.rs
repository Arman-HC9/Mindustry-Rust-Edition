// port of: Arc-160.8/arc-core/src/arc/func/Longf.java

pub type Longf<T> = std::rc::Rc<dyn Fn(T) -> i64>;
