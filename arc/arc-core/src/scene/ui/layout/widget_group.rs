// port of: Arc-160.8/arc-core/src/arc/scene/ui/layout/WidgetGroup.java

//! A `Group` that participates in layout and provides a minimum, preferred, and maximum size.
//!
//! The default preferred size of a widget group is 0 and this is almost always overridden by a subclass. The default
//! minimum size returns the preferred size, so a subclass may choose to return 0 for minimum size if it wants to allow
//! itself to be sized smaller than the preferred size. The default maximum size is 0, which means no maximum size.
//!
//! See `Layout` for details on how a widget group should participate in layout. A widget group's mutator methods should
//! call `invalidate()` or `invalidateHierarchy()` as needed. By default, invalidateHierarchy is called when child widgets
//! are added and removed.
//! @author Nathan Sweet
//!
//! Port notes: the Java class has its own private `needsLayout`/`layoutEnabled` fields (they shadow the `Element` ones).

use std::cell::Cell;
use std::rc::Rc;

use crate::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::group::Group;

pub struct WidgetGroup {
    pub group: Group,
    needs_layout: Cell<bool>,
    layout_enabled: Cell<bool>,
}

impl Default for WidgetGroup {
    fn default() -> Self {
        WidgetGroup { group: Group::new(), needs_layout: Cell::new(true), layout_enabled: Cell::new(true) }
    }
}

impl WidgetGroup {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.layout.WidgetGroup",
        get_min_width: Self::get_min_width,
        get_min_height: Self::get_min_height,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        set_layout_enabled: Self::set_layout_enabled,
        validate: Self::validate,
        needs_layout: Self::needs_layout,
        invalidate: Self::invalidate,
        invalidate_hierarchy: Self::invalidate_hierarchy,
        children_changed: Self::children_changed,
        size_changed: Self::size_changed,
        pack: Self::pack,
        set_fill_parent: Self::set_fill_parent,
        layout: Self::layout,
        draw: Self::draw,
        ..Group::VT
    };

    pub fn new() -> Self {
        Self::default()
    }

    /// `new WidgetGroup(Element... actors)`
    pub fn create(actors: Vec<ElementRef>) -> Rc<WidgetGroup> {
        let g = new_element(WidgetGroup::new());
        for actor in actors {
            g.add_child(actor);
        }
        g
    }

    fn w(this: &dyn Element) -> &WidgetGroup {
        this.find_class::<WidgetGroup>().unwrap()
    }

    pub fn get_min_width(this: &dyn Element) -> f32 {
        this.get_pref_width()
    }

    pub fn get_min_height(this: &dyn Element) -> f32 {
        this.get_pref_height()
    }

    pub fn get_pref_width(_this: &dyn Element) -> f32 {
        0.0
    }

    pub fn get_pref_height(_this: &dyn Element) -> f32 {
        0.0
    }

    pub fn set_layout_enabled(this: &dyn Element, enabled: bool) {
        let w = Self::w(this);
        if w.layout_enabled.get() == enabled {
            return;
        }
        w.layout_enabled.set(enabled);
        Self::set_layout_enabled_children(this, enabled);
    }

    fn set_layout_enabled_children(parent: &dyn Element, enabled: bool) {
        for child in parent.get_children() {
            child.set_layout_enabled(enabled);
        }
    }

    pub fn validate(this: &dyn Element) {
        let w = Self::w(this);
        if !w.layout_enabled.get() {
            return;
        }

        let b = this.base();
        if b.fill_parent.get() {
            if let Some(parent) = this.parent() {
                let parent_width = parent.get_width();
                let parent_height = parent.get_height();
                if this.get_width() != parent_width || this.get_height() != parent_height {
                    this.set_width(parent_width);
                    this.set_height(parent_height);
                    this.invalidate();
                }
            }
        }

        if !w.needs_layout.get() {
            return;
        }
        w.needs_layout.set(false);
        this.layout();
    }

    pub fn needs_layout(this: &dyn Element) -> bool {
        Self::w(this).needs_layout.get()
    }

    pub fn invalidate(this: &dyn Element) {
        Self::w(this).needs_layout.set(true);
    }

    pub fn invalidate_hierarchy(this: &dyn Element) {
        this.invalidate();
        if let Some(parent) = this.parent() {
            parent.invalidate_hierarchy();
        }
    }

    pub fn children_changed(this: &dyn Element) {
        this.invalidate_hierarchy();
    }

    pub fn size_changed(this: &dyn Element) {
        this.invalidate();
    }

    pub fn pack(this: &dyn Element) {
        this.set_size(this.get_pref_width(), this.get_pref_height());
        this.validate();
        //Some situations require another layout. Eg, a wrapped label doesn't know its pref height until it knows its width, so it
        //calls invalidateHierarchy() in layout() if its pref height has changed.
        if Self::w(this).needs_layout.get() {
            this.set_size(this.get_pref_width(), this.get_pref_height());
            this.validate();
        }
    }

    pub fn set_fill_parent(this: &dyn Element, fill_parent: bool) {
        this.base().fill_parent.set(fill_parent);
    }

    pub fn layout(_this: &dyn Element) {}

    /// If this method is overridden, the super method or `validate()` should be called to ensure the widget group is laid
    /// out.
    pub fn draw(this: &dyn Element) {
        this.validate();
        Group::draw(this);
    }
}

crate::impl_element!(WidgetGroup, group, WidgetGroup::VT);

impl std::ops::Deref for WidgetGroup {
    type Target = Group;

    fn deref(&self) -> &Group {
        &self.group
    }
}
