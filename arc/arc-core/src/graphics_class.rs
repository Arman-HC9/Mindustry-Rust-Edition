// port of: Arc-160.8/arc-core/src/arc/Graphics.java

//! This interface encapsulates communication with the graphics processor.
//!
//! Cursors: `Graphics.Cursor` is the trait [`Cursor`] (backend cursors are `Rc<dyn Cursor>`); a cursor value is either a
//! [`SystemCursor`] or a backend cursor ([`CursorValue`], compared by identity like Java). The per-constant `cursor` override
//! of `SystemCursor` and the private `lastCursor` of `Graphics` are thread-locals.
//!
//! Port notes: `getGL20/setGL20/getGL30/setGL30` are replaced by the single `Core::gl()` slot
//! (`Core::gl30()` gives the GL30 view).

use std::cell::RefCell;
use std::rc::Rc;

use crate::core::Core;
use crate::graphics::color::Color;
use crate::graphics::pixmap::Pixmap;
use crate::graphics::pixmaps::Pixmaps;
use crate::math::mathf::Mathf;
use crate::util::os::OS;
use crate::graphics::gl::gl_version::GLVersion;
use crate::graphics::gl_class::Gl;

/// Class describing the bits per pixel, depth buffer precision, stencil precision and number of MSAA samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferFormat {
    /* number of bits per color channel */
    pub r: i32,
    pub g: i32,
    pub b: i32,
    pub a: i32,
    /* number of bits for depth and stencil buffer */
    pub depth: i32,
    pub stencil: i32,
    /// number of samples for multi-sample anti-aliasing (MSAA)
    pub samples: i32,
    /// whether coverage sampling anti-aliasing is used. in that case you have to clear the coverage buffer as well!
    pub coverage_sampling: bool,
}

impl BufferFormat {
    pub fn new(r: i32, g: i32, b: i32, a: i32, depth: i32, stencil: i32, samples: i32, coverage_sampling: bool) -> Self {
        BufferFormat { r, g, b, a, depth, stencil, samples, coverage_sampling }
    }
}

impl std::fmt::Display for BufferFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "r: {}, g: {}, b: {}, a: {}, depth: {}, stencil: {}, num samples: {}, coverage sampling: {}",
            self.r, self.g, self.b, self.a, self.depth, self.stencil, self.samples, self.coverage_sampling
        )
    }
}

/// A backend cursor (Java `Graphics.Cursor`, which is `Disposable`).
pub trait Cursor {
    fn dispose(&self);

    /// The concrete cursor (backends downcast their own cursors in `setCursor`).
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        None
    }
}

crate::java_enum! {
    /// The system cursors (Java `Graphics.Cursor.SystemCursor`, a `Cursor` whose image may be overridden).
    pub enum SystemCursor {
        arrow,
        ibeam,
        crosshair,
        hand,
        horizontalResize,
        verticalResize,
    }
}

thread_local! {
    /// `SystemCursor.cursor` of each constant
    static SYSTEM_OVERRIDES: RefCell<[Option<Rc<dyn Cursor>>; 6]> = RefCell::new(Default::default());
    /// `Graphics.lastCursor`
    static LAST_CURSOR: RefCell<Option<CursorValue>> = const { RefCell::new(None) };
}

impl SystemCursor {
    /// The custom cursor replacing this system cursor, if any.
    pub fn cursor(self) -> Option<Rc<dyn Cursor>> {
        SYSTEM_OVERRIDES.with(|o| o.borrow()[self.ordinal() as usize].clone())
    }

    /// `set(Cursor cursor)`
    pub fn set(self, cursor: Option<Rc<dyn Cursor>>) {
        SYSTEM_OVERRIDES.with(|o| o.borrow_mut()[self.ordinal() as usize] = cursor);
    }

    /// `dispose()`: disposes the custom cursor (a custom cursor is never a `SystemCursor` here).
    pub fn dispose(self) {
        let cursor = SYSTEM_OVERRIDES.with(|o| o.borrow_mut()[self.ordinal() as usize].take());
        if let Some(c) = cursor {
            c.dispose();
        }
    }
}

/// A `Cursor` reference: a system cursor or a backend cursor.
#[derive(Clone)]
pub enum CursorValue {
    System(SystemCursor),
    Custom(Rc<dyn Cursor>),
}

impl PartialEq for CursorValue {
    /// Java reference equality.
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (CursorValue::System(a), CursorValue::System(b)) => a == b,
            (CursorValue::Custom(a), CursorValue::Custom(b)) => std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b)),
            _ => false,
        }
    }
}

impl From<SystemCursor> for CursorValue {
    fn from(c: SystemCursor) -> Self {
        CursorValue::System(c)
    }
}

impl From<Rc<dyn Cursor>> for CursorValue {
    fn from(c: Rc<dyn Cursor>) -> Self {
        CursorValue::Custom(c)
    }
}

pub trait Graphics {
    /// The concrete graphics (backends that keep a typed reference to their `Graphics`, like `HeadlessApplication`).
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        None
    }

    /// Returns whether OpenGL ES 3.0 is available (then `Core::gl30()` gives access to GL30 functionality).
    fn is_gl30_available(&self) -> bool;

    /// Clears the color buffer using the specified color.
    fn clear(&mut self, r: f32, g: f32, b: f32, a: f32) {
        Gl::clear_color(r, g, b, a);
        Gl::clear(crate::graphics::gl20::GL_COLOR_BUFFER_BIT);
    }

    /// Clears the color buffer using the specified color (Java `clear(Color color)`).
    fn clear_color(&mut self, color: &Color) {
        self.clear(color.r, color.g, color.b, color.a);
    }

    /// @return the `GLVersion` of this Graphics instance
    fn get_gl_version(&self) -> &GLVersion;

    /// @return the format of the color, depth and stencil buffer (`null` → `None`)
    fn get_buffer_format(&self) -> Option<BufferFormat>;

    fn get_width(&self) -> i32;
    fn get_height(&self) -> i32;

    fn is_portrait(&self) -> bool {
        self.get_width() < self.get_height()
    }

    fn get_aspect(&self) -> f32 {
        self.get_width() as f32 / self.get_height() as f32
    }

    /// Whether the window is hidden (minimized or tiny).
    fn is_hidden(&self) -> bool {
        self.get_width() < 2 || self.get_height() < 2
    }

    fn get_back_buffer_width(&self) -> i32;
    fn get_back_buffer_height(&self) -> i32;

    /// Safe insets on mobile devices: left, right, top, bottom.
    fn get_safe_insets(&self) -> [i32; 4] {
        [0; 4]
    }

    /// Id of the current frame.
    fn get_frame_id(&self) -> i64;
    /// Time span between the current frame and the last frame in seconds.
    fn get_delta_time(&self) -> f32;
    fn get_frames_per_second(&self) -> i32;
    fn get_ppi_x(&self) -> f32;
    fn get_ppi_y(&self) -> f32;
    fn get_ppc_x(&self) -> f32;
    fn get_ppc_y(&self) -> f32;
    fn get_density(&self) -> f32;

    /// Returns whether fullscreen was set successfully.
    fn set_fullscreen(&mut self, _fullscreen: bool) -> bool {
        false
    }
    fn set_window_position(&mut self, _x: i32, _y: i32) {}
    fn set_window_size(&mut self, _width: i32, _height: i32) {}
    fn set_title(&mut self, title: &str);
    fn set_vsync(&mut self, vsync: bool);
    fn supports_extension(&self, extension: &str) -> bool;
    fn set_preferred_fps(&mut self, _fps: i32) {}
    fn is_continuous_rendering(&self) -> bool;
    fn set_continuous_rendering(&mut self, is_continuous: bool);
    fn request_rendering(&mut self);
    fn is_fullscreen(&self) -> bool;

    /// @return whether instancing with glVertexAttribDivisor and glDrawElementsInstanced is available on this platform.
    fn supports_instancing(&self) -> bool {
        if OS::get().is_android || OS::get().is_ios {
            //instancing via glDrawElementsInstanced + glVertexAttribDivisor is available on GL ES 3.0
            self.is_gl30_available()
        } else {
            //otherwise, only >= Gl 3.3 has glVertexAttribDivisor on desktop
            self.get_gl_version().at_least(3, 3)
        }
    }

    /// Create a new cursor represented by the `Pixmap`. The Pixmap must be in RGBA8888 format, width & height must be
    /// powers-of-two greater than zero (not necessarily equal) and of a certain minimum size (32x32 is a safe bet), and alpha
    /// transparency must be single-bit (i.e., 0x00 or 0xFF only). This function returns a Cursor object that can be set as the
    /// system cursor by calling `setCursor(Cursor)`.
    /// @param xHotspot the x location of the hotspot pixel within the cursor image (origin top-left corner)
    /// @param yHotspot the y location of the hotspot pixel within the cursor image (origin top-left corner)
    /// @return a cursor object that can be used by calling `setCursor(Cursor)` or null if not supported
    fn new_cursor(&mut self, pixmap: &Pixmap, x_hotspot: i32, y_hotspot: i32) -> Option<Rc<dyn Cursor>>;

    /// Creates a new cursor by scaling a pixmap and adding an outline.
    /// (Java: `newCursor(Pixmap pixmap, int scaling, Color outlineColor, int outlineThickness)`)
    fn new_cursor_outline(&mut self, mut pixmap: Pixmap, scaling: i32, outline_color: &Color, outline_thickness: i32) -> Option<Rc<dyn Cursor>> {
        let mut out = pixmap.outline_color(outline_color, outline_thickness);
        let mut out2 = Pixmaps::scale(&out, scaling as f32);

        if !Mathf::is_power_of_two(out2.width) {
            let mut old = out2;
            out2 = Pixmaps::resize(&old, Mathf::next_power_of_two(old.width), Mathf::next_power_of_two(old.width));
            old.dispose();
        }

        out.dispose();
        pixmap.dispose();

        let cur = self.new_cursor(&out2, out2.width / 2, out2.height / 2);
        out2.dispose();
        cur
    }

    /// Creates a new cursor by file name. (Java: `newCursor(String filename, int scale)`)
    /// @param filename the name of the cursor .png file, found in the internal file "cursors/{name}.png"
    fn new_cursor_scaled(&mut self, filename: &str, scale: i32) -> Option<Rc<dyn Cursor>> {
        if scale == 1 || OS::get().is_android || OS::get().is_ios {
            return self.new_cursor_named(filename);
        }
        let mut base = Pixmap::new_file(&Core::files().internal(&format!("cursors/{filename}.png")));
        // (Java resolves `scale(base, base.width * scale, base.height * scale)` to `scale(Pixmap, float scalex, float scaley)`)
        let mut result = Pixmaps::scale_xy(&base, (base.width * scale) as f32, (base.height * scale) as f32);
        base.dispose();
        let cur = self.new_cursor(&result, result.width / 2, result.height / 2);
        result.dispose();
        cur
    }

    /// Creates a new cursor by file name. (Java: `newCursor(String filename)`)
    /// @param filename the name of the cursor .png file, found in the internal file "cursors/{name}.png"
    fn new_cursor_named(&mut self, filename: &str) -> Option<Rc<dyn Cursor>> {
        let mut p = Pixmap::new_file(&Core::files().internal(&format!("cursors/{filename}.png")));
        let result = self.new_cursor(&p, p.width / 2, p.height / 2);
        p.dispose();
        result
    }

    /// Creates a new cursor by file name. (Java: `newCursor(String filename, int scaling, Color outlineColor, int outlineScaling)`)
    /// @param filename the name of the cursor .png file, found in the internal file "cursors/{name}.png"
    fn new_cursor_named_outline(&mut self, filename: &str, scaling: i32, outline_color: &Color, outline_scaling: i32) -> Option<Rc<dyn Cursor>> {
        let p = Pixmap::new_file(&Core::files().internal(&format!("cursors/{filename}.png")));
        self.new_cursor_outline(p, scaling, outline_color, outline_scaling)
    }

    /// Sets the cursor to the default value, e.g. `SystemCursor#arrow`.
    fn restore_cursor(&mut self) {
        self.cursor(CursorValue::System(SystemCursor::arrow));
    }

    /// Sets the mouse cursor to the specified cursor. This is a hint and may not have an effect on some backends.
    fn cursor(&mut self, cursor: CursorValue) {
        if LAST_CURSOR.with(|l| l.borrow().as_ref() == Some(&cursor)) {
            return;
        }

        match &cursor {
            CursorValue::System(system) => match system.cursor() {
                Some(custom) => self.set_cursor(&custom),
                None => self.set_system_cursor(*system),
            },
            CursorValue::Custom(custom) => self.set_cursor(custom),
        }

        LAST_CURSOR.with(|l| *l.borrow_mut() = Some(cursor));
    }

    /// `setCursor(Cursor cursor)`
    fn set_cursor(&mut self, cursor: &Rc<dyn Cursor>);

    /// `setSystemCursor(SystemCursor systemCursor)`
    fn set_system_cursor(&mut self, system_cursor: SystemCursor);

    /// Disposes the custom cursors of the system cursors.
    fn dispose(&mut self) {
        for cursor in SystemCursor::values() {
            cursor.dispose();
        }
    }
}
