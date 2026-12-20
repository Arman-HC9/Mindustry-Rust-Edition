// port of: Arc-160.8/arc-core/src/arc/func/Boolp.java

pub type Boolp = std::rc::Rc<dyn Fn() -> bool>;
