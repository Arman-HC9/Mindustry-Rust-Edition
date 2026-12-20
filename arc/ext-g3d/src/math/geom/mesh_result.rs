// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/MeshResult.java

use arc_core::struct_::float_seq::FloatSeq;
use arc_core::struct_::int_seq::IntSeq;

#[derive(Default)]
pub struct MeshResult {
    pub vertices: FloatSeq,
    pub indices: IntSeq,
}

impl MeshResult {
    pub fn new() -> Self {
        Self::default()
    }
}
