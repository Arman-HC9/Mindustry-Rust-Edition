// port of: Mindustry-160.8/core/src/mindustry/logic/Ranged.java

use crate::gen_::{Posc, Teamc};

/// `Ranged`
pub trait Ranged: Posc + Teamc {
    /// `range()`
    fn range(&self) -> f32;
}
