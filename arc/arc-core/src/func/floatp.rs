// port of: Arc-160.8/arc-core/src/arc/func/Floatp.java

pub type Floatp = std::rc::Rc<dyn Fn() -> f32>;
