//! What the accessors of object fields hand out (no Java equivalent). In Java `unit.vel()` is a plain reference: any number of them can be alive.
//! A `RefMut` cannot do that: a second access while the first one is alive stops the game. These two guards only borrow when they have to.

use std::cell::{Cell, OnceCell, Ref, RefCell, RefMut};
use std::ops::{Deref, DerefMut};

/// A field that is read or changed in place (lists, optional objects). It is borrowed for reading at the first read, so that any number of readers
/// can be alive, and for writing at the first change: only a change made while another access is alive fails, like a list changed under its iterator.
pub struct FieldRef<'a, T> {
    cell: &'a RefCell<T>,
    shared: OnceCell<Ref<'a, T>>,
    exclusive: Option<RefMut<'a, T>>,
}

impl<'a, T> FieldRef<'a, T> {
    pub fn new(cell: &'a RefCell<T>) -> Self {
        FieldRef { cell, shared: OnceCell::new(), exclusive: None }
    }
}

impl<T> Deref for FieldRef<'_, T> {
    type Target = T;

    #[track_caller]
    fn deref(&self) -> &T {
        match &self.exclusive {
            Some(e) => e,
            None => self.shared.get_or_init(|| self.cell.borrow()),
        }
    }
}

impl<T> DerefMut for FieldRef<'_, T> {
    #[track_caller]
    fn deref_mut(&mut self) -> &mut T {
        if self.exclusive.is_none() {
            self.shared.take();
            self.exclusive = Some(self.cell.borrow_mut());
        }
        self.exclusive.as_mut().unwrap()
    }
}

/// A small value (vector, color, item stack): the guard holds a copy, written back when it was changed. It never fails.
pub struct CopyRef<'a, T: Clone> {
    cell: &'a RefCell<T>,
    value: T,
    changed: Cell<bool>,
}

impl<'a, T: Clone> CopyRef<'a, T> {
    pub fn new(cell: &'a RefCell<T>) -> Self {
        CopyRef { cell, value: cell.borrow().clone(), changed: Cell::new(false) }
    }
}

impl<T: Clone> Deref for CopyRef<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: Clone> DerefMut for CopyRef<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.changed.set(true);
        &mut self.value
    }
}

impl<T: Clone> Drop for CopyRef<'_, T> {
    fn drop(&mut self) {
        if self.changed.get() {
            *self.cell.borrow_mut() = self.value.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readers_do_not_exclude_each_other() {
        let c = RefCell::new(vec![1, 2, 3]);
        let a = FieldRef::new(&c);
        let mut sum = 0;
        for i in a.iter() {
            sum += i * FieldRef::new(&c).len() as i32;
        }
        assert_eq!(sum, 18);
        drop(a);
        FieldRef::new(&c).push(4);
        let mut b = FieldRef::new(&c);
        assert_eq!(b.len(), 4);
        b.push(5);
        assert_eq!(b.len(), 5);
        drop(b);
        assert_eq!(c.borrow().len(), 5);
    }

    #[test]
    #[should_panic]
    fn a_change_under_an_iterator_fails() {
        let c = RefCell::new(vec![1, 2, 3]);
        let a = FieldRef::new(&c);
        for _ in a.iter() {
            FieldRef::new(&c).push(1);
        }
    }

    #[test]
    fn small_values_are_written_back() {
        let c = RefCell::new((1.0f32, 2.0f32));
        CopyRef::new(&c).0 += 1.0;
        assert_eq!(*c.borrow(), (2.0, 2.0));
        let mut a = CopyRef::new(&c);
        let b = CopyRef::new(&c);
        a.0 = b.1 + CopyRef::new(&c).0;
        drop(b);
        drop(a);
        assert_eq!(*c.borrow(), (4.0, 2.0));
    }
}
