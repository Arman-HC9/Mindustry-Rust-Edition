// port of: Mindustry-160.8/core/src/mindustry/net/ValidateException.java

use std::rc::Rc;

use arc_core::rt::thread_owned::ThreadOwned;

use crate::gen_::Playerc;

/// Thrown when a client sends invalid information.
///
/// Port notes: Java throws it as a `RuntimeException`; here it is the payload of a panic (`std::panic::panic_any`), caught
/// by the packet handler (`NetServer`).
pub struct ValidateException {
    pub message: String,
    pub player: ThreadOwned<Option<Rc<dyn Playerc>>>,
}

impl ValidateException {
    /// `ValidateException(Player player, String s)`
    pub fn new(player: Option<Rc<dyn Playerc>>, s: &str) -> ValidateException {
        ValidateException { message: s.to_string(), player: ThreadOwned::owned_here(player) }
    }
}

impl std::fmt::Display for ValidateException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ValidateException: {}", self.message)
    }
}
