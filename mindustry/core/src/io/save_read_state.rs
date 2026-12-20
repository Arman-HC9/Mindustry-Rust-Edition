// port of: Mindustry-160.8/core/src/mindustry/io/SaveReadState.java

use std::rc::Rc;

use crate::gen_::Buildingc;
use crate::world::world_context::WorldContext;

/// `SaveReadState`
pub struct SaveReadState {
    pub context: Rc<dyn WorldContext>,
    /// true when generating a map preview
    pub preview: bool,
    pub rule_string: Option<String>,
    pub all_buildings: Vec<Rc<dyn Buildingc>>,
}

impl SaveReadState {
    /// `SaveReadState(WorldContext context)`
    pub fn new(context: Rc<dyn WorldContext>) -> SaveReadState {
        SaveReadState { context, preview: false, rule_string: None, all_buildings: Vec::new() }
    }
}
