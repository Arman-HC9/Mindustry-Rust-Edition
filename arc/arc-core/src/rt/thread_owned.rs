//! `ThreadOwned<T>`: a field of an object shared between threads that only its owner thread may touch.
//!
//! Java objects such as Mindustry's `NetConnection` are created by a network thread and then used by both threads,
//! some of their fields (`player`, an entity) only ever from the main thread. In Rust the object must be
//! `Send + Sync` (`Arc`) while such a field holds `!Send` data (`Rc`). `ThreadOwned` makes that pattern explicit:
//! the owner is the first thread that accesses the value (or the creator, with [`ThreadOwned::owned_here`]); any
//! access from another thread panics. Dropped on another thread, the value is leaked rather than dropped there.

use std::cell::{Ref, RefCell, RefMut};
use std::sync::OnceLock;
use std::thread::ThreadId;

pub struct ThreadOwned<T> {
    value: std::mem::ManuallyDrop<RefCell<T>>,
    owner: OnceLock<ThreadId>,
}

// SAFETY: the value is only reached from its owner thread (checked on every access), and dropped there only.
unsafe impl<T> Send for ThreadOwned<T> {}
unsafe impl<T> Sync for ThreadOwned<T> {}

impl<T> ThreadOwned<T> {
    /// A value whose owner is the first thread that accesses it.
    pub const fn new(value: T) -> Self {
        ThreadOwned { value: std::mem::ManuallyDrop::new(RefCell::new(value)), owner: OnceLock::new() }
    }

    /// A value owned by the current thread.
    pub fn owned_here(value: T) -> Self {
        let t = Self::new(value);
        let _ = t.owner.set(std::thread::current().id());
        t
    }

    #[inline]
    fn check(&self) {
        let me = std::thread::current().id();
        let owner = *self.owner.get_or_init(|| me);
        assert!(owner == me, "ThreadOwned accessed from a thread other than its owner");
    }

    pub fn borrow(&self) -> Ref<'_, T> {
        self.check();
        self.value.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<'_, T> {
        self.check();
        self.value.borrow_mut()
    }

    /// Replaces the value, returning the old one.
    pub fn replace(&self, v: T) -> T {
        self.check();
        self.value.replace(v)
    }
}

impl<T: Clone> ThreadOwned<T> {
    pub fn get(&self) -> T {
        self.borrow().clone()
    }
}

impl<T> Drop for ThreadOwned<T> {
    fn drop(&mut self) {
        let here = std::thread::current().id();
        if self.owner.get().is_none_or(|&o| o == here) {
            // SAFETY: dropped once, on the owner thread (or never accessed)
            unsafe { std::mem::ManuallyDrop::drop(&mut self.value) }
        }
        // otherwise the value is leaked: dropping `!Send` data off its thread would be unsound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use std::sync::Arc;

    #[test]
    fn owner_thread_access() {
        let t = Arc::new(ThreadOwned::new(Some(Rc::new(5))));
        assert_eq!(**t.borrow().as_ref().unwrap(), 5);
        let t2 = t.clone();
        let r = std::thread::spawn(move || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| t2.borrow().is_some())).is_err()).join().unwrap();
        assert!(r, "access from another thread must panic");
    }
}
