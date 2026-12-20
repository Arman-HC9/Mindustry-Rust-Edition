// port of: Mindustry-160.8/core/src/mindustry/entities/Mover.java

use std::rc::Rc;

use crate::gen_::Bulletc;

/// Applies custom movement to a bullet. (`Mover`: `move(Bullet bullet)`)
pub type Mover = Rc<dyn Fn(&dyn Bulletc)>;
