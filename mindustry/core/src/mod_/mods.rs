// port of: Mindustry-160.8/core/src/mindustry/mod/Mods.java

//! Port notes: JAR mods are detected and refused (they need a Java VM), the Steam workshop is deferred. The mod icons are packed on the main
//! thread, so there is no `waitForMain`. `Vars.mods` is `Vars::mods()` (an `Rc<Mods>`); mods are shared `Rc<LoadedMod>`; the mod's `ModMeta` is read with
//! `Json.readFields` semantics by hand (unknown fields are ignored like `Json.ignoreUnknownFields`).

use std::any::TypeId;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::rt::throwable::Throwable;
use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::files::zip_fi::ZipFi;
use arc_core::scene::element::ElementExt;
use arc_core::graphics::color::Color;
use arc_core::graphics::texture::Texture;
use arc_core::rt::java::string_compare_to;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::struct_::ordered_map::OrderedMap;
use arc_core::struct_::ordered_set::OrderedSet;
use arc_core::scene::ui::dialog::Dialog;
use arc_core::util::align::Align;
use arc_core::util::log::Log;
use arc_core::util::serialization::jval::{Jformat, Jval};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::strings::Strings;

use crate::ctype::content::{same as same_content, ContentT};
use crate::ctype::content_type::ContentType;
use crate::game::event_type::{ClientLoadEvent, FileTreeInitEvent, ModContentLoadEvent, Trigger};
use crate::core::version::Version;
use crate::mod_::class_loader_closer::ClassLoaderCloser;
use crate::mod_::content_parser::{ContentParser, ParseListener};
use crate::mod_::mod_::Mod;
use crate::mod_::mod_class_loader::ModClassLoader;
use crate::mod_::scripts::Scripts;
use crate::type_::error_content::ErrorContent;
use crate::gen_::Icon;
use crate::graphics::pal::Pal;
use crate::ui::styles::Styles;
use crate::vars::Vars;

const META_FILES: [&str; 4] = ["mod.json", "mod.hjson", "plugin.json", "plugin.hjson"];

/// `blacklistedMods`: it would be nice to parse semver and have syntax like "<1.0.5" here, but mods clearly don't use semver and it's an inconsistent mess
const BLACKLISTED_MODS: &[&str] = &[
    "ui-lib", "braindustry", "schema", "scheme-size:1.0.5", "scheme-size:1.0.4", "scheme-size:1.0.3", "scheme-size:1.0.1", "scheme-size:1.0.0", "scheme-size:1.1.0", "scheme-size:1.0.4.1",
    //new patch API as of build 159 breaks older versions of the patch editor
    "patch-editor:1.10.1", "patch-editor:1.10.0", "patch-editor:1.9.5", "patch-editor:1.9.4", "patch-editor:1.9.3",
];

const SPECIAL_FOLDERS: [&str; 4] = ["bundles", "sprites", "sprites-override", ".git"];

arc_core::java_enum! {
    /// Represents a mod's state. May be a jar file, folder or zip.
    pub enum ModState {
        enabled,
        contentErrors,
        missingDependencies,
        incompleteDependencies,
        circularDependencies,
        unsupported,
        disabled,
    }
}

/// `Mods.ModLoadException`: raised as the panic `ModLoadException: message`.
fn mod_load_exception(message: &str) -> String {
    format!("ModLoadException: {message}")
}

/// Mod metadata information.
/// `Mods.ModMeta`
#[derive(Clone, Debug)]
pub struct ModMeta {
    /// Name as defined in mod.json. Stripped of colors, but may contain spaces.
    pub name: Option<String>,
    /// Name without spaces in all lower case.
    pub internal_name: Option<String>,
    /// Minimum game version that this mod requires, e.g. "140.1"
    pub min_game_version: Option<String>,
    pub display_name: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub subtitle: Option<String>,
    pub version: Option<String>,
    pub main: Option<String>,
    pub repo: Option<String>,
    pub dependencies: Vec<String>,
    pub soft_dependencies: Vec<String>,
    /// Hidden mods are only server-side or client-side, and do not support adding new content.
    pub hidden: bool,
    /// If true, this mod should be loaded as a Java class mod. This is technically optional, but highly recommended.
    pub java: bool,
    /// If true, this script mod is compatible with iOS. Only set this to true if you don't use extend()/JavaAdapter.
    pub ios_compatible: bool,
    /// To rescale textures with a different size. Represents the size in pixels of the sprite of a 1x1 block.
    pub texturescale: f32,
    /// If true, bleeding is skipped and no content icons are generated.
    pub pregenerated: bool,
    /// If set, load the mod content in this order by content names.
    pub content_order: Option<Vec<String>>,
    /// Mod from an older major version that is compatible with the latest one as well.
    pub legacy_compatible: bool,
}

impl Default for ModMeta {
    fn default() -> Self {
        ModMeta {
            name: None,
            internal_name: None,
            min_game_version: Some("0".to_string()),
            display_name: None,
            author: None,
            description: None,
            subtitle: None,
            version: None,
            main: None,
            repo: None,
            dependencies: Vec::new(),
            soft_dependencies: Vec::new(),
            hidden: false,
            java: false,
            ios_compatible: false,
            texturescale: 1.0,
            pregenerated: false,
            content_order: None,
            legacy_compatible: false,
        }
    }
}

fn json_string(v: &JsonValue) -> Option<String> {
    if v.is_null() {
        None
    } else {
        v.as_string()
    }
}

fn json_strings(v: &JsonValue) -> Vec<String> {
    let mut out = Vec::new();
    if v.is_array() {
        let mut child = v.child();
        while let Some(c) = child {
            out.push(c.as_string().unwrap_or_default());
            child = c.next();
        }
    } else {
        panic!("SerializationException: Expected an array of strings");
    }
    out
}

impl ModMeta {
    /// `json.fromJson(ModMeta.class, ...)`: the fields of `data` that the class has.
    pub fn from_json(data: &JsonValue) -> ModMeta {
        let mut m = ModMeta::default();
        let mut child = data.child();
        while let Some(c) = child {
            let name = c.name().unwrap_or_default();
            match name.as_str() {
                "name" => m.name = json_string(&c),
                "internalName" => m.internal_name = json_string(&c),
                "minGameVersion" => m.min_game_version = json_string(&c),
                "displayName" => m.display_name = json_string(&c),
                "author" => m.author = json_string(&c),
                "description" => m.description = json_string(&c),
                "subtitle" => m.subtitle = json_string(&c),
                "version" => m.version = json_string(&c),
                "main" => m.main = json_string(&c),
                "repo" => m.repo = json_string(&c),
                "dependencies" => m.dependencies = json_strings(&c),
                "softDependencies" => m.soft_dependencies = json_strings(&c),
                "hidden" => m.hidden = c.as_boolean(),
                "java" => m.java = c.as_boolean(),
                "iosCompatible" => m.ios_compatible = c.as_boolean(),
                "texturescale" => m.texturescale = c.as_float(),
                "pregenerated" => m.pregenerated = c.as_boolean(),
                "contentOrder" => m.content_order = Some(json_strings(&c)),
                "legacyCompatible" => m.legacy_compatible = c.as_boolean(),
                _ => {}
            }
            child = c.next();
        }
        m
    }

    /// Some mods are known to cause issues with the game; this detects and returns whether a mod is manually blacklisted.
    /// `isBlacklisted()`
    pub fn is_blacklisted(&self) -> bool {
        let name = self.name.clone().unwrap_or_default();
        BLACKLISTED_MODS.contains(&name.as_str()) || BLACKLISTED_MODS.contains(&format!("{}:{}", name, self.version.clone().unwrap_or_else(|| "null".into())).as_str())
    }

    /// `shortDescription()`
    pub fn short_description(&self) -> String {
        let max = Vars::maxModSubtitleLength;
        let text = match &self.subtitle {
            Some(s) => s.clone(),
            None => match &self.description {
                Some(d) if d.encode_utf16().count() as i32 <= max => d.clone(),
                _ => String::new(),
            },
        };
        Strings::truncate_ellipsis(&text, max, "...")
    }

    /// removes all colors
    /// `cleanup()`
    pub fn cleanup(&mut self) {
        if let Some(n) = &self.name {
            self.name = Some(Strings::strip_colors(n));
        }
        if let Some(n) = &self.display_name {
            self.display_name = Some(Strings::strip_colors(n));
        }
        if self.display_name.is_none() {
            self.display_name = self.name.clone();
        }
        if self.version.is_none() {
            self.version = Some("0".to_string());
        }
        if let Some(n) = &self.author {
            self.author = Some(Strings::strip_colors(n));
        }
        if let Some(n) = &self.description {
            self.description = Some(Strings::strip_colors(n));
        }
        if let Some(n) = &self.subtitle {
            self.subtitle = Some(Strings::strip_colors(n).replace('\n', ""));
        }
        if let Some(n) = &self.name {
            self.internal_name = Some(n.to_lowercase().replace(' ', "-"));
        }
    }

    /// `getMinMajor()`
    pub fn get_min_major(&self) -> i32 {
        let ver = self.min_game_version.clone().unwrap_or_else(|| "0".to_string());
        match ver.find('.') {
            Some(dot) => Strings::parse_int_or(&ver[..dot], 0),
            None => Strings::parse_int_or(&ver, 0),
        }
    }
}

impl std::fmt::Display for ModMeta {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = |s: &Option<String>| s.clone().unwrap_or_else(|| "null".to_string());
        write!(
            f,
            "ModMeta{{name='{}', minGameVersion='{}', displayName='{}', author='{}', description='{}', subtitle='{}', version='{}', main='{}', repo='{}', dependencies=[{}], softDependencies=[{}], hidden={}, java={}, texturescale={}, pregenerated={}}}",
            n(&self.name),
            n(&self.min_game_version),
            n(&self.display_name),
            n(&self.author),
            n(&self.description),
            n(&self.subtitle),
            n(&self.version),
            n(&self.main),
            n(&self.repo),
            self.dependencies.join(", "),
            self.soft_dependencies.join(", "),
            self.hidden,
            self.java,
            arc_core::rt::java::float_to_string(self.texturescale),
            self.pregenerated
        )
    }
}

/// `Mods.ModDependency`
#[derive(Clone)]
pub struct ModDependency {
    pub name: String,
    pub required: bool,
}

impl ModDependency {
    /// `ModDependency(String name, boolean required)`
    pub fn new(name: &str, required: bool) -> ModDependency {
        ModDependency { name: name.to_string(), required }
    }
}

/// `Mods.ModResolutionContext`
pub struct ModResolutionContext {
    pub dependencies: ObjectMap<String, Vec<ModDependency>>,
    pub visited: arc_core::struct_::object_set::ObjectSet<String>,
    pub ordered: OrderedSet<String>,
    pub invalid: OrderedMap<String, ModState>,
}

impl ModResolutionContext {
    pub fn new() -> ModResolutionContext {
        ModResolutionContext { dependencies: ObjectMap::new(), visited: arc_core::struct_::object_set::ObjectSet::new(), ordered: OrderedSet::new(), invalid: OrderedMap::new() }
    }
}

impl Default for ModResolutionContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Represents a mod's state. May be a jar file, folder or zip.
/// `Mods.LoadedMod`
pub struct LoadedMod {
    /// The location of this mod's zip file/folder on the disk.
    pub file: Fi,
    /// The root zip file; points to the contents of this mod. In the case of folders, this is the same as the mod's file.
    pub root: Fi,
    /// The mod's main class; may be null.
    pub main: Option<Rc<dyn Mod>>,
    /// Internal mod name. Used for textures.
    pub name: String,
    /// This mod's metadata.
    pub meta: ModMeta,
    /// This mod's dependencies as already-loaded mods.
    pub dependencies: RefCell<Vec<Option<Rc<LoadedMod>>>>,
    /// This mod's soft dependencies as already-loaded mods.
    pub soft_dependencies: RefCell<Vec<Option<Rc<LoadedMod>>>>,
    /// All missing required dependencies of this mod as strings.
    pub missing_dependencies: RefCell<Vec<String>>,
    /// All missing soft dependencies of this mod as strings.
    pub missing_soft_dependencies: RefCell<Vec<String>>,
    /// Content with initialization code.
    pub errored_content: RefCell<Vec<&'static dyn ContentT>>,
    /// Current state of this mod.
    pub state: Cell<ModState>,
    /// Icon texture. Should be disposed.
    pub icon_texture: RefCell<Option<Rc<Texture>>>,
    /// Class loader for JAR mods. Null if the mod isn't loaded or this isn't a jar mod.
    pub loader: Option<Rc<ModClassLoader>>,
}

impl LoadedMod {
    /// `LoadedMod(Fi file, Fi root, Mod main, ClassLoader loader, ModMeta meta)`
    pub fn new(file: Fi, root: Fi, main: Option<Rc<dyn Mod>>, loader: Option<Rc<ModClassLoader>>, meta: ModMeta) -> LoadedMod {
        let name = meta.name.clone().unwrap_or_default().to_lowercase().replace(' ', "-");
        LoadedMod {
            file,
            root,
            main,
            name,
            meta,
            dependencies: RefCell::new(Vec::new()),
            soft_dependencies: RefCell::new(Vec::new()),
            missing_dependencies: RefCell::new(Vec::new()),
            missing_soft_dependencies: RefCell::new(Vec::new()),
            errored_content: RefCell::new(Vec::new()),
            state: Cell::new(ModState::enabled),
            icon_texture: RefCell::new(None),
            loader,
        }
    }

    /// @return whether this is a java class mod.
    /// `isJava()`
    pub fn is_java(&self) -> bool {
        self.meta.java || self.main.is_some() || self.meta.main.is_some()
    }

    /// `getRepo()`
    pub fn get_repo(&self) -> Option<String> {
        Core::settings().get_string_or(&format!("mod-{}-repo", self.name), self.meta.repo.as_deref())
    }

    /// `setRepo(String repo)`
    pub fn set_repo(&self, repo: &str) {
        Core::settings().put(&format!("mod-{}-repo", self.name), repo.to_string());
    }

    /// `enabled()`
    pub fn enabled(&self) -> bool {
        self.state.get() == ModState::enabled || self.state.get() == ModState::contentErrors
    }

    /// `shouldBeEnabled()`
    pub fn should_be_enabled(&self) -> bool {
        Core::settings().get_bool_or(&format!("mod-{}-enabled", self.name), true)
    }

    /// `failed()`
    pub fn failed(&self) -> bool {
        Core::settings().get_bool_or(&format!("mod-{}-failed", self.name), false)
    }

    /// `hasUnmetDependencies()`
    pub fn has_unmet_dependencies(&self) -> bool {
        !self.missing_dependencies.borrow().is_empty()
    }

    /// `hasContentErrors()`
    pub fn has_content_errors(&self) -> bool {
        !self.errored_content.borrow().is_empty()
    }

    /// @return whether this mod is supported by the game version
    /// `isSupported()`
    pub fn is_supported(&self) -> bool {
        //no unsupported mods on servers
        if Vars::headless() {
            return true;
        }

        if self.is_outdated() || self.is_blacklisted() {
            return false;
        }

        Version::is_at_least(self.meta.min_game_version.as_deref())
    }

    /// Some mods are known to cause issues with the game; this detects and returns whether a mod is manually blacklisted.
    /// `isBlacklisted()`
    pub fn is_blacklisted(&self) -> bool {
        self.meta.is_blacklisted()
    }

    /// @return whether this mod is outdated, i.e. not compatible with v8.
    /// `isOutdated()`
    pub fn is_outdated(&self) -> bool {
        self.get_min_major() < (if self.is_java() { Vars::minJavaModGameVersion } else { Vars::minModGameVersion }) && !self.meta.legacy_compatible
    }

    /// `getMinMajor()`
    pub fn get_min_major(&self) -> i32 {
        self.meta.get_min_major()
    }

    /// `dispose()`
    pub fn dispose(&self) {
        if let Some(t) = self.icon_texture.borrow_mut().take() {
            t.dispose();
        }
    }

    /// `getSteamID()`
    pub fn get_steam_id(&self) -> Option<String> {
        Core::settings().get_string(&format!("{}-steamid", self.name))
    }

    /// `hasSteamID()`
    pub fn has_steam_id(&self) -> bool {
        self.get_steam_id().is_some_and(|s| !s.is_empty())
    }

    /// `addSteamID(String id)`
    pub fn add_steam_id(&self, id: &str) {
        Core::settings().put(&format!("{}-steamid", self.name), id.to_string());
    }

    /// `removeSteamID()`
    pub fn remove_steam_id(&self) {
        Core::settings().remove(&format!("{}-steamid", self.name));
    }

    /// `steamTitle()`
    pub fn steam_title(&self) -> String {
        self.meta.name.clone().unwrap_or_default()
    }

    /// `steamDescription()`
    pub fn steam_description(&self) -> Option<String> {
        self.meta.description.clone()
    }

    /// `steamTag()`
    pub fn steam_tag(&self) -> String {
        "mod".to_string()
    }

    /// `createSteamFolder(String id)`
    pub fn create_steam_folder(&self, _id: &str) -> Fi {
        self.file.clone()
    }

    /// `createSteamPreview(String id)`
    pub fn create_steam_preview(&self, _id: &str) -> Fi {
        self.file.child("preview.png")
    }

    /// `prePublish()`
    pub fn pre_publish(&self) -> bool {
        if !self.file.is_directory() {
            Vars::ui().show_error_message("@mod.folder.missing");
            return false;
        }

        if !self.file.child("preview.png").exists() {
            Vars::ui().show_error_message("@mod.preview.missing");
            return false;
        }

        true
    }
}

impl std::fmt::Display for LoadedMod {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LoadedMod{{file={}, root={}, name='{}'}}", self.file.path(), self.root.path(), self.name)
    }
}

/// `Mods`
pub struct Mods {
    main_loader: ModClassLoader,
    scripts: RefCell<Option<Rc<Scripts>>>,
    parser: ContentParser,
    bundles: RefCell<ObjectMap<String, Vec<Fi>>>,
    /// Ordered mods cache. Set to null to invalidate.
    last_ordered_mods: RefCell<Option<Vec<Rc<LoadedMod>>>>,
    mods: RefCell<Vec<Rc<LoadedMod>>>,
    new_imports: RefCell<Vec<Rc<LoadedMod>>>,
    metas: RefCell<HashMap<TypeId, ModMeta>>,
    requires_reload: Cell<bool>,
    self_ref: RefCell<Weak<Mods>>,
}

impl Mods {
    /// `Mods()`
    pub fn new() -> Rc<Mods> {
        let m = Rc::new(Mods {
            main_loader: ModClassLoader::new(),
            scripts: RefCell::new(None),
            parser: ContentParser::new(),
            bundles: RefCell::new(ObjectMap::new()),
            last_ordered_mods: RefCell::new(Some(Vec::new())),
            mods: RefCell::new(Vec::new()),
            new_imports: RefCell::new(Vec::new()),
            metas: RefCell::new(HashMap::new()),
            requires_reload: Cell::new(false),
            self_ref: RefCell::new(Weak::new()),
        });
        *m.self_ref.borrow_mut() = Rc::downgrade(&m);
        let weak = Rc::downgrade(&m);
        std::mem::forget(Events::on(move |_: &ClientLoadEvent| {
            let weak = weak.clone();
            arc_core::rt::main_post::post(move || {
                if let Some(m) = weak.upgrade() {
                    m.check_warnings();
                }
            });
        }));
        m
    }

    /// @return the main class loader for all mods
    /// `mainLoader()`
    pub fn main_loader(&self) -> &ModClassLoader {
        &self.main_loader
    }

    /// @return the folder where configuration files for this mod should go. Call this in init().
    /// `getConfigFolder(Mod mod)`
    pub fn get_config_folder(&self, mod_: &dyn Mod) -> Fi {
        let name = {
            let metas = self.metas.borrow();
            let Some(load) = metas.get(&mod_.as_any().type_id()) else { panic!("IllegalArgumentException: Mod is not loaded yet (or missing)!") };
            load.name.clone().unwrap_or_default()
        };
        let result = Vars::mod_directory().child(&name);
        result.mkdirs();
        result
    }

    /// @return a file named 'config.json' in the config folder for the specified mod. Call this in init().
    /// `getConfig(Mod mod)`
    pub fn get_config(&self, mod_: &dyn Mod) -> Fi {
        self.get_config_folder(mod_).child("config.json")
    }

    /// Returns a list of files per mod subdirectory.
    /// `listFiles(String directory, Cons2<LoadedMod, Fi> cons)`
    pub fn list_files(&self, directory: &str, mut cons: impl FnMut(&Rc<LoadedMod>, &Fi)) {
        self.each_enabled(|mod_| {
            let file = mod_.root.child(directory);
            if file.exists() {
                for child in file.list() {
                    if !child.is_directory() {
                        cons(mod_, &child);
                    }
                }
            }
        });
    }

    /// @return the loaded mod found by name, or null if not found.
    /// `getMod(String name)`
    pub fn get_mod(&self, name: &str) -> Option<Rc<LoadedMod>> {
        self.mods.borrow().iter().find(|m| m.name == name).cloned()
    }

    /// @return the loaded mod found by class, or null if not found.
    /// `getMod(Class<? extends Mod> type)`
    pub fn get_mod_class(&self, type_: TypeId) -> Option<Rc<LoadedMod>> {
        self.mods.borrow().iter().find(|m| m.main.as_ref().is_some_and(|main| main.as_any().type_id() == type_)).cloned()
    }

    /// Imports an external mod file. Folders are not supported here.
    /// `importMod(Fi file)`
    pub fn import_mod(&self, file: &Fi) -> Result<Rc<LoadedMod>, Throwable> {
        self.import_mod_force(file, true)
    }

    /// Imports an external mod file. Folders are not supported here.
    /// `importMod(Fi file, boolean forceEnable)`
    pub fn import_mod_force(&self, file: &Fi, force_enable: bool) -> Result<Rc<LoadedMod>, Throwable> {
        //for some reason, android likes to add colons to file names, e.g. primary:ExampleJavaMod.jar, which breaks dexing
        let base_name = file.name_without_extension().replace([':', ' '], "_");
        let mut final_name = base_name.clone();
        //find a name to prevent any name conflicts
        let mut count = 1;
        while Vars::mod_directory().child(&format!("{final_name}.zip")).exists() {
            final_name = format!("{base_name}{count}");
            count += 1;
        }

        let dest = Vars::mod_directory().child(&format!("{final_name}.zip"));

        let result = arc_core::rt::throwable::try_catch(|| {
            file.copy_to(&dest);

            let loaded = self.load_mod(&dest, true, true);
            self.mods.borrow_mut().push(loaded.clone());
            self.new_imports.borrow_mut().push(loaded.clone());
            //invalidate ordered mods cache
            *self.last_ordered_mods.borrow_mut() = None;
            self.requires_reload.set(true);
            //enable the mod on import
            Core::settings().put(&format!("mod-{}-failed", loaded.name), false);
            if force_enable {
                Core::settings().put(&format!("mod-{}-enabled", loaded.name), true);
            }
            self.sort_mods();
            //try to load the mod's icon so it displays on import
            let weak = self.self_ref.borrow().clone();
            let l2 = loaded.clone();
            arc_core::rt::main_post::post(move || {
                if let Some(m) = weak.upgrade() {
                    m.load_icon(&l2);
                }
            });

            Events::fire_enum(Trigger::importMod);

            loaded
        });
        match result {
            Ok(m) => Ok(m),
            Err(e) => {
                dest.delete();
                // `throw new IOException(t)`
                Err(if e.class_name.ends_with("IOException") { e } else { Throwable::new("java.io.IOException", Some(&e.to_string())).with_cause(e) })
            }
        }
    }

    /// `loadIcons()`
    fn load_icons(&self) {
        let mods: Vec<Rc<LoadedMod>> = self.mods.borrow().clone();
        for mod_ in mods {
            self.load_icon(&mod_);
        }
    }

    /// `loadIcon(LoadedMod mod)`
    pub fn load_icon(&self, mod_: &Rc<LoadedMod>) {
        //try to load icon for each mod that can have one
        if Vars::headless() {
            return;
        }

        let mut icon = mod_.root.child("icon.png");
        if !icon.exists() {
            icon = mod_.root.child("preview.png");
        }
        if !icon.exists() {
            return;
        }

        let r = arc_core::rt::throwable::try_catch(|| {
            let t = Texture::new_file(&icon);
            t.set_filter(arc_core::graphics::texture::TextureFilter::linear);
            *mod_.icon_texture.borrow_mut() = Some(Rc::new(t));
        });
        if let Err(t) = r {
            Log::err("Failed to load icon for mod '@'.", &[&mod_.name, &t.get_message().unwrap_or("null")]);
        }
    }

    /// Removes a mod file and marks it for requiring a restart.
    /// `removeMod(LoadedMod mod)`
    pub fn remove_mod(&self, mod_: &Rc<LoadedMod>) {
        let mut deleted = true;

        if mod_.loader.is_some() {
            ClassLoaderCloser::close(mod_.loader.as_deref());
        }

        if mod_.root.is_zip() {
            mod_.root.delete();
        }

        deleted &= if mod_.file.is_directory() { mod_.file.delete_directory() } else { mod_.file.delete() };

        if !deleted {
            Vars::ui().show_error_message("@mod.delete.error");
            return;
        }
        self.mods.borrow_mut().retain(|m| !Rc::ptr_eq(m, mod_));
        self.new_imports.borrow_mut().retain(|m| !Rc::ptr_eq(m, mod_));
        mod_.dispose();
        if mod_.state.get() != ModState::disabled {
            self.requires_reload.set(true);
        }
    }

    /// The content parser (`ContentParser parser`).
    pub fn content_parser(&self) -> &ContentParser {
        &self.parser
    }

    /// `getScripts()`
    pub fn get_scripts(&self) -> Rc<Scripts> {
        self.scripts.borrow_mut().get_or_insert_with(|| Rc::new(Scripts::new())).clone()
    }

    /// @return whether the scripting engine has been initialized.
    /// `hasScripts()`
    pub fn has_scripts(&self) -> bool {
        self.scripts.borrow().is_some()
    }

    /// `requiresReload()`
    pub fn requires_reload(&self) -> bool {
        self.requires_reload.get()
    }

    /// @return whether to skip mod loading due to previous initialization failure.
    /// `skipModLoading()`
    pub fn skip_mod_loading(&self) -> bool {
        Vars::failed_to_launch() && Core::settings().get_bool_or("modcrashdisable", true)
    }

    /// Loads all mods from the folder, but does not call any methods on them.
    /// `load()`
    pub fn load(&self) {
        let mut candidates: Vec<Fi> = Vec::new();

        // Add local mods
        for f in Vars::mod_directory().list() {
            if f.ext_equals("jar") || f.ext_equals("zip") || (f.is_directory() && META_FILES.iter().any(|meta| self.resolve_root(&f).child(meta).exists())) {
                candidates.push(f);
            }
        }

        // Add Steam workshop mods
        let workshop = Vars::platform().get_workshop_content();
        candidates.extend(workshop.iter().cloned());

        let mut mapping: ObjectMap<String, Fi> = ObjectMap::new();
        let mut metas: Vec<ModMeta> = Vec::new();

        for file in &candidates {
            let meta = arc_core::rt::throwable::try_catch(|| {
                let root = if file.is_directory() { file.clone() } else { ZipFi::new(file) };
                self.find_meta(&self.resolve_root(&root))
            })
            .ok()
            .flatten();

            let Some(meta) = meta else { continue };
            if meta.name.is_none() {
                continue;
            }
            mapping.put(meta.internal_name.clone().unwrap_or_default(), file.clone());
            metas.push(meta);
        }

        let resolved = self.resolve_dependencies(&metas);
        for (key, state) in resolved.entries() {
            let file = mapping.get(key).cloned().expect("mod file");
            let steam = workshop.iter().any(|w| w.path() == file.path());

            Log::debug("[Mods] Loading mod @", &[&file.path()]);

            let r = arc_core::rt::throwable::try_catch(|| {
                let mod_ = self.load_mod(&file, false, *state == ModState::enabled);
                mod_.state.set(*state);
                self.mods.borrow_mut().push(mod_.clone());
                //invalidate ordered mods cache
                *self.last_ordered_mods.borrow_mut() = None;
                if steam {
                    mod_.add_steam_id(&file.name());
                }
            });
            if let Err(e) = r {
                let msg = e.get_message().unwrap_or("null").to_string();
                if msg.contains("mindustry.plugin.Plugin") {
                    Log::warn("Plugin '@' is outdated and needs to be ported to v7! Update its main class to inherit from 'mindustry.mod.Plugin'.", &[&file.name()]);
                } else if steam {
                    Log::err("Failed to load mod workshop file @. Skipping.", &[&file.path()]);
                    Log::err_throwable(&e);
                } else {
                    Log::err("Failed to load mod file @. Skipping.", &[&file.path()]);
                    Log::err_throwable(&e);
                }
            }
        }

        // Resolve the state
        let mods: Vec<Rc<LoadedMod>> = self.mods.borrow().clone();
        for m in &mods {
            self.update_dependencies(m);
        }
        for mod_ in &mods {
            // Skip mods where the state has already been resolved
            if mod_.state.get() != ModState::enabled {
                continue;
            }
            if !mod_.is_supported() {
                mod_.state.set(ModState::unsupported);
            } else if !mod_.should_be_enabled() {
                mod_.state.set(ModState::disabled);
            }
        }

        self.sort_mods();
        self.build_files();
    }

    /// `sortMods()`
    fn sort_mods(&self) {
        //sort mods to make sure servers handle them properly and they appear correctly in the dialog
        self.mods.borrow_mut().sort_by(|a, b| {
            a.state.get().ordinal().cmp(&b.state.get().ordinal()).then_with(|| string_compare_to(&a.name, &b.name).cmp(&0))
        });
    }

    /// `updateDependencies(LoadedMod mod)`
    fn update_dependencies(&self, mod_: &Rc<LoadedMod>) {
        mod_.dependencies.borrow_mut().clear();
        mod_.missing_dependencies.borrow_mut().clear();
        mod_.missing_soft_dependencies.borrow_mut().clear();
        *mod_.dependencies.borrow_mut() = mod_.meta.dependencies.iter().map(|d| self.locate_mod(d)).collect();
        *mod_.soft_dependencies.borrow_mut() = mod_.meta.soft_dependencies.iter().map(|d| self.locate_mod(d)).collect();

        for (i, dep) in mod_.dependencies.borrow().iter().enumerate() {
            if dep.is_none() {
                mod_.missing_dependencies.borrow_mut().push(mod_.meta.dependencies[i].clone());
            }
        }
        for (i, dep) in mod_.soft_dependencies.borrow().iter().enumerate() {
            if dep.is_none() {
                mod_.missing_soft_dependencies.borrow_mut().push(mod_.meta.soft_dependencies[i].clone());
            }
        }
    }

    /// @return mods ordered in the correct way needed for dependencies.
    /// `orderedMods()`
    pub fn ordered_mods(&self) -> Vec<Rc<LoadedMod>> {
        //update cache if it's "dirty"/empty
        if self.last_ordered_mods.borrow().is_none() {
            //only enabled mods participate; this state is resolved in load()
            let enabled: Vec<Rc<LoadedMod>> = self.mods.borrow().iter().filter(|m| m.enabled()).cloned().collect();

            let metas: Vec<ModMeta> = enabled.iter().map(|m| m.meta.clone()).collect();
            let ordered: Vec<Rc<LoadedMod>> = self
                .resolve_dependencies(&metas)
                .ordered_keys()
                .iter()
                .filter_map(|k| enabled.iter().find(|m| m.meta.internal_name.as_deref() == Some(k.as_str())).cloned())
                .collect();
            *self.last_ordered_mods.borrow_mut() = Some(ordered);
        }
        self.last_ordered_mods.borrow().clone().unwrap_or_default()
    }

    /// `locateMod(String name)`
    pub fn locate_mod(&self, name: &str) -> Option<Rc<LoadedMod>> {
        self.mods.borrow().iter().find(|m| m.enabled() && m.name == name).cloned()
    }

    /// `buildFiles()`
    fn build_files(&self) {
        for mod_ in self.ordered_mods() {
            let zip_folder = !mod_.file.is_directory() && mod_.root.parent_opt().is_some();
            let parent_name = if zip_folder { Some(mod_.root.name()) } else { None };
            for file in mod_.root.list() {
                //ignore special folders like bundles or sprites
                if file.is_directory() && !SPECIAL_FOLDERS.contains(&file.name().as_str()) {
                    file.walk(&mut |f: Fi| {
                        let path = f.path();
                        let key = if mod_.file.is_directory() {
                            path[1 + mod_.file.path().len()..].to_string()
                        } else if zip_folder {
                            path[parent_name.as_ref().unwrap().len() + 1..].to_string()
                        } else {
                            path.clone()
                        };
                        Vars::tree().add_file(&key, f);
                    });
                }
            }

            //load up bundles.
            let folder = mod_.root.child("bundles");
            if folder.exists() {
                for file in folder.list() {
                    if file.name().starts_with("bundle") && file.extension() == "properties" {
                        let name = file.name_without_extension();
                        let mut bundles = self.bundles.borrow_mut();
                        if let Some(list) = bundles.get_mut(&name) {
                            list.push(file);
                        } else {
                            bundles.put(name, vec![file]);
                        }
                    }
                }
            }
        }
        Events::fire(&FileTreeInitEvent);

        //add new keys to each bundle
        let mut bundle = Some(Core::bundle());
        while let Some(b) = bundle {
            let str_ = b.get_locale().to_string();
            let locale = format!("bundle{}", if str_.is_empty() { String::new() } else { format!("_{str_}") });
            let files: Vec<Fi> = self.bundles.borrow().get(&locale).cloned().unwrap_or_default();
            for file in files {
                let r = arc_core::rt::throwable::try_catch(|| {
                    let text = file.read_string();
                    b.with_properties(|p| arc_core::util::io::properties_utils::PropertiesUtils::load(p, &text));
                });
                if let Err(e) = r {
                    Log::err("Error loading bundle: @/@ @", &[&file.path(), &locale, &e.get_message().unwrap_or("null")]);
                }
            }
            bundle = b.get_parent();
        }
    }

    /// Check all warnings related to content and show relevant dialogs. Client only.
    /// `checkWarnings()`
    //TODO move to another class, Mods.java should not handle UI
    fn check_warnings(&self) {
        //show 'scripts have errored' info
        if self.scripts.borrow().as_ref().is_some_and(|s| s.has_errored()) {
            Vars::ui().show_error_message("@mod.scripts.disable");
        }

        //show list of errored content
        if self.mods.borrow().iter().any(|m| m.has_content_errors()) {
            if let Some(l) = Vars::ui().loadfrag.borrow().as_ref() {
                l.hide();
            }
            show_content_errors(&self.mods.borrow());
        }

        //show list of missing dependencies
        let to_check: Vec<Rc<LoadedMod>> = self.mods.borrow().iter().filter(|m| m.should_be_enabled() && m.has_unmet_dependencies()).cloned().collect();
        if !to_check.is_empty() {
            if let Some(l) = Vars::ui().loadfrag.borrow().as_ref() {
                l.hide();
            }
            self.check_dependencies(&to_check, false);
        }
    }

    /// Assume mods in toCheck are missing dependencies.
    /// `checkDependencies(Seq<LoadedMod> toCheck, boolean soft)`
    fn check_dependencies(&self, to_check: &[Rc<LoadedMod>], soft: bool) {
        let weak = self.self_ref.borrow().clone();
        show_dependency_errors(to_check, soft, Rc::new(move |imports: Vec<String>| {
            if let Some(m) = weak.upgrade() {
                m.download_dependencies(&imports);
            }
        }));
    }

    /// `downloadDependencies(Seq<String> toImport)`
    fn download_dependencies(&self, to_import: &[String]) {
        let browser = Vars::ui().mods.borrow().as_ref().and_then(|m| m.browser.borrow().clone());
        let Some(browser) = browser else { return };
        let weak = self.self_ref.borrow().clone();
        browser.download_dependencies(
            to_import.to_vec(),
            Rc::new(move |results| {
                if let Some(m) = weak.upgrade() {
                    m.requires_reload.set(m.requires_reload.get() | !results.is_empty());
                }
            }),
        );
    }

    /// `reload()`
    pub fn reload(&self) {
        let imports: Vec<Rc<LoadedMod>> = self.new_imports.borrow().clone();
        for m in &imports {
            self.update_dependencies(m);
        }
        self.new_imports.borrow_mut().retain(|m| !(m.missing_dependencies.borrow().is_empty() && m.soft_dependencies.borrow().is_empty()));

        let pending: Vec<Rc<LoadedMod>> = self.new_imports.borrow().clone();
        if !pending.is_empty() {
            let soft = pending.iter().any(|m| !m.soft_dependencies.borrow().is_empty());
            self.check_dependencies(&pending, soft);
        } else {
            Vars::ui().show_info_on_hidden(
                "@mods.reloadexit",
                Rc::new(|| {
                    Log::info("Exiting to reload mods.", &[]);
                    Core::app().exit();
                }),
            );
        }
    }

    /// `hasContentErrors()`
    pub fn has_content_errors(&self) -> bool {
        self.mods.borrow().iter().any(|m| m.has_content_errors()) || self.scripts.borrow().as_ref().is_some_and(|s| s.has_errored())
    }

    /// This must be run on the main thread!
    /// `loadScripts()`
    pub fn load_scripts(&self) {
        if Vars::skip_mod_code() {
            return;
        }

        self.each_enabled(|mod_| {
            if mod_.root.child("scripts").exists() {
                Vars::content().set_current_mod(Some(mod_.clone()));
                //if there's only one script file, use it (for backwards compatibility); if there isn't, use "main.js"
                let all_scripts: Vec<Fi> = mod_.root.child("scripts").find_all().iter().filter(|f| f.ext_equals("js")).cloned().collect();
                let main = if all_scripts.len() == 1 { all_scripts[0].clone() } else { mod_.root.child("scripts").child("main.js") };
                if main.exists() && !main.is_directory() {
                    let r = arc_core::rt::throwable::try_catch(|| {
                        self.get_scripts().run(mod_, &main);
                    });
                    if let Err(e) = r {
                        let (name, mname) = (main.name(), mod_.meta.name.clone().unwrap_or_default());
                        arc_core::rt::main_post::post(move || {
                            Log::err("Error loading main script @ for mod @.", &[&name, &mname]);
                            Log::err_throwable(&e);
                        });
                    }
                } else {
                    let mname = mod_.meta.name.clone().unwrap_or_default();
                    arc_core::rt::main_post::post(move || Log::err("No main.js found for mod @.", &[&mname]));
                }
            }
        });
        Vars::content().set_current_mod(None);
    }

    /// Creates all the content found in mod files.
    /// `loadContent()`
    pub fn load_content(&self) {
        //load class mod content first
        for mod_ in self.ordered_mods() {
            //hidden mods can't load content
            if let Some(main) = &mod_.main {
                if !mod_.meta.hidden {
                    Vars::content().set_current_mod(Some(mod_.clone()));
                    main.load_content();
                }
            }
        }

        Vars::content().set_current_mod(None);

        struct LoadRun {
            type_: ContentType,
            file: Fi,
            mod_: Rc<LoadedMod>,
        }

        let mut runs: Vec<LoadRun> = Vec::new();

        for mod_ in self.ordered_mods() {
            let mut unordered: Vec<LoadRun> = Vec::new();
            let mut ordered: ObjectMap<String, LoadRun> = ObjectMap::new();
            let content_order = mod_.meta.content_order.clone();

            if mod_.root.child("content").exists() {
                let content_root = mod_.root.child("content");
                for type_ in ContentType::all {
                    let lower = type_.name().to_lowercase();
                    //search both the proper folder name (e.g. "weather", "statuses") and the old nonsensical folder names ("weathers", "status")
                    let old_name = format!("{}{}", lower, if lower.ends_with('s') { "" } else { "s" });
                    let folder_name = type_.folder_name();
                    let folders: [Option<Fi>; 2] = [if old_name == folder_name { None } else { Some(content_root.child(&old_name)) }, Some(content_root.child(folder_name))];

                    for folder in folders.into_iter().flatten() {
                        if folder.exists() {
                            for file in folder.find_all().iter() {
                                if !(file.ext_equals("json") || file.ext_equals("hjson")) {
                                    continue;
                                }
                                //if this is part of the ordered content, put it aside to be dealt with later
                                if content_order.as_ref().is_some_and(|o| o.contains(&file.name_without_extension())) {
                                    ordered.put(file.name_without_extension(), LoadRun { type_: *type_, file: file.clone(), mod_: mod_.clone() });
                                } else {
                                    unordered.push(LoadRun { type_: *type_, file: file.clone(), mod_: mod_.clone() });
                                }
                            }
                        }
                    }
                }
            }

            //ordered content will be loaded first, if it exists
            if let Some(order) = &content_order {
                for content_name in order {
                    match ordered.remove(content_name) {
                        Some(run) => runs.push(run),
                        None => Log::warn("Cannot find content defined in contentOrder: @", &[content_name]),
                    }
                }
            }

            //unordered content is sorted alphabetically per mod
            unordered.sort_by(|a, b| {
                let m = string_compare_to(&a.mod_.name, &b.mod_.name);
                if m != 0 {
                    return m.cmp(&0);
                }
                string_compare_to(&a.file.name(), &b.file.name()).cmp(&0)
            });
            runs.extend(unordered);
        }

        for l in &runs {
            let current = Vars::content().get_last_added();
            let r = arc_core::rt::throwable::try_catch(|| {
                //this binds the content but does not load it entirely
                self.parser.parse(&l.mod_, &l.file.name_without_extension(), &l.file.read_string(), &l.file, l.type_)
            });
            match r.unwrap_or_else(Err) {
                Ok(loaded) => {
                    let file = loaded.content().minfo.borrow().source_file.as_ref().map_or(String::new(), |f| f.name_without_extension());
                    Log::debug("[@] Loaded '@'.", &[&l.mod_.meta.name.clone().unwrap_or_default(), &file]);
                }
                Err(error) => {
                    let last = Vars::content().get_last_added();
                    let content: &'static dyn ContentT = match (current, last) {
                        (Some(a), Some(b)) if !same_content(a, b) => b,
                        (None, Some(b)) => b,
                        _ => ErrorContent::new(),
                    };
                    self.parser.mark_error_file(content, &l.mod_, &l.file, &error);
                }
            }
        }

        //this finishes parsing content fields
        self.parser.finish_parsing();

        crate::ai::unit_stance::UnitStance::load_after_mods();

        Events::fire(&ModContentLoadEvent);
    }

    /// `loadModPatches()`
    pub fn load_mod_patches(&self) {
        for mod_ in self.ordered_mods() {
            if mod_.root.child("patches").exists() {
                let name = mod_.meta.name.clone().unwrap_or_default();
                let r = arc_core::rt::throwable::try_catch(|| {
                    let mut patches: Vec<Fi> = mod_.root.child("patches").find_all_by(|f| f.ext_equals("json") || f.ext_equals("hjson")).iter().cloned().collect();
                    if !patches.is_empty() {
                        // create a new patcher per mod so the fields don't get reset
                        let patcher = crate::mod_::data_patcher::DataPatcher::new();
                        patches.sort_by(|a, b| a.compare_to(b).cmp(&0));
                        let assets: Vec<_> = patches.iter().map(|f| crate::mod_::data_manager::DataManager::wrap(crate::mod_::data::patch_asset::PatchAsset::new(&f.read_string()))).collect();
                        patcher.apply(&assets, &[]);
                        // the patcher must stay alive: its changes are never undone (like Java, where nothing references it)
                        std::mem::forget(patcher);
                    }
                });
                if let Err(e) = r {
                    Log::err("Failed to apply patches from mod @: @", &[&name, &e.get_message().unwrap_or("null")]);
                }
            }
        }
    }

    /// `handleContentError(Content content, Throwable error)`
    pub fn handle_content_error(&self, content: &'static dyn ContentT, error: &arc_core::rt::throwable::Throwable) {
        self.parser.mark_error(content, error);
    }

    /// Adds a listener for parsed JSON objects.
    /// `addParseListener(ParseListener hook)`
    pub fn add_parse_listener(&self, hook: ParseListener) {
        self.parser.listeners.borrow_mut().push(hook);
    }

    /// @return a list of mods and versions, in the format name:version.
    /// `getModStrings()`
    pub fn get_mod_strings(&self) -> Vec<String> {
        self.mods.borrow().iter().filter(|l| !l.meta.hidden && l.enabled()).map(|l| format!("{}:{}", l.name, l.meta.version.clone().unwrap_or_else(|| "null".into()))).collect()
    }

    /// Makes a mod enabled or disabled. shifts it.
    /// `setEnabled(LoadedMod mod, boolean enabled)`
    pub fn set_enabled(&self, mod_: &Rc<LoadedMod>, enabled: bool) {
        if mod_.enabled() != enabled {
            Core::settings().put(&format!("mod-{}-enabled", mod_.name), enabled);
            Core::settings().put(&format!("mod-{}-failed", mod_.name), false);
            self.requires_reload.set(true);
            mod_.state.set(if enabled { ModState::enabled } else { ModState::disabled });
            let mods: Vec<Rc<LoadedMod>> = self.mods.borrow().clone();
            for m in &mods {
                self.update_dependencies(m);
            }
            self.sort_mods();
        }
    }

    /// @return the mods that the client is missing.
    /// The inputted array is changed to contain the extra mods that the client has but the server doesn't.
    /// `getIncompatibility(Seq<String> out)`
    pub fn get_incompatibility(&self, out: &mut Vec<String>) -> Vec<String> {
        let mods = self.get_mod_strings();
        let mut result = mods.clone();
        for mod_ in &mods {
            // `out.remove(mod)`
            if let Some(i) = out.iter().position(|o| o == mod_) {
                out.remove(i);
                if let Some(j) = result.iter().position(|o| o == mod_) {
                    result.remove(j);
                }
            }
        }
        result
    }

    /// `list()`
    pub fn list(&self) -> Vec<Rc<LoadedMod>> {
        self.mods.borrow().clone()
    }

    /// All mods, including disabled ones.
    /// `getMods()`
    pub fn get_mods(&self) -> Vec<Rc<LoadedMod>> {
        self.mods.borrow().clone()
    }

    /// Iterates through each mod with a main class.
    /// `eachClass(Cons<Mod> cons)`
    pub fn each_class(&self, mut cons: impl FnMut(&Rc<dyn Mod>)) {
        for p in self.ordered_mods() {
            if let Some(main) = &p.main {
                self.context_run(&p, || cons(main));
            }
        }
    }

    /// Iterates through each enabled mod.
    /// `eachEnabled(Cons<LoadedMod> cons)`
    pub fn each_enabled(&self, mut cons: impl FnMut(&Rc<LoadedMod>)) {
        for m in self.ordered_mods() {
            if m.enabled() {
                cons(&m);
            }
        }
    }

    /// `contextRun(LoadedMod mod, Runnable run)`
    pub fn context_run(&self, mod_: &Rc<LoadedMod>, run: impl FnOnce()) {
        if let Err(t) = arc_core::rt::throwable::try_catch(run) {
            panic!("RuntimeException: Error loading mod {}: {}", mod_.meta.name.clone().unwrap_or_default(), t.get_message().unwrap_or("null"));
        }
    }

    /// Tries to find the config file of a mod/plugin.
    /// `findMeta(Fi file)`
    pub fn find_meta(&self, file: &Fi) -> Option<ModMeta> {
        let mut meta_file = None;
        for name in META_FILES {
            let f = file.child(name);
            if f.exists() {
                meta_file = Some(f);
                break;
            }
        }
        let meta_file = meta_file?;

        let text = Jval::read(&meta_file.read_string()).to_string_format(Jformat::plain);
        let root = JsonReader::new().parse(&text);
        let mut meta = ModMeta::from_json(&root);
        meta.cleanup();
        Some(meta)
    }

    /// Resolves the loading order of a list mods/plugins using their internal names.
    /// `resolveDependencies(Seq<ModMeta> metas)`
    pub fn resolve_dependencies(&self, metas: &[ModMeta]) -> OrderedMap<String, ModState> {
        let mut context = ModResolutionContext::new();

        for meta in metas {
            let mut dependencies: Vec<ModDependency> = Vec::new();
            for dependency in &meta.dependencies {
                dependencies.push(ModDependency::new(dependency, true));
            }
            for dependency in &meta.soft_dependencies {
                dependencies.push(ModDependency::new(dependency, false));
            }
            context.dependencies.put(meta.internal_name.clone().unwrap_or_default(), dependencies);
        }

        let keys: Vec<String> = context.dependencies.keys().cloned().collect();
        for key in keys {
            if context.ordered.contains(&key) {
                continue;
            }
            self.resolve(&key, &mut context);
            context.visited.clear();
        }

        let mut result = OrderedMap::new();
        for name in context.ordered.iter() {
            result.put(name.clone(), ModState::enabled);
        }
        let invalid: Vec<(String, ModState)> = context.invalid.entries().map(|(k, v)| (k.clone(), *v)).collect();
        for (k, v) in invalid {
            result.put(k, v);
        }
        result
    }

    /// `resolve(String element, ModResolutionContext context)`
    fn resolve(&self, element: &str, context: &mut ModResolutionContext) -> bool {
        context.visited.add(element.to_string());
        let dependencies: Vec<ModDependency> = context.dependencies.get(&element.to_string()).cloned().unwrap_or_default();
        for dependency in dependencies {
            // Circular dependencies ?
            if context.visited.contains(&dependency.name) && !context.ordered.contains(&dependency.name) {
                context.invalid.put(dependency.name.clone(), ModState::circularDependencies);
                return false;
                // If dependency present, resolve it, or if it's not required, ignore it
            } else if context.dependencies.contains_key(&dependency.name) {
                if ((!context.ordered.contains(&dependency.name) && !self.resolve(&dependency.name, context))
                    || !Core::settings().get_bool_or(&format!("mod-{}-enabled", dependency.name), true))
                    && dependency.required
                {
                    context.invalid.put(element.to_string(), ModState::incompleteDependencies);
                    return false;
                }
                // The dependency is missing, but if not required, skip
            } else if dependency.required {
                context.invalid.put(element.to_string(), ModState::missingDependencies);
                return false;
            }
        }
        if !context.ordered.contains(&element.to_string()) {
            context.ordered.add(element.to_string());
        }
        true
    }

    /// `resolveRoot(Fi fi)`
    fn resolve_root(&self, fi: &Fi) -> Fi {
        if arc_core::util::os::OS::get().is_mac && !fi.is_zip() {
            fi.child(".DS_Store").delete();
        }
        let files = fi.list();
        if files.len() == 1 && files[0].is_directory() {
            files[0].clone()
        } else {
            fi.clone()
        }
    }

    /// Loads a mod file+meta, but does not add it to the list.
    /// Note that directories can be loaded as mods.
    /// `loadMod(Fi sourceFile, boolean overwrite, boolean initialize)`: panics with the Java exception on failure.
    fn load_mod(&self, source_file: &Fi, overwrite: bool, initialize: bool) -> Rc<LoadedMod> {
        let root_zip: Option<Fi> = if source_file.is_directory() { None } else { Some(ZipFi::new(source_file)) };

        let result = arc_core::rt::throwable::try_catch(|| {
            let zip = self.resolve_root(&if source_file.is_directory() { source_file.clone() } else { root_zip.clone().unwrap() });

            let Some(mut meta) = self.find_meta(&zip) else {
                Log::warn("Mod @ doesn't have a '[mod/plugin].[h]json' file, skipping.", &[&zip.path()]);
                panic!("{}", mod_load_exception("Invalid file: No mod.json found."));
            };

            let name = meta.name.clone().unwrap_or_default();
            let camelized = name.replace(' ', "");
            let main_class = meta.main.clone().unwrap_or_else(|| format!("{}.{}Mod", camelized.to_lowercase(), camelized));
            let base_name = name.to_lowercase().replace(' ', "-");

            let other = self.mods.borrow().iter().find(|m| m.name == base_name).cloned();

            if let Some(other) = other {
                //steam mods can't really be deleted, they need to be unsubscribed
                if overwrite && !other.has_steam_id() {
                    //close the classloader for jar mods
                    ClassLoaderCloser::close(other.loader.as_deref());

                    //close zip file
                    if other.root.is_zip() {
                        other.root.delete();
                    }
                    //delete the old mod directory
                    if other.file.is_directory() {
                        other.file.delete_directory();
                    } else {
                        other.file.delete();
                    }
                    //unload
                    self.mods.borrow_mut().retain(|m| !Rc::ptr_eq(m, &other));
                } else {
                    panic!("{}", mod_load_exception(&format!("A mod with the name '{base_name}' is already imported.")));
                }
            }

            let mut main_file = zip.clone();
            for s in format!("{}.class", main_class.replace('.', "/")).split('/') {
                if !s.is_empty() {
                    main_file = main_file.child(s);
                }
            }

            //make sure the main class exists before loading it; if it doesn't just don't put it there
            //if the mod is explicitly marked as java, try loading it anyway
            if (main_file.exists() || meta.java)
                && !self.skip_mod_loading()
                && Core::settings().get_bool_or(&format!("mod-{base_name}-enabled"), true)
                && Version::is_at_least(meta.min_game_version.as_deref())
                && (meta.get_min_major() >= Vars::minJavaModGameVersion || Vars::headless() || meta.legacy_compatible)
                && !meta.is_blacklisted()
                && !Vars::skip_mod_code()
                && initialize
            {
                // JAR mods are not supported: the main class cannot be loaded, the mod is loaded without it
                Log::warn("Mod '@' is a Java class mod; Java mods are not supported in this version of the game.", &[&name]);
            }
            let main_mod: Option<Rc<dyn Mod>> = None;

            //all plugins are hidden implicitly
            if main_mod.as_ref().is_some_and(|m| m.is_plugin()) {
                meta.hidden = true;
            }

            //disallow putting a description after the version
            if let Some(v) = &meta.version {
                if let Some(line) = v.find('\n') {
                    meta.version = Some(v[..line].to_string());
                }
            }

            //skip mod loading if it failed
            if self.skip_mod_loading() {
                let was_enabled = Core::settings().get_bool_or(&format!("mod-{base_name}-enabled"), true);
                Core::settings().put(&format!("mod-{base_name}-enabled"), false);
                Core::settings().put(&format!("mod-{base_name}-failed"), was_enabled);
            }

            if !Vars::headless() && Core::settings().get_bool_or(&format!("mod-{base_name}-enabled"), true) {
                Log::info("Loading mod: @", &[&name]);
            }

            Rc::new(LoadedMod::new(source_file.clone(), zip, main_mod, None, meta))
        });
        match result {
            Ok(m) => m,
            Err(e) => {
                //delete root zip file so it can be closed on windows
                if let Some(z) = &root_zip {
                    z.delete();
                }
                panic!("{}", e.get_message().map_or("null".to_string(), |m| format!("{}: {}", e.simple_name(), m)))
            }
        }
    }
}

impl arc_core::assets::loadable::Loadable for Mods {
    /// `loadSync()`
    fn load_sync(&self) {
        self.load_icons();
    }

    /// `loadAsync()`: repacks the sprites of the enabled mods into the atlas.
    ///
    /// Port notes: the Java replaces `Core.atlas` by a "shadow" atlas that resolves names through the packer while the content of the mods
    /// loads and generates its icons. Here the packer is flushed into a first atlas for that, then into a fresh one (the page textures are
    /// shared) once the icons exist; `Content.load()` runs again afterwards for everything, so the regions are not stale.
    fn load_async(&self) {
        use crate::graphics::multi_packer::{MultiPacker, PageType};
        use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
        use arc_core::graphics::pixmap::Pixmap;
        use arc_core::graphics::pixmaps::Pixmaps;
        use arc_core::graphics::texture::TextureFilter;

        let mut any_enabled = false;
        self.each_enabled(|_| any_enabled = true);
        if !any_enabled {
            return;
        }

        let start_time = arc_core::util::time::Time::millis();
        let mut packer = MultiPacker::new();
        let mut texture_resize: Vec<(String, f32)> = Vec::new();
        let mut total_sprites = 0;

        fn page_of(file: &Fi) -> PageType {
            let path = file.path();
            if path.contains("sprites/blocks/environment") || path.contains("sprites-override/blocks/environment") {
                PageType::environment
            } else if path.contains("sprites/rubble") || path.contains("sprites-override/rubble") {
                PageType::rubble
            } else if path.contains("sprites/ui") || path.contains("sprites-override/ui") {
                PageType::ui
            } else {
                PageType::main
            }
        }

        let mut mods_list: Vec<Rc<LoadedMod>> = Vec::new();
        self.each_enabled(|m| mods_list.push(m.clone()));
        for mod_ in &mods_list {
            let sprites = mod_.root.child("sprites").find_all_by(|f| f.extension() == "png");
            let overrides = mod_.root.child("sprites-override").find_all_by(|f| f.extension() == "png");

            if sprites.is_empty() && overrides.is_empty() {
                continue;
            }

            for (files, prefix) in [(&sprites, true), (&overrides, false)] {
                // `packSprites`: bleeds only when linear filtering is on at startup
                let bleed = Core::settings().get_bool_or("linear", true) && !mod_.meta.pregenerated;
                let texture_scale = mod_.meta.texturescale;

                for file in files.iter() {
                    let base_name = file.name_without_extension();
                    let region_name = base_name.split('.').next().unwrap_or("").to_string();

                    if base_name.is_empty() {
                        continue; // fixes #11855 in case anyone tries to do it again
                    }

                    if !prefix && !Core::atlas().has(&region_name) {
                        Log::warn("Sprite '@' in mod '@' attempts to override a non-existent sprite.", &[&region_name, &mod_.name]);
                    }

                    let r = arc_core::rt::throwable::try_catch(|| {
                        let mut pix = Pixmap::new_encoded(&file.read_bytes());
                        if bleed {
                            Pixmaps::bleed_iter(&mut pix, 2);
                        }
                        // don't prefix with mod name if it's already prefixed by a category, e.g. `block-modname-content-full`.
                        let hyphen = base_name.find('-');
                        let already = hyphen.is_some_and(|h| base_name[h + 1..].starts_with(&format!("{}-", mod_.name)));
                        let full_name = format!("{}{}", if prefix && !already { format!("{}-", mod_.name) } else { String::new() }, base_name);

                        packer.add_pixmap(page_of(file), &full_name, &pix);
                        if texture_scale != 1.0 {
                            texture_resize.push((full_name, texture_scale));
                        }
                        pix.dispose();
                    });
                    if let Err(e) = r {
                        // the image can fail to fit in the spritesheet, or fail to load: log it and move on
                        Log::err("Failed to load image @ for mod @: @", &[&file.path(), &mod_.name, &e]);
                    }
                }
            }

            Log::debug("Packed @ images for mod '@'.", &[&(sprites.size() + overrides.size()), &mod_.name]);
            total_sprites += sprites.size() + overrides.size();
        }

        if total_sprites == 0 {
            return;
        }

        Log::debug("Total sprites: @", &[&total_sprites]);

        let filter = if Core::settings().get_bool_or("linear", true) { TextureFilter::linear } else { TextureFilter::nearest };

        // the regions of the base atlas that no mod replaced, page by page, the biggest first for optimal packing
        let old = Core::atlas();
        let page_textures = [
            (old.find("white").texture.clone(), PageType::main),
            (old.find("stone1").texture.clone(), PageType::environment),
            (old.find("whiteui").texture.clone(), PageType::ui),
            (old.find("rubble-1-0").texture.clone(), PageType::rubble),
        ];
        let mut entries: Vec<Vec<(String, Rc<arc_core::graphics::g2d::pixmap_region::PixmapRegion>, Option<[i32; 4]>, Option<[i32; 4]>)>> = PageType::all().iter().map(|_| Vec::new()).collect();
        for region in old.get_regions().iter() {
            let page = page_textures
                .iter()
                .find(|(t, _)| match (t, &region.texture) {
                    (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                    _ => false,
                })
                .map(|(_, p)| *p)
                .unwrap_or(PageType::main);
            let name = region.as_atlas().name.clone();
            if !packer.has_type(page, &name) {
                entries[page.ordinal() as usize].push((name, old.get_pixmap(region), region.as_atlas().splits, region.as_atlas().pads));
            }
        }
        for (i, page) in PageType::all().iter().enumerate() {
            let rects = &mut entries[i];
            rects.sort_by_key(|e| -std::cmp::max(e.1.width, e.1.height));
            for (name, region, splits, pads) in rects.iter() {
                packer.add_splits(*page, name, region, *splits, *pads);
            }
        }

        // phase 1: an atlas that sees the mods' sprites, for the content of the mods to load and generate its icons
        let first = Rc::new(TextureAtlas::new());
        packer.flush(filter, &first);
        first.set_error_region("error");
        Core::set_atlas(first);
        packer.set_shadow(true);

        // generate new icons
        let content: Vec<&'static dyn ContentT> = Vars::content().get_content_map().iter().flat_map(|a| a.iter().copied()).collect();
        for c in content {
            use crate::ctype::content::ContentExt;
            use crate::ctype::unlockable_content::UnlockableExt;
            let Some(u) = c.as_unlockable() else { continue };
            let Some(m) = c.minfo.borrow().mod_.clone() else { continue };
            let r = arc_core::rt::throwable::try_catch(|| {
                u.load();
                u.load_icon();
                if u.unlockable_part().generate_icons.get() && !m.meta.pregenerated {
                    u.create_icons(&mut packer);
                }
            });
            if let Err(e) = r {
                Log::err_with(&format!("Failed to generate icons for {}", u.to_string_()), &e);
            }
        }
        packer.set_shadow(false);

        // phase 2: the final atlas
        let atlas = Rc::new(TextureAtlas::new());
        packer.flush(filter, &atlas);
        atlas.set_error_region("error");
        Core::set_atlas(atlas.clone());
        for (name, scale) in &texture_resize {
            if atlas.has(name) {
                let mut r = atlas.find(name);
                r.scale = *scale;
                atlas.put_region_map(name, r);
            }
        }
        Log::debug("Total pages: @", &[&atlas.get_textures().len()]);

        packer.print_stats();

        let packer = Rc::new(RefCell::new(packer));
        Events::fire(&crate::game::event_type::AtlasPackEvent { packer: packer.clone() });
        packer.borrow_mut().dispose();

        Log::debug("Total time to pack and generate sprites: @ms", &[&(arc_core::util::time::Time::millis() - start_time)]);
    }

    fn get_name(&self) -> String {
        "Mods".to_string()
    }
}

impl Default for Mods {
    fn default() -> Self {
        Rc::try_unwrap(Mods::new()).unwrap_or_else(|_| unreachable!())
    }
}

/// The dialog listing the content that failed to load (`checkWarnings`).
fn show_content_errors(mods: &[Rc<LoadedMod>]) {
    let d = Dialog::new("");
    d.set_fill_parent(true);
    d.cont.margin(15.0);
    d.cont.add_str("@error.title");
    d.cont.row();
    d.cont.image_empty().width(300.0).pad(2.0).colspan(2).height(4.0).color(&Color::scarlet);
    d.cont.row();
    d.cont.add_str("@mod.errors").wrap().grow_x().center().label_align(Align::center);
    d.cont.row();
    let mods: Vec<Rc<LoadedMod>> = mods.iter().filter(|m| m.enabled() && m.has_content_errors()).cloned().collect();
    d.cont.pane_cons(move |p| {
        for m in &mods {
            p.add_str(&m.name).color(&Pal::accent).left();
            p.row();
            p.image_empty().fill_x().pad(4.0).color(&Pal::accent);
            p.row();
            let errored: Vec<&'static dyn ContentT> = m.errored_content.borrow().clone();
            p.table_cons(move |t| {
                t.left().margin_left(15.0);
                for c in &errored {
                    let minfo = c.content().minfo.borrow();
                    let source = minfo.source_file.as_ref().map(|f| f.name_without_extension()).unwrap_or_default();
                    let error = minfo.error.clone().unwrap_or_default();
                    drop(minfo);
                    t.add_str(&source).left().pad_right(10.0);
                    t.button_image_style("@details", Icon::downOpen(), Styles::cleart(), Rc::new(move || {
                        let e = Dialog::new("");
                        e.set_fill_parent(true);
                        let error = error.clone();
                        e.cont.pane_cons(move |t2| {
                            t2.add_str(&error).wrap().grow().label_align2(Align::center, Align::left);
                        }).grow();
                        e.cont.row();
                        let weak = Rc::downgrade(&e);
                        e.cont.button_image("@ok", Icon::left(), Rc::new(move || {
                            if let Some(e) = weak.upgrade() {
                                e.hide();
                            }
                        })).size_wh(240.0, 60.0);
                        e.show();
                    })).size_wh(190.0, 50.0).left().margin_left(6.0);
                    t.row();
                }
            })
            .left();
            p.row();
        }
    });

    d.cont.row();
    let weak = Rc::downgrade(&d);
    d.cont.button("@ok", Some(Rc::new(move || {
        if let Some(d) = weak.upgrade() {
            d.hide();
        }
    }))).size_wh(300.0, 50.0);
    d.show();
}

/// The dialog for missing dependencies (`checkDependencies`): `download` gets the names to import.
fn show_dependency_errors(to_check: &[Rc<LoadedMod>], soft: bool, download: Rc<dyn Fn(Vec<String>)>) {
    let d = Dialog::new("");
    d.set_fill_parent(true);
    d.cont.margin(15.0);
    let span = if soft { 3 } else { 2 };
    d.cont.add_str("@mod.dependencies.error").colspan(span);
    d.cont.row();
    d.cont.image_empty().width(300.0).colspan(span).pad(2.0).height(4.0).color(&Color::scarlet);
    d.cont.row();
    let list: Vec<Rc<LoadedMod>> = to_check.to_vec();
    d.cont.pane_cons(move |p| {
        for m in &list {
            p.add_str(&format!("{} [accent]{}", Core::bundle().get("mods.name"), m.meta.display_name.clone().unwrap_or_default())).wrap().grow_x().left().label_align(Align::left);
            p.row();
            let m2 = m.clone();
            p.table_cons(move |t| {
                for dep in m2.missing_dependencies.borrow().iter() {
                    t.add_str(&format!("[lightgray] > []{dep}")).wrap().grow_x().left().label_align(Align::left);
                    t.row();
                }
                if soft {
                    for dep in m2.missing_soft_dependencies.borrow().iter() {
                        t.add_str(&format!("[lightgray] > []{} [lightgray]{}", dep, Core::bundle().get("mod.dependencies.soft"))).wrap().grow_x().left().label_align(Align::left);
                        t.row();
                    }
                }
            })
            .grow_x()
            .pad_bottom(8.0)
            .pad_left(8.0);
            p.row();
        }
    })
    .fill_x()
    .colspan(span);

    d.cont.row();

    let weak = Rc::downgrade(&d);
    d.cont.button_image("@cancel", Icon::cancel(), Rc::new({
        let weak = weak.clone();
        move || {
            if let Some(d) = weak.upgrade() {
                d.hide();
            }
        }
    })).size_wh(160.0, 50.0);
    let list: Vec<Rc<LoadedMod>> = to_check.to_vec();
    let dl = download.clone();
    d.cont.button_image(if soft { "@mod.dependencies.downloadreq" } else { "@mod.dependencies.download" }, Icon::download(), Rc::new({
        let (weak, list) = (weak.clone(), list.clone());
        move || {
            if let Some(d) = weak.upgrade() {
                d.hide();
            }
            let mut to_import: Vec<String> = Vec::new();
            for m in &list {
                for dep in m.missing_dependencies.borrow().iter() {
                    if !to_import.contains(dep) {
                        to_import.push(dep.clone());
                    }
                }
            }
            dl(to_import);
        }
    })).size_wh(160.0, 50.0);
    if soft {
        if Core::graphics().is_portrait() {
            d.cont.row();
        }
        let dl = download;
        d.cont.button_image("@mod.dependencies.downloadall", Icon::download(), Rc::new(move || {
            if let Some(d) = weak.upgrade() {
                d.hide();
            }
            let mut to_import: Vec<String> = Vec::new();
            for m in &list {
                for dep in m.missing_dependencies.borrow().iter() {
                    if !to_import.contains(dep) {
                        to_import.push(dep.clone());
                    }
                }
            }
            for m in &list {
                for dep in m.missing_soft_dependencies.borrow().iter() {
                    if !to_import.contains(dep) {
                        to_import.push(dep.clone());
                    }
                }
            }
            dl(to_import);
        })).size_wh(160.0, 50.0);
    }
    d.show();
}
