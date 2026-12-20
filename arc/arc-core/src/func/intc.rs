// port of: Arc-160.8/arc-core/src/arc/func/Intc.java

pub type Intc = std::rc::Rc<dyn Fn(i32)>;
