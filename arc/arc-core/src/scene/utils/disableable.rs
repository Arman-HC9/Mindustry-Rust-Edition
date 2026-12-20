// port of: Arc-160.8/arc-core/src/arc/scene/utils/Disableable.java

//! An element that can be disabled.
//!
//! Port notes: the interface is the `is_disabled`/`set_disabled` entries of `ElementVt` (`None` when the class is not
//! `Disableable`).

use crate::scene::element::Element;

pub struct Disableable;

impl Disableable {
    /// `instanceof Disableable`
    pub fn is(element: &dyn Element) -> bool {
        element.vt().is_disabled.is_some()
    }

    /// `((Disableable)element).isDisabled()`
    pub fn is_disabled(element: &dyn Element) -> bool {
        let f = element.vt().is_disabled.unwrap_or_else(|| panic!("ClassCastException: {} is not Disableable", element.vt().class_name));
        f(element)
    }

    /// `((Disableable)element).setDisabled(isDisabled)`
    pub fn set_disabled(element: &dyn Element, is_disabled: bool) {
        let f = element.vt().set_disabled.unwrap_or_else(|| panic!("ClassCastException: {} is not Disableable", element.vt().class_name));
        f(element, is_disabled);
    }
}
