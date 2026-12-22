// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/PlanetMesh.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::gl::shader::ShaderImpl;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::mesh::Mesh;
use arc_core::util::disposable::Disposable;
use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::graphics::g3d::generic_mesh::GenericMesh;
use crate::graphics::g3d::planet_params::PlanetParams;
use crate::type_::planet::Planet;

/// `PlanetMesh.preRender(PlanetParams)`: "should be overridden to set up any shader parameters such as planet position, normals, etc."
pub type PreRender = Rc<dyn Fn(&PlanetMesh, &PlanetParams)>;

/// Defines a mesh that is rendered for a planet. Subclasses provide a mesh and a shader (and optionally `preRender`).
pub struct PlanetMesh {
    /// shared with the build that still fills it (`MeshBuilder::deferred`)
    pub mesh: Rc<RefCell<Mesh>>,
    pub planet: &'static Planet,
    pub shader: Rc<dyn ShaderImpl>,
    pub pre_render: Option<PreRender>,
}

impl PlanetMesh {
    /// `PlanetMesh(Planet planet, Mesh mesh, Shader shader)`
    pub fn new(planet: &'static Planet, mesh: Mesh, shader: Rc<dyn ShaderImpl>) -> PlanetMesh {
        Self::new_shared(planet, Rc::new(RefCell::new(mesh)), shader)
    }

    /// `PlanetMesh(Planet planet, Mesh mesh, Shader shader)`
    pub fn new_shared(planet: &'static Planet, mesh: Rc<RefCell<Mesh>>, shader: Rc<dyn ShaderImpl>) -> PlanetMesh {
        PlanetMesh { mesh, planet, shader, pre_render: None }
    }

    /// `preRender(PlanetParams params)`
    pub fn pre_render(&self, params: &PlanetParams) {
        if let Some(p) = &self.pre_render {
            p(self, params);
        }
    }

    /// the common part of `render` after `preRender`: binds the shader, sets the matrices and draws
    pub fn render_with(&self, projection: &Mat3D, transform: &Mat3D) {
        let shader = self.shader.shader();
        shader.bind();
        shader.set_uniform_matrix4_values("u_proj", &projection.val);
        shader.set_uniform_matrix4_values("u_trans", &transform.val);
        self.shader.apply();
        self.mesh.borrow_mut().render(shader, Gl::triangles);
    }
}

impl GenericMesh for PlanetMesh {
    fn render(&self, params: &PlanetParams, projection: &Mat3D, transform: &Mat3D) {
        if self.mesh.borrow().is_disposed() {
            return;
        }
        self.pre_render(params);
        self.render_with(projection, transform);
    }

    fn dispose(&self) {
        self.mesh.borrow_mut().dispose();
    }
}
