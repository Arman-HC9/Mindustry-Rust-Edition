//! `Core.app.post(runnable)` for runnables that are not `Send` (they capture scene elements, `Rc`s…), called from the
//! main thread: the closure stays in a main-thread registry and only its id goes through the application's (thread-safe)
//! runnable queue, which the backend drains on the main thread.

use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::core::Core;

type Local = Box<dyn FnOnce()>;

thread_local! {
    static PENDING: RefCell<(u64, BTreeMap<u64, Local>)> = RefCell::new((0, BTreeMap::new()));
}

/// Posts `runnable` on the main loop (Java `Core.app.post(runnable)` from the main thread).
pub fn post(runnable: impl FnOnce() + 'static) {
    let id = PENDING.with(|p| {
        let mut p = p.borrow_mut();
        p.0 += 1;
        let id = p.0;
        p.1.insert(id, Box::new(runnable));
        id
    });
    Core::app().post(Box::new(move || run(id)));
}

/// Runs a posted runnable (on the main thread, where it was posted).
fn run(id: u64) {
    let r = PENDING.with(|p| p.borrow_mut().1.remove(&id));
    match r {
        Some(r) => r(),
        None => panic!("ArcRuntimeException: a main-thread runnable was run on another thread"),
    }
}

thread_local! {
    static REMOTES: RefCell<(u64, BTreeMap<u64, Rc<dyn Any>>)> = RefCell::new((0, BTreeMap::new()));
}

/// A main-thread callback that other threads can invoke: the closure stays in the main thread's registry, the handle is
/// `Send + Sync` and posts the argument through the application's runnable queue (`Core.app.post(() -> cb.get(arg))` from
/// a network or worker thread when the callback itself is not `Send`).
pub struct Remote<A: Send + 'static> {
    id: u64,
    _marker: PhantomData<fn(A)>,
}

impl<A: Send + 'static> Clone for Remote<A> {
    fn clone(&self) -> Self {
        Remote { id: self.id, _marker: PhantomData }
    }
}

/// Registers `f` on the main thread (call from the main thread).
pub fn remote<A: Send + 'static>(f: impl Fn(A) + 'static) -> Remote<A> {
    let id = REMOTES.with(|r| {
        let mut r = r.borrow_mut();
        r.0 += 1;
        let id = r.0;
        let rc: Rc<dyn Fn(A)> = Rc::new(f);
        r.1.insert(id, Rc::new(rc));
        id
    });
    Remote { id, _marker: PhantomData }
}

/// Registers a one-shot callback on the main thread (`send` runs it the first time).
pub fn remote_once(f: impl FnOnce() + 'static) -> Remote<()> {
    let cell = RefCell::new(Some(f));
    remote(move |()| {
        if let Some(f) = cell.borrow_mut().take() {
            f();
        }
    })
}

impl<A: Send + 'static> Remote<A> {
    /// Posts the call to the main thread (any thread).
    pub fn send(&self, arg: A) {
        let id = self.id;
        Core::app_post(Box::new(move || {
            let f = REMOTES.with(|r| r.borrow().1.get(&id).cloned());
            match f.and_then(|f| f.downcast_ref::<Rc<dyn Fn(A)>>().cloned()) {
                Some(f) => f(arg),
                None => panic!("ArcRuntimeException: a main-thread callback was run on another thread"),
            }
        }));
    }
}
