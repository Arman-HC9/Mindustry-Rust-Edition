// port of: Arc-160.8/arc-core/src/arc/func/Func.java

pub type Func<P, R> = std::rc::Rc<dyn Fn(P) -> R>;
