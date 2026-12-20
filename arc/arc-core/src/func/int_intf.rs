// port of: Arc-160.8/arc-core/src/arc/func/IntIntf.java

pub type IntIntf = std::rc::Rc<dyn Fn(i32) -> i32>;
