// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/PixmapPacker.java

//! Packs `Pixmap pixmaps` into one or more `Page pages` to generate an atlas of pixmap instances. Provides means to
//! directly convert the pixmap atlas to a `TextureAtlas`. The packer supports padding and border pixel duplication,
//! specified during construction. The packer supports incremental inserts and updates of TextureAtlases generated with this
//! class. How bin packing is performed can be customized via `PackStrategy`.
//!
//! All methods can be called from any thread unless otherwise noted.
//!
//! One-off usage:
//!
//! ```text
//! // 512x512 pixel pages, RGB565 format, 2 pixels of padding, border duplication
//! PixmapPacker packer = new PixmapPacker(512, 512, Format.RGB565, 2, true);
//! packer.pack(&quot;First Pixmap&quot;, pixmap1);
//! packer.pack(&quot;Second Pixmap&quot;, pixmap2);
//! TextureAtlas atlas = packer.generateTextureAtlas(TextureFilter.Nearest, TextureFilter.Nearest, false);
//! packer.dispose();
//! // ...
//! atlas.dispose();
//! ```
//!
//! With this usage pattern, disposing the packer will not dispose any pixmaps used by the texture atlas. The texture atlas must
//! also be disposed when no longer needed.
//!
//! Incremental texture atlas usage:
//!
//! ```text
//! // 512x512 pixel pages, RGB565 format, 2 pixels of padding, no border duplication
//! PixmapPacker packer = new PixmapPacker(512, 512, Format.RGB565, 2, false);
//! TextureAtlas atlas = new TextureAtlas();
//!
//! // potentially on a separate thread, e.g. downloading thumbnails
//! packer.pack(&quot;thumbnail&quot;, thumbnail);
//!
//! // on the rendering thread, every frame
//! packer.updateTextureAtlas(atlas, TextureFilter.Linear, TextureFilter.Linear, false);
//!
//! // once the atlas is no longer needed, make sure you get the final additions. This might
//! // be more elaborate depending on your threading model.
//! packer.updateTextureAtlas(atlas, TextureFilter.Linear, TextureFilter.Linear, false);
//! // ...
//! atlas.dispose();
//! ```
//!
//! Pixmap-only usage:
//!
//! ```text
//! PixmapPacker packer = new PixmapPacker(512, 512, Format.RGB565, 2, true);
//! packer.pack(&quot;First Pixmap&quot;, pixmap1);
//! packer.pack(&quot;Second Pixmap&quot;, pixmap2);
//!
//! // do something interesting with the resulting pages
//! for (Page page : packer.getPages()) {
//! }
//!
//! packer.dispose();
//! ```
//! @author mzechner
//! @author Nathan Sweet
//! @author Rob Rendell
//!
//! Port notes: the `synchronized` methods take `&mut self` (a packer shared between threads goes behind a `Mutex`). The page
//! subclasses (`GuillotinePage`, `SkylinePage`) are [`PageKind`] data on [`Page`]. `pack` returns a copy of the stored rect.
//! The texture of a page owns a shared view of the page image (`Pixmap::share`), so the anonymous `Texture` subclass that also
//! disposes the image is not needed: the pixels are freed with the last owner.

use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::pixmap_region::PixmapRegion;
use super::texture_atlas::{AtlasRegion, TextureAtlas};
use super::texture_region::TextureRegion;
use crate::graphics::color::{clearRgba, Color};
use crate::graphics::gl::pixmap_texture_data::PixmapTextureData;
use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::Pixmap;
use crate::graphics::texture::{Texture, TextureFilter};
use crate::math::geom::rect::Rect;
use crate::rt::nio_typed::Buffer;
use crate::struct_::ordered_map::OrderedMap;
use crate::struct_::seq::Seq;

/// Choose the page and location for each rectangle.
pub trait PackStrategy {
    fn sort(&self, images: &mut Seq<PixmapRegion>);

    /// Returns the page the rectangle should be placed in and modifies the specified rectangle position.
    fn pack(&self, packer: &mut PixmapPacker, name: Option<&str>, rect: &mut Rect) -> usize;
}

#[derive(Clone, Debug)]
pub struct PixmapPackerRect {
    pub rect: Rect,
    pub splits: Option<[i32; 4]>,
    pub pads: Option<[i32; 4]>,
    pub offset_x: i32,
    pub offset_y: i32,
    pub original_width: i32,
    pub original_height: i32,
}

impl PixmapPackerRect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        PixmapPackerRect {
            rect: Rect::new(x as f32, y as f32, width as f32, height as f32),
            splits: None,
            pads: None,
            offset_x: 0,
            offset_y: 0,
            original_width: width,
            original_height: height,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_offset(x: i32, y: i32, width: i32, height: i32, left: i32, top: i32, original_width: i32, original_height: i32) -> Self {
        PixmapPackerRect {
            rect: Rect::new(x as f32, y as f32, width as f32, height as f32),
            splits: None,
            pads: None,
            offset_x: left,
            offset_y: top,
            original_width,
            original_height,
        }
    }
}

impl Deref for PixmapPackerRect {
    type Target = Rect;

    fn deref(&self) -> &Rect {
        &self.rect
    }
}

impl DerefMut for PixmapPackerRect {
    fn deref_mut(&mut self) -> &mut Rect {
        &mut self.rect
    }
}

/// A node of a `GuillotineStrategy` page.
#[derive(Default)]
pub struct Node {
    pub rect: Rect,
    pub left_child: Option<Box<Node>>,
    pub right_child: Option<Box<Node>>,
    pub full: bool,
}

/// A row of a `SkylineStrategy` page.
#[derive(Clone, Copy, Debug, Default)]
pub struct Row {
    pub x: i32,
    pub y: i32,
    pub height: i32,
}

/// The data of the `Page` subclasses.
pub enum PageKind {
    /// A plain `Page`.
    Plain,
    /// `GuillotineStrategy.GuillotinePage`
    Guillotine { root: Node },
    /// `SkylineStrategy.SkylinePage`
    Skyline { rows: Seq<Row> },
}

/// @author mzechner
/// @author Nathan Sweet
/// @author Rob Rendell
pub struct Page {
    pub added_rects: Seq<String>,
    pub rects: OrderedMap<String, PixmapPackerRect>,
    pub image: Pixmap,
    pub texture: Option<Rc<Texture>>,
    pub dirty: bool,
    pub kind: PageKind,
}

impl Page {
    /// Creates a new page filled with the color provided by the `PixmapPacker#getTransparentColor()`
    pub fn new(packer: &PixmapPacker) -> Self {
        let mut image = Pixmap::new(packer.page_width, packer.page_height);
        let transparent_color = packer.get_transparent_color();
        if transparent_color.rgba() != 0 {
            image.fill(transparent_color.rgba());
        }
        Page { added_rects: Seq::new(), rects: OrderedMap::new(), image, texture: None, dirty: false, kind: PageKind::Plain }
    }

    /// `Page(Pixmap pixmap)`
    pub fn new_pixmap(pixmap: Pixmap) -> Self {
        Page { added_rects: Seq::new(), rects: OrderedMap::new(), image: pixmap, texture: None, dirty: false, kind: PageKind::Plain }
    }

    fn guillotine_root(packer: &PixmapPacker) -> Node {
        let mut root = Node::default();
        root.rect.x = packer.padding as f32;
        root.rect.y = packer.padding as f32;
        root.rect.width = (packer.page_width - packer.padding * 2) as f32;
        root.rect.height = (packer.page_height - packer.padding * 2) as f32;
        root
    }

    /// `new GuillotinePage(PixmapPacker packer)`
    pub fn new_guillotine(packer: &PixmapPacker) -> Self {
        let mut p = Self::new(packer);
        p.kind = PageKind::Guillotine { root: Self::guillotine_root(packer) };
        p
    }

    /// `new GuillotinePage(PixmapPacker packer, Pixmap base)`
    pub fn new_guillotine_base(packer: &PixmapPacker, base: Pixmap) -> Self {
        let mut p = Self::new_pixmap(base);
        p.kind = PageKind::Guillotine { root: Self::guillotine_root(packer) };
        p
    }

    /// `new SkylinePage(PixmapPacker packer)`
    pub fn new_skyline(packer: &PixmapPacker) -> Self {
        let mut p = Self::new(packer);
        p.kind = PageKind::Skyline { rows: Seq::new() };
        p
    }

    pub fn set_dirty(&mut self, dirty: bool) {
        self.dirty = dirty;
    }

    /// Returns the Pixmap for this page.
    pub fn get_pixmap(&self) -> &Pixmap {
        &self.image
    }

    /// Returns the rectangles for the packed images on this page.
    pub fn get_rects(&self) -> &OrderedMap<String, PixmapPackerRect> {
        &self.rects
    }

    /// Returns the texture for this page, or null if the texture has not been created.
    pub fn get_texture(&self) -> Option<&Rc<Texture>> {
        self.texture.as_ref()
    }

    /// Creates the texture if it has not been created, else reuploads the entire page pixmap to the texture if the pixmap has
    /// changed since this method was last called.
    /// @return true if the texture was created or reuploaded.
    pub fn update_texture(&mut self, min_filter: TextureFilter, mag_filter: TextureFilter, use_mip_maps: bool) -> bool {
        match &self.texture {
            Some(texture) => {
                if !self.dirty {
                    return false;
                }
                let data = texture.get_texture_data().take();
                if let Some(data) = data {
                    texture.load(data);
                }
            }
            None => {
                let texture = Rc::new(Texture::new_data(Box::new(PixmapTextureData::new(self.image.share(), use_mip_maps, false))));
                texture.set_filter_min_mag(min_filter, mag_filter);
                self.texture = Some(texture);
            }
        }
        self.dirty = false;
        true
    }
}

pub struct PixmapPacker {
    pub pages: Seq<Page>,
    pub pack_to_texture: bool,
    pub disposed: bool,
    pub page_width: i32,
    pub page_height: i32,
    pub padding: i32,
    pub allow_multiple_pages: bool,
    pub duplicate_border: bool,
    pub strip_whitespace_x: bool,
    pub strip_whitespace_y: bool,
    transparent_color: Color,
    pack_strategy: Rc<dyn PackStrategy>,
}

impl PixmapPacker {
    /// Uses `GuillotineStrategy`.
    /// @see PixmapPacker#PixmapPacker(int, int, int, boolean, boolean, boolean, PackStrategy)
    pub fn new(page_width: i32, page_height: i32, padding: i32, duplicate_border: bool) -> Self {
        Self::new_full(page_width, page_height, padding, duplicate_border, false, false, Rc::new(GuillotineStrategy::default()))
    }

    /// @see PixmapPacker#PixmapPacker(int, int, int, boolean, boolean, boolean, PackStrategy)
    pub fn new_strategy(page_width: i32, page_height: i32, padding: i32, duplicate_border: bool, pack_strategy: Rc<dyn PackStrategy>) -> Self {
        Self::new_full(page_width, page_height, padding, duplicate_border, false, false, pack_strategy)
    }

    /// Creates a new ImagePacker which will insert all supplied pixmaps into one or more `pageWidth` by
    /// `pageHeight` pixmaps using the specified strategy.
    /// @param padding the number of blank pixels to insert between pixmaps.
    /// @param duplicateBorder duplicate the border pixels of the inserted images to avoid seams when rendering with bi-linear
    /// filtering on.
    /// @param stripWhitespaceX strip whitespace in x axis
    /// @param stripWhitespaceY strip whitespace in y axis
    #[allow(clippy::too_many_arguments)]
    pub fn new_full(
        page_width: i32,
        page_height: i32,
        padding: i32,
        duplicate_border: bool,
        strip_whitespace_x: bool,
        strip_whitespace_y: bool,
        pack_strategy: Rc<dyn PackStrategy>,
    ) -> Self {
        PixmapPacker {
            pages: Seq::new(),
            pack_to_texture: false,
            disposed: false,
            page_width,
            page_height,
            padding,
            allow_multiple_pages: true,
            duplicate_border,
            strip_whitespace_x,
            strip_whitespace_y,
            transparent_color: Color::rgbaf(0.0, 0.0, 0.0, 0.0),
            pack_strategy,
        }
    }

    pub fn set_allow_multiple_pages(&mut self, allow_multiple_pages: bool) {
        self.allow_multiple_pages = allow_multiple_pages;
    }

    /// Sorts the images to the optimzal order they should be packed. Some packing strategies rely heavily on the images being
    /// sorted.
    pub fn sort(&self, images: &mut Seq<PixmapRegion>) {
        self.pack_strategy.sort(images);
    }

    /// Inserts the pixmap without a name. It cannot be looked up by name.
    /// @see #pack(String, Pixmap)
    pub fn pack(&mut self, image: &Pixmap) -> Option<PixmapPackerRect> {
        self.pack_named(None, image)
    }

    /// Inserts the pixmap. If name was not null, you can later retrieve the image's position in the output image via
    /// `getRect(String)`.
    /// @param name If null, the image cannot be looked up by name.
    /// @return Rectangle describing the area the pixmap was rendered to.
    /// @throws ArcRuntimeException in case the image did not fit due to the page size being too small or providing a duplicate
    /// name.
    pub fn pack_named(&mut self, name: Option<&str>, image: &Pixmap) -> Option<PixmapPackerRect> {
        self.pack_region(name, &PixmapRegion::new(image))
    }

    /// `pack(String name, PixmapRegion image)`
    pub fn pack_region(&mut self, name: Option<&str>, image: &PixmapRegion) -> Option<PixmapPackerRect> {
        self.pack_full(name, image, None, None)
    }

    fn find_rect(&self, name: &str) -> Option<(usize, PixmapPackerRect)> {
        self.pages.iter().enumerate().find_map(|(i, p)| p.rects.get(&name.to_string()).map(|r| (i, r.clone())))
    }

    fn store(&mut self, page: usize, name: Option<&str>, rect: &PixmapPackerRect) {
        if let Some(name) = name {
            let p = &mut self.pages.items[page];
            p.rects.put(name.to_string(), rect.clone());
            p.added_rects.add(name.to_string());
        }
    }

    /// Reserves a blank region of the given size. (Java: `pack(String name, int width, int height)`)
    pub fn pack_size(&mut self, name: Option<&str>, width: i32, height: i32) -> Option<PixmapPackerRect> {
        if self.disposed {
            return None;
        }

        let mut prev: Option<(usize, PixmapPackerRect)> = None;
        if let Some(name) = name {
            if let Some((page, stored)) = self.find_rect(name) {
                if stored.width as i32 == width && stored.height as i32 == height {
                    prev = Some((page, stored));
                }
            }
        }

        let mut rect = PixmapPackerRect::new(0, 0, width, height);
        if rect.width > self.page_width as f32 || rect.height > self.page_height as f32 {
            match name {
                None => panic!("ArcRuntimeException: Page size too small for pixmap."),
                Some(name) => panic!("ArcRuntimeException: Page size too small for pixmap: {name}"),
            }
        }

        match prev {
            Some((page_index, prev)) => {
                rect = prev;
                let page = &mut self.pages.items[page_index];
                page.dirty = true;
                for y in rect.y as i32..rect.y as i32 + rect.height as i32 {
                    for x in rect.x as i32..rect.x as i32 + rect.width as i32 {
                        page.image.set_raw(x, y, clearRgba());
                    }
                }
            }
            None => {
                let strategy = self.pack_strategy.clone();
                let page = strategy.pack(self, name, &mut rect.rect);
                self.store(page, name, &rect);
            }
        }

        Some(rect)
    }

    /// `pack(@Nullable String name, PixmapRegion image, int[] splits, int[] pads)`
    pub fn pack_full(
        &mut self,
        name: Option<&str>,
        image: &PixmapRegion,
        splits: Option<[i32; 4]>,
        pads: Option<[i32; 4]>,
    ) -> Option<PixmapPackerRect> {
        if self.disposed {
            return None;
        }

        //store previous rect to replace it; this saves space
        let mut prev: Option<(usize, PixmapPackerRect)> = None;
        if let Some(name) = name {
            if let Some((page, next)) = self.find_rect(name) {
                if next.width as i32 == image.width && next.height as i32 == image.height {
                    prev = Some((page, next));
                }
            }
        }

        let is_patch = name.is_some_and(|n| n.ends_with(".9"));

        let mut rect;
        let mut image = PixmapRegion::new_area(&image.pixmap, image.x, image.y, image.width, image.height);
        let mut pixmap_to_dispose: Option<Pixmap> = None;
        if is_patch && splits.is_none() {
            rect = PixmapPackerRect::new(0, 0, image.width - 2, image.height - 2);
            let mut p = Pixmap::new(image.width - 2, image.height - 2);
            rect.splits = Self::get_splits(&image);
            rect.pads = Self::get_pads(&image, rect.splits);
            p.draw_region_area(&image, 0, 0, 1, 1, image.width - 1, image.height - 1);
            image = PixmapRegion::new(&p);
            pixmap_to_dispose = Some(p);
        } else {
            rect = PixmapPackerRect::new(0, 0, image.width, image.height);
            rect.splits = splits;
            rect.pads = pads;
        }

        let name: Option<String> = match name {
            Some(n) if is_patch => Some(n.split('.').next().unwrap_or("").to_string()),
            other => other.map(str::to_string),
        };

        if rect.width > self.page_width as f32 || rect.height > self.page_height as f32 {
            match &name {
                None => panic!("ArcRuntimeException: Page size too small for pixmap."),
                Some(name) => panic!("ArcRuntimeException: Page size too small for pixmap: {name}"),
            }
        }

        //try to use the old rect if possible
        let page_index = match prev {
            Some((page_index, prev)) if !is_patch => {
                rect = prev;
                page_index
            }
            _ => {
                let strategy = self.pack_strategy.clone();
                let page = strategy.pack(self, name.as_deref(), &mut rect.rect);
                self.store(page, name.as_deref(), &rect);
                page
            }
        };

        let (rect_x, rect_y, rect_width, rect_height) = (rect.x as i32, rect.y as i32, rect.width as i32, rect.height as i32);

        let pack_to_texture = self.pack_to_texture;
        let duplicate_border = self.duplicate_border;
        let page = &mut self.pages.items[page_index];
        match &page.texture {
            Some(texture) if pack_to_texture && !duplicate_border && !page.dirty => {
                //TODO this will not work correctly since the pixmap is only a region!
                texture.bind();
                Gl::tex_sub_image2d(
                    texture.gl_target,
                    0,
                    rect_x,
                    rect_y,
                    rect_width,
                    rect_height,
                    image.pixmap.get_gl_format(),
                    image.pixmap.get_gl_type(),
                    Some(&image.pixmap.pixels as &dyn Buffer),
                );
            }
            _ => page.dirty = true,
        }

        page.image.draw_region_at(&image, rect_x, rect_y);

        if duplicate_border {
            let (image_width, image_height) = (image.width, image.height);
            // Copy corner pixels to fill corners of the padding.
            page.image.draw_region_full(&image, 0, 0, 1, 1, rect_x - 1, rect_y - 1, 1, 1);
            page.image.draw_region_full(&image, image_width - 1, 0, 1, 1, rect_x + rect_width, rect_y - 1, 1, 1);
            page.image.draw_region_full(&image, 0, image_height - 1, 1, 1, rect_x - 1, rect_y + rect_height, 1, 1);
            page.image.draw_region_full(&image, image_width - 1, image_height - 1, 1, 1, rect_x + rect_width, rect_y + rect_height, 1, 1);
            // Copy edge pixels into padding.
            page.image.draw_region_full(&image, 0, 0, image_width, 1, rect_x, rect_y - 1, rect_width, 1);
            page.image.draw_region_full(&image, 0, image_height - 1, image_width, 1, rect_x, rect_y + rect_height, rect_width, 1);
            page.image.draw_region_full(&image, 0, 0, 1, image_height, rect_x - 1, rect_y, 1, rect_height);
            page.image.draw_region_full(&image, image_width - 1, 0, 1, image_height, rect_x + rect_width, rect_y, 1, rect_height);
        }

        if let Some(mut p) = pixmap_to_dispose {
            p.dispose();
        }

        Some(rect)
    }

    /// @return the `Page` instances created so far. If multiple threads are accessing the packer, iterating over the pages
    /// must be done only after synchronizing on the packer.
    pub fn get_pages(&self) -> &Seq<Page> {
        &self.pages
    }

    /// @param name the name of the image
    /// @return the rectangle for the image in the page it's stored in or null
    pub fn get_rect(&self, name: &str) -> Option<PixmapPackerRect> {
        self.find_rect(name).map(|(_, r)| r)
    }

    /// @param name the name of the image
    /// @return the pixmap region for the image in the page it's stored in or null
    pub fn get_region(&self, name: &str) -> Option<PixmapRegion> {
        for page in self.pages.iter() {
            if let Some(rect) = page.rects.get(&name.to_string()) {
                return Some(PixmapRegion::new_area(page.get_pixmap(), rect.x as i32, rect.y as i32, rect.width as i32, rect.height as i32));
            }
        }
        None
    }

    /// @param name the name of the image
    /// @return the page the image is stored in or null (Java: `getPage(String name)`, as an index)
    pub fn get_page(&self, name: &str) -> Option<usize> {
        self.find_rect(name).map(|(i, _)| i)
    }

    /// Returns the index of the page containing the given packed rectangle.
    /// @param name the name of the image
    /// @return the index of the page the image is stored in or -1
    pub fn get_page_index(&self, name: &str) -> i32 {
        self.find_rect(name).map_or(-1, |(i, _)| i as i32)
    }

    /// Disposes any pixmap pages which don't have a texture. Page pixmaps that have a texture will not be disposed until their
    /// texture is disposed.
    pub fn dispose(&mut self) {
        for page in self.pages.items.iter_mut() {
            if page.texture.is_none() {
                page.image.dispose();
            }
        }
        self.disposed = true;
    }

    /// Disposes all pages, regardless of whether they have a texture.
    pub fn force_dispose(&mut self) {
        for page in self.pages.items.iter_mut() {
            page.image.dispose();
        }
        self.disposed = true;
    }

    /// Generates a new `TextureAtlas` from the pixmaps inserted so far. After calling this method, disposing the packer will
    /// no longer dispose the page pixmaps.
    pub fn generate_texture_atlas(&mut self, min_filter: TextureFilter, mag_filter: TextureFilter, use_mip_maps: bool) -> TextureAtlas {
        let atlas = TextureAtlas::new();
        self.update_texture_atlas_clear(&atlas, min_filter, mag_filter, use_mip_maps, true);
        atlas
    }

    /// Updates the `TextureAtlas`, adding any new `Pixmap` instances packed since the last call to this method. This
    /// can be used to insert Pixmap instances on a separate thread via `pack(String, Pixmap)` and update the TextureAtlas
    /// on the rendering thread. This method must be called on the rendering thread. After calling this method, disposing the
    /// packer will no longer dispose the page pixmaps. Has useIndexes on by default so as to keep backwards compatibility
    pub fn update_texture_atlas(&mut self, atlas: &TextureAtlas, min_filter: TextureFilter, mag_filter: TextureFilter, use_mip_maps: bool) {
        self.update_texture_atlas_clear(atlas, min_filter, mag_filter, use_mip_maps, true);
    }

    /// Updates the `TextureAtlas`, adding any new `Pixmap` instances packed since the last call to this method. This
    /// can be used to insert Pixmap instances on a separate thread via `pack(String, Pixmap)` and update the TextureAtlas
    /// on the rendering thread. This method must be called on the rendering thread. After calling this method, disposing the
    /// packer will no longer dispose the page pixmaps.
    pub fn update_texture_atlas_clear(
        &mut self,
        atlas: &TextureAtlas,
        min_filter: TextureFilter,
        mag_filter: TextureFilter,
        use_mip_maps: bool,
        clear_rects: bool,
    ) {
        self.update_page_textures(min_filter, mag_filter, use_mip_maps);
        for page in self.pages.items.iter_mut() {
            if page.added_rects.size() > 0 {
                let texture = page.texture.clone().unwrap();
                for name in page.added_rects.iter() {
                    let rect = page.rects.get(name).unwrap();
                    let mut data = AtlasRegion { name: name.clone(), ..AtlasRegion::default() };
                    if rect.splits.is_some() {
                        data.splits = rect.splits;
                        data.pads = rect.pads;
                    }
                    data.offset_x.set(rect.offset_x as f32);
                    data.offset_y.set((rect.original_height as f32 - rect.height - rect.offset_y as f32) as i32 as f32);
                    let mut region = AtlasRegion::new_texture(&texture, rect.x as i32, rect.y as i32, rect.width as i32, rect.height as i32, data);
                    if let Some(a) = region.atlas.as_mut().and_then(Rc::get_mut) {
                        a.original_width = rect.original_width;
                        a.original_height = rect.original_height;
                    }
                    atlas.put_region(name, region);
                }
                if clear_rects {
                    page.added_rects.clear();
                }
                atlas.add_texture_ref(&texture);
            }
        }
    }

    /// Calls `Page#updateTexture(TextureFilter, TextureFilter, boolean) updateTexture` for each page and adds a region to
    /// the specified array for each page texture.
    pub fn update_texture_regions(&mut self, regions: &mut Seq<TextureRegion>, min_filter: TextureFilter, mag_filter: TextureFilter, use_mip_maps: bool) {
        self.update_page_textures(min_filter, mag_filter, use_mip_maps);
        while regions.size() < self.pages.size() {
            let t = self.pages.get(regions.size()).texture.clone().unwrap();
            regions.add(TextureRegion::new_texture(&t));
        }
    }

    /// Calls `Page#updateTexture(TextureFilter, TextureFilter, boolean) updateTexture` for each page.
    pub fn update_page_textures(&mut self, min_filter: TextureFilter, mag_filter: TextureFilter, use_mip_maps: bool) {
        for page in self.pages.items.iter_mut() {
            page.update_texture(min_filter, mag_filter, use_mip_maps);
        }
    }

    pub fn get_page_width(&self) -> i32 {
        self.page_width
    }

    pub fn set_page_width(&mut self, page_width: i32) {
        self.page_width = page_width;
    }

    pub fn get_page_height(&self) -> i32 {
        self.page_height
    }

    pub fn set_page_height(&mut self, page_height: i32) {
        self.page_height = page_height;
    }

    pub fn get_padding(&self) -> i32 {
        self.padding
    }

    pub fn set_padding(&mut self, padding: i32) {
        self.padding = padding;
    }

    pub fn get_duplicate_border(&self) -> bool {
        self.duplicate_border
    }

    pub fn set_duplicate_border(&mut self, duplicate_border: bool) {
        self.duplicate_border = duplicate_border;
    }

    pub fn get_pack_to_texture(&self) -> bool {
        self.pack_to_texture
    }

    /// If true, when a pixmap is packed to a page that has a texture, the portion of the texture where the pixmap was packed is
    /// updated using glTexSubImage2D. Note if packing many pixmaps, this may be slower than reuploading the whole texture. This
    /// setting is ignored if `getDuplicateBorder()` is true.
    pub fn set_pack_to_texture(&mut self, pack_to_texture: bool) {
        self.pack_to_texture = pack_to_texture;
    }

    /// @return the default `color` of the whole `Page`
    pub fn get_transparent_color(&self) -> &Color {
        &self.transparent_color
    }

    /// Sets the default `color` of the whole `Page`
    /// @param color The new color
    pub fn set_transparent_color(&mut self, color: &Color) {
        self.transparent_color = *color;
    }

    fn get_splits(raster: &PixmapRegion) -> Option<[i32; 4]> {
        let mut start_x = Self::get_split_point(raster, 1, 0, true, true);
        let mut end_x = Self::get_split_point(raster, start_x, 0, false, true);
        let mut start_y = Self::get_split_point(raster, 0, 1, true, false);
        let mut end_y = Self::get_split_point(raster, 0, start_y, false, false);

        // Ensure pixels after the end are not invalid.
        Self::get_split_point(raster, end_x + 1, 0, true, true);
        Self::get_split_point(raster, 0, end_y + 1, true, false);

        // No splits, or all splits.
        if start_x == 0 && end_x == 0 && start_y == 0 && end_y == 0 {
            return None;
        }

        // Subtraction here is because the coordinates were computed before the 1px border was stripped.
        if start_x != 0 {
            start_x -= 1;
            end_x = raster.width - 2 - (end_x - 1);
        } else {
            // If no start point was ever found, we assume full stretch.
            end_x = raster.width - 2;
        }
        if start_y != 0 {
            start_y -= 1;
            end_y = raster.height - 2 - (end_y - 1);
        } else {
            // If no start point was ever found, we assume full stretch.
            end_y = raster.height - 2;
        }

        Some([start_x, end_x, start_y, end_y])
    }

    fn get_pads(raster: &PixmapRegion, splits: Option<[i32; 4]>) -> Option<[i32; 4]> {
        let bottom = raster.height - 1;
        let right = raster.width - 1;

        let mut start_x = Self::get_split_point(raster, 1, bottom, true, true);
        let mut start_y = Self::get_split_point(raster, right, 1, true, false);

        // No need to hunt for the end if a start was never found.
        let mut end_x = 0;
        let mut end_y = 0;
        if start_x != 0 {
            end_x = Self::get_split_point(raster, start_x + 1, bottom, false, true);
        }
        if start_y != 0 {
            end_y = Self::get_split_point(raster, right, start_y + 1, false, false);
        }

        // Ensure pixels after the end are not invalid.
        Self::get_split_point(raster, end_x + 1, bottom, true, true);
        Self::get_split_point(raster, right, end_y + 1, true, false);

        // No pads.
        if start_x == 0 && end_x == 0 && start_y == 0 && end_y == 0 {
            return None;
        }

        // -2 here is because the coordinates were computed before the 1px border was stripped.
        if start_x == 0 && end_x == 0 {
            start_x = -1;
            end_x = -1;
        } else if start_x > 0 {
            start_x -= 1;
            end_x = raster.width - 2 - (end_x - 1);
        } else {
            // If no start point was ever found, we assume full stretch.
            end_x = raster.width - 2;
        }
        if start_y == 0 && end_y == 0 {
            start_y = -1;
            end_y = -1;
        } else if start_y > 0 {
            start_y -= 1;
            end_y = raster.height - 2 - (end_y - 1);
        } else {
            // If no start point was ever found, we assume full stretch.
            end_y = raster.height - 2;
        }

        let pads = [start_x, end_x, start_y, end_y];

        if splits == Some(pads) {
            return None;
        }

        Some(pads)
    }

    fn get_split_point(raster: &PixmapRegion, start_x: i32, start_y: i32, start_point: bool, x_axis: bool) -> i32 {
        let mut next = if x_axis { start_x } else { start_y };
        let end = if x_axis { raster.width } else { raster.height };
        let break_a = if start_point { 255 } else { 0 };

        let mut x = start_x;
        let mut y = start_y;
        while next != end {
            if x_axis {
                x = next;
            } else {
                y = next;
            }

            let a = raster.get_a(x, y);
            if a == break_a {
                return next;
            }

            next += 1;
        }

        0
    }
}

/// Does bin packing by inserting to the right or below previously packed rectangles. This is good at packing arbitrarily sized
/// images.
/// @author mzechner
/// @author Nathan Sweet
/// @author Rob Rendell
#[derive(Default)]
pub struct GuillotineStrategy {
    pub full: bool,
}

impl GuillotineStrategy {
    fn insert<'a>(node: &'a mut Node, rect: &Rect) -> Option<&'a mut Node> {
        if !node.full && node.left_child.is_some() && node.right_child.is_some() {
            let Node { left_child, right_child, .. } = node;
            match Self::insert(left_child.as_mut().unwrap(), rect) {
                Some(new_node) => Some(new_node),
                None => Self::insert(right_child.as_mut().unwrap(), rect),
            }
        } else {
            if node.full {
                return None;
            }
            if node.rect.width == rect.width && node.rect.height == rect.height {
                return Some(node);
            }
            if node.rect.width < rect.width || node.rect.height < rect.height {
                return None;
            }

            let mut left = Node::default();
            let mut right = Node::default();

            let delta_width = node.rect.width as i32 - rect.width as i32;
            let delta_height = node.rect.height as i32 - rect.height as i32;
            if delta_width > delta_height {
                left.rect.x = node.rect.x;
                left.rect.y = node.rect.y;
                left.rect.width = rect.width;
                left.rect.height = node.rect.height;

                right.rect.x = node.rect.x + rect.width;
                right.rect.y = node.rect.y;
                right.rect.width = node.rect.width - rect.width;
                right.rect.height = node.rect.height;
            } else {
                left.rect.x = node.rect.x;
                left.rect.y = node.rect.y;
                left.rect.width = node.rect.width;
                left.rect.height = rect.height;

                right.rect.x = node.rect.x;
                right.rect.y = node.rect.y + rect.height;
                right.rect.width = node.rect.width;
                right.rect.height = node.rect.height - rect.height;
            }
            node.left_child = Some(Box::new(left));
            node.right_child = Some(Box::new(right));

            Self::insert(node.left_child.as_mut().unwrap(), rect)
        }
    }
}

impl PackStrategy for GuillotineStrategy {
    fn sort(&self, pixmaps: &mut Seq<PixmapRegion>) {
        pixmaps.sort_by(crate::util::structs::Structs::comparing_int(|o: &PixmapRegion| o.width.max(o.height)));
    }

    fn pack(&self, packer: &mut PixmapPacker, name: Option<&str>, rect: &mut Rect) -> usize {
        let mut page_index;
        if packer.pages.size() == 0 {
            // Add a page if empty.
            let page = Page::new_guillotine(packer);
            packer.pages.add(page);
            page_index = 0;
        } else {
            // Always try to pack into the last page.
            page_index = packer.pages.size() as usize - 1;
        }

        let padding = packer.padding as f32;
        rect.width += padding;
        rect.height += padding;

        let try_insert = |packer: &mut PixmapPacker, i: usize, rect: &Rect| -> Option<Rect> {
            let PageKind::Guillotine { root } = &mut packer.pages.items[i].kind else {
                panic!("ClassCastException: page is not a GuillotinePage");
            };
            Self::insert(root, rect).map(|node| {
                node.full = true;
                node.rect
            })
        };

        let mut found = try_insert(packer, page_index, rect);
        if found.is_none() {
            if !packer.allow_multiple_pages {
                panic!("ArcRuntimeException: Failed to fit sprites into one page");
            }
            // Didn't fit, pack into a new page.
            let page = Page::new_guillotine(packer);
            packer.pages.add(page);
            page_index = packer.pages.size() as usize - 1;
            found = try_insert(packer, page_index, rect);
        }
        let Some(node_rect) = found else {
            let r = match &packer.pages.items[page_index].kind {
                PageKind::Guillotine { root } => root.rect,
                _ => unreachable!(),
            };
            panic!(
                "ArcRuntimeException: Failed to pack sprite '{}' of size {}x{} into page of size {}x{}",
                name.unwrap_or("null"),
                rect.width as i32,
                rect.height as i32,
                r.width as i32,
                r.height as i32
            );
        };
        rect.set(node_rect.x, node_rect.y, node_rect.width - padding, node_rect.height - padding);
        page_index
    }
}

/// Does bin packing by inserting in rows. This is good at packing images that have similar heights.
/// @author Nathan Sweet
#[derive(Default)]
pub struct SkylineStrategy;

impl PackStrategy for SkylineStrategy {
    fn sort(&self, images: &mut Seq<PixmapRegion>) {
        images.sort_by(|o1, o2| o1.height - o2.height);
    }

    fn pack(&self, packer: &mut PixmapPacker, _name: Option<&str>, rect: &mut Rect) -> usize {
        let padding = packer.padding;
        let page_width = packer.page_width - padding * 2;
        let page_height = packer.page_height - padding * 2;
        let rect_width = rect.width as i32 + padding;
        let rect_height = rect.height as i32 + padding;
        for i in 0..packer.pages.size() as usize {
            let PageKind::Skyline { rows } = &mut packer.pages.items[i].kind else {
                panic!("ClassCastException: page is not a SkylinePage");
            };
            let mut best_row: Option<usize> = None;
            // Fit in any row before the last.
            for ii in 0..(rows.size() - 1).max(0) as usize {
                let row = rows.items[ii];
                if row.x + rect_width >= page_width {
                    continue;
                }
                if row.y + rect_height >= page_height {
                    continue;
                }
                if rect_height > row.height {
                    continue;
                }
                if best_row.is_none_or(|b| row.height < rows.items[b].height) {
                    best_row = Some(ii);
                }
            }
            if best_row.is_none() {
                // Fit in last row, increasing height.
                let last = rows.size() as usize - 1;
                let row = rows.items[last];
                if row.y + rect_height >= page_height {
                    continue;
                }
                if row.x + rect_width < page_width {
                    rows.items[last].height = row.height.max(rect_height);
                    best_row = Some(last);
                } else if row.y + row.height + rect_height < page_height {
                    // Fit in new row.
                    rows.add(Row { x: 0, y: row.y + row.height, height: rect_height });
                    best_row = Some(rows.size() as usize - 1);
                }
            }
            if let Some(b) = best_row {
                let best = &mut rows.items[b];
                rect.x = best.x as f32;
                rect.y = best.y as f32;
                best.x += rect_width;
                return i;
            }
        }
        // Fit in new page.
        let mut page = Page::new_skyline(packer);
        if let PageKind::Skyline { rows } = &mut page.kind {
            rows.add(Row { x: padding + rect_width, y: padding, height: rect_height });
        }
        packer.pages.add(page);
        rect.x = padding as f32;
        rect.y = padding as f32;
        packer.pages.size() as usize - 1
    }
}
