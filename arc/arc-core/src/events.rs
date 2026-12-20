// port of: Arc-160.8/arc-core/src/arc/Events.java

//! Simple global event listener system.
//!
//! Port notes:
//! - Keys are a class (`TypeId` of the event type) or an enum constant (`TypeId` + ordinal).
//! - Listeners are [`Listener`] (`Rc<dyn Fn(&dyn Any)>`); `on`/`run` return the stored listener so that it can be
//!   passed to `remove` (Java needs "the exact listener object").
//! - Firing iterates the listeners registered when the fire started, in registration order (Java captures
//!   `size` and the backing array); a listener added during the dispatch is not called, like Java. The map is
//!   never iterated, so a `std` map stands in for the `ObjectMap`.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::rc::Rc;

use crate::rt::global::Global;
use crate::rt::java::JavaEnum;

pub type Listener = Rc<dyn Fn(&dyn Any)>;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EventKey {
    /// `Class<?>`
    Type(TypeId),
    /// An enum constant: its class and ordinal.
    Enum(TypeId, i32),
}

impl EventKey {
    pub fn of_type<T: 'static>() -> EventKey {
        EventKey::Type(TypeId::of::<T>())
    }

    pub fn of_enum<E: JavaEnum + 'static>(e: E) -> EventKey {
        EventKey::Enum(TypeId::of::<E>(), e.ordinal())
    }
}

static EVENTS: Global<HashMap<EventKey, Vec<Listener>>> = Global::lazy(HashMap::new);

pub struct Events;

impl Events {
    /// `on(Class<T> type, Cons<T> listener)`: handle an event by class.
    pub fn on<T: 'static>(listener: impl Fn(&T) + 'static) -> Listener {
        let l: Listener = Rc::new(move |e: &dyn Any| {
            if let Some(t) = e.downcast_ref::<T>() {
                listener(t)
            }
        });
        Self::on_key(EventKey::of_type::<T>(), l.clone());
        l
    }

    /// Registers an already built listener for a key.
    pub fn on_key(key: EventKey, listener: Listener) {
        EVENTS.get().entry(key).or_default().push(listener);
    }

    /// `run(Object type, Runnable listener)`: handle an event by enum trigger.
    pub fn run<E: JavaEnum + 'static>(type_: E, listener: impl Fn() + 'static) -> Listener {
        let l: Listener = Rc::new(move |_e: &dyn Any| listener());
        Self::on_key(EventKey::of_enum(type_), l.clone());
        l
    }

    /// `run(Object type, Runnable)` with a class key.
    pub fn run_type<T: 'static>(listener: impl Fn() + 'static) -> Listener {
        let l: Listener = Rc::new(move |_e: &dyn Any| listener());
        Self::on_key(EventKey::of_type::<T>(), l.clone());
        l
    }

    /// `remove(Class<T> type, Cons<T> listener)`: only use this method if you have the reference to the exact listener
    /// object that was used.
    pub fn remove<T: 'static>(listener: &Listener) -> bool {
        Self::remove_key(EventKey::of_type::<T>(), listener)
    }

    /// Removes the first occurrence of the listener (identity) under the key.
    pub fn remove_key(key: EventKey, listener: &Listener) -> bool {
        let list = EVENTS.get().entry(key).or_default();
        match list.iter().position(|l| Rc::ptr_eq(l, listener)) {
            Some(i) => {
                list.remove(i);
                true
            }
            None => false,
        }
    }

    fn listeners(key: EventKey) -> Option<Vec<Listener>> {
        EVENTS.get().get(&key).cloned()
    }

    /// `fire(Enum<T> type)`: fires an enum trigger (listeners receive the constant).
    pub fn fire_enum<E: JavaEnum + 'static>(type_: E) {
        if let Some(listeners) = Self::listeners(EventKey::of_enum(type_)) {
            for l in &listeners {
                l(&type_);
            }
        }
    }

    /// `fire(T type)`: fires a non-enum event by class.
    pub fn fire<T: 'static>(type_: &T) {
        Self::fire_class(TypeId::of::<T>(), type_);
    }

    /// `fire(Class<?> ctype, T type)`
    pub fn fire_class(ctype: TypeId, type_: &dyn Any) {
        if let Some(listeners) = Self::listeners(EventKey::Type(ctype)) {
            for l in &listeners {
                l(type_);
            }
        }
    }

    /// Don't do this.
    pub fn clear() {
        EVENTS.get().clear();
    }
}
