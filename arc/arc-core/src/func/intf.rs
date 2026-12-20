// port of: Arc-160.8/arc-core/src/arc/func/Intf.java

pub type Intf<T> = std::rc::Rc<dyn Fn(T) -> i32>;
