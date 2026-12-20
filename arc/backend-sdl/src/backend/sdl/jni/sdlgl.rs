// port of: Arc-160.8/backends/backend-sdl/src/arc/backend/sdl/jni/SDLGL.java

//! The OpenGL (ES 2/3 subset) functions used by the backend. In Java these are JNI natives over glew (C bodies in comments);
//! here [`SDLGL::init`] loads the entry points with `SDL_GL_GetProcAddress` (glew's job) and each function makes the same
//! call as the C body.
//!
//! As with jnigen, a `Buffer` argument is passed as the buffer's base address (`GetDirectBufferAddress`, the position is
//! ignored), while the `Object` arguments of `glGetActiveAttrib/Uniform` and `glVertexAttribPointer` go through
//! `getDirectBufferPointer` (base address + position). A missing entry point panics where C would crash.
//!
//! Generated from SDLGL.java (function table and bodies); overloads are suffixed `_offset` / `_array` like the `GL20` trait.

#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]

use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::OnceLock;

use arc_core::rt::nio::ByteBuffer;
use arc_core::rt::nio_typed::{Buffer, FloatBuffer, IntBuffer, LongBuffer};

use super::sdl::SDL;

struct Fns {
    glActiveTexture: Option<unsafe extern "system" fn(i32)>,
    glAttachShader: Option<unsafe extern "system" fn(i32, i32)>,
    glBeginQuery: Option<unsafe extern "system" fn(i32, i32)>,
    glBeginTransformFeedback: Option<unsafe extern "system" fn(i32)>,
    glBindAttribLocation: Option<unsafe extern "system" fn(i32, i32, *const c_char)>,
    glBindBuffer: Option<unsafe extern "system" fn(i32, i32)>,
    glBindBufferBase: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glBindBufferRange: Option<unsafe extern "system" fn(i32, i32, i32, isize, isize)>,
    glBindFramebuffer: Option<unsafe extern "system" fn(i32, i32)>,
    glBindFramebufferEXT: Option<unsafe extern "system" fn(i32, i32)>,
    glBindRenderbuffer: Option<unsafe extern "system" fn(i32, i32)>,
    glBindRenderbufferEXT: Option<unsafe extern "system" fn(i32, i32)>,
    glBindSampler: Option<unsafe extern "system" fn(i32, i32)>,
    glBindTexture: Option<unsafe extern "system" fn(i32, i32)>,
    glBindTransformFeedback: Option<unsafe extern "system" fn(i32, i32)>,
    glBindVertexArray: Option<unsafe extern "system" fn(i32)>,
    glBlendColor: Option<unsafe extern "system" fn(f32, f32, f32, f32)>,
    glBlendEquation: Option<unsafe extern "system" fn(i32)>,
    glBlendEquationSeparate: Option<unsafe extern "system" fn(i32, i32)>,
    glBlendFunc: Option<unsafe extern "system" fn(i32, i32)>,
    glBlendFuncSeparate: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glBlitFramebuffer: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32)>,
    glBufferData: Option<unsafe extern "system" fn(i32, isize, *mut c_void, i32)>,
    glBufferSubData: Option<unsafe extern "system" fn(i32, isize, isize, *mut c_void)>,
    glCheckFramebufferStatus: Option<unsafe extern "system" fn(i32) -> i32>,
    glCheckFramebufferStatusEXT: Option<unsafe extern "system" fn(i32) -> i32>,
    glClear: Option<unsafe extern "system" fn(i32)>,
    glClearBufferfi: Option<unsafe extern "system" fn(i32, i32, f32, i32)>,
    glClearBufferfv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glClearBufferiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glClearBufferuiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glClearColor: Option<unsafe extern "system" fn(f32, f32, f32, f32)>,
    glClearDepthf: Option<unsafe extern "system" fn(f32)>,
    glClearStencil: Option<unsafe extern "system" fn(i32)>,
    glColorMask: Option<unsafe extern "system" fn(u8, u8, u8, u8)>,
    glCompileShader: Option<unsafe extern "system" fn(i32)>,
    glCompressedTexImage2D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, *mut c_void)>,
    glCompressedTexSubImage2D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32, *mut c_void)>,
    glCopyBufferSubData: Option<unsafe extern "system" fn(i32, i32, isize, isize, isize)>,
    glCopyTexImage2D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32)>,
    glCopyTexSubImage2D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32)>,
    glCopyTexSubImage3D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32, i32)>,
    glCreateProgram: Option<unsafe extern "system" fn() -> i32>,
    glCreateShader: Option<unsafe extern "system" fn(i32) -> i32>,
    glCullFace: Option<unsafe extern "system" fn(i32)>,
    glDeleteBuffers: Option<unsafe extern "system" fn(i32, *const u32)>,
    glDeleteFramebuffers: Option<unsafe extern "system" fn(i32, *const u32)>,
    glDeleteFramebuffersEXT: Option<unsafe extern "system" fn(i32, *const u32)>,
    glDeleteProgram: Option<unsafe extern "system" fn(i32)>,
    glDeleteQueries: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glDeleteRenderbuffers: Option<unsafe extern "system" fn(i32, *const u32)>,
    glDeleteRenderbuffersEXT: Option<unsafe extern "system" fn(i32, *const u32)>,
    glDeleteSamplers: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glDeleteShader: Option<unsafe extern "system" fn(i32)>,
    glDeleteTextures: Option<unsafe extern "system" fn(i32, *const u32)>,
    glDeleteTransformFeedbacks: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glDeleteVertexArrays: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glDepthFunc: Option<unsafe extern "system" fn(i32)>,
    glDepthMask: Option<unsafe extern "system" fn(u8)>,
    glDepthRangef: Option<unsafe extern "system" fn(f32, f32)>,
    glDetachShader: Option<unsafe extern "system" fn(i32, i32)>,
    glDisable: Option<unsafe extern "system" fn(i32)>,
    glDisableVertexAttribArray: Option<unsafe extern "system" fn(i32)>,
    glDrawArrays: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glDrawArraysInstanced: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glDrawBuffers: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glDrawElements: Option<unsafe extern "system" fn(i32, i32, i32, *mut c_void)>,
    glDrawElementsInstanced: Option<unsafe extern "system" fn(i32, i32, i32, *mut c_void, i32)>,
    glDrawRangeElements: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, *mut c_void)>,
    glEnable: Option<unsafe extern "system" fn(i32)>,
    glEnableVertexAttribArray: Option<unsafe extern "system" fn(i32)>,
    glEndQuery: Option<unsafe extern "system" fn(i32)>,
    glEndTransformFeedback: Option<unsafe extern "system" fn()>,
    glFinish: Option<unsafe extern "system" fn()>,
    glFlush: Option<unsafe extern "system" fn()>,
    glFlushMappedBufferRange: Option<unsafe extern "system" fn(i32, isize, isize)>,
    glFramebufferRenderbuffer: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glFramebufferRenderbufferEXT: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glFramebufferTexture2D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32)>,
    glFramebufferTexture2DEXT: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32)>,
    glFramebufferTextureLayer: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32)>,
    glFrontFace: Option<unsafe extern "system" fn(i32)>,
    glGenBuffers: Option<unsafe extern "system" fn(i32, *mut u32)>,
    glGenFramebuffers: Option<unsafe extern "system" fn(i32, *mut u32)>,
    glGenFramebuffersEXT: Option<unsafe extern "system" fn(i32, *mut u32)>,
    glGenQueries: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glGenRenderbuffers: Option<unsafe extern "system" fn(i32, *mut u32)>,
    glGenRenderbuffersEXT: Option<unsafe extern "system" fn(i32, *mut u32)>,
    glGenSamplers: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glGenTextures: Option<unsafe extern "system" fn(i32, *mut u32)>,
    glGenTransformFeedbacks: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glGenVertexArrays: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glGenerateMipmap: Option<unsafe extern "system" fn(i32)>,
    glGenerateMipmapEXT: Option<unsafe extern "system" fn(i32)>,
    glGetActiveAttrib: Option<unsafe extern "system" fn(i32, i32, i32, *mut i32, *mut i32, *mut i32, *mut c_char)>,
    glGetActiveUniform: Option<unsafe extern "system" fn(i32, i32, i32, *mut i32, *mut i32, *mut i32, *mut c_char)>,
    glGetActiveUniformBlockiv: Option<unsafe extern "system" fn(i32, i32, i32, *mut c_void)>,
    glGetActiveUniformsiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void, i32, *mut c_void)>,
    glGetAttribLocation: Option<unsafe extern "system" fn(i32, *const c_char) -> i32>,
    glGetBooleanv: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glGetBufferParameteri64v: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetBufferParameteriv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetError: Option<unsafe extern "system" fn() -> i32>,
    glGetFloatv: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glGetFragDataLocation: Option<unsafe extern "system" fn(i32, *const c_char) -> i32>,
    glGetFramebufferAttachmentParameteriv: Option<unsafe extern "system" fn(i32, i32, i32, *mut c_void)>,
    glGetFramebufferAttachmentParameterivEXT: Option<unsafe extern "system" fn(i32, i32, i32, *mut c_void)>,
    glGetInteger64v: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glGetIntegerv: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glGetProgramInfoLog: Option<unsafe extern "system" fn(i32, i32, *mut i32, *mut c_char)>,
    glGetProgramiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetQueryObjectuiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetQueryiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetRenderbufferParameteriv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetRenderbufferParameterivEXT: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetSamplerParameterfv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetSamplerParameteriv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetShaderInfoLog: Option<unsafe extern "system" fn(i32, i32, *mut i32, *mut c_char)>,
    glGetShaderPrecisionFormat: Option<unsafe extern "system" fn(i32, i32, *mut c_void, *mut c_void)>,
    glGetShaderiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetString: Option<unsafe extern "system" fn(i32) -> *const u8>,
    glGetStringi: Option<unsafe extern "system" fn(i32, i32) -> *const u8>,
    glGetTexParameterfv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetTexParameteriv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetUniformBlockIndex: Option<unsafe extern "system" fn(i32, *const c_char) -> i32>,
    glGetUniformLocation: Option<unsafe extern "system" fn(i32, *const c_char) -> i32>,
    glGetUniformfv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetUniformiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetUniformuiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetVertexAttribIiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetVertexAttribIuiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetVertexAttribfv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glGetVertexAttribiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glHint: Option<unsafe extern "system" fn(i32, i32)>,
    glInvalidateFramebuffer: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glInvalidateSubFramebuffer: Option<unsafe extern "system" fn(i32, i32, *mut c_void, i32, i32, i32, i32)>,
    glIsBuffer: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsEnabled: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsFramebuffer: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsFramebufferEXT: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsProgram: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsQuery: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsRenderbuffer: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsRenderbufferEXT: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsSampler: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsShader: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsTexture: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsTransformFeedback: Option<unsafe extern "system" fn(i32) -> u8>,
    glIsVertexArray: Option<unsafe extern "system" fn(i32) -> u8>,
    glLineWidth: Option<unsafe extern "system" fn(f32)>,
    glLinkProgram: Option<unsafe extern "system" fn(i32)>,
    glPauseTransformFeedback: Option<unsafe extern "system" fn()>,
    glPixelStorei: Option<unsafe extern "system" fn(i32, i32)>,
    glPolygonOffset: Option<unsafe extern "system" fn(f32, f32)>,
    glProgramParameteri: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glReadBuffer: Option<unsafe extern "system" fn(i32)>,
    glReadPixels: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, *mut c_void)>,
    glReleaseShaderCompiler: Option<unsafe extern "system" fn()>,
    glRenderbufferStorage: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glRenderbufferStorageEXT: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glRenderbufferStorageMultisample: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32)>,
    glResumeTransformFeedback: Option<unsafe extern "system" fn()>,
    glSampleCoverage: Option<unsafe extern "system" fn(f32, u8)>,
    glSamplerParameterf: Option<unsafe extern "system" fn(i32, i32, f32)>,
    glSamplerParameterfv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glSamplerParameteri: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glSamplerParameteriv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glScissor: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glShaderSource: Option<unsafe extern "system" fn(i32, i32, *const *const c_char, *const i32)>,
    glStencilFunc: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glStencilFuncSeparate: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glStencilMask: Option<unsafe extern "system" fn(i32)>,
    glStencilMaskSeparate: Option<unsafe extern "system" fn(i32, i32)>,
    glStencilOp: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glStencilOpSeparate: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glTexImage2D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32, *mut c_void)>,
    glTexImage3D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, *mut c_void)>,
    glTexParameterf: Option<unsafe extern "system" fn(i32, i32, f32)>,
    glTexParameterfv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glTexParameteri: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glTexParameteriv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glTexSubImage2D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32, *mut c_void)>,
    glTexSubImage3D: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, *mut c_void)>,
    glUniform1f: Option<unsafe extern "system" fn(i32, f32)>,
    glUniform1fv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform1i: Option<unsafe extern "system" fn(i32, i32)>,
    glUniform1iv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform1uiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform2f: Option<unsafe extern "system" fn(i32, f32, f32)>,
    glUniform2fv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform2i: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glUniform2iv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform3f: Option<unsafe extern "system" fn(i32, f32, f32, f32)>,
    glUniform3fv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform3i: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
    glUniform3iv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform3uiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform4f: Option<unsafe extern "system" fn(i32, f32, f32, f32, f32)>,
    glUniform4fv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform4i: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32)>,
    glUniform4iv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniform4uiv: Option<unsafe extern "system" fn(i32, i32, *mut c_void)>,
    glUniformBlockBinding: Option<unsafe extern "system" fn(i32, i32, i32)>,
    glUniformMatrix2fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUniformMatrix2x3fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUniformMatrix2x4fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUniformMatrix3fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUniformMatrix3x2fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUniformMatrix3x4fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUniformMatrix4fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUniformMatrix4x2fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUniformMatrix4x3fv: Option<unsafe extern "system" fn(i32, i32, u8, *mut c_void)>,
    glUnmapBuffer: Option<unsafe extern "system" fn(i32) -> u8>,
    glUseProgram: Option<unsafe extern "system" fn(i32)>,
    glValidateProgram: Option<unsafe extern "system" fn(i32)>,
    glVertexAttrib1f: Option<unsafe extern "system" fn(i32, f32)>,
    glVertexAttrib1fv: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glVertexAttrib2f: Option<unsafe extern "system" fn(i32, f32, f32)>,
    glVertexAttrib2fv: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glVertexAttrib3f: Option<unsafe extern "system" fn(i32, f32, f32, f32)>,
    glVertexAttrib3fv: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glVertexAttrib4f: Option<unsafe extern "system" fn(i32, f32, f32, f32, f32)>,
    glVertexAttrib4fv: Option<unsafe extern "system" fn(i32, *mut c_void)>,
    glVertexAttribDivisor: Option<unsafe extern "system" fn(i32, i32)>,
    glVertexAttribI4i: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32)>,
    glVertexAttribI4ui: Option<unsafe extern "system" fn(i32, i32, i32, i32, i32)>,
    glVertexAttribIPointer: Option<unsafe extern "system" fn(i32, i32, i32, i32, *mut c_void)>,
    glVertexAttribPointer: Option<unsafe extern "system" fn(i32, i32, i32, u8, i32, *mut c_void)>,
    glViewport: Option<unsafe extern "system" fn(i32, i32, i32, i32)>,
}

static FNS: OnceLock<Fns> = OnceLock::new();

fn fns() -> &'static Fns {
    FNS.get().expect("SDLGL.init() was not called")
}

fn load<T>(name: &CStr) -> Option<T> {
    let p = SDL::SDL_GL_GetProcAddress(name.to_str().unwrap());
    if p.is_null() {
        None
    } else {
        // SAFETY: T is the `extern "system" fn` type of this GL entry point (same size as a pointer).
        Some(unsafe { std::mem::transmute_copy::<*const c_void, T>(&p) })
    }
}

macro_rules! gl {
    ($name:ident) => {
        fns().$name.expect(concat!("OpenGL function not available: ", stringify!($name)))
    };
}

fn cstr(s: &str) -> CString {
    let end = s.find('\0').unwrap_or(s.len());
    CString::new(&s[..end]).unwrap()
}

fn jstring<T>(p: *const T) -> Option<String> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(p.cast()) }.to_string_lossy().into_owned())
    }
}

/// `GetDirectBufferAddress(buffer)` (null for a null buffer).
fn buf_addr(b: Option<&dyn Buffer>) -> *mut c_void {
    match b {
        None => std::ptr::null_mut(),
        Some(b) => {
            let at_position = b.bytes_mut().as_mut_ptr();
            // SAFETY: the bytes from the position are inside the buffer's storage, which starts `position` elements before.
            unsafe { at_position.sub((b.position() * b.element_size()) as usize).cast() }
        }
    }
}

/// `getDirectBufferPointer(env, buffer)`: the address of the buffer's position (null for a null buffer).
fn buf_ptr(b: Option<&dyn Buffer>) -> *mut c_void {
    match b {
        None => std::ptr::null_mut(),
        Some(b) => b.bytes_mut().as_mut_ptr().cast(),
    }
}

pub struct SDLGL;

impl SDLGL {
    /// `String init()`: loads the entry points; returns an error message, or null.
    pub fn init() -> Option<String> {
        let fns = FNS.get_or_init(|| Fns {
        glActiveTexture: load(c"glActiveTexture"),
        glAttachShader: load(c"glAttachShader"),
        glBeginQuery: load(c"glBeginQuery"),
        glBeginTransformFeedback: load(c"glBeginTransformFeedback"),
        glBindAttribLocation: load(c"glBindAttribLocation"),
        glBindBuffer: load(c"glBindBuffer"),
        glBindBufferBase: load(c"glBindBufferBase"),
        glBindBufferRange: load(c"glBindBufferRange"),
        glBindFramebuffer: load(c"glBindFramebuffer"),
        glBindFramebufferEXT: load(c"glBindFramebufferEXT"),
        glBindRenderbuffer: load(c"glBindRenderbuffer"),
        glBindRenderbufferEXT: load(c"glBindRenderbufferEXT"),
        glBindSampler: load(c"glBindSampler"),
        glBindTexture: load(c"glBindTexture"),
        glBindTransformFeedback: load(c"glBindTransformFeedback"),
        glBindVertexArray: load(c"glBindVertexArray"),
        glBlendColor: load(c"glBlendColor"),
        glBlendEquation: load(c"glBlendEquation"),
        glBlendEquationSeparate: load(c"glBlendEquationSeparate"),
        glBlendFunc: load(c"glBlendFunc"),
        glBlendFuncSeparate: load(c"glBlendFuncSeparate"),
        glBlitFramebuffer: load(c"glBlitFramebuffer"),
        glBufferData: load(c"glBufferData"),
        glBufferSubData: load(c"glBufferSubData"),
        glCheckFramebufferStatus: load(c"glCheckFramebufferStatus"),
        glCheckFramebufferStatusEXT: load(c"glCheckFramebufferStatusEXT"),
        glClear: load(c"glClear"),
        glClearBufferfi: load(c"glClearBufferfi"),
        glClearBufferfv: load(c"glClearBufferfv"),
        glClearBufferiv: load(c"glClearBufferiv"),
        glClearBufferuiv: load(c"glClearBufferuiv"),
        glClearColor: load(c"glClearColor"),
        glClearDepthf: load(c"glClearDepthf"),
        glClearStencil: load(c"glClearStencil"),
        glColorMask: load(c"glColorMask"),
        glCompileShader: load(c"glCompileShader"),
        glCompressedTexImage2D: load(c"glCompressedTexImage2D"),
        glCompressedTexSubImage2D: load(c"glCompressedTexSubImage2D"),
        glCopyBufferSubData: load(c"glCopyBufferSubData"),
        glCopyTexImage2D: load(c"glCopyTexImage2D"),
        glCopyTexSubImage2D: load(c"glCopyTexSubImage2D"),
        glCopyTexSubImage3D: load(c"glCopyTexSubImage3D"),
        glCreateProgram: load(c"glCreateProgram"),
        glCreateShader: load(c"glCreateShader"),
        glCullFace: load(c"glCullFace"),
        glDeleteBuffers: load(c"glDeleteBuffers"),
        glDeleteFramebuffers: load(c"glDeleteFramebuffers"),
        glDeleteFramebuffersEXT: load(c"glDeleteFramebuffersEXT"),
        glDeleteProgram: load(c"glDeleteProgram"),
        glDeleteQueries: load(c"glDeleteQueries"),
        glDeleteRenderbuffers: load(c"glDeleteRenderbuffers"),
        glDeleteRenderbuffersEXT: load(c"glDeleteRenderbuffersEXT"),
        glDeleteSamplers: load(c"glDeleteSamplers"),
        glDeleteShader: load(c"glDeleteShader"),
        glDeleteTextures: load(c"glDeleteTextures"),
        glDeleteTransformFeedbacks: load(c"glDeleteTransformFeedbacks"),
        glDeleteVertexArrays: load(c"glDeleteVertexArrays"),
        glDepthFunc: load(c"glDepthFunc"),
        glDepthMask: load(c"glDepthMask"),
        glDepthRangef: load(c"glDepthRangef"),
        glDetachShader: load(c"glDetachShader"),
        glDisable: load(c"glDisable"),
        glDisableVertexAttribArray: load(c"glDisableVertexAttribArray"),
        glDrawArrays: load(c"glDrawArrays"),
        glDrawArraysInstanced: load(c"glDrawArraysInstanced"),
        glDrawBuffers: load(c"glDrawBuffers"),
        glDrawElements: load(c"glDrawElements"),
        glDrawElementsInstanced: load(c"glDrawElementsInstanced"),
        glDrawRangeElements: load(c"glDrawRangeElements"),
        glEnable: load(c"glEnable"),
        glEnableVertexAttribArray: load(c"glEnableVertexAttribArray"),
        glEndQuery: load(c"glEndQuery"),
        glEndTransformFeedback: load(c"glEndTransformFeedback"),
        glFinish: load(c"glFinish"),
        glFlush: load(c"glFlush"),
        glFlushMappedBufferRange: load(c"glFlushMappedBufferRange"),
        glFramebufferRenderbuffer: load(c"glFramebufferRenderbuffer"),
        glFramebufferRenderbufferEXT: load(c"glFramebufferRenderbufferEXT"),
        glFramebufferTexture2D: load(c"glFramebufferTexture2D"),
        glFramebufferTexture2DEXT: load(c"glFramebufferTexture2DEXT"),
        glFramebufferTextureLayer: load(c"glFramebufferTextureLayer"),
        glFrontFace: load(c"glFrontFace"),
        glGenBuffers: load(c"glGenBuffers"),
        glGenFramebuffers: load(c"glGenFramebuffers"),
        glGenFramebuffersEXT: load(c"glGenFramebuffersEXT"),
        glGenQueries: load(c"glGenQueries"),
        glGenRenderbuffers: load(c"glGenRenderbuffers"),
        glGenRenderbuffersEXT: load(c"glGenRenderbuffersEXT"),
        glGenSamplers: load(c"glGenSamplers"),
        glGenTextures: load(c"glGenTextures"),
        glGenTransformFeedbacks: load(c"glGenTransformFeedbacks"),
        glGenVertexArrays: load(c"glGenVertexArrays"),
        glGenerateMipmap: load(c"glGenerateMipmap"),
        glGenerateMipmapEXT: load(c"glGenerateMipmapEXT"),
        glGetActiveAttrib: load(c"glGetActiveAttrib"),
        glGetActiveUniform: load(c"glGetActiveUniform"),
        glGetActiveUniformBlockiv: load(c"glGetActiveUniformBlockiv"),
        glGetActiveUniformsiv: load(c"glGetActiveUniformsiv"),
        glGetAttribLocation: load(c"glGetAttribLocation"),
        glGetBooleanv: load(c"glGetBooleanv"),
        glGetBufferParameteri64v: load(c"glGetBufferParameteri64v"),
        glGetBufferParameteriv: load(c"glGetBufferParameteriv"),
        glGetError: load(c"glGetError"),
        glGetFloatv: load(c"glGetFloatv"),
        glGetFragDataLocation: load(c"glGetFragDataLocation"),
        glGetFramebufferAttachmentParameteriv: load(c"glGetFramebufferAttachmentParameteriv"),
        glGetFramebufferAttachmentParameterivEXT: load(c"glGetFramebufferAttachmentParameterivEXT"),
        glGetInteger64v: load(c"glGetInteger64v"),
        glGetIntegerv: load(c"glGetIntegerv"),
        glGetProgramInfoLog: load(c"glGetProgramInfoLog"),
        glGetProgramiv: load(c"glGetProgramiv"),
        glGetQueryObjectuiv: load(c"glGetQueryObjectuiv"),
        glGetQueryiv: load(c"glGetQueryiv"),
        glGetRenderbufferParameteriv: load(c"glGetRenderbufferParameteriv"),
        glGetRenderbufferParameterivEXT: load(c"glGetRenderbufferParameterivEXT"),
        glGetSamplerParameterfv: load(c"glGetSamplerParameterfv"),
        glGetSamplerParameteriv: load(c"glGetSamplerParameteriv"),
        glGetShaderInfoLog: load(c"glGetShaderInfoLog"),
        glGetShaderPrecisionFormat: load(c"glGetShaderPrecisionFormat"),
        glGetShaderiv: load(c"glGetShaderiv"),
        glGetString: load(c"glGetString"),
        glGetStringi: load(c"glGetStringi"),
        glGetTexParameterfv: load(c"glGetTexParameterfv"),
        glGetTexParameteriv: load(c"glGetTexParameteriv"),
        glGetUniformBlockIndex: load(c"glGetUniformBlockIndex"),
        glGetUniformLocation: load(c"glGetUniformLocation"),
        glGetUniformfv: load(c"glGetUniformfv"),
        glGetUniformiv: load(c"glGetUniformiv"),
        glGetUniformuiv: load(c"glGetUniformuiv"),
        glGetVertexAttribIiv: load(c"glGetVertexAttribIiv"),
        glGetVertexAttribIuiv: load(c"glGetVertexAttribIuiv"),
        glGetVertexAttribfv: load(c"glGetVertexAttribfv"),
        glGetVertexAttribiv: load(c"glGetVertexAttribiv"),
        glHint: load(c"glHint"),
        glInvalidateFramebuffer: load(c"glInvalidateFramebuffer"),
        glInvalidateSubFramebuffer: load(c"glInvalidateSubFramebuffer"),
        glIsBuffer: load(c"glIsBuffer"),
        glIsEnabled: load(c"glIsEnabled"),
        glIsFramebuffer: load(c"glIsFramebuffer"),
        glIsFramebufferEXT: load(c"glIsFramebufferEXT"),
        glIsProgram: load(c"glIsProgram"),
        glIsQuery: load(c"glIsQuery"),
        glIsRenderbuffer: load(c"glIsRenderbuffer"),
        glIsRenderbufferEXT: load(c"glIsRenderbufferEXT"),
        glIsSampler: load(c"glIsSampler"),
        glIsShader: load(c"glIsShader"),
        glIsTexture: load(c"glIsTexture"),
        glIsTransformFeedback: load(c"glIsTransformFeedback"),
        glIsVertexArray: load(c"glIsVertexArray"),
        glLineWidth: load(c"glLineWidth"),
        glLinkProgram: load(c"glLinkProgram"),
        glPauseTransformFeedback: load(c"glPauseTransformFeedback"),
        glPixelStorei: load(c"glPixelStorei"),
        glPolygonOffset: load(c"glPolygonOffset"),
        glProgramParameteri: load(c"glProgramParameteri"),
        glReadBuffer: load(c"glReadBuffer"),
        glReadPixels: load(c"glReadPixels"),
        glReleaseShaderCompiler: load(c"glReleaseShaderCompiler"),
        glRenderbufferStorage: load(c"glRenderbufferStorage"),
        glRenderbufferStorageEXT: load(c"glRenderbufferStorageEXT"),
        glRenderbufferStorageMultisample: load(c"glRenderbufferStorageMultisample"),
        glResumeTransformFeedback: load(c"glResumeTransformFeedback"),
        glSampleCoverage: load(c"glSampleCoverage"),
        glSamplerParameterf: load(c"glSamplerParameterf"),
        glSamplerParameterfv: load(c"glSamplerParameterfv"),
        glSamplerParameteri: load(c"glSamplerParameteri"),
        glSamplerParameteriv: load(c"glSamplerParameteriv"),
        glScissor: load(c"glScissor"),
        glShaderSource: load(c"glShaderSource"),
        glStencilFunc: load(c"glStencilFunc"),
        glStencilFuncSeparate: load(c"glStencilFuncSeparate"),
        glStencilMask: load(c"glStencilMask"),
        glStencilMaskSeparate: load(c"glStencilMaskSeparate"),
        glStencilOp: load(c"glStencilOp"),
        glStencilOpSeparate: load(c"glStencilOpSeparate"),
        glTexImage2D: load(c"glTexImage2D"),
        glTexImage3D: load(c"glTexImage3D"),
        glTexParameterf: load(c"glTexParameterf"),
        glTexParameterfv: load(c"glTexParameterfv"),
        glTexParameteri: load(c"glTexParameteri"),
        glTexParameteriv: load(c"glTexParameteriv"),
        glTexSubImage2D: load(c"glTexSubImage2D"),
        glTexSubImage3D: load(c"glTexSubImage3D"),
        glUniform1f: load(c"glUniform1f"),
        glUniform1fv: load(c"glUniform1fv"),
        glUniform1i: load(c"glUniform1i"),
        glUniform1iv: load(c"glUniform1iv"),
        glUniform1uiv: load(c"glUniform1uiv"),
        glUniform2f: load(c"glUniform2f"),
        glUniform2fv: load(c"glUniform2fv"),
        glUniform2i: load(c"glUniform2i"),
        glUniform2iv: load(c"glUniform2iv"),
        glUniform3f: load(c"glUniform3f"),
        glUniform3fv: load(c"glUniform3fv"),
        glUniform3i: load(c"glUniform3i"),
        glUniform3iv: load(c"glUniform3iv"),
        glUniform3uiv: load(c"glUniform3uiv"),
        glUniform4f: load(c"glUniform4f"),
        glUniform4fv: load(c"glUniform4fv"),
        glUniform4i: load(c"glUniform4i"),
        glUniform4iv: load(c"glUniform4iv"),
        glUniform4uiv: load(c"glUniform4uiv"),
        glUniformBlockBinding: load(c"glUniformBlockBinding"),
        glUniformMatrix2fv: load(c"glUniformMatrix2fv"),
        glUniformMatrix2x3fv: load(c"glUniformMatrix2x3fv"),
        glUniformMatrix2x4fv: load(c"glUniformMatrix2x4fv"),
        glUniformMatrix3fv: load(c"glUniformMatrix3fv"),
        glUniformMatrix3x2fv: load(c"glUniformMatrix3x2fv"),
        glUniformMatrix3x4fv: load(c"glUniformMatrix3x4fv"),
        glUniformMatrix4fv: load(c"glUniformMatrix4fv"),
        glUniformMatrix4x2fv: load(c"glUniformMatrix4x2fv"),
        glUniformMatrix4x3fv: load(c"glUniformMatrix4x3fv"),
        glUnmapBuffer: load(c"glUnmapBuffer"),
        glUseProgram: load(c"glUseProgram"),
        glValidateProgram: load(c"glValidateProgram"),
        glVertexAttrib1f: load(c"glVertexAttrib1f"),
        glVertexAttrib1fv: load(c"glVertexAttrib1fv"),
        glVertexAttrib2f: load(c"glVertexAttrib2f"),
        glVertexAttrib2fv: load(c"glVertexAttrib2fv"),
        glVertexAttrib3f: load(c"glVertexAttrib3f"),
        glVertexAttrib3fv: load(c"glVertexAttrib3fv"),
        glVertexAttrib4f: load(c"glVertexAttrib4f"),
        glVertexAttrib4fv: load(c"glVertexAttrib4fv"),
        glVertexAttribDivisor: load(c"glVertexAttribDivisor"),
        glVertexAttribI4i: load(c"glVertexAttribI4i"),
        glVertexAttribI4ui: load(c"glVertexAttribI4ui"),
        glVertexAttribIPointer: load(c"glVertexAttribIPointer"),
        glVertexAttribPointer: load(c"glVertexAttribPointer"),
        glViewport: load(c"glViewport"),
        });
        if fns.glGenFramebuffers.is_some() || fns.glGenFramebuffersEXT.is_some() {
            //no error message
            None
        } else {
            Some("Missing framebuffer_object extension.".into())
        }
    }

    /// `void glActiveTexture(int texture)`
    pub fn glActiveTexture(texture: i32) {
        unsafe {
            gl!(glActiveTexture)(texture);
        }
    }

    /// `void glBindTexture(int target, int texture)`
    pub fn glBindTexture(target: i32, texture: i32) {
        unsafe {
            gl!(glBindTexture)(target, texture);
        }
    }

    /// `void glBlendFunc(int sfactor, int dfactor)`
    pub fn glBlendFunc(sfactor: i32, dfactor: i32) {
        unsafe {
            gl!(glBlendFunc)(sfactor, dfactor);
        }
    }

    /// `void glClear(int mask)`
    pub fn glClear(mask: i32) {
        unsafe {
            gl!(glClear)(mask);
        }
    }

    /// `void glClearColor(float red, float green, float blue, float alpha)`
    pub fn glClearColor(red: f32, green: f32, blue: f32, alpha: f32) {
        unsafe {
            gl!(glClearColor)(red, green, blue, alpha);
        }
    }

    /// `void glClearDepthf(float depth)`
    pub fn glClearDepthf(depth: f32) {
        unsafe {
            gl!(glClearDepthf)(depth);
        }
    }

    /// `void glClearStencil(int s)`
    pub fn glClearStencil(s: i32) {
        unsafe {
            gl!(glClearStencil)(s);
        }
    }

    /// `void glColorMask(boolean red, boolean green, boolean blue, boolean alpha)`
    pub fn glColorMask(red: bool, green: bool, blue: bool, alpha: bool) {
        unsafe {
            gl!(glColorMask)(red as u8, green as u8, blue as u8, alpha as u8);
        }
    }

    /// `void glCompressedTexImage2D(int target, int level, int internalformat, int width, int height, int border, int imageSize, Buffer data)`
    pub fn glCompressedTexImage2D(target: i32, level: i32, internalformat: i32, width: i32, height: i32, border: i32, imageSize: i32, data: Option<&dyn Buffer>) {
        unsafe {
            gl!(glCompressedTexImage2D)(target, level, internalformat, width, height, border, imageSize, buf_addr(data));
        }
    }

    /// `void glCompressedTexSubImage2D(int target, int level, int xoffset, int yoffset, int width, int height, int format, int imageSize, Buffer data)`
    pub fn glCompressedTexSubImage2D(target: i32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: i32, imageSize: i32, data: Option<&dyn Buffer>) {
        unsafe {
            gl!(glCompressedTexSubImage2D)(target, level, xoffset, yoffset, width, height, format, imageSize, buf_addr(data));
        }
    }

    /// `void glCopyTexImage2D(int target, int level, int internalformat, int x, int y, int width, int height, int border)`
    pub fn glCopyTexImage2D(target: i32, level: i32, internalformat: i32, x: i32, y: i32, width: i32, height: i32, border: i32) {
        unsafe {
            gl!(glCopyTexImage2D)(target, level, internalformat, x, y, width, height, border);
        }
    }

    /// `void glCopyTexSubImage2D(int target, int level, int xoffset, int yoffset, int x, int y, int width, int height)`
    pub fn glCopyTexSubImage2D(target: i32, level: i32, xoffset: i32, yoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        unsafe {
            gl!(glCopyTexSubImage2D)(target, level, xoffset, yoffset, x, y, width, height);
        }
    }

    /// `void glCullFace(int mode)`
    pub fn glCullFace(mode: i32) {
        unsafe {
            gl!(glCullFace)(mode);
        }
    }

    /// `void glDeleteTexture(int texture)`
    pub fn glDeleteTexture(texture: i32) {
        unsafe {
            let b: u32 = texture as u32;
            gl!(glDeleteTextures)(1, &b);
        }
    }

    /// `void glDepthFunc(int func)`
    pub fn glDepthFunc(func: i32) {
        unsafe {
            gl!(glDepthFunc)(func);
        }
    }

    /// `void glDepthMask(boolean flag)`
    pub fn glDepthMask(flag: bool) {
        unsafe {
            gl!(glDepthMask)(flag as u8);
        }
    }

    /// `void glDepthRangef(float zNear, float zFar)`
    pub fn glDepthRangef(zNear: f32, zFar: f32) {
        unsafe {
            gl!(glDepthRangef)(zNear, zFar);
        }
    }

    /// `void glDisable(int cap)`
    pub fn glDisable(cap: i32) {
        unsafe {
            gl!(glDisable)(cap);
        }
    }

    /// `void glDrawArrays(int mode, int first, int count)`
    pub fn glDrawArrays(mode: i32, first: i32, count: i32) {
        unsafe {
            gl!(glDrawArrays)(mode, first, count);
        }
    }

    /// `void glDrawElements(int mode, int count, int type, Buffer indices)`
    pub fn glDrawElements(mode: i32, count: i32, type_: i32, indices: Option<&dyn Buffer>) {
        unsafe {
            gl!(glDrawElements)(mode, count, type_, buf_addr(indices));
        }
    }

    /// `void glEnable(int cap)`
    pub fn glEnable(cap: i32) {
        unsafe {
            gl!(glEnable)(cap);
        }
    }

    /// `void glFinish()`
    pub fn glFinish() {
        unsafe {
            gl!(glFinish)();
        }
    }

    /// `void glFlush()`
    pub fn glFlush() {
        unsafe {
            gl!(glFlush)();
        }
    }

    /// `void glFrontFace(int mode)`
    pub fn glFrontFace(mode: i32) {
        unsafe {
            gl!(glFrontFace)(mode);
        }
    }

    /// `int glGenTexture()`
    pub fn glGenTexture() -> i32 {
        unsafe {
            let mut result: u32 = 0;
            gl!(glGenTextures)(1, &mut result);
            result as i32
        }
    }

    /// `int glGetError()`
    pub fn glGetError() -> i32 {
        unsafe {
            gl!(glGetError)()
        }
    }

    /// `void glGetIntegerv(int pname, IntBuffer params)`
    pub fn glGetIntegerv(pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetIntegerv)(pname, buf_addr(Some(params)));
        }
    }

    /// `String glGetString(int name)`
    pub fn glGetString(name: i32) -> Option<String> {
        unsafe {
            jstring(gl!(glGetString)(name))
        }
    }

    /// `void glHint(int target, int mode)`
    pub fn glHint(target: i32, mode: i32) {
        unsafe {
            gl!(glHint)(target, mode);
        }
    }

    /// `void glLineWidth(float width)`
    pub fn glLineWidth(width: f32) {
        unsafe {
            gl!(glLineWidth)(width);
        }
    }

    /// `void glPixelStorei(int pname, int param)`
    pub fn glPixelStorei(pname: i32, param: i32) {
        unsafe {
            gl!(glPixelStorei)(pname, param);
        }
    }

    /// `void glPolygonOffset(float factor, float units)`
    pub fn glPolygonOffset(factor: f32, units: f32) {
        unsafe {
            gl!(glPolygonOffset)(factor, units);
        }
    }

    /// `void glReadPixels(int x, int y, int width, int height, int format, int type, Buffer pixels)`
    pub fn glReadPixels(x: i32, y: i32, width: i32, height: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {
        unsafe {
            gl!(glReadPixels)(x, y, width, height, format, type_, buf_addr(pixels));
        }
    }

    /// `void glScissor(int x, int y, int width, int height)`
    pub fn glScissor(x: i32, y: i32, width: i32, height: i32) {
        unsafe {
            gl!(glScissor)(x, y, width, height);
        }
    }

    /// `void glStencilFunc(int func, int ref, int mask)`
    pub fn glStencilFunc(func: i32, ref_: i32, mask: i32) {
        unsafe {
            gl!(glStencilFunc)(func, ref_, mask);
        }
    }

    /// `void glStencilMask(int mask)`
    pub fn glStencilMask(mask: i32) {
        unsafe {
            gl!(glStencilMask)(mask);
        }
    }

    /// `void glStencilOp(int fail, int zfail, int zpass)`
    pub fn glStencilOp(fail: i32, zfail: i32, zpass: i32) {
        unsafe {
            gl!(glStencilOp)(fail, zfail, zpass);
        }
    }

    /// `void glTexImage2D(int target, int level, int internalformat, int width, int height, int border, int format, int type, Buffer pixels)`
    pub fn glTexImage2D(target: i32, level: i32, internalformat: i32, width: i32, height: i32, border: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {
        unsafe {
            gl!(glTexImage2D)(target, level, internalformat, width, height, border, format, type_, buf_addr(pixels));
        }
    }

    /// `void glTexParameterf(int target, int pname, float param)`
    pub fn glTexParameterf(target: i32, pname: i32, param: f32) {
        unsafe {
            gl!(glTexParameterf)(target, pname, param);
        }
    }

    /// `void glTexSubImage2D(int target, int level, int xoffset, int yoffset, int width, int height, int format, int type, Buffer pixels)`
    pub fn glTexSubImage2D(target: i32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {
        unsafe {
            gl!(glTexSubImage2D)(target, level, xoffset, yoffset, width, height, format, type_, buf_addr(pixels));
        }
    }

    /// `void glViewport(int x, int y, int width, int height)`
    pub fn glViewport(x: i32, y: i32, width: i32, height: i32) {
        unsafe {
            gl!(glViewport)(x, y, width, height);
        }
    }

    /// `void glAttachShader(int program, int shader)`
    pub fn glAttachShader(program: i32, shader: i32) {
        unsafe {
            gl!(glAttachShader)(program, shader);
        }
    }

    /// `void glBindAttribLocation(int program, int index, String name)`
    pub fn glBindAttribLocation(program: i32, index: i32, name: &str) {
        unsafe {
            gl!(glBindAttribLocation)(program, index, cstr(name).as_ptr());
        }
    }

    /// `void glBindBuffer(int target, int buffer)`
    pub fn glBindBuffer(target: i32, buffer: i32) {
        unsafe {
            gl!(glBindBuffer)(target, buffer);
        }
    }

    /// `void glBindFramebuffer(int target, int framebuffer)`
    pub fn glBindFramebuffer(target: i32, framebuffer: i32) {
        unsafe {
            match fns().glBindFramebuffer {
                Some(f) => f(target, framebuffer),
                None => gl!(glBindFramebufferEXT)(target, framebuffer),
            }
        }
    }

    /// `void glBindRenderbuffer(int target, int renderbuffer)`
    pub fn glBindRenderbuffer(target: i32, renderbuffer: i32) {
        unsafe {
            match fns().glBindRenderbuffer {
                Some(f) => f(target, renderbuffer),
                None => gl!(glBindRenderbufferEXT)(target, renderbuffer),
            }
        }
    }

    /// `void glBlendColor(float red, float green, float blue, float alpha)`
    pub fn glBlendColor(red: f32, green: f32, blue: f32, alpha: f32) {
        unsafe {
            gl!(glBlendColor)(red, green, blue, alpha);
        }
    }

    /// `void glBlendEquation(int mode)`
    pub fn glBlendEquation(mode: i32) {
        unsafe {
            gl!(glBlendEquation)(mode);
        }
    }

    /// `void glBlendEquationSeparate(int modeRGB, int modeAlpha)`
    pub fn glBlendEquationSeparate(modeRGB: i32, modeAlpha: i32) {
        unsafe {
            gl!(glBlendEquationSeparate)(modeRGB, modeAlpha);
        }
    }

    /// `void glBlendFuncSeparate(int srcRGB, int dstRGB, int srcAlpha, int dstAlpha)`
    pub fn glBlendFuncSeparate(srcRGB: i32, dstRGB: i32, srcAlpha: i32, dstAlpha: i32) {
        unsafe {
            gl!(glBlendFuncSeparate)(srcRGB, dstRGB, srcAlpha, dstAlpha);
        }
    }

    /// `void glBufferData(int target, int size, Buffer data, int usage)`
    pub fn glBufferData(target: i32, size: i32, data: Option<&dyn Buffer>, usage: i32) {
        unsafe {
            gl!(glBufferData)(target, size as isize, buf_addr(data), usage);
        }
    }

    /// `void glBufferSubData(int target, int offset, int size, Buffer data)`
    pub fn glBufferSubData(target: i32, offset: i32, size: i32, data: Option<&dyn Buffer>) {
        unsafe {
            gl!(glBufferSubData)(target, offset as isize, size as isize, buf_addr(data));
        }
    }

    /// `int glCheckFramebufferStatus(int target)`
    pub fn glCheckFramebufferStatus(target: i32) -> i32 {
        unsafe {
            match fns().glCheckFramebufferStatus {
                Some(f) => f(target),
                None => gl!(glCheckFramebufferStatusEXT)(target),
            }
        }
    }

    /// `void glCompileShader(int shader)`
    pub fn glCompileShader(shader: i32) {
        unsafe {
            gl!(glCompileShader)(shader);
        }
    }

    /// `int glCreateProgram()`
    pub fn glCreateProgram() -> i32 {
        unsafe {
            gl!(glCreateProgram)()
        }
    }

    /// `int glCreateShader(int type)`
    pub fn glCreateShader(type_: i32) -> i32 {
        unsafe {
            gl!(glCreateShader)(type_)
        }
    }

    /// `void glDeleteBuffer(int buffer)`
    pub fn glDeleteBuffer(buffer: i32) {
        unsafe {
            let b: u32 = buffer as u32;
            gl!(glDeleteBuffers)(1, &b);
        }
    }

    /// `void glDeleteFramebuffer(int framebuffer)`
    pub fn glDeleteFramebuffer(framebuffer: i32) {
        unsafe {
            let b: u32 = framebuffer as u32;
            match fns().glDeleteFramebuffers {
                Some(f) => f(1, &b),
                None => gl!(glDeleteFramebuffersEXT)(1, &b),
            }
        }
    }

    /// `void glDeleteProgram(int program)`
    pub fn glDeleteProgram(program: i32) {
        unsafe {
            gl!(glDeleteProgram)(program);
        }
    }

    /// `void glDeleteRenderbuffer(int renderbuffer)`
    pub fn glDeleteRenderbuffer(renderbuffer: i32) {
        unsafe {
            let b: u32 = renderbuffer as u32;
            match fns().glDeleteRenderbuffers {
                Some(f) => f(1, &b),
                None => gl!(glDeleteRenderbuffersEXT)(1, &b),
            }
        }
    }

    /// `void glDeleteShader(int shader)`
    pub fn glDeleteShader(shader: i32) {
        unsafe {
            gl!(glDeleteShader)(shader);
        }
    }

    /// `void glDetachShader(int program, int shader)`
    pub fn glDetachShader(program: i32, shader: i32) {
        unsafe {
            gl!(glDetachShader)(program, shader);
        }
    }

    /// `void glDisableVertexAttribArray(int index)`
    pub fn glDisableVertexAttribArray(index: i32) {
        unsafe {
            gl!(glDisableVertexAttribArray)(index);
        }
    }

    /// `void glDrawElements(int mode, int count, int type, int indices)`
    pub fn glDrawElements_offset(mode: i32, count: i32, type_: i32, indices: i32) {
        unsafe {
            gl!(glDrawElements)(mode, count, type_, indices as isize as *mut c_void);
        }
    }

    /// `void glEnableVertexAttribArray(int index)`
    pub fn glEnableVertexAttribArray(index: i32) {
        unsafe {
            gl!(glEnableVertexAttribArray)(index);
        }
    }

    /// `void glFramebufferRenderbuffer(int target, int attachment, int renderbuffertarget, int renderbuffer)`
    pub fn glFramebufferRenderbuffer(target: i32, attachment: i32, renderbuffertarget: i32, renderbuffer: i32) {
        unsafe {
            match fns().glFramebufferRenderbuffer {
                Some(f) => f(target, attachment, renderbuffertarget, renderbuffer),
                None => gl!(glFramebufferRenderbufferEXT)(target, attachment, renderbuffertarget, renderbuffer),
            }
        }
    }

    /// `void glFramebufferTexture2D(int target, int attachment, int textarget, int texture, int level)`
    pub fn glFramebufferTexture2D(target: i32, attachment: i32, textarget: i32, texture: i32, level: i32) {
        unsafe {
            match fns().glFramebufferTexture2D {
                Some(f) => f(target, attachment, textarget, texture, level),
                None => gl!(glFramebufferTexture2DEXT)(target, attachment, textarget, texture, level),
            }
        }
    }

    /// `int glGenBuffer()`
    pub fn glGenBuffer() -> i32 {
        unsafe {
            let mut result: u32 = 0;
            gl!(glGenBuffers)(1, &mut result);
            result as i32
        }
    }

    /// `void glGenerateMipmap(int target)`
    pub fn glGenerateMipmap(target: i32) {
        unsafe {
            match fns().glGenerateMipmap {
                Some(f) => f(target),
                None => gl!(glGenerateMipmapEXT)(target),
            }
        }
    }

    /// `int glGenFramebuffer()`
    pub fn glGenFramebuffer() -> i32 {
        unsafe {
            let mut result: u32 = 0;
            match fns().glGenFramebuffers {
                Some(f) => f(1, &mut result),
                None => gl!(glGenFramebuffersEXT)(1, &mut result),
            }
            result as i32
        }
    }

    /// `int glGenRenderbuffer()`
    pub fn glGenRenderbuffer() -> i32 {
        unsafe {
            let mut result: u32 = 0;
            match fns().glGenRenderbuffers {
                Some(f) => f(1, &mut result),
                None => gl!(glGenRenderbuffersEXT)(1, &mut result),
            }
            result as i32
        }
    }

    /// `String glGetActiveAttrib(int program, int index, Object size, Object type)`
    pub fn glGetActiveAttrib(program: i32, index: i32, size: Option<&dyn Buffer>, type_: Option<&dyn Buffer>) -> Option<String> {
        unsafe {
            let mut cname = [0u8; 2048];
            let size_ptr = buf_ptr(size);
            let type_ptr = buf_ptr(type_);
            gl!(glGetActiveAttrib)(program, index, 2048, std::ptr::null_mut(), size_ptr.cast(), type_ptr.cast(), cname.as_mut_ptr().cast());
            jstring(cname.as_ptr())
        }
    }

    /// `String glGetActiveUniform(int program, int index, Object size, Object type)`
    pub fn glGetActiveUniform(program: i32, index: i32, size: Option<&dyn Buffer>, type_: Option<&dyn Buffer>) -> Option<String> {
        unsafe {
            let mut cname = [0u8; 2048];
            let size_ptr = buf_ptr(size);
            let type_ptr = buf_ptr(type_);
            gl!(glGetActiveUniform)(program, index, 2048, std::ptr::null_mut(), size_ptr.cast(), type_ptr.cast(), cname.as_mut_ptr().cast());
            jstring(cname.as_ptr())
        }
    }

    /// `int glGetAttribLocation(int program, String name)`
    pub fn glGetAttribLocation(program: i32, name: &str) -> i32 {
        unsafe {
            gl!(glGetAttribLocation)(program, cstr(name).as_ptr())
        }
    }

    /// `void glGetBooleanv(int pname, Buffer params)`
    pub fn glGetBooleanv(pname: i32, params: Option<&dyn Buffer>) {
        unsafe {
            gl!(glGetBooleanv)(pname, buf_addr(params));
        }
    }

    /// `void glGetBufferParameteriv(int target, int pname, IntBuffer params)`
    pub fn glGetBufferParameteriv(target: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetBufferParameteriv)(target, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetFloatv(int pname, FloatBuffer params)`
    pub fn glGetFloatv(pname: i32, params: &FloatBuffer) {
        unsafe {
            gl!(glGetFloatv)(pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetFramebufferAttachmentParameteriv(int target, int attachment, int pname, IntBuffer params)`
    pub fn glGetFramebufferAttachmentParameteriv(target: i32, attachment: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            match fns().glGetFramebufferAttachmentParameteriv {
                Some(f) => f(target, attachment, pname, buf_addr(Some(params))),
                None => gl!(glGetFramebufferAttachmentParameterivEXT)(target, attachment, pname, buf_addr(Some(params))),
            }
        }
    }

    /// `void glGetProgramiv(int program, int pname, IntBuffer params)`
    pub fn glGetProgramiv(program: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetProgramiv)(program, pname, buf_addr(Some(params)));
        }
    }

    /// `String glGetProgramInfoLog(int program)`
    pub fn glGetProgramInfoLog(program: i32) -> Option<String> {
        unsafe {
            let mut info = vec![0u8; 1024 * 10]; // FIXME 10k limit should suffice
            let mut length: i32 = 0;
            gl!(glGetProgramInfoLog)(program, 1024 * 10, &mut length, info.as_mut_ptr().cast());
            jstring(info.as_ptr())
        }
    }

    /// `void glGetRenderbufferParameteriv(int target, int pname, IntBuffer params)`
    pub fn glGetRenderbufferParameteriv(target: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            match fns().glGetRenderbufferParameteriv {
                Some(f) => f(target, pname, buf_addr(Some(params))),
                None => gl!(glGetRenderbufferParameterivEXT)(target, pname, buf_addr(Some(params))),
            }
        }
    }

    /// `void glGetShaderiv(int shader, int pname, IntBuffer params)`
    pub fn glGetShaderiv(shader: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetShaderiv)(shader, pname, buf_addr(Some(params)));
        }
    }

    /// `String glGetShaderInfoLog(int shader)`
    pub fn glGetShaderInfoLog(shader: i32) -> Option<String> {
        unsafe {
            let mut info = vec![0u8; 1024 * 10]; // FIXME 10k limit should suffice
            let mut length: i32 = 0;
            gl!(glGetShaderInfoLog)(shader, 1024 * 10, &mut length, info.as_mut_ptr().cast());
            jstring(info.as_ptr())
        }
    }

    /// `void glGetShaderPrecisionFormat(int shadertype, int precisiontype, IntBuffer range, IntBuffer precision)`
    pub fn glGetShaderPrecisionFormat(shadertype: i32, precisiontype: i32, range: &IntBuffer, precision: &IntBuffer) {
        unsafe {
            gl!(glGetShaderPrecisionFormat)(shadertype, precisiontype, buf_addr(Some(range)), buf_addr(Some(precision)));
        }
    }

    /// `void glGetTexParameterfv(int target, int pname, FloatBuffer params)`
    pub fn glGetTexParameterfv(target: i32, pname: i32, params: &FloatBuffer) {
        unsafe {
            gl!(glGetTexParameterfv)(target, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetTexParameteriv(int target, int pname, IntBuffer params)`
    pub fn glGetTexParameteriv(target: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetTexParameteriv)(target, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetUniformfv(int program, int location, FloatBuffer params)`
    pub fn glGetUniformfv(program: i32, location: i32, params: &FloatBuffer) {
        unsafe {
            gl!(glGetUniformfv)(program, location, buf_addr(Some(params)));
        }
    }

    /// `void glGetUniformiv(int program, int location, IntBuffer params)`
    pub fn glGetUniformiv(program: i32, location: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetUniformiv)(program, location, buf_addr(Some(params)));
        }
    }

    /// `int glGetUniformLocation(int program, String name)`
    pub fn glGetUniformLocation(program: i32, name: &str) -> i32 {
        unsafe {
            gl!(glGetUniformLocation)(program, cstr(name).as_ptr())
        }
    }

    /// `void glGetVertexAttribfv(int index, int pname, FloatBuffer params)`
    pub fn glGetVertexAttribfv(index: i32, pname: i32, params: &FloatBuffer) {
        unsafe {
            gl!(glGetVertexAttribfv)(index, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetVertexAttribiv(int index, int pname, IntBuffer params)`
    pub fn glGetVertexAttribiv(index: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetVertexAttribiv)(index, pname, buf_addr(Some(params)));
        }
    }

    /// `boolean glIsBuffer(int buffer)`
    pub fn glIsBuffer(buffer: i32) -> bool {
        unsafe {
            gl!(glIsBuffer)(buffer) != 0
        }
    }

    /// `boolean glIsEnabled(int cap)`
    pub fn glIsEnabled(cap: i32) -> bool {
        unsafe {
            gl!(glIsEnabled)(cap) != 0
        }
    }

    /// `boolean glIsFramebuffer(int framebuffer)`
    pub fn glIsFramebuffer(framebuffer: i32) -> bool {
        unsafe {
            (match fns().glIsFramebuffer {
                Some(f) => f(framebuffer),
                None => gl!(glIsFramebufferEXT)(framebuffer),
            }) != 0
        }
    }

    /// `boolean glIsProgram(int program)`
    pub fn glIsProgram(program: i32) -> bool {
        unsafe {
            gl!(glIsProgram)(program) != 0
        }
    }

    /// `boolean glIsRenderbuffer(int renderbuffer)`
    pub fn glIsRenderbuffer(renderbuffer: i32) -> bool {
        unsafe {
            (match fns().glIsRenderbuffer {
                Some(f) => f(renderbuffer),
                None => gl!(glIsRenderbufferEXT)(renderbuffer),
            }) != 0
        }
    }

    /// `boolean glIsShader(int shader)`
    pub fn glIsShader(shader: i32) -> bool {
        unsafe {
            gl!(glIsShader)(shader) != 0
        }
    }

    /// `boolean glIsTexture(int texture)`
    pub fn glIsTexture(texture: i32) -> bool {
        unsafe {
            gl!(glIsTexture)(texture) != 0
        }
    }

    /// `void glLinkProgram(int program)`
    pub fn glLinkProgram(program: i32) {
        unsafe {
            gl!(glLinkProgram)(program);
        }
    }

    /// `void glReleaseShaderCompiler()`
    pub fn glReleaseShaderCompiler() {
        unsafe {
            gl!(glReleaseShaderCompiler)();
        }
    }

    /// `void glRenderbufferStorage(int target, int internalformat, int width, int height)`
    pub fn glRenderbufferStorage(target: i32, internalformat: i32, width: i32, height: i32) {
        unsafe {
            match fns().glRenderbufferStorage {
                Some(f) => f(target, internalformat, width, height),
                None => gl!(glRenderbufferStorageEXT)(target, internalformat, width, height),
            }
        }
    }

    /// `void glSampleCoverage(float value, boolean invert)`
    pub fn glSampleCoverage(value: f32, invert: bool) {
        unsafe {
            gl!(glSampleCoverage)(value, invert as u8);
        }
    }

    /// `void glShaderSource(int shader, String string)`
    pub fn glShaderSource(shader: i32, string: &str) {
        unsafe {
            let s = cstr(string);
            let p: *const c_char = s.as_ptr();
            gl!(glShaderSource)(shader, 1, &p, std::ptr::null());
        }
    }

    /// `void glStencilFuncSeparate(int face, int func, int ref, int mask)`
    pub fn glStencilFuncSeparate(face: i32, func: i32, ref_: i32, mask: i32) {
        unsafe {
            gl!(glStencilFuncSeparate)(face, func, ref_, mask);
        }
    }

    /// `void glStencilMaskSeparate(int face, int mask)`
    pub fn glStencilMaskSeparate(face: i32, mask: i32) {
        unsafe {
            gl!(glStencilMaskSeparate)(face, mask);
        }
    }

    /// `void glStencilOpSeparate(int face, int fail, int zfail, int zpass)`
    pub fn glStencilOpSeparate(face: i32, fail: i32, zfail: i32, zpass: i32) {
        unsafe {
            gl!(glStencilOpSeparate)(face, fail, zfail, zpass);
        }
    }

    /// `void glTexParameterfv(int target, int pname, FloatBuffer params)`
    pub fn glTexParameterfv(target: i32, pname: i32, params: &FloatBuffer) {
        unsafe {
            gl!(glTexParameterfv)(target, pname, buf_addr(Some(params)));
        }
    }

    /// `void glTexParameteri(int target, int pname, int param)`
    pub fn glTexParameteri(target: i32, pname: i32, param: i32) {
        unsafe {
            gl!(glTexParameteri)(target, pname, param);
        }
    }

    /// `void glTexParameteriv(int target, int pname, IntBuffer params)`
    pub fn glTexParameteriv(target: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glTexParameteriv)(target, pname, buf_addr(Some(params)));
        }
    }

    /// `void glUniform1f(int location, float x)`
    pub fn glUniform1f(location: i32, x: f32) {
        unsafe {
            gl!(glUniform1f)(location, x);
        }
    }

    /// `void glUniform1fv(int location, int count, FloatBuffer v)`
    pub fn glUniform1fv(location: i32, count: i32, v: &FloatBuffer) {
        unsafe {
            gl!(glUniform1fv)(location, count, buf_addr(Some(v)));
        }
    }

    /// `void glUniform1fv(int location, int count, float[] v, int offset)`
    pub fn glUniform1fv_array(location: i32, count: i32, v: &[f32], offset: i32) {
        unsafe {
            gl!(glUniform1fv)(location, count, v[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniform1i(int location, int x)`
    pub fn glUniform1i(location: i32, x: i32) {
        unsafe {
            gl!(glUniform1i)(location, x);
        }
    }

    /// `void glUniform1iv(int location, int count, IntBuffer v)`
    pub fn glUniform1iv(location: i32, count: i32, v: &IntBuffer) {
        unsafe {
            gl!(glUniform1iv)(location, count, buf_addr(Some(v)));
        }
    }

    /// `void glUniform1iv(int location, int count, int[] v, int offset)`
    pub fn glUniform1iv_array(location: i32, count: i32, v: &[i32], offset: i32) {
        unsafe {
            gl!(glUniform1iv)(location, count, v[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniform2f(int location, float x, float y)`
    pub fn glUniform2f(location: i32, x: f32, y: f32) {
        unsafe {
            gl!(glUniform2f)(location, x, y);
        }
    }

    /// `void glUniform2fv(int location, int count, FloatBuffer v)`
    pub fn glUniform2fv(location: i32, count: i32, v: &FloatBuffer) {
        unsafe {
            gl!(glUniform2fv)(location, count, buf_addr(Some(v)));
        }
    }

    /// `void glUniform2fv(int location, int count, float[] v, int offset)`
    pub fn glUniform2fv_array(location: i32, count: i32, v: &[f32], offset: i32) {
        unsafe {
            gl!(glUniform2fv)(location, count, v[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniform2i(int location, int x, int y)`
    pub fn glUniform2i(location: i32, x: i32, y: i32) {
        unsafe {
            gl!(glUniform2i)(location, x, y);
        }
    }

    /// `void glUniform2iv(int location, int count, IntBuffer v)`
    pub fn glUniform2iv(location: i32, count: i32, v: &IntBuffer) {
        unsafe {
            gl!(glUniform2iv)(location, count, buf_addr(Some(v)));
        }
    }

    /// `void glUniform2iv(int location, int count, int[] v, int offset)`
    pub fn glUniform2iv_array(location: i32, count: i32, v: &[i32], offset: i32) {
        unsafe {
            gl!(glUniform2iv)(location, count, v[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniform3f(int location, float x, float y, float z)`
    pub fn glUniform3f(location: i32, x: f32, y: f32, z: f32) {
        unsafe {
            gl!(glUniform3f)(location, x, y, z);
        }
    }

    /// `void glUniform3fv(int location, int count, FloatBuffer v)`
    pub fn glUniform3fv(location: i32, count: i32, v: &FloatBuffer) {
        unsafe {
            gl!(glUniform3fv)(location, count, buf_addr(Some(v)));
        }
    }

    /// `void glUniform3fv(int location, int count, float[] v, int offset)`
    pub fn glUniform3fv_array(location: i32, count: i32, v: &[f32], offset: i32) {
        unsafe {
            gl!(glUniform3fv)(location, count, v[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniform3i(int location, int x, int y, int z)`
    pub fn glUniform3i(location: i32, x: i32, y: i32, z: i32) {
        unsafe {
            gl!(glUniform3i)(location, x, y, z);
        }
    }

    /// `void glUniform3iv(int location, int count, IntBuffer v)`
    pub fn glUniform3iv(location: i32, count: i32, v: &IntBuffer) {
        unsafe {
            gl!(glUniform3iv)(location, count, buf_addr(Some(v)));
        }
    }

    /// `void glUniform3iv(int location, int count, int[] v, int offset)`
    pub fn glUniform3iv_array(location: i32, count: i32, v: &[i32], offset: i32) {
        unsafe {
            gl!(glUniform3iv)(location, count, v[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniform4f(int location, float x, float y, float z, float w)`
    pub fn glUniform4f(location: i32, x: f32, y: f32, z: f32, w: f32) {
        unsafe {
            gl!(glUniform4f)(location, x, y, z, w);
        }
    }

    /// `void glUniform4fv(int location, int count, FloatBuffer v)`
    pub fn glUniform4fv(location: i32, count: i32, v: &FloatBuffer) {
        unsafe {
            gl!(glUniform4fv)(location, count, buf_addr(Some(v)));
        }
    }

    /// `void glUniform4fv(int location, int count, float[] v, int offset)`
    pub fn glUniform4fv_array(location: i32, count: i32, v: &[f32], offset: i32) {
        unsafe {
            gl!(glUniform4fv)(location, count, v[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniform4i(int location, int x, int y, int z, int w)`
    pub fn glUniform4i(location: i32, x: i32, y: i32, z: i32, w: i32) {
        unsafe {
            gl!(glUniform4i)(location, x, y, z, w);
        }
    }

    /// `void glUniform4iv(int location, int count, IntBuffer v)`
    pub fn glUniform4iv(location: i32, count: i32, v: &IntBuffer) {
        unsafe {
            gl!(glUniform4iv)(location, count, buf_addr(Some(v)));
        }
    }

    /// `void glUniform4iv(int location, int count, int[] v, int offset)`
    pub fn glUniform4iv_array(location: i32, count: i32, v: &[i32], offset: i32) {
        unsafe {
            gl!(glUniform4iv)(location, count, v[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniformMatrix2fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix2fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix2fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glUniformMatrix2fv(int location, int count, boolean transpose, float[] value, int offset)`
    pub fn glUniformMatrix2fv_array(location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {
        unsafe {
            gl!(glUniformMatrix2fv)(location, count, transpose as u8, value[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniformMatrix3fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix3fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix3fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glUniformMatrix3fv(int location, int count, boolean transpose, float[] value, int offset)`
    pub fn glUniformMatrix3fv_array(location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {
        unsafe {
            gl!(glUniformMatrix3fv)(location, count, transpose as u8, value[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUniformMatrix4fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix4fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix4fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glUniformMatrix4fv(int location, int count, boolean transpose, float[] value, int offset)`
    pub fn glUniformMatrix4fv_array(location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {
        unsafe {
            gl!(glUniformMatrix4fv)(location, count, transpose as u8, value[offset as usize..].as_ptr() as *mut c_void);
        }
    }

    /// `void glUseProgram(int program)`
    pub fn glUseProgram(program: i32) {
        unsafe {
            gl!(glUseProgram)(program);
        }
    }

    /// `void glValidateProgram(int program)`
    pub fn glValidateProgram(program: i32) {
        unsafe {
            gl!(glValidateProgram)(program);
        }
    }

    /// `void glVertexAttrib1f(int indx, float x)`
    pub fn glVertexAttrib1f(indx: i32, x: f32) {
        unsafe {
            gl!(glVertexAttrib1f)(indx, x);
        }
    }

    /// `void glVertexAttrib1fv(int indx, FloatBuffer values)`
    pub fn glVertexAttrib1fv(indx: i32, values: &FloatBuffer) {
        unsafe {
            gl!(glVertexAttrib1fv)(indx, buf_addr(Some(values)));
        }
    }

    /// `void glVertexAttrib2f(int indx, float x, float y)`
    pub fn glVertexAttrib2f(indx: i32, x: f32, y: f32) {
        unsafe {
            gl!(glVertexAttrib2f)(indx, x, y);
        }
    }

    /// `void glVertexAttrib2fv(int indx, FloatBuffer values)`
    pub fn glVertexAttrib2fv(indx: i32, values: &FloatBuffer) {
        unsafe {
            gl!(glVertexAttrib2fv)(indx, buf_addr(Some(values)));
        }
    }

    /// `void glVertexAttrib3f(int indx, float x, float y, float z)`
    pub fn glVertexAttrib3f(indx: i32, x: f32, y: f32, z: f32) {
        unsafe {
            gl!(glVertexAttrib3f)(indx, x, y, z);
        }
    }

    /// `void glVertexAttrib3fv(int indx, FloatBuffer values)`
    pub fn glVertexAttrib3fv(indx: i32, values: &FloatBuffer) {
        unsafe {
            gl!(glVertexAttrib3fv)(indx, buf_addr(Some(values)));
        }
    }

    /// `void glVertexAttrib4f(int indx, float x, float y, float z, float w)`
    pub fn glVertexAttrib4f(indx: i32, x: f32, y: f32, z: f32, w: f32) {
        unsafe {
            gl!(glVertexAttrib4f)(indx, x, y, z, w);
        }
    }

    /// `void glVertexAttrib4fv(int indx, FloatBuffer values)`
    pub fn glVertexAttrib4fv(indx: i32, values: &FloatBuffer) {
        unsafe {
            gl!(glVertexAttrib4fv)(indx, buf_addr(Some(values)));
        }
    }

    /// `void glVertexAttribPointer(int indx, int size, int type, boolean normalized, int stride, Object ptr)`
    pub fn glVertexAttribPointer(indx: i32, size: i32, type_: i32, normalized: bool, stride: i32, ptr: Option<&dyn Buffer>) {
        unsafe {
            let data_ptr = buf_ptr(ptr);
            gl!(glVertexAttribPointer)(indx, size, type_, normalized as u8, stride, data_ptr);
        }
    }

    /// `void glVertexAttribPointer(int indx, int size, int type, boolean normalized, int stride, int ptr)`
    pub fn glVertexAttribPointer_offset(indx: i32, size: i32, type_: i32, normalized: bool, stride: i32, ptr: i32) {
        unsafe {
            gl!(glVertexAttribPointer)(indx, size, type_, normalized as u8, stride, ptr as isize as *mut c_void);
        }
    }

    /// `void glReadBuffer(int mode)`
    pub fn glReadBuffer(mode: i32) {
        unsafe {
            gl!(glReadBuffer)(mode);
        }
    }

    /// `void glDrawRangeElements(int mode, int start, int end, int count, int type, int offset)`
    pub fn glDrawRangeElements_offset(mode: i32, start: i32, end: i32, count: i32, type_: i32, offset: i32) {
        unsafe {
            gl!(glDrawRangeElements)(mode, start, end, count, type_, offset as isize as *mut c_void);
        }
    }

    /// `void glDrawRangeElements(int mode, int start, int end, int count, int type, Buffer indices)`
    pub fn glDrawRangeElements(mode: i32, start: i32, end: i32, count: i32, type_: i32, indices: Option<&dyn Buffer>) {
        unsafe {
            gl!(glDrawRangeElements)(mode, start, end, count, type_, buf_addr(indices));
        }
    }

    /// `void glTexImage3D(int target, int level, int internalformat, int width, int height, int depth, int border, int format, int type, int offset)`
    pub fn glTexImage3D_offset(target: i32, level: i32, internalformat: i32, width: i32, height: i32, depth: i32, border: i32, format: i32, type_: i32, offset: i32) {
        unsafe {
            gl!(glTexImage3D)(target, level, internalformat, width, height, depth, border, format, type_, offset as isize as *mut c_void);
        }
    }

    /// `void glTexImage3D(int target, int level, int internalformat, int width, int height, int depth, int border, int format, int type, Buffer pixels)`
    pub fn glTexImage3D(target: i32, level: i32, internalformat: i32, width: i32, height: i32, depth: i32, border: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {
        unsafe {
            gl!(glTexImage3D)(target, level, internalformat, width, height, depth, border, format, type_, buf_addr(pixels));
        }
    }

    /// `void glTexSubImage3D(int target, int level, int xoffset, int yoffset, int zoffset, int width, int height, int depth, int format, int type, int offset)`
    pub fn glTexSubImage3D_offset(target: i32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: i32, type_: i32, offset: i32) {
        unsafe {
            gl!(glTexSubImage3D)(target, level, xoffset, yoffset, zoffset, width, height, depth, format, type_, offset as isize as *mut c_void);
        }
    }

    /// `void glTexSubImage3D(int target, int level, int xoffset, int yoffset, int zoffset, int width, int height, int depth, int format, int type, Buffer pixels)`
    pub fn glTexSubImage3D(target: i32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {
        unsafe {
            gl!(glTexSubImage3D)(target, level, xoffset, yoffset, zoffset, width, height, depth, format, type_, buf_addr(pixels));
        }
    }

    /// `void glCopyTexSubImage3D(int target, int level, int xoffset, int yoffset, int zoffset, int x, int y, int width, int height)`
    pub fn glCopyTexSubImage3D(target: i32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        unsafe {
            gl!(glCopyTexSubImage3D)(target, level, xoffset, yoffset, zoffset, x, y, width, height);
        }
    }

    /// `void glGenQueries(int n, IntBuffer ids)`
    pub fn glGenQueries(n: i32, ids: &IntBuffer) {
        unsafe {
            gl!(glGenQueries)(n, buf_addr(Some(ids)));
        }
    }

    /// `void glDeleteQueries(int n, IntBuffer ids)`
    pub fn glDeleteQueries(n: i32, ids: &IntBuffer) {
        unsafe {
            gl!(glDeleteQueries)(n, buf_addr(Some(ids)));
        }
    }

    /// `boolean glIsQuery(int id)`
    pub fn glIsQuery(id: i32) -> bool {
        unsafe {
            gl!(glIsQuery)(id) != 0
        }
    }

    /// `void glBeginQuery(int target, int id)`
    pub fn glBeginQuery(target: i32, id: i32) {
        unsafe {
            gl!(glBeginQuery)(target, id);
        }
    }

    /// `void glEndQuery(int target)`
    pub fn glEndQuery(target: i32) {
        unsafe {
            gl!(glEndQuery)(target);
        }
    }

    /// `void glGetQueryiv(int target, int pname, IntBuffer params)`
    pub fn glGetQueryiv(target: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetQueryiv)(target, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetQueryObjectuiv(int id, int pname, IntBuffer params)`
    pub fn glGetQueryObjectuiv(id: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetQueryObjectuiv)(id, pname, buf_addr(Some(params)));
        }
    }

    /// `boolean glUnmapBuffer(int target)`
    pub fn glUnmapBuffer(target: i32) -> bool {
        unsafe {
            gl!(glUnmapBuffer)(target) != 0
        }
    }

    /// `Buffer glGetBufferPointerv(int target, int pname)`
    #[allow(unused_variables)]
    pub fn glGetBufferPointerv(target: i32, pname: i32) -> Option<ByteBuffer> {
        panic!("IllegalArgumentException: Unsupported method")
    }

    /// `void glDrawBuffers(int n, IntBuffer bufs)`
    pub fn glDrawBuffers(n: i32, bufs: &IntBuffer) {
        unsafe {
            gl!(glDrawBuffers)(n, buf_addr(Some(bufs)));
        }
    }

    /// `void glUniformMatrix2x3fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix2x3fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix2x3fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glUniformMatrix3x2fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix3x2fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix3x2fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glUniformMatrix2x4fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix2x4fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix2x4fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glUniformMatrix4x2fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix4x2fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix4x2fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glUniformMatrix3x4fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix3x4fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix3x4fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glUniformMatrix4x3fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn glUniformMatrix4x3fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        unsafe {
            gl!(glUniformMatrix4x3fv)(location, count, transpose as u8, buf_addr(Some(value)));
        }
    }

    /// `void glBlitFramebuffer(int srcX0, int srcY0, int srcX1, int srcY1, int dstX0, int dstY0, int dstX1, int dstY1, int mask, int filter)`
    pub fn glBlitFramebuffer(srcX0: i32, srcY0: i32, srcX1: i32, srcY1: i32, dstX0: i32, dstY0: i32, dstX1: i32, dstY1: i32, mask: i32, filter: i32) {
        unsafe {
            gl!(glBlitFramebuffer)(srcX0, srcY0, srcX1, srcY1, dstX0, dstY0, dstX1, dstY1, mask, filter);
        }
    }

    /// `void glRenderbufferStorageMultisample(int target, int samples, int internalformat, int width, int height)`
    pub fn glRenderbufferStorageMultisample(target: i32, samples: i32, internalformat: i32, width: i32, height: i32) {
        unsafe {
            gl!(glRenderbufferStorageMultisample)(target, samples, internalformat, width, height);
        }
    }

    /// `void glFramebufferTextureLayer(int target, int attachment, int texture, int level, int layer)`
    pub fn glFramebufferTextureLayer(target: i32, attachment: i32, texture: i32, level: i32, layer: i32) {
        unsafe {
            gl!(glFramebufferTextureLayer)(target, attachment, texture, level, layer);
        }
    }

    /// `void glFlushMappedBufferRange(int target, int offset, int length)`
    pub fn glFlushMappedBufferRange(target: i32, offset: i32, length: i32) {
        unsafe {
            gl!(glFlushMappedBufferRange)(target, offset as isize, length as isize);
        }
    }

    /// `void glBindVertexArray(int array)`
    pub fn glBindVertexArray(array: i32) {
        unsafe {
            gl!(glBindVertexArray)(array);
        }
    }

    /// `void glDeleteVertexArrays(int n, IntBuffer arrays)`
    pub fn glDeleteVertexArrays(n: i32, arrays: &IntBuffer) {
        unsafe {
            gl!(glDeleteVertexArrays)(n, buf_addr(Some(arrays)));
        }
    }

    /// `void glGenVertexArrays(int n, IntBuffer arrays)`
    pub fn glGenVertexArrays(n: i32, arrays: &IntBuffer) {
        unsafe {
            gl!(glGenVertexArrays)(n, buf_addr(Some(arrays)));
        }
    }

    /// `boolean glIsVertexArray(int array)`
    pub fn glIsVertexArray(array: i32) -> bool {
        unsafe {
            gl!(glIsVertexArray)(array) != 0
        }
    }

    /// `void glBeginTransformFeedback(int primitiveMode)`
    pub fn glBeginTransformFeedback(primitiveMode: i32) {
        unsafe {
            gl!(glBeginTransformFeedback)(primitiveMode);
        }
    }

    /// `void glEndTransformFeedback()`
    pub fn glEndTransformFeedback() {
        unsafe {
            gl!(glEndTransformFeedback)();
        }
    }

    /// `void glBindBufferRange(int target, int index, int buffer, int offset, int size)`
    pub fn glBindBufferRange(target: i32, index: i32, buffer: i32, offset: i32, size: i32) {
        unsafe {
            gl!(glBindBufferRange)(target, index, buffer, offset as isize, size as isize);
        }
    }

    /// `void glBindBufferBase(int target, int index, int buffer)`
    pub fn glBindBufferBase(target: i32, index: i32, buffer: i32) {
        unsafe {
            gl!(glBindBufferBase)(target, index, buffer);
        }
    }

    /// `void glTransformFeedbackVaryings(int program, String[] varyings, int bufferMode)`
    #[allow(unused_variables)]
    pub fn glTransformFeedbackVaryings(program: i32, varyings: &[&str], bufferMode: i32) {
        panic!("IllegalArgumentException: Unsupported method")
    }

    /// `void glVertexAttribIPointer(int index, int size, int type, int stride, int offset)`
    pub fn glVertexAttribIPointer(index: i32, size: i32, type_: i32, stride: i32, offset: i32) {
        unsafe {
            gl!(glVertexAttribIPointer)(index, size, type_, stride, offset as isize as *mut c_void);
        }
    }

    /// `void glGetVertexAttribIiv(int index, int pname, IntBuffer params)`
    pub fn glGetVertexAttribIiv(index: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetVertexAttribIiv)(index, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetVertexAttribIuiv(int index, int pname, IntBuffer params)`
    pub fn glGetVertexAttribIuiv(index: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetVertexAttribIuiv)(index, pname, buf_addr(Some(params)));
        }
    }

    /// `void glVertexAttribI4i(int index, int x, int y, int z, int w)`
    pub fn glVertexAttribI4i(index: i32, x: i32, y: i32, z: i32, w: i32) {
        unsafe {
            gl!(glVertexAttribI4i)(index, x, y, z, w);
        }
    }

    /// `void glVertexAttribI4ui(int index, int x, int y, int z, int w)`
    pub fn glVertexAttribI4ui(index: i32, x: i32, y: i32, z: i32, w: i32) {
        unsafe {
            gl!(glVertexAttribI4ui)(index, x, y, z, w);
        }
    }

    /// `void glGetUniformuiv(int program, int location, IntBuffer params)`
    pub fn glGetUniformuiv(program: i32, location: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetUniformuiv)(program, location, buf_addr(Some(params)));
        }
    }

    /// `int glGetFragDataLocation(int program, String name)`
    pub fn glGetFragDataLocation(program: i32, name: &str) -> i32 {
        unsafe {
            gl!(glGetFragDataLocation)(program, cstr(name).as_ptr())
        }
    }

    /// `void glUniform1uiv(int location, int count, IntBuffer value)`
    pub fn glUniform1uiv(location: i32, count: i32, value: &IntBuffer) {
        unsafe {
            gl!(glUniform1uiv)(location, count, buf_addr(Some(value)));
        }
    }

    /// `void glUniform3uiv(int location, int count, IntBuffer value)`
    pub fn glUniform3uiv(location: i32, count: i32, value: &IntBuffer) {
        unsafe {
            gl!(glUniform3uiv)(location, count, buf_addr(Some(value)));
        }
    }

    /// `void glUniform4uiv(int location, int count, IntBuffer value)`
    pub fn glUniform4uiv(location: i32, count: i32, value: &IntBuffer) {
        unsafe {
            gl!(glUniform4uiv)(location, count, buf_addr(Some(value)));
        }
    }

    /// `void glClearBufferiv(int buffer, int drawbuffer, IntBuffer value)`
    pub fn glClearBufferiv(buffer: i32, drawbuffer: i32, value: &IntBuffer) {
        unsafe {
            gl!(glClearBufferiv)(buffer, drawbuffer, buf_addr(Some(value)));
        }
    }

    /// `void glClearBufferuiv(int buffer, int drawbuffer, IntBuffer value)`
    pub fn glClearBufferuiv(buffer: i32, drawbuffer: i32, value: &IntBuffer) {
        unsafe {
            gl!(glClearBufferuiv)(buffer, drawbuffer, buf_addr(Some(value)));
        }
    }

    /// `void glClearBufferfv(int buffer, int drawbuffer, FloatBuffer value)`
    pub fn glClearBufferfv(buffer: i32, drawbuffer: i32, value: &FloatBuffer) {
        unsafe {
            gl!(glClearBufferfv)(buffer, drawbuffer, buf_addr(Some(value)));
        }
    }

    /// `void glClearBufferfi(int buffer, int drawbuffer, float depth, int stencil)`
    pub fn glClearBufferfi(buffer: i32, drawbuffer: i32, depth: f32, stencil: i32) {
        unsafe {
            gl!(glClearBufferfi)(buffer, drawbuffer, depth, stencil);
        }
    }

    /// `String glGetStringi(int name, int index)`
    pub fn glGetStringi(name: i32, index: i32) -> Option<String> {
        unsafe {
            jstring(gl!(glGetStringi)(name, index))
        }
    }

    /// `void glCopyBufferSubData(int readTarget, int writeTarget, int readOffset, int writeOffset, int size)`
    pub fn glCopyBufferSubData(readTarget: i32, writeTarget: i32, readOffset: i32, writeOffset: i32, size: i32) {
        unsafe {
            gl!(glCopyBufferSubData)(readTarget, writeTarget, readOffset as isize, writeOffset as isize, size as isize);
        }
    }

    /// `void glGetUniformIndices(int program, String[] uniformNames, IntBuffer uniformIndices)`
    #[allow(unused_variables)]
    pub fn glGetUniformIndices(program: i32, uniformNames: &[&str], uniformIndices: &IntBuffer) {
        panic!("IllegalArgumentException: Unsupported method")
    }

    /// `void glGetActiveUniformsiv(int program, int uniformCount, IntBuffer uniformIndices, int pname, IntBuffer params)`
    pub fn glGetActiveUniformsiv(program: i32, uniformCount: i32, uniformIndices: &IntBuffer, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetActiveUniformsiv)(program, uniformCount, buf_addr(Some(uniformIndices)), pname, buf_addr(Some(params)));
        }
    }

    /// `int glGetUniformBlockIndex(int program, String uniformBlockName)`
    pub fn glGetUniformBlockIndex(program: i32, uniformBlockName: &str) -> i32 {
        unsafe {
            gl!(glGetUniformBlockIndex)(program, cstr(uniformBlockName).as_ptr())
        }
    }

    /// `void glGetActiveUniformBlockiv(int program, int uniformBlockIndex, int pname, IntBuffer params)`
    pub fn glGetActiveUniformBlockiv(program: i32, uniformBlockIndex: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetActiveUniformBlockiv)(program, uniformBlockIndex, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetActiveUniformBlockName(int program, int uniformBlockIndex, Buffer length, Buffer uniformBlockName)`
    #[allow(unused_variables)]
    pub fn glGetActiveUniformBlockName(program: i32, uniformBlockIndex: i32, length: Option<&dyn Buffer>, uniformBlockName: Option<&dyn Buffer>) {
        panic!("IllegalArgumentException: Unsupported method")
    }

    /// `void glUniformBlockBinding(int program, int uniformBlockIndex, int uniformBlockBinding)`
    pub fn glUniformBlockBinding(program: i32, uniformBlockIndex: i32, uniformBlockBinding: i32) {
        unsafe {
            gl!(glUniformBlockBinding)(program, uniformBlockIndex, uniformBlockBinding);
        }
    }

    /// `void glDrawArraysInstanced(int mode, int first, int count, int instanceCount)`
    pub fn glDrawArraysInstanced(mode: i32, first: i32, count: i32, instanceCount: i32) {
        unsafe {
            gl!(glDrawArraysInstanced)(mode, first, count, instanceCount);
        }
    }

    /// `void glDrawElementsInstanced(int mode, int count, int type, int indicesOffset, int instanceCount)`
    pub fn glDrawElementsInstanced(mode: i32, count: i32, type_: i32, indicesOffset: i32, instanceCount: i32) {
        unsafe {
            gl!(glDrawElementsInstanced)(mode, count, type_, indicesOffset as isize as *mut c_void, instanceCount);
        }
    }

    /// `void glGetInteger64v(int pname, LongBuffer params)`
    pub fn glGetInteger64v(pname: i32, params: &LongBuffer) {
        unsafe {
            gl!(glGetInteger64v)(pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetBufferParameteri64v(int target, int pname, LongBuffer params)`
    pub fn glGetBufferParameteri64v(target: i32, pname: i32, params: &LongBuffer) {
        unsafe {
            gl!(glGetBufferParameteri64v)(target, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGenSamplers(int count, IntBuffer samplers)`
    pub fn glGenSamplers(count: i32, samplers: &IntBuffer) {
        unsafe {
            gl!(glGenSamplers)(count, buf_addr(Some(samplers)));
        }
    }

    /// `void glDeleteSamplers(int count, IntBuffer samplers)`
    pub fn glDeleteSamplers(count: i32, samplers: &IntBuffer) {
        unsafe {
            gl!(glDeleteSamplers)(count, buf_addr(Some(samplers)));
        }
    }

    /// `boolean glIsSampler(int sampler)`
    pub fn glIsSampler(sampler: i32) -> bool {
        unsafe {
            gl!(glIsSampler)(sampler) != 0
        }
    }

    /// `void glBindSampler(int unit, int sampler)`
    pub fn glBindSampler(unit: i32, sampler: i32) {
        unsafe {
            gl!(glBindSampler)(unit, sampler);
        }
    }

    /// `void glSamplerParameteri(int sampler, int pname, int param)`
    pub fn glSamplerParameteri(sampler: i32, pname: i32, param: i32) {
        unsafe {
            gl!(glSamplerParameteri)(sampler, pname, param);
        }
    }

    /// `void glSamplerParameteriv(int sampler, int pname, IntBuffer param)`
    pub fn glSamplerParameteriv(sampler: i32, pname: i32, param: &IntBuffer) {
        unsafe {
            gl!(glSamplerParameteriv)(sampler, pname, buf_addr(Some(param)));
        }
    }

    /// `void glSamplerParameterf(int sampler, int pname, float param)`
    pub fn glSamplerParameterf(sampler: i32, pname: i32, param: f32) {
        unsafe {
            gl!(glSamplerParameterf)(sampler, pname, param);
        }
    }

    /// `void glSamplerParameterfv(int sampler, int pname, FloatBuffer param)`
    pub fn glSamplerParameterfv(sampler: i32, pname: i32, param: &FloatBuffer) {
        unsafe {
            gl!(glSamplerParameterfv)(sampler, pname, buf_addr(Some(param)));
        }
    }

    /// `void glGetSamplerParameteriv(int sampler, int pname, IntBuffer params)`
    pub fn glGetSamplerParameteriv(sampler: i32, pname: i32, params: &IntBuffer) {
        unsafe {
            gl!(glGetSamplerParameteriv)(sampler, pname, buf_addr(Some(params)));
        }
    }

    /// `void glGetSamplerParameterfv(int sampler, int pname, FloatBuffer params)`
    pub fn glGetSamplerParameterfv(sampler: i32, pname: i32, params: &FloatBuffer) {
        unsafe {
            gl!(glGetSamplerParameterfv)(sampler, pname, buf_addr(Some(params)));
        }
    }

    /// `void glVertexAttribDivisor(int index, int divisor)`
    pub fn glVertexAttribDivisor(index: i32, divisor: i32) {
        unsafe {
            gl!(glVertexAttribDivisor)(index, divisor);
        }
    }

    /// `void glBindTransformFeedback(int target, int id)`
    pub fn glBindTransformFeedback(target: i32, id: i32) {
        unsafe {
            gl!(glBindTransformFeedback)(target, id);
        }
    }

    /// `void glDeleteTransformFeedbacks(int n, IntBuffer ids)`
    pub fn glDeleteTransformFeedbacks(n: i32, ids: &IntBuffer) {
        unsafe {
            gl!(glDeleteTransformFeedbacks)(n, buf_addr(Some(ids)));
        }
    }

    /// `void glGenTransformFeedbacks(int n, IntBuffer ids)`
    pub fn glGenTransformFeedbacks(n: i32, ids: &IntBuffer) {
        unsafe {
            gl!(glGenTransformFeedbacks)(n, buf_addr(Some(ids)));
        }
    }

    /// `boolean glIsTransformFeedback(int id)`
    pub fn glIsTransformFeedback(id: i32) -> bool {
        unsafe {
            gl!(glIsTransformFeedback)(id) != 0
        }
    }

    /// `void glPauseTransformFeedback()`
    pub fn glPauseTransformFeedback() {
        unsafe {
            gl!(glPauseTransformFeedback)();
        }
    }

    /// `void glResumeTransformFeedback()`
    pub fn glResumeTransformFeedback() {
        unsafe {
            gl!(glResumeTransformFeedback)();
        }
    }

    /// `void glProgramParameteri(int program, int pname, int value)`
    pub fn glProgramParameteri(program: i32, pname: i32, value: i32) {
        unsafe {
            gl!(glProgramParameteri)(program, pname, value);
        }
    }

    /// `void glInvalidateFramebuffer(int target, int numAttachments, IntBuffer attachments)`
    pub fn glInvalidateFramebuffer(target: i32, numAttachments: i32, attachments: &IntBuffer) {
        unsafe {
            gl!(glInvalidateFramebuffer)(target, numAttachments, buf_addr(Some(attachments)));
        }
    }

    /// `void glInvalidateSubFramebuffer(int target, int numAttachments, IntBuffer attachments, int x, int y, int width, int height)`
    pub fn glInvalidateSubFramebuffer(target: i32, numAttachments: i32, attachments: &IntBuffer, x: i32, y: i32, width: i32, height: i32) {
        unsafe {
            gl!(glInvalidateSubFramebuffer)(target, numAttachments, buf_addr(Some(attachments)), x, y, width, height);
        }
    }
}
