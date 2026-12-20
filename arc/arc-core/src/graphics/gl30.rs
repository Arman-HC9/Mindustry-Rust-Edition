// port of: Arc-160.8/arc-core/src/arc/graphics/GL30.java

//! Interface wrapping all the methods of OpenGL ES 3.0.
//!
//! Port notes: the Java interface constants are module-level `GL_*` constants. Methods are
//! snake_case (`glBindTexture` → `gl_bind_texture`); Java overloads get suffixes: the `Buffer`
//! variant keeps the name, the `int offset` variant is `_offset`, the `float[]`/`int[]` variant is `_array`.
//! `java.nio.Buffer` arguments are `Option<&dyn Buffer>` (`null` → `None`); `String` results are
//! `Option<String>`. Default method bodies are the no-op behaviour of `arc.mock.MockGL20` (return
//! 0 / false / null, `glCheckFramebufferStatus` → `GL_FRAMEBUFFER_COMPLETE`), so a headless or
//! recording GL only overrides what it needs; the real backend (glow) overrides everything.

#![allow(unused_variables)]

use crate::rt::nio::ByteBuffer;
use crate::rt::nio_typed::{Buffer, FloatBuffer, IntBuffer, LongBuffer};
use crate::graphics::gl20::*;

pub const GL_READ_BUFFER: i32 = 0x0C02;
pub const GL_UNPACK_ROW_LENGTH: i32 = 0x0CF2;
pub const GL_UNPACK_SKIP_ROWS: i32 = 0x0CF3;
pub const GL_UNPACK_SKIP_PIXELS: i32 = 0x0CF4;
pub const GL_PACK_ROW_LENGTH: i32 = 0x0D02;
pub const GL_PACK_SKIP_ROWS: i32 = 0x0D03;
pub const GL_PACK_SKIP_PIXELS: i32 = 0x0D04;
pub const GL_COLOR: i32 = 0x1800;
pub const GL_DEPTH: i32 = 0x1801;
pub const GL_STENCIL: i32 = 0x1802;
pub const GL_RED: i32 = 0x1903;
pub const GL_RGB8: i32 = 0x8051;
pub const GL_RGBA8: i32 = 0x8058;
pub const GL_RGB10_A2: i32 = 0x8059;
pub const GL_TEXTURE_BINDING_3D: i32 = 0x806A;
pub const GL_UNPACK_SKIP_IMAGES: i32 = 0x806D;
pub const GL_UNPACK_IMAGE_HEIGHT: i32 = 0x806E;
pub const GL_TEXTURE_3D: i32 = 0x806F;
pub const GL_TEXTURE_WRAP_R: i32 = 0x8072;
pub const GL_MAX_3D_TEXTURE_SIZE: i32 = 0x8073;
pub const GL_UNSIGNED_INT_2_10_10_10_REV: i32 = 0x8368;
pub const GL_MAX_ELEMENTS_VERTICES: i32 = 0x80E8;
pub const GL_MAX_ELEMENTS_INDICES: i32 = 0x80E9;
pub const GL_TEXTURE_MIN_LOD: i32 = 0x813A;
pub const GL_TEXTURE_MAX_LOD: i32 = 0x813B;
pub const GL_TEXTURE_BASE_LEVEL: i32 = 0x813C;
pub const GL_TEXTURE_MAX_LEVEL: i32 = 0x813D;
pub const GL_MIN: i32 = 0x8007;
pub const GL_MAX: i32 = 0x8008;
pub const GL_DEPTH_COMPONENT24: i32 = 0x81A6;
pub const GL_MAX_TEXTURE_LOD_BIAS: i32 = 0x84FD;
pub const GL_TEXTURE_COMPARE_MODE: i32 = 0x884C;
pub const GL_TEXTURE_COMPARE_FUNC: i32 = 0x884D;
pub const GL_CURRENT_QUERY: i32 = 0x8865;
pub const GL_QUERY_RESULT: i32 = 0x8866;
pub const GL_QUERY_RESULT_AVAILABLE: i32 = 0x8867;
pub const GL_BUFFER_MAPPED: i32 = 0x88BC;
pub const GL_BUFFER_MAP_POINTER: i32 = 0x88BD;
pub const GL_STREAM_READ: i32 = 0x88E1;
pub const GL_STREAM_COPY: i32 = 0x88E2;
pub const GL_STATIC_READ: i32 = 0x88E5;
pub const GL_STATIC_COPY: i32 = 0x88E6;
pub const GL_DYNAMIC_READ: i32 = 0x88E9;
pub const GL_DYNAMIC_COPY: i32 = 0x88EA;
pub const GL_MAX_DRAW_BUFFERS: i32 = 0x8824;
pub const GL_DRAW_BUFFER0: i32 = 0x8825;
pub const GL_DRAW_BUFFER1: i32 = 0x8826;
pub const GL_DRAW_BUFFER2: i32 = 0x8827;
pub const GL_DRAW_BUFFER3: i32 = 0x8828;
pub const GL_DRAW_BUFFER4: i32 = 0x8829;
pub const GL_DRAW_BUFFER5: i32 = 0x882A;
pub const GL_DRAW_BUFFER6: i32 = 0x882B;
pub const GL_DRAW_BUFFER7: i32 = 0x882C;
pub const GL_DRAW_BUFFER8: i32 = 0x882D;
pub const GL_DRAW_BUFFER9: i32 = 0x882E;
pub const GL_DRAW_BUFFER10: i32 = 0x882F;
pub const GL_DRAW_BUFFER11: i32 = 0x8830;
pub const GL_DRAW_BUFFER12: i32 = 0x8831;
pub const GL_DRAW_BUFFER13: i32 = 0x8832;
pub const GL_DRAW_BUFFER14: i32 = 0x8833;
pub const GL_DRAW_BUFFER15: i32 = 0x8834;
pub const GL_MAX_FRAGMENT_UNIFORM_COMPONENTS: i32 = 0x8B49;
pub const GL_MAX_VERTEX_UNIFORM_COMPONENTS: i32 = 0x8B4A;
pub const GL_SAMPLER_3D: i32 = 0x8B5F;
pub const GL_SAMPLER_2D_SHADOW: i32 = 0x8B62;
pub const GL_FRAGMENT_SHADER_DERIVATIVE_HINT: i32 = 0x8B8B;
pub const GL_PIXEL_PACK_BUFFER: i32 = 0x88EB;
pub const GL_PIXEL_UNPACK_BUFFER: i32 = 0x88EC;
pub const GL_PIXEL_PACK_BUFFER_BINDING: i32 = 0x88ED;
pub const GL_PIXEL_UNPACK_BUFFER_BINDING: i32 = 0x88EF;
pub const GL_FLOAT_MAT2x3: i32 = 0x8B65;
pub const GL_FLOAT_MAT2x4: i32 = 0x8B66;
pub const GL_FLOAT_MAT3x2: i32 = 0x8B67;
pub const GL_FLOAT_MAT3x4: i32 = 0x8B68;
pub const GL_FLOAT_MAT4x2: i32 = 0x8B69;
pub const GL_FLOAT_MAT4x3: i32 = 0x8B6A;
pub const GL_SRGB: i32 = 0x8C40;
pub const GL_SRGB8: i32 = 0x8C41;
pub const GL_SRGB8_ALPHA8: i32 = 0x8C43;
pub const GL_COMPARE_REF_TO_TEXTURE: i32 = 0x884E;
pub const GL_MAJOR_VERSION: i32 = 0x821B;
pub const GL_MINOR_VERSION: i32 = 0x821C;
pub const GL_NUM_EXTENSIONS: i32 = 0x821D;
pub const GL_RGBA32F: i32 = 0x8814;
pub const GL_RGB32F: i32 = 0x8815;
pub const GL_RGBA16F: i32 = 0x881A;
pub const GL_RGB16F: i32 = 0x881B;
pub const GL_VERTEX_ATTRIB_ARRAY_INTEGER: i32 = 0x88FD;
pub const GL_MAX_ARRAY_TEXTURE_LAYERS: i32 = 0x88FF;
pub const GL_MIN_PROGRAM_TEXEL_OFFSET: i32 = 0x8904;
pub const GL_MAX_PROGRAM_TEXEL_OFFSET: i32 = 0x8905;
pub const GL_MAX_VARYING_COMPONENTS: i32 = 0x8B4B;
pub const GL_TEXTURE_2D_ARRAY: i32 = 0x8C1A;
pub const GL_TEXTURE_BINDING_2D_ARRAY: i32 = 0x8C1D;
pub const GL_R11F_G11F_B10F: i32 = 0x8C3A;
pub const GL_UNSIGNED_INT_10F_11F_11F_REV: i32 = 0x8C3B;
pub const GL_RGB9_E5: i32 = 0x8C3D;
pub const GL_UNSIGNED_INT_5_9_9_9_REV: i32 = 0x8C3E;
pub const GL_TRANSFORM_FEEDBACK_VARYING_MAX_LENGTH: i32 = 0x8C76;
pub const GL_TRANSFORM_FEEDBACK_BUFFER_MODE: i32 = 0x8C7F;
pub const GL_MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS: i32 = 0x8C80;
pub const GL_TRANSFORM_FEEDBACK_VARYINGS: i32 = 0x8C83;
pub const GL_TRANSFORM_FEEDBACK_BUFFER_START: i32 = 0x8C84;
pub const GL_TRANSFORM_FEEDBACK_BUFFER_SIZE: i32 = 0x8C85;
pub const GL_TRANSFORM_FEEDBACK_PRIMITIVES_WRITTEN: i32 = 0x8C88;
pub const GL_RASTERIZER_DISCARD: i32 = 0x8C89;
pub const GL_MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS: i32 = 0x8C8A;
pub const GL_MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS: i32 = 0x8C8B;
pub const GL_INTERLEAVED_ATTRIBS: i32 = 0x8C8C;
pub const GL_SEPARATE_ATTRIBS: i32 = 0x8C8D;
pub const GL_TRANSFORM_FEEDBACK_BUFFER: i32 = 0x8C8E;
pub const GL_TRANSFORM_FEEDBACK_BUFFER_BINDING: i32 = 0x8C8F;
pub const GL_RGBA32UI: i32 = 0x8D70;
pub const GL_RGB32UI: i32 = 0x8D71;
pub const GL_RGBA16UI: i32 = 0x8D76;
pub const GL_RGB16UI: i32 = 0x8D77;
pub const GL_RGBA8UI: i32 = 0x8D7C;
pub const GL_RGB8UI: i32 = 0x8D7D;
pub const GL_RGBA32I: i32 = 0x8D82;
pub const GL_RGB32I: i32 = 0x8D83;
pub const GL_RGBA16I: i32 = 0x8D88;
pub const GL_RGB16I: i32 = 0x8D89;
pub const GL_RGBA8I: i32 = 0x8D8E;
pub const GL_RGB8I: i32 = 0x8D8F;
pub const GL_RED_INTEGER: i32 = 0x8D94;
pub const GL_RGB_INTEGER: i32 = 0x8D98;
pub const GL_RGBA_INTEGER: i32 = 0x8D99;
pub const GL_SAMPLER_2D_ARRAY: i32 = 0x8DC1;
pub const GL_SAMPLER_2D_ARRAY_SHADOW: i32 = 0x8DC4;
pub const GL_SAMPLER_CUBE_SHADOW: i32 = 0x8DC5;
pub const GL_UNSIGNED_INT_VEC2: i32 = 0x8DC6;
pub const GL_UNSIGNED_INT_VEC3: i32 = 0x8DC7;
pub const GL_UNSIGNED_INT_VEC4: i32 = 0x8DC8;
pub const GL_INT_SAMPLER_2D: i32 = 0x8DCA;
pub const GL_INT_SAMPLER_3D: i32 = 0x8DCB;
pub const GL_INT_SAMPLER_CUBE: i32 = 0x8DCC;
pub const GL_INT_SAMPLER_2D_ARRAY: i32 = 0x8DCF;
pub const GL_UNSIGNED_INT_SAMPLER_2D: i32 = 0x8DD2;
pub const GL_UNSIGNED_INT_SAMPLER_3D: i32 = 0x8DD3;
pub const GL_UNSIGNED_INT_SAMPLER_CUBE: i32 = 0x8DD4;
pub const GL_UNSIGNED_INT_SAMPLER_2D_ARRAY: i32 = 0x8DD7;
pub const GL_BUFFER_ACCESS_FLAGS: i32 = 0x911F;
pub const GL_BUFFER_MAP_LENGTH: i32 = 0x9120;
pub const GL_BUFFER_MAP_OFFSET: i32 = 0x9121;
pub const GL_DEPTH_COMPONENT32F: i32 = 0x8CAC;
pub const GL_DEPTH32F_STENCIL8: i32 = 0x8CAD;
pub const GL_FLOAT_32_UNSIGNED_INT_24_8_REV: i32 = 0x8DAD;
pub const GL_FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING: i32 = 0x8210;
pub const GL_FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE: i32 = 0x8211;
pub const GL_FRAMEBUFFER_ATTACHMENT_RED_SIZE: i32 = 0x8212;
pub const GL_FRAMEBUFFER_ATTACHMENT_GREEN_SIZE: i32 = 0x8213;
pub const GL_FRAMEBUFFER_ATTACHMENT_BLUE_SIZE: i32 = 0x8214;
pub const GL_FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE: i32 = 0x8215;
pub const GL_FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE: i32 = 0x8216;
pub const GL_FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE: i32 = 0x8217;
pub const GL_FRAMEBUFFER_DEFAULT: i32 = 0x8218;
pub const GL_FRAMEBUFFER_UNDEFINED: i32 = 0x8219;
pub const GL_DEPTH_STENCIL_ATTACHMENT: i32 = 0x821A;
pub const GL_DEPTH_STENCIL: i32 = 0x84F9;
pub const GL_UNSIGNED_INT_24_8: i32 = 0x84FA;
pub const GL_DEPTH24_STENCIL8: i32 = 0x88F0;
pub const GL_UNSIGNED_NORMALIZED: i32 = 0x8C17;
pub const GL_DRAW_FRAMEBUFFER_BINDING: i32 = GL_FRAMEBUFFER_BINDING;
pub const GL_READ_FRAMEBUFFER: i32 = 0x8CA8;
pub const GL_DRAW_FRAMEBUFFER: i32 = 0x8CA9;
pub const GL_READ_FRAMEBUFFER_BINDING: i32 = 0x8CAA;
pub const GL_RENDERBUFFER_SAMPLES: i32 = 0x8CAB;
pub const GL_FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER: i32 = 0x8CD4;
pub const GL_MAX_COLOR_ATTACHMENTS: i32 = 0x8CDF;
pub const GL_COLOR_ATTACHMENT1: i32 = 0x8CE1;
pub const GL_COLOR_ATTACHMENT2: i32 = 0x8CE2;
pub const GL_COLOR_ATTACHMENT3: i32 = 0x8CE3;
pub const GL_COLOR_ATTACHMENT4: i32 = 0x8CE4;
pub const GL_COLOR_ATTACHMENT5: i32 = 0x8CE5;
pub const GL_COLOR_ATTACHMENT6: i32 = 0x8CE6;
pub const GL_COLOR_ATTACHMENT7: i32 = 0x8CE7;
pub const GL_COLOR_ATTACHMENT8: i32 = 0x8CE8;
pub const GL_COLOR_ATTACHMENT9: i32 = 0x8CE9;
pub const GL_COLOR_ATTACHMENT10: i32 = 0x8CEA;
pub const GL_COLOR_ATTACHMENT11: i32 = 0x8CEB;
pub const GL_COLOR_ATTACHMENT12: i32 = 0x8CEC;
pub const GL_COLOR_ATTACHMENT13: i32 = 0x8CED;
pub const GL_COLOR_ATTACHMENT14: i32 = 0x8CEE;
pub const GL_COLOR_ATTACHMENT15: i32 = 0x8CEF;
pub const GL_FRAMEBUFFER_INCOMPLETE_MULTISAMPLE: i32 = 0x8D56;
pub const GL_MAX_SAMPLES: i32 = 0x8D57;
pub const GL_HALF_FLOAT: i32 = 0x140B;
pub const GL_MAP_READ_BIT: i32 = 0x0001;
pub const GL_MAP_WRITE_BIT: i32 = 0x0002;
pub const GL_MAP_INVALIDATE_RANGE_BIT: i32 = 0x0004;
pub const GL_MAP_INVALIDATE_BUFFER_BIT: i32 = 0x0008;
pub const GL_MAP_FLUSH_EXPLICIT_BIT: i32 = 0x0010;
pub const GL_MAP_UNSYNCHRONIZED_BIT: i32 = 0x0020;
pub const GL_RG: i32 = 0x8227;
pub const GL_RG_INTEGER: i32 = 0x8228;
pub const GL_R8: i32 = 0x8229;
pub const GL_RG8: i32 = 0x822B;
pub const GL_R16F: i32 = 0x822D;
pub const GL_R32F: i32 = 0x822E;
pub const GL_RG16F: i32 = 0x822F;
pub const GL_RG32F: i32 = 0x8230;
pub const GL_R8I: i32 = 0x8231;
pub const GL_R8UI: i32 = 0x8232;
pub const GL_R16I: i32 = 0x8233;
pub const GL_R16UI: i32 = 0x8234;
pub const GL_R32I: i32 = 0x8235;
pub const GL_R32UI: i32 = 0x8236;
pub const GL_RG8I: i32 = 0x8237;
pub const GL_RG8UI: i32 = 0x8238;
pub const GL_RG16I: i32 = 0x8239;
pub const GL_RG16UI: i32 = 0x823A;
pub const GL_RG32I: i32 = 0x823B;
pub const GL_RG32UI: i32 = 0x823C;
pub const GL_VERTEX_ARRAY_BINDING: i32 = 0x85B5;
pub const GL_R8_SNORM: i32 = 0x8F94;
pub const GL_RG8_SNORM: i32 = 0x8F95;
pub const GL_RGB8_SNORM: i32 = 0x8F96;
pub const GL_RGBA8_SNORM: i32 = 0x8F97;
pub const GL_SIGNED_NORMALIZED: i32 = 0x8F9C;
pub const GL_PRIMITIVE_RESTART_FIXED_INDEX: i32 = 0x8D69;
pub const GL_COPY_READ_BUFFER: i32 = 0x8F36;
pub const GL_COPY_WRITE_BUFFER: i32 = 0x8F37;
pub const GL_COPY_READ_BUFFER_BINDING: i32 = GL_COPY_READ_BUFFER;
pub const GL_COPY_WRITE_BUFFER_BINDING: i32 = GL_COPY_WRITE_BUFFER;
pub const GL_UNIFORM_BUFFER: i32 = 0x8A11;
pub const GL_UNIFORM_BUFFER_BINDING: i32 = 0x8A28;
pub const GL_UNIFORM_BUFFER_START: i32 = 0x8A29;
pub const GL_UNIFORM_BUFFER_SIZE: i32 = 0x8A2A;
pub const GL_MAX_VERTEX_UNIFORM_BLOCKS: i32 = 0x8A2B;
pub const GL_MAX_FRAGMENT_UNIFORM_BLOCKS: i32 = 0x8A2D;
pub const GL_MAX_COMBINED_UNIFORM_BLOCKS: i32 = 0x8A2E;
pub const GL_MAX_UNIFORM_BUFFER_BINDINGS: i32 = 0x8A2F;
pub const GL_MAX_UNIFORM_BLOCK_SIZE: i32 = 0x8A30;
pub const GL_MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS: i32 = 0x8A31;
pub const GL_MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS: i32 = 0x8A33;
pub const GL_UNIFORM_BUFFER_OFFSET_ALIGNMENT: i32 = 0x8A34;
pub const GL_ACTIVE_UNIFORM_BLOCK_MAX_NAME_LENGTH: i32 = 0x8A35;
pub const GL_ACTIVE_UNIFORM_BLOCKS: i32 = 0x8A36;
pub const GL_UNIFORM_TYPE: i32 = 0x8A37;
pub const GL_UNIFORM_SIZE: i32 = 0x8A38;
pub const GL_UNIFORM_NAME_LENGTH: i32 = 0x8A39;
pub const GL_UNIFORM_BLOCK_INDEX: i32 = 0x8A3A;
pub const GL_UNIFORM_OFFSET: i32 = 0x8A3B;
pub const GL_UNIFORM_ARRAY_STRIDE: i32 = 0x8A3C;
pub const GL_UNIFORM_MATRIX_STRIDE: i32 = 0x8A3D;
pub const GL_UNIFORM_IS_ROW_MAJOR: i32 = 0x8A3E;
pub const GL_UNIFORM_BLOCK_BINDING: i32 = 0x8A3F;
pub const GL_UNIFORM_BLOCK_DATA_SIZE: i32 = 0x8A40;
pub const GL_UNIFORM_BLOCK_NAME_LENGTH: i32 = 0x8A41;
pub const GL_UNIFORM_BLOCK_ACTIVE_UNIFORMS: i32 = 0x8A42;
pub const GL_UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES: i32 = 0x8A43;
pub const GL_UNIFORM_BLOCK_REFERENCED_BY_VERTEX_SHADER: i32 = 0x8A44;
pub const GL_UNIFORM_BLOCK_REFERENCED_BY_FRAGMENT_SHADER: i32 = 0x8A46;
pub const GL_INVALID_INDEX: i32 = -1;
pub const GL_MAX_VERTEX_OUTPUT_COMPONENTS: i32 = 0x9122;
pub const GL_MAX_FRAGMENT_INPUT_COMPONENTS: i32 = 0x9125;
pub const GL_MAX_SERVER_WAIT_TIMEOUT: i32 = 0x9111;
pub const GL_OBJECT_TYPE: i32 = 0x9112;
pub const GL_SYNC_CONDITION: i32 = 0x9113;
pub const GL_SYNC_STATUS: i32 = 0x9114;
pub const GL_SYNC_FLAGS: i32 = 0x9115;
pub const GL_SYNC_FENCE: i32 = 0x9116;
pub const GL_SYNC_GPU_COMMANDS_COMPLETE: i32 = 0x9117;
pub const GL_UNSIGNALED: i32 = 0x9118;
pub const GL_SIGNALED: i32 = 0x9119;
pub const GL_ALREADY_SIGNALED: i32 = 0x911A;
pub const GL_TIMEOUT_EXPIRED: i32 = 0x911B;
pub const GL_CONDITION_SATISFIED: i32 = 0x911C;
pub const GL_WAIT_FAILED: i32 = 0x911D;
pub const GL_SYNC_FLUSH_COMMANDS_BIT: i32 = 0x00000001;
pub const GL_TIMEOUT_IGNORED: i64 = -1;
pub const GL_VERTEX_ATTRIB_ARRAY_DIVISOR: i32 = 0x88FE;
pub const GL_ANY_SAMPLES_PASSED: i32 = 0x8C2F;
pub const GL_ANY_SAMPLES_PASSED_CONSERVATIVE: i32 = 0x8D6A;
pub const GL_SAMPLER_BINDING: i32 = 0x8919;
pub const GL_RGB10_A2UI: i32 = 0x906F;
pub const GL_TEXTURE_SWIZZLE_R: i32 = 0x8E42;
pub const GL_TEXTURE_SWIZZLE_G: i32 = 0x8E43;
pub const GL_TEXTURE_SWIZZLE_B: i32 = 0x8E44;
pub const GL_TEXTURE_SWIZZLE_A: i32 = 0x8E45;
pub const GL_GREEN: i32 = 0x1904;
pub const GL_BLUE: i32 = 0x1905;
pub const GL_INT_2_10_10_10_REV: i32 = 0x8D9F;
pub const GL_TRANSFORM_FEEDBACK: i32 = 0x8E22;
pub const GL_TRANSFORM_FEEDBACK_PAUSED: i32 = 0x8E23;
pub const GL_TRANSFORM_FEEDBACK_ACTIVE: i32 = 0x8E24;
pub const GL_TRANSFORM_FEEDBACK_BINDING: i32 = 0x8E25;
pub const GL_PROGRAM_BINARY_RETRIEVABLE_HINT: i32 = 0x8257;
pub const GL_PROGRAM_BINARY_LENGTH: i32 = 0x8741;
pub const GL_NUM_PROGRAM_BINARY_FORMATS: i32 = 0x87FE;
pub const GL_PROGRAM_BINARY_FORMATS: i32 = 0x87FF;
pub const GL_COMPRESSED_R11_EAC: i32 = 0x9270;
pub const GL_COMPRESSED_SIGNED_R11_EAC: i32 = 0x9271;
pub const GL_COMPRESSED_RG11_EAC: i32 = 0x9272;
pub const GL_COMPRESSED_SIGNED_RG11_EAC: i32 = 0x9273;
pub const GL_COMPRESSED_RGB8_ETC2: i32 = 0x9274;
pub const GL_COMPRESSED_SRGB8_ETC2: i32 = 0x9275;
pub const GL_COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2: i32 = 0x9276;
pub const GL_COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2: i32 = 0x9277;
pub const GL_COMPRESSED_RGBA8_ETC2_EAC: i32 = 0x9278;
pub const GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC: i32 = 0x9279;
pub const GL_TEXTURE_IMMUTABLE_FORMAT: i32 = 0x912F;
pub const GL_MAX_ELEMENT_INDEX: i32 = 0x8D6B;
pub const GL_NUM_SAMPLE_COUNTS: i32 = 0x9380;
pub const GL_TEXTURE_IMMUTABLE_LEVELS: i32 = 0x82DF;

pub trait GL30: GL20 {
    /// `void glReadBuffer(int mode)`
    fn gl_read_buffer(&mut self, mode: i32) {  }
    /// `void glDrawRangeElements(int mode, int start, int end, int count, int type, Buffer indices)`
    fn gl_draw_range_elements(&mut self, mode: i32, start: i32, end: i32, count: i32, type_: i32, indices: Option<&dyn Buffer>) {  }
    /// `void glDrawRangeElements(int mode, int start, int end, int count, int type, int offset)`
    fn gl_draw_range_elements_offset(&mut self, mode: i32, start: i32, end: i32, count: i32, type_: i32, offset: i32) {  }
    /// `void glTexImage3D(int target, int level, int internalformat, int width, int height, int depth, int border, int format, int type, Buffer pixels)`
    fn gl_tex_image3d(&mut self, target: i32, level: i32, internalformat: i32, width: i32, height: i32, depth: i32, border: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {  }
    /// `void glTexImage3D(int target, int level, int internalformat, int width, int height, int depth, int border, int format, int type, int offset)`
    fn gl_tex_image3d_offset(&mut self, target: i32, level: i32, internalformat: i32, width: i32, height: i32, depth: i32, border: i32, format: i32, type_: i32, offset: i32) {  }
    /// `void glTexSubImage3D(int target, int level, int xoffset, int yoffset, int zoffset, int width, int height, int depth, int format, int type, Buffer pixels)`
    fn gl_tex_sub_image3d(&mut self, target: i32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {  }
    /// `void glTexSubImage3D(int target, int level, int xoffset, int yoffset, int zoffset, int width, int height, int depth, int format, int type, int offset)`
    fn gl_tex_sub_image3d_offset(&mut self, target: i32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: i32, type_: i32, offset: i32) {  }
    /// `void glCopyTexSubImage3D(int target, int level, int xoffset, int yoffset, int zoffset, int x, int y, int width, int height)`
    fn gl_copy_tex_sub_image3d(&mut self, target: i32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, x: i32, y: i32, width: i32, height: i32) {  }
    /// `void glGenQueries(int n, IntBuffer ids)`
    fn gl_gen_queries(&mut self, n: i32, ids: &IntBuffer) {  }
    /// `void glDeleteQueries(int n, IntBuffer ids)`
    fn gl_delete_queries(&mut self, n: i32, ids: &IntBuffer) {  }
    /// `boolean glIsQuery(int id)`
    fn gl_is_query(&mut self, id: i32) -> bool { false }
    /// `void glBeginQuery(int target, int id)`
    fn gl_begin_query(&mut self, target: i32, id: i32) {  }
    /// `void glEndQuery(int target)`
    fn gl_end_query(&mut self, target: i32) {  }
    /// `void glGetQueryiv(int target, int pname, IntBuffer params)`
    fn gl_get_queryiv(&mut self, target: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glGetQueryObjectuiv(int id, int pname, IntBuffer params)`
    fn gl_get_query_objectuiv(&mut self, id: i32, pname: i32, params: &IntBuffer) {  }
    /// `boolean glUnmapBuffer(int target)`
    fn gl_unmap_buffer(&mut self, target: i32) -> bool { false }
    /// `Buffer glGetBufferPointerv(int target, int pname)`
    fn gl_get_buffer_pointerv(&mut self, target: i32, pname: i32) -> Option<ByteBuffer> { None }
    /// `void glDrawBuffers(int n, IntBuffer bufs)`
    fn gl_draw_buffers(&mut self, n: i32, bufs: &IntBuffer) {  }
    /// `void glUniformMatrix2x3fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix2x3fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glUniformMatrix3x2fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix3x2fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glUniformMatrix2x4fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix2x4fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glUniformMatrix4x2fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix4x2fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glUniformMatrix3x4fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix3x4fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glUniformMatrix4x3fv(int location, int count, boolean transpose, FloatBuffer value)`
    fn gl_uniform_matrix4x3fv(&mut self, location: i32, count: i32, transpose: bool, value: &FloatBuffer) {  }
    /// `void glBlitFramebuffer(int srcX0, int srcY0, int srcX1, int srcY1, int dstX0, int dstY0, int dstX1, int dstY1, int mask, int filter)`
    fn gl_blit_framebuffer(&mut self, src_x0: i32, src_y0: i32, src_x1: i32, src_y1: i32, dst_x0: i32, dst_y0: i32, dst_x1: i32, dst_y1: i32, mask: i32, filter: i32) {  }
    /// `void glRenderbufferStorageMultisample(int target, int samples, int internalformat, int width, int height)`
    fn gl_renderbuffer_storage_multisample(&mut self, target: i32, samples: i32, internalformat: i32, width: i32, height: i32) {  }
    /// `void glFramebufferTextureLayer(int target, int attachment, int texture, int level, int layer)`
    fn gl_framebuffer_texture_layer(&mut self, target: i32, attachment: i32, texture: i32, level: i32, layer: i32) {  }
    /// `void glFlushMappedBufferRange(int target, int offset, int length)`
    fn gl_flush_mapped_buffer_range(&mut self, target: i32, offset: i32, length: i32) {  }
    /// `void glBindVertexArray(int array)`
    fn gl_bind_vertex_array(&mut self, array: i32) {  }
    /// `void glDeleteVertexArrays(int n, IntBuffer arrays)`
    fn gl_delete_vertex_arrays(&mut self, n: i32, arrays: &IntBuffer) {  }
    /// `void glGenVertexArrays(int n, IntBuffer arrays)`
    fn gl_gen_vertex_arrays(&mut self, n: i32, arrays: &IntBuffer) {  }
    /// `boolean glIsVertexArray(int array)`
    fn gl_is_vertex_array(&mut self, array: i32) -> bool { false }
    /// `void glBeginTransformFeedback(int primitiveMode)`
    fn gl_begin_transform_feedback(&mut self, primitive_mode: i32) {  }
    /// `void glEndTransformFeedback()`
    fn gl_end_transform_feedback(&mut self) {  }
    /// `void glBindBufferRange(int target, int index, int buffer, int offset, int size)`
    fn gl_bind_buffer_range(&mut self, target: i32, index: i32, buffer: i32, offset: i32, size: i32) {  }
    /// `void glBindBufferBase(int target, int index, int buffer)`
    fn gl_bind_buffer_base(&mut self, target: i32, index: i32, buffer: i32) {  }
    /// `void glTransformFeedbackVaryings(int program, String[] varyings, int bufferMode)`
    fn gl_transform_feedback_varyings(&mut self, program: i32, varyings: &[&str], buffer_mode: i32) {  }
    /// `void glVertexAttribIPointer(int index, int size, int type, int stride, int offset)`
    fn gl_vertex_attrib_i_pointer(&mut self, index: i32, size: i32, type_: i32, stride: i32, offset: i32) {  }
    /// `void glGetVertexAttribIiv(int index, int pname, IntBuffer params)`
    fn gl_get_vertex_attrib_iiv(&mut self, index: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glGetVertexAttribIuiv(int index, int pname, IntBuffer params)`
    fn gl_get_vertex_attrib_iuiv(&mut self, index: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glVertexAttribI4i(int index, int x, int y, int z, int w)`
    fn gl_vertex_attrib_i4i(&mut self, index: i32, x: i32, y: i32, z: i32, w: i32) {  }
    /// `void glVertexAttribI4ui(int index, int x, int y, int z, int w)`
    fn gl_vertex_attrib_i4ui(&mut self, index: i32, x: i32, y: i32, z: i32, w: i32) {  }
    /// `void glGetUniformuiv(int program, int location, IntBuffer params)`
    fn gl_get_uniformuiv(&mut self, program: i32, location: i32, params: &IntBuffer) {  }
    /// `int glGetFragDataLocation(int program, String name)`
    fn gl_get_frag_data_location(&mut self, program: i32, name: &str) -> i32 { 0 }
    /// `void glUniform1uiv(int location, int count, IntBuffer value)`
    fn gl_uniform1uiv(&mut self, location: i32, count: i32, value: &IntBuffer) {  }
    /// `void glUniform3uiv(int location, int count, IntBuffer value)`
    fn gl_uniform3uiv(&mut self, location: i32, count: i32, value: &IntBuffer) {  }
    /// `void glUniform4uiv(int location, int count, IntBuffer value)`
    fn gl_uniform4uiv(&mut self, location: i32, count: i32, value: &IntBuffer) {  }
    /// `void glClearBufferiv(int buffer, int drawbuffer, IntBuffer value)`
    fn gl_clear_bufferiv(&mut self, buffer: i32, drawbuffer: i32, value: &IntBuffer) {  }
    /// `void glClearBufferuiv(int buffer, int drawbuffer, IntBuffer value)`
    fn gl_clear_bufferuiv(&mut self, buffer: i32, drawbuffer: i32, value: &IntBuffer) {  }
    /// `void glClearBufferfv(int buffer, int drawbuffer, FloatBuffer value)`
    fn gl_clear_bufferfv(&mut self, buffer: i32, drawbuffer: i32, value: &FloatBuffer) {  }
    /// `void glClearBufferfi(int buffer, int drawbuffer, float depth, int stencil)`
    fn gl_clear_bufferfi(&mut self, buffer: i32, drawbuffer: i32, depth: f32, stencil: i32) {  }
    /// `String glGetStringi(int name, int index)`
    fn gl_get_stringi(&mut self, name: i32, index: i32) -> Option<String> { None }
    /// `void glCopyBufferSubData(int readTarget, int writeTarget, int readOffset, int writeOffset, int size)`
    fn gl_copy_buffer_sub_data(&mut self, read_target: i32, write_target: i32, read_offset: i32, write_offset: i32, size: i32) {  }
    /// `void glGetUniformIndices(int program, String[] uniformNames, IntBuffer uniformIndices)`
    fn gl_get_uniform_indices(&mut self, program: i32, uniform_names: &[&str], uniform_indices: &IntBuffer) {  }
    /// `void glGetActiveUniformsiv(int program, int uniformCount, IntBuffer uniformIndices, int pname, IntBuffer params)`
    fn gl_get_active_uniformsiv(&mut self, program: i32, uniform_count: i32, uniform_indices: &IntBuffer, pname: i32, params: &IntBuffer) {  }
    /// `int glGetUniformBlockIndex(int program, String uniformBlockName)`
    fn gl_get_uniform_block_index(&mut self, program: i32, uniform_block_name: &str) -> i32 { 0 }
    /// `void glGetActiveUniformBlockiv(int program, int uniformBlockIndex, int pname, IntBuffer params)`
    fn gl_get_active_uniform_blockiv(&mut self, program: i32, uniform_block_index: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glGetActiveUniformBlockName(int program, int uniformBlockIndex, Buffer length, Buffer uniformBlockName)`
    fn gl_get_active_uniform_block_name(&mut self, program: i32, uniform_block_index: i32, length: Option<&dyn Buffer>, uniform_block_name: Option<&dyn Buffer>) {  }
    /// `void glUniformBlockBinding(int program, int uniformBlockIndex, int uniformBlockBinding)`
    fn gl_uniform_block_binding(&mut self, program: i32, uniform_block_index: i32, uniform_block_binding: i32) {  }
    /// `void glDrawArraysInstanced(int mode, int first, int count, int instanceCount)`
    fn gl_draw_arrays_instanced(&mut self, mode: i32, first: i32, count: i32, instance_count: i32) {  }
    /// `void glDrawElementsInstanced(int mode, int count, int type, int indicesOffset, int instanceCount)`
    fn gl_draw_elements_instanced(&mut self, mode: i32, count: i32, type_: i32, indices_offset: i32, instance_count: i32) {  }
    /// `void glGetInteger64v(int pname, LongBuffer params)`
    fn gl_get_integer64v(&mut self, pname: i32, params: &LongBuffer) {  }
    /// `void glGetBufferParameteri64v(int target, int pname, LongBuffer params)`
    fn gl_get_buffer_parameteri64v(&mut self, target: i32, pname: i32, params: &LongBuffer) {  }
    /// `void glGenSamplers(int count, IntBuffer samplers)`
    fn gl_gen_samplers(&mut self, count: i32, samplers: &IntBuffer) {  }
    /// `void glDeleteSamplers(int count, IntBuffer samplers)`
    fn gl_delete_samplers(&mut self, count: i32, samplers: &IntBuffer) {  }
    /// `boolean glIsSampler(int sampler)`
    fn gl_is_sampler(&mut self, sampler: i32) -> bool { false }
    /// `void glBindSampler(int unit, int sampler)`
    fn gl_bind_sampler(&mut self, unit: i32, sampler: i32) {  }
    /// `void glSamplerParameteri(int sampler, int pname, int param)`
    fn gl_sampler_parameteri(&mut self, sampler: i32, pname: i32, param: i32) {  }
    /// `void glSamplerParameteriv(int sampler, int pname, IntBuffer param)`
    fn gl_sampler_parameteriv(&mut self, sampler: i32, pname: i32, param: &IntBuffer) {  }
    /// `void glSamplerParameterf(int sampler, int pname, float param)`
    fn gl_sampler_parameterf(&mut self, sampler: i32, pname: i32, param: f32) {  }
    /// `void glSamplerParameterfv(int sampler, int pname, FloatBuffer param)`
    fn gl_sampler_parameterfv(&mut self, sampler: i32, pname: i32, param: &FloatBuffer) {  }
    /// `void glGetSamplerParameteriv(int sampler, int pname, IntBuffer params)`
    fn gl_get_sampler_parameteriv(&mut self, sampler: i32, pname: i32, params: &IntBuffer) {  }
    /// `void glGetSamplerParameterfv(int sampler, int pname, FloatBuffer params)`
    fn gl_get_sampler_parameterfv(&mut self, sampler: i32, pname: i32, params: &FloatBuffer) {  }
    /// `void glVertexAttribDivisor(int index, int divisor)`
    fn gl_vertex_attrib_divisor(&mut self, index: i32, divisor: i32) {  }
    /// `void glBindTransformFeedback(int target, int id)`
    fn gl_bind_transform_feedback(&mut self, target: i32, id: i32) {  }
    /// `void glDeleteTransformFeedbacks(int n, IntBuffer ids)`
    fn gl_delete_transform_feedbacks(&mut self, n: i32, ids: &IntBuffer) {  }
    /// `void glGenTransformFeedbacks(int n, IntBuffer ids)`
    fn gl_gen_transform_feedbacks(&mut self, n: i32, ids: &IntBuffer) {  }
    /// `boolean glIsTransformFeedback(int id)`
    fn gl_is_transform_feedback(&mut self, id: i32) -> bool { false }
    /// `void glPauseTransformFeedback()`
    fn gl_pause_transform_feedback(&mut self) {  }
    /// `void glResumeTransformFeedback()`
    fn gl_resume_transform_feedback(&mut self) {  }
    /// `void glProgramParameteri(int program, int pname, int value)`
    fn gl_program_parameteri(&mut self, program: i32, pname: i32, value: i32) {  }
    /// `void glInvalidateFramebuffer(int target, int numAttachments, IntBuffer attachments)`
    fn gl_invalidate_framebuffer(&mut self, target: i32, num_attachments: i32, attachments: &IntBuffer) {  }
    /// `void glInvalidateSubFramebuffer(int target, int numAttachments, IntBuffer attachments, int x, int y, int width, int height)`
    fn gl_invalidate_sub_framebuffer(&mut self, target: i32, num_attachments: i32, attachments: &IntBuffer, x: i32, y: i32, width: i32, height: i32) {  }
}
