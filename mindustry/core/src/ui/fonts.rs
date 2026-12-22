// port of: Mindustry-160.8/core/src/mindustry/ui/Fonts.java

#![allow(clippy::field_reassign_with_default)]

use std::collections::HashMap;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::font::{Font, Glyph};
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::color::Color;
use arc_core::graphics_class::SystemCursor;
use arc_core::rt::global::Global;
use arc_core::util::scaling::Scaling;

use crate::game::team::Team;
use crate::gen_::Iconc;

struct FontsStatics {
    /// `unicodeToName`
    unicode_to_name: HashMap<i32, String>,
    /// `largeIcons`
    large_icons: HashMap<String, TextureRegion>,
    def: Option<Rc<Font>>,
    outline: Option<Rc<Font>>,
    icon: Option<Rc<Font>>,
    icon_large: Option<Rc<Font>>,
    tech: Option<Rc<Font>>,
    logic: Option<Rc<Font>>,
    monospace: Option<Rc<Font>>,
    /// `stringIcons`
    string_icons: HashMap<String, String>,
    /// `unicodeIcons`
    unicode_icons: HashMap<String, i32>,
}

static STATICS: Global<FontsStatics> = Global::lazy(|| FontsStatics {
    unicode_to_name: HashMap::new(),
    large_icons: HashMap::new(),
    def: None,
    outline: None,
    icon: None,
    icon_large: None,
    tech: None,
    logic: None,
    monospace: None,
    string_icons: HashMap::new(),
    unicode_icons: HashMap::new(),
});

/// The `FreetypeFontLoader` anonymous subclass of `Fonts.loadDefaultFont()`: scales the sizes, uses the shared packer.
struct MindustryFontLoader {
    inner: arc_ext_freetype::freetype::freetype_font_loader::FreetypeFontLoader,
    /// `scaled`: the parameters already scaled (identity of the shared parameter object)
    scaled: Vec<*const arc_ext_freetype::freetype::freetype_font_loader::FreeTypeFontLoaderParameter>,
}

impl arc_core::assets::loaders::asset_loader::AssetLoader for MindustryFontLoader {
    fn resolver(&self) -> &arc_core::assets::loaders::file_handle_resolver::FileHandleResolver {
        self.inner.resolver()
    }

    fn get_dependencies(&mut self, file_name: &str, file: &arc_core::files::fi::Fi, parameter: Option<&arc_core::assets::asset_loader_parameters::ParamsRef>) -> Option<arc_core::struct_::seq::Seq<arc_core::assets::asset_descriptor::AssetDescriptorRef>> {
        self.inner.get_dependencies(file_name, file, parameter)
    }

    fn as_async(&mut self) -> Option<&mut dyn arc_core::assets::loaders::asynchronous_asset_loader::AsynchronousAssetLoader> {
        Some(self)
    }
}

impl arc_core::assets::loaders::asynchronous_asset_loader::AsynchronousAssetLoader for MindustryFontLoader {
    fn load_async(&mut self, manager: &mut arc_core::assets::asset_manager::AssetManager, file_name: &str, file: &arc_core::files::fi::Fi, parameter: Option<&arc_core::assets::asset_loader_parameters::ParamsRef>) {
        self.inner.load_async(manager, file_name, file, parameter)
    }

    fn load_sync(&mut self, manager: &mut arc_core::assets::asset_manager::AssetManager, file_name: &str, file: &arc_core::files::fi::Fi, parameter: Option<&arc_core::assets::asset_loader_parameters::ParamsRef>) -> arc_core::assets::asset_descriptor::AssetRef {
        use arc_core::graphics::texture::TextureFilter;
        use arc_core::scene::ui::layout::scl::Scl;
        let p = parameter.and_then(|p| p.as_any().downcast_ref::<arc_ext_freetype::freetype::freetype_font_loader::FreeTypeFontLoaderParameter>()).expect("NullPointerException: parameter");
        {
            let mut fp = p.font_parameters.borrow_mut();
            if file_name.ends_with("outline") {
                fp.border_width = Scl::scl(2.0);
                fp.space_x -= fp.border_width as i32;
            }

            let key = p as *const _;
            if !self.scaled.contains(&key) && !(file_name == "iconLarge" || file_name == "logic") {
                fp.size = Scl::scl(fp.size as f32) as i32;
                self.scaled.push(key);
            }

            fp.mag_filter = TextureFilter::linear;
            fp.min_filter = TextureFilter::linear;
            fp.packer = crate::core::ui::UI::packer();
        }
        self.inner.load_sync(manager, file_name, file, parameter)
    }
}

/// `Fonts`
pub struct Fonts;

impl Fonts {
    /// `Fonts.mainFont`
    pub const mainFont: &'static str = "fonts/font.woff";

    /// `Fonts.def`
    pub fn def() -> Rc<Font> {
        STATICS.get().def.clone().expect("NullPointerException: Fonts.def")
    }

    /// `Fonts.outline`
    pub fn outline() -> Rc<Font> {
        STATICS.get().outline.clone().expect("NullPointerException: Fonts.outline")
    }

    /// `Fonts.icon`
    pub fn icon() -> Rc<Font> {
        STATICS.get().icon.clone().expect("NullPointerException: Fonts.icon")
    }

    /// `Fonts.iconLarge`
    pub fn icon_large() -> Rc<Font> {
        STATICS.get().icon_large.clone().expect("NullPointerException: Fonts.iconLarge")
    }

    /// `Fonts.tech`
    pub fn tech() -> Rc<Font> {
        STATICS.get().tech.clone().expect("NullPointerException: Fonts.tech")
    }

    /// `Fonts.logic`
    pub fn logic() -> Rc<Font> {
        STATICS.get().logic.clone().expect("NullPointerException: Fonts.logic")
    }

    /// `Fonts.monospace`
    pub fn monospace() -> Rc<Font> {
        STATICS.get().monospace.clone().expect("NullPointerException: Fonts.monospace")
    }

    /// `Fonts.def = f` (the asset `loaded` callbacks)
    pub fn set_def(f: Rc<Font>) {
        STATICS.get().def = Some(f);
    }

    /// `Fonts.outline = f`
    pub fn set_outline(f: Rc<Font>) {
        STATICS.get().outline = Some(f);
    }

    /// `Fonts.icon = f`
    pub fn set_icon(f: Rc<Font>) {
        STATICS.get().icon = Some(f);
    }

    /// `Fonts.iconLarge = f`
    pub fn set_icon_large(f: Rc<Font>) {
        STATICS.get().icon_large = Some(f);
    }

    /// `Fonts.tech = f`
    pub fn set_tech(f: Rc<Font>) {
        STATICS.get().tech = Some(f);
    }

    /// `Fonts.logic = f`
    pub fn set_logic(f: Rc<Font>) {
        STATICS.get().logic = Some(f);
    }

    /// `Fonts.monospace = f`
    pub fn set_monospace(f: Rc<Font>) {
        STATICS.get().monospace = Some(f);
    }

    /// `getUnicode(String content)`
    pub fn get_unicode(content: &str) -> i32 {
        STATICS.get().unicode_icons.get(content).copied().unwrap_or(0)
    }

    /// `getUnicodeStr(String content)`
    pub fn get_unicode_str(content: &str) -> String {
        STATICS.get().string_icons.get(content).cloned().unwrap_or_default()
    }

    /// `hasUnicodeStr(String content)`
    pub fn has_unicode_str(content: &str) -> bool {
        STATICS.get().string_icons.contains_key(content)
    }

    /// Called from a static context to make the cursor appear immediately upon startup.
    /// `loadSystemCursors()`
    pub fn load_system_cursors() {
        let scale = Self::cursor_scale();
        let g = Core::graphics();
        SystemCursor::arrow.set(g.new_cursor_scaled("cursor", scale));
        SystemCursor::hand.set(g.new_cursor_scaled("hand", scale));
        SystemCursor::ibeam.set(g.new_cursor_scaled("ibeam", scale));

        g.restore_cursor();
    }

    /// `cursorScale()`
    pub fn cursor_scale() -> i32 {
        1
    }

    /// `unicodeToName(int unicode)`
    pub fn unicode_to_name(unicode: i32) -> Option<String> {
        STATICS.get().unicode_to_name.get(&unicode).cloned().or_else(|| Iconc::code_to_name().get(unicode).cloned())
    }

    /// `getLargeIcon(String name)`
    pub fn get_large_icon(name: &str) -> TextureRegion {
        if let Some(r) = STATICS.get().large_icons.get(name) {
            return r.clone();
        }
        let code = { let c = Iconc::codes(); let k = name.to_string(); if c.contains_key(&k) { c.get(&k) } else { 0xF8D4 } };
        let region = match Self::icon_large().get_data().get_glyph(code as u16) {
            None => Core::atlas().find(name),
            Some(glyph) => {
                let glyph = glyph.borrow();
                let mut region = TextureRegion::default();
                region.set_region(&Self::icon_large().get_region());
                region.set_uv(glyph.u, glyph.v2, glyph.u2, glyph.v);
                region
            }
        };
        STATICS.get().large_icons.insert(name.to_string(), region.clone());
        region
    }

    /// `registerIcon(String name, String regionName, int ch, TextureRegion region)`
    pub fn register_icon(name: &str, region_name: &str, ch: i32, region: &TextureRegion) {
        let size = {
            let d = Self::def();
            let d = d.get_data();
            (d.line_height / d.scale_y) as i32
        };

        let statics = STATICS.get();
        statics.unicode_icons.insert(name.to_string(), ch);
        statics.string_icons.insert(name.to_string(), char::from_u32(ch as u32).map(String::from).unwrap_or_default());
        statics.unicode_to_name.insert(ch, region_name.to_string());

        let out = Scaling::fit.apply(region.width as f32, region.height as f32, size as f32, size as f32);

        // (`mergeFontAtlas` made the UI page the first page of the fonts; without it, as in the tools, the UI page is an extra font page)
        let make = |font: Rc<Font>| {
            let page = Self::ui_font_page(&font, region);
            let glyph = Glyph::new_ref();
            {
            let mut g = glyph.borrow_mut();
            g.id = ch;
            g.src_x = 0;
            g.src_y = 0;
            g.width = out.x as i32;
            g.height = out.y as i32;
            g.u = region.u;
            g.v = region.v2;
            g.u2 = region.u2;
            g.v2 = region.v;
            g.xoffset = (size - g.width) / 2;
            g.yoffset = (size - g.height) / 2 - size;
            g.xadvance = size;
            g.kerning = None;
            g.fixed_width = true;
            g.page = page;
            }
            font.get_data().set_glyph(ch, glyph);
        };
        make(Self::def());
        make(Self::outline());
    }

    /// The index of the page of `font` that holds the UI texture of `region` (added when missing).
    fn ui_font_page(font: &Font, region: &TextureRegion) -> i32 {
        let Some(tex) = region.texture.clone() else { return 0 };
        let regions = font.get_regions();
        let mut regions = regions.borrow_mut();
        for i in 0..regions.size() {
            if regions.get(i).texture.as_ref().is_some_and(|t| Rc::ptr_eq(t, &tex)) {
                return i;
            }
        }
        regions.add(TextureRegion::new_texture(&tex));
        regions.size() - 1
    }

    /// `loadContentIcons()`
    pub fn load_content_icons() {
        let uitex = Core::atlas().find("logo").texture;

        let text = Core::files().internal("icons/icons.properties").read_string();
        for line in text.lines() {
            if line.is_empty() {
                continue;
            }
            let split: Vec<&str> = line.split('=').collect();
            let nametex: Vec<&str> = split[1].split('|').collect();
            let (character, texture) = (split[0], nametex[1]);
            let ch: i32 = character.parse().unwrap_or_else(|e| panic!("NumberFormatException: {e}"));
            let region = Core::atlas().find(texture);

            let same = match (&region.texture, &uitex) {
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            };
            if !same {
                continue;
            }

            Self::register_icon(nametex[0], texture, ch, &region);
        }

        let statics = STATICS.get();
        if let Some(a) = statics.string_icons.get("alphaaaa").cloned() {
            statics.string_icons.insert("alphachan".to_string(), a);
        }

        for team in Team::base_teams().iter().flatten() {
            *team.emoji.borrow_mut() = statics.string_icons.get(team.name.borrow().as_str()).cloned().unwrap_or_default();
        }
    }

    /// `loadFonts()`
    pub fn load_fonts() {
        use arc_core::assets::asset_descriptor::AssetType;
        use arc_ext_freetype::freetype::freetype_font_loader::FreeTypeFontLoaderParameter;

        STATICS.get().large_icons.clear();
        let param = Self::font_parameter();

        fn load(name: &str, file: &str, p: arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter, set: fn(Rc<Font>)) {
            let desc = Core::assets().load_params(name, AssetType::of::<Font>(), Some(Rc::new(FreeTypeFontLoaderParameter::new(file, p))));
            desc.borrow_mut().loaded = Rc::new(move |a| set(a.clone().downcast::<Font>().unwrap_or_else(|_| panic!("ClassCastException: not a Font"))));
        }

        load("default", Self::mainFont, param, Fonts::set_def);

        let mut p = arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter::default();
        p.size = 16;
        p.incremental = true;
        // most people will never see the monospace font, so don't pre-bake anything
        p.characters = "\u{0000} ".to_string();
        p.fallback.add(Rc::new(|| Some(Fonts::def())));
        load("monospace", "fonts/monospace.woff", p, Fonts::set_monospace);

        let mut p = arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter::default();
        p.size = 30;
        p.incremental = true;
        p.characters = "\0".to_string();
        load("icon", "fonts/icon.ttf", p, Fonts::set_icon);

        let mut p = arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter::default();
        p.size = 48;
        p.incremental = false;
        p.characters = format!("\0{}", Iconc::all.iter().map(|c| char::from_u32(*c as u32).unwrap_or('\0')).collect::<String>());
        p.border_width = 5.0;
        p.border_color = Color::darkGray;
        load("iconLarge", "fonts/icon.ttf", p, Fonts::set_icon_large);

        let mut p = arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter::default();
        p.size = 16;
        // generated all at once, it's fast enough anyway
        p.incremental = false;
        // ASCII only
        p.characters = "\0ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz1234567890\"!`?'.,;:()[]{}<>|/@\\^$€-%+=#_&~*".to_string();
        load("logic", "fonts/logic.ttf", p, Fonts::set_logic);
    }

    /// `loadExtraFonts()`
    pub fn load_extra_fonts() {
        use arc_core::assets::asset_descriptor::AssetType;
        use arc_ext_freetype::freetype::freetype_font_loader::FreeTypeFontLoaderParameter;
        // Japanese needs to override the default font with its own characters - see https://heistak.github.io/your-code-displays-japanese-wrong/
        if arc_core::rt::locale::Locale::get_default().get_language() == "ja" {
            let mut p = arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter::default();
            p.size = 18;
            p.incremental = true;
            p.shadow_color = Color::darkGray;
            p.shadow_offset_y = 2;
            p.characters = "\u{0000} ".to_string();
            let desc = Core::assets().load_params("font_jp", AssetType::of::<Font>(), Some(Rc::new(FreeTypeFontLoaderParameter::new("fonts/font_jp.woff", p))));
            desc.borrow_mut().loaded = Rc::new(|f| {
                let f = f.clone().downcast::<Font>().unwrap_or_else(|_| panic!("ClassCastException: not a Font"));
                Fonts::def().get_data().set_override(f.data.clone());
            });

            let mut p = arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter::default();
            p.size = 18;
            p.incremental = true;
            p.border_color = Color::darkGray;
            p.characters = "\u{0000} ".to_string();
            let desc = Core::assets().load_params("font_jp_outline", AssetType::of::<Font>(), Some(Rc::new(FreeTypeFontLoaderParameter::new("fonts/font_jp.woff", p))));
            desc.borrow_mut().loaded = Rc::new(|f| {
                let f = f.clone().downcast::<Font>().unwrap_or_else(|_| panic!("ClassCastException: not a Font"));
                Fonts::outline().get_data().set_override(f.data.clone());
            });
        }
    }

    /// `loadDefaultFont()`: called from a static context for use in the loading screen.
    pub fn load_default_font() {
        use arc_core::assets::asset_descriptor::AssetType;
        use arc_core::graphics::g2d::pixmap_packer::PixmapPacker;
        use arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontGenerator;
        use arc_ext_freetype::freetype::free_type_font_generator_loader::FreeTypeFontGeneratorLoader;
        use arc_ext_freetype::freetype::freetype_font_loader::FreeTypeFontLoaderParameter;

        let max = arc_core::graphics::gl_class::Gl::get_int(arc_core::graphics::gl_class::Gl::maxTextureSize);

        crate::core::ui::UI::set_packer(Rc::new(std::cell::RefCell::new(PixmapPacker::new(if max >= 4096 { 4096 } else { 2048 }, 2048, 2, true))));
        let resolver: arc_core::assets::loaders::file_handle_resolver::FileHandleResolver = Rc::new(|name| Core::files().internal(name));
        Core::assets().set_loader(AssetType::of::<FreeTypeFontGenerator>(), Rc::new(std::cell::RefCell::new(FreeTypeFontGeneratorLoader::new(resolver.clone()))));
        Core::assets().set_loader(AssetType::of::<Font>(), Rc::new(std::cell::RefCell::new(MindustryFontLoader { inner: arc_ext_freetype::freetype::freetype_font_loader::FreetypeFontLoader::new(resolver), scaled: Vec::new() })));

        let mut param = Self::font_parameter_base();
        param.border_color = Color::darkGray;
        param.incremental = true;
        param.size = 18;

        let desc = Core::assets().load_params("outline", AssetType::of::<Font>(), Some(Rc::new(FreeTypeFontLoaderParameter::new(Self::mainFont, param))));
        desc.borrow_mut().loaded = Rc::new(|a| Fonts::set_outline(a.clone().downcast::<Font>().unwrap_or_else(|_| panic!("ClassCastException: not a Font"))));

        let mut p = Self::font_parameter_base();
        p.size = 18;
        let desc = Core::assets().load_params("tech", AssetType::of::<Font>(), Some(Rc::new(FreeTypeFontLoaderParameter::new("fonts/tech.ttf", p))));
        desc.borrow_mut().loaded = Rc::new(|a| {
            let f = a.clone().downcast::<Font>().unwrap_or_else(|_| panic!("ClassCastException: not a Font"));
            f.get_data().down *= 1.5;
            Fonts::set_tech(f);
        });
    }

    fn font_parameter_base() -> arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter {
        arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter::default()
    }

    /// Merges the UI and font atlas together for better performance.
    /// `mergeFontAtlas(TextureAtlas atlas)`
    pub fn merge_font_atlas(atlas: &arc_core::graphics::g2d::texture_atlas::TextureAtlas) {
        // grab all textures from the ui page, remove all the regions assigned to it, then copy them over to UI.packer and replace the texture in this atlas.

        // grab old UI texture and regions...
        let texture = atlas.find("logo").texture.expect("NullPointerException: logo");

        let packer = crate::core::ui::UI::packer().expect("UI.packer");
        let mut packer = packer.borrow_mut();

        let regions: Vec<TextureRegion> = atlas.get_regions().iter().filter(|r| r.texture.as_ref().is_some_and(|t| Rc::ptr_eq(t, &texture))).cloned().collect();
        let mut moved = Vec::with_capacity(regions.len());
        for region in &regions {
            let data = region.as_atlas();
            // get new pack rect
            packer.pages.items[0].set_dirty(false);
            let rect = packer.pack_full(Some(&data.name), &atlas.get_pixmap(region), data.splits, data.pads).expect("NullPointerException: rect");

            // set new texture
            let page_texture = packer.pages.first().get_texture().cloned().expect("NullPointerException: page texture");
            let mut region = region.clone();
            region.texture = Some(page_texture.clone());
            // set its new position
            region.set_xywh(rect.x as i32, rect.y as i32, rect.width as i32, rect.height as i32);
            // add old texture
            atlas.add_texture_ref(&page_texture);
            // clear it
            *data.pixmap_region.borrow_mut() = None;
            moved.push(region);
        }
        atlas.move_regions(&moved);

        // remove old texture, it will no longer be used
        atlas.remove_texture_ref(&texture);
        texture.dispose();
        atlas.dispose_pixmap(&texture);

        let page = &mut packer.pages.items[0];
        page.set_dirty(true);
        page.update_texture(arc_core::graphics::texture::TextureFilter::linear, arc_core::graphics::texture::TextureFilter::linear, false);
    }

    /// `getGlyph(Font font, char glyph)`
    pub fn get_glyph(font: &Font, glyph: u16) -> Rc<dyn arc_core::scene::style::drawable::Drawable> {
        let found = font.get_data().get_glyph(glyph);
        let found = match found {
            Some(g) => g,
            None => {
                arc_core::util::log::Log::warn("No icon found for glyph: @ (@)", &[&char::from_u32(glyph as u32).unwrap_or('?'), &(glyph as i32)]);
                font.get_data().get_glyph('F' as u16).expect("NullPointerException: glyph F")
            }
        };
        let g = found.borrow().clone();

        let size = (g.width.max(g.height)) as f32;
        let page_tex = font.get_regions().borrow().get(g.page.max(0)).texture.clone();
        let mut region = TextureRegion { texture: page_tex, ..Default::default() };
        region.set_uv(g.u, g.v2, g.u2, g.v);
        let draw = GlyphDrawable { base: arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&region), g, size };
        arc_core::scene::style::drawable::Drawable::set_min_width(&draw, size);
        arc_core::scene::style::drawable::Drawable::set_min_height(&draw, size);
        Rc::new(draw)
    }

    /// `fontParameter()`
    pub fn font_parameter() -> arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter {
        let mut p = arc_ext_freetype::freetype::free_type_font_generator::FreeTypeFontParameter::default();
        p.size = 18;
        p.shadow_color = Color::darkGray;
        p.shadow_offset_y = 2;
        p.incremental = true;
        p
    }
    /// `stringIcons.get(name)`
    pub fn string_icon(name: &str) -> Option<String> {
        STATICS.get().string_icons.get(name).cloned()
    }

    /// `unicodeIcons.get(name)`
    pub fn unicode_icon(name: &str) -> Option<i32> {
        STATICS.get().unicode_icons.get(name).copied()
    }

    /// `loadContentIconsHeadless()`
    pub fn load_content_icons_headless() {
        let text = Core::files().internal("icons/icons.properties").read_string();
        let statics = STATICS.get();
        for line in text.lines() {
            if line.is_empty() {
                continue;
            }
            let split: Vec<&str> = line.split('=').collect();
            let nametex: Vec<&str> = split[1].split('|').collect();
            let ch: i32 = split[0].parse().unwrap_or_else(|e| panic!("NumberFormatException: {e}"));

            statics.unicode_icons.insert(nametex[0].to_string(), ch);
            statics.string_icons.insert(nametex[0].to_string(), char::from_u32(ch as u32).map(String::from).unwrap_or_default());
        }

        let alpha = statics.string_icons.get("alphaaaa").cloned();
        if let Some(a) = alpha {
            statics.string_icons.insert("alphachan".to_string(), a);
        }

        for team in Team::base_teams().iter().flatten() {
            *team.emoji.borrow_mut() = statics.string_icons.get(team.name.borrow().as_str()).cloned().unwrap_or_default();
        }
    }
}

/// The anonymous `TextureRegionDrawable` of `Fonts.getGlyph`: the glyph is drawn at its own size, centered.
struct GlyphDrawable {
    base: arc_core::scene::style::texture_region_drawable::TextureRegionDrawable,
    g: Glyph,
    size: f32,
}

impl arc_core::scene::style::drawable::Drawable for GlyphDrawable {
    fn base(&self) -> &arc_core::scene::style::base_drawable::BaseDrawable {
        self.base.base()
    }

    fn draw(&self, x: f32, y: f32, width: f32, height: f32) {
        use arc_core::graphics::g2d::draw::Draw;
        // (`tint` is white: `tint(color)` makes a plain `TextureRegionDrawable`)
        Draw::color_packed(Draw::get_color().to_float_bits());
        let g = &self.g;
        let mut cx = x + width / 2.0 - g.width as f32 / 2.0;
        let mut cy = y + height / 2.0 - g.height as f32 / 2.0;
        cx = (cx as i32) as f32;
        cy = (cy as i32) as f32;
        Draw::rect_wh(&self.base.region(), cx + g.width as f32 / 2.0, cy + g.height as f32 / 2.0, g.width as f32, g.height as f32);
    }

    fn draw_transformed(&self, x: f32, y: f32, _origin_x: f32, _origin_y: f32, width: f32, height: f32, scale_x: f32, scale_y: f32, rotation: f32) {
        use arc_core::graphics::g2d::draw::Draw;
        let (width, height) = (width * scale_x, height * scale_y);
        Draw::color_packed(Draw::get_color().to_float_bits());
        let g = &self.g;
        let mut cx = x + width / 2.0 - g.width as f32 / 2.0;
        let mut cy = y + height / 2.0 - g.height as f32 / 2.0;
        cx = (cx as i32) as f32;
        cy = (cy as i32) as f32;
        let (origin_x, origin_y) = (g.width as f32 / 2.0, g.height as f32 / 2.0);
        Draw::rect_origin(&self.base.region(), cx + g.width as f32 / 2.0, cy + g.height as f32 / 2.0, g.width as f32 * scale_x, g.height as f32 * scale_y, origin_x, origin_y, rotation);
    }

    fn image_size(&self) -> f32 {
        self.size / arc_core::scene::ui::layout::scl::Scl::scl(1.0)
    }

    fn class_name(&self) -> &'static str {
        "mindustry.ui.Fonts$1"
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_texture_region_drawable(&self) -> Option<&arc_core::scene::style::texture_region_drawable::TextureRegionDrawable> {
        Some(&self.base)
    }

    fn as_transform(&self) -> Option<&dyn arc_core::scene::style::transform_drawable::TransformDrawable> {
        Some(self)
    }
}

impl arc_core::scene::style::transform_drawable::TransformDrawable for GlyphDrawable {}
