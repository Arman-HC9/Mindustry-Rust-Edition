// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/GenericMesh.java

use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::graphics::g3d::planet_params::PlanetParams;

/// `GenericMesh`: something that renders a planet (or a part of it). `dispose` takes `&self` (meshes are shared).
pub trait GenericMesh {
    /// `render(PlanetParams params, Mat3D projection, Mat3D transform)`
    fn render(&self, params: &PlanetParams, projection: &Mat3D, transform: &Mat3D);

    /// `dispose()`
    fn dispose(&self);
}
