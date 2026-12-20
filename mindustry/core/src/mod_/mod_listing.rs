// port of: Mindustry-160.8/core/src/mindustry/mod/ModListing.java

use arc_core::struct_::array_map::ArrayMap;

use crate::ui::dialogs::mods_dialog::ModsDialog;

/// Mod listing as a data class.
#[derive(Clone, Default)]
pub struct ModListing {
    pub repo: Option<String>,
    pub name: Option<String>,
    pub internal_name: Option<String>,
    pub author: Option<String>,
    pub last_updated: Option<String>,
    pub description: Option<String>,
    pub min_game_version: Option<String>,
    pub version: Option<String>,
    pub icon_hash: String,
    pub has_scripts: bool,
    pub has_java: bool,
    pub ios_compatible: bool,
    pub legacy_compatible: bool,
    pub has_icon: bool,
    /// game build -> release ID + mod version
    pub releases: Option<ArrayMap<String, ModRelease>>,
    pub tags: Vec<String>,
    pub stars: i32,
}

fn nstr(s: &Option<String>) -> String {
    s.clone().unwrap_or_else(|| "null".to_string())
}

impl ModListing {
    /// `ModListing()`
    pub fn new() -> ModListing {
        ModListing { icon_hash: String::new(), ..Default::default() }
    }

    /// Reads a listing of `mods.json` (the Java `Json` reads the fields by name).
    pub fn from_jval(v: &arc_core::util::serialization::jval::Jval) -> ModListing {
        let s = |name: &str| v.get(name).filter(|x| x.is_string()).map(|x| x.as_string());
        let mut l = ModListing::new();
        l.repo = s("repo");
        l.name = s("name");
        l.internal_name = s("internalName");
        l.author = s("author");
        l.last_updated = s("lastUpdated");
        l.description = s("description");
        l.min_game_version = s("minGameVersion");
        l.version = s("version");
        l.icon_hash = s("iconHash").unwrap_or_default();
        l.has_scripts = v.get_bool("hasScripts", false);
        l.has_java = v.get_bool("hasJava", false);
        l.ios_compatible = v.get_bool("iosCompatible", false);
        l.legacy_compatible = v.get_bool("legacyCompatible", false);
        l.has_icon = v.get_bool("hasIcon", false);
        l.stars = v.get_int("stars", 0);
        if let Some(r) = v.get("releases").filter(|r| r.is_object()) {
            let mut map = ArrayMap::new();
            for (k, e) in r.as_object().entries() {
                map.put(k.clone(), ModRelease { id: e.get_string_or("id", "").unwrap_or_default(), version: e.get_string_or("version", "").unwrap_or_default() });
            }
            l.releases = Some(map);
        }
        if let Some(t) = v.get("tags").filter(|t| t.is_array()) {
            l.tags = t.as_array().iter().map(|x| x.as_string()).collect();
        }
        l
    }

    /// @return the specific release that matches the current game version, or null if no specific match is found (i.e. /latest should be used)
    /// `getMatchingRelease()`
    pub fn get_matching_release(&self) -> Option<&ModRelease> {
        let releases = self.releases.as_ref()?;
        for (key, value) in releases.entries() {
            if ModsDialog::matches_game_version_tag(ModsDialog::parse_version(Some(key))) {
                return Some(value);
            }
        }
        None
    }
}

impl std::fmt::Display for ModListing {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ModListing{{repo='{}', name='{}', internalName='{}', author='{}', lastUpdated='{}', description='{}', minGameVersion='{}', hasScripts={}, hasJava={}, stars={}}}",
            nstr(&self.repo),
            nstr(&self.name),
            nstr(&self.internal_name),
            nstr(&self.author),
            nstr(&self.last_updated),
            nstr(&self.description),
            nstr(&self.min_game_version),
            self.has_scripts,
            self.has_java,
            self.stars
        )
    }
}

/// `ModListing.ModRelease`
#[derive(Clone, Default)]
pub struct ModRelease {
    /// Github release ID ($API/releases/$ID)
    pub id: String,
    /// Actual mod version string in release's mod.json
    pub version: String,
}

impl std::fmt::Display for ModRelease {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ModRelease{{id='{}', version='{}'}}", self.id, self.version)
    }
}
