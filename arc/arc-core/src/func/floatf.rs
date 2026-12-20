// port of: Arc-160.8/arc-core/src/arc/func/Floatf.java

pub type Floatf<T> = std::rc::Rc<dyn Fn(T) -> f32>;
