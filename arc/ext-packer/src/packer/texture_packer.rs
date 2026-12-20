// port of: Arc-160.8/extensions/packer/src/arc/packer/TexturePacker.java

//! @author Nathan Sweet
//!
//! Port notes: `Rect`s are values (`Clone`); what Java shares between copies is shared here too: the alias set
//! (`Rc<RefCell<Vec<Alias>>>`, a `HashSet` only ever sorted or counted) and the pixmap (`Rc`). The identity tests of
//! `MaxRectsPacker` use `Rect::id`, which `Clone` keeps and `Rect::copy_of` (`new Rect(rect)`) renews. `Settings` is
//! described to `rt::reflect` (static `SETTINGS_CLASS`) so `Json.readFields` can merge `pack.json` files into it.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::texture_atlas::TextureAtlasData;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmap_io::PixmapIO;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::graphics::texture::{TextureFilter, TextureWrap};
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::{float_to_string, string_compare_to};
use arc_core::rt::jfile::JFile;
use arc_core::rt::reflect::{self as r, modifier as m, Class, ClassKind, DynList, Field, Reflect, Value};
use arc_core::rt::throwable::{try_catch, Throwable};
use arc_core::util::io::writes::Writes;
use arc_core::util::serialization::json::Json;
use arc_core::util::strings::Strings;

use crate::packer::grid_packer::GridPacker;
use crate::packer::image_processor::ImageProcessor;
use crate::packer::max_rects_packer::MaxRectsPacker;
use crate::packer::file_processor::FileProcessorT;
use crate::packer::texture_packer_file_processor::TexturePackerFileProcessor;

pub struct TexturePacker {
    pub(crate) root_path: Option<String>,
    settings: Settings,
    packer: Box<dyn Packer>,
    image_processor: ImageProcessor,
    input_images: Vec<InputImage>,
}

impl TexturePacker {
    /// @param rootDir See `setRootDir(File)`.
    pub fn new(root_dir: Option<&JFile>, settings: Settings) -> Self {
        if settings.pot {
            if settings.max_width != Mathf::next_power_of_two(settings.max_width) {
                panic!("RuntimeException: If pot is true, maxWidth must be a power of two: {}", settings.max_width);
            }
            if settings.max_height != Mathf::next_power_of_two(settings.max_height) {
                panic!("RuntimeException: If pot is true, maxHeight must be a power of two: {}", settings.max_height);
            }
        }

        if settings.multiple_of_four {
            if settings.max_width % 4 != 0 {
                panic!("RuntimeException: If mod4 is true, maxWidth must be evenly divisible by 4: {}", settings.max_width);
            }
            if settings.max_height % 4 != 0 {
                panic!("RuntimeException: If mod4 is true, maxHeight must be evenly divisible by 4: {}", settings.max_height);
            }
        }

        let packer: Box<dyn Packer> =
            if settings.grid { Box::new(GridPacker::new(settings.clone())) } else { Box::new(MaxRectsPacker::new(settings.clone())) };

        let image_processor = ImageProcessor::new(settings.clone());
        let mut p = TexturePacker { root_path: None, settings, packer, image_processor, input_images: Vec::new() };
        p.set_root_dir(root_dir);
        p
    }

    /// `TexturePacker(Settings settings)`
    pub fn new_settings(settings: Settings) -> Self {
        Self::new(None, settings)
    }

    /// @param rootDir Used to strip the root directory prefix from image file names, can be null.
    pub fn set_root_dir(&mut self, root_dir: Option<&JFile>) {
        let Some(root_dir) = root_dir else {
            self.root_path = None;
            return;
        };
        let mut root_path = root_dir.get_absolute_path().replace('\\', "/");
        if !root_path.ends_with('/') {
            root_path.push('/');
        }
        self.root_path = Some(root_path);
    }

    /// `addImage(File file)`
    pub fn add_image_file(&mut self, file: JFile) {
        self.input_images.push(InputImage { file: Some(file), root_path: self.root_path.clone(), name: None, image: None });
    }

    /// `addImage(Pixmap image, String name)`
    pub fn add_image(&mut self, image: Pixmap, name: &str) {
        self.input_images.push(InputImage { file: None, root_path: None, name: Some(name.to_string()), image: Some(Rc::new(image)) });
    }

    pub fn pack(&mut self, output_dir: &JFile, pack_file_name: &str) {
        let mut pack_file_name = pack_file_name.to_string();
        if pack_file_name.ends_with(&self.settings.atlas_extension) {
            pack_file_name.truncate(pack_file_name.len() - self.settings.atlas_extension.len());
        }
        output_dir.mkdirs();

        let n = self.settings.scale.len();
        for i in 0..n {
            self.image_processor.set_scale(self.settings.scale[i]);
            self.image_processor.set_resampling(self.settings.scale_resampling);

            for input_image in &self.input_images {
                if let Some(file) = &input_image.file {
                    self.image_processor.add_image_file(file, input_image.root_path.as_deref());
                } else {
                    self.image_processor.add_image_shared(input_image.image.clone().unwrap(), input_image.name.as_deref().unwrap());
                }
            }

            let pages = self.packer.pack(self.image_processor.get_images());

            let scaled_pack_file_name = self.settings.get_scaled_pack_file_name(&pack_file_name, i);
            let mut pages = pages;
            self.write_images(output_dir, &scaled_pack_file_name, &mut pages);
            if let Err(ex) = try_catch(|| self.write_pack_file(output_dir, &scaled_pack_file_name, &mut pages)) {
                panic!("RuntimeException: Error writing pack file.: {}", ex.stack_trace_string());
            }
            self.image_processor.clear();
        }
    }

    fn write_images(&self, output_dir: &JFile, scaled_pack_file_name: &str, pages: &mut [Page]) {
        let settings = &self.settings;
        let pack_file_no_ext = JFile::with_parent(output_dir, scaled_pack_file_name);
        let pack_dir = pack_file_no_ext.get_parent_file();
        let image_name = pack_file_no_ext.get_name().to_string();

        let mut file_index = 0;
        for page in pages.iter_mut() {
            let mut width = page.width;
            let mut height = page.height;
            if settings.edge_padding {
                let mut edge_pad_x = settings.padding_x;
                let mut edge_pad_y = settings.padding_y;
                if settings.duplicate_padding {
                    edge_pad_x /= 2;
                    edge_pad_y /= 2;
                }
                page.x = edge_pad_x;
                page.y = edge_pad_y;
                width += edge_pad_x * 2;
                height += edge_pad_y * 2;
            }
            if settings.pot {
                width = Mathf::next_power_of_two(width);
                height = Mathf::next_power_of_two(height);
            }
            if settings.multiple_of_four {
                width = if width % 4 == 0 { width } else { width + 4 - (width % 4) };
                height = if height % 4 == 0 { height } else { height + 4 - (height % 4) };
            }
            width = settings.min_width.max(width);
            height = settings.min_height.max(height);
            page.image_width = width;
            page.image_height = height;

            //sync point (touch file here)
            let output_file = loop {
                let suffix = if file_index == 0 { String::new() } else { (file_index + 1).to_string() };
                file_index += 1;
                let f = JFile::with_parent_str(pack_dir.as_ref().map(|d| d.get_path()), &format!("{image_name}{suffix}.png"));
                if !f.exists() {
                    break f;
                }
            };
            Fi::from_file(output_file.clone()).parent().mkdirs();
            page.image_name = Some(output_file.get_name().to_string());

            let mut canvas = Pixmap::new(width, height);

            if !settings.silent {
                println!("| Writing {}x{}: {}", canvas.width, canvas.height, output_file);
            }

            for rect in &page.output_rects {
                let image = rect.get_image(&self.image_processor);
                let iw = image.width;
                let ih = image.height;
                let rect_x = page.x + rect.x;
                let rect_y = page.y + page.height - rect.y - (rect.height - settings.padding_y);
                if settings.duplicate_padding {
                    let amount_x = settings.padding_x / 2;
                    let amount_y = settings.padding_y / 2;
                    if rect.rotated {
                        // Copy corner pixels to fill corners of the padding.
                        for i in 1..=amount_x {
                            for j in 1..=amount_y {
                                canvas.set(rect_x - j, rect_y + iw - 1 + i, image.get_raw(0, 0));
                                canvas.set(rect_x + ih - 1 + j, rect_y + iw - 1 + i, image.get_raw(0, ih - 1));
                                canvas.set(rect_x - j, rect_y - i, image.get_raw(iw - 1, 0));
                                canvas.set(rect_x + ih - 1 + j, rect_y - i, image.get_raw(iw - 1, ih - 1));
                            }
                        }
                        // Copy edge pixels into padding.
                        for i in 1..=amount_y {
                            for j in 0..iw {
                                canvas.set(rect_x - i, rect_y + iw - 1 - j, image.get_raw(j, 0));
                                canvas.set(rect_x + ih - 1 + i, rect_y + iw - 1 - j, image.get_raw(j, ih - 1));
                            }
                        }
                        for i in 1..=amount_x {
                            for j in 0..ih {
                                canvas.set(rect_x + j, rect_y - i, image.get_raw(iw - 1, j));
                                canvas.set(rect_x + j, rect_y + iw - 1 + i, image.get_raw(0, j));
                            }
                        }
                    } else {
                        // Copy corner pixels to fill corners of the padding.
                        for i in 1..=amount_x {
                            for j in 1..=amount_y {
                                canvas.set(rect_x - i, rect_y - j, image.get_raw(0, 0));
                                canvas.set(rect_x - i, rect_y + ih - 1 + j, image.get_raw(0, ih - 1));
                                canvas.set(rect_x + iw - 1 + i, rect_y - j, image.get_raw(iw - 1, 0));
                                canvas.set(rect_x + iw - 1 + i, rect_y + ih - 1 + j, image.get_raw(iw - 1, ih - 1));
                            }
                        }
                        // Copy edge pixels into padding.
                        for i in 1..=amount_y {
                            copy(&image, 0, 0, iw, 1, &mut canvas, rect_x, rect_y - i, rect.rotated);
                            copy(&image, 0, ih - 1, iw, 1, &mut canvas, rect_x, rect_y + ih - 1 + i, rect.rotated);
                        }
                        for i in 1..=amount_x {
                            copy(&image, 0, 0, 1, ih, &mut canvas, rect_x - i, rect_y, rect.rotated);
                            copy(&image, iw - 1, 0, 1, ih, &mut canvas, rect_x + iw - 1 + i, rect_y, rect.rotated);
                        }
                    }
                }
                copy(&image, 0, 0, iw, ih, &mut canvas, rect_x, rect_y, rect.rotated);
            }

            if settings.bleed {
                Pixmaps::bleed_iter(&mut canvas, settings.bleed_iterations);
            }

            PixmapIO::write_png(&Fi::from_file(output_file), &canvas);
        }
    }

    fn write_pack_file(&self, output_dir: &JFile, scaled_pack_file_name: &str, pages: &mut [Page]) {
        let settings = &self.settings;
        let pack_file = Fi::from_file(output_dir.clone()).child(&format!("{scaled_pack_file_name}{}", settings.atlas_extension));
        let pack_dir = pack_file.parent();
        pack_dir.mkdirs();

        //sync point
        let existed = pack_file.exists() && pack_file.length() > 0;

        let mut write = pack_file.writes_append(true);
        //write meta to start of file
        if !existed {
            write.b_all(&TextureAtlasData::FORMAT_HEADER);
            write.b(TextureAtlasData::FORMAT_VERSION as i32);
        }

        //write every page; reader is expected to read until EOF
        for page in pages.iter_mut() {
            //write a single byte to check for EOF
            write.b(1);
            write.str(page.image_name.as_deref().unwrap_or_else(|| panic!("NullPointerException: imageName is null")));
            //size
            write.s(page.image_width);
            write.s(page.image_height);
            //filters, wrapping
            write.b(settings.filter_min.ordinal());
            write.b(settings.filter_mag.ordinal());
            write.b(settings.wrap_x.ordinal());
            write.b(settings.wrap_y.ordinal());

            //write total rects
            write.i(page.output_rects.iter().map(|i| 1 + i.aliases.borrow().len() as i32).sum());

            page.output_rects.sort_by(|a, b| a.compare_to(b).cmp(&0));
            for rect in &page.output_rects {
                self.write_rect(&mut write, page, rect, rect.name.as_deref());
                let mut aliases: Vec<Alias> = rect.aliases.borrow().clone();
                aliases.sort_by(|a, b| a.compare_to(b).cmp(&0));
                for alias in &aliases {
                    let mut alias_rect = Rect::new();
                    alias_rect.set(rect);
                    alias.apply(&mut alias_rect);
                    self.write_rect(&mut write, page, &alias_rect, alias.name.as_deref());
                }
            }
        }
        write.close();
    }

    fn write_rect(&self, write: &mut Writes, page: &Page, rect: &Rect, name: Option<&str>) {
        let settings = &self.settings;
        let offsets = rect.original_width != rect.region_width || rect.original_height != rect.region_height;

        //name
        write.str(&Rect::get_atlas_name(name.unwrap_or_else(|| panic!("NullPointerException: name is null")), settings.flatten_paths));
        //xy
        write.s(page.x + rect.x);
        write.s(page.y + page.height - rect.y - (rect.height - settings.padding_y));
        //size
        write.s(rect.region_width);
        write.s(rect.region_height);

        //optional offsets
        write.bool(offsets);
        if offsets {
            //offset xy
            write.s(rect.offset_x);
            write.s(rect.original_height - rect.region_height - rect.offset_y);
            //original size
            write.s(rect.original_width);
            write.s(rect.original_height);
        }

        //optional splits
        write.bool(rect.splits.is_some());
        if let Some(splits) = rect.splits {
            for s in splits {
                write.s(s);
            }
        }
        //optional pads
        write.bool(rect.pads.is_some());
        if let Some(pads) = rect.pads {
            for p in pads {
                write.s(p);
            }
        }
    }

    /// Packs using defaults settings.
    /// @see TexturePacker#process(Settings, String, String, String)
    pub fn process(input: &str, output: &str, pack_file_name: &str) {
        Self::process_settings(Settings::default(), input, output, pack_file_name);
    }

    /// @param input Directory containing individual images to be packed.
    /// @param output Directory where the pack file and page images will be written.
    /// @param packFileName The name of the pack file. Also used to name the page images.
    pub fn process_settings(settings: Settings, input: &str, output: &str, pack_file_name: &str) {
        let result = try_catch(|| {
            let mut processor = TexturePackerFileProcessor::new(settings, pack_file_name);
            processor.process_root(&JFile::new(input), Some(&JFile::new(output)))
        });
        let ex = match result {
            Ok(Ok(_)) => return,
            Ok(Err(ex)) | Err(ex) => ex,
        };
        panic!("RuntimeException: Error packing images: {}", Strings::get_final_message(&ex).unwrap_or_else(|| "null".into()));
    }

    /// @return true if the output file does not yet exist or its last modification date is before the last modification
    /// date of the input file
    pub fn is_modified(input: &str, output: &str, pack_file_name: &str, settings: &Settings) -> bool {
        let mut pack_full_file_name = output.to_string();

        if !pack_full_file_name.ends_with('/') {
            pack_full_file_name.push('/');
        }

        // Check against the only file we know for sure will exist and will be changed if any asset changes:
        // the atlas file
        pack_full_file_name.push_str(pack_file_name);
        pack_full_file_name.push_str(&settings.atlas_extension);
        let output_file = JFile::new(&pack_full_file_name);

        if !output_file.exists() {
            return true;
        }

        let input_file = JFile::new(input);
        if !input_file.exists() {
            panic!("IllegalArgumentException: Input file does not exist: {}", input_file.get_absolute_path());
        }

        Self::is_modified_file(&input_file, output_file.last_modified())
    }

    fn is_modified_file(file: &JFile, last_modified: i64) -> bool {
        if file.last_modified() > last_modified {
            return true;
        }
        if let Some(children) = file.list_files() {
            for child in &children {
                if Self::is_modified_file(child, last_modified) {
                    return true;
                }
            }
        }
        false
    }

    pub fn process_if_modified(input: &str, output: &str, pack_file_name: &str) -> bool {
        // Default settings (Needed to access the default atlas extension string)
        let settings = Settings::default();

        if Self::is_modified(input, output, pack_file_name, &settings) {
            Self::process_settings(settings, input, output, pack_file_name);
            return true;
        }
        false
    }

    /// `processIfModified(Settings settings, String input, String output, String packFileName)`
    pub fn process_if_modified_settings(settings: Settings, input: &str, output: &str, pack_file_name: &str) -> bool {
        if Self::is_modified(input, output, pack_file_name, &settings) {
            Self::process_settings(settings, input, output, pack_file_name);
            return true;
        }
        false
    }

    /// `main(String[] args)`
    pub fn main(args: &[String]) {
        let mut settings: Option<Settings> = None;
        let input: Option<String>;
        let mut output: Option<String> = None;
        let mut pack_file_name = "pack.aatls".to_string();

        match args.len() {
            1..=4 => {
                if args.len() == 4 {
                    let text = std::fs::read_to_string(&args[3]).unwrap_or_else(|e| panic!("FileNotFoundException: {} ({e})", args[3]));
                    let value = Json::new().from_json(Some(&SETTINGS_CLASS), &text).unwrap_or_else(|e| panic!("{e}"));
                    settings = Some(Settings::from_value(&value));
                }
                if args.len() >= 3 {
                    pack_file_name = args[2].clone();
                }
                if args.len() >= 2 {
                    output = Some(args[1].clone());
                }
                input = Some(args[0].clone());
            }
            _ => {
                println!("Usage: inputDir [outputDir] [packFileName] [settingsFileName]");
                std::process::exit(0);
            }
        }

        let input = input.unwrap();
        let output = output.unwrap_or_else(|| {
            let input_file = JFile::new(&input);
            JFile::with_parent_str(input_file.get_parent().as_deref(), &format!("{}-packed", input_file.get_name())).get_absolute_path()
        });
        let settings = settings.unwrap_or_default();

        Self::process_settings(settings, &input, &output, &pack_file_name);
    }
}

fn copy(src: &Pixmap, x: i32, y: i32, w: i32, h: i32, dst: &mut Pixmap, dx: i32, dy: i32, rotated: bool) {
    if rotated {
        for i in 0..w {
            for j in 0..h {
                dst.set(dx + j, dy + w - i - 1, src.get_raw(x + i, y + j));
            }
        }
    } else {
        dst.draw_full(src, x, y, w, h, dx, dy, w, h);
    }
}

/// @author Nathan Sweet
#[derive(Default)]
pub struct Page {
    pub image_name: Option<String>,
    pub output_rects: Vec<Rect>,
    pub remaining_rects: Vec<Rect>,
    pub occupancy: f32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub image_width: i32,
    pub image_height: i32,
}

/// @author Regnarock
/// @author Nathan Sweet
#[derive(Clone, Debug)]
pub struct Alias {
    pub name: Option<String>,
    pub index: i32,
    pub splits: Option<[i32; 4]>,
    pub pads: Option<[i32; 4]>,
    pub offset_x: i32,
    pub offset_y: i32,
    pub original_width: i32,
    pub original_height: i32,
}

impl Alias {
    pub fn new(rect: &Rect) -> Self {
        Alias {
            name: rect.name.clone(),
            index: 0,
            splits: rect.splits,
            pads: rect.pads,
            offset_x: rect.offset_x,
            offset_y: rect.offset_y,
            original_width: rect.original_width,
            original_height: rect.original_height,
        }
    }

    pub fn apply(&self, rect: &mut Rect) {
        rect.name = self.name.clone();
        rect.splits = self.splits;
        rect.pads = self.pads;
        rect.offset_x = self.offset_x;
        rect.offset_y = self.offset_y;
        rect.original_width = self.original_width;
        rect.original_height = self.original_height;
    }

    /// `compareTo(Alias o)`
    pub fn compare_to(&self, o: &Alias) -> i32 {
        string_compare_to(self.name.as_deref().expect("NullPointerException"), o.name.as_deref().expect("NullPointerException"))
    }
}

static NEXT_RECT_ID: AtomicU64 = AtomicU64::new(1);

/// @author Nathan Sweet
#[derive(Clone)]
pub struct Rect {
    pub name: Option<String>,
    pub offset_x: i32,
    pub offset_y: i32,
    pub region_width: i32,
    pub region_height: i32,
    pub original_width: i32,
    pub original_height: i32,
    pub x: i32,
    pub y: i32,
    /// Portion of page taken by this region, including padding.
    pub width: i32,
    pub height: i32,
    pub rotated: bool,
    pub aliases: Rc<RefCell<Vec<Alias>>>,
    pub splits: Option<[i32; 4]>,
    pub pads: Option<[i32; 4]>,
    pub can_rotate: bool,

    pub(crate) is_patch: bool,
    pub(crate) pixmap: Option<Rc<Pixmap>>,
    pub(crate) file: Option<Fi>,
    pub(crate) score1: i32,
    pub(crate) score2: i32,

    /// Port helper: object identity (`==` on Java references).
    pub(crate) id: u64,
}

impl Rect {
    /// `Rect()`
    pub(crate) fn new() -> Self {
        Rect {
            name: None,
            offset_x: 0,
            offset_y: 0,
            region_width: 0,
            region_height: 0,
            original_width: 0,
            original_height: 0,
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            rotated: false,
            aliases: Rc::new(RefCell::new(Vec::new())),
            splits: None,
            pads: None,
            can_rotate: true,
            is_patch: false,
            pixmap: None,
            file: None,
            score1: 0,
            score2: 0,
            id: NEXT_RECT_ID.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// `Rect(Pixmap source, int left, int top, int newWidth, int newHeight, boolean isPatch)`
    pub(crate) fn from_source(source: &Rc<Pixmap>, left: i32, top: i32, new_width: i32, new_height: i32, is_patch: bool) -> Self {
        let mut r = Self::new();
        r.pixmap = Some(if source.width == new_width && source.height == new_height && left == 0 && top == 0 {
            source.clone()
        } else {
            Rc::new(source.crop(left, top, new_width, new_height))
        });
        r.offset_x = left;
        r.offset_y = top;
        r.region_width = new_width;
        r.region_height = new_height;
        r.original_width = source.width;
        r.original_height = source.height;
        r.width = new_width;
        r.height = new_height;
        r.is_patch = is_patch;
        r
    }

    pub fn get_image(&self, image_processor: &ImageProcessor) -> Rc<Pixmap> {
        if let Some(pixmap) = &self.pixmap {
            return pixmap.clone();
        }

        let image = Pixmap::new_file(self.file.as_ref().unwrap_or_else(|| panic!("NullPointerException: file is null")));
        let mut name = self.name.clone().unwrap_or_else(|| "null".into());
        if self.is_patch {
            name.push_str(".9");
        }
        image_processor.process_image(Rc::new(image), &name).unwrap_or_else(|| panic!("NullPointerException")).pixmap.unwrap()
    }

    /// `Rect(Rect rect)`: position and size only, a new object.
    pub(crate) fn copy_of(rect: &Rect) -> Self {
        let mut r = Self::new();
        r.x = rect.x;
        r.y = rect.y;
        r.width = rect.width;
        r.height = rect.height;
        r
    }

    pub(crate) fn set(&mut self, rect: &Rect) {
        self.name = rect.name.clone();
        self.pixmap = rect.pixmap.clone();
        self.offset_x = rect.offset_x;
        self.offset_y = rect.offset_y;
        self.region_width = rect.region_width;
        self.region_height = rect.region_height;
        self.original_width = rect.original_width;
        self.original_height = rect.original_height;
        self.x = rect.x;
        self.y = rect.y;
        self.width = rect.width;
        self.height = rect.height;
        self.rotated = rect.rotated;
        self.aliases = rect.aliases.clone();
        self.splits = rect.splits;
        self.pads = rect.pads;
        self.can_rotate = rect.can_rotate;
        self.score1 = rect.score1;
        self.score2 = rect.score2;
        self.file = rect.file.clone();
        self.is_patch = rect.is_patch;
    }

    /// `compareTo(Rect o)`
    pub fn compare_to(&self, o: &Rect) -> i32 {
        string_compare_to(self.name.as_deref().expect("NullPointerException"), o.name.as_deref().expect("NullPointerException"))
    }

    /// `equals(Object obj)`: same name.
    pub fn java_equals(&self, other: &Rect) -> bool {
        self.name == other.name
    }

    pub fn get_atlas_name(name: &str, flatten_paths: bool) -> String {
        if flatten_paths {
            Fi::new(name).name()
        } else {
            name.to_string()
        }
    }
}

impl std::fmt::Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}[{},{} {}x{}]", self.name.as_deref().unwrap_or("null"), self.x, self.y, self.width, self.height)
    }
}

pub trait Packer {
    /// `Seq<Page> pack(Seq<Rect> inputRects)`: the input list is modified (sizes padded, sorted or emptied) as in Java.
    fn pack(&mut self, input_rects: &mut Vec<Rect>) -> Vec<Page>;
}

struct InputImage {
    file: Option<JFile>,
    root_path: Option<String>,
    name: Option<String>,
    image: Option<Rc<Pixmap>>,
}

/// @author Nathan Sweet
#[derive(Clone, Debug)]
pub struct Settings {
    pub pot: bool,
    pub multiple_of_four: bool,
    pub padding_x: i32,
    pub padding_y: i32,
    pub edge_padding: bool,
    pub duplicate_padding: bool,
    pub rotation: bool,
    pub min_width: i32,
    pub min_height: i32,
    pub max_width: i32,
    pub max_height: i32,
    pub square: bool,
    pub strip_whitespace_x: bool,
    pub strip_whitespace_y: bool,
    /// Whether to strip whitespace in a way that keeps the region rectangle centered.
    pub strip_whitespace_center: bool,
    /// Paths containing these strings do not have whitespace stripped.
    pub ignored_whitespace_strings: Vec<String>,
    pub alpha_threshold: i32,
    pub filter_min: TextureFilter,
    pub filter_mag: TextureFilter,
    pub wrap_x: TextureWrap,
    pub wrap_y: TextureWrap,
    pub alias: bool,
    pub ignore_blank_images: bool,
    /// with fast = false packing takes an eternity, I have no idea why that wasn't the default before
    pub fast: bool,
    pub silent: bool,
    pub print_aliases: bool,
    pub combine_subdirectories: bool,
    pub ignore: bool,
    pub flatten_paths: bool,
    pub bleed: bool,
    pub bleed_iterations: i32,
    pub grid: bool,
    pub scale: Vec<f32>,
    pub scale_suffix: Vec<String>,
    pub scale_resampling: bool,
    /// A `null` read by `readFields` becomes the empty string (the only use of null, in `deleteOutput`, means "").
    pub atlas_extension: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            pot: true,
            multiple_of_four: false,
            padding_x: 2,
            padding_y: 2,
            edge_padding: true,
            duplicate_padding: false,
            rotation: false,
            min_width: 16,
            min_height: 16,
            max_width: 1024,
            max_height: 1024,
            square: false,
            strip_whitespace_x: false,
            strip_whitespace_y: false,
            strip_whitespace_center: false,
            ignored_whitespace_strings: Vec::new(),
            alpha_threshold: 0,
            filter_min: TextureFilter::nearest,
            filter_mag: TextureFilter::nearest,
            wrap_x: TextureWrap::clampToEdge,
            wrap_y: TextureWrap::clampToEdge,
            alias: true,
            ignore_blank_images: true,
            fast: true,
            silent: false,
            print_aliases: false,
            combine_subdirectories: false,
            ignore: false,
            flatten_paths: false,
            bleed: true,
            bleed_iterations: 2,
            grid: false,
            scale: vec![1.0],
            scale_suffix: vec![String::new()],
            scale_resampling: true,
            atlas_extension: ".aatls".into(),
        }
    }
}

impl Settings {
    pub fn copy(&self) -> Settings {
        self.clone()
    }

    pub fn get_scaled_pack_file_name(&self, pack_file_name: &str, scale_index: usize) -> String {
        let mut pack_file_name = pack_file_name.to_string();
        // Use suffix if not empty string.
        if !self.scale_suffix[scale_index].is_empty() {
            pack_file_name.push_str(&self.scale_suffix[scale_index]);
        } else {
            // Otherwise if scale != 1 or multiple scales, use subdirectory.
            let scale_value = self.scale[scale_index];
            if self.scale.len() != 1 {
                let s = if scale_value == scale_value as i32 as f32 { (scale_value as i32).to_string() } else { float_to_string(scale_value) };
                pack_file_name = format!("{s}/{pack_file_name}");
            }
        }
        pack_file_name
    }

    /// `json.readFields(settings, jsonData)` through the reflection descriptor.
    pub fn read_fields(&mut self, json: &mut Json, data: &arc_core::util::serialization::json_value::JsonValue) -> Result<(), Throwable> {
        let value = Value::obj(self.clone());
        json.read_fields(&value, data).map_err(|e| Throwable::runtime(e.to_string()))?;
        *self = Self::from_value(&value);
        Ok(())
    }

    /// The `Settings` held by a reflected object.
    pub fn from_value(value: &Value) -> Settings {
        value.as_obj().expect("NullPointerException").borrow().downcast_ref::<Settings>().expect("ClassCastException").clone()
    }
}

static TEXTURE_FILTER_CLASS: Class = Class::enumeration(
    "arc.graphics.Texture$TextureFilter",
    &["nearest", "linear", "mipMap", "mipMapNearestNearest", "mipMapLinearNearest", "mipMapNearestLinear", "mipMapLinearLinear"],
);
static TEXTURE_WRAP_CLASS: Class = Class::enumeration("arc.graphics.Texture$TextureWrap", &["mirroredRepeat", "clampToEdge", "repeat"]);
static STRING_ARRAY: Class = Class { kind: ClassKind::Array, component: Some(&r::STRING), ..Class::plain("[Ljava.lang.String;", Some(&r::OBJECT)) };
static FLOAT_ARRAY: Class = Class { kind: ClassKind::Array, component: Some(&r::FLOAT_P), ..Class::plain("[F", Some(&r::OBJECT)) };

const fn field(name: &'static str, type_: &'static Class) -> Field {
    Field { name, type_, generic_args: &[], modifiers: m::PUBLIC, deprecated: false, declaring_class: &SETTINGS_CLASS, static_access: None }
}

static SETTINGS_FIELDS: [Field; 36] = [
    field("pot", &r::BOOLEAN_P),
    field("multipleOfFour", &r::BOOLEAN_P),
    field("paddingX", &r::INT_P),
    field("paddingY", &r::INT_P),
    field("edgePadding", &r::BOOLEAN_P),
    field("duplicatePadding", &r::BOOLEAN_P),
    field("rotation", &r::BOOLEAN_P),
    field("minWidth", &r::INT_P),
    field("minHeight", &r::INT_P),
    field("maxWidth", &r::INT_P),
    field("maxHeight", &r::INT_P),
    field("square", &r::BOOLEAN_P),
    field("stripWhitespaceX", &r::BOOLEAN_P),
    field("stripWhitespaceY", &r::BOOLEAN_P),
    field("stripWhitespaceCenter", &r::BOOLEAN_P),
    field("ignoredWhitespaceStrings", &STRING_ARRAY),
    field("alphaThreshold", &r::INT_P),
    field("filterMin", &TEXTURE_FILTER_CLASS),
    field("filterMag", &TEXTURE_FILTER_CLASS),
    field("wrapX", &TEXTURE_WRAP_CLASS),
    field("wrapY", &TEXTURE_WRAP_CLASS),
    field("alias", &r::BOOLEAN_P),
    field("ignoreBlankImages", &r::BOOLEAN_P),
    field("fast", &r::BOOLEAN_P),
    field("silent", &r::BOOLEAN_P),
    field("printAliases", &r::BOOLEAN_P),
    field("combineSubdirectories", &r::BOOLEAN_P),
    field("ignore", &r::BOOLEAN_P),
    field("flattenPaths", &r::BOOLEAN_P),
    field("bleed", &r::BOOLEAN_P),
    field("bleedIterations", &r::INT_P),
    field("grid", &r::BOOLEAN_P),
    field("scale", &FLOAT_ARRAY),
    field("scaleSuffix", &STRING_ARRAY),
    field("scaleResampling", &r::BOOLEAN_P),
    field("atlasExtension", &r::STRING),
];

/// The `rt::reflect` descriptor of `TexturePacker.Settings`.
pub static SETTINGS_CLASS: Class = Class {
    interfaces: &[&r::CLONEABLE],
    fields: &SETTINGS_FIELDS,
    new_instance: Some(|| Value::obj(Settings::default())),
    ..Class::plain("arc.packer.TexturePacker$Settings", Some(&r::OBJECT))
};

fn strings_value(v: &[String]) -> Value {
    DynList::with_items(&STRING_ARRAY, v.iter().map(|s| Value::str(s)).collect())
}

fn list_items(value: &Value) -> Vec<Value> {
    value.as_obj().expect("NullPointerException").borrow().downcast_ref::<DynList>().expect("ClassCastException").items.clone()
}

fn value_str(value: &Value) -> String {
    match value {
        Value::Str(s) => s.to_string(),
        other => panic!("IllegalArgumentException: not a String: {}", other.to_java_string()),
    }
}

impl Reflect for Settings {
    fn get_class(&self) -> &'static Class {
        &SETTINGS_CLASS
    }

    fn get_field(&self, name: &str) -> Value {
        match name {
            "pot" => Value::Bool(self.pot),
            "multipleOfFour" => Value::Bool(self.multiple_of_four),
            "paddingX" => Value::Int(self.padding_x),
            "paddingY" => Value::Int(self.padding_y),
            "edgePadding" => Value::Bool(self.edge_padding),
            "duplicatePadding" => Value::Bool(self.duplicate_padding),
            "rotation" => Value::Bool(self.rotation),
            "minWidth" => Value::Int(self.min_width),
            "minHeight" => Value::Int(self.min_height),
            "maxWidth" => Value::Int(self.max_width),
            "maxHeight" => Value::Int(self.max_height),
            "square" => Value::Bool(self.square),
            "stripWhitespaceX" => Value::Bool(self.strip_whitespace_x),
            "stripWhitespaceY" => Value::Bool(self.strip_whitespace_y),
            "stripWhitespaceCenter" => Value::Bool(self.strip_whitespace_center),
            "ignoredWhitespaceStrings" => strings_value(&self.ignored_whitespace_strings),
            "alphaThreshold" => Value::Int(self.alpha_threshold),
            "filterMin" => Value::Enum(&TEXTURE_FILTER_CLASS, self.filter_min.ordinal()),
            "filterMag" => Value::Enum(&TEXTURE_FILTER_CLASS, self.filter_mag.ordinal()),
            "wrapX" => Value::Enum(&TEXTURE_WRAP_CLASS, self.wrap_x.ordinal()),
            "wrapY" => Value::Enum(&TEXTURE_WRAP_CLASS, self.wrap_y.ordinal()),
            "alias" => Value::Bool(self.alias),
            "ignoreBlankImages" => Value::Bool(self.ignore_blank_images),
            "fast" => Value::Bool(self.fast),
            "silent" => Value::Bool(self.silent),
            "printAliases" => Value::Bool(self.print_aliases),
            "combineSubdirectories" => Value::Bool(self.combine_subdirectories),
            "ignore" => Value::Bool(self.ignore),
            "flattenPaths" => Value::Bool(self.flatten_paths),
            "bleed" => Value::Bool(self.bleed),
            "bleedIterations" => Value::Int(self.bleed_iterations),
            "grid" => Value::Bool(self.grid),
            "scale" => DynList::with_items(&FLOAT_ARRAY, self.scale.iter().map(|f| Value::Float(*f)).collect()),
            "scaleSuffix" => strings_value(&self.scale_suffix),
            "scaleResampling" => Value::Bool(self.scale_resampling),
            "atlasExtension" => Value::str(&self.atlas_extension),
            _ => panic!("IllegalArgumentException: no field {name} in arc.packer.TexturePacker$Settings"),
        }
    }

    fn set_field(&mut self, name: &str, value: Value) {
        let b = |v: &Value| match v {
            Value::Bool(b) => *b,
            other => panic!("IllegalArgumentException: not a boolean: {}", other.to_java_string()),
        };
        let i = |v: &Value| v.to_int().unwrap_or_else(|| panic!("IllegalArgumentException: not an int: {}", v.to_java_string()));
        let e = |v: &Value| match v {
            Value::Enum(_, o) => *o as usize,
            other => panic!("IllegalArgumentException: not an enum: {}", other.to_java_string()),
        };
        match name {
            "pot" => self.pot = b(&value),
            "multipleOfFour" => self.multiple_of_four = b(&value),
            "paddingX" => self.padding_x = i(&value),
            "paddingY" => self.padding_y = i(&value),
            "edgePadding" => self.edge_padding = b(&value),
            "duplicatePadding" => self.duplicate_padding = b(&value),
            "rotation" => self.rotation = b(&value),
            "minWidth" => self.min_width = i(&value),
            "minHeight" => self.min_height = i(&value),
            "maxWidth" => self.max_width = i(&value),
            "maxHeight" => self.max_height = i(&value),
            "square" => self.square = b(&value),
            "stripWhitespaceX" => self.strip_whitespace_x = b(&value),
            "stripWhitespaceY" => self.strip_whitespace_y = b(&value),
            "stripWhitespaceCenter" => self.strip_whitespace_center = b(&value),
            "ignoredWhitespaceStrings" => self.ignored_whitespace_strings = list_items(&value).iter().map(value_str).collect(),
            "alphaThreshold" => self.alpha_threshold = i(&value),
            "filterMin" => self.filter_min = TextureFilter::values()[e(&value)],
            "filterMag" => self.filter_mag = TextureFilter::values()[e(&value)],
            "wrapX" => self.wrap_x = TextureWrap::values()[e(&value)],
            "wrapY" => self.wrap_y = TextureWrap::values()[e(&value)],
            "alias" => self.alias = b(&value),
            "ignoreBlankImages" => self.ignore_blank_images = b(&value),
            "fast" => self.fast = b(&value),
            "silent" => self.silent = b(&value),
            "printAliases" => self.print_aliases = b(&value),
            "combineSubdirectories" => self.combine_subdirectories = b(&value),
            "ignore" => self.ignore = b(&value),
            "flattenPaths" => self.flatten_paths = b(&value),
            "bleed" => self.bleed = b(&value),
            "bleedIterations" => self.bleed_iterations = i(&value),
            "grid" => self.grid = b(&value),
            "scale" => {
                self.scale = list_items(&value)
                    .iter()
                    .map(|v| match v {
                        Value::Float(f) => *f,
                        other => panic!("IllegalArgumentException: not a float: {}", other.to_java_string()),
                    })
                    .collect()
            }
            "scaleSuffix" => self.scale_suffix = list_items(&value).iter().map(value_str).collect(),
            "scaleResampling" => self.scale_resampling = b(&value),
            "atlasExtension" => {
                self.atlas_extension = match &value {
                    Value::Null => String::new(),
                    v => value_str(v),
                }
            }
            _ => panic!("IllegalArgumentException: no field {name} in arc.packer.TexturePacker$Settings"),
        }
    }
}
