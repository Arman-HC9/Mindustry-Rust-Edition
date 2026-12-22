// port of: Mindustry-160.8/core/src/mindustry/core/Version.java

//! Port notes: the mutable statics live in a `Global<VersionData>` reached through `Version::get()`.

use arc_core::files::fi::Fi;
use arc_core::files_class::FileType;
use arc_core::rt::global::Global;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::io::properties_utils::PropertiesUtils;
use arc_core::util::os::OS;
use arc_core::util::strings::Strings;

/// The static fields of `Version`.
pub struct VersionData {
    /// Build type. 'official' for official releases; 'custom' or 'bleeding edge' are also used.
    pub type_: String,
    /// Build modifier, e.g. 'alpha' or 'release'
    pub modifier: String,
    /// Git commit hash (short)
    pub commit_hash: String,
    /// Date that this version was built.
    pub build_date: String,
    /// Number specifying the major version, e.g. '4'
    pub number: i32,
    /// Build number, e.g. '43'. set to '-1' for custom builds.
    pub build: i32,
    /// Revision number. Used for hotfixes. Does not affect server compatibility.
    pub revision: i32,
    /// Whether the Steam version of the game is requested. This is different from Vars.steam (Steam initialization can fail)
    pub is_steam: bool,
    /// Whether version loading is enabled.
    pub enabled: bool,
}

static VERSION: Global<VersionData> = Global::lazy(|| VersionData {
    type_: "unknown".into(),
    modifier: "unknown".into(),
    commit_hash: "unknown".into(),
    build_date: "unknown".into(),
    number: 0,
    build: 0,
    revision: 0,
    is_steam: false,
    enabled: true,
});

/// `Version`
pub struct Version;

impl Version {
    /// The compiler of this build (the Java edition shows the version of its JVM in the same places).
    pub const RUST: &'static str = env!("MINDUSTRY_RUSTC_VERSION");

    pub fn get() -> &'static mut VersionData {
        VERSION.get()
    }

    /// `init()`
    pub fn init() {
        if !Self::get().enabled {
            return;
        }

        let os = OS::get();
        let file = if os.is_android || os.is_ios { arc_core::core::Core::files().internal("version.properties") } else { Fi::with_type("version.properties", FileType::internal) };

        let mut map: ObjectMap<String, String> = ObjectMap::new();
        PropertiesUtils::load(&mut map, &file.read_string());

        let get = |k: &str| map.get(&k.to_string()).cloned();
        let v = Self::get();
        v.type_ = get("type").unwrap_or_else(|| panic!("NullPointerException: type"));
        v.number = Strings::parse_int(&get("number").unwrap_or_else(|| "4".into()));
        v.modifier = get("modifier").unwrap_or_else(|| panic!("NullPointerException: modifier"));
        v.commit_hash = get("commitHash").unwrap_or_else(|| "unknown".into());
        v.build_date = get("buildDate").unwrap_or_else(|| "unknown".into());
        v.is_steam = v.modifier.contains("steam");
        let build = get("build").unwrap_or_else(|| panic!("NullPointerException: build"));
        if build.contains('.') {
            let split: Vec<&str> = build.split('.').collect();
            match (split[0].parse::<i32>(), split.get(1).map(|s| s.parse::<i32>())) {
                (Ok(b), Some(Ok(r))) => {
                    v.build = b;
                    v.revision = r;
                }
                (b, _) => {
                    // NumberFormatException: the build is parsed first in Java
                    if let Ok(b) = b {
                        v.build = b;
                    }
                    arc_core::util::log::Log::err("NumberFormatException: invalid build number", &[]);
                    v.build = -1;
                }
            }
        } else {
            v.build = if Strings::can_parse_int(&build) { Strings::parse_int(&build) } else { -1 };
        }
    }

    /// @return whether the current game version is greater than the specified version string, e.g. "120.1"
    /// `isAtLeast(String str)`
    pub fn is_at_least(str: Option<&str>) -> bool {
        let v = Self::get();
        Self::is_at_least_build(v.build, v.revision, str)
    }

    /// @return whether the version numbers are greater than the specified version string, e.g. "120.1"
    /// `isAtLeast(int build, int revision, String str)`
    pub fn is_at_least_build(build: i32, revision: i32, str: Option<&str>) -> bool {
        let Some(str) = str else {
            return true;
        };
        if build <= 0 || str.is_empty() {
            return true;
        }

        if let Some(dot) = str.find('.') {
            let major = Strings::parse_int_or(&str[..dot], 0);
            let minor = Strings::parse_int_or(&str[dot + 1..], 0);
            build > major || (build == major && revision >= minor)
        } else {
            build >= Strings::parse_int_or(str, 0)
        }
    }

    /// `buildString()`
    pub fn build_string() -> String {
        let v = Self::get();
        if v.build < 0 {
            "custom".into()
        } else {
            format!("{}{}", v.build, if v.revision == 0 { String::new() } else { format!(".{}", v.revision) })
        }
    }

    /// get menu version without colors
    /// `combined()`
    pub fn combined() -> String {
        let v = Self::get();
        if v.build == -1 {
            return "custom build".into();
        }
        format!(
            "{} build {}{}{}",
            if v.type_ == "official" { &v.modifier } else { &v.type_ },
            v.build,
            if v.revision == 0 { String::new() } else { format!(".{}", v.revision) },
            if v.commit_hash == "unknown" { String::new() } else { format!(" ({})", v.commit_hash) }
        )
    }
}
