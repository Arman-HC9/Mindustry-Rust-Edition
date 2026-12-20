// port of: Arc-160.8/arc-core/src/arc/func/Cons3.java

pub type Cons3<P1, P2, P3> = std::rc::Rc<dyn Fn(P1, P2, P3)>;
