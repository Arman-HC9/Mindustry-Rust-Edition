// port of: Arc-160.8/arc-core/src/arc/scene/utils/Cullable.java

//! Allows a parent to set the area that is visible on a child element to allow the child to cull when drawing itself. This
//! must only be used for elements that are not rotated or scaled.
//! @author Nathan Sweet
//!
//! Port notes: the interface is the `set_culling_area` entry of `ElementVt` (`None` when the class is not `Cullable`).

use crate::scene::element::{Element, RectRef};

pub struct Cullable;

impl Cullable {
    /// `instanceof Cullable`
    pub fn is(element: &dyn Element) -> bool {
        element.vt().set_culling_area.is_some()
    }

    /// `((Cullable)element).setCullingArea(cullingArea)`
    /// @param cullingArea The culling area in the child element's coordinates.
    pub fn set_culling_area(element: &dyn Element, culling_area: Option<RectRef>) {
        let f = element.vt().set_culling_area.unwrap_or_else(|| panic!("ClassCastException: {} is not Cullable", element.vt().class_name));
        f(element, culling_area);
    }
}
