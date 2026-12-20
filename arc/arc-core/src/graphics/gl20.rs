// port of: Arc-160.8/arc-core/src/arc/graphics/GL20.java

//! Interface wrapping all the methods of OpenGL ES 2.0.
//!
//! Port notes: the Java interface constants are module-level `GL_*` constants. Methods are
//! snake_case (`glBindTexture` → `gl_bind_texture`); Java overloads get suffixes: the `Buffer`
//! variant keeps the name, the `int offset` variant is `_offset`, the `float[]`/`int[]` variant is `_array`.
//! `java.nio.Buffer` arguments are `Option<&dyn Buffer>` (`null` → `None`); `String` results are
//! `Option<String>`. Default method bodies are the no-op behaviour of `arc.mock.MockGL20` (return
//! 0 / false / null, `glCheckFramebufferStatus` → `GL_FRAMEBUFFER_COMPLETE`), so a headless or
//! recording GL only overrides what it needs; the real backend (glow) overrides everything.

#![allow(unused_variables)]

use crate::rt::nio_typed::{Buffer, FloatBuffer, IntBuffer};

pub const GL_ES_VERSION_2_0: i32 = 1;
pub const GL_DEPTH_BUFFER_BIT: i32 = 0x00000100;
pub const GL_STENCIL_BUFFER_BIT: i32 = 0x00000400;
pub const GL_COLOR_BUFFER_BIT: i32 = 0x00004000;
pub const GL_FALSE: i32 = 0;
pub const GL_TRUE: i32 = 1;
pub const GL_POINTS: i32 = 0x0000;
pub const GL_LINES: i32 = 0x0001;
pub const GL_LINE_LOOP: i32 = 0x0002;
pub const GL_LINE_STRIP: i32 = 0x0003;
pub const GL_TRIANGLES: i32 = 0x0004;
pub const GL_TRIANGLE_STRIP: i32 = 0x0005;
pub const GL_TRIANGLE_FAN: i32 = 0x0006;
pub const GL_ZERO: i32 = 0;
pub const GL_ONE: i32 = 1;
pub const GL_SRC_COLOR: i32 = 0x0300;
pub const GL_ONE_MINUS_SRC_COLOR: i32 = 0x0301;
pub const GL_SRC_ALPHA: i32 = 0x0302;
pub const GL_ONE_MINUS_SRC_ALPHA: i32 = 0x0303;
pub const GL_DST_ALPHA: i32 = 0x0304;
pub const GL_ONE_MINUS_DST_ALPHA: i32 = 0x0305;
pub const GL_DST_COLOR: i32 = 0x0306;
pub const GL_ONE_MINUS_DST_COLOR: i32 = 0x0307;
pub const GL_SRC_ALPHA_SATURATE: i32 = 0x0308;
pub const GL_FUNC_ADD: i32 = 0x8006;
pub const GL_BLEND_EQUATION: i32 = 0x8009;
pub const GL_BLEND_EQUATION_RGB: i32 = 0x8009;
pub const GL_BLEND_EQUATION_ALPHA: i32 = 0x883D;
pub const GL_FUNC_SUBTRACT: i32 = 0x800A;
pub const GL_FUNC_REVERSE_SUBTRACT: i32 = 0x800B;
pub const GL_BLEND_DST_RGB: i32 = 0x80C8;
pub const GL_BLEND_SRC_RGB: i32 = 0x80C9;
pub const GL_BLEND_DST_ALPHA: i32 = 0x80CA;
pub const GL_BLEND_SRC_ALPHA: i32 = 0x80CB;
pub const GL_CONSTANT_COLOR: i32 = 0x8001;
pub const GL_ONE_MINUS_CONSTANT_COLOR: i32 = 0x8002;
pub const GL_CONSTANT_ALPHA: i32 = 0x8003;
pub const GL_ONE_MINUS_CONSTANT_ALPHA: i32 = 0x8004;
pub const GL_BLEND_COLOR: i32 = 0x8005;
pub const GL_ARRAY_BUFFER: i32 = 0x8892;
pub const GL_ELEMENT_ARRAY_BUFFER: i32 = 0x8893;
pub const GL_ARRAY_BUFFER_BINDING: i32 = 0x8894;
pub const GL_ELEMENT_ARRAY_BUFFER_BINDING: i32 = 0x8895;
pub const GL_STREAM_DRAW: i32 = 0x88E0;
pub const GL_STATIC_DRAW: i32 = 0x88E4;
pub const GL_DYNAMIC_DRAW: i32 = 0x88E8;
pub const GL_BUFFER_SIZE: i32 = 0x8764;
pub const GL_BUFFER_USAGE: i32 = 0x8765;
pub const GL_CURRENT_VERTEX_ATTRIB: i32 = 0x8626;
pub const GL_FRONT: i32 = 0x0404;
pub const GL_BACK: i32 = 0x0405;
pub const GL_FRONT_AND_BACK: i32 = 0x0408;
pub const GL_TEXTURE_2D: i32 = 0x0DE1;
pub const GL_CULL_FACE: i32 = 0x0B44;
pub const GL_BLEND: i32 = 0x0BE2;
pub const GL_DITHER: i32 = 0x0BD0;
pub const GL_STENCIL_TEST: i32 = 0x0B90;
pub const GL_DEPTH_TEST: i32 = 0x0B71;
pub const GL_SCISSOR_TEST: i32 = 0x0C11;
pub const GL_POLYGON_OFFSET_FILL: i32 = 0x8037;
pub const GL_SAMPLE_ALPHA_TO_COVERAGE: i32 = 0x809E;
pub const GL_SAMPLE_COVERAGE: i32 = 0x80A0;
pub const GL_NO_ERROR: i32 = 0;
pub const GL_INVALID_ENUM: i32 = 0x0500;
pub const GL_INVALID_VALUE: i32 = 0x0501;
pub const GL_INVALID_OPERATION: i32 = 0x0502;
pub const GL_OUT_OF_MEMORY: i32 = 0x0505;
pub const GL_CW: i32 = 0x0900;
pub const GL_CCW: i32 = 0x0901;
pub const GL_LINE_WIDTH: i32 = 0x0B21;
pub const GL_ALIASED_POINT_SIZE_RANGE: i32 = 0x846D;
pub const GL_ALIASED_LINE_WIDTH_RANGE: i32 = 0x846E;
pub const GL_CULL_FACE_MODE: i32 = 0x0B45;
pub const GL_FRONT_FACE: i32 = 0x0B46;
pub const GL_DEPTH_RANGE: i32 = 0x0B70;
pub const GL_DEPTH_WRITEMASK: i32 = 0x0B72;
pub const GL_DEPTH_CLEAR_VALUE: i32 = 0x0B73;
pub const GL_DEPTH_FUNC: i32 = 0x0B74;
pub const GL_STENCIL_CLEAR_VALUE: i32 = 0x0B91;
pub const GL_STENCIL_FUNC: i32 = 0x0B92;
pub const GL_STENCIL_FAIL: i32 = 0x0B94;
pub const GL_STENCIL_PASS_DEPTH_FAIL: i32 = 0x0B95;
pub const GL_STENCIL_PASS_DEPTH_PASS: i32 = 0x0B96;
pub const GL_STENCIL_REF: i32 = 0x0B97;
pub const GL_STENCIL_VALUE_MASK: i32 = 0x0B93;
pub const GL_STENCIL_WRITEMASK: i32 = 0x0B98;
pub const GL_STENCIL_BACK_FUNC: i32 = 0x8800;
pub const GL_STENCIL_BACK_FAIL: i32 = 0x8801;
pub const GL_STENCIL_BACK_PASS_DEPTH_FAIL: i32 = 0x8802;
pub const GL_STENCIL_BACK_PASS_DEPTH_PASS: i32 = 0x8803;
pub const GL_STENCIL_BACK_REF: i32 = 0x8CA3;
pub const GL_STENCIL_BACK_VALUE_MASK: i32 = 0x8CA4;
pub const GL_STENCIL_BACK_WRITEMASK: i32 = 0x8CA5;
pub const GL_VIEWPORT: i32 = 0x0BA2;
pub const GL_SCISSOR_BOX: i32 = 0x0C10;
pub const GL_COLOR_CLEAR_VALUE: i32 = 0x0C22;
pub const GL_COLOR_WRITEMASK: i32 = 0x0C23;
pub const GL_UNPACK_ALIGNMENT: i32 = 0x0CF5;
pub const GL_PACK_ALIGNMENT: i32 = 0x0D05;
pub const GL_MAX_TEXTURE_SIZE: i32 = 0x0D33;
pub const GL_MAX_TEXTURE_UNITS: i32 = 0x84E2;
pub const GL_MAX_VIEWPORT_DIMS: i32 = 0x0D3A;
pub const GL_SUBPIXEL_BITS: i32 = 0x0D50;
pub const GL_RED_BITS: i32 = 0x0D52;
pub const GL_GREEN_BITS: i32 = 0x0D53;
pub const GL_BLUE_BITS: i32 = 0x0D54;
pub const GL_ALPHA_BITS: i32 = 0x0D55;
pub const GL_DEPTH_BITS: i32 = 0x0D56;
pub const GL_STENCIL_BITS: i32 = 0x0D57;
pub const GL_POLYGON_OFFSET_UNITS: i32 = 0x2A00;
pub const GL_POLYGON_OFFSET_FACTOR: i32 = 0x8038;
pub const GL_TEXTURE_BINDING_2D: i32 = 0x8069;
pub const GL_SAMPLE_BUFFERS: i32 = 0x80A8;
pub const GL_SAMPLES: i32 = 0x80A9;
pub const GL_SAMPLE_COVERAGE_VALUE: i32 = 0x80AA;
pub const GL_SAMPLE_COVERAGE_INVERT: i32 = 0x80AB;
pub const GL_NUM_COMPRESSED_TEXTURE_FORMATS: i32 = 0x86A2;
pub const GL_COMPRESSED_TEXTURE_FORMATS: i32 = 0x86A3;
pub const GL_DONT_CARE: i32 = 0x1100;
pub const GL_FASTEST: i32 = 0x1101;
pub const GL_NICEST: i32 = 0x1102;
pub const GL_GENERATE_MIPMAP: i32 = 0x8191;
pub const GL_GENERATE_MIPMAP_HINT: i32 = 0x8192;
pub const GL_BYTE: i32 = 0x1400;
pub const GL_UNSIGNED_BYTE: i32 = 0x1401;
pub const GL_SHORT: i32 = 0x1402;
pub const GL_UNSIGNED_SHORT: i32 = 0x1403;
pub const GL_INT: i32 = 0x1404;
pub const GL_UNSIGNED_INT: i32 = 0x1405;
pub const GL_FLOAT: i32 = 0x1406;
pub const GL_FIXED: i32 = 0x140C;
pub const GL_DEPTH_COMPONENT: i32 = 0x1902;
pub const GL_ALPHA: i32 = 0x1906;
pub const GL_RGB: i32 = 0x1907;
pub const GL_RGBA: i32 = 0x1908;
pub const GL_LUMINANCE: i32 = 0x1909;
pub const GL_LUMINANCE_ALPHA: i32 = 0x190A;
pub const GL_UNSIGNED_SHORT_4_4_4_4: i32 = 0x8033;
pub const GL_UNSIGNED_SHORT_5_5_5_1: i32 = 0x8034;
pub const GL_UNSIGNED_SHORT_5_6_5: i32 = 0x8363;
pub const GL_FRAGMENT_SHADER: i32 = 0x8B30;
pub const GL_VERTEX_SHADER: i32 = 0x8B31;
pub const GL_MAX_VERTEX_ATTRIBS: i32 = 0x8869;
pub const GL_MAX_VERTEX_UNIFORM_VECTORS: i32 = 0x8DFB;
pub const GL_MAX_VARYING_VECTORS: i32 = 0x8DFC;
pub const GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS: i32 = 0x8B4D;
pub const GL_MAX_VERTEX_TEXTURE_IMAGE_UNITS: i32 = 0x8B4C;
pub const GL_MAX_TEXTURE_IMAGE_UNITS: i32 = 0x8872;
pub const GL_MAX_FRAGMENT_UNIFORM_VECTORS: i32 = 0x8DFD;
pub const GL_SHADER_TYPE: i32 = 0x8B4F;
pub const GL_DELETE_STATUS: i32 = 0x8B80;
pub const GL_LINK_STATUS: i32 = 0x8B82;
pub const GL_VALIDATE_STATUS: i32 = 0x8B83;
pub const GL_ATTACHED_SHADERS: i32 = 0x8B85;
pub const GL_ACTIVE_UNIFORMS: i32 = 0x8B86;
pub const GL_ACTIVE_UNIFORM_MAX_LENGTH: i32 = 0x8B87;
pub const GL_ACTIVE_ATTRIBUTES: i32 = 0x8B89;
pub const GL_ACTIVE_ATTRIBUTE_MAX_LENGTH: i32 = 0x8B8A;
pub const GL_SHADING_LANGUAGE_VERSION: i32 = 0x8B8C;
pub const GL_CURRENT_PROGRAM: i32 = 0x8B8D;
pub const GL_NEVER: i32 = 0x0200;
pub const GL_LESS: i32 = 0x0201;
pub const GL_EQUAL: i32 = 0x0202;
pub const GL_LEQUAL: i32 = 0x0203;
pub const GL_GREATER: i32 = 0x0204;
pub const GL_NOTEQUAL: i32 = 0x0205;
pub const GL_GEQUAL: i32 = 0x0206;
pub const GL_ALWAYS: i32 = 0x0207;
pub const GL_KEEP: i32 = 0x1E00;
pub const GL_REPLACE: i32 = 0x1E01;
pub const GL_INCR: i32 = 0x1E02;
pub const GL_DECR: i32 = 0x1E03;
pub const GL_INVERT: i32 = 0x150A;
pub const GL_INCR_WRAP: i32 = 0x8507;
pub const GL_DECR_WRAP: i32 = 0x8508;
pub const GL_VENDOR: i32 = 0x1F00;
pub const GL_RENDERER: i32 = 0x1F01;
pub const GL_VERSION: i32 = 0x1F02;
pub const GL_EXTENSIONS: i32 = 0x1F03;
pub const GL_NEAREST: i32 = 0x2600;
pub const GL_LINEAR: i32 = 0x2601;
pub const GL_NEAREST_MIPMAP_NEAREST: i32 = 0x2700;
pub const GL_LINEAR_MIPMAP_NEAREST: i32 = 0x2701;
pub const GL_NEAREST_MIPMAP_LINEAR: i32 = 0x2702;
pub const GL_LINEAR_MIPMAP_LINEAR: i32 = 0x2703;
pub const GL_TEXTURE_MAG_FILTER: i32 = 0x2800;
pub const GL_TEXTURE_MIN_FILTER: i32 = 0x2801;
pub const GL_TEXTURE_WRAP_S: i32 = 0x2802;
pub const GL_TEXTURE_WRAP_T: i32 = 0x2803;
pub const GL_TEXTURE: i32 = 0x1702;
pub const GL_TEXTURE_CUBE_MAP: i32 = 0x8513;
pub const GL_TEXTURE_BINDING_CUBE_MAP: i32 = 0x8514;
pub const GL_TEXTURE_CUBE_MAP_POSITIVE_X: i32 = 0x8515;
pub const GL_TEXTURE_CUBE_MAP_NEGATIVE_X: i32 = 0x8516;
pub const GL_TEXTURE_CUBE_MAP_POSITIVE_Y: i32 = 0x8517;
pub const GL_TEXTURE_CUBE_MAP_NEGATIVE_Y: i32 = 0x8518;
pub const GL_TEXTURE_CUBE_MAP_POSITIVE_Z: i32 = 0x8519;
pub const GL_TEXTURE_CUBE_MAP_NEGATIVE_Z: i32 = 0x851A;
pub const GL_MAX_CUBE_MAP_TEXTURE_SIZE: i32 = 0x851C;
pub const GL_TEXTURE0: i32 = 0x84C0;
pub const GL_TEXTURE1: i32 = 0x84C1;
pub const GL_TEXTURE2: i32 = 0x84C2;
pub const GL_TEXTURE3: i32 = 0x84C3;
pub const GL_TEXTURE4: i32 = 0x84C4;
pub const GL_TEXTURE5: i32 = 0x84C5;
pub const GL_TEXTURE6: i32 = 0x84C6;
pub const GL_TEXTURE7: i32 = 0x84C7;
pub const GL_TEXTURE8: i32 = 0x84C8;
pub const GL_TEXTURE9: i32 = 0x84C9;
pub const GL_TEXTURE10: i32 = 0x84CA;
pub const GL_TEXTURE11: i32 = 0x84CB;
pub const GL_TEXTURE12: i32 = 0x84CC;
pub const GL_TEXTURE13: i32 = 0x84CD;
pub const GL_TEXTURE14: i32 = 0x84CE;
pub const GL_TEXTURE15: i32 = 0x84CF;
pub const GL_TEXTURE16: i32 = 0x84D0;
pub const GL_TEXTURE17: i32 = 0x84D1;
pub const GL_TEXTURE18: i32 = 0x84D2;
pub const GL_TEXTURE19: i32 = 0x84D3;
pub const GL_TEXTURE20: i32 = 0x84D4;
pub const GL_TEXTURE21: i32 = 0x84D5;
pub const GL_TEXTURE22: i32 = 0x84D6;
pub const GL_TEXTURE23: i32 = 0x84D7;
pub const GL_TEXTURE24: i32 = 0x84D8;
pub const GL_TEXTURE25: i32 = 0x84D9;
pub const GL_TEXTURE26: i32 = 0x84DA;
pub const GL_TEXTURE27: i32 = 0x84DB;
pub const GL_TEXTURE28: i32 = 0x84DC;
pub const GL_TEXTURE29: i32 = 0x84DD;
pub const GL_TEXTURE30: i32 = 0x84DE;
pub const GL_TEXTURE31: i32 = 0x84DF;
pub const GL_ACTIVE_TEXTURE: i32 = 0x84E0;
pub const GL_REPEAT: i32 = 0x2901;
pub const GL_CLAMP_TO_EDGE: i32 = 0x812F;
pub const GL_MIRRORED_REPEAT: i32 = 0x8370;
pub const GL_FLOAT_VEC2: i32 = 0x8B50;
pub const GL_FLOAT_VEC3: i32 = 0x8B51;
pub const GL_FLOAT_VEC4: i32 = 0x8B52;
pub const GL_INT_VEC2: i32 = 0x8B53;
pub const GL_INT_VEC3: i32 = 0x8B54;
pub const GL_INT_VEC4: i32 = 0x8B55;
pub const GL_BOOL: i32 = 0x8B56;
pub const GL_BOOL_VEC2: i32 = 0x8B57;
pub const GL_BOOL_VEC3: i32 = 0x8B58;
pub const GL_BOOL_VEC4: i32 = 0x8B59;
pub const GL_FLOAT_MAT2: i32 = 0x8B5A;
pub const GL_FLOAT_MAT3: i32 = 0x8B5B;
pub const GL_FLOAT_MAT4: i32 = 0x8B5C;
pub const GL_SAMPLER_2D: i32 = 0x8B5E;
pub const GL_SAMPLER_CUBE: i32 = 0x8B60;
pub const GL_VERTEX_ATTRIB_ARRAY_ENABLED: i32 = 0x8622;
pub const GL_VERTEX_ATTRIB_ARRAY_SIZE: i32 = 0x8623;
pub const GL_VERTEX_ATTRIB_ARRAY_STRIDE: i32 = 0x8624;
pub const GL_VERTEX_ATTRIB_ARRAY_TYPE: i32 = 0x8625;
pub const GL_VERTEX_ATTRIB_ARRAY_NORMALIZED: i32 = 0x886A;
pub const GL_VERTEX_ATTRIB_ARRAY_POINTER: i32 = 0x8645;
pub const GL_VERTEX_ATTRIB_ARRAY_BUFFER_BINDING: i32 = 0x889F;
pub const GL_IMPLEMENTATION_COLOR_READ_TYPE: i32 = 0x8B9A;
pub const GL_IMPLEMENTATION_COLOR_READ_FORMAT: i32 = 0x8B9B;
pub const GL_COMPILE_STATUS: i32 = 0x8B81;
pub const GL_INFO_LOG_LENGTH: i32 = 0x8B84;
pub const GL_SHADER_SOURCE_LENGTH: i32 = 0x8B88;
pub const GL_SHADER_COMPILER: i32 = 0x8DFA;
pub const GL_SHADER_BINARY_FORMATS: i32 = 0x8DF8;
pub const GL_NUM_SHADER_BINARY_FORMATS: i32 = 0x8DF9;
pub const GL_LOW_FLOAT: i32 = 0x8DF0;
pub const GL_MEDIUM_FLOAT: i32 = 0x8DF1;
pub const GL_HIGH_FLOAT: i32 = 0x8DF2;
pub const GL_LOW_INT: i32 = 0x8DF3;
pub const GL_MEDIUM_INT: i32 = 0x8DF4;
pub const GL_HIGH_INT: i32 = 0x8DF5;
pub const GL_FRAMEBUFFER: i32 = 0x8D40;
pub const GL_RENDERBUFFER: i32 = 0x8D41;
pub const GL_RGBA4: i32 = 0x8056;
pub const GL_RGB5_A1: i32 = 0x8057;
pub const GL_RGB565: i32 = 0x8D62;
pub const GL_DEPTH_COMPONENT16: i32 = 0x81A5;
pub const GL_STENCIL_INDEX: i32 = 0x1901;
pub const GL_STENCIL_INDEX8: i32 = 0x8D48;
pub const GL_RENDERBUFFER_WIDTH: i32 = 0x8D42;
pub const GL_RENDERBUFFER_HEIGHT: i32 = 0x8D43;
pub const GL_RENDERBUFFER_INTERNAL_FORMAT: i32 = 0x8D44;
pub const GL_RENDERBUFFER_RED_SIZE: i32 = 0x8D50;
pub const GL_RENDERBUFFER_GREEN_SIZE: i32 = 0x8D51;
pub const GL_RENDERBUFFER_BLUE_SIZE: i32 = 0x8D52;
pub const GL_RENDERBUFFER_ALPHA_SIZE: i32 = 0x8D53;
pub const GL_RENDERBUFFER_DEPTH_SIZE: i32 = 0x8D54;
pub const GL_RENDERBUFFER_STENCIL_SIZE: i32 = 0x8D55;
pub const GL_FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE: i32 = 0x8CD0;
pub const GL_FRAMEBUFFER_ATTACHMENT_OBJECT_NAME: i32 = 0x8CD1;
pub const GL_FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL: i32 = 0x8CD2;
pub const GL_FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE: i32 = 0x8CD3;
pub const GL_COLOR_ATTACHMENT0: i32 = 0x8CE0;
pub const GL_DEPTH_ATTACHMENT: i32 = 0x8D00;
pub const GL_STENCIL_ATTACHMENT: i32 = 0x8D20;
pub const GL_NONE: i32 = 0;
pub const GL_FRAMEBUFFER_COMPLETE: i32 = 0x8CD5;
pub const GL_FRAMEBUFFER_INCOMPLETE_ATTACHMENT: i32 = 0x8CD6;
pub const GL_FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT: i32 = 0x8CD7;
pub const GL_FRAMEBUFFER_INCOMPLETE_DIMENSIONS: i32 = 0x8CD9;
pub const GL_FRAMEBUFFER_UNSUPPORTED: i32 = 0x8CDD;
pub const GL_FRAMEBUFFER_BINDING: i32 = 0x8CA6;
pub const GL_RENDERBUFFER_BINDING: i32 = 0x8CA7;
pub const GL_MAX_RENDERBUFFER_SIZE: i32 = 0x84E8;
pub const GL_INVALID_FRAMEBUFFER_OPERATION: i32 = 0x0506;
pub const GL_VERTEX_PROGRAM_POINT_SIZE: i32 = 0x8642;
pub const GL_COVERAGE_BUFFER_BIT_NV: i32 = 0x8000;
pub const GL_TEXTURE_MAX_ANISOTROPY_EXT: i32 = 0x84FE;
pub const GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT: i32 = 0x84FF;

pub trait GL20 {
    /// Port helper (no Java method): `Core.gl30` is the same object as `Core.gl` when GL 3 is available.
    fn as_gl30(&mut self) -> Option<&mut dyn crate::graphics::gl30::GL30> {
        None
    }

    /// `void glActiveTexture(int texture)`
    fn gl_active_texture(&mut self, texture: i32) {  }
    /// `void glBindTexture(int target, int texture)`
    fn gl_bind_texture(&mut self, target: i32, texture: i32) {  }
    /// `void glBlendFunc(int sfactor, int dfactor)`
    fn gl_blend_func(&mut self, sfactor: i32, dfactor: i32) {  }
    /// `void glClear(int mask)`
    fn gl_clear(&mut self, mask: i32) {  }
    /// `void glClearColor(float red, float green, float blue, float alpha)`
    fn gl_clear_color(&mut self, red: f32, green: f32, blue: f32, alpha: f32) {  }
    /// `void glClearDepthf(float depth)`
    fn gl_clear_depthf(&mut self, depth: f32) {  }
    /// `void glClearStencil(int s)`
    fn gl_clear_stencil(&mut self, s: i32) {  }
    /// `void glColorMask(boolean red, boolean green, boolean blue, boolean alpha)`
    fn gl_color_mask(&mut self, red: bool, green: bool, blue: bool, alpha: bool) {  }
    /// `void glCompressedTexImage2D(int target, int level, int internalformat, int width, int height, int border, int imageSize, Buffer data)`
    fn gl_compressed_tex_image2d(&mut self, target: i32, level: i32, internalformat: i32, width: i32, height: i32, border: i32, image_size: i32, data: Option<&dyn Buffer>) {  }
    /// `void glCompressedTexSubImage2D(int target, int level, int xoffset, int yoffset, int width, int height, int format, int imageSize, Buffer data)`
    fn gl_compressed_tex_sub_image2d(&mut self, target: i32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: i32, image_size: i32, data: Option<&dyn Buffer>) {  }
    /// `void glCopyTexImage2D(int target, int level, int internalformat, int x, int y, int width, int height, int border)`
    fn gl_copy_tex_image2d(&mut self, target: i32, level: i32, internalformat: i32, x: i32, y: i32, width: i32, height: i32, border: i32) {  }
    /// `void glCopyTexSubImage2D(int target, int level, int xoffset, int yoffset, int x, int y, int width, int height)`
    fn gl_copy_tex_sub_image2d(&mut self, target: i32, level: i32, xoffset: i32, yoffset: i32, x: i32, y: i32, width: i32, height: i32) {  }
    /// `void glCullFace(int mode)`
    fn gl_cull_face(&mut self, mode: i32) {  }
    /// `void glDeleteTexture(int texture)`
    fn gl_delete_texture(&mut self, texture: i32) {  }
    /// `void glDepthFunc(int func)`
    fn gl_depth_func(&mut self, func: i32) {  }
    /// `void glDepthMask(boolean flag)`
    fn gl_depth_mask(&mut self, flag: bool) {  }
    /// `void glDepthRangef(float zNear, float zFar)`
    fn gl_depth_rangef(&mut self, z_near: f32, z_far: f32) {  }
    /// `void glDisable(int cap)`
    fn gl_disable(&mut self, cap: i32) {  }
    /// `void glDrawArrays(int mode, int first, int count)`
    fn gl_draw_arrays(&mut self, mode: i32, first: i32, count: i32) {  }
    /// `void glDrawElements(int mode, int count, int type, Buffer indices)`
    fn gl_draw_elements(&mut self, mode: i32, count: i32, type_: i32, indices: Option<&dyn Buffer>) {  }
    /// `void glEnable(int cap)`
    fn gl_enable(&mut self, cap: i32) {  }
    /// `void glFinish()`
    fn gl_finish(&mut self) {  }
    /// `void glFlush()`
    fn gl_flush(&mut self) {  }
    /// `void glFrontFace(int mode)`
    fn gl_front_face(&mut self, mode: i32) {  }
    /// `int glGenTexture()`
    fn gl_gen_texture(&mut self) -> i32 { 0 }
    /// `int glGetError()`
    fn gl_get_error(&mut self) -> i32 { 0 }
    /// `void glGetIntegerv(int pname, IntBuffer params)`
    fn gl_get_integerv(&mut self, pname: i32, params: &IntBuffer) {  }
    /// `String glGetString(int name)`
    fn gl_get_string(&mut self, name: i32) -> Option<String> { None }
    /// `void glHint(int target, int mode)`
    fn gl_hint(&mut self, target: i32, mode: i32) {  }
    /// `void glLineWidth(float width)`
    fn gl_line_width(&mut self, width: f32) {  }
    /// `void glPixelStorei(int pname, int param)`
    fn gl_pixel_storei(&mut self, pname: i32, param: i32) {  }
    /// `void glPolygonOffset(float factor, float units)`
    fn gl_polygon_offset(&mut self, factor: f32, units: f32) {  }
    /// `void glReadPixels(int x, int y, int width, int height, int format, int type, Buffer pixels)`
    fn gl_read_pixels(&mut self, x: i32, y: i32, width: i32, height: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {  }
    /// `void glScissor(int x, int y, int width, int height)`
    fn gl_scissor(&mut self, x: i32, y: i32, width: i32, height: i32) {  }
    /// `void glStencilFunc(int func, int ref, int mask)`
    fn gl_stencil_func(&mut self, func: i32, ref_: i32, mask: i32) {  }
    /// `void glStencilMask(int mask)`
    fn gl_stencil_mask(&mut self, mask: i32) {  }
    /// `void glStencilOp(int fail, int zfail, int zpass)`
    fn gl_stencil_op(&mut self, fail: i32, zfail: i32, zpass: i32) {  }
    /// `void glTexImage2D(int target, int level, int internalformat, int width, int height, int border, int format, int type, Buffer pixels)`
    fn gl_tex_image2d(&mut self, target: i32, level: i32, internalformat: i32, width: i32, height: i32, border: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {  }
    /// `void glTexParameterf(int target, int pname, float param)`
    fn gl_tex_parameterf(&mut self, target: i32, pname: i32, param: f32) {  }
    /// `void glTexSubImage2D(int target, int level, int xoffset, int yoffset, int width, int height, int format, int type, Buffer pixels)`
    fn gl_tex_sub_image2d(&mut self, target: i32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {  }
    /// `void glViewport(int x, int y, int width, int height)`
    fn gl_viewport(&mut self, x: i32, y: i32, width: i32, height: i32) {  }
    /// `void glAttachShader(int program, int shader)`
    fn gl_attach_shader(&mut self, program: i32, shader: i32) {  }
    /// `void glBindAttribLocation(int program, int index, String name)`
    fn gl_bind_attrib_location(&mut self, program: i32, index: i32, name: &str) {  }
    /// `void glBindBuffer(int target, int buffer)`
    fn gl_bind_buffer(&mut self, target: i32, buffer: i32) {  }
    /// `void glBindFramebuffer(int target, int framebuffer)`
    fn gl_bind_framebuffer(&mut self, target: i32, framebuffer: i32) {  }
    /// `void glBindRenderbuffer(int target, int renderbuffer)`
    fn gl_bind_renderbuffer(&mut self, target: i32, renderbuffer: i32) {  }
    /// `void glBlendColor(float red, float green, float blue, float alpha)`
    fn gl_blend_color(&mut self, red: f32, green: f32, blue: f32, alpha: f32) {  }
    /// `void glBlendEquation(int mode)`
    fn gl_blend_equation(&mut self, mode: i32) {  }
    /// `void glBlendEquationSeparate(int modeRGB, int modeAlpha)`
    fn gl_blend_equation_separate(&mut self, mode_rgb: i32, mode_alpha: i32) {  }
    /// `void glBlendFuncSeparate(int srcRGB, int dstRGB, int srcAlpha, int dstAlpha)`
    fn gl_blend_func_separate(&mut self, src_rgb: i32, dst_rgb: i32, src_alpha: i32, dst_alpha: i32) {  }
    /// `void glBufferData(int target, int size, Buffer data, int usage)`
    fn gl_buffer_data(&mut self, target: i32, size: i32, data: Option<&dyn Buffer>, usage: i32) {  }
    /// `void glBufferSubData(int target, int offset, int size, Buffer data)`
    fn gl_buffer_sub_data(&mut self, target: i32, offset: i32, size: i32, data: Option<&dyn Buffer>) {  }
    /// `int glCheckFramebufferStatus(int target)`
    fn gl_check_framebuffer_status(&mut self, target: i32) -> i32 { GL_FRAMEBUFFER_COMPLETE }
    /// `void glCompileShader(int shader)`
    fn gl_compile_shader(&mut self, shader: i32) {  }
    /// `int glCreateProgram()`
    fn gl_create_program(&mut self) -> i32 { 0 }
    /// `int glCreateShader(int type)`
    fn gl_create_shader(&mut self, type_: i32) -> i32 { 0 }
    /// `void glDeleteBuffer(int buffer)`
    fn gl_delete_buffer(&mut self, buffer: i32) {  }
    /// `void glDeleteFramebuffer(int framebuffer)`
    fn gl_delete_framebuffer(&mut self, framebuffer: i32) {  }
    /// `void glDeleteProgram(int program)`
    fn gl_delete_program(&mut self, program: i32) {  }
    /// `void glDeleteRenderbuffer(int renderbuffer)`
    fn gl_delete_renderbuffer(&mut self, renderbuffer: i32) {  }
    /// `void glDeleteShader(int shader)`
    fn gl_delete_shader(&mut self, shader: i32) {  }
    /// `void glDetachShader(int program, int shader)`
    fn gl_detach_shader(&mut self, program: i32, shader: i32) {  }
    /// `void glDisableVertexAttribArray(int index)`
    fn gl_disable_vertex_attrib_array(&mut self, index: i32) {  }
    /// `void glDrawElements(int mode, int count, int type, int indices)`
    fn gl_draw_elements_offset(&mut self, mode: i32, count: i32, type_: i32, indices: i32) {  }
    /// `void glEnableVertexAttribArray(int index)`
    fn gl_enable_vertex_attrib_array(&mut self, index: i32) {  }
    /// `void glFramebufferRenderbuffer(int target, int attachment, int renderbuffertarget, int renderbuffer)`
    fn gl_framebuffer_renderbuffer(&mut self, target: i32, attachment: i32, renderbuffertarget: i32, renderbuffer: i32) {  }
    /// `void glFramebufferTexture2D(int target, int attachment, int textarget, int texture, int level)`
    fn gl_framebuffer_texture2d(&mut self, target: i32, attachment: i32, textarget: i32, texture: i32, level: i32) {  }
    /// `int glGenBuffer()`
    fn gl_gen_buffer(&mut self) -> i32 { 0 }
    /// `void glGenerateMipmap(int target)`
    fn gl_generate_mipmap(&mut self, target: i32) {  }
    /// `int glGenFramebuffer()`
    fn gl_gen_framebuffer(&mut self) -> i32 { 0 }
    /// `int glGenRenderbuffer()`
    fn gl_gen_renderbuffer(&mut self) -> i32 { 0 }
    /// `String glGetActiveAttrib(int program, int index, IntBuffer size, IntBuffer type)`
    fn gl_get_active_attrib(&mut self, program: i32, index: i32, size: &IntBuffer, type_: &IntBuffer) -> Option<String> { None }
    /// `String glGetActiveUniform(int program, int index, IntBuffer size, IntBuffer type)`
    fn gl_get_active_uniform(&mut self, program: i32, index: i32, size: &IntBuffer, type_: &IntBuffer) -> Option<String> { None }
    /// `int glGetAttribLocation(int program, String name)`
    fn gl_get_attrib_location(&mut self, program: i32, name: &str) -> i32 { 0 }
    /// `void glGetBooleanv(int pname, Buffer params)`
    fn gl_get_booleanv(&mut self, pname: i32, params: Option<&dyn Buffer>) {  }
    /// `void glGetBufferParameteriv(int target, int pname, IntBuffer params)`
    fn gl_get_buffer_parameteriv(&mut self, target: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glGetFloatv(int pname, FloatBuffer params)`
    fn gl_get_floatv(&mut self, pname: i32, params: &FloatBuffer) {  }
    /// `void glGetFramebufferAttachmentParameteriv(int target, int attachment, int pname, IntBuffer params)`
    fn gl_get_framebuffer_attachment_parameteriv(&mut self, target: i32, attachment: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glGetProgramiv(int program, int pname, IntBuffer params)`
    fn gl_get_programiv(&mut self, program: i32, pname: i32, params: &IntBuffer) {  }
    /// `String glGetProgramInfoLog(int program)`
    fn gl_get_program_info_log(&mut self, program: i32) -> Option<String> { None }
    /// `void glGetRenderbufferParameteriv(int target, int pname, IntBuffer params)`
    fn gl_get_renderbuffer_parameteriv(&mut self, target: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glGetShaderiv(int shader, int pname, IntBuffer params)`
    fn gl_get_shaderiv(&mut self, shader: i32, pname: i32, params: &IntBuffer) {  }
    /// `String glGetShaderInfoLog(int shader)`
    fn gl_get_shader_info_log(&mut self, shader: i32) -> Option<String> { None }
    /// `void glGetShaderPrecisionFormat(int shadertype, int precisiontype, IntBuffer range, IntBuffer precision)`
    fn gl_get_shader_precision_format(&mut self, shadertype: i32, precisiontype: i32, range: &IntBuffer, precision: &IntBuffer) {  }
    /// `void glGetTexParameterfv(int target, int pname, FloatBuffer params)`
    fn gl_get_tex_parameterfv(&mut self, target: i32, pname: i32, params: &FloatBuffer) {  }
    /// `void glGetTexParameteriv(int target, int pname, IntBuffer params)`
    fn gl_get_tex_parameteriv(&mut self, target: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glGetUniformfv(int program, int location, FloatBuffer params)`
    fn gl_get_uniformfv(&mut self, program: i32, location: i32, params: &FloatBuffer) {  }
    /// `void glGetUniformiv(int program, int location, IntBuffer params)`
    fn gl_get_uniformiv(&mut self, program: i32, location: i32, params: &IntBuffer) {  }
    /// `int glGetUniformLocation(int program, String name)`
    fn gl_get_uniform_location(&mut self, program: i32, name: &str) -> i32 { 0 }
    /// `void glGetVertexAttribfv(int index, int pname, FloatBuffer params)`
    fn gl_get_vertex_attribfv(&mut self, index: i32, pname: i32, params: &FloatBuffer) {  }
    /// `void glGetVertexAttribiv(int index, int pname, IntBuffer params)`
    fn gl_get_vertex_attribiv(&mut self, index: i32, pname: i32, params: &IntBuffer) {  }
    /// `boolean glIsBuffer(int buffer)`
    fn gl_is_buffer(&mut self, buffer: i32) -> bool { false }
    /// `boolean glIsEnabled(int cap)`
    fn gl_is_enabled(&mut self, cap: i32) -> bool { false }
    /// `boolean glIsFramebuffer(int framebuffer)`
    fn gl_is_framebuffer(&mut self, framebuffer: i32) -> bool { false }
    /// `boolean glIsProgram(int program)`
    fn gl_is_program(&mut self, program: i32) -> bool { false }
    /// `boolean glIsRenderbuffer(int renderbuffer)`
    fn gl_is_renderbuffer(&mut self, renderbuffer: i32) -> bool { false }
    /// `boolean glIsShader(int shader)`
    fn gl_is_shader(&mut self, shader: i32) -> bool { false }
    /// `boolean glIsTexture(int texture)`
    fn gl_is_texture(&mut self, texture: i32) -> bool { false }
    /// `void glLinkProgram(int program)`
    fn gl_link_program(&mut self, program: i32) {  }
    /// `void glReleaseShaderCompiler()`
    fn gl_release_shader_compiler(&mut self) {  }
    /// `void glRenderbufferStorage(int target, int internalformat, int width, int height)`
    fn gl_renderbuffer_storage(&mut self, target: i32, internalformat: i32, width: i32, height: i32) {  }
    /// `void glSampleCoverage(float value, boolean invert)`
    fn gl_sample_coverage(&mut self, value: f32, invert: bool) {  }
    /// `void glShaderSource(int shader, String string)`
    fn gl_shader_source(&mut self, shader: i32, string: &str) {  }
    /// `void glStencilFuncSeparate(int face, int func, int ref, int mask)`
    fn gl_stencil_func_separate(&mut self, face: i32, func: i32, ref_: i32, mask: i32) {  }
    /// `void glStencilMaskSeparate(int face, int mask)`
    fn gl_stencil_mask_separate(&mut self, face: i32, mask: i32) {  }
    /// `void glStencilOpSeparate(int face, int fail, int zfail, int zpass)`
    fn gl_stencil_op_separate(&mut self, face: i32, fail: i32, zfail: i32, zpass: i32) {  }
    /// `void glTexParameterfv(int target, int pname, FloatBuffer params)`
    fn gl_tex_parameterfv(&mut self, target: i32, pname: i32, params: &FloatBuffer) {  }
    /// `void glTexParameteri(int target, int pname, int param)`
    fn gl_tex_parameteri(&mut self, target: i32, pname: i32, param: i32) {  }
    /// `void glTexParameteriv(int target, int pname, IntBuffer params)`
    fn gl_tex_parameteriv(&mut self, target: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glUniform1f(int location, float x)`
    fn gl_uniform1f(&mut self, location: i32, x: f32) {  }
    /// `void glUniform1fv(int location, int count, FloatBuffer v)`
    fn gl_uniform1fv(&mut self, location: i32, count: i32, v: &FloatBuffer) {  }
    /// `void glUniform1fv(int location, int count, float[] v, int offset)`
    fn gl_uniform1fv_array(&mut self, location: i32, count: i32, v: &[f32], offset: i32) {  }
    /// `void glUniform1i(int location, int x)`
    fn gl_uniform1i(&mut self, location: i32, x: i32) {  }
    /// `void glUniform1iv(int location, int count, IntBuffer v)`
    fn gl_uniform1iv(&mut self, location: i32, count: i32, v: &IntBuffer) {  }
    /// `void glUniform1iv(int location, int count, int[] v, int offset)`
    fn gl_uniform1iv_array(&mut self, location: i32, count: i32, v: &[i32], offset: i32) {  }
    /// `void glUniform2f(int location, float x, float y)`
    fn gl_uniform2f(&mut self, location: i32, x: f32, y: f32) {  }
    /// `void glUniform2fv(int location, int count, FloatBuffer v)`
    fn gl_uniform2fv(&mut self, location: i32, count: i32, v: &FloatBuffer) {  }
    /// `void glUniform2fv(int location, int count, float[] v, int offset)`
    fn gl_uniform2fv_array(&mut self, location: i32, count: i32, v: &[f32], offset: i32) {  }
    /// `void glUniform2i(int location, int x, int y)`
    fn gl_uniform2i(&mut self, location: i32, x: i32, y: i32) {  }
    /// `void glUniform2iv(int location, int count, IntBuffer v)`
    fn gl_uniform2iv(&mut self, location: i32, count: i32, v: &IntBuffer) {  }
    /// `void glUniform2iv(int location, int count, int[] v, int offset)`
    fn gl_uniform2iv_array(&mut self, location: i32, count: i32, v: &[i32], offset: i32) {  }
    /// `void glUniform3f(int location, float x, float y, float z)`
    fn gl_uniform3f(&mut self, location: i32, x: f32, y: f32, z: f32) {  }
    /// `void glUniform3fv(int location, int count, FloatBuffer v)`
    fn gl_uniform3fv(&mut self, location: i32, count: i32, v: &FloatBuffer) {  }
    /// `void glUniform3fv(int location, int count, float[] v, int offset)`
    fn gl_uniform3fv_array(&mut self, location: i32, count: i32, v: &[f32], offset: i32) {  }
    /// `void glUniform3i(int location, int x, int y, int z)`
    fn gl_uniform3i(&mut self, location: i32, x: i32, y: i32, z: i32) {  }
    /// `void glUniform3iv(int location, int count, IntBuffer v)`
    fn gl_uniform3iv(&mut self, location: i32, count: i32, v: &IntBuffer) {  }
    /// `void glUniform3iv(int location, int count, int[] v, int offset)`
    fn gl_uniform3iv_array(&mut self, location: i32, count: i32, v: &[i32], offset: i32) {  }
    /// `void glUniform4f(int location, float x, float y, float z, float w)`
    fn gl_uniform4f(&mut self, location: i32, x: f32, y: f32, z: f32, w: f32) {  }
    /// `void glUniform4fv(int location, int count, FloatBuffer v)`
    fn gl_uniform4fv(&mut self, location: i32, count: i32, v: &FloatBuffer) {  }
    /// `void glUniform4fv(int location, int count, float[] v, int offset)`
    fn gl_uniform4fv_array(&mut self, location: i32, count: i32, v: &[f32], offset: i32) {  }
    /// `void glUniform4i(int location, int x, int y, int z, int w)`
    fn gl_uniform4i(&mut self, location: i32, x: i32, y: i32, z: i32, w: i32) {  }
    /// `void glUniform4iv(int location, int count, IntBuffer v)`
    fn gl_uniform4iv(&mut self, location: i32, count: i32, v: &IntBuffer) {  }
    /// `void glUniform4iv(int location, int count, int[] v, int offset)`
    fn gl_uniform4iv_array(&mut self, location: i32, count: i32, v: &[i32], offset: i32) {  }
    /// `void glUniformMatrix2fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix2fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glUniformMatrix2fv(int location, int count, boolean transpose, float[] value, int offset)`
    fn gl_uniform_matrix2fv_array(&mut self, location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {  }
    /// `void glUniformMatrix3fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix3fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glUniformMatrix3fv(int location, int count, boolean transpose, float[] value, int offset)`
    fn gl_uniform_matrix3fv_array(&mut self, location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {  }
    /// `void glUniformMatrix4fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix4fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glUniformMatrix4fv(int location, int count, boolean transpose, float[] value, int offset)`
    fn gl_uniform_matrix4fv_array(&mut self, location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {  }
    /// `void glUseProgram(int program)`
    fn gl_use_program(&mut self, program: i32) {  }
    /// `void glValidateProgram(int program)`
    fn gl_validate_program(&mut self, program: i32) {  }
    /// `void glVertexAttrib1f(int indx, float x)`
    fn gl_vertex_attrib1f(&mut self, indx: i32, x: f32) {  }
    /// `void glVertexAttrib1fv(int indx, FloatBuffer values)`
    fn gl_vertex_attrib1fv(&mut self, indx: i32, values: &FloatBuffer) {  }
    /// `void glVertexAttrib2f(int indx, float x, float y)`
    fn gl_vertex_attrib2f(&mut self, indx: i32, x: f32, y: f32) {  }
    /// `void glVertexAttrib2fv(int indx, FloatBuffer values)`
    fn gl_vertex_attrib2fv(&mut self, indx: i32, values: &FloatBuffer) {  }
    /// `void glVertexAttrib3f(int indx, float x, float y, float z)`
    fn gl_vertex_attrib3f(&mut self, indx: i32, x: f32, y: f32, z: f32) {  }
    /// `void glVertexAttrib3fv(int indx, FloatBuffer values)`
    fn gl_vertex_attrib3fv(&mut self, indx: i32, values: &FloatBuffer) {  }
    /// `void glVertexAttrib4f(int indx, float x, float y, float z, float w)`
    fn gl_vertex_attrib4f(&mut self, indx: i32, x: f32, y: f32, z: f32, w: f32) {  }
    /// `void glVertexAttrib4fv(int indx, FloatBuffer values)`
    fn gl_vertex_attrib4fv(&mut self, indx: i32, values: &FloatBuffer) {  }
    /// In OpenGl core profiles (3.1+), passing a pointer to client memory is not valid.
    /// In 3.0 and later, use the other version of this function instead, pass a zero-based
    /// offset which references the buffer currently bound to GL_ARRAY_BUFFER.
    /// `void glVertexAttribPointer(int indx, int size, int type, boolean normalized, int stride, Buffer ptr)`
    fn gl_vertex_attrib_pointer(&mut self, indx: i32, size: i32, type_: i32, normalized: bool, stride: i32, ptr: Option<&dyn Buffer>) {  }
    /// `void glVertexAttribPointer(int indx, int size, int type, boolean normalized, int stride, int ptr)`
    fn gl_vertex_attrib_pointer_offset(&mut self, indx: i32, size: i32, type_: i32, normalized: bool, stride: i32, ptr: i32) {  }
}
