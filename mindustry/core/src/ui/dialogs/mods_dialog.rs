// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/ModsDialog.java

// PORT-INCOMPLETE: the dialog itself (the mod list, the importers, the browser); only the version helpers used by `ModListing` exist.

use arc_core::rt::jregex::Pattern;
use arc_core::util::strings::Strings;

use crate::core::version::Version;

pub struct ModsDialog;

impl ModsDialog {
    /// `modVersionPattern`
    fn mod_version_pattern() -> Pattern {
        Pattern::compile(r"\[[vb](\d+)(?:\.(\d+))?\]")
    }

    /// @return {major, minor} parsed from a leading/trailing "[v{major}]" or "[v{major}.{minor}]" tag, or null if none is found at either end (or the numbers are unparseable).
    /// `parseVersionTag(String str)`
    pub fn parse_version_tag(str_: Option<&str>) -> Option<[i32; 2]> {
        let str_ = str_?;
        let pattern = Self::mod_version_pattern();
        let mut m = pattern.matcher(str_);
        while m.find() {
            if m.start() == 0 || m.end() == str_.len() {
                let major = Strings::parse_int(m.group(1).unwrap_or_default());
                //any major version below 15 is likely a major-version tag like [v7] and should be ignored
                if major == i32::MIN || major < 15 {
                    return None;
                }
                let minor = match m.group(2) {
                    Some(g) => Strings::parse_int(g),
                    None => 0,
                };
                if minor == i32::MIN {
                    return None;
                }
                return Some([major, minor]);
            }
        }
        None
    }

    /// `parseVersion(String str)`
    pub fn parse_version(str_: Option<&str>) -> Option<[i32; 2]> {
        let str_ = str_.filter(|s| !s.is_empty())?;

        let dot = str_.find('.');
        let major_str = dot.map_or(str_, |d| &str_[..d]);
        let minor_str = dot.map(|d| &str_[d + 1..]);

        if major_str.is_empty() || (dot.is_some() && (minor_str.unwrap().is_empty() || str_[dot.unwrap() + 1..].contains('.'))) {
            return None;
        }

        let major = Strings::parse_int(major_str);
        if major == i32::MIN {
            return None;
        }
        let minor = match minor_str {
            Some(m) => Strings::parse_int(m),
            None => 0,
        };
        if minor == i32::MIN {
            return None;
        }

        Some([major, minor])
    }

    /// @return whether the specified release name and its tags match the current game build (e.g. "Bingus Mod [v160]" should only match build 160)
    /// `matchesGameVersion(String releaseTitle)`
    pub fn matches_game_version(release_title: Option<&str>) -> bool {
        Self::matches_game_version_tag(Self::parse_version_tag(release_title))
    }

    /// `matchesGameVersion(int[] tag)`
    pub fn matches_game_version_tag(tag: Option<[i32; 2]>) -> bool {
        //version not specified, matches anything.
        let Some(tag) = tag else { return true };
        //must match exactly; custom builds (-1) do not match.
        //for revisions, either match if the revision is unspecified (v160 -> matches ALL 160.x builds), OR, if it is specified, match the exact version (the mod author must have had a good reason for it)
        Version::get().build == tag[0] && (tag[1] == 0 || Version::get().revision == tag[1])
    }
}
