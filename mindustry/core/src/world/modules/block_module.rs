// port of: Mindustry-160.8/core/src/mindustry/world/modules/BlockModule.java

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

/// `BlockModule`: the overloads `read(Reads)` and `read(Reads, boolean)` call each other, a module overrides one.
pub trait BlockModule {
    /// `write(Writes write)`
    fn write(&self, write: &mut Writes);

    /// `read(Reads read, boolean legacy)`
    fn read_legacy(&mut self, read: &mut Reads, _legacy: bool) {
        self.read(read);
    }

    /// `read(Reads read)`
    fn read(&mut self, read: &mut Reads) {
        self.read_legacy(read, false);
    }
}
