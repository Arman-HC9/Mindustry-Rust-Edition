// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/ForkJoinHolder.java

//! Holds the pool used by `SpriteBatch` to reorder draw requests in parallel.
//!
//! Port notes: the parallel request population (`PopulateTask` on `ForkJoinPool.commonPool()`) produces the same order as
//! the sequential one; the port populates sequentially, so the holder only records that the threaded path is available.

#[derive(Default)]
pub struct ForkJoinHolder;

impl ForkJoinHolder {
    pub fn new() -> Self {
        ForkJoinHolder
    }
}
