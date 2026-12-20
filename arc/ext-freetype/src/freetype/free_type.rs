// port of: Arc-160.8/extensions/freetype/src/arc/freetype/FreeType.java

//! A thin wrapper over the FreeType library.
//!
//! Port notes: the JNI natives' C bodies are written against `freetype-sys` (the system libfreetype). Objects keep the raw
//! address (`Pointer.address`, an `i64` as in Java). Font bytes handed to `FT_New_Memory_Face` must outlive the face: the
//! library keeps them (`fontData`, keyed by face address) until the face is disposed. Bitmap buffers are copied out
//! (`getBuffer()` → `Vec<u8>`; Java wraps the FreeType memory in a direct buffer and reads it once).

#![allow(non_upper_case_globals)]

use std::cell::RefCell;
use std::os::raw::{c_long, c_uint, c_ulong};
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, Ordering};

use freetype_sys as ft;

use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::struct_::long_map::LongMap;

pub const FT_PIXEL_MODE_NONE: i32 = 0;
pub const FT_PIXEL_MODE_MONO: i32 = 1;
pub const FT_PIXEL_MODE_GRAY: i32 = 2;
pub const FT_PIXEL_MODE_GRAY2: i32 = 3;
pub const FT_PIXEL_MODE_GRAY4: i32 = 4;
pub const FT_PIXEL_MODE_LCD: i32 = 5;
pub const FT_PIXEL_MODE_LCD_V: i32 = 6;
pub const FT_ENCODING_NONE: i32 = 0;
pub const FT_ENCODING_MS_SYMBOL: i32 = encode('s', 'y', 'm', 'b');
pub const FT_ENCODING_UNICODE: i32 = encode('u', 'n', 'i', 'c');
pub const FT_ENCODING_SJIS: i32 = encode('s', 'j', 'i', 's');
pub const FT_ENCODING_GB2312: i32 = encode('g', 'b', ' ', ' ');
pub const FT_ENCODING_BIG5: i32 = encode('b', 'i', 'g', '5');
pub const FT_ENCODING_WANSUNG: i32 = encode('w', 'a', 'n', 's');
pub const FT_ENCODING_JOHAB: i32 = encode('j', 'o', 'h', 'a');
pub const FT_ENCODING_ADOBE_STANDARD: i32 = encode('A', 'D', 'O', 'B');
pub const FT_ENCODING_ADOBE_EXPERT: i32 = encode('A', 'D', 'B', 'E');
pub const FT_ENCODING_ADOBE_CUSTOM: i32 = encode('A', 'D', 'B', 'C');
pub const FT_ENCODING_ADOBE_LATIN_1: i32 = encode('l', 'a', 't', '1');
pub const FT_ENCODING_OLD_LATIN_2: i32 = encode('l', 'a', 't', '2');
pub const FT_ENCODING_APPLE_ROMAN: i32 = encode('a', 'r', 'm', 'n');
pub const FT_FACE_FLAG_SCALABLE: i32 = 1;
pub const FT_FACE_FLAG_FIXED_SIZES: i32 = 1 << 1;
pub const FT_FACE_FLAG_FIXED_WIDTH: i32 = 1 << 2;
pub const FT_FACE_FLAG_SFNT: i32 = 1 << 3;
pub const FT_FACE_FLAG_HORIZONTAL: i32 = 1 << 4;
pub const FT_FACE_FLAG_VERTICAL: i32 = 1 << 5;
pub const FT_FACE_FLAG_KERNING: i32 = 1 << 6;
pub const FT_FACE_FLAG_FAST_GLYPHS: i32 = 1 << 7;
pub const FT_FACE_FLAG_MULTIPLE_MASTERS: i32 = 1 << 8;
pub const FT_FACE_FLAG_GLYPH_NAMES: i32 = 1 << 9;
pub const FT_FACE_FLAG_EXTERNAL_STREAM: i32 = 1 << 10;
pub const FT_FACE_FLAG_HINTER: i32 = 1 << 11;
pub const FT_FACE_FLAG_CID_KEYED: i32 = 1 << 12;
pub const FT_FACE_FLAG_TRICKY: i32 = 1 << 13;
pub const FT_STYLE_FLAG_ITALIC: i32 = 1;
pub const FT_STYLE_FLAG_BOLD: i32 = 1 << 1;
pub const FT_LOAD_DEFAULT: i32 = 0x0;
pub const FT_LOAD_NO_SCALE: i32 = 0x1;
pub const FT_LOAD_NO_HINTING: i32 = 0x2;
pub const FT_LOAD_RENDER: i32 = 0x4;
pub const FT_LOAD_NO_BITMAP: i32 = 0x8;
pub const FT_LOAD_VERTICAL_LAYOUT: i32 = 0x10;
pub const FT_LOAD_FORCE_AUTOHINT: i32 = 0x20;
pub const FT_LOAD_CROP_BITMAP: i32 = 0x40;
pub const FT_LOAD_PEDANTIC: i32 = 0x80;
pub const FT_LOAD_IGNORE_GLOBAL_ADVANCE_WIDTH: i32 = 0x200;
pub const FT_LOAD_NO_RECURSE: i32 = 0x400;
pub const FT_LOAD_IGNORE_TRANSFORM: i32 = 0x800;
pub const FT_LOAD_MONOCHROME: i32 = 0x1000;
pub const FT_LOAD_LINEAR_DESIGN: i32 = 0x2000;
pub const FT_LOAD_NO_AUTOHINT: i32 = 0x8000;
pub const FT_LOAD_TARGET_NORMAL: i32 = 0x0;
pub const FT_LOAD_TARGET_LIGHT: i32 = 0x10000;
pub const FT_LOAD_TARGET_MONO: i32 = 0x20000;
pub const FT_LOAD_TARGET_LCD: i32 = 0x30000;
pub const FT_LOAD_TARGET_LCD_V: i32 = 0x40000;
pub const FT_RENDER_MODE_NORMAL: i32 = 0;
pub const FT_RENDER_MODE_LIGHT: i32 = 1;
pub const FT_RENDER_MODE_MONO: i32 = 2;
pub const FT_RENDER_MODE_LCD: i32 = 3;
pub const FT_RENDER_MODE_LCD_V: i32 = 4;
pub const FT_RENDER_MODE_MAX: i32 = 5;
pub const FT_KERNING_DEFAULT: i32 = 0;
pub const FT_KERNING_UNFITTED: i32 = 1;
pub const FT_KERNING_UNSCALED: i32 = 2;
pub const FT_STROKER_LINECAP_BUTT: i32 = 0;
pub const FT_STROKER_LINECAP_ROUND: i32 = 1;
pub const FT_STROKER_LINECAP_SQUARE: i32 = 2;
pub const FT_STROKER_LINEJOIN_ROUND: i32 = 0;
pub const FT_STROKER_LINEJOIN_BEVEL: i32 = 1;
pub const FT_STROKER_LINEJOIN_MITER_VARIABLE: i32 = 2;
pub const FT_STROKER_LINEJOIN_MITER: i32 = FT_STROKER_LINEJOIN_MITER_VARIABLE;
pub const FT_STROKER_LINEJOIN_MITER_FIXED: i32 = 3;

/// `static jint lastError` of the natives.
static LAST_ERROR: AtomicI32 = AtomicI32::new(0);

fn set_last_error(error: ft::FT_Error) {
    LAST_ERROR.store(error, Ordering::Relaxed);
}

/// @return returns the last error code FreeType reported
pub fn get_last_error_code() -> i32 {
    LAST_ERROR.load(Ordering::Relaxed)
}

const fn encode(a: char, b: char, c: char, d: char) -> i32 {
    ((a as i32) << 24) | ((b as i32) << 16) | ((c as i32) << 8) | d as i32
}

pub fn init_free_type() -> Rc<Library> {
    let address = init_free_type_jni();
    if address == 0 {
        panic!("ArcRuntimeException: Couldn't initialize FreeType library, FreeType error code: {}", get_last_error_code());
    }
    Rc::new(Library::new(address))
}

fn init_free_type_jni() -> i64 {
    let mut library: ft::FT_Library = std::ptr::null_mut();
    let error = unsafe { ft::FT_Init_FreeType(&mut library) };
    if error != 0 {
        set_last_error(error);
        0
    } else {
        library as i64
    }
}

pub fn to_int(value: i32) -> i32 {
    (value.wrapping_add(63) & -64) >> 6
}

pub struct Library {
    pub address: i64,
    font_data: RefCell<LongMap<Box<[u8]>>>,
}

impl Library {
    fn new(address: i64) -> Self {
        Library { address, font_data: RefCell::new(LongMap::new()) }
    }

    fn done_free_type(library: i64) {
        unsafe { ft::FT_Done_FreeType(library as ft::FT_Library) };
    }

    fn new_memory_face_raw(library: i64, data: &[u8], data_size: i32, face_index: i32) -> i64 {
        let mut face: ft::FT_Face = std::ptr::null_mut();
        let error = unsafe { ft::FT_New_Memory_Face(library as ft::FT_Library, data.as_ptr(), data_size as ft::FT_Long, face_index as ft::FT_Long, &mut face) };
        if error != 0 {
            set_last_error(error);
            0
        } else {
            face as i64
        }
    }

    fn stroker_new(library: i64) -> i64 {
        let mut stroker: ft::FT_Stroker = std::ptr::null_mut();
        let error = unsafe { ft::FT_Stroker_New(library as ft::FT_Library, &mut stroker) };
        if error != 0 {
            set_last_error(error);
            0
        } else {
            stroker as i64
        }
    }

    pub fn dispose(&self) {
        Self::done_free_type(self.address);
        self.font_data.borrow_mut().clear();
    }

    pub fn new_face(self: &Rc<Self>, font: &Fi, face_index: i32) -> Face {
        let data = font.read_bytes();
        let len = data.len() as i32;
        self.new_memory_face_bytes(data, len, face_index)
    }

    /// `newMemoryFace(byte[] data, int dataSize, int faceIndex)`
    pub fn new_memory_face_bytes(self: &Rc<Self>, data: Vec<u8>, _data_size: i32, face_index: i32) -> Face {
        self.new_memory_face(data.into_boxed_slice(), face_index)
    }

    /// `newMemoryFace(ByteBuffer buffer, int faceIndex)`: the buffer is kept until the face is disposed.
    pub fn new_memory_face(self: &Rc<Self>, buffer: Box<[u8]>, face_index: i32) -> Face {
        let face = Self::new_memory_face_raw(self.address, &buffer, buffer.len() as i32, face_index);
        if face == 0 {
            panic!("ArcRuntimeException: Couldn't load font, FreeType error code: {}", get_last_error_code());
        }
        self.font_data.borrow_mut().put(face, buffer);
        Face::new(face, self.clone())
    }

    pub fn create_stroker(&self) -> Stroker {
        let stroker = Self::stroker_new(self.address);
        if stroker == 0 {
            panic!("ArcRuntimeException: Couldn't create FreeType stroker, FreeType error code: {}", get_last_error_code());
        }
        Stroker::new(stroker)
    }
}

pub struct Face {
    pub address: i64,
    pub library: Rc<Library>,
}

impl Face {
    pub fn new(address: i64, library: Rc<Library>) -> Self {
        Face { address, library }
    }

    fn f(&self) -> &ft::FT_FaceRec {
        unsafe { &*(self.address as ft::FT_Face) }
    }

    pub fn dispose(&self) {
        unsafe { ft::FT_Done_Face(self.address as ft::FT_Face) };
        self.library.font_data.borrow_mut().remove(self.address);
    }

    pub fn get_face_flags(&self) -> i32 {
        self.f().face_flags as i32
    }

    pub fn get_style_flags(&self) -> i32 {
        self.f().style_flags as i32
    }

    pub fn get_num_glyphs(&self) -> i32 {
        self.f().num_glyphs as i32
    }

    pub fn get_ascender(&self) -> i32 {
        self.f().ascender as i32
    }

    pub fn get_descender(&self) -> i32 {
        self.f().descender as i32
    }

    pub fn get_height(&self) -> i32 {
        self.f().height as i32
    }

    pub fn get_max_advance_width(&self) -> i32 {
        self.f().max_advance_width as i32
    }

    pub fn get_max_advance_height(&self) -> i32 {
        self.f().max_advance_height as i32
    }

    pub fn get_underline_position(&self) -> i32 {
        self.f().underline_position as i32
    }

    pub fn get_underline_thickness(&self) -> i32 {
        self.f().underline_thickness as i32
    }

    pub fn select_size(&self, strike_index: i32) -> bool {
        unsafe { ft::FT_Select_Size(self.address as ft::FT_Face, strike_index) == 0 }
    }

    pub fn set_char_size(&self, char_width: i32, char_height: i32, horz_resolution: i32, vert_resolution: i32) -> bool {
        unsafe {
            ft::FT_Set_Char_Size(self.address as ft::FT_Face, char_width as ft::FT_F26Dot6, char_height as ft::FT_F26Dot6, horz_resolution as ft::FT_UInt, vert_resolution as ft::FT_UInt) == 0
        }
    }

    pub fn set_pixel_sizes(&self, pixel_width: i32, pixel_height: i32) -> bool {
        unsafe { ft::FT_Set_Pixel_Sizes(self.address as ft::FT_Face, pixel_width as ft::FT_UInt, pixel_height as ft::FT_UInt) == 0 }
    }

    pub fn load_glyph(&self, glyph_index: i32, load_flags: i32) -> bool {
        unsafe { ft::FT_Load_Glyph(self.address as ft::FT_Face, glyph_index as ft::FT_UInt, load_flags) == 0 }
    }

    pub fn load_char(&self, char_code: i32, load_flags: i32) -> bool {
        unsafe { ft::FT_Load_Char(self.address as ft::FT_Face, char_code as c_ulong, load_flags) == 0 }
    }

    pub fn get_glyph(&self) -> GlyphSlot {
        GlyphSlot::new(self.f().glyph as i64)
    }

    pub fn get_size(&self) -> Size {
        Size::new(self.f().size as i64)
    }

    pub fn has_kerning(&self) -> bool {
        (self.f().face_flags & ft::FT_FACE_FLAG_KERNING as c_long) != 0
    }

    pub fn get_kerning(&self, left_glyph: i32, right_glyph: i32, kern_mode: i32) -> i32 {
        let mut kerning = ft::FT_Vector { x: 0, y: 0 };
        let error = unsafe { ft::FT_Get_Kerning(self.address as ft::FT_Face, left_glyph as ft::FT_UInt, right_glyph as ft::FT_UInt, kern_mode as ft::FT_UInt, &mut kerning) };
        if error != 0 {
            return 0;
        }
        kerning.x as i32
    }

    pub fn get_char_index(&self, char_code: i32) -> i32 {
        unsafe { ft::FT_Get_Char_Index(self.address as ft::FT_Face, char_code as c_ulong) as i32 }
    }
}

pub struct Size {
    pub address: i64,
}

impl Size {
    fn new(address: i64) -> Self {
        Size { address }
    }

    pub fn get_metrics(&self) -> SizeMetrics {
        let size = self.address as ft::FT_Size;
        SizeMetrics::new(unsafe { std::ptr::addr_of!((*size).metrics) } as i64)
    }
}

pub struct SizeMetrics {
    pub address: i64,
}

impl SizeMetrics {
    fn new(address: i64) -> Self {
        SizeMetrics { address }
    }

    fn m(&self) -> &ft::FT_Size_Metrics {
        unsafe { &*(self.address as *const ft::FT_Size_Metrics) }
    }

    pub fn get_xppem(&self) -> i32 {
        self.m().x_ppem as i32
    }

    pub fn get_yppem(&self) -> i32 {
        self.m().y_ppem as i32
    }

    pub fn get_x_scale(&self) -> i32 {
        self.m().x_scale as i32
    }

    /// (The native returns `x_scale`, as in Java.)
    pub fn get_yscale(&self) -> i32 {
        self.m().x_scale as i32
    }

    pub fn get_ascender(&self) -> i32 {
        self.m().ascender as i32
    }

    pub fn get_descender(&self) -> i32 {
        self.m().descender as i32
    }

    pub fn get_height(&self) -> i32 {
        self.m().height as i32
    }

    pub fn get_max_advance(&self) -> i32 {
        self.m().max_advance as i32
    }
}

pub struct GlyphSlot {
    pub address: i64,
}

impl GlyphSlot {
    fn new(address: i64) -> Self {
        GlyphSlot { address }
    }

    fn s(&self) -> &ft::FT_GlyphSlotRec {
        unsafe { &*(self.address as ft::FT_GlyphSlot) }
    }

    pub fn get_metrics(&self) -> GlyphMetrics {
        let slot = self.address as ft::FT_GlyphSlot;
        GlyphMetrics::new(unsafe { std::ptr::addr_of!((*slot).metrics) } as i64)
    }

    pub fn get_linear_hori_advance(&self) -> i32 {
        self.s().linearHoriAdvance as i32
    }

    pub fn get_linear_vert_advance(&self) -> i32 {
        self.s().linearVertAdvance as i32
    }

    pub fn get_advance_x(&self) -> i32 {
        self.s().advance.x as i32
    }

    pub fn get_advance_y(&self) -> i32 {
        self.s().advance.y as i32
    }

    pub fn get_format(&self) -> i32 {
        self.s().format as i32
    }

    pub fn get_bitmap(&self) -> Bitmap {
        let slot = self.address as ft::FT_GlyphSlot;
        Bitmap::new(unsafe { std::ptr::addr_of!((*slot).bitmap) } as i64)
    }

    pub fn get_bitmap_left(&self) -> i32 {
        self.s().bitmap_left
    }

    pub fn get_bitmap_top(&self) -> i32 {
        self.s().bitmap_top
    }

    pub fn render_glyph(&self, render_mode: i32) -> bool {
        unsafe { ft::FT_Render_Glyph(self.address as ft::FT_GlyphSlot, render_mode as ft::FT_Render_Mode) == 0 }
    }

    pub fn get_glyph(&self) -> Glyph {
        let mut glyph: ft::FT_Glyph = std::ptr::null_mut();
        let error = unsafe { ft::FT_Get_Glyph(self.address as ft::FT_GlyphSlot, &mut glyph) };
        if error != 0 {
            set_last_error(error);
            panic!("ArcRuntimeException: Couldn't get glyph, FreeType error code: {}", get_last_error_code());
        }
        Glyph::new(glyph as i64)
    }
}

pub struct Glyph {
    pub address: i64,
    rendered: bool,
}

impl Glyph {
    fn new(address: i64) -> Self {
        Glyph { address, rendered: false }
    }

    fn b(&self) -> &ft::FT_BitmapGlyphRec {
        unsafe { &*(self.address as *const ft::FT_BitmapGlyphRec) }
    }

    pub fn dispose(&self) {
        unsafe { ft::FT_Done_Glyph(self.address as ft::FT_Glyph) };
    }

    pub fn stroke_border(&mut self, stroker: &Stroker, inside: bool) {
        let mut border_glyph = self.address as ft::FT_Glyph;
        unsafe { ft::FT_Glyph_StrokeBorder(&mut border_glyph, stroker.address as ft::FT_Stroker, inside as ft::FT_Bool, 1) };
        self.address = border_glyph as i64;
    }

    /// Renders the glyph; on failure the error is returned (Java throws an `ArcRuntimeException`).
    pub fn to_bitmap(&mut self, render_mode: i32) -> Result<(), String> {
        let mut bitmap = self.address as ft::FT_Glyph;
        let error = unsafe { ft::FT_Glyph_To_Bitmap(&mut bitmap, render_mode as ft::FT_Render_Mode, std::ptr::null_mut(), 1) };
        if error != 0 {
            set_last_error(error);
            return Err(format!("Couldn't render glyph, FreeType error code: {}", get_last_error_code()));
        }
        self.address = bitmap as i64;
        self.rendered = true;
        Ok(())
    }

    fn check_rendered(&self) {
        if !self.rendered {
            panic!("ArcRuntimeException: Glyph is not yet rendered");
        }
    }

    pub fn get_bitmap(&self) -> Bitmap {
        self.check_rendered();
        let glyph = self.address as *const ft::FT_BitmapGlyphRec;
        Bitmap::new(unsafe { std::ptr::addr_of!((*glyph).bitmap) } as i64)
    }

    pub fn get_left(&self) -> i32 {
        self.check_rendered();
        self.b().left
    }

    pub fn get_top(&self) -> i32 {
        self.check_rendered();
        self.b().top
    }
}

pub struct Bitmap {
    pub address: i64,
}

impl Bitmap {
    fn new(address: i64) -> Self {
        Bitmap { address }
    }

    fn b(&self) -> &ft::FT_Bitmap {
        unsafe { &*(self.address as *const ft::FT_Bitmap) }
    }

    pub fn get_rows(&self) -> i32 {
        self.b().rows
    }

    pub fn get_width(&self) -> i32 {
        self.b().width
    }

    pub fn get_pitch(&self) -> i32 {
        self.b().pitch
    }

    /// A copy of the bitmap bytes (`rows * |pitch|`; a dummy 1-byte buffer for an empty bitmap, as in Java).
    pub fn get_buffer(&self) -> Vec<u8> {
        if self.get_rows() == 0 {
            // FreeType sets FT_Bitmap::buffer to NULL when the bitmap is empty (e.g. for ' ')
            return vec![0];
        }
        let b = self.b();
        let len = (b.rows * b.pitch.abs()) as usize;
        unsafe { std::slice::from_raw_parts(b.buffer, len) }.to_vec()
    }

    pub fn get_pixmap(&self, color: &Color, gamma: f32) -> Pixmap {
        let width = self.get_width();
        let rows = self.get_rows();
        let src = self.get_buffer();
        let pixel_mode = self.get_pixel_mode();
        let row_bytes = self.get_pitch().unsigned_abs() as usize; // We currently ignore negative pitch.

        let mut pixmap = Pixmap::new(width, rows);
        let rgba = color.rgba8888();
        let mut dst_row = vec![0i32; width as usize];
        let mut pos = 0usize;
        let mut dst = 0i32;
        let mut put_row = |pixmap: &mut Pixmap, row: &[i32]| {
            for &v in row {
                pixmap.pixels.put_int_at(dst, v);
                dst += 4;
            }
        };
        if pixel_mode == FT_PIXEL_MODE_MONO {
            // Use the specified color for each set bit.
            for _ in 0..rows {
                let src_row = &src[pos..pos + row_bytes];
                pos += row_bytes;
                let mut i = 0;
                let mut x = 0;
                while x < width {
                    let b = src_row[i] as i8 as i32;
                    let n = 8.min(width - x);
                    for ii in 0..n {
                        dst_row[(x + ii) as usize] = if (b & (1 << (7 - ii))) != 0 { rgba } else { 0 };
                    }
                    i += 1;
                    x += 8;
                }
                put_row(&mut pixmap, &dst_row);
            }
        } else {
            // Use the specified color for RGB, blend the FreeType bitmap with alpha.
            let rgb = rgba & 0xffffff00u32 as i32;
            let a = rgba & 0xff;
            for _ in 0..rows {
                let src_row = &src[pos..pos + row_bytes];
                pos += row_bytes;
                for x in 0..width as usize {
                    // Zero raised to any power is always zero.
                    // 255 (=one) raised to any power is always one.
                    // We only need Math.pow() when alpha is NOT zero and NOT one.
                    let alpha = src_row[x] as i32;
                    dst_row[x] = if alpha == 0 {
                        rgb
                    } else if alpha == 255 {
                        rgb | a
                    } else {
                        rgb | (a as f32 * arc_core::rt::fdlibm::pow((alpha as f32 / 255.0) as f64, gamma as f64) as f32) as i32 // Inverse gamma.
                    };
                }
                put_row(&mut pixmap, &dst_row);
            }
        }

        pixmap
    }

    pub fn get_num_gray(&self) -> i32 {
        self.b().num_grays as i32
    }

    pub fn get_pixel_mode(&self) -> i32 {
        self.b().pixel_mode as i32
    }
}

pub struct GlyphMetrics {
    pub address: i64,
}

impl GlyphMetrics {
    fn new(address: i64) -> Self {
        GlyphMetrics { address }
    }

    fn m(&self) -> &ft::FT_Glyph_Metrics {
        unsafe { &*(self.address as *const ft::FT_Glyph_Metrics) }
    }

    pub fn get_width(&self) -> i32 {
        self.m().width as i32
    }

    pub fn get_height(&self) -> i32 {
        self.m().height as i32
    }

    pub fn get_hori_bearing_x(&self) -> i32 {
        self.m().horiBearingX as i32
    }

    pub fn get_hori_bearing_y(&self) -> i32 {
        self.m().horiBearingY as i32
    }

    pub fn get_hori_advance(&self) -> i32 {
        self.m().horiAdvance as i32
    }

    pub fn get_vert_bearing_x(&self) -> i32 {
        self.m().vertBearingX as i32
    }

    pub fn get_vert_bearing_y(&self) -> i32 {
        self.m().vertBearingY as i32
    }

    pub fn get_vert_advance(&self) -> i32 {
        self.m().vertAdvance as i32
    }
}

pub struct Stroker {
    pub address: i64,
}

impl Stroker {
    fn new(address: i64) -> Self {
        Stroker { address }
    }

    pub fn set(&self, radius: i32, line_cap: i32, line_join: i32, miter_limit: i32) {
        unsafe { ft::FT_Stroker_Set(self.address as ft::FT_Stroker, radius as ft::FT_Fixed, line_cap as c_uint, line_join as c_uint, miter_limit as ft::FT_Fixed) };
    }

    pub fn dispose(&self) {
        unsafe { ft::FT_Stroker_Done(self.address as ft::FT_Stroker) };
    }
}
