// port of: Arc-160.8/arc-core/src/arc/func/Func3.java

pub type Func3<P1, P2, P3, R> = std::rc::Rc<dyn Fn(P1, P2, P3) -> R>;
