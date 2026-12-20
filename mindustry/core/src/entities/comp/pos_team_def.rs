// port of: Mindustry-160.8/core/src/mindustry/entities/comp/PosTeamDef.java

use mindustry_attrs::*;

// dummy target definition
#[implements(Teamc)]
#[entity_def(Teamc; genio = false)]
#[component]
pub struct PosTeamDef;
