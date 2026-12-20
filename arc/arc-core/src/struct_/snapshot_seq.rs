// port of: Arc-160.8/arc-core/src/arc/struct/SnapshotSeq.java

//! A `Seq` that can be iterated over a snapshot while it is being modified: `begin()` returns the
//! items as they are now, modifications made before the matching `end()` do not affect it.
//!
//! Port note: Java hands out the live backing array and copies it on the first modification
//! (copy-on-write). Here `begin()` hands out a shared `Rc` copy, cached until the next mutable
//! access (any `&mut` use through `DerefMut` drops the cache), which gives the same guarantees.

use std::rc::Rc;

use super::seq::Seq;

pub struct SnapshotSeq<T> {
    seq: Seq<T>,
    snapshot: Option<Rc<Vec<T>>>,
    snapshots: i32,
}

impl<T: Clone> Default for SnapshotSeq<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> std::ops::Deref for SnapshotSeq<T> {
    type Target = Seq<T>;
    fn deref(&self) -> &Seq<T> {
        &self.seq
    }
}

impl<T> std::ops::DerefMut for SnapshotSeq<T> {
    /// Any mutable access counts as a modification (Java `modified()`).
    fn deref_mut(&mut self) -> &mut Seq<T> {
        self.snapshot = None;
        &mut self.seq
    }
}

impl<T: Clone> SnapshotSeq<T> {
    pub fn new() -> Self {
        Self::from_seq(Seq::new())
    }

    /// `SnapshotSeq(Seq<T> array)` and the other Seq constructors.
    pub fn from_seq(seq: Seq<T>) -> Self {
        SnapshotSeq { seq, snapshot: None, snapshots: 0 }
    }

    pub fn with(array: impl IntoIterator<Item = T>) -> Self {
        Self::from_seq(Seq::with(array))
    }

    /// Returns the items as they are now; must be followed by `end()`.
    pub fn begin(&mut self) -> Rc<Vec<T>> {
        self.snapshots += 1;
        self.snapshot.get_or_insert_with(|| Rc::new(self.seq.items.clone())).clone()
    }

    /// Releases the snapshot from `begin()`.
    pub fn end(&mut self) {
        self.snapshots = (self.snapshots - 1).max(0);
    }

    /// Number of `begin()` calls not yet matched by `end()`.
    pub fn snapshots(&self) -> i32 {
        self.snapshots
    }

    pub fn into_seq(self) -> Seq<T> {
        self.seq
    }
}
