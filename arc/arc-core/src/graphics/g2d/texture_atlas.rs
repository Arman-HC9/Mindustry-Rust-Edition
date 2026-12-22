// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/TextureAtlas.java

//! Loads images from texture atlases created by the texture packer.
//!
//! A TextureAtlas must be disposed to free up the resources consumed by the backing textures.
//! @author Nathan Sweet
//!
//! Port notes:
//! - Java `AtlasRegion extends TextureRegion`: a region found in an atlas is a [`TextureRegion`] whose `atlas` field holds the
//!   shared [`AtlasRegion`] data (name, offsets, splits, pads, cached pixmap). That `Rc` is the region's identity
//!   (`isFound(region)`, `region == error`); `TextureRegion` itself is a value, so changing the coordinates of a found region does
//!   not change the atlas' copy.
//! - `textures` (an `ObjectSet<Texture>` hashed by identity in Java, so in no reproducible order) and `pixmaps` keep insertion
//!   order.
//!
//! - `drawables` caches `Rc<dyn Drawable>`s (shared, like the Java references).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::nine_patch::NinePatch;
use super::pixmap_region::PixmapRegion;
use super::texture_region::TextureRegion;
use crate::core::Core;
use crate::files::fi::Fi;
use crate::graphics::pixmap::Pixmap;
use crate::graphics::pixmaps::Pixmaps;
use crate::graphics::texture::{Texture, TextureFilter, TextureWrap};
use crate::rt::throwable::try_catch;
use crate::struct_::object_map::ObjectMap;
use crate::struct_::seq::Seq;

/// The `TextureAtlas.AtlasRegion` part of a region (see the module notes).
#[derive(Debug, Default)]
pub struct AtlasRegion {
    pub pixmap_region: RefCell<Option<Rc<PixmapRegion>>>,
    /// The name of the original image file, without the file's extension.
    /// If the name ends with an underscore followed by only numbers, that part is excluded:
    /// underscores denote special instructions to the texture packer.
    pub name: String,
    /// The offset from the left of the original image to the left of the packed image, after whitespace was removed for packing.
    pub offset_x: Cell<f32>,
    /// The offset from the bottom of the original image to the bottom of the packed image, after whitespace was removed for
    /// packing.
    pub offset_y: Cell<f32>,
    /// The width of the image, after whitespace was removed for packing.
    pub packed_width: i32,
    /// The height of the image, after whitespace was removed for packing.
    pub packed_height: i32,
    /// The width of the image, before whitespace was removed and rotation was applied for packing.
    pub original_width: i32,
    /// The height of the image, before whitespace was removed for packing.
    pub original_height: i32,
    /// If true, the region has been rotated 90 degrees counter clockwise.
    pub rotate: bool,
    /// The ninepatch splits, or null if not a ninepatch. Has 4 elements: left, right, top, bottom.
    pub splits: Option<[i32; 4]>,
    /// The ninepatch pads, or null if not a ninepatch or the has no padding. Has 4 elements: left, right, top, bottom.
    pub pads: Option<[i32; 4]>,
}

impl AtlasRegion {
    /// `new AtlasRegion(Texture texture, int x, int y, int width, int height)` (name set by the caller through `data`).
    pub fn new_texture(texture: &Rc<Texture>, x: i32, y: i32, width: i32, height: i32, data: AtlasRegion) -> TextureRegion {
        let mut r = TextureRegion::new_texture_xywh(texture, x, y, width, height);
        r.atlas = Some(Rc::new(AtlasRegion {
            original_width: width,
            original_height: height,
            packed_width: width,
            packed_height: height,
            ..data
        }));
        r
    }

    /// `new AtlasRegion(AtlasRegion region)`: a copy (a new identity). As in Java, `pads` is not copied.
    pub fn copy(region: &TextureRegion) -> TextureRegion {
        let mut r = TextureRegion::new();
        r.set_region(region);
        let a = region.as_atlas();
        r.atlas = Some(Rc::new(AtlasRegion {
            pixmap_region: RefCell::new(None),
            name: a.name.clone(),
            offset_x: Cell::new(a.offset_x.get()),
            offset_y: Cell::new(a.offset_y.get()),
            packed_width: a.packed_width,
            packed_height: a.packed_height,
            original_width: a.original_width,
            original_height: a.original_height,
            rotate: a.rotate,
            splits: a.splits,
            pads: None,
        }));
        r
    }

    /// `new AtlasRegion(TextureRegion region)`: named "unknown".
    pub fn from_region(region: &TextureRegion) -> TextureRegion {
        let mut r = TextureRegion::new();
        r.set_region(region);
        r.atlas = Some(Rc::new(AtlasRegion { name: "unknown".into(), ..AtlasRegion::default() }));
        r
    }

    /// The `AtlasRegion.flip` override: offsets follow the flip.
    pub fn flip(&self, x: bool, y: bool) {
        if x {
            self.offset_x.set(self.original_width as f32 - self.offset_x.get() - self.get_rotated_packed_width());
        }
        if y {
            self.offset_y.set(self.original_height as f32 - self.offset_y.get() - self.get_rotated_packed_height());
        }
    }

    /// Returns the packed width considering the rotate value, if it is true then it returns the packedHeight, otherwise it
    /// returns the packedWidth.
    pub fn get_rotated_packed_width(&self) -> f32 {
        (if self.rotate { self.packed_height } else { self.packed_width }) as f32
    }

    /// Returns the packed height considering the rotate value, if it is true then it returns the packedWidth, otherwise it
    /// returns the packedHeight.
    pub fn get_rotated_packed_height(&self) -> f32 {
        (if self.rotate { self.packed_width } else { self.packed_height }) as f32
    }
}

impl std::fmt::Display for AtlasRegion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// `TextureRegion == TextureRegion` for atlas regions (identity of the atlas data).
pub fn same_region(a: Option<&TextureRegion>, b: Option<&TextureRegion>) -> bool {
    match (a.and_then(|r| r.atlas.as_ref()), b.and_then(|r| r.atlas.as_ref())) {
        (Some(x), Some(y)) => Rc::ptr_eq(x, y),
        _ => a.is_none() && b.is_none(),
    }
}

pub struct TextureAtlas {
    drawables: RefCell<ObjectMap<String, crate::scene::style::drawable::DrawableRef>>,
    textures: RefCell<Vec<Rc<Texture>>>,
    regions: RefCell<Seq<TextureRegion>>,
    regionmap: RefCell<ObjectMap<String, TextureRegion>>,
    pixmaps: RefCell<Vec<(Rc<Texture>, Pixmap)>>,
    pub error: RefCell<Option<TextureRegion>>,
    pub white: RefCell<Option<TextureRegion>>,
    pub drawable_scale: Cell<f32>,
}

impl Default for TextureAtlas {
    fn default() -> Self {
        Self::new()
    }
}

impl TextureAtlas {
    /// Creates an empty atlas to which regions can be added.
    pub fn new() -> Self {
        TextureAtlas {
            drawables: RefCell::new(ObjectMap::new()),
            textures: RefCell::new(Vec::with_capacity(4)),
            regions: RefCell::new(Seq::with_ordered(false)),
            regionmap: RefCell::new(ObjectMap::new()),
            pixmaps: RefCell::new(Vec::new()),
            error: RefCell::new(None),
            white: RefCell::new(None),
            drawable_scale: Cell::new(1.0),
        }
    }

    pub fn blank_atlas() -> Self {
        let a = TextureAtlas::new();
        *a.white.borrow_mut() = Some(AtlasRegion::from_region(&Pixmaps::blank_texture_region()));
        a
    }

    /// Loads the specified pack file using `FileType#internal`, using the parent directory of the pack file to find the page
    /// images.
    pub fn new_internal(internal_pack_file: &str) -> Self {
        Self::new_file(&Core::files().internal(internal_pack_file))
    }

    /// Loads the specified pack file, using the parent directory of the pack file to find the page images.
    pub fn new_file(pack_file: &Fi) -> Self {
        Self::new_file_dir(pack_file, &pack_file.parent())
    }

    /// @param flip If true, all regions loaded will be flipped for use with a perspective where 0,0 is the upper left corner.
    pub fn new_file_flip(pack_file: &Fi, flip: bool) -> Self {
        Self::new_file_dir_flip(pack_file, &pack_file.parent(), flip)
    }

    pub fn new_file_dir(pack_file: &Fi, images_dir: &Fi) -> Self {
        Self::new_file_dir_flip(pack_file, images_dir, false)
    }

    /// @param flip If true, all regions loaded will be flipped for use with a perspective where 0,0 is the upper left corner.
    pub fn new_file_dir_flip(pack_file: &Fi, images_dir: &Fi, flip: bool) -> Self {
        Self::new_data(Some(TextureAtlasData::new(pack_file, images_dir, flip)))
    }

    pub fn new_data(data: Option<TextureAtlasData>) -> Self {
        let a = TextureAtlas::new();
        if let Some(d) = data {
            a.load(d);
        }
        a
    }

    pub fn set_drawable_scale(&self, scale: f32) {
        self.drawable_scale.set(scale);
    }

    fn add_texture(&self, texture: &Rc<Texture>) {
        let mut textures = self.textures.borrow_mut();
        if !textures.iter().any(|t| Rc::ptr_eq(t, texture)) {
            textures.push(texture.clone());
        }
    }

    fn load(&self, data: TextureAtlasData) {
        let mut page_to_texture: Vec<Rc<Texture>> = Vec::with_capacity(data.pages.items.len());
        for page in data.pages.iter() {
            let texture = match &page.texture {
                None => Rc::new(Texture::new_file_mipmaps(&page.texture_file, page.use_mip_maps)),
                Some(t) => t.clone(),
            };
            texture.set_filter_min_mag(page.min_filter, page.mag_filter);
            texture.set_wrap_uv(page.u_wrap, page.v_wrap);
            self.add_texture(&texture);
            page_to_texture.push(texture);
        }

        for region in data.regions.iter() {
            let width = region.width;
            let height = region.height;
            let mut atlas_region = AtlasRegion::new_texture(
                &page_to_texture[region.page],
                region.left,
                region.top,
                if region.rotate { height } else { width },
                if region.rotate { width } else { height },
                AtlasRegion {
                    name: region.name.clone(),
                    offset_x: Cell::new(region.offset_x),
                    offset_y: Cell::new(region.offset_y),
                    rotate: region.rotate,
                    splits: region.splits,
                    pads: region.pads,
                    ..AtlasRegion::default()
                },
            );
            if let Some(a) = &mut atlas_region.atlas {
                let a = Rc::get_mut(a).unwrap();
                a.original_height = region.original_height;
                a.original_width = region.original_width;
            }
            if region.flip {
                atlas_region.flip(false, true);
            }
            self.regions.borrow_mut().add(atlas_region.clone());
            self.regionmap.borrow_mut().put(region.name.clone(), atlas_region);
        }

        let error = self.find_opt("error");
        *self.error.borrow_mut() = error;
    }

    /// `getPixmap(String name)`
    pub fn get_pixmap_named(&self, name: &str) -> Rc<PixmapRegion> {
        let r = self.find(name);
        self.get_pixmap(&r)
    }

    /// `getPixmap(AtlasRegion region)`: the pixmap of the region, cached on the region.
    pub fn get_pixmap(&self, region: &TextureRegion) -> Rc<PixmapRegion> {
        let atlas = region.as_atlas();
        if let Some(p) = atlas.pixmap_region.borrow().as_ref() {
            return p.clone();
        }
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        let existing = self.pixmaps.borrow().iter().find(|(t, _)| Rc::ptr_eq(t, &texture)).map(|(_, p)| p.share());
        let pix = match existing {
            Some(p) => p,
            None => {
                let p = texture.get_texture_data().as_mut().and_then(|d| d.get_pixmap()).unwrap_or_else(|| panic!("NullPointerException: no pixmap"));
                self.pixmaps.borrow_mut().push((texture.clone(), p.share()));
                p
            }
        };
        let pr = Rc::new(PixmapRegion::new_area(&pix, region.get_x(), region.get_y(), region.width, region.height));
        *atlas.pixmap_region.borrow_mut() = Some(pr.clone());
        pr
    }

    /// `getPixmaps()`
    pub fn get_pixmaps(&self) -> std::cell::RefMut<'_, Vec<(Rc<Texture>, Pixmap)>> {
        self.pixmaps.borrow_mut()
    }

    pub fn dispose_pixmap(&self, texture: &Rc<Texture>) {
        let mut pixmaps = self.pixmaps.borrow_mut();
        if let Some(i) = pixmaps.iter().position(|(t, _)| Rc::ptr_eq(t, texture)) {
            if !pixmaps[i].1.is_disposed() {
                pixmaps[i].1.dispose();
            }
            pixmaps.remove(i);
        }
    }

    /// Adds a region to the atlas. The specified texture will be disposed when the atlas is disposed.
    pub fn add_region(&self, name: &str, texture: &Rc<Texture>, x: i32, y: i32, width: i32, height: i32) -> TextureRegion {
        self.add_texture(texture);
        let region = AtlasRegion::new_texture(texture, x, y, width, height, AtlasRegion { name: name.to_string(), ..AtlasRegion::default() });
        self.regions.borrow_mut().add(region.clone());
        self.regionmap.borrow_mut().put(name.to_string(), region.clone());
        region
    }

    /// Adds a region to the atlas. The texture for the specified region will be disposed when the atlas is disposed.
    pub fn add_region_from(&self, name: &str, texture_region: &TextureRegion) -> TextureRegion {
        let texture = texture_region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        self.add_region(name, &texture, texture_region.get_x(), texture_region.get_y(), texture_region.width, texture_region.height)
    }

    /// `atlas.getRegions().add(region); atlas.getRegionMap().put(name, region);` (direct access to the Java collections).
    pub fn put_region(&self, name: &str, region: TextureRegion) {
        self.regions.borrow_mut().add(region.clone());
        self.regionmap.borrow_mut().put(name.to_string(), region);
    }

    /// `atlas.getRegionMap().put(name, region)` only (the region list is not touched).
    pub fn put_region_map(&self, name: &str, region: TextureRegion) {
        self.regionmap.borrow_mut().put(name.to_string(), region);
    }

    /// `atlas.getRegionMap().remove(name)`
    pub fn remove_region_map(&self, name: &str) {
        self.regionmap.borrow_mut().remove(&name.to_string());
    }

    /// Replaces regions of this atlas by their moved copies: Java changes the texture and the position of the shared region objects.
    pub fn move_regions(&self, moved: &[TextureRegion]) {
        let identity = |r: &TextureRegion| r.atlas.as_ref().map(Rc::as_ptr);
        let by_identity: std::collections::HashMap<*const AtlasRegion, &TextureRegion> = moved.iter().filter_map(|m| identity(m).map(|i| (i, m))).collect();
        let replace = |r: &mut TextureRegion| {
            if let Some(m) = identity(r).and_then(|i| by_identity.get(&i)) {
                *r = (*m).clone();
            }
        };

        self.regions.borrow_mut().items.iter_mut().for_each(replace);
        let mut map = self.regionmap.borrow_mut();
        let names: Vec<String> = map.keys().cloned().collect();
        for name in names {
            if let Some(region) = map.get(&name).filter(|r| identity(r).is_some_and(|i| by_identity.contains_key(&i))).cloned() {
                map.put(name, by_identity[&identity(&region).unwrap()].clone());
            }
        }
        drop(map);
        for special in [&self.error, &self.white] {
            if let Some(r) = special.borrow_mut().as_mut() {
                replace(r);
            }
        }
        self.drawables.borrow_mut().clear();
    }

    /// `atlas.getTextures().remove(texture)`
    pub fn remove_texture_ref(&self, texture: &Rc<Texture>) {
        self.textures.borrow_mut().retain(|t| !Rc::ptr_eq(t, texture));
    }

    /// `atlas.getTextures().add(texture)` (an identity set).
    pub fn add_texture_ref(&self, texture: &Rc<Texture>) {
        self.add_texture(texture);
    }

    /// Returns all regions in the atlas.
    pub fn get_regions(&self) -> std::cell::Ref<'_, Seq<TextureRegion>> {
        self.regions.borrow()
    }

    pub fn get_region_map(&self) -> std::cell::Ref<'_, ObjectMap<String, TextureRegion>> {
        self.regionmap.borrow()
    }

    pub fn white(&self) -> TextureRegion {
        if self.white.borrow().is_none() {
            let w = self.find("white");
            *self.white.borrow_mut() = Some(w);
        }
        self.white.borrow().clone().unwrap()
    }

    /// Sets the error region to the one with the specified name.
    pub fn set_error_region(&self, name: &str) -> bool {
        if self.error.borrow().is_some() || !self.has(name) {
            return false;
        }
        let e = self.find_opt(name);
        *self.error.borrow_mut() = e;
        true
    }

    /// @return whether this region was found.
    pub fn is_found(&self, region: &TextureRegion) -> bool {
        !same_region(Some(region), self.error.borrow().as_ref())
    }

    /// `find(String name)`, `null` → `None` (only for "error" when there is no error region).
    pub fn find_opt(&self, name: &str) -> Option<TextureRegion> {
        let r = self.regionmap.borrow().get(&name.to_string()).cloned().or_else(|| self.error.borrow().clone());
        if r.is_none() && name != "error" {
            panic!("IllegalArgumentException: The region \"{name}\" does not exist!");
        }
        r
    }

    /// Returns the first region found with the specified name, or the error region.
    pub fn find(&self, name: &str) -> TextureRegion {
        self.find_opt(name).unwrap_or_else(|| panic!("NullPointerException: no region \"{name}\" and no error region"))
    }

    /// `find(String name, String def)`
    pub fn find_def(&self, name: &str, def: &str) -> TextureRegion {
        let d = self.find(def);
        self.find_or(name, &d)
    }

    /// `find(String name, TextureRegion def)`
    pub fn find_or(&self, name: &str, def: &TextureRegion) -> TextureRegion {
        let found = self.regionmap.borrow().get(&name.to_string()).cloned();
        match found {
            Some(region) if !same_region(Some(&region), self.error.borrow().as_ref()) => region,
            _ => def.clone(),
        }
    }

    pub fn has(&self, s: &str) -> bool {
        self.regionmap.borrow().contains_key(&s.to_string())
    }

    /// `getDrawable(String name)`: the drawable cast to its concrete type.
    pub fn get_drawable<T: crate::scene::style::drawable::Drawable>(&self, name: &str) -> Rc<T> {
        let d: Rc<dyn std::any::Any> = self.drawable(name);
        d.downcast::<T>().unwrap_or_else(|_| panic!("ClassCastException: drawable {name} is not a {}", std::any::type_name::<T>()))
    }

    /// Creates and caches a new drawable by name.
    /// If nothing is found, returns an 'error' texture region drawable.
    pub fn drawable(&self, name: &str) -> crate::scene::style::drawable::DrawableRef {
        use crate::scene::style::scaled_nine_patch_drawable::ScaledNinePatchDrawable;
        use crate::scene::style::texture_region_drawable::TextureRegionDrawable;

        if let Some(d) = self.drawables.borrow().get(&name.to_string()) {
            return d.clone();
        }

        let mut out: Option<crate::scene::style::drawable::DrawableRef> = None;

        if self.has(name) {
            let region = self.find(name);
            let atlas = region.as_atlas();

            if let Some(splits) = atlas.splits {
                let mut patch = NinePatch::new_splits(&region, splits[0], splits[1], splits[2], splits[3]);
                if let Some(pads) = atlas.pads {
                    patch.set_padding(pads[0] as f32, pads[1] as f32, pads[2] as f32, pads[3] as f32);
                }
                out = Some(Rc::new(ScaledNinePatchDrawable::new_multiplier(patch, self.drawable_scale.get())));
            } else {
                out = Some(Rc::new(TextureRegionDrawable::new_region_scale(&region, self.drawable_scale.get())));
            }
        }

        let error = self.error.borrow().clone();
        let out = match (out, error) {
            (Some(out), _) => out,
            (None, None) => panic!("IllegalArgumentException: No drawable '{name}' found."),
            (None, Some(error)) => Rc::new(TextureRegionDrawable::new_region(&error)),
        };
        self.drawables.borrow_mut().put(name.to_string(), out.clone());

        out
    }

    pub fn get_drawables(&self) -> std::cell::RefMut<'_, ObjectMap<String, crate::scene::style::drawable::DrawableRef>> {
        self.drawables.borrow_mut()
    }

    /// Returns the first region found with the specified name as a `NinePatch`. The region must have been packed with
    /// ninepatch splits. This method uses string comparison to find the region and constructs a new ninepatch, so the result
    /// should be cached rather than calling this method multiple times.
    /// @return The ninepatch, or null.
    pub fn create_patch(&self, name: &str) -> Option<NinePatch> {
        let regions = self.regions.borrow();
        for region in regions.iter() {
            let atlas = region.as_atlas();
            if atlas.name == name {
                let Some(splits) = atlas.splits else { panic!("IllegalArgumentException: Region does not have ninepatch splits: {name}") };
                let mut patch = NinePatch::new_splits(region, splits[0], splits[1], splits[2], splits[3]);
                if let Some(pads) = atlas.pads {
                    patch.set_padding(pads[0] as f32, pads[1] as f32, pads[2] as f32, pads[3] as f32);
                }
                return Some(patch);
            }
        }
        None
    }

    /// @return the textures of the pages, unordered
    pub fn get_textures(&self) -> std::cell::Ref<'_, Vec<Rc<Texture>>> {
        self.textures.borrow()
    }

    pub fn texture(&self) -> Rc<Texture> {
        self.textures.borrow().first().cloned().unwrap_or_else(|| panic!("IllegalStateException: ObjectSet is empty."))
    }

    /// Releases all resources associated with this TextureAtlas instance. This releases all the textures backing all
    /// TextureRegions and Sprites, which should no longer be used after calling dispose.
    pub fn dispose(&self) {
        for texture in self.textures.borrow().iter() {
            texture.dispose();
        }
        for (_, pixmap) in self.pixmaps.borrow_mut().iter_mut() {
            if !pixmap.is_disposed() {
                pixmap.dispose();
            }
        }
        self.textures.borrow_mut().clear();
        self.pixmaps.borrow_mut().clear();
    }
}

pub struct AtlasPage {
    pub texture_file: Fi,
    pub width: i32,
    pub height: i32,
    pub use_mip_maps: bool,
    pub min_filter: TextureFilter,
    pub mag_filter: TextureFilter,
    pub u_wrap: TextureWrap,
    pub v_wrap: TextureWrap,
    pub texture: Option<Rc<Texture>>,
}

#[derive(Clone, Debug, Default)]
pub struct Region {
    /// index of the page in `TextureAtlasData.pages`
    pub page: usize,
    pub name: String,
    pub offset_x: f32,
    pub offset_y: f32,
    pub original_width: i32,
    pub original_height: i32,
    pub rotate: bool,
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub flip: bool,
    pub splits: Option<[i32; 4]>,
    pub pads: Option<[i32; 4]>,
}

pub struct TextureAtlasData {
    pub pages: Seq<AtlasPage>,
    pub regions: Seq<Region>,
}

impl TextureAtlasData {
    pub const FORMAT_VERSION: i8 = 0;
    pub const FORMAT_HEADER: [u8; 5] = *b"AATLS";

    pub fn new(pack_file: &Fi, images_dir: &Fi, flip: bool) -> Self {
        let mut data = TextureAtlasData { pages: Seq::new(), regions: Seq::new() };
        let r = try_catch(|| {
            let mut read = pack_file.reads();
            for &b in Self::FORMAT_HEADER.iter() {
                if read.b() != b as i8 {
                    panic!("IOException: Invalid binary header. Have you re-packed sprites?");
                }
            }

            //discard version
            read.b();

            while read.check_eof() != -1 {
                let image = read.str();
                let file = images_dir.child(&image);
                let page_width = read.s();
                let page_height = read.s();
                let min = TextureFilter::all()[read.b() as usize];
                let mag = TextureFilter::all()[read.b() as usize];
                let wrap_x = TextureWrap::all()[read.b() as usize];
                let wrap_y = TextureWrap::all()[read.b() as usize];
                let rects = read.i();

                let page_index = data.pages.size() as usize;
                data.pages.add(AtlasPage {
                    texture_file: file,
                    width: page_width as i32,
                    height: page_height as i32,
                    use_mip_maps: min.is_mip_map(),
                    min_filter: min,
                    mag_filter: mag,
                    u_wrap: wrap_x,
                    v_wrap: wrap_y,
                    texture: None,
                });

                for _ in 0..rects {
                    let mut region = Region { flip, page: page_index, ..Region::default() };
                    region.name = read.str();
                    region.left = read.s() as i32;
                    region.top = read.s() as i32;
                    region.width = read.s() as i32;
                    region.height = read.s() as i32;

                    //offsets
                    if read.bool() {
                        region.offset_x = read.s() as f32;
                        region.offset_y = read.s() as f32;
                        region.original_width = read.s() as i32;
                        region.original_height = read.s() as i32;
                    }

                    //splits
                    if read.bool() {
                        region.splits = Some([read.s() as i32, read.s() as i32, read.s() as i32, read.s() as i32]);
                    }

                    //pads
                    if read.bool() {
                        region.pads = Some([read.s() as i32, read.s() as i32, read.s() as i32, read.s() as i32]);
                    }

                    data.regions.add(region);
                }
            }
        });
        if r.is_err() {
            // (the cause is the Java exception chain, not part of getMessage())
            panic!("ArcRuntimeException: Error reading pack file: {pack_file}");
        }
        data
    }

    pub fn get_pages(&self) -> &Seq<AtlasPage> {
        &self.pages
    }

    pub fn get_regions(&self) -> &Seq<Region> {
        &self.regions
    }
}
