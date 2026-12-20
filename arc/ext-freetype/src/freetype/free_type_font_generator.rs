// port of: Arc-160.8/extensions/freetype/src/arc/freetype/FreeTypeFontGenerator.java

//! Generates `Font` and `FontData` instances from TrueType, OTF, and other FreeType supported fonts.
//!
//! Usage example:
//!
//! ```text
//! FreeTypeFontGenerator gen = new FreeTypeFontGenerator(Core.files.internal("myfont.ttf"));
//! BitmapFont font = gen.generateFont(16);
//! gen.dispose(); // Don't dispose if doing incremental glyph generation.
//! ```
//!
//! The generator has to be disposed once it is no longer used. The returned `Font` instances are managed by the user
//! and have to be disposed as usual.
//! @author mzechner
//! @author Nathan Sweet
//! @author Rob Rendell
//!
//! Port notes: the generator is shared (`Rc<FreeTypeFontGenerator>`: incremental font data keeps it). `FreeTypeFontData`
//! is a `FontData` (shared `Rc<RefCell<FontData>>`) plus the subclass fields ([`FreeTypeData`], installed as its
//! `FontDataHooks`). The font file is read into memory (Java maps it when the platform allows: same bytes).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use arc_core::files::fi::Fi;
use arc_core::graphics::color::{clearRgba, Color};
use arc_core::graphics::g2d::font::{Font, FontData, FontDataHooks, Glyph, GlyphRef};
use arc_core::graphics::g2d::glyph_layout::GlyphRun;
use arc_core::graphics::g2d::pixmap_packer::{GuillotineStrategy, PackStrategy, PixmapPacker, SkylineStrategy};
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::TextureFilter;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::seq::Seq;
use arc_core::util::log::Log;

use super::free_type::{self as ft, Bitmap, Face, Library, Stroker};

pub const DEFAULT_CHARS: &str = "\0ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz1234567890\"!`?'.,;:()[]{}<>|/@\\^$€-%+=#_&~*\u{7F}\u{80}\u{81}\u{82}\u{83}\u{84}\u{85}\u{86}\u{87}\u{88}\u{89}\u{8A}\u{8B}\u{8C}\u{8D}\u{8E}\u{8F}\u{90}\u{91}\u{92}\u{93}\u{94}\u{95}\u{96}\u{97}\u{98}\u{99}\u{9A}\u{9B}\u{9C}\u{9D}\u{9E}\u{9F}\u{A0}\u{A1}\u{A2}\u{A3}\u{A4}\u{A5}\u{A6}\u{A7}\u{A8}\u{A9}\u{AA}\u{AB}\u{AC}\u{AD}\u{AE}\u{AF}\u{B0}\u{B1}\u{B2}\u{B3}\u{B4}\u{B5}\u{B6}\u{B7}\u{B8}\u{B9}\u{BA}\u{BB}\u{BC}\u{BD}\u{BE}\u{BF}\u{C0}\u{C1}\u{C2}\u{C3}\u{C4}\u{C5}\u{C6}\u{C7}\u{C8}\u{C9}\u{CA}\u{CB}\u{CC}\u{CD}\u{CE}\u{CF}\u{D0}\u{D1}\u{D2}\u{D3}\u{D4}\u{D5}\u{D6}\u{D7}\u{D8}\u{D9}\u{DA}\u{DB}\u{DC}\u{DD}\u{DE}\u{DF}\u{E0}\u{E1}\u{E2}\u{E3}\u{E4}\u{E5}\u{E6}\u{E7}\u{E8}\u{E9}\u{EA}\u{EB}\u{EC}\u{ED}\u{EE}\u{EF}\u{F0}\u{F1}\u{F2}\u{F3}\u{F4}\u{F5}\u{F6}\u{F7}\u{F8}\u{F9}\u{FA}\u{FB}\u{FC}\u{FD}\u{FE}\u{FF}";

/// A hint to scale the texture as needed, without capping it at any maximum size
pub const NO_MAXIMUM: i32 = -1;

/// The maximum texture size allowed by generateData, when storing in a texture atlas. Multiple texture pages will be created
/// if necessary. Default is 1024.
static MAX_TEXTURE_SIZE: AtomicI32 = AtomicI32::new(1024);

arc_core::java_enum! {
    /// Font smoothing algorithm.
    pub enum Hinting {
        /// Disable hinting. Generated glyphs will look blurry.
        none,
        /// Light hinting with fuzzy edges, but close to the original shape
        slight,
        /// Average hinting
        medium,
        /// Strong hinting with crisp edges at the expense of shape fidelity
        full,
        /// Light hinting with fuzzy edges, but close to the original shape. Uses the FreeType auto-hinter.
        autoSlight,
        /// Average hinting. Uses the FreeType auto-hinter.
        autoMedium,
        /// Strong hinting with crisp edges at the expense of shape fidelity. Uses the FreeType auto-hinter.
        autoFull,
    }
}

/// `Prov<Font>`
pub type FontProv = Rc<dyn Fn() -> Option<Rc<Font>>>;

/// Parameter container class that helps configure how `FreeTypeFontData` and `Font` instances are generated.
///
/// The packer field is for advanced usage, where it is necessary to pack multiple BitmapFonts (i.e. styles, sizes, families)
/// into a single Texture atlas. If no packer is specified, the generator will use its own PixmapPacker to pack the glyphs into
/// a power-of-two sized texture, and the resulting `FreeTypeFontData` will have a valid `TextureRegion` which can be used to
/// construct a new `Font`.
/// @author siondream
/// @author Nathan Sweet
#[derive(Clone)]
pub struct FreeTypeFontParameter {
    /// The size in pixels
    pub size: i32,
    /// If true, font smoothing is disabled.
    pub mono: bool,
    /// Strength of hinting
    pub hinting: Hinting,
    /// Foreground color (required for non-black borders)
    pub color: Color,
    /// Glyph gamma. Values > 1 reduce antialiasing.
    pub gamma: f32,
    /// Number of times to render the glyph. Useful with a shadow or border, so it doesn't show through the glyph.
    pub render_count: i32,
    /// Border width in pixels, 0 to disable
    pub border_width: f32,
    /// Border color; only used if borderWidth > 0
    pub border_color: Color,
    /// true for straight (mitered), false for rounded borders
    pub border_straight: bool,
    /// Values < 1 increase the border size.
    pub border_gamma: f32,
    /// Offset of text shadow on X axis in pixels, 0 to disable
    pub shadow_offset_x: i32,
    /// Offset of text shadow on Y axis in pixels, 0 to disable
    pub shadow_offset_y: i32,
    /// Shadow color; only used if shadowOffset > 0. If alpha component is 0, no shadow is drawn but characters are still offset
    /// by shadowOffset.
    pub shadow_color: Color,
    /// Pixels to add to glyph spacing when text is rendered. Can be negative.
    pub space_x: i32,
    pub space_y: i32,
    /// Pixels to add to the glyph in the texture. Can be negative.
    pub pad_top: i32,
    pub pad_left: i32,
    pub pad_bottom: i32,
    pub pad_right: i32,
    /// The characters the font should contain. If '\0' is not included then `FontData#missingGlyph` is not set.
    pub characters: String,
    /// Whether the font should include kerning
    pub kerning: bool,
    /// The optional PixmapPacker to use for packing multiple fonts into a single texture.
    pub packer: Option<Rc<RefCell<PixmapPacker>>>,
    /// Whether to flip the font vertically
    pub flip: bool,
    /// Whether to generate mip maps for the resulting texture
    pub gen_mip_maps: bool,
    /// Minification filter
    pub min_filter: TextureFilter,
    /// Magnification filter
    pub mag_filter: TextureFilter,
    /// When true, glyphs are rendered on the fly to the font's glyph page textures as they are needed. The
    /// FreeTypeFontGenerator must not be disposed until the font is no longer needed. The FreeTypeBitmapFontData must be
    /// disposed (separately from the generator) when the font is no longer needed. The FreeTypeFontParameter should not be
    /// modified after creating a font. If a PixmapPacker is not specified, the font glyph page textures will use
    /// `FreeTypeFontGenerator#getMaxTextureSize()`.
    pub incremental: bool,
    /// Fallback fonts to use. Since these fonts may only be loaded at a future time, they are providers.
    pub fallback: Seq<FontProv>,
}

impl Default for FreeTypeFontParameter {
    fn default() -> Self {
        FreeTypeFontParameter {
            size: 16,
            mono: false,
            hinting: Hinting::autoMedium,
            color: Color::white,
            gamma: 1.8,
            render_count: 2,
            border_width: 0.0,
            border_color: Color::black,
            border_straight: false,
            border_gamma: 1.8,
            shadow_offset_x: 0,
            shadow_offset_y: 0,
            shadow_color: Color::rgbaf(0.0, 0.0, 0.0, 0.75),
            space_x: 0,
            space_y: 0,
            pad_top: 0,
            pad_left: 0,
            pad_bottom: 0,
            pad_right: 0,
            characters: DEFAULT_CHARS.to_string(),
            kerning: true,
            packer: None,
            flip: false,
            gen_mip_maps: false,
            min_filter: TextureFilter::nearest,
            mag_filter: TextureFilter::nearest,
            incremental: false,
            fallback: Seq::new(),
        }
    }
}

impl FreeTypeFontParameter {
    pub fn new() -> Self {
        Self::default()
    }
}

pub struct GlyphAndBitmap {
    pub glyph: GlyphRef,
    pub bitmap: Option<Bitmap>,
}

/// Set to true to disable font caching. Only use if you know what you're doing. (`FreeTypeFontData.ignoreDirty`)
pub static IGNORE_DIRTY: AtomicBool = AtomicBool::new(false);

/// The fields of `FreeTypeFontData` (the `FontData` subclass), which also implement its overridden methods.
#[derive(Default)]
pub struct FreeTypeData {
    pub regions: RefCell<Option<Rc<RefCell<Seq<TextureRegion>>>>>,

    // Fields for incremental glyph generation.
    generator: RefCell<Option<Rc<FreeTypeFontGenerator>>>,
    parameter: RefCell<Option<FreeTypeFontParameter>>,
    stroker: RefCell<Option<Stroker>>,
    packer: RefCell<Option<Rc<RefCell<PixmapPacker>>>>,
    glyphs: RefCell<Option<Seq<GlyphRef>>>,
    dirty: Rc<Cell<bool>>,
    fallback: RefCell<Seq<Rc<RefCell<FontData>>>>,
    override_: RefCell<Option<Rc<RefCell<FontData>>>>,
}

/// `setGlyph(ch, glyph)` with a possibly null glyph.
fn set_glyph_opt(data: &mut FontData, ch: u16, glyph: Option<GlyphRef>) {
    match glyph {
        Some(g) => data.set_glyph(ch as i32, g),
        None => {
            if let Some(page) = &mut data.glyphs[ch as usize / 512] {
                page[ch as usize & 511] = None;
            }
        }
    }
}

fn same_glyph(a: &Option<GlyphRef>, b: &Option<GlyphRef>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        _ => false,
    }
}

impl FontDataHooks for FreeTypeData {
    /// Sets a font to override the glyphs of this one, if they are available. This is the opposite of a fallback.
    fn set_override(&self, data: &mut FontData, override_: Rc<RefCell<FontData>>) {
        override_.borrow_mut().cap_height = data.cap_height;
        *self.override_.borrow_mut() = Some(override_);
    }

    fn add_fallback(&self, data: &mut FontData, fallback: Rc<RefCell<FontData>>) {
        if !std::ptr::eq(fallback.as_ptr(), data) {
            self.fallback.borrow_mut().add(fallback);
        }
    }

    fn get_glyph(&self, data: &mut FontData, ch: u16) -> Option<GlyphRef> {
        let override_ = self.override_.borrow().clone();
        if let Some(override_) = override_ {
            let (result, missing) = {
                let mut o = override_.borrow_mut();
                let result = o.get_glyph(ch);
                (result, o.missing_glyph.clone())
            };
            if !same_glyph(&result, &missing) {
                set_glyph_opt(data, ch, result.clone());
                self.dirty.set(true);
                return result;
            }
        }

        let mut glyph = data.get_glyph_base(ch);
        let generator = self.generator.borrow().clone();
        if let (None, Some(generator)) = (&glyph, generator) {
            let parameter = self.parameter.borrow();
            let parameter = parameter.as_ref().unwrap();
            generator.set_pixel_sizes(0, parameter.size);
            let baseline = ((if data.flipped { -data.ascent } else { data.ascent }) + data.cap_height) / data.scale_y;
            let packer = self.packer.borrow().clone().unwrap();
            let regions = self.regions.borrow().clone();
            let created = generator.create_glyph(ch, regions.as_ref(), parameter, self.stroker.borrow().as_ref(), baseline, &mut packer.borrow_mut());
            let Some(created) = created else {
                //look through fallbacks for other glyphs
                for other in self.fallback.borrow().iter() {
                    let (result, missing) = {
                        let mut o = other.borrow_mut();
                        let result = o.get_glyph(ch);
                        (result, o.missing_glyph.clone())
                    };
                    if !same_glyph(&result, &missing) {
                        set_glyph_opt(data, ch, result.clone());
                        return result;
                    }
                }
                return data.missing_glyph.clone();
            };

            let page = created.borrow().page;
            let region = regions.as_ref().unwrap().borrow().get(page).clone();
            data.set_glyph_region(&created, &region);
            data.set_glyph(ch as i32, created.clone());
            self.glyphs.borrow_mut().as_mut().unwrap().add(created.clone());
            self.dirty.set(true);

            let face = &generator.face;
            if parameter.kerning {
                let glyph_index = face.get_char_index(ch as i32);
                let glyphs = self.glyphs.borrow();
                let glyphs = glyphs.as_ref().unwrap();
                for i in 0..glyphs.size() {
                    let other = glyphs.get(i);
                    let other_id = other.borrow().id;
                    let other_index = face.get_char_index(other_id);

                    let kerning = face.get_kerning(glyph_index, other_index, 0);
                    if kerning != 0 {
                        created.borrow_mut().set_kerning(other_id, ft::to_int(kerning));
                    }

                    let kerning = face.get_kerning(other_index, glyph_index, 0);
                    if kerning != 0 {
                        other.borrow_mut().set_kerning(ch as i32, ft::to_int(kerning));
                    }
                }
            }
            glyph = Some(created);
        }
        glyph
    }

    fn get_glyphs(&self, data: &mut FontData, run: &mut GlyphRun, s: &[u16], start: i32, end: i32, last_glyph: Option<GlyphRef>) {
        let packer = self.packer.borrow().clone();
        if let Some(packer) = &packer {
            packer.borrow_mut().set_pack_to_texture(true); // All glyphs added after this are packed directly to the texture.
        }
        data.get_glyphs_base(run, s, start, end, last_glyph);
        if self.dirty.get() && !IGNORE_DIRTY.load(Ordering::Relaxed) {
            //queuing font updates fixes a crash on iOS.
            let dirty = self.dirty.clone();
            let regions = self.regions.borrow().clone();
            let (min, mag, mips) = {
                let p = self.parameter.borrow();
                let p = p.as_ref();
                (p.map(|p| p.min_filter).unwrap_or(TextureFilter::nearest), p.map(|p| p.mag_filter).unwrap_or(TextureFilter::nearest), p.is_some_and(|p| p.gen_mip_maps))
            };
            arc_core::rt::main_post::post(move || {
                if dirty.get() {
                    dirty.set(false);
                    let packer = packer.unwrap_or_else(|| panic!("NullPointerException: packer is null"));
                    let regions = regions.unwrap_or_else(|| panic!("NullPointerException: regions is null"));
                    packer.borrow_mut().update_texture_regions(&mut regions.borrow_mut(), min, mag, mips);
                }
            });
        }
    }
}

/// `FontData` used for fonts generated via the `FreeTypeFontGenerator`. The texture storing the glyphs is held in memory, thus
/// the `getImagePaths()` and `getFontFile()` methods will return null.
/// @author mzechner
/// @author Nathan Sweet
#[derive(Clone)]
pub struct FreeTypeFontData {
    /// The `FontData` part (shared with the `Font`).
    pub data: Rc<RefCell<FontData>>,
    /// The subclass fields.
    pub ext: Rc<FreeTypeData>,
}

impl Default for FreeTypeFontData {
    fn default() -> Self {
        Self::new()
    }
}

impl FreeTypeFontData {
    pub fn new() -> Self {
        let ext = Rc::new(FreeTypeData::default());
        let data = FontData { hooks: Some(ext.clone() as Rc<dyn FontDataHooks>), ..FontData::default() };
        FreeTypeFontData { data: data.into_ref(), ext }
    }

    pub fn dispose(&self) {
        if let Some(stroker) = self.ext.stroker.borrow().as_ref() {
            stroker.dispose();
        }
        if let Some(packer) = self.ext.packer.borrow().as_ref() {
            packer.borrow_mut().dispose();
        }
    }
}

pub struct FreeTypeFontGenerator {
    pub library: Rc<Library>,
    pub face: Face,
    pub name: String,
    bitmapped: Cell<bool>,
}

impl FreeTypeFontGenerator {
    /// `FreeTypeFontGenerator(Fi fontFile)`
    pub fn new(font_file: &Fi) -> Rc<Self> {
        Self::new_face(font_file, 0)
    }

    /// Creates a new generator from the given font file. Throws a `ArcRuntimeException` if loading did not succeed.
    pub fn new_face(font_file: &Fi, face_index: i32) -> Rc<Self> {
        let name = font_file.path_without_extension();

        let library = ft::init_free_type();

        let buffer = font_file.read_bytes().into_boxed_slice();

        let face = library.new_memory_face(buffer, face_index);

        let generator = FreeTypeFontGenerator { library, face, name, bitmapped: Cell::new(false) };
        if !generator.check_for_bitmap_font() {
            generator.set_pixel_sizes(0, 15);
        }
        Rc::new(generator)
    }

    /// Returns the maximum texture size that will be used by generateData() when creating a texture atlas for the glyphs.
    /// @return the power-of-two max texture size
    pub fn get_max_texture_size() -> i32 {
        MAX_TEXTURE_SIZE.load(Ordering::Relaxed)
    }

    /// Sets the maximum size that will be used when generating texture atlases for glyphs with `generateData()`. The
    /// default is 1024. By specifying `NO_MAXIMUM`, the texture atlas will scale as needed.
    ///
    /// The power-of-two square texture size will be capped to the given `texSize`. It's recommended that a power-of-two
    /// value be used here.
    ///
    /// Multiple pages may be used to fit all the generated glyphs. You can query the resulting number of pages by calling
    /// `bitmapFont.getRegions().length` or `freeTypeBitmapFontData.getTextureRegions().length`.
    ///
    /// If PixmapPacker is specified when calling generateData, this parameter is ignored.
    pub fn set_max_texture_size(tex_size: i32) {
        MAX_TEXTURE_SIZE.store(tex_size, Ordering::Relaxed);
    }

    pub fn is_bitmapped(&self) -> bool {
        self.bitmapped.get()
    }

    fn get_loading_flags(parameter: &FreeTypeFontParameter) -> i32 {
        let mut loading_flags = ft::FT_LOAD_DEFAULT;
        match parameter.hinting {
            Hinting::none => loading_flags |= ft::FT_LOAD_NO_HINTING,
            Hinting::slight => loading_flags |= ft::FT_LOAD_TARGET_LIGHT,
            Hinting::medium => loading_flags |= ft::FT_LOAD_TARGET_NORMAL,
            Hinting::full => loading_flags |= ft::FT_LOAD_TARGET_MONO,
            Hinting::autoSlight => loading_flags |= ft::FT_LOAD_FORCE_AUTOHINT | ft::FT_LOAD_TARGET_LIGHT,
            Hinting::autoMedium => loading_flags |= ft::FT_LOAD_FORCE_AUTOHINT | ft::FT_LOAD_TARGET_NORMAL,
            Hinting::autoFull => loading_flags |= ft::FT_LOAD_FORCE_AUTOHINT | ft::FT_LOAD_TARGET_MONO,
        }
        loading_flags
    }

    fn load_char(&self, c: i32) -> bool {
        self.load_char_flags(c, ft::FT_LOAD_DEFAULT | ft::FT_LOAD_FORCE_AUTOHINT)
    }

    fn load_char_flags(&self, c: i32, flags: i32) -> bool {
        self.face.load_char(c, flags)
    }

    fn check_for_bitmap_font(&self) -> bool {
        let face_flags = self.face.get_face_flags();
        if (face_flags & ft::FT_FACE_FLAG_FIXED_SIZES) == ft::FT_FACE_FLAG_FIXED_SIZES
            && (face_flags & ft::FT_FACE_FLAG_HORIZONTAL) == ft::FT_FACE_FLAG_HORIZONTAL
            && self.load_char(32)
        {
            let slot = self.face.get_glyph();
            if slot.get_format() == 1651078259 {
                self.bitmapped.set(true);
            }
        }
        self.bitmapped.get()
    }

    /// `generateFont(FreeTypeFontParameter parameter)`
    pub fn generate_font(self: &Rc<Self>, parameter: &mut FreeTypeFontParameter) -> Rc<Font> {
        self.generate_font_data(parameter, &FreeTypeFontData::new())
    }

    /// Generates a new `Font`. The size is expressed in pixels. Throws a ArcRuntimeException if the font could not be
    /// generated. Using big sizes might cause such an exception.
    /// @param parameter configures how the font is generated
    pub fn generate_font_data(self: &Rc<Self>, parameter: &mut FreeTypeFontParameter, data: &FreeTypeFontData) -> Rc<Font> {
        let update_texture_regions = data.ext.regions.borrow().is_none() && parameter.packer.is_some();
        if update_texture_regions {
            *data.ext.regions.borrow_mut() = Some(Rc::new(RefCell::new(Seq::new())));
        }
        self.generate_data_full(Some(parameter), data);
        let regions = data.ext.regions.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: regions is null"));
        if update_texture_regions {
            parameter.packer.as_ref().unwrap().borrow_mut().update_texture_regions(&mut regions.borrow_mut(), parameter.min_filter, parameter.mag_filter, parameter.gen_mip_maps);
        }
        if regions.borrow().is_empty() {
            panic!("ArcRuntimeException: Unable to create a font with no texture regions.");
        }
        let font = Font::new_shared_regions(data.data.clone(), Some(regions), true);
        font.set_owns_texture(parameter.packer.is_none());

        for fallback_prov in parameter.fallback.iter() {
            if let Some(fallback) = fallback_prov() {
                font.add_fallback(&fallback);
            }
        }
        font
    }

    /// Uses ascender and descender of font to calculate real height that makes all glyphs to fit in given pixel size. Source:
    /// http://nothings.org/stb/stb_truetype.h / stbtt_ScaleForPixelHeight
    pub fn scale_for_pixel_height(&self, height: i32) -> i32 {
        self.set_pixel_sizes(0, height);
        let font_metrics = self.face.get_size().get_metrics();
        let ascent = ft::to_int(font_metrics.get_ascender());
        let descent = ft::to_int(font_metrics.get_descender());
        height.wrapping_mul(height) / (ascent - descent)
    }

    /// Uses max advance, ascender and descender of font to calculate real height that makes any n glyphs to fit in given pixel
    /// width.
    /// @param width the max width to fit (in pixels)
    /// @param numChars max number of characters that to fill width
    pub fn scale_for_pixel_width(&self, width: i32, num_chars: i32) -> i32 {
        let font_metrics = self.face.get_size().get_metrics();
        let advance = ft::to_int(font_metrics.get_max_advance());
        let ascent = ft::to_int(font_metrics.get_ascender());
        let descent = ft::to_int(font_metrics.get_descender());
        let unscaled_height = ascent - descent;
        let height = unscaled_height.wrapping_mul(width) / advance.wrapping_mul(num_chars);
        self.set_pixel_sizes(0, height);
        height
    }

    /// Uses max advance, ascender and descender of font to calculate real height that makes any n glyphs to fit in given pixel
    /// width and height.
    /// @param width the max width to fit (in pixels)
    /// @param height the max height to fit (in pixels)
    /// @param numChars max number of characters that to fill width
    pub fn scale_to_fit_square(&self, width: i32, height: i32, num_chars: i32) -> i32 {
        self.scale_for_pixel_height(height).min(self.scale_for_pixel_width(width, num_chars))
    }

    /// Returns null if glyph was not found. If there is nothing to render, for example with various space characters, then bitmap
    /// is null.
    pub fn generate_glyph_and_bitmap(&self, c: i32, size: i32, flip: bool) -> Option<GlyphAndBitmap> {
        self.set_pixel_sizes(0, size);

        let font_metrics = self.face.get_size().get_metrics();
        let baseline = ft::to_int(font_metrics.get_ascender());

        // Check if character exists in this font.
        // 0 means 'undefined character code'
        if self.face.get_char_index(c) == 0 {
            return None;
        }

        // Try to load character
        if !self.load_char(c) {
            panic!("ArcRuntimeException: Unable to load character!");
        }

        let slot = self.face.get_glyph();

        // Try to render to bitmap
        let bitmap = if self.bitmapped.get() {
            Some(slot.get_bitmap())
        } else if !slot.render_glyph(ft::FT_RENDER_MODE_NORMAL) {
            None
        } else {
            Some(slot.get_bitmap())
        };

        let metrics = slot.get_metrics();

        let mut glyph = Glyph::new();
        if let Some(bitmap) = &bitmap {
            glyph.width = bitmap.get_width();
            glyph.height = bitmap.get_rows();
        } else {
            glyph.width = 0;
            glyph.height = 0;
        }
        glyph.xoffset = slot.get_bitmap_left();
        glyph.yoffset = if flip { -slot.get_bitmap_top() + baseline } else { -(glyph.height - slot.get_bitmap_top()) - baseline };
        glyph.xadvance = ft::to_int(metrics.get_hori_advance());
        glyph.src_x = 0;
        glyph.src_y = 0;
        glyph.id = c;

        Some(GlyphAndBitmap { glyph: Rc::new(RefCell::new(glyph)), bitmap })
    }

    /// Generates a new `FontData` instance, expert usage only. Throws a ArcRuntimeException if something went wrong.
    /// @param size the size in pixels
    pub fn generate_data(self: &Rc<Self>, size: i32) -> FreeTypeFontData {
        let mut parameter = FreeTypeFontParameter { size, ..FreeTypeFontParameter::default() };
        self.generate_data_param(&mut parameter)
    }

    /// `generateData(FreeTypeFontParameter parameter)`
    pub fn generate_data_param(self: &Rc<Self>, parameter: &mut FreeTypeFontParameter) -> FreeTypeFontData {
        let data = FreeTypeFontData::new();
        self.generate_data_full(Some(parameter), &data);
        data
    }

    pub(crate) fn set_pixel_sizes(&self, pixel_width: i32, pixel_height: i32) {
        if !self.bitmapped.get() && !self.face.set_pixel_sizes(pixel_width, pixel_height) {
            panic!("ArcRuntimeException: Couldn't set size for font");
        }
    }

    /// Generates a new `FontData` instance, expert usage only. Throws a ArcRuntimeException if something went wrong.
    /// @param parameter configures how the font is generated
    pub fn generate_data_full(self: &Rc<Self>, parameter: Option<&mut FreeTypeFontParameter>, ft_data: &FreeTypeFontData) {
        let mut default_parameter;
        let parameter = match parameter {
            Some(p) => p,
            None => {
                default_parameter = FreeTypeFontParameter::default();
                &mut default_parameter
            }
        };
        let mut characters: Vec<u16> = parameter.characters.encode_utf16().collect();
        let characters_length = characters.len();
        let incremental = parameter.incremental;
        let flags = Self::get_loading_flags(parameter);
        let bitmapped = self.bitmapped.get();
        let ext = &ft_data.ext;
        let mut data = ft_data.data.borrow_mut();

        self.set_pixel_sizes(0, parameter.size);

        // set general font data
        let font_metrics = self.face.get_size().get_metrics();
        data.flipped = parameter.flip;
        data.ascent = ft::to_int(font_metrics.get_ascender()) as f32;
        data.descent = ft::to_int(font_metrics.get_descender()) as f32;
        data.line_height = ft::to_int(font_metrics.get_height()) as f32;
        let base_line = data.ascent;

        // if bitmapped
        if bitmapped && data.line_height == 0.0 {
            let mut c = 32;
            while c < 32 + self.face.get_num_glyphs() {
                if self.load_char_flags(c, flags) {
                    let lh = ft::to_int(self.face.get_glyph().get_metrics().get_height());
                    data.line_height = if lh as f32 > data.line_height { lh as f32 } else { data.line_height };
                }
                c += 1;
            }
        }
        data.line_height += parameter.space_y as f32;

        // determine space width
        if self.load_char_flags(' ' as i32, flags) || self.load_char_flags('l' as i32, flags) {
            data.space_xadvance = ft::to_int(self.face.get_glyph().get_metrics().get_hori_advance()) as f32;
        } else {
            data.space_xadvance = self.face.get_max_advance_width() as f32; // Possibly very wrong.
        }

        // determine x-height
        for x_char in data.x_chars.clone() {
            if !self.load_char_flags(x_char as i32, flags) {
                continue;
            }
            data.x_height = ft::to_int(self.face.get_glyph().get_metrics().get_height()) as f32;
            if data.x_height > 0.0 {
                break;
            }
        }
        if data.x_height == 0.0 {
            panic!("ArcRuntimeException: No x-height character found in font");
        }

        // determine cap height
        for cap_char in data.cap_chars.clone() {
            if !self.load_char_flags(cap_char as i32, flags) {
                continue;
            }
            data.cap_height = (ft::to_int(self.face.get_glyph().get_metrics().get_height()) + parameter.shadow_offset_y.wrapping_abs()) as f32;
            break;
        }
        if !bitmapped && data.cap_height == 1.0 {
            panic!("ArcRuntimeException: No cap character found in font");
        }

        data.ascent -= data.cap_height;
        data.down = -data.line_height;
        if parameter.flip {
            data.ascent = -data.ascent;
            data.down = -data.down;
        }

        let mut owns_atlas = false;

        let packer = match &parameter.packer {
            Some(p) => p.clone(),
            None => {
                // Create a packer.
                let size;
                let pack_strategy: Rc<dyn PackStrategy>;
                let max_texture_size = Self::get_max_texture_size();
                if incremental {
                    size = max_texture_size;
                    pack_strategy = Rc::new(GuillotineStrategy::default());
                } else {
                    let max_glyph_height = data.line_height.ceil() as i32;
                    let mut s = Mathf::next_power_of_two(
                        (max_glyph_height.wrapping_mul(max_glyph_height).wrapping_mul(characters_length as i32) as f64).sqrt() as i32,
                    );
                    if max_texture_size > 0 {
                        s = s.min(max_texture_size);
                    }
                    size = s;
                    pack_strategy = Rc::new(SkylineStrategy);
                }
                owns_atlas = true;
                let mut packer = PixmapPacker::new_strategy(size, size, 1, false, pack_strategy);
                let mut transparent = parameter.color;
                transparent.a = 0.0;
                packer.set_transparent_color(&transparent);
                if parameter.border_width > 0.0 {
                    let mut transparent = parameter.border_color;
                    transparent.a = 0.0;
                    packer.set_transparent_color(&transparent);
                }
                Rc::new(RefCell::new(packer))
            }
        };

        if incremental {
            *ext.glyphs.borrow_mut() = Some(Seq::with_capacity(characters_length as i32 + 32));
        }

        let mut stroker: Option<Stroker> = None;
        if parameter.border_width > 0.0 {
            let s = self.library.create_stroker();
            s.set(
                (parameter.border_width * 64.0) as i32,
                if parameter.border_straight { ft::FT_STROKER_LINECAP_BUTT } else { ft::FT_STROKER_LINECAP_ROUND },
                if parameter.border_straight { ft::FT_STROKER_LINEJOIN_MITER_FIXED } else { ft::FT_STROKER_LINEJOIN_ROUND },
                0,
            );
            stroker = Some(s);
        }

        let regions = ext.regions.borrow().clone();

        // Create glyphs largest height first for best packing.
        let mut heights = vec![0i32; characters_length];
        for i in 0..characters_length {
            let c = characters[i];

            let height = if self.load_char_flags(c as i32, flags) { ft::to_int(self.face.get_glyph().get_metrics().get_height()) } else { 0 };
            heights[i] = height;

            if c == 0 {
                let missing_glyph = self.create_glyph(0, regions.as_ref(), parameter, stroker.as_ref(), base_line, &mut packer.borrow_mut());
                if let Some(missing_glyph) = missing_glyph {
                    let (w, h) = {
                        let g = missing_glyph.borrow();
                        (g.width, g.height)
                    };
                    if w != 0 && h != 0 {
                        data.set_glyph(0, missing_glyph.clone());
                        data.missing_glyph = Some(missing_glyph.clone());
                        if incremental {
                            ext.glyphs.borrow_mut().as_mut().unwrap().add(missing_glyph);
                        }
                    }
                }
            }
        }
        let mut heights_count = heights.len();
        while heights_count > 0 {
            let mut best = 0;
            let mut max_height = heights[0];
            for (i, &height) in heights.iter().enumerate().take(heights_count).skip(1) {
                if height > max_height {
                    max_height = height;
                    best = i;
                }
            }

            let c = characters[best];
            if data.get_glyph(c).is_none() {
                let glyph = self.create_glyph(c, regions.as_ref(), parameter, stroker.as_ref(), base_line, &mut packer.borrow_mut());
                if let Some(glyph) = glyph {
                    data.set_glyph(c as i32, glyph.clone());
                    if incremental {
                        ext.glyphs.borrow_mut().as_mut().unwrap().add(glyph);
                    }
                }
            }

            heights_count -= 1;
            heights[best] = heights[heights_count];
            characters.swap(best, heights_count);
        }

        if !incremental {
            if let Some(stroker) = stroker.take() {
                stroker.dispose();
            }
        }

        // Generate kerning.
        parameter.kerning &= self.face.has_kerning();

        if incremental {
            *ext.generator.borrow_mut() = Some(self.clone());
            *ext.parameter.borrow_mut() = Some(parameter.clone());
            *ext.stroker.borrow_mut() = stroker;
            *ext.packer.borrow_mut() = Some(packer.clone());
        }

        if parameter.kerning {
            for i in 0..characters_length {
                let first_char = characters[i];
                let Some(first) = data.get_glyph(first_char) else { continue };
                let first_index = self.face.get_char_index(first_char as i32);
                for &second_char in characters.iter().take(characters_length).skip(i) {
                    let Some(second) = data.get_glyph(second_char) else { continue };
                    let second_index = self.face.get_char_index(second_char as i32);

                    let kerning = self.face.get_kerning(first_index, second_index, 0); // FT_KERNING_DEFAULT (scaled then rounded).
                    if kerning != 0 {
                        first.borrow_mut().set_kerning(second_char as i32, ft::to_int(kerning));
                    }

                    let kerning = self.face.get_kerning(second_index, first_index, 0); // FT_KERNING_DEFAULT (scaled then rounded).
                    if kerning != 0 {
                        second.borrow_mut().set_kerning(first_char as i32, ft::to_int(kerning));
                    }
                }
            }
        }

        // Generate texture regions.
        if owns_atlas {
            let regions = Rc::new(RefCell::new(Seq::new()));
            packer.borrow_mut().update_texture_regions(&mut regions.borrow_mut(), parameter.min_filter, parameter.mag_filter, parameter.gen_mip_maps);
            *ext.regions.borrow_mut() = Some(regions);
        }

        // Set space glyph.
        let space_glyph = match data.get_glyph(' ' as u16) {
            Some(g) => g,
            None => {
                let mut g = Glyph::new();
                g.xadvance = data.space_xadvance as i32 + parameter.space_x;
                g.id = ' ' as i32;
                let g = Rc::new(RefCell::new(g));
                data.set_glyph(' ' as i32, g.clone());
                g
            }
        };
        let mut space_glyph = space_glyph.borrow_mut();
        if space_glyph.width == 0 {
            space_glyph.width = (space_glyph.xadvance as f32 + data.pad_right) as i32;
        }
    }

    /// @return null if glyph was not found.
    pub(crate) fn create_glyph(
        &self,
        c: u16,
        regions: Option<&Rc<RefCell<Seq<TextureRegion>>>>,
        parameter: &FreeTypeFontParameter,
        stroker: Option<&Stroker>,
        base_line: f32,
        packer: &mut PixmapPacker,
    ) -> Option<GlyphRef> {
        let missing = self.face.get_char_index(c as i32) == 0 && c != 0;
        if missing {
            return None;
        }

        if !self.load_char_flags(c as i32, Self::get_loading_flags(parameter)) {
            return None;
        }

        let render_mode = if parameter.mono { ft::FT_RENDER_MODE_MONO } else { ft::FT_RENDER_MODE_NORMAL };
        let slot = self.face.get_glyph();
        let mut main_glyph = slot.get_glyph();
        if main_glyph.to_bitmap(render_mode).is_err() {
            main_glyph.dispose();
            Log::info_tag("FreeTypeFontGenerator", &format!("Couldn't render char: {}", String::from_utf16_lossy(&[c])));
            return None;
        }
        let main_bitmap = main_glyph.get_bitmap();
        let mut main_pixmap = main_bitmap.get_pixmap(&parameter.color, parameter.gamma);

        if main_bitmap.get_width() != 0 && main_bitmap.get_rows() != 0 {
            if parameter.border_width > 0.0 {
                // execute stroker; this generates a glyph "extended" along the outline
                let top = main_glyph.get_top();
                let left = main_glyph.get_left();
                let mut border_glyph = slot.get_glyph();
                border_glyph.stroke_border(stroker.unwrap_or_else(|| panic!("NullPointerException: stroker is null")), false);
                if let Err(e) = border_glyph.to_bitmap(render_mode) {
                    panic!("ArcRuntimeException: {e}");
                }
                let offset_x = left - border_glyph.get_left();
                let offset_y = -(top - border_glyph.get_top());

                // Render border (pixmap is bigger than main).
                let border_bitmap = border_glyph.get_bitmap();
                let mut border_pixmap = border_bitmap.get_pixmap(&parameter.border_color, parameter.border_gamma);

                // Draw main glyph on top of border.
                for _ in 0..parameter.render_count {
                    border_pixmap.draw_at_blend(&main_pixmap, offset_x, offset_y, true);
                }

                main_pixmap.dispose();
                main_glyph.dispose();
                main_pixmap = border_pixmap;
                main_glyph = border_glyph;
            }

            if parameter.shadow_offset_x != 0 || parameter.shadow_offset_y != 0 {
                let main_w = main_pixmap.width;
                let main_h = main_pixmap.height;
                let shadow_offset_x = parameter.shadow_offset_x.max(0);
                let shadow_offset_y = parameter.shadow_offset_y.max(0);
                let shadow_w = main_w + parameter.shadow_offset_x.wrapping_abs();
                let shadow_h = main_h + parameter.shadow_offset_y.wrapping_abs();
                let mut shadow_pixmap = Pixmap::new(shadow_w, shadow_h);

                let shadow_color = parameter.shadow_color;
                let a = shadow_color.a;
                if a != 0.0 {
                    let r = (shadow_color.r * 255.0) as i32 as i8;
                    let g = (shadow_color.g * 255.0) as i32 as i8;
                    let b = (shadow_color.b * 255.0) as i32 as i8;
                    for y in 0..main_h {
                        let shadow_row = shadow_w * (y + shadow_offset_y) + shadow_offset_x;
                        for x in 0..main_w {
                            let main_pixel = (main_w * y + x) * 4;
                            let main_a = main_pixmap.pixels.get_at(main_pixel + 3);
                            if main_a == 0 {
                                continue;
                            }
                            let shadow_pixel = (shadow_row + x) * 4;
                            let shadow_pixels = &mut shadow_pixmap.pixels;
                            shadow_pixels.put_at(shadow_pixel, r);
                            shadow_pixels.put_at(shadow_pixel + 1, g);
                            shadow_pixels.put_at(shadow_pixel + 2, b);
                            shadow_pixels.put_at(shadow_pixel + 3, (((main_a as i32) & 0xff) as f32 * a) as i32 as i8);
                        }
                    }
                }

                // Draw main glyph (with any border) on top of shadow.
                for _ in 0..parameter.render_count {
                    shadow_pixmap.draw_at_blend(&main_pixmap, (-parameter.shadow_offset_x).max(0), (-parameter.shadow_offset_y).max(0), true);
                }
                main_pixmap.dispose();
                main_pixmap = shadow_pixmap;
            } else if parameter.border_width == 0.0 {
                // No shadow and no border, draw glyph additional times.
                for _ in 0..parameter.render_count - 1 {
                    let (w, h) = (main_pixmap.width, main_pixmap.height);
                    main_pixmap.draw_self(0, 0, w, h, 0, 0, w, h, false, true);
                }
            }

            if parameter.pad_top > 0 || parameter.pad_left > 0 || parameter.pad_bottom > 0 || parameter.pad_right > 0 {
                let mut pad_pixmap = Pixmap::new(main_pixmap.width + parameter.pad_left + parameter.pad_right, main_pixmap.height + parameter.pad_top + parameter.pad_bottom);
                pad_pixmap.draw_at_blend(&main_pixmap, parameter.pad_left, parameter.pad_top, true);
                main_pixmap.dispose();
                main_pixmap = pad_pixmap;
            }
        }

        let metrics = slot.get_metrics();
        let mut glyph = Glyph::new();
        glyph.id = c as i32;
        glyph.width = main_pixmap.width;
        glyph.height = main_pixmap.height;
        glyph.xoffset = main_glyph.get_left();
        if parameter.flip {
            glyph.yoffset = -main_glyph.get_top() + base_line as i32;
        } else {
            glyph.yoffset = -(glyph.height - main_glyph.get_top()) - base_line as i32;
        }
        glyph.xadvance = ft::to_int(metrics.get_hori_advance()) + parameter.border_width as i32 + parameter.space_x;

        if self.bitmapped.get() {
            main_pixmap.fill(clearRgba());
            let buf = main_bitmap.get_buffer();
            let white_int_bits = Color::white.abgr();
            let clear_int_bits = Color::clear.abgr();
            for h in 0..glyph.height {
                let idx = h * main_bitmap.get_pitch();
                for w in 0..(glyph.width + glyph.xoffset) {
                    let bit = ((buf[(idx + (w / 8)) as usize] as i8 as i32 as u32) >> (7 - (w % 8))) & 1;
                    main_pixmap.set(w, h, if bit == 1 { white_int_bits } else { clear_int_bits });
                }
            }
        }

        let rect = packer.pack(&main_pixmap).unwrap_or_else(|| panic!("NullPointerException: packed rect is null"));
        glyph.page = packer.get_pages().size() - 1; // Glyph is always packed into the last page for now.
        glyph.src_x = rect.rect.x as i32;
        glyph.src_y = rect.rect.y as i32;

        // If a page was added, create a new texture region for the incrementally added glyph.
        if parameter.incremental {
            if let Some(regions) = regions {
                if regions.borrow().size() <= glyph.page {
                    packer.update_texture_regions(&mut regions.borrow_mut(), parameter.min_filter, parameter.mag_filter, parameter.gen_mip_maps);
                }
            }
        }

        main_pixmap.dispose();
        main_glyph.dispose();

        Some(Rc::new(RefCell::new(glyph)))
    }

    /// Cleans up all resources of the generator. Call this if you no longer use the generator.
    pub fn dispose(&self) {
        self.face.dispose();
        self.library.dispose();
    }
}
