// port of: Mindustry-160.8/core/src/mindustry/entities/comp/RotComp.java

use mindustry_attrs::*;

#[implements(Entityc)]
#[component]
pub struct RotComp {
    #[sync_field(false)]
    #[sync_local]
    rotation: f32,
}
