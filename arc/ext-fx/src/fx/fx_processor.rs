// port of: Arc-160.8/extensions/fx/src/arc/fx/FxProcessor.java

//! Provides a way to beginCapture the rendered scene to an off-screen buffer and to apply a chain of effects on it before
//! rendering to screen.
//!
//! Effects can be added or removed via `addEffect(FxFilter)` and `removeEffect(FxFilter)`.
//! @author bmanuel
//! @author metaphore
//!
//! Port notes: filters are compared by identity (`Rc::ptr_eq`), like the Java `ObjectIntMap`/`Seq.remove` on objects
//! without `equals`. The Java priority sort uses `priorities.get(effect, 0)` (the *added* effect, not the lambda argument),
//! so every key is equal and the stable sort keeps insertion order: the port keeps insertion order.

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::pixmap::Format;
use arc_core::graphics::texture::{TextureFilter, TextureWrap};

use crate::fx::fx_filter::{FrameBufferRef, FxFilterRef};
use crate::fx::util::fx_buffer_renderer::FxBufferRenderer;
use crate::fx::util::ping_pong_buffer::PingPongBuffer;

pub struct FxProcessor {
    priorities: Vec<(FxFilterRef, i32)>,
    /// All effects ever added.
    effects_all: Vec<FxFilterRef>,
    /// Maintains a per-frame updated list of enabled effects
    effects_enabled: Vec<FxFilterRef>,

    /// A mesh that is shared among basic filters to draw to full screen.
    buffer_renderer: FxBufferRenderer,

    fbo_format: Format,
    ping_pong_buffer: PingPongBuffer,

    disabled: bool,
    capturing: bool,
    has_captured: bool,
    applying_effects: bool,

    blending_enabled: bool,

    width: i32,
    height: i32,
}

impl FxProcessor {
    pub fn new() -> Self {
        let (w, h) = (Core::graphics().get_back_buffer_width(), Core::graphics().get_back_buffer_height());
        Self::new_format(Format::rgba8888, w, h)
    }

    /// `FxProcessor(int w, int h)`
    pub fn new_size(w: i32, h: i32) -> Self {
        Self::new_format(Format::rgba8888, w, h)
    }

    /// `FxProcessor(Format fboFormat, int bufferWidth, int bufferHeight)`
    pub fn new_format(fbo_format: Format, buffer_width: i32, buffer_height: i32) -> Self {
        Self::new_full(fbo_format, buffer_width, buffer_height, false, false)
    }

    /// `FxProcessor(Format fboFormat, int bufferWidth, int bufferHeight, boolean depth, boolean stencil)`
    pub fn new_full(fbo_format: Format, buffer_width: i32, buffer_height: i32, depth: bool, stencil: bool) -> Self {
        let buffer_renderer = FxBufferRenderer::new();
        FxProcessor {
            priorities: Vec::new(),
            effects_all: Vec::new(),
            effects_enabled: Vec::new(),
            buffer_renderer,
            fbo_format,
            ping_pong_buffer: PingPongBuffer::new_full(fbo_format, buffer_width, buffer_height, depth, stencil),
            disabled: false,
            capturing: false,
            has_captured: false,
            applying_effects: false,
            blending_enabled: false,
            width: buffer_width,
            height: buffer_height,
        }
    }

    pub fn dispose(&mut self) {
        self.ping_pong_buffer.dispose();
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        if self.width != width || self.height != height {
            self.width = width;
            self.height = height;

            self.ping_pong_buffer.resize(width, height);

            for filter in &self.effects_all {
                let mut f = filter.borrow_mut();
                f.resize(width, height);
                f.rebind();
            }
        }
    }

    pub fn rebind(&mut self) {
        self.buffer_renderer.rebind();

        for filter in &self.effects_all {
            filter.borrow_mut().rebind();
        }
    }

    pub fn get_width(&self) -> i32 {
        self.width
    }

    pub fn get_height(&self) -> i32 {
        self.height
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Sets whether or not the post-processor should be disabled
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    pub fn is_blending_enabled(&self) -> bool {
        self.blending_enabled
    }

    /// Enables OpenGL blending for the effect chain rendering stage. Disabled by default.
    pub fn set_blending_enabled(&mut self, blending_enabled: bool) {
        self.blending_enabled = blending_enabled;
    }

    /// Returns the internal framebuffer format, computed from the parameters specified during construction. NOTE: the
    /// returned Format will be valid after construction and NOT early!
    pub fn get_framebuffer_format(&self) -> Format {
        self.fbo_format
    }

    pub fn set_buffer_texture_params(&mut self, u: TextureWrap, v: TextureWrap, min: TextureFilter, mag: TextureFilter) {
        self.ping_pong_buffer.set_texture_params(u, v, min, mag);
    }

    pub fn set_texture_filter(&mut self, filter: TextureFilter) {
        self.set_buffer_texture_params(TextureWrap::clampToEdge, TextureWrap::clampToEdge, filter, filter);
    }

    pub fn is_capturing(&self) -> bool {
        self.capturing
    }

    pub fn is_applying_effects(&self) -> bool {
        self.applying_effects
    }

    pub fn has_result(&self) -> bool {
        self.has_captured
    }

    /// @return the last active destination buffer.
    pub fn get_result_buffer(&self) -> FrameBufferRef {
        self.ping_pong_buffer.get_dst_buffer()
    }

    /// @return the internal ping-pong buffer.
    pub fn get_ping_pong_buffer(&mut self) -> &mut PingPongBuffer {
        &mut self.ping_pong_buffer
    }

    pub fn has_enabled_effects(&self) -> bool {
        self.effects_all.iter().any(|fx| !fx.borrow().is_disabled())
    }

    /// Adds an effect to the effect chain and transfers ownership to the VfxManager. The order of the inserted effects IS
    /// important, since effects will be applied in a FIFO fashion, the first added is the first being applied.
    ///
    /// For more control over the order supply the effect with a priority - `addEffect(FxFilter, int)`.
    pub fn add_effect(&mut self, effect: FxFilterRef) {
        self.add_effect_priority(effect, 0);
    }

    /// `addEffect(FxFilter effect, int priority)`
    pub fn add_effect_priority(&mut self, effect: FxFilterRef, priority: i32) {
        self.effects_all.push(effect.clone());
        self.put_priority(&effect, priority);
        // effectsAll.sort(e -> priorities.get(effect, 0)): constant key, the stable sort changes nothing.
        let mut e = effect.borrow_mut();
        e.resize(self.width, self.height);
        e.rebind();
    }

    fn put_priority(&mut self, effect: &FxFilterRef, priority: i32) {
        match self.priorities.iter_mut().find(|(e, _)| Rc::ptr_eq(e, effect)) {
            Some(entry) => entry.1 = priority,
            None => self.priorities.push((effect.clone(), priority)),
        }
    }

    /// Removes the specified effect from the effect chain.
    pub fn remove_effect(&mut self, effect: &FxFilterRef) {
        if let Some(i) = self.effects_all.iter().position(|e| Rc::ptr_eq(e, effect)) {
            self.effects_all.remove(i);
        }
    }

    /// Removes all effects from the effect chain.
    pub fn remove_all_effects(&mut self) {
        self.effects_all.clear();
    }

    /// Changes the order of the effect in the effect chain.
    pub fn set_effect_priority(&mut self, effect: &FxFilterRef, priority: i32) {
        self.put_priority(effect, priority);
        // effectsAll.sort(e -> priorities.get(effect, 0)): constant key, the stable sort changes nothing.
    }

    /// Cleans up managed `PingPongBuffer`s' with `Color#clear`.
    pub fn clear(&mut self) {
        self.clear_color(&Color::clear);
    }

    /// Cleans up managed `PingPongBuffer`s' with specified color. (`clear(Color color)`)
    pub fn clear_color(&mut self, color: &Color) {
        if self.capturing {
            panic!("IllegalStateException: Cannot clean up buffers when capturing.");
        }
        if self.applying_effects {
            panic!("IllegalStateException: Cannot clean up buffers when applying effects.");
        }

        self.ping_pong_buffer.clear(color);
        self.has_captured = false;
    }

    /// Starts capturing the scene.
    /// @return true or false, whether or not capturing has been initiated. Capturing will fail if the manager is disabled
    /// or capturing is already started.
    pub fn begin(&mut self) -> bool {
        if self.applying_effects {
            panic!("IllegalStateException: You cannot capture when you're applying the effects.");
        }

        if self.disabled {
            return false;
        }
        if self.capturing {
            return false;
        }

        Draw::flush();

        self.capturing = true;
        self.ping_pong_buffer.begin();
        true
    }

    /// Stops capturing the scene.
    /// @return false if there was no capturing before that call.
    pub fn end(&mut self) -> bool {
        if !self.capturing {
            return false;
        }

        Draw::flush();

        self.has_captured = true;
        self.capturing = false;
        self.ping_pong_buffer.end();
        true
    }

    /// Applies the effect chain, if there is one.
    pub fn apply_effects(&mut self) {
        if self.capturing {
            panic!("IllegalStateException: You should call VfxManager.endCapture() before applying the effects.");
        }

        if self.disabled {
            return;
        }
        if !self.has_captured {
            return;
        }

        for e in &self.effects_all {
            e.borrow_mut().update();
        }

        self.effects_enabled.clear();
        self.effects_enabled.extend(self.effects_all.iter().filter(|e| !e.borrow().is_disabled()).cloned());
        let effect_chain = self.effects_enabled.clone();

        self.applying_effects = true;
        let count = effect_chain.len();
        if count > 0 {
            // Enable blending to preserve buffer's alpha values.
            if self.blending_enabled {
                Gl::enable(Gl::blend);
            } else {
                //disable otherwise
                Gl::disable(Gl::blend);
            }

            Gl::disable(Gl::cullFace);
            Gl::disable(Gl::depthTest);

            // Render the effect chain.
            self.ping_pong_buffer.swap(); // Swap buffers to get captured result in src buffer.
            self.ping_pong_buffer.begin();
            for (i, effect) in effect_chain.iter().enumerate() {
                let (src, dst) = (self.ping_pong_buffer.get_src_buffer(), self.ping_pong_buffer.get_dst_buffer());
                effect.borrow_mut().render_to(&src, &dst);
                if i < count - 1 {
                    self.ping_pong_buffer.swap();
                }
            }
            self.ping_pong_buffer.end();

            // Ensure default texture unit #0 is active.
            Gl::active_texture(Gl::texture0); //TODO Do we need this?

            if self.blending_enabled {
                Gl::disable(Gl::blend);
            }
        }
        self.applying_effects = false;
    }

    pub fn render(&mut self) {
        if self.capturing {
            panic!("IllegalStateException: You should call VfxManager.endCapture() before rendering the result.");
        }
        if self.disabled {
            return;
        }
        if !self.has_captured {
            return;
        }

        // Enable blending to preserve buffer's alpha values.
        if self.blending_enabled {
            Gl::enable(Gl::blend);
        } else {
            Gl::disable(Gl::blend);
        }
        self.buffer_renderer.render_to_screen(&self.ping_pong_buffer.get_dst_buffer());
        if self.blending_enabled {
            Gl::disable(Gl::blend);
        }
    }

    /// `render(int x, int y, int width, int height)`
    pub fn render_area(&mut self, x: i32, y: i32, width: i32, height: i32) {
        if self.capturing {
            panic!("IllegalStateException: You should call VfxManager.endCapture() before rendering the result.");
        }
        if self.disabled {
            return;
        }
        if !self.has_captured {
            return;
        }

        // Enable blending to preserve buffer's alpha values.
        if self.blending_enabled {
            Gl::enable(Gl::blend);
        }
        self.buffer_renderer.render_to_screen_area(&self.ping_pong_buffer.get_dst_buffer(), x, y, width, height);
        if self.blending_enabled {
            Gl::disable(Gl::blend);
        }
    }

    /// `render(FrameBuffer output)`
    pub fn render_fbo(&mut self, output: &FrameBufferRef) {
        if self.capturing {
            panic!("IllegalStateException: You should call VfxManager.endCapture() before rendering the result.");
        }
        if self.disabled {
            return;
        }
        if !self.has_captured {
            return;
        }

        // Enable blending to preserve buffer's alpha values.
        if self.blending_enabled {
            Gl::enable(Gl::blend);
        }
        self.buffer_renderer.render_to_fbo(&self.ping_pong_buffer.get_dst_buffer(), output);
        if self.blending_enabled {
            Gl::disable(Gl::blend);
        }
    }
}

impl Default for FxProcessor {
    fn default() -> Self {
        Self::new()
    }
}
