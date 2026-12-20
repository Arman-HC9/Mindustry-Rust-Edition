// port of: Arc-160.8/arc-core/src/arc/func/Intp.java

pub type Intp = std::rc::Rc<dyn Fn() -> i32>;
