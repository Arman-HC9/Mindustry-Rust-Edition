// port of: Mindustry-160.8/core/src/mindustry/logic/LReadable.java

use crate::logic::l_executor::LExecutor;
use crate::logic::l_var::LVarRef;

/// `LReadable`
pub trait LReadable {
    /// `readable(LExecutor exec)`
    fn readable(&self, exec: &LExecutor) -> bool;
    /// `read(LVar position, LVar output)`
    fn read(&self, position: &LVarRef, output: &LVarRef);
}
