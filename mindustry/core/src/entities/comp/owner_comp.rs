// port of: Mindustry-160.8/core/src/mindustry/entities/comp/OwnerComp.java

use std::rc::Rc;

use mindustry_attrs::*;

use crate::gen_::*;

#[component]
pub struct OwnerComp {
    owner: Option<Rc<dyn Entityc>>,
}
