// port of: Arc-160.8/arc-core/src/arc/scene/ui/ButtonGroup.java

//! Manages a group of buttons to enforce a minimum and maximum number of checked buttons. This enables "radio button"
//! functionality and more. A button may only be in one group at a time.
//!
//! The `canCheck(Button, boolean)` method can be overridden to control if a button check or uncheck is allowed.
//! @author Nathan Sweet
//!
//! Port notes: a group is shared (`Rc<ButtonGroup<T>>`, create it with [`ButtonGroup::new`]); buttons reference it weakly
//! through [`ButtonGroupT`].

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::button::Button;
use crate::scene::element::{same, Element, ElementExt};
use crate::struct_::seq::Seq;

/// The part of a `ButtonGroup` a button calls (`canCheck`).
pub trait ButtonGroupT {
    fn can_check(&self, button: &dyn Element, new_state: bool) -> bool;
}

pub struct ButtonGroup<T: Element + ?Sized> {
    self_ref: RefCell<Weak<ButtonGroup<T>>>,
    buttons: RefCell<Seq<Rc<T>>>,
    checked_buttons: RefCell<Seq<Rc<T>>>,
    min_check_count: Cell<i32>,
    max_check_count: Cell<i32>,
    uncheck_last: Cell<bool>,
    last_checked: RefCell<Option<Rc<T>>>,
}

fn button(e: &dyn Element) -> &Button {
    e.find_class::<Button>().unwrap_or_else(|| panic!("ClassCastException: {} is not a Button", e.vt().class_name))
}

impl<T: Element + ?Sized> ButtonGroup<T> {
    fn make(min_check_count: i32) -> Rc<ButtonGroup<T>> {
        let g = Rc::new(ButtonGroup {
            self_ref: RefCell::new(Weak::new()),
            buttons: RefCell::new(Seq::new()),
            checked_buttons: RefCell::new(Seq::with_capacity(1)),
            min_check_count: Cell::new(min_check_count),
            max_check_count: Cell::new(1),
            uncheck_last: Cell::new(true),
            last_checked: RefCell::new(None),
        });
        *g.self_ref.borrow_mut() = Rc::downgrade(&g);
        g
    }

    /// `new ButtonGroup()`
    pub fn new() -> Rc<ButtonGroup<T>> {
        Self::make(1)
    }

    /// `new ButtonGroup(T... buttons)`
    pub fn with(buttons: Vec<Rc<T>>) -> Rc<ButtonGroup<T>> {
        let g = Self::make(0);
        g.add_all(buttons);
        g.min_check_count.set(1);
        g
    }

    fn weak_dyn(&self) -> Weak<dyn ButtonGroupT> {
        self.self_ref.borrow().clone() as Weak<dyn ButtonGroupT>
    }

    pub fn add(&self, b: Rc<T>) {
        let bt = button(b.as_dyn());
        *bt.button_group.borrow_mut() = None;
        let should_check = bt.is_checked() || self.buttons.borrow().size() < self.min_check_count.get();
        bt.set_checked(false);
        *bt.button_group.borrow_mut() = Some(self.weak_dyn());
        self.buttons.borrow_mut().add(b.clone());
        bt.set_checked(should_check);
    }

    /// `add(T... buttons)`
    pub fn add_all(&self, buttons: Vec<Rc<T>>) {
        for b in buttons {
            self.add(b);
        }
    }

    pub fn remove(&self, b: &Rc<T>) {
        *button(b.as_dyn()).button_group.borrow_mut() = None;
        remove_identity(&mut self.buttons.borrow_mut(), b.as_dyn());
        remove_identity(&mut self.checked_buttons.borrow_mut(), b.as_dyn());
    }

    /// `remove(T... buttons)`
    pub fn remove_all(&self, buttons: &[Rc<T>]) {
        for b in buttons {
            self.remove(b);
        }
    }

    /// Removes all buttons from the group.
    pub fn clear(&self) {
        self.buttons.borrow_mut().clear();
        self.checked_buttons.borrow_mut().clear();
    }

    /// Sets the first `TextButton` with the specified text to checked.
    pub fn set_checked(&self, text: &str) {
        let buttons: Vec<Rc<T>> = self.buttons.borrow().iter().cloned().collect();
        for b in buttons {
            if let Some(tb) = b.find_class::<super::text_button::TextButton>() {
                if tb.get_text() == text {
                    button(b.as_dyn()).set_checked(true);
                    return;
                }
            }
        }
    }

    /// Sets all Buttons' isChecked to false, regardless of minCheckCount.
    pub fn uncheck_all(&self) {
        let old = self.min_check_count.get();
        self.min_check_count.set(0);
        let buttons: Vec<Rc<T>> = self.buttons.borrow().iter().cloned().collect();
        for b in buttons {
            button(b.as_dyn()).set_checked(false);
        }
        self.min_check_count.set(old);
    }

    /// @return The first checked button, or null.
    pub fn get_checked(&self) -> Option<Rc<T>> {
        let checked = self.checked_buttons.borrow();
        if checked.size() > 0 {
            Some(checked.get(0).clone())
        } else {
            None
        }
    }

    /// @return The first checked button index, or -1.
    pub fn get_checked_index(&self) -> i32 {
        let checked = self.checked_buttons.borrow();
        if checked.size() > 0 {
            let first = checked.get(0);
            return self.buttons.borrow().iter().position(|b| Rc::ptr_eq(b, first)).map_or(-1, |i| i as i32);
        }
        -1
    }

    pub fn get_all_checked(&self) -> std::cell::Ref<'_, Seq<Rc<T>>> {
        self.checked_buttons.borrow()
    }

    pub fn get_buttons(&self) -> std::cell::Ref<'_, Seq<Rc<T>>> {
        self.buttons.borrow()
    }

    /// Sets the minimum number of buttons that must be checked. Default is 1.
    pub fn set_min_check_count(&self, min_check_count: i32) {
        self.min_check_count.set(min_check_count);
    }

    /// Sets the maximum number of buttons that can be checked. Set to -1 for no maximum. Default is 1.
    pub fn set_max_check_count(&self, mut max_check_count: i32) {
        if max_check_count == 0 {
            max_check_count = -1;
        }
        self.max_check_count.set(max_check_count);
    }

    /// If true, when the maximum number of buttons are checked and an additional button is checked, the last button to be
    /// checked is unchecked so that the maximum is not exceeded. If false, additional buttons beyond the maximum are not
    /// allowed to be checked. Default is true.
    pub fn set_uncheck_last(&self, uncheck_last: bool) {
        self.uncheck_last.set(uncheck_last);
    }

    fn find_button(&self, e: &dyn Element) -> Option<Rc<T>> {
        // (the Java `(T)` cast of a button that is in this group: group members are always found by identity)
        self.buttons.borrow().iter().find(|b| same(b.as_dyn(), e)).cloned()
    }
}

fn remove_identity<T: Element + ?Sized>(seq: &mut Seq<Rc<T>>, e: &dyn Element) {
    if let Some(i) = seq.iter().position(|b| same(b.as_dyn(), e)) {
        seq.remove(i as i32);
    }
}

impl<T: Element + ?Sized> ButtonGroupT for ButtonGroup<T> {
    /// Called when a button is checked or unchecked. If overridden, generally changing button checked states should not
    /// be done from within this method.
    /// @return True if the new state should be allowed.
    fn can_check(&self, b: &dyn Element, new_state: bool) -> bool {
        if button(b).is_checked.get() == new_state {
            return false;
        }

        if !new_state {
            // Keep button checked to enforce minCheckCount.
            if self.checked_buttons.borrow().size() <= self.min_check_count.get() {
                return false;
            }
            remove_identity(&mut self.checked_buttons.borrow_mut(), b);
        } else {
            // Keep button unchecked to enforce maxCheckCount.
            if self.max_check_count.get() != -1 && self.checked_buttons.borrow().size() >= self.max_check_count.get() {
                if self.uncheck_last.get() {
                    let old = self.min_check_count.get();
                    self.min_check_count.set(0);
                    let last = self.last_checked.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: lastChecked is null"));
                    button(last.as_dyn()).set_checked(false);
                    self.min_check_count.set(old);
                } else {
                    return false;
                }
            }
            let tb = self.find_button(b).unwrap_or_else(|| panic!("ClassCastException: button type"));
            self.checked_buttons.borrow_mut().add(tb.clone());
            *self.last_checked.borrow_mut() = Some(tb);
        }

        true
    }
}
