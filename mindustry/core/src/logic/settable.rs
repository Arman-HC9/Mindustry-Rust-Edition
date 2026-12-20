// port of: Mindustry-160.8/core/src/mindustry/logic/Settable.java

use crate::ctype::content::ContentT;
use crate::logic::l_access::LAccess;
use crate::logic::l_var::LObj;

/// `Settable`
pub trait Settable {
    /// `setProp(LAccess prop, double value)`
    fn set_prop(&self, prop: LAccess, value: f64);
    /// `setProp(LAccess prop, Object value)`
    fn set_prop_obj(&self, prop: LAccess, value: Option<LObj>);
    /// `setProp(UnlockableContent content, double value)`
    fn set_prop_content(&self, content: &'static dyn ContentT, value: f64);
}
