// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/ScissorStack.java

//! A stack of `Rect` objects to be used for clipping via `GL20#glScissor(int, int, int, int)`. When a new
//! Rect is pushed onto the stack, it will be merged with the current top of stack. The minimum area of overlap is then set as
//! the real top of the stack.
//! @author mzechner
//!
//! Port notes: Java stores the pushed `Rect` itself and modifies it in place; `push` takes `&mut Rect`, applies the same
//! changes to it and stores a copy (later changes to the caller's rect do not affect the stack).

use std::cell::RefCell;

use crate::core::Core;
use crate::graphics::camera::Camera;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::gl::hdpi_utils::HdpiUtils;
use crate::graphics::gl20::GL_SCISSOR_TEST;
use crate::graphics::gl_class::Gl;
use crate::math::geom::rect::Rect;
use crate::math::geom::vec2::Vec2;
use crate::math::mat::Mat;
use crate::rt::java::math_round_f;
use crate::struct_::seq::Seq;

thread_local! {
    static SCISSORS: RefCell<Seq<Rect>> = RefCell::new(Seq::new());
}

pub struct ScissorStack;

impl ScissorStack {
    /// Pushes a new scissor `Rect` onto the stack, merging it with the current top of the stack. The minimal area of overlap
    /// between the top of stack rectangle and the provided rectangle is pushed onto the stack. This will invoke
    /// `GL20#glScissor(int, int, int, int)` with the final top of stack rectangle. In case no scissor is yet on the stack
    /// this will also enable `GL20#GL_SCISSOR_TEST` automatically.
    ///
    /// Any drawing should be flushed before pushing scissors.
    /// @return true if the scissors were pushed. false if the scissor area was zero, in this case the scissors were not pushed and
    /// no drawing should occur.
    pub fn push(scissor: &mut Rect) -> bool {
        Self::fix(scissor);

        let parent = SCISSORS.with(|s| {
            let s = s.borrow();
            if s.size() == 0 { None } else { Some(*s.get(s.size() - 1)) }
        });
        match parent {
            None => {
                if scissor.width < 1.0 || scissor.height < 1.0 {
                    return false;
                }
                Draw::flush();
                Gl::enable(GL_SCISSOR_TEST);
            }
            Some(parent) => {
                // merge scissors
                let min_x = parent.x.max(scissor.x);
                let max_x = (parent.x + parent.width).min(scissor.x + scissor.width);
                if max_x - min_x < 1.0 {
                    return false;
                }

                let min_y = parent.y.max(scissor.y);
                let max_y = (parent.y + parent.height).min(scissor.y + scissor.height);
                if max_y - min_y < 1.0 {
                    return false;
                }

                Draw::flush();
                scissor.x = min_x;
                scissor.y = min_y;
                scissor.width = max_x - min_x;
                scissor.height = 1.0f32.max(max_y - min_y);
            }
        }
        SCISSORS.with(|s| {
            s.borrow_mut().add(*scissor);
        });
        HdpiUtils::gl_scissor(scissor.x as i32, scissor.y as i32, scissor.width as i32, scissor.height as i32);
        true
    }

    /// Pops the current scissor rectangle from the stack and sets the new scissor area to the new top of stack rectangle. In
    /// case no more rectangles are on the stack, `GL20#GL_SCISSOR_TEST` is disabled.
    ///
    /// Any drawing should be flushed before popping scissors.
    pub fn pop() -> Rect {
        Draw::flush();
        let (old, top) = SCISSORS.with(|s| {
            let mut s = s.borrow_mut();
            let old = s.pop();
            let top = if s.size() == 0 { None } else { Some(*s.peek()) };
            (old, top)
        });
        match top {
            None => Gl::disable(GL_SCISSOR_TEST),
            Some(scissor) => HdpiUtils::gl_scissor(scissor.x as i32, scissor.y as i32, scissor.width as i32, scissor.height as i32),
        }
        old
    }

    /// Pushes a scissor in world coordinates (`Core.camera`, identity batch transform).
    pub fn push_world(scissor_world: &mut Rect) -> bool {
        let area = *scissor_world;
        Self::calculate_scissors(Core::camera(), &Mat::new(), &area, scissor_world);
        Self::push(scissor_world)
    }

    /// @return null if there are no scissors.
    pub fn peek() -> Rect {
        SCISSORS.with(|s| *s.borrow().peek())
    }

    /// The number of scissors on the stack (Java: `scissors.size`, package-private).
    pub fn size() -> i32 {
        SCISSORS.with(|s| s.borrow().size())
    }

    fn fix(rect: &mut Rect) {
        rect.x = math_round_f(rect.x) as f32;
        rect.y = math_round_f(rect.y) as f32;
        rect.width = math_round_f(rect.width) as f32;
        rect.height = math_round_f(rect.height) as f32;
        if rect.width < 0.0 {
            rect.width = -rect.width;
            rect.x -= rect.width;
        }
        if rect.height < 0.0 {
            rect.height = -rect.height;
            rect.y -= rect.height;
        }
    }

    /// Calculates a scissor rectangle using 0,0,Core.graphics.getWidth(),Core.graphics.getHeight() as the viewport.
    pub fn calculate_scissors(camera: &Camera, batch_transform: &Mat, area: &Rect, scissor: &mut Rect) {
        let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        Self::calculate_scissors_viewport(camera, 0.0, 0.0, w, h, batch_transform, area, scissor);
    }

    /// Calculates a scissor rectangle in OpenGL ES window coordinates from a `Camera`, a transformation `Mat` and
    /// an axis aligned `Rect`. The rectangle will get transformed by the camera and transform matrices and is then
    /// projected to screen coordinates. Note that only axis aligned rectangles will work with this method. If either the Camera or
    /// the Mat have rotational components, the output of this method will not be suitable for
    /// `GL20#glScissor(int, int, int, int)`.
    /// @param camera the `Camera`
    /// @param batchTransform the transformation `Mat`
    /// @param area the `Rect` to transform to window coordinates
    /// @param scissor the Rect to store the result in
    #[allow(clippy::too_many_arguments)]
    pub fn calculate_scissors_viewport(
        camera: &Camera,
        viewport_x: f32,
        viewport_y: f32,
        viewport_width: f32,
        viewport_height: f32,
        batch_transform: &Mat,
        area: &Rect,
        scissor: &mut Rect,
    ) {
        let mut tmp = Vec2::new(area.x, area.y);
        tmp.mul(batch_transform);
        camera.project_viewport(&mut tmp, viewport_x, viewport_y, viewport_width, viewport_height);
        scissor.x = tmp.x;
        scissor.y = tmp.y;

        tmp = Vec2::new(area.x + area.width, area.y + area.height);
        tmp.mul(batch_transform);
        camera.project_viewport(&mut tmp, viewport_x, viewport_y, viewport_width, viewport_height);
        scissor.width = tmp.x - scissor.x;
        scissor.height = tmp.y - scissor.y;
    }

    /// @return the current viewport in OpenGL ES window coordinates based on the currently applied scissor
    pub fn get_viewport() -> Rect {
        SCISSORS.with(|s| {
            let s = s.borrow();
            if s.size() == 0 {
                Rect::new(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32)
            } else {
                *s.peek()
            }
        })
    }
}
