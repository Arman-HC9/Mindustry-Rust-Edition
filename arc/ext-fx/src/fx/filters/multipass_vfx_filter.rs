// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/MultipassVfxFilter.java

//! The base class for any multi-pass filter. Usually a multi-pass filter will make use of one or more single-pass filters,
//! promoting composition over inheritance.

use crate::fx::util::ping_pong_buffer::PingPongBuffer;

pub trait MultipassVfxFilter {
    /// @see FxFilter#resize(int, int)
    fn resize(&mut self, _width: i32, _height: i32) {}

    /// @see FxFilter#rebind()
    fn set_params(&mut self);

    fn render(&mut self, ping_pong_buffer: &mut PingPongBuffer);

    /// `Disposable.dispose()`
    fn dispose(&mut self);
}
