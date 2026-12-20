// port of: Mindustry-160.8/core/src/mindustry/async/AsyncProcess.java

/// `AsyncProcess`: the port runs every process on the main thread (see `AsyncCore`).
pub trait AsyncProcess {
    /// Sync. Called when the world loads.
    /// `init()`
    fn init(&self) {}

    /// Sync. Called when the world resets.
    /// `reset()`
    fn reset(&self) {}

    /// Sync. Called at the beginning of the main loop.
    /// `begin()`
    fn begin(&self) {}

    /// Async. Called in a separate thread.
    /// `process()`
    fn process(&self) {}

    /// Sync. Called in the end of the main loop.
    /// `end()`
    fn end(&self) {}

    /// `shouldProcess()`
    fn should_process(&self) -> bool {
        true
    }
}
