// port of: Arc-160.8/arc-core/src/arc/graphics/Gl.java

//! Static GL facade over `Core.gl`, with a cache of GL state to skip redundant calls
//! (active texture, bound textures, program, enabled caps, depth mask, blend func).
//!
//! Port notes: the cached state is a thread-local struct (`Gl.reset()` resets it, as the Java
//! static initializer does); every call goes through `Core::gl()`.

use std::cell::RefCell;

use crate::core::Core;
use crate::rt::nio_typed::{Buffer, FloatBuffer, IntBuffer};
use crate::struct_::bits::Bits;

const optimize: bool = true;

struct GlState {
    ibuf: IntBuffer,
    fbuf: FloatBuffer,
    /// last active texture unit
    last_active_texture: i32,
    /// last bound texture2ds, mapping from texture unit to texture handle
    last_bound_textures: [i32; 32],
    /// last useProgram call
    last_used_program: i32,
    /// enabled bits, from glEnable/disable
    enabled: Bits,
    was_depth_mask: bool,
    // blend func separate state
    last_blend_src: i32,
    last_blend_dst: i32,
    last_blend_src_alpha: i32,
    last_blend_dst_alpha: i32,
}

impl GlState {
    fn new() -> Self {
        let mut s = GlState {
            ibuf: IntBuffer::allocate(1),
            fbuf: FloatBuffer::allocate(1),
            last_active_texture: -1,
            last_bound_textures: [0; 32],
            last_used_program: -1,
            enabled: Bits::new(),
            was_depth_mask: true,
            last_blend_src: -1,
            last_blend_dst: -1,
            last_blend_src_alpha: -1,
            last_blend_dst_alpha: -1,
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.last_active_texture = -1;
        self.last_bound_textures.fill(-1);
        self.last_used_program = -1;
        self.enabled.clear();
        self.was_depth_mask = true;
    }
}

thread_local! {
    static STATE: RefCell<GlState> = RefCell::new(GlState::new());
}

fn with_state<R>(f: impl FnOnce(&mut GlState) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

pub struct Gl;

#[rustfmt::skip]
impl Gl {
    // GL constants (Java names; a name clashing with a method gets a `_` suffix)
    pub const esVersion20: i32 = 1;
    pub const depthBufferBit: i32 = 0x00000100;
    pub const stencilBufferBit: i32 = 0x00000400;
    pub const colorBufferBit: i32 = 0x00004000;
    pub const falseV: i32 = 0;
    pub const trueV: i32 = 1;
    pub const points: i32 = 0x0000;
    pub const lines: i32 = 0x0001;
    pub const lineLoop: i32 = 0x0002;
    pub const lineStrip: i32 = 0x0003;
    pub const triangles: i32 = 0x0004;
    pub const triangleStrip: i32 = 0x0005;
    pub const triangleFan: i32 = 0x0006;
    pub const zero: i32 = 0;
    pub const one: i32 = 1;
    pub const srcColor: i32 = 0x0300;
    pub const oneMinusSrcColor: i32 = 0x0301;
    pub const srcAlpha: i32 = 0x0302;
    pub const oneMinusSrcAlpha: i32 = 0x0303;
    pub const dstAlpha: i32 = 0x0304;
    pub const oneMinusDstAlpha: i32 = 0x0305;
    pub const dstColor: i32 = 0x0306;
    pub const oneMinusDstColor: i32 = 0x0307;
    pub const srcAlphaSaturate: i32 = 0x0308;
    pub const funcAdd: i32 = 0x8006;
    pub const blendEquation: i32 = 0x8009;
    pub const blendEquationRgb: i32 = 0x8009;
    pub const blendEquationAlpha: i32 = 0x883D;
    pub const funcSubtract: i32 = 0x800A;
    pub const funcReverseSubtract: i32 = 0x800B;
    pub const min: i32 = 0x8007;
    pub const max: i32 = 0x8008;
    pub const blendDstRgb: i32 = 0x80C8;
    pub const blendSrcRgb: i32 = 0x80C9;
    pub const blendDstAlpha: i32 = 0x80CA;
    pub const blendSrcAlpha: i32 = 0x80CB;
    pub const constantColor: i32 = 0x8001;
    pub const oneMinusConstantColor: i32 = 0x8002;
    pub const constantAlpha: i32 = 0x8003;
    pub const oneMinusConstantAlpha: i32 = 0x8004;
    pub const blendColor: i32 = 0x8005;
    pub const arrayBuffer: i32 = 0x8892;
    pub const elementArrayBuffer: i32 = 0x8893;
    pub const arrayBufferBinding: i32 = 0x8894;
    pub const elementArrayBufferBinding: i32 = 0x8895;
    pub const streamDraw: i32 = 0x88E0;
    pub const staticDraw: i32 = 0x88E4;
    pub const dynamicDraw: i32 = 0x88E8;
    pub const bufferSize: i32 = 0x8764;
    pub const bufferUsage: i32 = 0x8765;
    pub const currentVertexAttrib: i32 = 0x8626;
    pub const front: i32 = 0x0404;
    pub const back: i32 = 0x0405;
    pub const frontAndBack: i32 = 0x0408;
    pub const texture2d: i32 = 0x0DE1;
    pub const cullFace: i32 = 0x0B44;
    pub const blend: i32 = 0x0BE2;
    pub const dither: i32 = 0x0BD0;
    pub const stencilTest: i32 = 0x0B90;
    pub const depthTest: i32 = 0x0B71;
    pub const scissorTest: i32 = 0x0C11;
    pub const polygonOffsetFill: i32 = 0x8037;
    pub const sampleAlphaToCoverage: i32 = 0x809E;
    pub const sampleCoverage: i32 = 0x80A0;
    pub const noError: i32 = 0;
    pub const invalidEnum: i32 = 0x0500;
    pub const invalidValue: i32 = 0x0501;
    pub const invalidOperation: i32 = 0x0502;
    pub const outOfMemory: i32 = 0x0505;
    pub const cw: i32 = 0x0900;
    pub const ccw: i32 = 0x0901;
    pub const lineWidth: i32 = 0x0B21;
    pub const aliasedPointSizeRange: i32 = 0x846D;
    pub const aliasedLineWidthRange: i32 = 0x846E;
    pub const cullFaceMode: i32 = 0x0B45;
    pub const frontFace: i32 = 0x0B46;
    pub const depthRange: i32 = 0x0B70;
    pub const depthWritemask: i32 = 0x0B72;
    pub const depthClearValue: i32 = 0x0B73;
    pub const depthFunc: i32 = 0x0B74;
    pub const stencilClearValue: i32 = 0x0B91;
    pub const stencilFunc: i32 = 0x0B92;
    pub const stencilFail: i32 = 0x0B94;
    pub const stencilPassDepthFail: i32 = 0x0B95;
    pub const stencilPassDepthPass: i32 = 0x0B96;
    pub const stencilRef: i32 = 0x0B97;
    pub const stencilValueMask: i32 = 0x0B93;
    pub const stencilWritemask: i32 = 0x0B98;
    pub const stencilBackFunc: i32 = 0x8800;
    pub const stencilBackFail: i32 = 0x8801;
    pub const stencilBackPassDepthFail: i32 = 0x8802;
    pub const stencilBackPassDepthPass: i32 = 0x8803;
    pub const stencilBackRef: i32 = 0x8CA3;
    pub const stencilBackValueMask: i32 = 0x8CA4;
    pub const stencilBackWritemask: i32 = 0x8CA5;
    pub const viewport_: i32 = 0x0BA2;
    pub const scissorBox: i32 = 0x0C10;
    pub const colorClearValue: i32 = 0x0C22;
    pub const colorWritemask: i32 = 0x0C23;
    pub const unpackAlignment: i32 = 0x0CF5;
    pub const packAlignment: i32 = 0x0D05;
    pub const maxTextureSize: i32 = 0x0D33;
    pub const maxTextureUnits: i32 = 0x84E2;
    pub const maxViewportDims: i32 = 0x0D3A;
    pub const subpixelBits: i32 = 0x0D50;
    pub const redBits: i32 = 0x0D52;
    pub const greenBits: i32 = 0x0D53;
    pub const blueBits: i32 = 0x0D54;
    pub const alphaBits: i32 = 0x0D55;
    pub const depthBits: i32 = 0x0D56;
    pub const stencilBits: i32 = 0x0D57;
    pub const polygonOffsetUnits: i32 = 0x2A00;
    pub const polygonOffsetFactor: i32 = 0x8038;
    pub const textureBinding2d: i32 = 0x8069;
    pub const sampleBuffers: i32 = 0x80A8;
    pub const samples: i32 = 0x80A9;
    pub const sampleCoverageValue: i32 = 0x80AA;
    pub const sampleCoverageInvert: i32 = 0x80AB;
    pub const numCompressedTextureFormats: i32 = 0x86A2;
    pub const compressedTextureFormats: i32 = 0x86A3;
    pub const dontCare: i32 = 0x1100;
    pub const fastest: i32 = 0x1101;
    pub const nicest: i32 = 0x1102;
    pub const generateMipmap: i32 = 0x8191;
    pub const generateMipmapHint: i32 = 0x8192;
    pub const byteV: i32 = 0x1400;
    pub const unsignedByte: i32 = 0x1401;
    pub const shortV: i32 = 0x1402;
    pub const unsignedShort: i32 = 0x1403;
    pub const intV: i32 = 0x1404;
    pub const unsignedInt: i32 = 0x1405;
    pub const floatV: i32 = 0x1406;
    pub const fixed: i32 = 0x140C;
    pub const depthComponent: i32 = 0x1902;
    pub const alpha: i32 = 0x1906;
    pub const rgb: i32 = 0x1907;
    pub const rgba: i32 = 0x1908;
    pub const luminance: i32 = 0x1909;
    pub const luminanceAlpha: i32 = 0x190A;
    pub const unsignedShort4444: i32 = 0x8033;
    pub const unsignedShort5551: i32 = 0x8034;
    pub const unsignedShort565: i32 = 0x8363;
    pub const fragmentShader: i32 = 0x8B30;
    pub const vertexShader: i32 = 0x8B31;
    pub const maxVertexAttribs: i32 = 0x8869;
    pub const maxVertexUniformVectors: i32 = 0x8DFB;
    pub const maxVaryingVectors: i32 = 0x8DFC;
    pub const maxCombinedTextureImageUnits: i32 = 0x8B4D;
    pub const maxVertexTextureImageUnits: i32 = 0x8B4C;
    pub const maxTextureImageUnits: i32 = 0x8872;
    pub const maxFragmentUniformVectors: i32 = 0x8DFD;
    pub const shaderType: i32 = 0x8B4F;
    pub const deleteStatus: i32 = 0x8B80;
    pub const linkStatus: i32 = 0x8B82;
    pub const validateStatus: i32 = 0x8B83;
    pub const attachedShaders: i32 = 0x8B85;
    pub const activeUniforms: i32 = 0x8B86;
    pub const activeUniformMaxLength: i32 = 0x8B87;
    pub const activeAttributes: i32 = 0x8B89;
    pub const activeAttributeMaxLength: i32 = 0x8B8A;
    pub const shadingLanguageVersion: i32 = 0x8B8C;
    pub const currentProgram: i32 = 0x8B8D;
    pub const never: i32 = 0x0200;
    pub const less: i32 = 0x0201;
    pub const equal: i32 = 0x0202;
    pub const lequal: i32 = 0x0203;
    pub const greater: i32 = 0x0204;
    pub const notequal: i32 = 0x0205;
    pub const gequal: i32 = 0x0206;
    pub const always: i32 = 0x0207;
    pub const keep: i32 = 0x1E00;
    pub const replace: i32 = 0x1E01;
    pub const incr: i32 = 0x1E02;
    pub const decr: i32 = 0x1E03;
    pub const invert: i32 = 0x150A;
    pub const incrWrap: i32 = 0x8507;
    pub const decrWrap: i32 = 0x8508;
    pub const vendor: i32 = 0x1F00;
    pub const renderer: i32 = 0x1F01;
    pub const version: i32 = 0x1F02;
    pub const extensions: i32 = 0x1F03;
    pub const nearest: i32 = 0x2600;
    pub const linear: i32 = 0x2601;
    pub const nearestMipmapNearest: i32 = 0x2700;
    pub const linearMipmapNearest: i32 = 0x2701;
    pub const nearestMipmapLinear: i32 = 0x2702;
    pub const linearMipmapLinear: i32 = 0x2703;
    pub const textureMagFilter: i32 = 0x2800;
    pub const textureMinFilter: i32 = 0x2801;
    pub const textureWrapS: i32 = 0x2802;
    pub const textureWrapT: i32 = 0x2803;
    pub const texture: i32 = 0x1702;
    pub const textureCubeMap: i32 = 0x8513;
    pub const textureBindingCubeMap: i32 = 0x8514;
    pub const textureCubeMapPositiveX: i32 = 0x8515;
    pub const textureCubeMapNegativeX: i32 = 0x8516;
    pub const textureCubeMapPositiveY: i32 = 0x8517;
    pub const textureCubeMapNegativeY: i32 = 0x8518;
    pub const textureCubeMapPositiveZ: i32 = 0x8519;
    pub const textureCubeMapNegativeZ: i32 = 0x851A;
    pub const maxCubeMapTextureSize: i32 = 0x851C;
    pub const texture0: i32 = 0x84C0;
    pub const texture1: i32 = 0x84C1;
    pub const texture2: i32 = 0x84C2;
    pub const texture3: i32 = 0x84C3;
    pub const texture4: i32 = 0x84C4;
    pub const texture5: i32 = 0x84C5;
    pub const texture6: i32 = 0x84C6;
    pub const texture7: i32 = 0x84C7;
    pub const texture8: i32 = 0x84C8;
    pub const texture9: i32 = 0x84C9;
    pub const texture10: i32 = 0x84CA;
    pub const texture11: i32 = 0x84CB;
    pub const texture12: i32 = 0x84CC;
    pub const texture13: i32 = 0x84CD;
    pub const texture14: i32 = 0x84CE;
    pub const texture15: i32 = 0x84CF;
    pub const texture16: i32 = 0x84D0;
    pub const texture17: i32 = 0x84D1;
    pub const texture18: i32 = 0x84D2;
    pub const texture19: i32 = 0x84D3;
    pub const texture20: i32 = 0x84D4;
    pub const texture21: i32 = 0x84D5;
    pub const texture22: i32 = 0x84D6;
    pub const texture23: i32 = 0x84D7;
    pub const texture24: i32 = 0x84D8;
    pub const texture25: i32 = 0x84D9;
    pub const texture26: i32 = 0x84DA;
    pub const texture27: i32 = 0x84DB;
    pub const texture28: i32 = 0x84DC;
    pub const texture29: i32 = 0x84DD;
    pub const texture30: i32 = 0x84DE;
    pub const texture31: i32 = 0x84DF;
    pub const activeTexture: i32 = 0x84E0;
    pub const repeat: i32 = 0x2901;
    pub const clampToEdge: i32 = 0x812F;
    pub const mirroredRepeat: i32 = 0x8370;
    pub const floatVec2: i32 = 0x8B50;
    pub const floatVec3: i32 = 0x8B51;
    pub const floatVec4: i32 = 0x8B52;
    pub const intVec2: i32 = 0x8B53;
    pub const intVec3: i32 = 0x8B54;
    pub const intVec4: i32 = 0x8B55;
    pub const bool: i32 = 0x8B56;
    pub const boolVec2: i32 = 0x8B57;
    pub const boolVec3: i32 = 0x8B58;
    pub const boolVec4: i32 = 0x8B59;
    pub const floatMat2: i32 = 0x8B5A;
    pub const floatMat3: i32 = 0x8B5B;
    pub const floatMat4: i32 = 0x8B5C;
    pub const sampler2d: i32 = 0x8B5E;
    pub const samplerCube: i32 = 0x8B60;
    pub const vertexAttribArrayEnabled: i32 = 0x8622;
    pub const vertexAttribArraySize: i32 = 0x8623;
    pub const vertexAttribArrayStride: i32 = 0x8624;
    pub const vertexAttribArrayType: i32 = 0x8625;
    pub const vertexAttribArrayNormalized: i32 = 0x886A;
    pub const vertexAttribArrayPointer: i32 = 0x8645;
    pub const vertexAttribArrayBufferBinding: i32 = 0x889F;
    pub const implementationColorReadType: i32 = 0x8B9A;
    pub const implementationColorReadFormat: i32 = 0x8B9B;
    pub const compileStatus: i32 = 0x8B81;
    pub const infoLogLength: i32 = 0x8B84;
    pub const shaderSourceLength: i32 = 0x8B88;
    pub const shaderCompiler: i32 = 0x8DFA;
    pub const shaderBinaryFormats: i32 = 0x8DF8;
    pub const numShaderBinaryFormats: i32 = 0x8DF9;
    pub const lowFloat: i32 = 0x8DF0;
    pub const mediumFloat: i32 = 0x8DF1;
    pub const highFloat: i32 = 0x8DF2;
    pub const lowInt: i32 = 0x8DF3;
    pub const mediumInt: i32 = 0x8DF4;
    pub const highInt: i32 = 0x8DF5;
    pub const framebuffer: i32 = 0x8D40;
    pub const renderbuffer: i32 = 0x8D41;
    pub const rgba4: i32 = 0x8056;
    pub const rgb5A1: i32 = 0x8057;
    pub const rgb565: i32 = 0x8D62;
    pub const depthComponent16: i32 = 0x81A5;
    pub const stencilIndex: i32 = 0x1901;
    pub const stencilIndex8: i32 = 0x8D48;
    pub const renderbufferWidth: i32 = 0x8D42;
    pub const renderbufferHeight: i32 = 0x8D43;
    pub const renderbufferInternalFormat: i32 = 0x8D44;
    pub const renderbufferRedSize: i32 = 0x8D50;
    pub const renderbufferGreenSize: i32 = 0x8D51;
    pub const renderbufferBlueSize: i32 = 0x8D52;
    pub const renderbufferAlphaSize: i32 = 0x8D53;
    pub const renderbufferDepthSize: i32 = 0x8D54;
    pub const renderbufferStencilSize: i32 = 0x8D55;
    pub const framebufferAttachmentObjectType: i32 = 0x8CD0;
    pub const framebufferAttachmentObjectName: i32 = 0x8CD1;
    pub const framebufferAttachmentTextureLevel: i32 = 0x8CD2;
    pub const framebufferAttachmentTextureCubeMapFace: i32 = 0x8CD3;
    pub const colorAttachment0: i32 = 0x8CE0;
    pub const depthAttachment: i32 = 0x8D00;
    pub const stencilAttachment: i32 = 0x8D20;
    pub const none: i32 = 0;
    pub const framebufferComplete: i32 = 0x8CD5;
    pub const framebufferIncompleteAttachment: i32 = 0x8CD6;
    pub const framebufferIncompleteMissingAttachment: i32 = 0x8CD7;
    pub const framebufferIncompleteDimensions: i32 = 0x8CD9;
    pub const framebufferUnsupported: i32 = 0x8CDD;
    pub const framebufferBinding: i32 = 0x8CA6;
    pub const renderbufferBinding: i32 = 0x8CA7;
    pub const maxRenderbufferSize: i32 = 0x84E8;
    pub const invalidFramebufferOperation: i32 = 0x0506;
    pub const programPointSize: i32 = 0x8642;
}

impl Gl {
    /// Reset optimization cache.
    pub fn reset() {
        with_state(|s| s.reset());
    }

    pub fn active_texture(texture: i32) {
        if with_state(|s| optimize && s.last_active_texture == texture) {
            return;
        }
        Core::gl().gl_active_texture(texture);
        with_state(|s| s.last_active_texture = texture);
    }

    pub fn bind_texture(target: i32, texture: i32) {
        if optimize && target == Self::texture2d {
            let skip = with_state(|s| {
                //current bound texture unit
                let index = s.last_active_texture.wrapping_sub(Self::texture0);
                //make sure it's valid
                if index >= 0 && (index as usize) < s.last_bound_textures.len() {
                    if s.last_bound_textures[index as usize] == texture {
                        //skip double bindings
                        return true;
                    }
                    s.last_bound_textures[index as usize] = texture;
                }
                false
            });
            if skip {
                return;
            }
        }
        Core::gl().gl_bind_texture(target, texture);
    }

    pub fn blend_func(sfactor: i32, dfactor: i32) {
        let skip = with_state(|s| {
            if optimize && s.last_blend_src == sfactor && s.last_blend_dst == dfactor && s.last_blend_src_alpha == sfactor && s.last_blend_dst_alpha == dfactor {
                return true;
            }
            s.last_blend_src = sfactor;
            s.last_blend_src_alpha = sfactor;
            s.last_blend_dst = dfactor;
            s.last_blend_dst_alpha = dfactor;
            false
        });
        if !skip {
            Core::gl().gl_blend_func(sfactor, dfactor);
        }
    }

    pub fn delete_texture(texture: i32) {
        //clear deleted texture, as it may be reused later
        with_state(|s| {
            for t in s.last_bound_textures.iter_mut() {
                if *t == texture {
                    *t = -1;
                }
            }
        });
        Core::gl().gl_delete_texture(texture);
    }

    pub fn depth_mask(flag: bool) {
        //TODO might be buggy, test it. may not clear the depth buffer?
        let skip = with_state(|s| {
            if optimize && flag == s.was_depth_mask {
                return true;
            }
            s.was_depth_mask = flag;
            false
        });
        if !skip {
            Core::gl().gl_depth_mask(flag);
        }
    }

    pub fn disable(cap: i32) {
        if with_state(|s| optimize && !s.enabled.get(cap)) {
            return;
        }
        Core::gl().gl_disable(cap);
        with_state(|s| s.enabled.clear_bit(cap));
    }

    pub fn enable(cap: i32) {
        if with_state(|s| optimize && s.enabled.get(cap)) {
            return;
        }
        Core::gl().gl_enable(cap);
        with_state(|s| s.enabled.set(cap));
    }

    pub fn get_int(name: i32) -> i32 {
        let buf = with_state(|s| {
            s.ibuf.set_position(0);
            s.ibuf.clone()
        });
        Self::get_integerv(name, &buf);
        buf.get_at(0)
    }

    pub fn get_float(name: i32) -> f32 {
        let buf = with_state(|s| {
            s.fbuf.set_position(0);
            s.fbuf.clone()
        });
        Self::get_floatv(name, &buf);
        buf.get_at(0)
    }

    pub fn blend_func_separate(src_rgb: i32, dst_rgb: i32, src_alpha: i32, dst_alpha: i32) {
        let skip = with_state(|s| {
            if optimize && src_rgb == s.last_blend_src && dst_rgb == s.last_blend_dst && src_alpha == s.last_blend_src_alpha && dst_alpha == s.last_blend_dst_alpha {
                return true;
            }
            s.last_blend_src = src_rgb;
            s.last_blend_dst = dst_rgb;
            s.last_blend_src_alpha = src_alpha;
            s.last_blend_dst_alpha = dst_alpha;
            false
        });
        if !skip {
            Core::gl().gl_blend_func_separate(src_rgb, dst_rgb, src_alpha, dst_alpha);
        }
    }

    pub fn use_program(program: i32) {
        if with_state(|s| optimize && s.last_used_program == program) {
            return;
        }
        Core::gl().gl_use_program(program);
        with_state(|s| s.last_used_program = program);
    }

    /// `void clear(int mask)`
    pub fn clear(mask: i32) {
        Core::gl().gl_clear(mask)
    }

    /// `void clearColor(float red, float green, float blue, float alpha)`
    pub fn clear_color(red: f32, green: f32, blue: f32, alpha: f32) {
        Core::gl().gl_clear_color(red, green, blue, alpha)
    }

    /// `void clearDepthf(float depth)`
    pub fn clear_depthf(depth: f32) {
        Core::gl().gl_clear_depthf(depth)
    }

    /// `void clearStencil(int s)`
    pub fn clear_stencil(s: i32) {
        Core::gl().gl_clear_stencil(s)
    }

    /// `void colorMask(boolean red, boolean green, boolean blue, boolean alpha)`
    pub fn color_mask(red: bool, green: bool, blue: bool, alpha: bool) {
        Core::gl().gl_color_mask(red, green, blue, alpha)
    }

    /// `void compressedTexImage2D(int target, int level, int internalformat, int width, int height, int border, int imageSize, Buffer data)`
    pub fn compressed_tex_image2d(target: i32, level: i32, internalformat: i32, width: i32, height: i32, border: i32, image_size: i32, data: Option<&dyn Buffer>) {
        Core::gl().gl_compressed_tex_image2d(target, level, internalformat, width, height, border, image_size, data)
    }

    /// `void compressedTexSubImage2D(int target, int level, int xoffset, int yoffset, int width, int height, int format, int imageSize, Buffer data)`
    pub fn compressed_tex_sub_image2d(target: i32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: i32, image_size: i32, data: Option<&dyn Buffer>) {
        Core::gl().gl_compressed_tex_sub_image2d(target, level, xoffset, yoffset, width, height, format, image_size, data)
    }

    /// `void copyTexImage2D(int target, int level, int internalformat, int x, int y, int width, int height, int border)`
    pub fn copy_tex_image2d(target: i32, level: i32, internalformat: i32, x: i32, y: i32, width: i32, height: i32, border: i32) {
        Core::gl().gl_copy_tex_image2d(target, level, internalformat, x, y, width, height, border)
    }

    /// `void copyTexSubImage2D(int target, int level, int xoffset, int yoffset, int x, int y, int width, int height)`
    pub fn copy_tex_sub_image2d(target: i32, level: i32, xoffset: i32, yoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        Core::gl().gl_copy_tex_sub_image2d(target, level, xoffset, yoffset, x, y, width, height)
    }

    /// `void cullFace(int mode)`
    pub fn cull_face(mode: i32) {
        Core::gl().gl_cull_face(mode)
    }

    /// `void depthFunc(int func)`
    pub fn depth_func(func: i32) {
        Core::gl().gl_depth_func(func)
    }

    /// `void depthRangef(float zNear, float zFar)`
    pub fn depth_rangef(z_near: f32, z_far: f32) {
        Core::gl().gl_depth_rangef(z_near, z_far)
    }

    /// `void drawArrays(int mode, int first, int count)`
    pub fn draw_arrays(mode: i32, first: i32, count: i32) {
        Core::gl().gl_draw_arrays(mode, first, count)
    }

    /// `void drawElements(int mode, int count, int type, Buffer indices)`
    pub fn draw_elements(mode: i32, count: i32, type_: i32, indices: Option<&dyn Buffer>) {
        Core::gl().gl_draw_elements(mode, count, type_, indices)
    }

    /// `void finish()`
    pub fn finish() {
        Core::gl().gl_finish()
    }

    /// `void flush()`
    pub fn flush() {
        Core::gl().gl_flush()
    }

    /// `void frontFace(int mode)`
    pub fn front_face(mode: i32) {
        Core::gl().gl_front_face(mode)
    }

    /// `int genTexture()`
    pub fn gen_texture() -> i32 {
        Core::gl().gl_gen_texture()
    }

    /// `int getError()`
    pub fn get_error() -> i32 {
        Core::gl().gl_get_error()
    }

    /// `void getIntegerv(int pname, IntBuffer params)`
    pub fn get_integerv(pname: i32, params: &IntBuffer) {
        Core::gl().gl_get_integerv(pname, params)
    }

    /// `String getString(int name)`
    pub fn get_string(name: i32) -> Option<String> {
        Core::gl().gl_get_string(name)
    }

    /// `void hint(int target, int mode)`
    pub fn hint(target: i32, mode: i32) {
        Core::gl().gl_hint(target, mode)
    }

    /// `void pixelStorei(int pname, int param)`
    pub fn pixel_storei(pname: i32, param: i32) {
        Core::gl().gl_pixel_storei(pname, param)
    }

    /// `void polygonOffset(float factor, float units)`
    pub fn polygon_offset(factor: f32, units: f32) {
        Core::gl().gl_polygon_offset(factor, units)
    }

    /// `void readPixels(int x, int y, int width, int height, int format, int type, Buffer pixels)`
    pub fn read_pixels(x: i32, y: i32, width: i32, height: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {
        Core::gl().gl_read_pixels(x, y, width, height, format, type_, pixels)
    }

    /// `void scissor(int x, int y, int width, int height)`
    pub fn scissor(x: i32, y: i32, width: i32, height: i32) {
        Core::gl().gl_scissor(x, y, width, height)
    }

    /// `void stencilFunc(int func, int ref, int mask)`
    pub fn stencil_func(func: i32, ref_: i32, mask: i32) {
        Core::gl().gl_stencil_func(func, ref_, mask)
    }

    /// `void stencilMask(int mask)`
    pub fn stencil_mask(mask: i32) {
        Core::gl().gl_stencil_mask(mask)
    }

    /// `void stencilOp(int fail, int zfail, int zpass)`
    pub fn stencil_op(fail: i32, zfail: i32, zpass: i32) {
        Core::gl().gl_stencil_op(fail, zfail, zpass)
    }

    /// `void texImage2D(int target, int level, int internalformat, int width, int height, int border, int format, int type, Buffer pixels)`
    pub fn tex_image2d(target: i32, level: i32, internalformat: i32, width: i32, height: i32, border: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {
        Core::gl().gl_tex_image2d(target, level, internalformat, width, height, border, format, type_, pixels)
    }

    /// `void texParameterf(int target, int pname, float param)`
    pub fn tex_parameterf(target: i32, pname: i32, param: f32) {
        Core::gl().gl_tex_parameterf(target, pname, param)
    }

    /// `void texSubImage2D(int target, int level, int xoffset, int yoffset, int width, int height, int format, int type, Buffer pixels)`
    pub fn tex_sub_image2d(target: i32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: i32, type_: i32, pixels: Option<&dyn Buffer>) {
        Core::gl().gl_tex_sub_image2d(target, level, xoffset, yoffset, width, height, format, type_, pixels)
    }

    /// `void viewport(int x, int y, int width, int height)`
    pub fn viewport(x: i32, y: i32, width: i32, height: i32) {
        Core::gl().gl_viewport(x, y, width, height)
    }

    /// `void attachShader(int program, int shader)`
    pub fn attach_shader(program: i32, shader: i32) {
        Core::gl().gl_attach_shader(program, shader)
    }

    /// `void bindAttribLocation(int program, int index, String name)`
    pub fn bind_attrib_location(program: i32, index: i32, name: &str) {
        Core::gl().gl_bind_attrib_location(program, index, name)
    }

    /// `void bindBuffer(int target, int buffer)`
    pub fn bind_buffer(target: i32, buffer: i32) {
        Core::gl().gl_bind_buffer(target, buffer)
    }

    /// `void bindFramebuffer(int target, int framebuffer)`
    pub fn bind_framebuffer(target: i32, framebuffer: i32) {
        Core::gl().gl_bind_framebuffer(target, framebuffer)
    }

    /// `void bindRenderbuffer(int target, int renderbuffer)`
    pub fn bind_renderbuffer(target: i32, renderbuffer: i32) {
        Core::gl().gl_bind_renderbuffer(target, renderbuffer)
    }

    /// `void blendColor(float red, float green, float blue, float alpha)`
    pub fn blend_color(red: f32, green: f32, blue: f32, alpha: f32) {
        Core::gl().gl_blend_color(red, green, blue, alpha)
    }

    /// `void blendEquation(int mode)`
    pub fn blend_equation(mode: i32) {
        Core::gl().gl_blend_equation(mode)
    }

    /// `void blendEquationSeparate(int modeRGB, int modeAlpha)`
    pub fn blend_equation_separate(mode_rgb: i32, mode_alpha: i32) {
        Core::gl().gl_blend_equation_separate(mode_rgb, mode_alpha)
    }

    /// `void bufferData(int target, int size, Buffer data, int usage)`
    pub fn buffer_data(target: i32, size: i32, data: Option<&dyn Buffer>, usage: i32) {
        Core::gl().gl_buffer_data(target, size, data, usage)
    }

    /// `void bufferSubData(int target, int offset, int size, Buffer data)`
    pub fn buffer_sub_data(target: i32, offset: i32, size: i32, data: Option<&dyn Buffer>) {
        Core::gl().gl_buffer_sub_data(target, offset, size, data)
    }

    /// `int checkFramebufferStatus(int target)`
    pub fn check_framebuffer_status(target: i32) -> i32 {
        Core::gl().gl_check_framebuffer_status(target)
    }

    /// `void compileShader(int shader)`
    pub fn compile_shader(shader: i32) {
        Core::gl().gl_compile_shader(shader)
    }

    /// `int createProgram()`
    pub fn create_program() -> i32 {
        Core::gl().gl_create_program()
    }

    /// `int createShader(int type)`
    pub fn create_shader(type_: i32) -> i32 {
        Core::gl().gl_create_shader(type_)
    }

    /// `void deleteBuffer(int buffer)`
    pub fn delete_buffer(buffer: i32) {
        Core::gl().gl_delete_buffer(buffer)
    }

    /// `void deleteFramebuffer(int framebuffer)`
    pub fn delete_framebuffer(framebuffer: i32) {
        Core::gl().gl_delete_framebuffer(framebuffer)
    }

    /// `void deleteProgram(int program)`
    pub fn delete_program(program: i32) {
        Core::gl().gl_delete_program(program)
    }

    /// `void deleteRenderbuffer(int renderbuffer)`
    pub fn delete_renderbuffer(renderbuffer: i32) {
        Core::gl().gl_delete_renderbuffer(renderbuffer)
    }

    /// `void deleteShader(int shader)`
    pub fn delete_shader(shader: i32) {
        Core::gl().gl_delete_shader(shader)
    }

    /// `void detachShader(int program, int shader)`
    pub fn detach_shader(program: i32, shader: i32) {
        Core::gl().gl_detach_shader(program, shader)
    }

    /// `void disableVertexAttribArray(int index)`
    pub fn disable_vertex_attrib_array(index: i32) {
        Core::gl().gl_disable_vertex_attrib_array(index)
    }

    /// `void drawElements(int mode, int count, int type, int indices)`
    pub fn draw_elements_offset(mode: i32, count: i32, type_: i32, indices: i32) {
        Core::gl().gl_draw_elements_offset(mode, count, type_, indices)
    }

    /// `void enableVertexAttribArray(int index)`
    pub fn enable_vertex_attrib_array(index: i32) {
        Core::gl().gl_enable_vertex_attrib_array(index)
    }

    /// `void framebufferRenderbuffer(int target, int attachment, int renderbuffertarget, int renderbuffer)`
    pub fn framebuffer_renderbuffer(target: i32, attachment: i32, renderbuffertarget: i32, renderbuffer: i32) {
        Core::gl().gl_framebuffer_renderbuffer(target, attachment, renderbuffertarget, renderbuffer)
    }

    /// `void framebufferTexture2D(int target, int attachment, int textarget, int texture, int level)`
    pub fn framebuffer_texture2d(target: i32, attachment: i32, textarget: i32, texture: i32, level: i32) {
        Core::gl().gl_framebuffer_texture2d(target, attachment, textarget, texture, level)
    }

    /// `int genBuffer()`
    pub fn gen_buffer() -> i32 {
        Core::gl().gl_gen_buffer()
    }

    /// `void generateMipmap(int target)`
    pub fn generate_mipmap(target: i32) {
        Core::gl().gl_generate_mipmap(target)
    }

    /// `int genFramebuffer()`
    pub fn gen_framebuffer() -> i32 {
        Core::gl().gl_gen_framebuffer()
    }

    /// `int genRenderbuffer()`
    pub fn gen_renderbuffer() -> i32 {
        Core::gl().gl_gen_renderbuffer()
    }

    /// `String getActiveAttrib(int program, int index, IntBuffer size, IntBuffer type)`
    pub fn get_active_attrib(program: i32, index: i32, size: &IntBuffer, type_: &IntBuffer) -> Option<String> {
        Core::gl().gl_get_active_attrib(program, index, size, type_)
    }

    /// `String getActiveUniform(int program, int index, IntBuffer size, IntBuffer type)`
    pub fn get_active_uniform(program: i32, index: i32, size: &IntBuffer, type_: &IntBuffer) -> Option<String> {
        Core::gl().gl_get_active_uniform(program, index, size, type_)
    }

    /// `int getAttribLocation(int program, String name)`
    pub fn get_attrib_location(program: i32, name: &str) -> i32 {
        Core::gl().gl_get_attrib_location(program, name)
    }

    /// `void getBooleanv(int pname, Buffer params)`
    pub fn get_booleanv(pname: i32, params: Option<&dyn Buffer>) {
        Core::gl().gl_get_booleanv(pname, params)
    }

    /// `void getBufferParameteriv(int target, int pname, IntBuffer params)`
    pub fn get_buffer_parameteriv(target: i32, pname: i32, params: &IntBuffer) {
        Core::gl().gl_get_buffer_parameteriv(target, pname, params)
    }

    /// `void getFloatv(int pname, FloatBuffer params)`
    pub fn get_floatv(pname: i32, params: &FloatBuffer) {
        Core::gl().gl_get_floatv(pname, params)
    }

    /// `void getFramebufferAttachmentParameteriv(int target, int attachment, int pname, IntBuffer params)`
    pub fn get_framebuffer_attachment_parameteriv(target: i32, attachment: i32, pname: i32, params: &IntBuffer) {
        Core::gl().gl_get_framebuffer_attachment_parameteriv(target, attachment, pname, params)
    }

    /// `void getProgramiv(int program, int pname, IntBuffer params)`
    pub fn get_programiv(program: i32, pname: i32, params: &IntBuffer) {
        Core::gl().gl_get_programiv(program, pname, params)
    }

    /// `String getProgramInfoLog(int program)`
    pub fn get_program_info_log(program: i32) -> Option<String> {
        Core::gl().gl_get_program_info_log(program)
    }

    /// `void getRenderbufferParameteriv(int target, int pname, IntBuffer params)`
    pub fn get_renderbuffer_parameteriv(target: i32, pname: i32, params: &IntBuffer) {
        Core::gl().gl_get_renderbuffer_parameteriv(target, pname, params)
    }

    /// `void getShaderiv(int shader, int pname, IntBuffer params)`
    pub fn get_shaderiv(shader: i32, pname: i32, params: &IntBuffer) {
        Core::gl().gl_get_shaderiv(shader, pname, params)
    }

    /// `String getShaderInfoLog(int shader)`
    pub fn get_shader_info_log(shader: i32) -> Option<String> {
        Core::gl().gl_get_shader_info_log(shader)
    }

    /// `void getShaderPrecisionFormat(int shadertype, int precisiontype, IntBuffer range, IntBuffer precision)`
    pub fn get_shader_precision_format(shadertype: i32, precisiontype: i32, range: &IntBuffer, precision: &IntBuffer) {
        Core::gl().gl_get_shader_precision_format(shadertype, precisiontype, range, precision)
    }

    /// `void getTexParameterfv(int target, int pname, FloatBuffer params)`
    pub fn get_tex_parameterfv(target: i32, pname: i32, params: &FloatBuffer) {
        Core::gl().gl_get_tex_parameterfv(target, pname, params)
    }

    /// `void getTexParameteriv(int target, int pname, IntBuffer params)`
    pub fn get_tex_parameteriv(target: i32, pname: i32, params: &IntBuffer) {
        Core::gl().gl_get_tex_parameteriv(target, pname, params)
    }

    /// `void getUniformfv(int program, int location, FloatBuffer params)`
    pub fn get_uniformfv(program: i32, location: i32, params: &FloatBuffer) {
        Core::gl().gl_get_uniformfv(program, location, params)
    }

    /// `void getUniformiv(int program, int location, IntBuffer params)`
    pub fn get_uniformiv(program: i32, location: i32, params: &IntBuffer) {
        Core::gl().gl_get_uniformiv(program, location, params)
    }

    /// `int getUniformLocation(int program, String name)`
    pub fn get_uniform_location(program: i32, name: &str) -> i32 {
        Core::gl().gl_get_uniform_location(program, name)
    }

    /// `void getVertexAttribfv(int index, int pname, FloatBuffer params)`
    pub fn get_vertex_attribfv(index: i32, pname: i32, params: &FloatBuffer) {
        Core::gl().gl_get_vertex_attribfv(index, pname, params)
    }

    /// `void getVertexAttribiv(int index, int pname, IntBuffer params)`
    pub fn get_vertex_attribiv(index: i32, pname: i32, params: &IntBuffer) {
        Core::gl().gl_get_vertex_attribiv(index, pname, params)
    }

    /// `boolean isBuffer(int buffer)`
    pub fn is_buffer(buffer: i32) -> bool {
        Core::gl().gl_is_buffer(buffer)
    }

    /// `boolean isEnabled(int cap)`
    pub fn is_enabled(cap: i32) -> bool {
        Core::gl().gl_is_enabled(cap)
    }

    /// `boolean isFramebuffer(int framebuffer)`
    pub fn is_framebuffer(framebuffer: i32) -> bool {
        Core::gl().gl_is_framebuffer(framebuffer)
    }

    /// `boolean isProgram(int program)`
    pub fn is_program(program: i32) -> bool {
        Core::gl().gl_is_program(program)
    }

    /// `boolean isRenderbuffer(int renderbuffer)`
    pub fn is_renderbuffer(renderbuffer: i32) -> bool {
        Core::gl().gl_is_renderbuffer(renderbuffer)
    }

    /// `boolean isShader(int shader)`
    pub fn is_shader(shader: i32) -> bool {
        Core::gl().gl_is_shader(shader)
    }

    /// `boolean isTexture(int texture)`
    pub fn is_texture(texture: i32) -> bool {
        Core::gl().gl_is_texture(texture)
    }

    /// `void linkProgram(int program)`
    pub fn link_program(program: i32) {
        Core::gl().gl_link_program(program)
    }

    /// `void releaseShaderCompiler()`
    pub fn release_shader_compiler() {
        Core::gl().gl_release_shader_compiler()
    }

    /// `void renderbufferStorage(int target, int internalformat, int width, int height)`
    pub fn renderbuffer_storage(target: i32, internalformat: i32, width: i32, height: i32) {
        Core::gl().gl_renderbuffer_storage(target, internalformat, width, height)
    }

    /// `void sampleCoverage(float value, boolean invert)`
    pub fn sample_coverage(value: f32, invert: bool) {
        Core::gl().gl_sample_coverage(value, invert)
    }

    /// `void shaderSource(int shader, String string)`
    pub fn shader_source(shader: i32, string: &str) {
        Core::gl().gl_shader_source(shader, string)
    }

    /// `void stencilFuncSeparate(int face, int func, int ref, int mask)`
    pub fn stencil_func_separate(face: i32, func: i32, ref_: i32, mask: i32) {
        Core::gl().gl_stencil_func_separate(face, func, ref_, mask)
    }

    /// `void stencilMaskSeparate(int face, int mask)`
    pub fn stencil_mask_separate(face: i32, mask: i32) {
        Core::gl().gl_stencil_mask_separate(face, mask)
    }

    /// `void stencilOpSeparate(int face, int fail, int zfail, int zpass)`
    pub fn stencil_op_separate(face: i32, fail: i32, zfail: i32, zpass: i32) {
        Core::gl().gl_stencil_op_separate(face, fail, zfail, zpass)
    }

    /// `void texParameterfv(int target, int pname, FloatBuffer params)`
    pub fn tex_parameterfv(target: i32, pname: i32, params: &FloatBuffer) {
        Core::gl().gl_tex_parameterfv(target, pname, params)
    }

    /// `void texParameteri(int target, int pname, int param)`
    pub fn tex_parameteri(target: i32, pname: i32, param: i32) {
        Core::gl().gl_tex_parameteri(target, pname, param)
    }

    /// `void texParameteriv(int target, int pname, IntBuffer params)`
    pub fn tex_parameteriv(target: i32, pname: i32, params: &IntBuffer) {
        Core::gl().gl_tex_parameteriv(target, pname, params)
    }

    /// `void uniform1f(int location, float x)`
    pub fn uniform1f(location: i32, x: f32) {
        Core::gl().gl_uniform1f(location, x)
    }

    /// `void uniform1fv(int location, int count, FloatBuffer v)`
    pub fn uniform1fv(location: i32, count: i32, v: &FloatBuffer) {
        Core::gl().gl_uniform1fv(location, count, v)
    }

    /// `void uniform1fv(int location, int count, float[] v, int offset)`
    pub fn uniform1fv_array(location: i32, count: i32, v: &[f32], offset: i32) {
        Core::gl().gl_uniform1fv_array(location, count, v, offset)
    }

    /// `void uniform1i(int location, int x)`
    pub fn uniform1i(location: i32, x: i32) {
        Core::gl().gl_uniform1i(location, x)
    }

    /// `void uniform1iv(int location, int count, IntBuffer v)`
    pub fn uniform1iv(location: i32, count: i32, v: &IntBuffer) {
        Core::gl().gl_uniform1iv(location, count, v)
    }

    /// `void uniform1iv(int location, int count, int[] v, int offset)`
    pub fn uniform1iv_array(location: i32, count: i32, v: &[i32], offset: i32) {
        Core::gl().gl_uniform1iv_array(location, count, v, offset)
    }

    /// `void uniform2f(int location, float x, float y)`
    pub fn uniform2f(location: i32, x: f32, y: f32) {
        Core::gl().gl_uniform2f(location, x, y)
    }

    /// `void uniform2fv(int location, int count, FloatBuffer v)`
    pub fn uniform2fv(location: i32, count: i32, v: &FloatBuffer) {
        Core::gl().gl_uniform2fv(location, count, v)
    }

    /// `void uniform2fv(int location, int count, float[] v, int offset)`
    pub fn uniform2fv_array(location: i32, count: i32, v: &[f32], offset: i32) {
        Core::gl().gl_uniform2fv_array(location, count, v, offset)
    }

    /// `void uniform2i(int location, int x, int y)`
    pub fn uniform2i(location: i32, x: i32, y: i32) {
        Core::gl().gl_uniform2i(location, x, y)
    }

    /// `void uniform2iv(int location, int count, IntBuffer v)`
    pub fn uniform2iv(location: i32, count: i32, v: &IntBuffer) {
        Core::gl().gl_uniform2iv(location, count, v)
    }

    /// `void uniform2iv(int location, int count, int[] v, int offset)`
    pub fn uniform2iv_array(location: i32, count: i32, v: &[i32], offset: i32) {
        Core::gl().gl_uniform2iv_array(location, count, v, offset)
    }

    /// `void uniform3f(int location, float x, float y, float z)`
    pub fn uniform3f(location: i32, x: f32, y: f32, z: f32) {
        Core::gl().gl_uniform3f(location, x, y, z)
    }

    /// `void uniform3fv(int location, int count, FloatBuffer v)`
    pub fn uniform3fv(location: i32, count: i32, v: &FloatBuffer) {
        Core::gl().gl_uniform3fv(location, count, v)
    }

    /// `void uniform3fv(int location, int count, float[] v, int offset)`
    pub fn uniform3fv_array(location: i32, count: i32, v: &[f32], offset: i32) {
        Core::gl().gl_uniform3fv_array(location, count, v, offset)
    }

    /// `void uniform3i(int location, int x, int y, int z)`
    pub fn uniform3i(location: i32, x: i32, y: i32, z: i32) {
        Core::gl().gl_uniform3i(location, x, y, z)
    }

    /// `void uniform3iv(int location, int count, IntBuffer v)`
    pub fn uniform3iv(location: i32, count: i32, v: &IntBuffer) {
        Core::gl().gl_uniform3iv(location, count, v)
    }

    /// `void uniform3iv(int location, int count, int[] v, int offset)`
    pub fn uniform3iv_array(location: i32, count: i32, v: &[i32], offset: i32) {
        Core::gl().gl_uniform3iv_array(location, count, v, offset)
    }

    /// `void uniform4f(int location, float x, float y, float z, float w)`
    pub fn uniform4f(location: i32, x: f32, y: f32, z: f32, w: f32) {
        Core::gl().gl_uniform4f(location, x, y, z, w)
    }

    /// `void uniform4fv(int location, int count, FloatBuffer v)`
    pub fn uniform4fv(location: i32, count: i32, v: &FloatBuffer) {
        Core::gl().gl_uniform4fv(location, count, v)
    }

    /// `void uniform4fv(int location, int count, float[] v, int offset)`
    pub fn uniform4fv_array(location: i32, count: i32, v: &[f32], offset: i32) {
        Core::gl().gl_uniform4fv_array(location, count, v, offset)
    }

    /// `void uniform4i(int location, int x, int y, int z, int w)`
    pub fn uniform4i(location: i32, x: i32, y: i32, z: i32, w: i32) {
        Core::gl().gl_uniform4i(location, x, y, z, w)
    }

    /// `void uniform4iv(int location, int count, IntBuffer v)`
    pub fn uniform4iv(location: i32, count: i32, v: &IntBuffer) {
        Core::gl().gl_uniform4iv(location, count, v)
    }

    /// `void uniform4iv(int location, int count, int[] v, int offset)`
    pub fn uniform4iv_array(location: i32, count: i32, v: &[i32], offset: i32) {
        Core::gl().gl_uniform4iv_array(location, count, v, offset)
    }

    /// `void uniformMatrix2fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn uniform_matrix2fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        Core::gl().gl_uniform_matrix2fv(location, count, transpose, value)
    }

    /// `void uniformMatrix2fv(int location, int count, boolean transpose, float[] value, int offset)`
    pub fn uniform_matrix2fv_array(location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {
        Core::gl().gl_uniform_matrix2fv_array(location, count, transpose, value, offset)
    }

    /// `void uniformMatrix3fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn uniform_matrix3fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        Core::gl().gl_uniform_matrix3fv(location, count, transpose, value)
    }

    /// `void uniformMatrix3fv(int location, int count, boolean transpose, float[] value, int offset)`
    pub fn uniform_matrix3fv_array(location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {
        Core::gl().gl_uniform_matrix3fv_array(location, count, transpose, value, offset)
    }

    /// `void uniformMatrix4fv(int location, int count, boolean transpose, FloatBuffer value)`
    pub fn uniform_matrix4fv(location: i32, count: i32, transpose: bool, value: &FloatBuffer) {
        Core::gl().gl_uniform_matrix4fv(location, count, transpose, value)
    }

    /// `void uniformMatrix4fv(int location, int count, boolean transpose, float[] value, int offset)`
    pub fn uniform_matrix4fv_array(location: i32, count: i32, transpose: bool, value: &[f32], offset: i32) {
        Core::gl().gl_uniform_matrix4fv_array(location, count, transpose, value, offset)
    }

    /// `void validateProgram(int program)`
    pub fn validate_program(program: i32) {
        Core::gl().gl_validate_program(program)
    }

    /// `void vertexAttrib1f(int indx, float x)`
    pub fn vertex_attrib1f(indx: i32, x: f32) {
        Core::gl().gl_vertex_attrib1f(indx, x)
    }

    /// `void vertexAttrib1fv(int indx, FloatBuffer values)`
    pub fn vertex_attrib1fv(indx: i32, values: &FloatBuffer) {
        Core::gl().gl_vertex_attrib1fv(indx, values)
    }

    /// `void vertexAttrib2f(int indx, float x, float y)`
    pub fn vertex_attrib2f(indx: i32, x: f32, y: f32) {
        Core::gl().gl_vertex_attrib2f(indx, x, y)
    }

    /// `void vertexAttrib2fv(int indx, FloatBuffer values)`
    pub fn vertex_attrib2fv(indx: i32, values: &FloatBuffer) {
        Core::gl().gl_vertex_attrib2fv(indx, values)
    }

    /// `void vertexAttrib3f(int indx, float x, float y, float z)`
    pub fn vertex_attrib3f(indx: i32, x: f32, y: f32, z: f32) {
        Core::gl().gl_vertex_attrib3f(indx, x, y, z)
    }

    /// `void vertexAttrib3fv(int indx, FloatBuffer values)`
    pub fn vertex_attrib3fv(indx: i32, values: &FloatBuffer) {
        Core::gl().gl_vertex_attrib3fv(indx, values)
    }

    /// `void vertexAttrib4f(int indx, float x, float y, float z, float w)`
    pub fn vertex_attrib4f(indx: i32, x: f32, y: f32, z: f32, w: f32) {
        Core::gl().gl_vertex_attrib4f(indx, x, y, z, w)
    }

    /// `void vertexAttrib4fv(int indx, FloatBuffer values)`
    pub fn vertex_attrib4fv(indx: i32, values: &FloatBuffer) {
        Core::gl().gl_vertex_attrib4fv(indx, values)
    }

    /// `void vertexAttribPointer(int indx, int size, int type, boolean normalized, int stride, Buffer ptr)`
    pub fn vertex_attrib_pointer(indx: i32, size: i32, type_: i32, normalized: bool, stride: i32, ptr: Option<&dyn Buffer>) {
        Core::gl().gl_vertex_attrib_pointer(indx, size, type_, normalized, stride, ptr)
    }

    /// `void vertexAttribPointer(int indx, int size, int type, boolean normalized, int stride, int ptr)`
    pub fn vertex_attrib_pointer_offset(indx: i32, size: i32, type_: i32, normalized: bool, stride: i32, ptr: i32) {
        Core::gl().gl_vertex_attrib_pointer_offset(indx, size, type_, normalized, stride, ptr)
    }
}
