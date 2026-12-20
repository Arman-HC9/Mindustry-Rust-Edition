// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/ScreenQuad.java

//! A mesh covering the whole screen (clip space -1..1), used to blit textures with a shader.

use crate::graphics::gl::shader::Shader;
use crate::graphics::gl_class::Gl;
use crate::graphics::mesh::Mesh;
use crate::graphics::vertex_attribute::VertexAttribute;
use crate::util::disposable::Disposable;

pub struct ScreenQuad {
    pub mesh: Mesh,
}

impl Default for ScreenQuad {
    fn default() -> Self {
        Self::new()
    }
}

impl ScreenQuad {
    pub fn new() -> Self {
        let mut mesh = Mesh::new(true, 4, 0, vec![VertexAttribute::position(), VertexAttribute::tex_coords()]);
        mesh.set_vertices(&[-1.0, -1.0, 0.0, 0.0, 1.0, -1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0, -1.0, 1.0, 0.0, 1.0]);
        ScreenQuad { mesh }
    }

    pub fn render(&mut self, shader: &Shader) {
        self.mesh.render_range(shader, Gl::triangleFan, 0, 4);
    }
}

impl Disposable for ScreenQuad {
    fn dispose(&mut self) {
        self.mesh.dispose();
    }
}
