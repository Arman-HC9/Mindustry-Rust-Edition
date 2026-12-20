// port of: Arc-160.8/arc-core/src/arc/graphics/gl/Shader.java

//! A shader program encapsulates a vertex and fragment shader pair linked to form a shader program.
//!
//! After construction a Shader can be used to draw `Mesh`. To make the GPU use a specific Shader the programs
//! `bind()` method must be used which effectively binds the program.
//!
//! When a Shader is bound one can set uniforms, vertex attributes and attributes as needed via the respective methods.
//!
//! A Shader must be disposed via a call to `dispose()` when it is no longer needed.
//!
//! Port notes: shaders are shared (`Rc<dyn ShaderImpl>`); the caches are interior-mutable so all methods
//! take `&self`. Java subclasses only override `apply()`: they are structs embedding a `Shader` and
//! implementing `ShaderImpl`. Java overloads: `set_uniformi`/`set_uniformi2`... take a name, the `_loc`
//! variants take a location.
//!
//! `Core.app.isDesktop()/isMobile()` are read through `Core::app_type` (no application: desktop, the only GL target).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::application::ApplicationType;
use crate::core::Core;
use crate::files::fi::Fi;
use crate::graphics::color::Color;
use crate::graphics::gl20::*;
use crate::graphics::gl_class::Gl;
use crate::math::geom::vec2::Vec2;
use crate::math::geom::vec3::Vec3;
use crate::math::mat::{self, Mat};
use crate::rt::global::Global;
use crate::rt::nio::{ByteBuffer, ByteOrder};
use crate::rt::nio_typed::{FloatBuffer, IntBuffer};
use crate::struct_::object_int_map::ObjectIntMap;
use crate::util::disposable::Disposable;
use crate::util::log::Log;

/// flag indicating whether attributes & uniforms must be present at all times
pub static pedantic: Global<bool> = Global::lazy(|| false);
/// code that is always added to the vertex shader code. Note that this is added
/// as-is, you should include a newline (`\n`) if needed.
pub static prependVertexCode: Global<String> = Global::lazy(String::new);
/// code that is always added to every fragment shader code. Note that this is added
/// as-is, you should include a newline (`\n`) if needed.
pub static prependFragmentCode: Global<String> = Global::lazy(String::new);

thread_local! {
    static VAL: RefCell<[f32; 16]> = const { RefCell::new([0.0; 16]) };
}

/// Behaviour of a shader (Java: overriding `Shader.apply()`).
pub trait ShaderImpl {
    fn shader(&self) -> &Shader;

    /// Applies all relevant uniforms, if applicable. Should be overridden.
    fn apply(&self) {}
}

impl ShaderImpl for Shader {
    fn shader(&self) -> &Shader {
        self
    }
}

#[derive(Default)]
struct Lookup {
    /// uniform lookup
    uniforms: ObjectIntMap<String>,
    /// uniform types
    uniform_types: ObjectIntMap<String>,
    /// uniform sizes
    uniform_sizes: ObjectIntMap<String>,
    /// attribute lookup
    attributes: ObjectIntMap<String>,
    /// attribute types
    attribute_types: ObjectIntMap<String>,
    /// attribute sizes
    attribute_sizes: ObjectIntMap<String>,
}

pub struct Shader {
    lookup: RefCell<Lookup>,
    /// vertex shader source
    vertex_shader_source: String,
    /// fragment shader source
    fragment_shader_source: String,
    params: IntBuffer,
    type_: IntBuffer,
    /// the log
    log: RefCell<String>,
    /// whether this program compiled successfully
    is_compiled: bool,
    /// uniform names
    uniform_names: Vec<String>,
    /// attribute names
    attribute_names: Vec<String>,
    /// program handle
    program: i32,
    /// vertex shader handle
    vertex_shader_handle: i32,
    /// fragment shader handle
    fragment_shader_handle: i32,
    disposed: Cell<bool>,
}

impl Shader {
    /// default name for position attributes
    pub const positionAttribute: &'static str = "a_position";
    /// default name for normal attributes
    pub const normalAttribute: &'static str = "a_normal";
    /// default name for color attributes
    pub const colorAttribute: &'static str = "a_color";
    /// default name for mix color attributes
    pub const mixColorAttribute: &'static str = "a_mix_color";
    /// default name for texcoords attributes, append texture unit number
    pub const texcoordAttribute: &'static str = "a_texCoord";

    /// Constructs a new Shader and immediately compiles it.
    /// Panics (`IllegalArgumentException`) when compilation fails.
    pub fn new(vertex_shader: &str, fragment_shader: &str) -> Self {
        let mut vertex_shader = vertex_shader.to_string();
        let mut fragment_shader = fragment_shader.to_string();
        let pv = prependVertexCode.get();
        if !pv.is_empty() {
            vertex_shader = format!("{pv}{vertex_shader}");
        }
        let pf = prependFragmentCode.get();
        if !pf.is_empty() {
            fragment_shader = format!("{pf}{fragment_shader}");
        }

        let vertex_shader = Self::preprocess(&vertex_shader, false);
        let fragment_shader = Self::preprocess(&fragment_shader, true);

        let mut s = Shader {
            lookup: RefCell::new(Lookup::default()),
            vertex_shader_source: vertex_shader.clone(),
            fragment_shader_source: fragment_shader.clone(),
            params: IntBuffer::allocate(1),
            type_: IntBuffer::allocate(1),
            log: RefCell::new(String::new()),
            is_compiled: false,
            uniform_names: Vec::new(),
            attribute_names: Vec::new(),
            program: 0,
            vertex_shader_handle: 0,
            fragment_shader_handle: 0,
            disposed: Cell::new(false),
        };

        s.compile_shaders(&vertex_shader, &fragment_shader);
        if s.is_compiled() {
            s.fetch_attributes();
            s.fetch_uniforms();
        } else {
            panic!("IllegalArgumentException: Failed to compile shader: {}", s.log.borrow());
        }
        s
    }

    /// `Shader(Fi vertexShader, Fi fragmentShader)`: sources already read; the names are the files' `toString()`.
    pub fn new_named(vertex_shader: &str, fragment_shader: &str, vertex_name: &str, fragment_name: &str) -> Self {
        let s = Self::new(vertex_shader, fragment_shader);
        if !s.log.borrow().is_empty() {
            Log::debug(&format!("Shader {vertex_name} | {fragment_name}:\n{}", s.log.borrow()), &[]);
        }
        s
    }

    /// `Shader(Fi vertexShader, Fi fragmentShader)`
    pub fn new_files(vertex_shader: &Fi, fragment_shader: &Fi) -> Self {
        Self::new_named(&vertex_shader.read_string(), &fragment_shader.read_string(), &vertex_shader.to_string(), &fragment_shader.to_string())
    }

    /// `new Shader(...)` as a shared reference.
    pub fn new_rc(vertex_shader: &str, fragment_shader: &str) -> Rc<Shader> {
        Rc::new(Self::new(vertex_shader, fragment_shader))
    }

    /// Applies all relevant uniforms, if applicable (no-op in the base class; see `ShaderImpl::apply`).
    pub fn apply(&self) {}

    fn preprocess(source: &str, fragment: bool) -> String {
        //disallow gles qualifiers
        if source.contains("#ifdef GL_ES") {
            panic!("ArcRuntimeException: Shader contains GL_ES specific code; this should be handled by the preprocessor. Code: \n```\n{source}\n```");
        }

        //disallow explicit versions
        if source.contains("#version") {
            panic!("ArcRuntimeException: Shader contains explicit version requirement; this should be handled by the preprocessor. Code: \n```\n{source}\n```");
        }

        //add GL_ES precision qualifiers
        let source = if fragment {
            format!(
                "#ifdef GL_ES\nprecision {} float;\nprecision mediump int;\n#else\n#define lowp  \n#define mediump \n#define highp \n#endif\n{source}",
                if source.contains("#define HIGHP") && !source.contains("//#define HIGHP") { "highp" } else { "mediump" }
            )
        } else {
            //strip away precision qualifiers
            format!("#ifndef GL_ES\n#define lowp  \n#define mediump \n#define highp \n#endif\n{source}")
        };

        //preprocess source to function correctly with OpenGL 3.x core
        //note that this is required on Mac
        if Core::gl30().is_some() {
            //if there already is a version, do nothing
            //if on a desktop platform, pick 150 or 130 depending on supported version
            //if on anything else, it's GLES, so pick 300 ES
            let app_type = Core::app_type().unwrap_or(ApplicationType::desktop);
            let is_desktop = app_type == ApplicationType::desktop;
            let is_mobile = matches!(app_type, ApplicationType::android | ApplicationType::iOS);
            let version = if source.contains("#version ") {
                ""
            } else if is_desktop {
                if Core::graphics().get_gl_version().at_least(3, 2) { "150" } else { "130" }
            } else {
                "300 es"
            };

            return format!(
                "#version {version}\n{}{}",
                if fragment { format!("out{} vec4 fragColor;\n", if is_mobile { " lowp" } else { "" }) } else { String::new() },
                source
                    .replace("varying", if fragment { "in" } else { "out" })
                    .replace("attribute", if fragment { "???" } else { "in" })
                    .replace("texture2D(", "texture(")
                    .replace("textureCube(", "texture(")
                    .replace("gl_FragColor", "fragColor")
            );
        }
        source
    }

    /// Loads and compiles the shaders, creates a new program and links the shaders.
    fn compile_shaders(&mut self, vertex_shader: &str, fragment_shader: &str) {
        self.vertex_shader_handle = self.load_shader(GL_VERTEX_SHADER, vertex_shader);
        self.fragment_shader_handle = self.load_shader(GL_FRAGMENT_SHADER, fragment_shader);

        if self.vertex_shader_handle == -1 || self.fragment_shader_handle == -1 {
            self.is_compiled = false;
            return;
        }

        self.program = self.link_program(Self::create_program());
        if self.program == -1 {
            self.is_compiled = false;
            return;
        }

        self.is_compiled = true;
    }

    fn load_shader(&mut self, type_: i32, source: &str) -> i32 {
        let intbuf = IntBuffer::allocate(1);

        let shader = Gl::create_shader(type_);
        if shader == 0 {
            return -1;
        }

        Gl::shader_source(shader, source);
        Gl::compile_shader(shader);
        Gl::get_shaderiv(shader, GL_COMPILE_STATUS, &intbuf);

        // Java: `infoLog.isEmpty()` on a null log would throw; a null log is treated as empty here.
        let info_log = Gl::get_shader_info_log(shader).unwrap_or_default();
        if !info_log.is_empty() {
            let mut log = self.log.borrow_mut();
            log.push_str(if type_ == GL_VERTEX_SHADER { "Vertex shader\n" } else { "Fragment shader:\n" });
            log.push_str(&info_log);
        }

        let compiled = intbuf.get_at(0);
        if compiled == 0 {
            return -1;
        }

        shader
    }

    fn create_program() -> i32 {
        let program = Gl::create_program();
        if program != 0 { program } else { -1 }
    }

    fn link_program(&mut self, program: i32) -> i32 {
        if program == -1 {
            return -1;
        }

        Gl::attach_shader(program, self.vertex_shader_handle);
        Gl::attach_shader(program, self.fragment_shader_handle);
        Gl::link_program(program);

        let mut tmp = ByteBuffer::allocate_direct(4);
        tmp.set_order(ByteOrder::native_order());
        let intbuf = tmp.as_int_buffer();

        Gl::get_programiv(program, GL_LINK_STATUS, &intbuf);
        let linked = intbuf.get_at(0);
        if linked == 0 {
            *self.log.borrow_mut() = Gl::get_program_info_log(program).unwrap_or_default();
            return -1;
        }

        program
    }

    /// @return the log info for the shader compilation and program linking stage. The shader needs to be bound for this method to
    /// have an effect.
    pub fn get_log(&self) -> String {
        if self.is_compiled {
            let l = Gl::get_program_info_log(self.program).unwrap_or_default();
            *self.log.borrow_mut() = l.clone();
            l
        } else {
            self.log.borrow().clone()
        }
    }

    /// @return whether this Shader compiled successfully.
    pub fn is_compiled(&self) -> bool {
        self.is_compiled
    }

    fn fetch_attribute_location(&self, name: &str) -> i32 {
        // -2 == not yet cached
        // -1 == cached but not found
        let key = name.to_string();
        let mut location = self.lookup.borrow().attributes.get_or(&key, -2);
        if location == -2 {
            location = Gl::get_attrib_location(self.program, name);
            self.lookup.borrow_mut().attributes.put(key, location);
        }
        location
    }

    fn fetch_uniform_location_default(&self, name: &str) -> i32 {
        self.fetch_uniform_location(name, *pedantic.get())
    }

    pub fn fetch_uniform_location(&self, name: &str, pedantic_: bool) -> i32 {
        // -2 == not yet cached
        // -1 == cached but not found
        let key = name.to_string();
        let mut location = self.lookup.borrow().uniforms.get_or(&key, -2);
        if location == -2 {
            location = Gl::get_uniform_location(self.program, name);
            if location == -1 && pedantic_ {
                panic!("IllegalArgumentException: no uniform with name '{name}' in shader");
            }
            self.lookup.borrow_mut().uniforms.put(key, location);
        }
        location
    }

    /// `setUniformi(String name, int value)`
    pub fn set_uniformi(&self, name: &str, value: i32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform1i(location, value);
    }

    /// `setUniformi(int location, int value)`
    pub fn set_uniformi_loc(&self, location: i32, value: i32) {
        Gl::uniform1i(location, value);
    }

    /// `setUniformi(String name, int value1, int value2)`
    pub fn set_uniformi2(&self, name: &str, value1: i32, value2: i32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform2i(location, value1, value2);
    }

    /// `setUniformi(int location, int value1, int value2)`
    pub fn set_uniformi2_loc(&self, location: i32, value1: i32, value2: i32) {
        Gl::uniform2i(location, value1, value2);
    }

    /// `setUniformi(String name, int value1, int value2, int value3)`
    pub fn set_uniformi3(&self, name: &str, value1: i32, value2: i32, value3: i32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform3i(location, value1, value2, value3);
    }

    /// `setUniformi(int location, int value1, int value2, int value3)`
    pub fn set_uniformi3_loc(&self, location: i32, value1: i32, value2: i32, value3: i32) {
        Gl::uniform3i(location, value1, value2, value3);
    }

    /// `setUniformi(String name, int value1, int value2, int value3, int value4)`
    pub fn set_uniformi4(&self, name: &str, value1: i32, value2: i32, value3: i32, value4: i32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform4i(location, value1, value2, value3, value4);
    }

    /// `setUniformi(int location, int value1, int value2, int value3, int value4)`
    pub fn set_uniformi4_loc(&self, location: i32, value1: i32, value2: i32, value3: i32, value4: i32) {
        Gl::uniform4i(location, value1, value2, value3, value4);
    }

    /// `setUniformf(String name, float value)`
    pub fn set_uniformf(&self, name: &str, value: f32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform1f(location, value);
    }

    /// `setUniformf(int location, float value)`
    pub fn set_uniformf_loc(&self, location: i32, value: f32) {
        Gl::uniform1f(location, value);
    }

    /// `setUniformf(String name, float value1, float value2)`
    pub fn set_uniformf2(&self, name: &str, value1: f32, value2: f32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform2f(location, value1, value2);
    }

    /// `setUniformf(int location, float value1, float value2)`
    pub fn set_uniformf2_loc(&self, location: i32, value1: f32, value2: f32) {
        Gl::uniform2f(location, value1, value2);
    }

    /// `setUniformf(String name, float value1, float value2, float value3)`
    pub fn set_uniformf3(&self, name: &str, value1: f32, value2: f32, value3: f32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform3f(location, value1, value2, value3);
    }

    /// `setUniformf(int location, float value1, float value2, float value3)`
    pub fn set_uniformf3_loc(&self, location: i32, value1: f32, value2: f32, value3: f32) {
        Gl::uniform3f(location, value1, value2, value3);
    }

    /// `setUniformf(String name, float value1, float value2, float value3, float value4)`
    pub fn set_uniformf4(&self, name: &str, value1: f32, value2: f32, value3: f32, value4: f32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform4f(location, value1, value2, value3, value4);
    }

    /// `setUniformf(int location, float value1, float value2, float value3, float value4)`
    pub fn set_uniformf4_loc(&self, location: i32, value1: f32, value2: f32, value3: f32, value4: f32) {
        Gl::uniform4f(location, value1, value2, value3, value4);
    }

    /// `setUniform1fv(String name, float[] values, int offset, int length)`
    pub fn set_uniform1fv(&self, name: &str, values: &[f32], offset: i32, length: i32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform1fv_array(location, length, values, offset);
    }

    /// `setUniform1fv(int location, float[] values, int offset, int length)`
    pub fn set_uniform1fv_loc(&self, location: i32, values: &[f32], offset: i32, length: i32) {
        Gl::uniform1fv_array(location, length, values, offset);
    }

    /// `setUniform2fv(String name, float[] values, int offset, int length)`
    pub fn set_uniform2fv(&self, name: &str, values: &[f32], offset: i32, length: i32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform2fv_array(location, length / 2, values, offset);
    }

    /// `setUniform2fv(int location, float[] values, int offset, int length)`
    pub fn set_uniform2fv_loc(&self, location: i32, values: &[f32], offset: i32, length: i32) {
        Gl::uniform2fv_array(location, length / 2, values, offset);
    }

    /// `setUniform3fv(String name, float[] values, int offset, int length)`
    pub fn set_uniform3fv(&self, name: &str, values: &[f32], offset: i32, length: i32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform3fv_array(location, length / 3, values, offset);
    }

    /// `setUniform3fv(int location, float[] values, int offset, int length)`
    pub fn set_uniform3fv_loc(&self, location: i32, values: &[f32], offset: i32, length: i32) {
        Gl::uniform3fv_array(location, length / 3, values, offset);
    }

    /// `setUniform4fv(String name, float[] values, int offset, int length)`
    pub fn set_uniform4fv(&self, name: &str, values: &[f32], offset: i32, length: i32) {
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform4fv_array(location, length / 4, values, offset);
    }

    /// `setUniform4fv(int location, float[] values, int offset, int length)`
    pub fn set_uniform4fv_loc(&self, location: i32, values: &[f32], offset: i32, length: i32) {
        Gl::uniform4fv_array(location, length / 4, values, offset);
    }

    /// `setUniformMatrix(String name, Mat matrix)`
    pub fn set_uniform_matrix(&self, name: &str, matrix: &Mat) {
        self.set_uniform_matrix_t(name, matrix, false);
    }

    /// `setUniformMatrix(String name, Mat matrix, boolean transpose)`
    pub fn set_uniform_matrix_t(&self, name: &str, matrix: &Mat, transpose: bool) {
        self.set_uniform_matrix_loc_t(self.fetch_uniform_location_default(name), matrix, transpose);
    }

    /// `setUniformMatrix(int location, Mat matrix)`
    pub fn set_uniform_matrix_loc(&self, location: i32, matrix: &Mat) {
        self.set_uniform_matrix_loc_t(location, matrix, false);
    }

    /// `setUniformMatrix(int location, Mat matrix, boolean transpose)`
    pub fn set_uniform_matrix_loc_t(&self, location: i32, matrix: &Mat, transpose: bool) {
        Gl::uniform_matrix3fv_array(location, 1, transpose, &matrix.val, 0);
    }

    /// `setUniformMatrix4(String name, float[] val)`
    pub fn set_uniform_matrix4_values(&self, name: &str, val: &[f32]) {
        Gl::uniform_matrix4fv_array(self.fetch_uniform_location_default(name), 1, false, val, 0);
    }

    /// `setUniformMatrix4(String name, Mat mat)`
    pub fn set_uniform_matrix4(&self, name: &str, mat: &Mat) {
        let v = Self::copy_transform(mat);
        Gl::uniform_matrix4fv_array(self.fetch_uniform_location_default(name), 1, false, &v, 0);
    }

    /// `setUniformMatrix4(String name, Mat mat, float near, float far)`
    pub fn set_uniform_matrix4_near_far(&self, name: &str, mat: &Mat, near: f32, far: f32) {
        let v = Self::copy_transform_near_far(mat, near, far);
        Gl::uniform_matrix4fv_array(self.fetch_uniform_location_default(name), 1, false, &v, 0);
    }

    /// Sets an array of uniform matrices with the given name. The `Shader` must be bound for this to work.
    pub fn set_uniform_matrix3fv(&self, name: &str, buffer: &mut FloatBuffer, count: i32, transpose: bool) {
        buffer.set_position(0);
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform_matrix3fv(location, count, transpose, buffer);
    }

    /// Sets an array of uniform matrices with the given name. The `Shader` must be bound for this to work.
    /// Java: `setUniformMatrix4fv(String name, FloatBuffer buffer, int count, boolean transpose)`
    pub fn set_uniform_matrix4fv_buffer(&self, name: &str, buffer: &mut FloatBuffer, count: i32, transpose: bool) {
        buffer.set_position(0);
        let location = self.fetch_uniform_location_default(name);
        Gl::uniform_matrix4fv(location, count, transpose, buffer);
    }

    /// `setUniformMatrix4fv(int location, float[] values, int offset, int length)`
    pub fn set_uniform_matrix4fv_loc(&self, location: i32, values: &[f32], offset: i32, length: i32) {
        Gl::uniform_matrix4fv_array(location, length / 16, false, values, offset);
    }

    /// `setUniformMatrix4fv(String name, float[] values, int offset, int length)`
    pub fn set_uniform_matrix4fv(&self, name: &str, values: &[f32], offset: i32, length: i32) {
        self.set_uniform_matrix4fv_loc(self.fetch_uniform_location_default(name), values, offset, length);
    }

    /// `setUniformf(String name, Vec2 values)`
    pub fn set_uniformf_vec2(&self, name: &str, values: &Vec2) {
        self.set_uniformf2(name, values.x, values.y);
    }

    /// `setUniformf(int location, Vec2 values)`
    pub fn set_uniformf_vec2_loc(&self, location: i32, values: &Vec2) {
        self.set_uniformf2_loc(location, values.x, values.y);
    }

    /// `setUniformf(String name, Vec3 values)`
    pub fn set_uniformf_vec3(&self, name: &str, values: &Vec3) {
        self.set_uniformf3(name, values.x, values.y, values.z);
    }

    /// `setUniformf(int location, Vec3 values)`
    pub fn set_uniformf_vec3_loc(&self, location: i32, values: &Vec3) {
        self.set_uniformf3_loc(location, values.x, values.y, values.z);
    }

    /// `setUniformf(String name, Color values)`
    pub fn set_uniformf_color(&self, name: &str, values: &Color) {
        self.set_uniformf4(name, values.r, values.g, values.b, values.a);
    }

    /// `setUniformf(int location, Color values)`
    pub fn set_uniformf_color_loc(&self, location: i32, values: &Color) {
        self.set_uniformf4_loc(location, values.r, values.g, values.b, values.a);
    }

    /// Makes OpenGL ES 2.0 use this vertex and fragment shader pair.
    pub fn bind(&self) {
        Gl::use_program(self.program);
    }

    /// Disposes all resources associated with this shader. Must be called when the shader is no longer used.
    pub fn dispose(&self) {
        if self.disposed.get() {
            return;
        }

        Gl::use_program(0);
        Gl::delete_shader(self.vertex_shader_handle);
        Gl::delete_shader(self.fragment_shader_handle);
        Gl::delete_program(self.program);
        self.disposed.set(true);
    }

    pub fn is_disposed(&self) -> bool {
        self.disposed.get()
    }

    /// Disables the vertex attribute with the given name
    pub fn disable_vertex_attribute(&self, name: &str) {
        let location = self.fetch_attribute_location(name);
        if location == -1 {
            return;
        }
        Gl::disable_vertex_attrib_array(location);
    }

    fn fetch_uniforms(&mut self) {
        self.params.clear();
        Gl::get_programiv(self.program, GL_ACTIVE_UNIFORMS, &self.params);
        let num_uniforms = self.params.get_at(0);

        self.uniform_names = Vec::with_capacity(num_uniforms.max(0) as usize);

        for i in 0..num_uniforms {
            self.params.clear();
            self.params.put_at(0, 1);
            self.type_.clear();
            let name = Gl::get_active_uniform(self.program, i, &self.params, &self.type_).unwrap_or_default();
            let location = Gl::get_uniform_location(self.program, &name);
            let mut l = self.lookup.borrow_mut();
            l.uniforms.put(name.clone(), location);
            l.uniform_types.put(name.clone(), self.type_.get_at(0));
            l.uniform_sizes.put(name.clone(), self.params.get_at(0));
            self.uniform_names.push(name);
        }
    }

    fn fetch_attributes(&mut self) {
        self.params.clear();
        Gl::get_programiv(self.program, GL_ACTIVE_ATTRIBUTES, &self.params);
        let num_attributes = self.params.get_at(0);

        self.attribute_names = Vec::with_capacity(num_attributes.max(0) as usize);

        for i in 0..num_attributes {
            self.params.clear();
            self.params.put_at(0, 1);
            self.type_.clear();
            let name = Gl::get_active_attrib(self.program, i, &self.params, &self.type_).unwrap_or_default();
            let location = Gl::get_attrib_location(self.program, &name);
            let mut l = self.lookup.borrow_mut();
            l.attributes.put(name.clone(), location);
            l.attribute_types.put(name.clone(), self.type_.get_at(0));
            l.attribute_sizes.put(name.clone(), self.params.get_at(0));
            self.attribute_names.push(name);
        }
    }

    /// @return whether the attribute is available in the shader
    pub fn has_attribute(&self, name: &str) -> bool {
        self.lookup.borrow().attributes.contains_key(&name.to_string())
    }

    /// @return the type of the attribute, one of `GL_FLOAT`, `GL_FLOAT_VEC2` etc.
    pub fn get_attribute_type(&self, name: &str) -> i32 {
        self.lookup.borrow().attribute_types.get_or(&name.to_string(), 0)
    }

    /// @return the location of the attribute or -1.
    pub fn get_attribute_location(&self, name: &str) -> i32 {
        self.lookup.borrow().attributes.get_or(&name.to_string(), -1)
    }

    /// @return the size of the attribute or 0.
    pub fn get_attribute_size(&self, name: &str) -> i32 {
        self.lookup.borrow().attribute_sizes.get_or(&name.to_string(), 0)
    }

    /// @return whether the uniform is available in the shader
    pub fn has_uniform(&self, name: &str) -> bool {
        self.lookup.borrow().uniforms.contains_key(&name.to_string())
    }

    /// @return the type of the uniform, one of `GL_FLOAT`, `GL_FLOAT_VEC2` etc.
    pub fn get_uniform_type(&self, name: &str) -> i32 {
        self.lookup.borrow().uniform_types.get_or(&name.to_string(), 0)
    }

    /// @return the location of the uniform or -1.
    pub fn get_uniform_location(&self, name: &str) -> i32 {
        self.lookup.borrow().uniforms.get_or(&name.to_string(), -1)
    }

    /// @return the size of the uniform or 0.
    pub fn get_uniform_size(&self, name: &str) -> i32 {
        self.lookup.borrow().uniform_sizes.get_or(&name.to_string(), 0)
    }

    /// @return the attributes
    pub fn get_attributes(&self) -> &[String] {
        &self.attribute_names
    }

    /// @return the uniforms
    pub fn get_uniforms(&self) -> &[String] {
        &self.uniform_names
    }

    /// @return the source of the vertex shader
    pub fn get_vertex_shader_source(&self) -> &str {
        &self.vertex_shader_source
    }

    /// @return the source of the fragment shader
    pub fn get_fragment_shader_source(&self) -> &str {
        &self.fragment_shader_source
    }

    /// The program handle (Java: private field, used by the port's GL backends/tests).
    pub fn program(&self) -> i32 {
        self.program
    }

    //mistakes were made
    /// `copyTransform(Mat matrix)`: Java returns the shared static `val` array; here a copy of it
    /// (the shared array keeps the values not written by this call, like Java).
    pub fn copy_transform(matrix: &Mat) -> [f32; 16] {
        VAL.with(|v| {
            let mut val = v.borrow_mut();
            val[4] = matrix.val[mat::M01];
            val[1] = matrix.val[mat::M10];

            val[0] = matrix.val[mat::M00];
            val[5] = matrix.val[mat::M11];
            val[10] = matrix.val[mat::M22];
            val[12] = matrix.val[mat::M02];
            val[13] = matrix.val[mat::M12];
            val[15] = 1.0;
            *val
        })
    }

    /// `copyTransform(Mat matrix, float near, float far)`
    pub fn copy_transform_near_far(matrix: &Mat, near: f32, far: f32) -> [f32; 16] {
        VAL.with(|v| {
            let mut val = v.borrow_mut();
            val[4] = matrix.val[mat::M01];
            val[1] = matrix.val[mat::M10];

            val[0] = matrix.val[mat::M00];
            val[5] = matrix.val[mat::M11];
            val[10] = matrix.val[mat::M22];
            val[12] = matrix.val[mat::M02];
            val[13] = matrix.val[mat::M12];
            val[15] = 1.0;

            let z_orth = -2.0 / (far - near);
            let tz = -(far + near) / (far - near);

            val[10] = z_orth;
            val[14] = tz;
            *val
        })
    }
}

impl Disposable for Shader {
    fn dispose(&mut self) {
        Shader::dispose(self);
    }

    fn is_disposed(&self) -> bool {
        self.disposed.get()
    }
}
