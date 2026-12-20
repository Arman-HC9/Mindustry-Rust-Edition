// port of: Arc-160.8/arc-core/src/arc/util/pooling/Pools.java

//! Stores a map of `Pool`s by type for convenient static access.
//!
//! Port notes: the class key is the Rust `TypeId`. Java synchronizes on the class; here each thread
//! has its own registry (pools hold non-`Send` objects), which only affects reuse across threads.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;

use super::pool::{Pool, Poolable};
use crate::struct_::seq::Seq;

thread_local! {
    static TYPE_POOLS: RefCell<HashMap<TypeId, Box<dyn Any>>> = RefCell::new(HashMap::new());
}

pub struct Pools;

impl Pools {
    fn with_pool<T: 'static, R>(make: impl FnOnce() -> Pool<T>, f: impl FnOnce(&mut Pool<T>) -> R) -> R {
        TYPE_POOLS.with(|m| {
            let mut m = m.borrow_mut();
            let entry = m.entry(TypeId::of::<T>()).or_insert_with(|| Box::new(make()));
            f(entry.downcast_mut::<Pool<T>>().expect("pool type mismatch"))
        })
    }

    /// `get(Class<T> type, Prov<T> supplier, int max)`: runs `f` on the pool for `T`, creating it if needed.
    pub fn get<T: 'static, R>(supplier: impl Fn() -> T + 'static, max: i32, f: impl FnOnce(&mut Pool<T>) -> R) -> R {
        Self::with_pool(|| Pool::with_capacity_max(4, max, supplier), f)
    }

    /// Same as `get` for `Poolable` types (objects are reset when freed).
    pub fn get_poolable<T: Poolable + 'static, R>(
        supplier: impl Fn() -> T + 'static,
        max: i32,
        f: impl FnOnce(&mut Pool<T>) -> R,
    ) -> R {
        Self::with_pool(|| Pool::poolable(4, max, supplier), f)
    }

    /// Sets an existing pool for the specified type, stored in a map.
    pub fn set<T: 'static>(pool: Pool<T>) {
        TYPE_POOLS.with(|m| {
            m.borrow_mut().insert(TypeId::of::<T>(), Box::new(pool));
        });
    }

    /// Obtains an object from the pool for `T` (max 5000).
    pub fn obtain<T: 'static>(supplier: impl Fn() -> T + 'static) -> T {
        Self::get(supplier, 5000, |p| p.obtain())
    }

    /// Obtains a `Poolable` object from the pool for `T` (max 5000).
    pub fn obtain_poolable<T: Poolable + 'static>(supplier: impl Fn() -> T + 'static) -> T {
        Self::get_poolable(supplier, 5000, |p| p.obtain())
    }

    /// Frees an object from the pool for its type. Objects of a type that was never pooled are dropped.
    pub fn free<T: 'static>(object: T) {
        TYPE_POOLS.with(|m| {
            let mut m = m.borrow_mut();
            if let Some(p) = m.get_mut(&TypeId::of::<T>()) {
                p.downcast_mut::<Pool<T>>().expect("pool type mismatch").free(object);
            }
        });
    }

    /// Frees the specified objects from the pool for their type. Null objects are ignored.
    pub fn free_all<T: 'static>(objects: Seq<Option<T>>) {
        for o in objects.into_iter().flatten() {
            Self::free(o);
        }
    }

    /// `freeAll(Seq objects, boolean samePool)`: all objects of one Rust type always share a pool.
    pub fn free_all_same<T: 'static>(objects: Seq<Option<T>>, _same_pool: bool) {
        Self::free_all(objects);
    }
}
