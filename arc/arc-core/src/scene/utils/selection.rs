// port of: Arc-160.8/arc-core/src/arc/scene/utils/Selection.java

//! Manages selected objects. Optionally fires a `ChangeEvent` on an element. Selection changes can be vetoed via
//! `ChangeEvent#cancel()`.
//! @author Nathan Sweet
//!
//! Port notes: the protected `changed()` (overridden by anonymous subclasses) is the optional `on_changed` hook. The
//! element is held weakly (it usually owns the selection).

use std::cell::{Cell, Ref, RefCell};
use std::fmt;
use std::rc::{Rc, Weak};

use crate::core::Core;
use crate::rt::java::JavaHash;
use crate::scene::element::{Element, ElementExt};
use crate::scene::event::change_listener::ChangeEvent;
use crate::struct_::ordered_set::OrderedSet;
use crate::struct_::seq::Seq;

pub type SelectionChanged<T> = Rc<dyn Fn(&Selection<T>)>;

pub struct Selection<T: JavaHash + PartialEq + Clone> {
    pub(crate) selected: RefCell<OrderedSet<T>>,
    old: RefCell<OrderedSet<T>>,
    pub(crate) is_disabled: Cell<bool>,
    pub(crate) multiple: Cell<bool>,
    pub(crate) required: Cell<bool>,
    pub(crate) last_selected: RefCell<Option<T>>,
    element: RefCell<Option<Weak<dyn Element>>>,
    toggle: Cell<bool>,
    programmatic_change_events: Cell<bool>,
    /// `changed()` (protected, overridable)
    pub on_changed: RefCell<Option<SelectionChanged<T>>>,
}

impl<T: JavaHash + PartialEq + Clone> Default for Selection<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: JavaHash + PartialEq + Clone> Selection<T> {
    pub fn new() -> Self {
        Selection {
            selected: RefCell::new(OrderedSet::new()),
            old: RefCell::new(OrderedSet::new()),
            is_disabled: Cell::new(false),
            multiple: Cell::new(false),
            required: Cell::new(false),
            last_selected: RefCell::new(None),
            element: RefCell::new(None),
            toggle: Cell::new(false),
            programmatic_change_events: Cell::new(true),
            on_changed: RefCell::new(None),
        }
    }

    /// @param element An element to fire `ChangeEvent` on when the selection changes, or null.
    pub fn set_actor(&self, element: Option<&Rc<dyn Element>>) {
        *self.element.borrow_mut() = element.map(Rc::downgrade);
    }

    /// Selects or deselects the specified item based on how the selection is configured, whether ctrl is currently pressed,
    /// etc. This is typically invoked by user interaction.
    pub fn choose(&self, item: T) {
        if self.is_disabled.get() {
            return;
        }
        self.snapshot();
        self.choose_inner(item);
        self.cleanup();
    }

    fn choose_inner(&self, item: T) {
        let ctrl = Core::input().ctrl();
        let (size, contains) = {
            let s = self.selected.borrow();
            (s.size(), s.contains(&item))
        };
        if (self.toggle.get() || (!self.required.get() && size == 1) || ctrl) && contains {
            if self.required.get() && size == 1 {
                return;
            }
            self.selected.borrow_mut().remove(&item);
            *self.last_selected.borrow_mut() = None;
        } else {
            let mut modified = false;
            if !self.multiple.get() || (!self.toggle.get() && !ctrl) {
                if size == 1 && contains {
                    return;
                }
                modified = size > 0;
                self.selected.borrow_mut().clear();
            }
            if !self.selected.borrow_mut().add(item.clone()) && !modified {
                return;
            }
            *self.last_selected.borrow_mut() = Some(item);
        }
        if self.fire_change_event() {
            self.revert();
        } else {
            self.changed();
        }
    }

    pub fn has_items(&self) -> bool {
        self.selected.borrow().size() > 0
    }

    pub fn is_empty(&self) -> bool {
        self.selected.borrow().size() == 0
    }

    pub fn size(&self) -> i32 {
        self.selected.borrow().size()
    }

    pub fn items(&self) -> Ref<'_, OrderedSet<T>> {
        self.selected.borrow()
    }

    /// The live set, mutable (Java code mutates `items()`).
    pub fn items_mut(&self) -> std::cell::RefMut<'_, OrderedSet<T>> {
        self.selected.borrow_mut()
    }

    /// Returns the first selected item, or null.
    pub fn first(&self) -> Option<T> {
        let s = self.selected.borrow();
        if s.size() == 0 { None } else { Some(s.first().clone()) }
    }

    fn snapshot(&self) {
        let mut old = self.old.borrow_mut();
        old.clear();
        old.add_all_ordered(&self.selected.borrow());
    }

    fn revert(&self) {
        let mut s = self.selected.borrow_mut();
        s.clear();
        s.add_all_ordered(&self.old.borrow());
    }

    fn cleanup(&self) {
        self.old.borrow_mut().clear_to(32);
    }

    /// Sets the selection to only the specified item.
    pub fn set(&self, item: T) {
        {
            let s = self.selected.borrow();
            if s.size() == 1 && *s.first() == item {
                return;
            }
        }
        self.snapshot();
        {
            let mut s = self.selected.borrow_mut();
            s.clear();
            s.add(item.clone());
        }
        if self.programmatic_change_events.get() && self.fire_change_event() {
            self.revert();
        } else {
            *self.last_selected.borrow_mut() = Some(item);
            self.changed();
        }
        self.cleanup();
    }

    pub fn set_all(&self, items: &Seq<T>) {
        let mut added = false;
        self.snapshot();
        *self.last_selected.borrow_mut() = None;
        self.selected.borrow_mut().clear();
        for item in items.iter() {
            if self.selected.borrow_mut().add(item.clone()) {
                added = true;
            }
        }
        if added {
            if self.programmatic_change_events.get() && self.fire_change_event() {
                self.revert();
            } else if items.size() > 0 {
                *self.last_selected.borrow_mut() = Some(items.peek().clone());
                self.changed();
            }
        }
        self.cleanup();
    }

    /// Adds the item to the selection.
    pub fn add(&self, item: T) {
        if !self.selected.borrow_mut().add(item.clone()) {
            return;
        }
        if self.programmatic_change_events.get() && self.fire_change_event() {
            self.selected.borrow_mut().remove(&item);
        } else {
            *self.last_selected.borrow_mut() = Some(item);
            self.changed();
        }
    }

    pub fn add_all(&self, items: &Seq<T>) {
        let mut added = false;
        self.snapshot();
        for item in items.iter() {
            if self.selected.borrow_mut().add(item.clone()) {
                added = true;
            }
        }
        if added {
            if self.programmatic_change_events.get() && self.fire_change_event() {
                self.revert();
            } else {
                *self.last_selected.borrow_mut() = Some(items.peek().clone());
                self.changed();
            }
        }
        self.cleanup();
    }

    pub fn remove(&self, item: &T) {
        if !self.selected.borrow_mut().remove(item) {
            return;
        }
        if self.programmatic_change_events.get() && self.fire_change_event() {
            self.selected.borrow_mut().add(item.clone());
        } else {
            *self.last_selected.borrow_mut() = None;
            self.changed();
        }
    }

    pub fn remove_all(&self, items: &Seq<T>) {
        let mut removed = false;
        self.snapshot();
        for item in items.iter() {
            if self.selected.borrow_mut().remove(item) {
                removed = true;
            }
        }
        if removed {
            if self.programmatic_change_events.get() && self.fire_change_event() {
                self.revert();
            } else {
                *self.last_selected.borrow_mut() = None;
                self.changed();
            }
        }
        self.cleanup();
    }

    pub fn clear(&self) {
        if self.selected.borrow().size() == 0 {
            return;
        }
        self.snapshot();
        self.selected.borrow_mut().clear();
        if self.programmatic_change_events.get() && self.fire_change_event() {
            self.revert();
        } else {
            *self.last_selected.borrow_mut() = None;
            self.changed();
        }
        self.cleanup();
    }

    /// Called after the selection changes. The default implementation does nothing.
    pub fn changed(&self) {
        let hook = self.on_changed.borrow().clone();
        if let Some(hook) = hook {
            hook(self);
        }
    }

    /// Fires a change event on the selection's element, if any. Called internally when the selection changes, depending on
    /// `setProgrammaticChangeEvents(boolean)`.
    /// @return true if the change should be undone.
    pub fn fire_change_event(&self) -> bool {
        let element = self.element.borrow().as_ref().and_then(|w| w.upgrade());
        match element {
            None => false,
            Some(e) => e.fire(&ChangeEvent::new()),
        }
    }

    pub fn contains(&self, item: Option<&T>) -> bool {
        item.is_some_and(|i| self.selected.borrow().contains(i))
    }

    /// Makes a best effort to return the last item selected, else returns an arbitrary item or null if the selection is
    /// empty.
    pub fn get_last_selected(&self) -> Option<T> {
        if let Some(l) = self.last_selected.borrow().as_ref() {
            return Some(l.clone());
        }
        self.first()
    }

    /// `toArray()`
    pub fn to_array(&self) -> Seq<T> {
        self.selected.borrow().to_seq()
    }

    /// `toArray(Seq<T> array)`
    pub fn to_array_into(&self, array: &mut Seq<T>) {
        for t in self.selected.borrow().iter() {
            array.add(t.clone());
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.is_disabled.get()
    }

    /// If true, prevents `choose(Object)` from changing the selection. Default is false.
    pub fn set_disabled(&self, is_disabled: bool) {
        self.is_disabled.set(is_disabled);
    }

    pub fn get_toggle(&self) -> bool {
        self.toggle.get()
    }

    /// If true, prevents `choose(Object)` from clearing the selection. Default is false.
    pub fn set_toggle(&self, toggle: bool) {
        self.toggle.set(toggle);
    }

    pub fn get_multiple(&self) -> bool {
        self.multiple.get()
    }

    /// If true, allows `choose(Object)` to select multiple items. Default is false.
    pub fn set_multiple(&self, multiple: bool) {
        self.multiple.set(multiple);
    }

    pub fn get_required(&self) -> bool {
        self.required.get()
    }

    /// If true, prevents `choose(Object)` from selecting none. Default is false.
    pub fn set_required(&self, required: bool) {
        self.required.set(required);
    }

    /// If false, only `choose(Object)` will fire a change event. Default is true.
    pub fn set_programmatic_change_events(&self, programmatic_change_events: bool) {
        self.programmatic_change_events.set(programmatic_change_events);
    }
}

impl<T: JavaHash + PartialEq + Clone + fmt::Display> fmt::Display for Selection<T> {
    /// `toString()` (the set's `{a, b}`)
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.selected.borrow();
        if s.size() == 0 {
            return write!(f, "{{}}");
        }
        write!(f, "{{{}}}", s.to_string_sep(", "))
    }
}
