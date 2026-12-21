// port of: Mindustry-160.8/core/src/mindustry/graphics/MultiPacker.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::pixmap_packer::PixmapPacker;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::g2d::pixmap_region::PixmapRegion;
use arc_core::graphics::texture::TextureFilter;
use arc_core::struct_::object_set::ObjectSet;
use arc_core::util::log::{Log, LogLevel};

use crate::vars::Vars;

// There are several pages for sprites.
// main page (sprites.png) - all sprites for units, weapons, placeable blocks, effects, bullets, etc
// environment page (sprites2.png) - all sprites for things in the environmental cache layer
// ui page (sprites3.png) - content icons, white icons, fonts and UI elements
// rubble page (sprites4.png) - scorch textures for unit deaths & wrecks
// editor page (sprites5.png) - all sprites needed for rendering in the editor, including block icons and a few minor sprites
arc_core::java_enum! {
    /// `MultiPacker.PageType`
    pub enum PageType {
        // main page can be massive, but 8192 throws GL_OUT_OF_MEMORY on some GPUs and I can't deal with it yet.
        main,
        environment,
        ui,
        rubble,
    }
}

impl PageType {
    /// `PageType.all`
    pub fn all() -> &'static [PageType] {
        Self::values()
    }

    /// `width`
    pub fn width(self) -> i32 {
        match self {
            PageType::main | PageType::environment | PageType::ui | PageType::rubble => 4096,
        }
    }

    /// `height`
    pub fn height(self) -> i32 {
        match self {
            PageType::rubble => 2048,
            _ => 4096,
        }
    }
}

/// `MultiPacker`
pub struct MultiPacker {
    packers: Option<Vec<PixmapPacker>>,
    outlined: ObjectSet<String>,
}

impl Default for MultiPacker {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiPacker {
    /// `MultiPacker()`
    pub fn new() -> MultiPacker {
        Self::with_initialize(true)
    }

    /// `MultiPacker(boolean initialize)`
    pub fn with_initialize(initialize: bool) -> MultiPacker {
        let packers = initialize.then(|| {
            PageType::all()
                .iter()
                .map(|p| PixmapPacker::new(std::cmp::min(Vars::max_texture_size(), p.width()), std::cmp::min(Vars::max_texture_size(), p.height()), 2, true))
                .collect()
        });
        MultiPacker { packers, outlined: ObjectSet::new() }
    }

    fn packers(&self) -> &Vec<PixmapPacker> {
        self.packers.as_ref().expect("NullPointerException: packers")
    }

    /// `get(TextureRegion region)`
    pub fn get_region(&self, region: &TextureRegion) -> Rc<PixmapRegion> {
        // (the Java replaces `Core.atlas` by an atlas that answers from the packer while sprites are generated)
        if region.atlas.is_some() {
            if let Some(p) = self.packers.as_ref().and_then(|_| self.get_packed(&region.as_atlas().name)) {
                return Rc::new(p);
            }
        }
        Core::atlas().get_pixmap(region)
    }

    /// `get(String region)`
    pub fn get(&self, region: &str) -> Rc<PixmapRegion> {
        if let Some(p) = self.packers.as_ref().and_then(|_| self.get_packed(region)) {
            return Rc::new(p);
        }
        Core::atlas().get_pixmap_named(region)
    }

    /// `getPacked(String name)`
    pub fn get_packed(&self, name: &str) -> Option<PixmapRegion> {
        for packer in self.packers() {
            if let Some(region) = packer.get_region(name) {
                return Some(region);
            }
        }
        None
    }

    /// `printStats()`
    pub fn print_stats(&self) {
        if Log::level() != LogLevel::debug {
            return;
        }

        for type_ in PageType::all() {
            let packer = &self.packers()[type_.ordinal() as usize];
            Log::debug("[Atlas] [&ly@&fr]", &[&type_.name()]);
            let pages = packer.get_pages();
            Log::debug(
                &format!("[Atlas] - {}@ page@&r", if pages.size() > 1 { "&fb&lr" } else { "&lg" }),
                &[&pages.size(), &(if pages.size() > 1 { "s" } else { "" })],
            );

            for (i, page) in pages.iter().enumerate() {
                let mut total_area = 0.0f32;
                for region in page.get_rects().values() {
                    total_area += region.area();
                }

                let (w, h) = (page.get_pixmap().width, page.get_pixmap().height);
                Log::debug("[Atlas] - [@] @x@ (&lk@% used&fr)", &[&i, &w, &h, &((total_area / (w * h) as f32 * 100.0) as i32)]);
            }
        }
    }

    /// @return whether this image was not already outlined.
    /// `registerOutlined(String named)`
    pub fn register_outlined(&mut self, named: &str) -> bool {
        self.outlined.add(named.to_string())
    }

    /// `isOutlined(String name)`
    pub fn is_outlined(&self, name: &str) -> bool {
        self.outlined.contains(&name.to_string())
    }

    /// `has(String name)`
    pub fn has(&self, name: &str) -> bool {
        for page in PageType::all() {
            if self.packers()[page.ordinal() as usize].get_rect(name).is_some() {
                return true;
            }
        }
        false
    }

    /// `has(PageType type, String name)`
    pub fn has_type(&self, type_: PageType, name: &str) -> bool {
        self.packers()[type_.ordinal() as usize].get_rect(name).is_some()
    }

    /// `add(PageType type, String name, PixmapRegion region)`
    pub fn add(&mut self, type_: PageType, name: &str, region: &PixmapRegion) {
        self.add_splits(type_, name, region, None, None);
    }

    /// `add(PageType type, String name, PixmapRegion region, int[] splits, int[] pads)`
    pub fn add_splits(&mut self, type_: PageType, name: &str, region: &PixmapRegion, splits: Option<[i32; 4]>, pads: Option<[i32; 4]>) {
        self.packers.as_mut().expect("NullPointerException: packers")[type_.ordinal() as usize].pack_full(Some(name), region, splits, pads);
    }

    /// `add(PageType type, String name, Pixmap pix)`
    pub fn add_pixmap(&mut self, type_: PageType, name: &str, pix: &Pixmap) {
        self.add(type_, name, &PixmapRegion::new(pix));
    }

    /// `flush(TextureFilter filter, TextureAtlas atlas)`
    pub fn flush<'a>(&mut self, filter: TextureFilter, atlas: &'a TextureAtlas) -> &'a TextureAtlas {
        for p in self.packers.as_mut().expect("NullPointerException: packers").iter_mut() {
            p.update_texture_atlas_clear(atlas, filter, filter, false, false);
        }
        atlas
    }

    /// `dispose()`
    pub fn dispose(&mut self) {
        let Some(packers) = self.packers.as_mut() else { return };
        for (i, packer) in packers.iter_mut().enumerate() {
            // the UI packer's image is later used when merging with the font, don't dispose it
            if i as i32 != PageType::ui.ordinal() {
                packer.force_dispose();
            }
        }
    }
}
