// port of: Arc-160.8/arc-core/src/arc/func/Cons.java

pub type Cons<T> = std::rc::Rc<dyn Fn(T)>;
