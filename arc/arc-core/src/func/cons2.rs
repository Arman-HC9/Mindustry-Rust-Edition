// port of: Arc-160.8/arc-core/src/arc/func/Cons2.java

pub type Cons2<T, N> = std::rc::Rc<dyn Fn(T, N)>;
