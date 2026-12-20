// port of: Mindustry-160.8/core/src/mindustry/entities/EntityIndexer.java

use std::rc::Rc;

use crate::gen_::Entityc;

/// `EntityIndexer`
pub trait EntityIndexer {
    /// `change(Entityc t, int index)`
    fn change(&self, t: &Rc<dyn Entityc>, index: i32);
}
