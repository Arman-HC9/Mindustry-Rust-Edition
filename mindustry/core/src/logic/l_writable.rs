// port of: Mindustry-160.8/core/src/mindustry/logic/LWritable.java

use crate::logic::l_executor::LExecutor;
use crate::logic::l_var::LVarRef;

/// `LWritable`
pub trait LWritable {
    /// `writable(LExecutor exec)`
    fn writable(&self, exec: &LExecutor) -> bool;
    /// `write(LVar position, LVar value)`
    fn write(&self, position: &LVarRef, value: &LVarRef);
}
