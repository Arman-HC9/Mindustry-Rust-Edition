// port of: Mindustry-160.8/core/src/mindustry/ctype/UnlockableContent.java

//! Base interface for an unlockable content type.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::scene::ui::layout::table::Table;

use crate::ctype::content::{same, ContentExt, ContentT, ContentVt};
use crate::ctype::mappable_content::MappableContent;
use crate::content::planets::Planets;
use crate::content::tech_tree::TechNode;
use crate::type_::item_stack::ItemStack;
use crate::type_::planet::Planet;
use crate::vars::Vars;
use crate::world::meta::stats::Stats;

/// An `UnlockableContent` object of any class.
pub trait UnlockableT: ContentT {
    /// The `UnlockableContent` part.
    fn unlockable(&self) -> &UnlockableContent;
}

impl std::ops::Deref for dyn UnlockableT {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        self.unlockable()
    }
}

pub struct UnlockableContent {
    pub mappable: MappableContent,
    /// Stat storage for this content. Initialized on demand.
    pub stats: RefCell<Stats>,
    /// Localized, formal name. Never null. Set to internal name if not found in bundle.
    pub localized_name: RefCell<String>,
    /// Localized description & details. May be null.
    pub description: RefCell<Option<String>>,
    pub details: RefCell<Option<String>>,
    pub credit: RefCell<Option<String>>,
    /// Whether this content is always unlocked in the tech tree.
    pub always_unlocked: Cell<bool>,
    /// Whether to show the description in the research dialog preview.
    pub inline_description: Cell<bool>,
    /// Whether details are hidden in custom games if this hasn't been unlocked in campaign mode.
    pub hide_details: Cell<bool>,
    /// Whether this is hidden from the Core Database.
    pub hide_database: Cell<bool>,
    /// If false, all icon generation is disabled for this content; createIcons is not called.
    pub generate_icons: Cell<bool>,
    /// How big the content appears in certain selection menus
    pub selection_size: Cell<f32>,
    /// Icon of the content to use in UI.
    pub ui_icon: RefCell<Option<TextureRegion>>,
    /// Icon of the full content. Unscaled.
    pub full_icon: RefCell<Option<TextureRegion>>,
    /// Override for the full icon. Useful for mod content with duplicate icons. Overrides any other full icon.
    pub full_override: RefCell<String>,
    /// If true, this content will appear in all database tabs.
    pub all_database_tabs: Cell<bool>,
    /// Content - usually a planet - that dictates which database tab(s) this content will appear in.
    /// If nothing is defined, it will use the values in shownPlanets.
    /// If shownPlanets is also empty, it will use Serpulo as the "default" tab.
    /// (`ObjectSet`: Java iterates it in identity hash order; insertion order here)
    pub database_tabs: RefCell<Vec<&'static dyn UnlockableT>>,
    /// Content category. Defines the primary category of content classification in core database.
    /// For example, "block", "liquid", "unit".
    /// Uses getContentType().name() as a fallback when the value is null or empty.
    pub database_category: RefCell<Option<String>>,
    /// Category tags. Secondary category of content classification in core database.
    /// For example, "turret", "wall" under databaseCategory "block", "core-unit", "ground-unit" under databaseCategory
    /// "units". Uses "default" as a fallback when the value is null or empty. When using "default", no extra tag label
    /// are displayed.
    pub database_tag: RefCell<Option<String>>,
    /// Planets that this content is made for. If empty, a planet is decided based on item requirements.
    /// Currently, this is only meaningful for blocks. (`ObjectSet`: insertion order here)
    pub shown_planets: RefCell<Vec<&'static Planet>>,
    /// The tech tree node for this content, if applicable. Null if not part of a tech tree.
    pub tech_node: Cell<Option<&'static TechNode>>,
    /// Tech nodes for all trees that this content is part of.
    pub tech_nodes: RefCell<Vec<&'static TechNode>>,
    /// Unlock state. Loaded from settings. Do not modify outside the constructor.
    pub(crate) unlocked: Cell<bool>,
}

impl std::ops::Deref for UnlockableContent {
    type Target = MappableContent;

    fn deref(&self) -> &MappableContent {
        &self.mappable
    }
}

crate::impl_content!(UnlockableContent, mappable, UnlockableContent::VT, unlockable);

impl UnlockableContent {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.ctype.UnlockableContent",
        post_init: Self::post_init,
        load_icon: Self::load_icon,
        after_patch: Self::after_patch,
        ..MappableContent::VT
    };

    /// The fields, before the constructor body runs.
    pub fn new_part(name: &str) -> UnlockableContent {
        let mappable = MappableContent::new_part(name);
        let localized_name = RefCell::new(mappable.name.clone());
        UnlockableContent {
            mappable,
            stats: RefCell::new(Stats::new()),
            localized_name,
            description: RefCell::new(None),
            details: RefCell::new(None),
            credit: RefCell::new(None),
            always_unlocked: Cell::new(false),
            inline_description: Cell::new(true),
            hide_details: Cell::new(true),
            hide_database: Cell::new(false),
            generate_icons: Cell::new(true),
            selection_size: Cell::new(24.0),
            ui_icon: RefCell::new(None),
            full_icon: RefCell::new(None),
            full_override: RefCell::new(String::new()),
            all_database_tabs: Cell::new(false),
            database_tabs: RefCell::new(Vec::new()),
            database_category: RefCell::new(None),
            database_tag: RefCell::new(None),
            shown_planets: RefCell::new(Vec::new()),
            tech_node: Cell::new(None),
            tech_nodes: RefCell::new(Vec::new()),
            unlocked: Cell::new(false),
        }
    }

    /// The constructor body.
    pub fn init(this: &'static dyn ContentT) {
        MappableContent::init(this);
        let u = this.find_class::<UnlockableContent>().unwrap();
        let b = Core::bundle();
        let prefix = format!("{}.{}", this.get_content_type().name(), u.name);
        *u.localized_name.borrow_mut() = b.get_or(&format!("{prefix}.name"), &u.name);
        *u.description.borrow_mut() = b.get_or_null(&format!("{prefix}.description"));
        *u.details.borrow_mut() = b.get_or_null(&format!("{prefix}.details"));
        *u.credit.borrow_mut() = b.get_or_null(&format!("{prefix}.credit"));
        u.unlocked.set(Core::has_settings() && Core::settings().get_bool_or(&format!("{}-unlocked", u.name), false));
    }

    fn of(this: &dyn ContentT) -> &UnlockableContent {
        this.find_class::<UnlockableContent>().unwrap()
    }

    fn post_init(this: &dyn ContentT) {
        (MappableContent::VT.post_init)(this);
        let u = Self::of(this);
        if u.database_category.borrow().as_deref().is_none_or(str::is_empty) {
            *u.database_category.borrow_mut() = Some(this.get_content_type().name().to_string());
        }
        if u.database_tag.borrow().as_deref().is_none_or(str::is_empty) {
            *u.database_tag.borrow_mut() = Some("default".to_string());
        }

        let planets: Vec<&'static Planet> = u.shown_planets.borrow().clone();
        for p in planets {
            add_database_tab(u, p);
        }
    }

    fn load_icon(this: &dyn ContentT) {
        let u = Self::of(this);
        let atlas = Core::atlas();
        let type_ = this.get_content_type().name();
        let name = &u.name;
        let full = atlas.find_or(
            &u.full_override.borrow(),
            &atlas.find_or(
                &format!("{type_}-{name}-full"),
                &atlas.find_or(
                    &format!("{name}-full"),
                    &atlas.find_or(name, &atlas.find_or(&format!("{type_}-{name}"), &atlas.find(&format!("{name}1")))),
                ),
            ),
        );
        *u.ui_icon.borrow_mut() = Some(atlas.find_or(&format!("{type_}-{name}-ui"), &full));
        *u.full_icon.borrow_mut() = Some(full);
    }

    fn after_patch(this: &dyn ContentT) {
        (MappableContent::VT.after_patch)(this);
        //reset stats
        *Self::of(this).stats.borrow_mut() = Stats::new();
    }

    /// `researchRequirements()`
    pub(crate) fn research_requirements(_this: &dyn ContentT) -> Vec<ItemStack> {
        Vec::new()
    }

    pub(crate) fn is_banned(_this: &dyn ContentT) -> bool {
        false
    }

    /// Initializes stats on demand. Called every time the block stats are shown.
    pub(crate) fn set_stats(_this: &dyn ContentT) {}

    /// Display any extra info after details.
    pub(crate) fn display_extra(_this: &dyn ContentT, _table: &Rc<Table>) {}

    pub(crate) fn get_dependencies(_this: &dyn ContentT, _cons: &mut dyn FnMut(&'static dyn UnlockableT)) {}

    pub(crate) fn on_unlock(_this: &dyn ContentT) {}

    pub(crate) fn is_hidden(_this: &dyn ContentT) -> bool {
        false
    }

    pub(crate) fn show_unlock(_this: &dyn ContentT) -> bool {
        true
    }

    pub(crate) fn logic_visible(this: &dyn ContentT) -> bool {
        !this.is_hidden()
    }
}


/// The Java methods of `UnlockableContent` (virtual ones dispatch through the class table).
pub trait UnlockableExt: ContentT {
    fn is_banned(&self) -> bool {
        (self.vt().is_banned)(self.as_dyn())
    }

    /// `emoji()`
    fn emoji(&self) -> String {
        crate::ui::fonts::Fonts::get_unicode_str(&self.unlockable_part().name)
    }

    /// `emojiChar()`
    fn emoji_char(&self) -> i32 {
        crate::ui::fonts::Fonts::get_unicode(&self.unlockable_part().name)
    }

    /// `hasEmoji()`
    fn has_emoji(&self) -> bool {
        crate::ui::fonts::Fonts::has_unicode_str(&self.unlockable_part().name)
    }

    /// `displayDescription()`
    fn display_description(&self) -> Option<String> {
        let part = self.unlockable_part();
        let description = part.description.borrow().clone();
        match part.minfo.borrow().mod_.as_ref().filter(|_| !crate::mod_::data_patcher::DataPatcher::is_patch_content(self.as_dyn())) {
            None => description,
            Some(m) => Some(format!(
                "{}\n{}",
                description.unwrap_or_else(|| "null".into()),
                Core::bundle().format("mod.display", &[arc_core::rt::message_format::FmtArg::Str(m.meta.display_name.clone().unwrap_or_else(|| "null".into()))])
            )),
        }
    }

    /// @deprecated just call computeStats() every time, there's no reason to cache it. This will be removed in v9.
    fn check_stats(&self) {
        self.compute_stats();
    }

    /// Initializes stats on demand. Called every time the block stats are shown.
    fn set_stats(&self) {
        (self.vt().set_stats)(self.as_dyn())
    }

    /// `computeStats()`: a fresh `Stats` filled by `setStats()` (read it through `stats`).
    fn compute_stats(&self) -> std::cell::Ref<'_, Stats> {
        *self.unlockable_part().stats.borrow_mut() = Stats::new();
        self.set_stats();
        self.unlockable_part().stats.borrow()
    }

    /// Display any extra info after details.
    fn display_extra(&self, table: &Rc<Table>) {
        (self.vt().display_extra)(self.as_dyn(), table)
    }

    /// Iterates through any implicit dependencies of this content.
    fn get_dependencies(&self, cons: &mut dyn FnMut(&'static dyn UnlockableT)) {
        (self.vt().get_dependencies)(self.as_dyn(), cons)
    }

    /// Called when this content is unlocked. Use this to unlock other related content.
    fn on_unlock(&self) {
        (self.vt().on_unlock)(self.as_dyn())
    }

    /// Whether this content is always hidden in the content database dialog.
    fn is_hidden(&self) -> bool {
        (self.vt().is_hidden)(self.as_dyn())
    }

    /// @return whether to show a notification toast when this is unlocked
    fn show_unlock(&self) -> bool {
        (self.vt().show_unlock)(self.as_dyn())
    }

    fn logic_visible(&self) -> bool {
        (self.vt().logic_visible)(self.as_dyn())
    }

    /// `createIcons(MultiPacker packer)`
    fn create_icons(&self, packer: &mut crate::graphics::multi_packer::MultiPacker) {
        (self.vt().create_icons)(self.as_dyn(), packer)
    }

    /// Unlocks this content and fires an `UnlockEvent`.
    /// `unlock()`
    fn unlock(&self) {
        let u = self.unlockable_part();
        if !u.unlocked.get() && !u.always_unlocked.get() {
            u.unlocked.set(true);
            Core::settings().put(&format!("{}-unlocked", u.name), true);

            (self.vt().on_unlock)(self.as_dyn());
            if let Some(c) = self.as_dyn().as_unlockable() {
                // SAFETY: all the content is leaked at creation and lives for the whole program.
                let c: &'static dyn UnlockableT = unsafe { std::mem::transmute::<&dyn UnlockableT, &'static dyn UnlockableT>(c) };
                Events::fire(&crate::game::event_type::UnlockEvent { content: c });
            }
        }
    }

    /// Unlocks this content, but does not fire any events.
    fn quiet_unlock(&self) {
        let u = self.unlockable_part();
        if !self.unlocked() {
            u.unlocked.set(true);
            Core::settings().put(&format!("{}-unlocked", u.name), true);
        }
    }

    /// `researchRequirements()`: items needed to research this content.
    fn research_requirements(&self) -> Vec<ItemStack> {
        (self.vt().research_requirements)(self.as_dyn())
    }

    /// `isOnPlanet(Planet planet)`
    fn is_on_planet(&self, planet: Option<&'static Planet>) -> bool {
        // (`Item.isOnPlanet`) hidden items should not appear on any planet's resource selection screen
        if self.as_dyn().find_class::<crate::type_::item::Item>().is_some_and(|i| i.hidden.get()) {
            return false;
        }
        let shown = self.unlockable_part().shown_planets.borrow();
        match planet {
            None => true,
            Some(p) => Planets::sun_opt().is_some_and(|s| std::ptr::eq(p, s)) || shown.is_empty() || shown.iter().any(|q| std::ptr::eq(*q, p)),
        }
    }

    /// @return the ID used by the logic processors (`getLogicId()`)
    fn get_logic_id(&self) -> i32 {
        Vars::logic_vars().lookup_logic_id(self.as_dyn())
    }

    fn unlocked_now_host(&self) -> bool {
        !Vars::state().is_campaign() || self.unlocked_host()
    }

    /// @return in multiplayer, whether this is unlocked for the host player, otherwise, whether it is unlocked for the
    /// local player (same as unlocked())
    fn unlocked_host(&self) -> bool {
        let u = self.unlockable_part();
        if Vars::net_opt().is_some_and(|n| n.client()) {
            u.always_unlocked.get() || Vars::state().rules.researched.contains(&researched_key(self.as_dyn()))
        } else {
            u.unlocked.get() || u.always_unlocked.get()
        }
    }

    /// @return whether this content is unlocked, or the player is in a custom (non-campaign) game.
    fn unlocked_now(&self) -> bool {
        self.unlocked() || !Vars::state().is_campaign()
    }

    fn unlocked(&self) -> bool {
        let u = self.unlockable_part();
        if Vars::net_opt().is_some_and(|n| n.client()) {
            u.always_unlocked.get() || u.unlocked.get() || Vars::state().rules.researched.contains(&researched_key(self.as_dyn()))
        } else {
            u.unlocked.get() || u.always_unlocked.get()
        }
    }

    fn locked(&self) -> bool {
        !self.unlocked()
    }

    /// Locks this content again.
    fn clear_unlock(&self) {
        let u = self.unlockable_part();
        if u.unlocked.get() {
            u.unlocked.set(false);
            Core::settings().put(&format!("{}-unlocked", u.name), false);
        }
    }

    /// The `UnlockableContent` part.
    fn unlockable_part(&self) -> &UnlockableContent {
        self.as_dyn().find_class::<UnlockableContent>().unwrap()
    }
}

impl<T: ContentT + ?Sized> UnlockableExt for T {}

/// The key of a content in `Rules.researched` (`ObjectSet<UnlockableContent>`): content type and name.
pub fn researched_key(c: &dyn ContentT) -> String {
    format!("{}:{}", c.get_content_type().name(), c.find_class::<UnlockableContent>().unwrap().name)
}

/// `databaseTabs.add(content)` (set semantics).
pub fn add_database_tab(u: &UnlockableContent, tab: &'static dyn UnlockableT) {
    let mut tabs = u.database_tabs.borrow_mut();
    if !tabs.iter().any(|t| same(*t, tab)) {
        tabs.push(tab);
    }
}

/// `makeOutline(PageType page, MultiPacker packer, TextureRegion region, boolean makeNew, Color outlineColor, int outlineRadius, int padding)`
pub fn make_outline(
    page: crate::graphics::multi_packer::PageType,
    packer: &mut crate::graphics::multi_packer::MultiPacker,
    region: &TextureRegion,
    make_new: bool,
    outline_color: &arc_core::graphics::color::Color,
    outline_radius: i32,
    padding: i32,
) {
    if region.atlas.is_some() && region.found() {
        let name = region.as_atlas().name.clone();
        if !make_new || !packer.has(&format!("{name}-outline")) {
            let reg_name = format!("{}{}", name, if make_new { "-outline" } else { "" });
            if packer.register_outlined(&reg_name) {
                let base = packer.get_region(region);
                let mut result = arc_core::graphics::pixmaps::Pixmaps::outline_region_padded(&base, outline_color, outline_radius, padding);
                crate::graphics::drawf::Drawf::check_bleed(&mut result);
                packer.add_pixmap(page, &reg_name, &result);
                result.dispose();
            }
        }
    }
}

/// `makeOutline(MultiPacker packer, TextureRegion region, String name, Color outlineColor, int outlineRadius)`
pub fn make_outline_named(
    packer: &mut crate::graphics::multi_packer::MultiPacker,
    region: &TextureRegion,
    name: &str,
    outline_color: &arc_core::graphics::color::Color,
    outline_radius: i32,
) {
    if region.found() && packer.register_outlined(name) {
        let base = packer.get_region(region);
        let mut result = arc_core::graphics::pixmaps::Pixmaps::outline_region(&base, outline_color, outline_radius);
        crate::graphics::drawf::Drawf::check_bleed(&mut result);
        packer.add_pixmap(crate::graphics::multi_packer::PageType::main, name, &result);
        result.dispose();
    }
}
