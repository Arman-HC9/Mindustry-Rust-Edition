// port of: Arc-160.8/arc-core/src/arc/graphics/Blending.java

//! Blending modes, can be instantiated to make custom blending.

use crate::graphics::gl_class::Gl;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blending {
    pub src: i32,
    pub dst: i32,
    pub src_alpha: i32,
    pub dst_alpha: i32,
    /// Port of the anonymous subclass of `Blending.disabled` (its `apply` disables blending).
    disables: bool,
}

impl Blending {
    pub const normal: Blending = Blending::new4(Gl::srcAlpha, Gl::oneMinusSrcAlpha, Gl::one, Gl::oneMinusSrcAlpha);
    pub const additive: Blending = Blending::new4(Gl::srcAlpha, Gl::one, Gl::one, Gl::oneMinusSrcAlpha);
    pub const disabled: Blending = Blending {
        src: Gl::srcAlpha,
        dst: Gl::oneMinusSrcAlpha,
        src_alpha: Gl::one,
        dst_alpha: Gl::oneMinusSrcAlpha,
        disables: true,
    };

    /// `Blending(int src, int dst)`
    pub const fn new(src: i32, dst: i32) -> Self {
        Blending { src, dst, src_alpha: src, dst_alpha: dst, disables: false }
    }

    /// `Blending(int src, int dst, int srcAlpha, int dstAlpha)`
    pub const fn new4(src: i32, dst: i32, src_alpha: i32, dst_alpha: i32) -> Self {
        Blending { src, dst, src_alpha, dst_alpha, disables: false }
    }

    /// Enables/disables blending and sets the correct GL blend function.
    pub fn apply(&self) {
        if self.disables {
            Gl::disable(Gl::blend);
            return;
        }
        Gl::enable(Gl::blend);
        Gl::blend_func_separate(self.src, self.dst, self.src_alpha, self.dst_alpha);
    }
}
