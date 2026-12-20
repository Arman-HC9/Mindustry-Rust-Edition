// port of: Arc-160.8/arc-core/src/arc/mock/MockGL20.java

//! A GL20 that does nothing (headless server, tests).
//!
//! Port notes: the no-op bodies (return 0 / false / null, `glCheckFramebufferStatus` →
//! `Gl.framebufferComplete`) are the default methods of the `GL20` trait.

use crate::graphics::gl20::GL20;

#[derive(Default)]
pub struct MockGL20;

impl MockGL20 {
    pub fn new() -> Self {
        MockGL20
    }
}

impl GL20 for MockGL20 {}
