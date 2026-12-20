// port of: Arc-160.8/arc-core/src/arc/func/Boolc.java

pub type Boolc = std::rc::Rc<dyn Fn(bool)>;
