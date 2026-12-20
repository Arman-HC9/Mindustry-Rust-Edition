// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/Bloom.java

//! Bloomlib allow easy but efficient way to add bloom effect as post process effect.
//! @author kalle_h

use crate::core::Core;
use crate::graphics::gl::frame_buffer::FrameBuffer;
use crate::graphics::gl::shader::Shader;
use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::Format;
use crate::rt::throwable::try_catch;

pub struct Bloom {
    /// how many blur pass
    pub blur_passes: i32,
    /// Whether blending is used.
    pub blending: bool,
    threshold_shader: Shader,
    bloom_shader: Shader,
    blur_shader: Shader,
    buffer: FrameBuffer,
    ping_pong1: FrameBuffer,
    ping_pong2: FrameBuffer,
    bloom_intensity: f32,
    original_intensity: f32,
    threshold: f32,
    capturing: bool,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

impl Bloom {
    /// Rebind shaders, call this on context restore (Android).
    pub fn resume(&mut self) {
        self.bloom_shader.bind();
        self.bloom_shader.set_uniformi("u_texture1", 1);

        self.set_size(self.ping_pong1.get_width(), self.ping_pong1.get_height());
        self.set_threshold(self.threshold);
        self.set_bloom_intensity(self.bloom_intensity);
        self.set_original_intensity(self.original_intensity);
    }

    /// Initialize bloom class that capsulate original scene capturate, processing and rendering bloom effect. FrameBuffers are
    /// a quarter of the screen size, without depth and without blending.
    pub fn new() -> Self {
        let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
        Self::init(w / 4, h / 4, false, false)
    }

    /// `Bloom(boolean useBlending)`
    pub fn new_blending(use_blending: bool) -> Self {
        let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
        Self::init(w / 4, h / 4, false, use_blending)
    }

    /// Initialize bloom class that capsulate original scene capturate, processing and rendering bloom effect. Do nothing with the
    /// size of the bloom buffers.
    /// @param width how wide the bloom FBO's are
    /// @param height how tall the bloom FBO's are
    /// @param hasDepth do rendering need depth buffer
    /// @param useBlending does fbo need alpha channel and is blending enabled when final image is rendered. This allow to combine
    /// background graphics and only do blooming on certain objects param use32bitFBO does fbo use higher precision than
    /// 16bits.
    pub fn new_size(width: i32, height: i32, has_depth: bool, use_blending: bool) -> Self {
        Self::init(width, height, has_depth, use_blending)
    }

    /// `resize(int width, int height)`
    pub fn resize(&mut self, width: i32, height: i32) {
        self.resize_scaled(width, height, 4);
    }

    /// `resize(int width, int height, int scaling)`
    pub fn resize_scaled(&mut self, width: i32, height: i32, scaling: i32) {
        let changed = self.ping_pong1.get_width() != width / scaling || self.ping_pong1.get_height() != height / scaling;

        if changed {
            self.ping_pong1.resize(width / scaling, height / scaling);
            self.ping_pong2.resize(width / scaling, height / scaling);
            self.buffer.resize(width, height);
            self.set_size(width / scaling, height / scaling);
        }
    }

    fn init(width: i32, height: i32, has_depth: bool, use_blending: bool) -> Self {
        //rgba8888 is generally well-supported, rgb888 may be slower
        let format = Format::rgba8888;

        let (gw, gh) = (Core::graphics().get_width(), Core::graphics().get_height());
        let buffer = FrameBuffer::new_format_depth(format, gw, gh, has_depth);
        let ping_pong1 = FrameBuffer::new_format_depth(format, width, height, false);
        let ping_pong2 = FrameBuffer::new_format_depth(format, width, height, false);

        let alpha = if use_blending { "alpha_" } else { "" };

        let bloom_shader = Self::create_shader("screenspace", &format!("{alpha}bloom"));
        let threshold_shader = Self::create_shader("screenspace", &format!("{alpha}threshold"));
        let blur_shader = Self::create_shader("blurspace", &format!("{alpha}gaussian"));

        let mut b = Bloom {
            blur_passes: 1,
            blending: use_blending,
            threshold_shader,
            bloom_shader,
            blur_shader,
            buffer,
            ping_pong1,
            ping_pong2,
            bloom_intensity: 0.0,
            original_intensity: 0.0,
            threshold: 0.0,
            capturing: false,
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };

        b.set_size(width, height);
        b.set_bloom_intensity(2.5);
        b.set_original_intensity(1.0);
        b.set_threshold(0.5);

        b.bloom_shader.bind();
        b.bloom_shader.set_uniformi("u_texture1", 1);
        b
    }

    /// Set clearing color for capturing buffer
    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.r = r;
        self.g = g;
        self.b = b;
        self.a = a;
    }

    /// Call this before rendering scene.
    pub fn capture(&mut self) {
        if !self.capturing {
            self.capturing = true;
            self.buffer.begin();
            Gl::clear_color(self.r, self.g, self.b, self.a);
            Gl::clear(Gl::colorBufferBit | Gl::depthBufferBit);
        }
    }

    /// Pause capturing to fbo.
    pub fn capture_pause(&mut self) {
        if self.capturing {
            self.capturing = false;
            self.buffer.end();
        }
    }

    /// Start capturing again after pause, no clearing is done to buffer.
    pub fn capture_continue(&mut self) {
        if !self.capturing {
            self.capturing = true;
            self.buffer.begin();
        }
    }

    /// Call this after scene. Renders the bloomed scene.
    pub fn render(&mut self) {
        if self.capturing {
            self.capturing = false;
            self.buffer.end();
        }

        Gl::disable(Gl::blend);
        Gl::disable(Gl::depthTest);
        Gl::depth_mask(false);

        //cut bright areas of the picture and blit to smaller fbo

        self.ping_pong1.begin();
        self.buffer.blit(&self.threshold_shader);
        self.ping_pong1.end();

        //blur
        for _ in 0..self.blur_passes {
            // horizontal
            self.ping_pong2.begin();
            self.blur_shader.bind();
            self.blur_shader.set_uniformf2("dir", 1.0, 0.0);
            self.ping_pong1.blit(&self.blur_shader);
            self.ping_pong2.end();

            // vertical
            self.ping_pong1.begin();
            self.blur_shader.bind();
            self.blur_shader.set_uniformf2("dir", 0.0, 1.0);
            self.ping_pong2.blit(&self.blur_shader);
            self.ping_pong1.end();
        }

        if self.blending {
            Gl::enable(Gl::blend);
            Gl::blend_func(Gl::srcAlpha, Gl::oneMinusSrcAlpha);
        }

        self.ping_pong1.get_texture().bind_unit(1);
        self.buffer.blit(&self.bloom_shader);
    }

    /// set intensity for bloom. higher mean more brightening for spots that are over threshold
    /// @param intensity multiplier for blurred texture in combining phase. must be positive.
    pub fn set_bloom_intensity(&mut self, intensity: f32) {
        self.bloom_intensity = intensity;
        self.bloom_shader.bind();
        self.bloom_shader.set_uniformf("BloomIntensity", intensity);
    }

    /// set intensity for original scene. under 1 mean darkening and over 1 means lightening
    /// @param intensity multiplier for captured texture in combining phase. must be positive.
    pub fn set_original_intensity(&mut self, intensity: f32) {
        self.original_intensity = intensity;
        self.bloom_shader.bind();
        self.bloom_shader.set_uniformf("OriginalIntensity", intensity);
    }

    /// Treshold for bright parts. everything under threshold is clamped to 0
    /// @param threshold must be in range 0..1
    pub fn set_threshold(&mut self, threshold: f32) {
        self.threshold = threshold;
        self.threshold_shader.bind();
        self.threshold_shader.set_uniformf2("threshold", threshold, 1.0 / (1.0 - threshold));
    }

    fn set_size(&mut self, width: i32, height: i32) {
        self.blur_shader.bind();
        self.blur_shader.set_uniformf2("size", width as f32, height as f32);
    }

    pub fn buffer(&mut self) -> &mut FrameBuffer {
        &mut self.buffer
    }

    /// Call this when application is exiting.
    pub fn dispose(&mut self) {
        let _ = try_catch(|| {
            self.buffer.dispose();
            self.ping_pong1.dispose();
            self.ping_pong2.dispose();

            self.blur_shader.dispose();
            self.bloom_shader.dispose();
            self.threshold_shader.dispose();
        });
    }

    fn create_shader(vertex_name: &str, fragment_name: &str) -> Shader {
        let files = Core::files();
        Shader::new_files(&files.internal(&format!("bloomshaders/{vertex_name}.vert")), &files.internal(&format!("bloomshaders/{fragment_name}.frag")))
    }
}
