// port of: Arc-160.8/arc-core/src/arc/graphics/gl/GLVersion.java

//! `GLVersion::new` is the Java constructor; `new_for_type` takes the already resolved `GlType`.

use crate::application::ApplicationType;
use crate::util::log::Log;

crate::java_enum! {
    pub enum GlType {
        OpenGL,
        GLES,
        WebGL,
        NONE,
    }
}

#[derive(Clone, Debug)]
pub struct GLVersion {
    pub vendor_string: String,
    pub renderer_string: String,
    pub version_string: String,
    pub type_: GlType,
    pub major_version: i32,
    pub minor_version: i32,
    pub release_version: i32,
}

impl GLVersion {
    /// `GLVersion(Application.ApplicationType appType, String versionString, String vendorString, String rendererString)`
    pub fn new(app_type: ApplicationType, version_string: &str, vendor_string: &str, renderer_string: &str) -> Self {
        let type_ = match app_type {
            ApplicationType::android | ApplicationType::iOS => GlType::GLES,
            ApplicationType::desktop => GlType::OpenGL,
            ApplicationType::web => GlType::WebGL,
            _ => GlType::NONE,
        };
        Self::new_for_type(type_, version_string, vendor_string, renderer_string)
    }

    /// Body of `GLVersion(ApplicationType appType, String versionString, String vendorString, String rendererString)`
    /// once `appType` is mapped to `type_`.
    pub fn new_for_type(type_: GlType, version_string: &str, vendor_string: &str, renderer_string: &str) -> Self {
        let mut v = GLVersion {
            vendor_string: String::new(),
            renderer_string: String::new(),
            version_string: String::new(),
            type_,
            major_version: 0,
            minor_version: 0,
            release_version: 0,
        };
        match type_ {
            //OpenGL<space>ES<space><version number><space><vendor-specific information>.
            GlType::GLES => v.extract_version("OpenGL ES ", version_string),
            //WebGL<space><version number><space><vendor-specific information>
            GlType::WebGL => v.extract_version("WebGL ", version_string),
            //<version number><space><vendor-specific information>
            GlType::OpenGL => v.extract_version("", version_string),
            GlType::NONE => {
                v.major_version = -1;
                v.minor_version = -1;
                v.release_version = -1;
            }
        }
        v.version_string = version_string.to_string();
        v.vendor_string = vendor_string.to_string();
        v.renderer_string = renderer_string.to_string();
        v
    }

    /// Port of the Java regex `<prefix>(\d(\.\d){0,2})` (`Matcher.find()`, ASCII digits).
    fn find_version(prefix: &str, s: &str) -> Option<String> {
        let b = s.as_bytes();
        let p = prefix.as_bytes();
        for start in 0..b.len() {
            if b[start..].starts_with(p) {
                let mut i = start + p.len();
                if i < b.len() && b[i].is_ascii_digit() {
                    let from = i;
                    i += 1;
                    let mut groups = 0;
                    while groups < 2 && i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                        i += 2;
                        groups += 1;
                    }
                    return Some(s[from..i].to_string());
                }
            }
        }
        None
    }

    fn extract_version(&mut self, prefix: &str, version_string: &str) {
        if let Some(result) = Self::find_version(prefix, version_string) {
            let result_split: Vec<&str> = result.split('.').collect();
            self.major_version = Self::parse_int(result_split[0], 2);
            self.minor_version = if result_split.len() < 2 { 0 } else { Self::parse_int(result_split[1], 0) };
            self.release_version = if result_split.len() < 3 { 0 } else { Self::parse_int(result_split[2], 0) };
        } else {
            Log::err(&format!("[Arc GL] Invalid version string: {version_string}"), &[]);
            self.major_version = 2;
            self.minor_version = 0;
            self.release_version = 0;
        }
    }

    /// Forgiving parsing of gl major, minor and release versions as some manufacturers don't adhere to spec
    fn parse_int(v: &str, default_value: i32) -> i32 {
        match crate::rt::java::parse_int(v, 10) {
            Ok(i) => i,
            Err(_) => {
                Log::err(&format!("[Arc GL] Error parsing number: {v}, assuming: {default_value}"), &[]);
                default_value
            }
        }
    }

    /// Checks to see if the current GL connection version is higher, or equal to the provided test versions.
    pub fn at_least(&self, test_major_version: i32, test_minor_version: i32) -> bool {
        self.major_version > test_major_version || (self.major_version == test_major_version && self.minor_version >= test_minor_version)
    }

    /// @return a string with the current GL connection data
    pub fn get_debug_version_string(&self) -> String {
        format!(
            "Type: {}\nVersion: {}:{}:{}\nVendor: {}\nRenderer: {}",
            self.type_, self.major_version, self.minor_version, self.release_version, self.vendor_string, self.renderer_string
        )
    }
}

impl std::fmt::Display for GLVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}.{}.{} / {} / {} / {}",
            self.type_, self.major_version, self.minor_version, self.release_version, self.vendor_string, self.renderer_string, self.version_string
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        let v = GLVersion::new_for_type(GlType::OpenGL, "4.6.0 NVIDIA 535.1", "v", "r");
        assert_eq!((v.major_version, v.minor_version, v.release_version), (4, 6, 0));
        let v = GLVersion::new_for_type(GlType::GLES, "OpenGL ES 3.2 Mesa", "v", "r");
        assert_eq!((v.major_version, v.minor_version, v.release_version), (3, 2, 0));
        assert!(v.at_least(3, 0) && !v.at_least(3, 3));
    }
}
