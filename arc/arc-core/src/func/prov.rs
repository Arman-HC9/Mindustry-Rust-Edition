// port of: Arc-160.8/arc-core/src/arc/func/Prov.java

pub type Prov<T> = std::rc::Rc<dyn Fn() -> T>;
