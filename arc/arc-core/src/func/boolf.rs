// port of: Arc-160.8/arc-core/src/arc/func/Boolf.java

pub type Boolf<T> = std::rc::Rc<dyn Fn(T) -> bool>;
