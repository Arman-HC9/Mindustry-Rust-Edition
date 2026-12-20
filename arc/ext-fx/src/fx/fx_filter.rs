// port of: Arc-160.8/extensions/fx/src/arc/fx/FxFilter.java

//! Base class for any single-pass filter.
//!
//! Port notes: `FxFilter` is a trait over [`FxFilterBase`] (the Java fields); overridable methods are trait methods with
//! the Java bodies as defaults. Filters are shared as [`FxFilterRef`] by the processor and their owner; frame buffers as
//! [`FrameBufferRef`]. The builder-style setters (`setInput(...).setOutput(...)`) return nothing.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::texture::Texture;
use arc_core::util::time::Time;

pub const U_TEXTURE0: i32 = 0;
pub const U_TEXTURE1: i32 = 1;
pub const U_TEXTURE2: i32 = 2;
pub const U_TEXTURE3: i32 = 3;

/// A shared frame buffer.
pub type FrameBufferRef = Rc<RefCell<FrameBuffer>>;
/// A shared filter.
pub type FxFilterRef = Rc<RefCell<dyn FxFilter>>;

/// The fields of `FxFilter`.
pub struct FxFilterBase {
    pub shader: Option<Rc<Shader>>,
    pub input_texture: Option<Rc<Texture>>,
    pub output_buffer: Option<FrameBufferRef>,
    pub disabled: bool,
    pub autobind: bool,
    pub time: f32,
}

impl FxFilterBase {
    /// `FxFilter(Shader shader)` (`FxFilter()` = no shader)
    pub fn new(shader: Option<Rc<Shader>>) -> Self {
        FxFilterBase { shader, input_texture: None, output_buffer: None, disabled: false, autobind: false, time: 0.0 }
    }

    /// `FxFilter(String vert, String frag)`: `vfxshaders/<vert>.vert` and `vfxshaders/<frag>.frag` from the classpath.
    pub fn new_named(vert: &str, frag: &str) -> Self {
        Self::new(Some(compile_shader(&classpath(&format!("vfxshaders/{vert}.vert")), &classpath(&format!("vfxshaders/{frag}.frag")))))
    }

    /// The shader (filters built with one).
    pub fn shader(&self) -> &Shader {
        self.shader.as_deref().unwrap_or_else(|| panic!("NullPointerException: shader is null"))
    }
}

/// `Core.files.classpath(path)`
pub fn classpath(path: &str) -> Fi {
    Core::files().classpath(path)
}

pub fn compile_shader(vertex_file: &Fi, fragment_file: &Fi) -> Rc<Shader> {
    compile_shader_defines(vertex_file, fragment_file, "")
}

/// `compileShader(Fi vertexFile, Fi fragmentFile, String defines)`
pub fn compile_shader_defines(vertex_file: &Fi, fragment_file: &Fi, defines: &str) -> Rc<Shader> {
    Rc::new(Shader::new(&format!("{defines}\n{}", vertex_file.read_string()), &format!("{defines}\n{}", fragment_file.read_string())))
}

pub trait FxFilter {
    fn base(&self) -> &FxFilterBase;

    fn base_mut(&mut self) -> &mut FxFilterBase;

    /// `setInput(Texture input)`
    fn set_input_texture(&mut self, input: Rc<Texture>) {
        self.base_mut().input_texture = Some(input);
    }

    /// `setInput(FrameBuffer input)`
    fn set_input(&mut self, input: &FrameBufferRef) {
        let texture = input.borrow().get_texture().clone();
        self.set_input_texture(texture);
    }

    /// `setOutput(FrameBuffer output)`
    fn set_output(&mut self, output: Option<FrameBufferRef>) {
        self.base_mut().output_buffer = output;
    }

    fn dispose(&mut self) {
        self.base().shader().dispose();
    }

    /// This method should be called once filter will be added. Also it must be called on every application resize as usual.
    fn resize(&mut self, _width: i32, _height: i32) {}

    fn rebind(&mut self) {
        let Some(shader) = self.base().shader.clone() else { return };
        shader.bind();
        self.set_params();
    }

    /// Concrete objects shall be responsible to recreate or rebind its own resources whenever its needed, usually when the
    /// OpenGL context is lost. Eg., framebuffer textures should be updated and shader parameters should be
    /// reuploaded/rebound.
    fn set_params(&mut self) {
        if let Some(shader) = &self.base().shader {
            shader.set_uniformi("u_texture0", U_TEXTURE0);
        }
    }

    /// `render()`
    fn render(&mut self) {
        let output = self.base().output_buffer.clone();
        let manual_buffer_bind = output.as_ref().is_some_and(|o| !o.borrow().is_bound());
        if manual_buffer_bind {
            output.as_ref().unwrap().borrow_mut().begin();
        }

        // Gives a chance to filters to perform needed operations just before the rendering operation takes place.
        self.on_before_render();

        let shader = self.base().shader.clone().unwrap_or_else(|| panic!("NullPointerException: shader is null"));
        shader.bind();
        if self.base().autobind {
            self.set_params();
        }
        Draw::blit(&*shader);

        if manual_buffer_bind {
            output.as_ref().unwrap().borrow_mut().end();
        }
    }

    /// This method gets called just before rendering.
    fn on_before_render(&mut self) {
        self.base().input_texture.as_ref().unwrap_or_else(|| panic!("NullPointerException: inputTexture is null")).bind_unit(U_TEXTURE0);
    }

    /// Concrete objects shall implements its own rendering, given the source and destination buffers.
    /// (`render(FrameBuffer src, FrameBuffer dst)`)
    fn render_to(&mut self, src: &FrameBufferRef, dst: &FrameBufferRef) {
        self.set_input(src);
        self.set_output(Some(dst.clone()));
        self.render();
    }

    /// Whether or not this effect is disabled and shouldn't be processed
    fn is_disabled(&self) -> bool {
        self.base().disabled
    }

    /// Sets this effect disabled or not
    fn set_disabled(&mut self, enabled: bool) {
        self.base_mut().disabled = enabled;
    }

    fn update(&mut self) {
        self.base_mut().time = Time::get().time;
    }
}

/// Implements `base`/`base_mut` for a filter struct with a `base: FxFilterBase` field.
#[macro_export]
macro_rules! fx_base {
    () => {
        fn base(&self) -> &$crate::fx::fx_filter::FxFilterBase {
            &self.base
        }

        fn base_mut(&mut self) -> &mut $crate::fx::fx_filter::FxFilterBase {
            &mut self.base
        }
    };
}
