// port of: Arc-160.8/arc-core/src/arc/util/pooling/Pool.java

//! A pool of objects that can be reused to avoid allocation.
//!
//! Port notes: Java's abstract `newObject()` is a boxed supplier; Java's `instanceof Poolable` check in
//! `reset` is expressed by the pool's optional reset function (set by `Pool::poolable` for
//! `Poolable` types).

use crate::struct_::seq::Seq;

/// Objects implementing this interface will have `reset()` called when passed to `Pool::free`.
pub trait Poolable {
    /// Resets the object for reuse. Object references should be nulled and fields may be set to default values.
    fn reset(&mut self);
}

pub struct Pool<T> {
    /// The maximum number of objects that will be pooled.
    pub max: i32,
    free_objects: Seq<T>,
    /// The highest number of free objects. Can be reset any time.
    pub peak: i32,
    new_object: Box<dyn Fn() -> T>,
    reset_fn: Option<fn(&mut T)>,
}

impl<T> Pool<T> {
    /// `Pool()`: initial capacity 16, no maximum.
    pub fn new(new_object: impl Fn() -> T + 'static) -> Self {
        Self::with_capacity_max(16, i32::MAX, new_object)
    }

    /// `Pool(int initialCapacity)`
    pub fn with_capacity(initial_capacity: i32, new_object: impl Fn() -> T + 'static) -> Self {
        Self::with_capacity_max(initial_capacity, i32::MAX, new_object)
    }

    /// `Pool(int initialCapacity, int max)`
    pub fn with_capacity_max(initial_capacity: i32, max: i32, new_object: impl Fn() -> T + 'static) -> Self {
        Pool {
            max,
            free_objects: Seq::with_ordered_capacity(false, initial_capacity),
            peak: 0,
            new_object: Box::new(new_object),
            reset_fn: None,
        }
    }

    /// A pool whose objects are `Poolable` (reset on free).
    pub fn poolable(initial_capacity: i32, max: i32, new_object: impl Fn() -> T + 'static) -> Self
    where
        T: Poolable,
    {
        let mut p = Self::with_capacity_max(initial_capacity, max, new_object);
        p.reset_fn = Some(|t: &mut T| t.reset());
        p
    }

    /// `protected T newObject()`
    pub fn new_object(&self) -> T {
        (self.new_object)()
    }

    /// Returns an object from this pool. The object may be new or reused (previously freed).
    pub fn obtain(&mut self) -> T {
        if self.free_objects.size() == 0 { self.new_object() } else { self.free_objects.pop() }
    }

    /// Puts the specified object in the pool, making it eligible to be returned by `obtain`.
    /// If the pool already contains `max` free objects, the object is reset but not added.
    pub fn free(&mut self, mut object: T) {
        // Java resets after adding (same object); resetting first is equivalent.
        self.reset(&mut object);
        if self.free_objects.size() < self.max {
            self.free_objects.add(object);
            self.peak = std::cmp::max(self.peak, self.free_objects.size());
        }
    }

    /// Called when an object is freed to clear the state of the object for possible later reuse.
    pub fn reset(&self, object: &mut T) {
        if let Some(f) = self.reset_fn {
            f(object);
        }
    }

    /// Puts the specified objects in the pool. Null objects within the array are silently ignored.
    pub fn free_all(&mut self, objects: Seq<Option<T>>) {
        let max = self.max;
        for object in objects {
            let Some(mut object) = object else { continue };
            self.reset(&mut object);
            if self.free_objects.size() < max {
                self.free_objects.add(object);
            }
        }
        self.peak = std::cmp::max(self.peak, self.free_objects.size());
    }

    /// Removes all free objects from this pool.
    pub fn clear(&mut self) {
        self.free_objects.clear();
    }

    /// The number of objects available to be obtained.
    pub fn get_free(&self) -> i32 {
        self.free_objects.size()
    }
}
