// port of: Mindustry-160.8/core/src/mindustry/logic/LDrawable.java

use crate::logic::l_executor::LExecutor;

/// `LDrawable`
pub trait LDrawable {
    /// `drawable(LExecutor exec)`
    fn drawable(&self, exec: &LExecutor) -> bool;
    /// `draw(LongSeq buffer)`
    fn draw(&self, buffer: &mut Vec<i64>);
}
