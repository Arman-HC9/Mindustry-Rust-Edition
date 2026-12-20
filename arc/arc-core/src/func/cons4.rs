// port of: Arc-160.8/arc-core/src/arc/func/Cons4.java

pub type Cons4<P1, P2, P3, P4> = std::rc::Rc<dyn Fn(P1, P2, P3, P4)>;
