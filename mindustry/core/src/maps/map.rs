// port of: Mindustry-160.8/core/src/mindustry/maps/Map.java


use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::graphics::texture::Texture;
use arc_core::rt::reflect::{FromValue, HasClass, ToValue};
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;

use crate::content::planets::Planets;
use crate::game::event_type::MapPublishEvent;
use crate::game::gamemode::Gamemode;
use crate::game::rules::Rules;
use crate::io::json_io::JsonIO;
use crate::type_::publishable::Publishable;
use crate::vars::Vars;
use crate::world::meta::env::Env;

pub struct Map {
    /// Whether this is a custom map.
    pub custom: bool,
    /// Metadata. Author description, display name, etc.
    pub tags: RefCell<StringMap>,
    /// Base file of this map. File can be named anything at all.
    pub file: Fi,
    /// Format version.
    pub version: i32,
    /// Whether this map is managed, e.g. downloaded from the Steam workshop.
    pub workshop: Cell<bool>,
    /// Map width/height, shorts.
    pub width: Cell<i32>,
    pub height: Cell<i32>,
    /// Preview texture.
    pub texture: RefCell<Option<Rc<Texture>>>,
    /// Build that this map was created in. -1 = unknown or custom build.
    pub build: Cell<i32>,
    /// All teams present on this map.
    pub teams: RefCell<IntSet>,
    /// Number of enemy spawns on this map.
    pub spawns: Cell<i32>,
    /// Associated mod. If null, no mod is associated.
    pub mod_: RefCell<Option<Rc<crate::mod_::mods::LoadedMod>>>,
}

impl Map {
    /// Returns the generation filters that this map uses on load.
    /// `filters()`
    pub fn filters(&self) -> Vec<Rc<dyn crate::maps::filters::generate_filter::GenerateFilterT>> {
        let tags = self.tags.borrow();
        let genfilters = tags.get(&"genfilters".to_string()).cloned().unwrap_or_default();
        if tags.get_int_or("build", -1) < 83 && tags.get_int_or("build", -1) != -1 && genfilters.is_empty() {
            return Vec::new();
        }
        Vars::maps().read_filters(Some(&genfilters))
    }

    /// `Map(Fi file, int width, int height, StringMap tags, boolean custom, int version, int build)`
    pub fn new_build(file: Fi, width: i32, height: i32, tags: StringMap, custom: bool, version: i32, build: i32) -> Rc<Map> {
        Rc::new(Map {
            custom,
            tags: RefCell::new(tags),
            file,
            version,
            workshop: Cell::new(false),
            width: Cell::new(width),
            height: Cell::new(height),
            texture: RefCell::new(None),
            build: Cell::new(build),
            teams: RefCell::new(IntSet::new()),
            spawns: Cell::new(0),
            mod_: RefCell::new(None),
        })
    }

    /// `Map(Fi file, int width, int height, StringMap tags, boolean custom, int version)`
    pub fn new_version(file: Fi, width: i32, height: i32, tags: StringMap, custom: bool, version: i32) -> Rc<Map> {
        Self::new_build(file, width, height, tags, custom, version, -1)
    }

    /// `Map(Fi file, int width, int height, StringMap tags, boolean custom)`
    pub fn new(file: Fi, width: i32, height: i32, tags: StringMap, custom: bool) -> Rc<Map> {
        Self::new_version(file, width, height, tags, custom, -1)
    }

    /// `Map(StringMap tags)`
    pub fn new_tags(tags: StringMap) -> Rc<Map> {
        let name = tags.get_or(&"name".to_string(), &"unknown".to_string()).clone();
        Self::new(Vars::custom_map_directory().child(&name), 0, 0, tags, true)
    }

    fn tags_get(&self, name: &str) -> Option<String> {
        self.tags.borrow().get(&name.to_string()).cloned()
    }

    pub fn get_high_score(&self) -> i32 {
        Core::settings().get_int_or(
            &format!("hiscore{}{}", self.file.name_without_extension(), self.tags_get("steamid").unwrap_or_default()),
            0,
        )
    }

    pub fn preview_file(&self) -> Fi {
        let n = if self.workshop.get() { self.file.parent().name() } else { self.file.name_without_extension() };
        Vars::map_preview_directory().child(&format!("{n}_v2.png"))
    }

    pub fn cache_file(&self) -> Fi {
        if self.workshop.get() {
            Vars::map_preview_directory().child(&format!("{}-workshop-cache.dat", self.file.parent().name()))
        } else {
            Vars::map_preview_directory().child(&format!("{}-cache_v2.dat", self.file.name_without_extension()))
        }
    }

    pub fn set_high_score(&self, score: i32) {
        Core::settings().put_int(
            &format!("hiscore{}{}", self.file.name_without_extension(), self.tags_get("steamid").unwrap_or_default()),
            score,
        );
    }

    /// Returns the result of applying this map's rules to the specified gamemode.
    pub fn apply_rules(&self, mode: Gamemode) -> Rules {
        // mode specific defaults have been applied
        let mut out = Rules::default();
        mode.apply(&mut out);

        // now apply map-specific overrides
        self.rules_base(out)
    }

    /// This creates a new instance of Rules.
    pub fn rules(&self) -> Rules {
        self.rules_base(Rules::default())
    }

    /// `rules(Rules base)`
    pub fn rules_base(&self, base: Rules) -> Rules {
        let v = base.to_value();
        JsonIO::read_into(&v, self.tags_get("rules").as_deref().unwrap_or("{}"));
        let mut result = Rules::from_value(&v);

        // replace the default serpulo env with erekir
        if result.planet.is_some_and(|p| std::ptr::eq(p, Planets::serpulo())) && result.has_env(Env::scorching) {
            result.planet = Some(Planets::erekir());
        }
        if result.planet.is_none() {
            result.planet = Some(Planets::serpulo());
        }
        if result.spawns.is_empty() {
            result.spawns = Vars::waves().get().clone();
        }
        result
    }

    /// `safeTexture()`: the preview, or the error texture.
    pub fn safe_texture(&self) -> Rc<Texture> {
        match self.texture.borrow().as_ref() {
            Some(t) => t.clone(),
            None => Core::assets().get_typed::<Texture>("sprites/error.png"),
        }
    }

    pub fn name(&self) -> String {
        self.tag("name")
    }

    pub fn author(&self) -> String {
        self.tag("author")
    }

    pub fn description(&self) -> String {
        self.tag("description")
    }

    pub fn plain_name(&self) -> String {
        Strings::strip_colors(&self.name())
    }

    pub fn plain_author(&self) -> String {
        Strings::strip_colors(&self.author())
    }

    pub fn plain_description(&self) -> String {
        Strings::strip_colors(&self.description())
    }

    pub fn tag(&self, name: &str) -> String {
        if self.has_tag(name) {
            self.tags_get(name).unwrap()
        } else {
            Core::bundle().get_or("unknown", "unknown")
        }
    }

    pub fn has_tag(&self, name: &str) -> bool {
        self.tags_get(name).is_some_and(|t| !t.trim().is_empty())
    }

    /// `compareTo(Map map)`
    pub fn compare_to(&self, map: &Map) -> i32 {
        let work = -(self.workshop.get() as i32 - map.workshop.get() as i32);
        if work != 0 {
            return work;
        }
        let type_ = -(self.custom as i32 - map.custom as i32);
        if type_ != 0 {
            return type_;
        }
        let modes = Gamemode::pvp.valid(self) as i32 - Gamemode::pvp.valid(map) as i32;
        if modes != 0 {
            return modes;
        }

        arc_core::rt::java::string_compare_to(&Strings::strip_colors(&self.name()), &Strings::strip_colors(&map.name()))
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        format!("Map{{file='{}'}}", self.file)
    }
}

/// `ui.editor.save()`
fn save_editor() {
    let result = arc_core::rt::throwable::try_catch(|| {
        if let Some(e) = Vars::ui().editor.borrow().as_ref() {
            e.save_map();
        }
    });
    if let Err(e) = result {
        Log::err_throwable(&e);
    }
}

impl Publishable for Map {
    fn get_steam_id(&self) -> Option<String> {
        self.tags_get("steamid")
    }

    fn add_steam_id(&self, id: &str) {
        self.tags.borrow_mut().put("steamid".to_string(), id.to_string());
        Vars::editor().tags.borrow_mut().put("steamid".to_string(), id.to_string());
        save_editor();

        Events::fire(&MapPublishEvent);
    }

    fn remove_steam_id(&self) {
        self.tags.borrow_mut().remove(&"steamid".to_string());
        Vars::editor().tags.borrow_mut().remove(&"steamid".to_string());
        save_editor();
    }

    fn steam_title(&self) -> String {
        self.name()
    }

    fn steam_description(&self) -> Option<String> {
        Some(self.description())
    }

    fn steam_tag(&self) -> String {
        "map".to_string()
    }

    fn create_steam_folder(&self, id: &str) -> Fi {
        let map_file = Vars::tmp_directory().child(&format!("map_{id}")).child("map.msav");
        self.file.copy_to(&map_file);
        map_file.parent()
    }

    fn create_steam_preview(&self, _id: &str) -> Fi {
        // I have no idea what the hell I was even thinking with this preview stuff
        let n = if self.workshop.get() && self.file.parent().exists() && self.file.parent().ext_equals(".png") {
            self.file.parent().name()
        } else {
            self.file.name_without_extension()
        };
        Vars::map_preview_directory().child(&format!("{n}_v2.png"))
    }

    fn extra_tags(&self) -> Vec<String> {
        let mode = if Gamemode::attack.valid(self) { Gamemode::attack } else { Gamemode::survival };
        vec![mode.name().to_string()]
    }
}

#[allow(dead_code)]
fn _unused() {
    let _ = <Rules as HasClass>::class;
}
