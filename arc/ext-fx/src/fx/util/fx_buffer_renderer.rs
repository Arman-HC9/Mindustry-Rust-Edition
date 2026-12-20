// port of: Arc-160.8/extensions/fx/src/arc/fx/util/FxBufferRenderer.java

//! Simple renderer that is capable of drawing textures onto the screen or into another buffer.

use arc_core::core::Core;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::gl_class::Gl;

use crate::fx::fx_filter::FrameBufferRef;

pub struct FxBufferRenderer {
    shader: Shader,
}

impl Default for FxBufferRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl FxBufferRenderer {
    pub fn new() -> Self {
        let shader = Shader::new(
            "attribute vec4 a_position;\n\
             attribute vec2 a_texCoord0;\n\
             varying vec2 v_texCoords;\n\
             void main(){\n    \
             v_texCoords = a_texCoord0;\n    \
             gl_Position = a_position;\n\
             }",
            "varying vec2 v_texCoords;\n\
             uniform sampler2D u_texture0;\n\
             void main(){\n    \
             gl_FragColor = texture2D(u_texture0, v_texCoords);\n\
             }",
        );

        let r = FxBufferRenderer { shader };
        r.rebind();
        r
    }

    pub fn dispose(&self) {
        self.shader.dispose();
    }

    pub fn rebind(&self) {
        self.shader.bind();
        self.shader.set_uniformi("u_texture0", 0);
    }

    pub fn render_to_screen(&self, input: &FrameBufferRef) {
        let (w, h) = (Core::graphics().get_back_buffer_width(), Core::graphics().get_back_buffer_height());
        self.render_to_screen_area(input, 0, 0, w, h);
    }

    /// `renderToScreen(FrameBuffer input, int x, int y, int width, int height)`
    pub fn render_to_screen_area(&self, input: &FrameBufferRef, x: i32, y: i32, width: i32, height: i32) {
        Gl::viewport(x, y, width, height);

        input.borrow().blit(&self.shader);
    }

    pub fn render_to_fbo(&self, input: &FrameBufferRef, output: &FrameBufferRef) {
        output.borrow_mut().begin();
        input.borrow().blit(&self.shader);
        output.borrow_mut().end();
    }
}
