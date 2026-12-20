// port of: Mindustry-160.8/core/src/mindustry/logic/LPrintable.java

use crate::logic::l_executor::LExecutor;

/// `LPrintable`
pub trait LPrintable {
    /// `printable(LExecutor exec)`
    fn printable(&self, exec: &LExecutor) -> bool;
    /// `print(StringBuilder text)` (the text buffer is UTF-16 like the Java `StringBuilder`)
    fn print(&self, text: &mut Vec<u16>);
}
