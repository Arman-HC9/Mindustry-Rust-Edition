// port of: Mindustry-160.8/core/src/mindustry/graphics/CubemapMesh.java

use std::cell::RefCell;

use arc_core::core::Core;
use arc_core::graphics::cubemap::Cubemap;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::mesh::Mesh;
use arc_core::util::disposable::Disposable;
use arc_core::graphics::texture::TextureFilter;
use arc_core::graphics::vertex_attribute::VertexAttribute;
use arc_ext_g3d::math::geom::mat3_d::Mat3D;

const VERTICES: [f32; 108] = [
    -1.0, 1.0, -1.0,
    -1.0, -1.0, -1.0,
    1.0, -1.0, -1.0,
    1.0, -1.0, -1.0,
    1.0, 1.0, -1.0,
    -1.0, 1.0, -1.0,
    -1.0, -1.0, 1.0,
    -1.0, -1.0, -1.0,
    -1.0, 1.0, -1.0,
    -1.0, 1.0, -1.0,
    -1.0, 1.0, 1.0,
    -1.0, -1.0, 1.0,
    1.0, -1.0, -1.0,
    1.0, -1.0, 1.0,
    1.0, 1.0, 1.0,
    1.0, 1.0, 1.0,
    1.0, 1.0, -1.0,
    1.0, -1.0, -1.0,
    -1.0, -1.0, 1.0,
    -1.0, 1.0, 1.0,
    1.0, 1.0, 1.0,
    1.0, 1.0, 1.0,
    1.0, -1.0, 1.0,
    -1.0, -1.0, 1.0,
    -1.0, 1.0, -1.0,
    1.0, 1.0, -1.0,
    1.0, 1.0, 1.0,
    1.0, 1.0, 1.0,
    -1.0, 1.0, 1.0,
    -1.0, 1.0, -1.0,
    -1.0, -1.0, -1.0,
    -1.0, -1.0, 1.0,
    1.0, -1.0, -1.0,
    1.0, -1.0, -1.0,
    -1.0, -1.0, 1.0,
    1.0, -1.0, 1.0,
];

/// `CubemapMesh`
pub struct CubemapMesh {
    mesh: RefCell<Mesh>,
    shader: Shader,
    map: RefCell<Cubemap>,
}

impl CubemapMesh {
    /// `CubemapMesh(Cubemap map)`
    pub fn new(map: Cubemap) -> CubemapMesh {
        map.set_filter(TextureFilter::linear);
        let mut mesh = Mesh::new(true, VERTICES.len() as i32, 0, vec![VertexAttribute::position3()]);
        mesh.get_vertices_buffer().set_limit(VERTICES.len() as i32);
        mesh.get_vertices_buffer().put_slice_range(&VERTICES, 0, VERTICES.len() as i32);
        let shader = Shader::new_files(&Core::files().internal("shaders/cubemap.vert"), &Core::files().internal("shaders/cubemap.frag"));
        CubemapMesh { mesh: RefCell::new(mesh), shader, map: RefCell::new(map) }
    }

    /// `setCubemap(Cubemap map)`
    pub fn set_cubemap(&self, map: Cubemap) {
        *self.map.borrow_mut() = map;
    }

    /// `render(Mat3D projection)`
    pub fn render(&self, projection: &Mat3D) {
        self.map.borrow().bind();
        self.shader.bind();
        self.shader.set_uniformi("u_cubemap", 0);
        self.shader.set_uniform_matrix4_values("u_proj", &projection.val);
        self.mesh.borrow_mut().render(&self.shader, Gl::triangles);
    }

    /// `dispose()`
    pub fn dispose(&self) {
        self.mesh.borrow_mut().dispose();
        self.map.borrow().dispose();
    }
}
