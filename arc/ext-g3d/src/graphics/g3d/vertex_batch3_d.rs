// port of: Arc-160.8/extensions/g3d/src/arc/graphics/g3d/VertexBatch3D.java

//! Immediate-mode 3D vertex batch: vertices (position, optional normal and packed color, texture coordinates) are
//! accumulated and drawn with `flush(primitiveType)`.

use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::mesh::Mesh;
use arc_core::graphics::vertex_attribute::VertexAttribute;
use arc_core::math::geom::vec3::Vec3;
use arc_core::util::disposable::Disposable;

use crate::math::geom::mat3_d::Mat3D;

pub struct VertexBatch3D {
    max_vertices: i32,
    mesh: Mesh,
    num_tex_coords: i32,
    vertex_size: i32,
    normal_offset: i32,
    color_offset: i32,
    tex_coord_offset: i32,
    proj: Mat3D,
    vertices: Vec<f32>,
    shader_uniform_names: Vec<String>,
    vertex_idx: i32,
    num_set_tex_coords: i32,
    num_vertices: i32,
    shader: Option<Rc<Shader>>,
    owns_shader: bool,
}

impl VertexBatch3D {
    /// `VertexBatch3D(boolean hasNormals, boolean hasColors, int numTexCoords)`
    pub fn new(has_normals: bool, has_colors: bool, num_tex_coords: i32) -> Self {
        let mut b = Self::with_shader(5000, has_normals, has_colors, num_tex_coords, Rc::new(Self::create_default_shader(has_normals, has_colors, num_tex_coords)));
        b.owns_shader = true;
        b
    }

    /// `VertexBatch3D(int maxVertices, boolean hasNormals, boolean hasColors, int numTexCoords)`
    pub fn with_max(max_vertices: i32, has_normals: bool, has_colors: bool, num_tex_coords: i32) -> Self {
        let mut b = Self::with_shader(
            max_vertices,
            has_normals,
            has_colors,
            num_tex_coords,
            Rc::new(Self::create_default_shader(has_normals, has_colors, num_tex_coords)),
        );
        b.owns_shader = true;
        b
    }

    /// `VertexBatch3D(int maxVertices, boolean hasNormals, boolean hasColors, int numTexCoords, Shader shader)`
    pub fn with_shader(max_vertices: i32, has_normals: bool, has_colors: bool, num_tex_coords: i32, shader: Rc<Shader>) -> Self {
        let attribs = Self::build_vertex_attributes(has_normals, has_colors, num_tex_coords);
        let mesh = Mesh::new(false, max_vertices, 0, attribs);

        let vertices = vec![0.0; (max_vertices * (mesh.vertex_size / 4)) as usize];
        let vertex_size = mesh.vertex_size / 4;
        let mut offset = 3;
        let normal_offset = if has_normals {
            let o = offset;
            offset += 3;
            o
        } else {
            0
        };
        let color_offset = if has_colors {
            let o = offset;
            offset += 1;
            o
        } else {
            0
        };
        let tex_coord_offset = offset;

        let shader_uniform_names = (0..num_tex_coords).map(|i| format!("u_sampler{i}")).collect();
        VertexBatch3D {
            max_vertices,
            mesh,
            num_tex_coords,
            vertex_size,
            normal_offset,
            color_offset,
            tex_coord_offset,
            proj: Mat3D::new(),
            vertices,
            shader_uniform_names,
            vertex_idx: 0,
            num_set_tex_coords: 0,
            num_vertices: 0,
            shader: Some(shader),
            owns_shader: false,
        }
    }

    fn create_vertex_shader(has_normals: bool, has_colors: bool, num_tex_coords: i32) -> String {
        let mut shader = format!(
            "attribute vec4 {};\n{}{}",
            Shader::positionAttribute,
            if has_normals { format!("attribute vec3 {};\n", Shader::normalAttribute) } else { String::new() },
            if has_colors { format!("attribute vec4 {};\n", Shader::colorAttribute) } else { String::new() }
        );

        for i in 0..num_tex_coords {
            shader.push_str(&format!("attribute vec2 {}{i};\n", Shader::texcoordAttribute));
        }

        shader.push_str("uniform mat4 u_proj;\n");
        shader.push_str(if has_colors { "varying vec4 v_col;\n" } else { "" });

        for i in 0..num_tex_coords {
            shader.push_str(&format!("varying vec2 v_tex{i};\n"));
        }

        shader.push_str(&format!("void main() {{\n   gl_Position = u_proj * {};\n", Shader::positionAttribute));
        if has_colors {
            shader.push_str(&format!("   v_col = {};\n", Shader::colorAttribute));
        }

        for i in 0..num_tex_coords {
            shader.push_str(&format!("   v_tex{i} = {}{i};\n", Shader::texcoordAttribute));
        }
        shader.push_str("   gl_PointSize = 1.0;\n");
        shader.push_str("}\n");
        shader
    }

    fn create_fragment_shader(_has_normals: bool, has_colors: bool, num_tex_coords: i32) -> String {
        let mut shader = String::new();

        if has_colors {
            shader.push_str("varying vec4 v_col;\n");
        }
        for i in 0..num_tex_coords {
            shader.push_str(&format!("varying vec2 v_tex{i};\n"));
            shader.push_str(&format!("uniform sampler2D u_sampler{i};\n"));
        }

        shader.push_str("void main(){\n   gl_FragColor = ");
        shader.push_str(if has_colors { "v_col" } else { "vec4(1, 1, 1, 1)" });

        if num_tex_coords > 0 {
            shader.push_str(" * ");
        }

        for i in 0..num_tex_coords {
            if i == num_tex_coords - 1 {
                shader.push_str(&format!(" texture2D(u_sampler{i},  v_tex{i})"));
            } else {
                shader.push_str(&format!(" texture2D(u_sampler{i},  v_tex{i}) *"));
            }
        }

        shader.push_str(";\n}");
        shader
    }

    /// Returns a new instance of the default shader used by SpriteBatch for GL2 when no shader is specified.
    pub fn create_default_shader(has_normals: bool, has_colors: bool, num_tex_coords: i32) -> Shader {
        let vertex_shader = Self::create_vertex_shader(has_normals, has_colors, num_tex_coords);
        let fragment_shader = Self::create_fragment_shader(has_normals, has_colors, num_tex_coords);
        Shader::new(&vertex_shader, &fragment_shader)
    }

    fn build_vertex_attributes(has_normals: bool, has_color: bool, num_tex_coords: i32) -> Vec<VertexAttribute> {
        let mut attribs = vec![VertexAttribute::position3()];
        if has_normals {
            attribs.push(VertexAttribute::normal());
        }
        if has_color {
            attribs.push(VertexAttribute::color());
        }
        for i in 0..num_tex_coords {
            attribs.push(VertexAttribute::new(2, &format!("{}{i}", Shader::texcoordAttribute)));
        }
        attribs
    }

    pub fn set_shader(&mut self, shader: Rc<Shader>) {
        if self.owns_shader {
            if let Some(s) = &self.shader {
                s.dispose();
            }
        }
        self.shader = Some(shader);
        self.owns_shader = false;
    }

    /// `color(Color color)`
    pub fn color(&mut self, color: &Color) {
        self.vertices[(self.vertex_idx + self.color_offset) as usize] = color.to_float_bits();
    }

    /// `color(float r, float g, float b, float a)`
    pub fn color_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.vertices[(self.vertex_idx + self.color_offset) as usize] = Color::to_float_bits_f(r, g, b, a);
    }

    /// `color(float colorBits)`
    pub fn color_bits(&mut self, color_bits: f32) {
        self.vertices[(self.vertex_idx + self.color_offset) as usize] = color_bits;
    }

    pub fn tex_coord(&mut self, u: f32, v: f32) {
        let idx = (self.vertex_idx + self.tex_coord_offset) as usize;
        self.vertices[idx + self.num_set_tex_coords as usize] = u;
        self.vertices[idx + self.num_set_tex_coords as usize + 1] = v;
        self.num_set_tex_coords += 2;
    }

    /// `normal(Vec3 v)`
    pub fn normal(&mut self, v: &Vec3) {
        self.normal_xyz(v.x, v.y, v.z);
    }

    /// `normal(float x, float y, float z)`
    pub fn normal_xyz(&mut self, x: f32, y: f32, z: f32) {
        let idx = (self.vertex_idx + self.normal_offset) as usize;
        self.vertices[idx] = x;
        self.vertices[idx + 1] = y;
        self.vertices[idx + 2] = z;
    }

    pub fn tri2(&mut self, v1: &Vec3, v2: &Vec3, v3: &Vec3, color: &Color) {
        self.tri(v1, v2, v3, color);
        self.tri(v1, v3, v2, color);
    }

    /// `tri(Vec3 v1, Vec3 v2, Vec3 v3, Color color)`
    pub fn tri(&mut self, v1: &Vec3, v2: &Vec3, v3: &Vec3, color: &Color) {
        self.tri_xyz(v1.x, v1.y, v1.z, v2.x, v2.y, v2.z, v3.x, v3.y, v3.z, color);
    }

    /// `tri(float x1, …, float z3, Color color)`
    #[allow(clippy::too_many_arguments)]
    pub fn tri_xyz(&mut self, x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32, x3: f32, y3: f32, z3: f32, color: &Color) {
        let bits = color.to_float_bits();
        self.vertex_color(x1, y1, z1, bits);
        self.vertex_color(x2, y2, z2, bits);
        self.vertex_color(x3, y3, z3, bits);
    }

    pub fn quad(&mut self, v1: &Vec3, v2: &Vec3, v3: &Vec3, v4: &Vec3, color: &Color) {
        self.tri(v1, v2, v3, color);
        self.tri(v1, v3, v4, color);
    }

    /// `vertex(Vec3 v, Color color)`
    pub fn vertex_vec_color(&mut self, v: &Vec3, color: &Color) {
        self.color(color);
        self.vertex(v.x, v.y, v.z);
    }

    /// `vertex(Vec3 v)`
    pub fn vertex_vec(&mut self, v: &Vec3) {
        self.vertex(v.x, v.y, v.z);
    }

    /// `vertex(float x, float y, float z, float color)`
    pub fn vertex_color(&mut self, x: f32, y: f32, z: f32, color: f32) {
        let idx = self.vertex_idx as usize;
        self.vertices[idx] = x;
        self.vertices[idx + 1] = y;
        self.vertices[idx + 2] = z;
        self.vertices[idx + self.color_offset as usize] = color;

        self.num_set_tex_coords = 0;
        self.vertex_idx += self.vertex_size;
        self.num_vertices += 1;
    }

    /// `vertex(float x, float y, float z)`
    pub fn vertex(&mut self, x: f32, y: f32, z: f32) {
        let idx = self.vertex_idx as usize;
        self.vertices[idx] = x;
        self.vertices[idx + 1] = y;
        self.vertices[idx + 2] = z;

        self.num_set_tex_coords = 0;
        self.vertex_idx += self.vertex_size;
        self.num_vertices += 1;
    }

    /// `vertex(float[] floats)`
    pub fn vertex_floats(&mut self, floats: &[f32]) {
        let (start, n) = (self.vertex_idx as usize, self.vertex_size as usize);
        self.vertices[start..start + n].copy_from_slice(&floats[..n]);
        self.vertex_idx += self.vertex_size;
        self.num_vertices += 1;
    }

    /// `proj()`
    pub fn proj(&mut self) -> &mut Mat3D {
        &mut self.proj
    }

    /// `proj(Mat3D projModelView)`
    pub fn set_proj(&mut self, proj_model_view: &Mat3D) {
        self.proj.set_mat(proj_model_view);
    }

    /// `flush(int primitiveType)`
    pub fn flush(&mut self, primitive_type: i32) {
        let shader = self.shader.clone().unwrap_or_else(|| panic!("NullPointerException: shader is null"));
        self.flush_shader(primitive_type, &shader);
    }

    /// `flush(int primitiveType, Shader shader)`
    pub fn flush_shader(&mut self, primitive_type: i32, shader: &Shader) {
        if self.num_vertices == 0 {
            return;
        }
        shader.bind();
        shader.apply();
        shader.set_uniform_matrix4_values("u_proj", &self.proj.val);
        for i in 0..self.num_tex_coords as usize {
            shader.set_uniformi(&self.shader_uniform_names[i], i as i32);
        }
        self.mesh.set_vertices_range(&self.vertices, 0, self.vertex_idx);
        self.mesh.render(shader, primitive_type);

        self.num_set_tex_coords = 0;
        self.vertex_idx = 0;
        self.num_vertices = 0;
    }

    pub fn get_num_vertices(&self) -> i32 {
        self.num_vertices
    }

    pub fn get_max_vertices(&self) -> i32 {
        self.max_vertices
    }

    pub fn dispose(&mut self) {
        if self.owns_shader {
            if let Some(shader) = &self.shader {
                shader.dispose();
            }
        }
        self.mesh.dispose();
    }
}
