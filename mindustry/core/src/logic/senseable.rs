// port of: Mindustry-160.8/core/src/mindustry/logic/Senseable.java

//! Port notes: `senseObject` returns a Java `Object` that may be the sentinel `noSensed`: [`Sensed`].

use crate::ctype::content::ContentT;
use crate::logic::l_access::LAccess;
use crate::logic::l_var::LObj;

/// The result of `senseObject`: `noSensed`, or an object (`null` = `Value(None)`).
#[derive(Clone)]
pub enum Sensed {
    /// `Senseable.noSensed`
    NoSensed,
    Value(Option<LObj>),
}

/// `Senseable`
pub trait Senseable {
    /// `sense(LAccess sensor)`
    fn sense(&self, sensor: LAccess) -> f64;

    /// `sense(Content content)`
    fn sense_content(&self, _content: &'static dyn ContentT) -> f64 {
        0.0
    }

    /// `senseObject(LAccess sensor)`
    fn sense_object(&self, _sensor: LAccess) -> Sensed {
        Sensed::NoSensed
    }
}
