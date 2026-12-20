// port of: Arc-160.8/arc-core/src/arc/func/Func2.java

pub type Func2<P1, P2, R> = std::rc::Rc<dyn Fn(P1, P2) -> R>;
