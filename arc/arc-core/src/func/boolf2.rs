// port of: Arc-160.8/arc-core/src/arc/func/Boolf2.java

pub type Boolf2<A, B> = std::rc::Rc<dyn Fn(A, B) -> bool>;
