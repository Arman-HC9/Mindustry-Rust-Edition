// port of: Arc-160.8/arc-core/src/arc/util/I18NBundle.java

//! A `I18NBundle` provides `Locale`-specific resources loaded from property files. A bundle contains a number of named
//! resources, whose names and values are `Strings`. A bundle may have a parent bundle, and when a resource is not found in a
//! bundle, the parent bundle is searched for the resource. If the fallback mechanism reaches the base bundle and still can't find
//! the resource it throws a `MissingResourceException`.
//!
//! - All bundles for the same group of resources share a common base bundle. This base bundle acts as the root and is the last
//!   fallback in case none of its children was able to respond to a request.
//! - The first level contains changes between different languages. Only the differences between a language and the language of
//!   the base bundle need to be handled by a language-specific `I18NBundle`.
//! - The second level contains changes between different countries that use the same language. Only the differences between a
//!   country and the country of the language bundle need to be handled by a country-specific `I18NBundle`.
//! - The third level contains changes that don't have a geographic reason (e.g. changes that where made at some point in time
//!   like `PREEURO` where the currency of come countries changed. The country bundle would return the current currency (Euro)
//!   and the `PREEURO` variant bundle would return the old currency (e.g. DM for Germany).
//!
//! Examples: BaseName (base bundle), BaseName_de (german language bundle), BaseName_fr (french language bundle),
//! BaseName_de_DE (bundle with Germany specific resources in german), BaseName_de_CH, BaseName_fr_CH,
//! BaseName_de_DE_PREEURO, BaseName_fr_FR_PREEURO.
//!
//! It's also possible to create variants for languages or countries. This can be done by just skipping the country or language
//! abbreviation: BaseName_us__POSIX or BaseName__DE_PREEURO. But it's not allowed to circumvent both language and country:
//! BaseName___VARIANT is illegal.
//! @author davebaol
//!
//! Port notes: a bundle is a shared handle (`Rc<RefCell<..>>`), like a Java reference: parents are shared between chains and
//! `get_properties` gives the live, modifiable map. Bundle files are reached through the [`BundleFile`] trait (name, sibling,
//! read), implemented for [`Fi`] and `std::path::PathBuf`.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::files::fi::Fi;
use crate::rt::locale::Locale;
use crate::rt::throwable::try_catch;
use crate::rt::message_format::FmtArg;
use crate::struct_::object_map::ObjectMap;
use crate::util::io::properties_utils::PropertiesUtils;
use crate::util::strings::Strings;
use crate::util::text_formatter::TextFormatter;

const DEFAULT_ENCODING: &str = "UTF-8";
static SIMPLE_FORMATTER: AtomicBool = AtomicBool::new(false);

/// What `I18NBundle` needs from a file handle (`Fi`).
pub trait BundleFile: Sized {
    /// `name()`: the file name.
    fn name(&self) -> String;
    /// `path()`
    fn path(&self) -> String;
    /// `sibling(name)`
    fn sibling(&self, name: &str) -> Self;
    /// `read()` fully; `None` when the file cannot be opened.
    fn read_bytes(&self) -> Option<Vec<u8>>;
}

impl BundleFile for Fi {
    fn name(&self) -> String {
        Fi::name(self)
    }

    fn path(&self) -> String {
        Fi::path(self)
    }

    fn sibling(&self, name: &str) -> Self {
        Fi::sibling(self, name)
    }

    /// `checkFileExistence` (`fh.read().close()` in a try/catch) then the content.
    fn read_bytes(&self) -> Option<Vec<u8>> {
        try_catch(|| Fi::read_bytes(self)).ok()
    }
}

impl BundleFile for PathBuf {
    fn name(&self) -> String {
        self.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    }

    fn path(&self) -> String {
        self.to_string_lossy().replace('\\', "/")
    }

    fn sibling(&self, name: &str) -> Self {
        match self.parent() {
            Some(p) => p.join(name),
            None => PathBuf::from(name),
        }
    }

    fn read_bytes(&self) -> Option<Vec<u8>> {
        std::fs::read(self).ok()
    }
}

/// Decodes file content with the given charset (`Fi.reader(encoding)`).
fn decode(bytes: &[u8], encoding: &str) -> String {
    match encoding.to_ascii_uppercase().replace('_', "-").as_str() {
        "UTF-8" | "UTF8" => String::from_utf8_lossy(bytes).into_owned(),
        "ISO-8859-1" | "LATIN1" | "ISO8859-1" => bytes.iter().map(|&b| b as char).collect(),
        "US-ASCII" | "ASCII" => bytes.iter().map(|&b| if b < 0x80 { b as char } else { '\u{FFFD}' }).collect(),
        _ => panic!("UnsupportedEncodingException: {encoding}"),
    }
}

struct BundleData {
    /// The parent of this `I18NBundle` that is used if this bundle doesn't include the requested resource.
    parent: Option<I18NBundle>,
    /// The locale for this bundle.
    locale: Locale,
    /// The properties for this bundle.
    properties: ObjectMap<String, String>,
    /// The formatter used for argument replacement.
    formatter: TextFormatter,
}

#[derive(Clone)]
pub struct I18NBundle(Rc<RefCell<BundleData>>);

impl I18NBundle {
    fn blank() -> I18NBundle {
        I18NBundle(Rc::new(RefCell::new(BundleData {
            parent: None,
            locale: Locale::root(),
            properties: ObjectMap::new(),
            formatter: TextFormatter::new(Locale::root(), false),
        })))
    }

    /// Whether the two handles refer to the same bundle.
    pub fn ptr_eq(&self, other: &I18NBundle) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// Returns the flag indicating whether to use the simplified message pattern syntax (default is false).
    pub fn get_simple_formatter() -> bool {
        SIMPLE_FORMATTER.load(Ordering::Relaxed)
    }

    /// Sets the flag indicating whether to use the simplified message pattern. The flag must be set before calling the factory
    /// methods `createBundle`.
    pub fn set_simple_formatter(enabled: bool) {
        SIMPLE_FORMATTER.store(enabled, Ordering::Relaxed);
    }

    /// Returns an empty bundle with no keys.
    pub fn create_empty_bundle() -> I18NBundle {
        let bundle = Self::blank();
        {
            let mut b = bundle.0.borrow_mut();
            b.locale = Locale::root();
            b.formatter = TextFormatter::new(Locale::root(), false);
            b.properties = ObjectMap::new();
        }
        bundle
    }

    /// `createBundle(Fi baseFileHandle)`: the default locale and the default encoding "UTF-8".
    /// Panics with `MissingResourceException` if no bundle for the specified base file handle can be found.
    pub fn create_bundle<F: BundleFile>(base_file_handle: &F) -> I18NBundle {
        Self::create_bundle_impl(base_file_handle, &Locale::get_default(), DEFAULT_ENCODING)
    }

    /// `createBundle(Fi baseFileHandle, Locale locale)`
    pub fn create_bundle_locale<F: BundleFile>(base_file_handle: &F, locale: &Locale) -> I18NBundle {
        Self::create_bundle_impl(base_file_handle, locale, DEFAULT_ENCODING)
    }

    /// `createBundle(Fi baseFileHandle, String encoding)`
    pub fn create_bundle_encoding<F: BundleFile>(base_file_handle: &F, encoding: &str) -> I18NBundle {
        Self::create_bundle_impl(base_file_handle, &Locale::get_default(), encoding)
    }

    /// `createBundle(Fi baseFileHandle, Locale locale, String encoding)`
    pub fn create_bundle_locale_encoding<F: BundleFile>(base_file_handle: &F, locale: &Locale, encoding: &str) -> I18NBundle {
        Self::create_bundle_impl(base_file_handle, locale, encoding)
    }

    fn create_bundle_impl<F: BundleFile>(base_file_handle: &F, locale: &Locale, encoding: &str) -> I18NBundle {
        let root = Locale::root();
        let mut bundle: Option<I18NBundle>;
        let mut base_bundle: Option<I18NBundle> = None;
        let mut target_locale = Some(locale.clone());
        loop {
            let tl = target_locale.clone().unwrap();
            // Create the candidate locales
            let candidate_locales = Self::get_candidate_locales(&tl);

            // Load the bundle and its parents recursively
            bundle = Self::load_bundle_chain(base_file_handle, encoding, &candidate_locales, 0, base_bundle.as_ref());

            // Check the loaded bundle (if any)
            if let Some(b) = &bundle {
                let bundle_locale = b.get_locale();
                let is_base_bundle = bundle_locale == root;

                if !is_base_bundle || &bundle_locale == locale {
                    // Found the bundle for the requested locale
                    break;
                }
                if candidate_locales.len() == 1 && bundle_locale == candidate_locales[0] {
                    // Found the bundle for the only candidate locale
                    break;
                }
                if base_bundle.is_none() {
                    // Store the base bundle and keep on processing the remaining fallback locales
                    base_bundle = Some(b.clone());
                }
            }

            // Set next fallback locale
            target_locale = Self::get_fallback_locale(&tl);
            if target_locale.is_none() {
                break;
            }
        }

        match bundle {
            Some(b) => b,
            None => match base_bundle {
                // Set the base bundle to be returned
                Some(b) => b,
                // No bundle found
                None => panic!(
                    "MissingResourceException: Can't find bundle for base file handle {}, locale {}",
                    base_file_handle.path(),
                    locale
                ),
            },
        }
    }

    /// Returns the candidate locales for the given `locale`: `Locale(language, country, variant)`, `Locale(language, country)`,
    /// `Locale(language)`, `Locale.ROOT`; locales where the final component values are empty strings are omitted.
    fn get_candidate_locales(locale: &Locale) -> Vec<Locale> {
        let language = locale.get_language();
        let country = locale.get_country();
        let variant = locale.get_variant();

        let mut locales = Vec::with_capacity(4);
        if !variant.is_empty() {
            locales.push(locale.clone());
        }
        if !country.is_empty() {
            locales.push(if locales.is_empty() { locale.clone() } else { Locale::with_country(language, country) });
        }
        if !language.is_empty() {
            locales.push(if locales.is_empty() { locale.clone() } else { Locale::new(language) });
        }
        locales.push(Locale::root());
        locales
    }

    /// Returns the default `Locale` if the given `locale` isn't the default one. Otherwise, `None` is returned.
    fn get_fallback_locale(locale: &Locale) -> Option<Locale> {
        let default_locale = Locale::get_default();
        if locale == &default_locale { None } else { Some(default_locale) }
    }

    fn load_bundle_chain<F: BundleFile>(
        base_file_handle: &F,
        encoding: &str,
        candidate_locales: &[Locale],
        candidate_index: usize,
        base_bundle: Option<&I18NBundle>,
    ) -> Option<I18NBundle> {
        let target_locale = &candidate_locales[candidate_index];
        let mut parent: Option<I18NBundle> = None;
        if candidate_index != candidate_locales.len() - 1 {
            // Load recursively the parent having the next candidate locale
            parent = Self::load_bundle_chain(base_file_handle, encoding, candidate_locales, candidate_index + 1, base_bundle);
        } else if let Some(b) = base_bundle {
            if target_locale == &Locale::root() {
                return Some(b.clone());
            }
        }

        // Load the bundle
        match Self::load_bundle(base_file_handle, encoding, target_locale) {
            Some(bundle) => {
                bundle.0.borrow_mut().parent = parent;
                Some(bundle)
            }
            None => parent,
        }
    }

    // Tries to load the bundle for the given locale.
    fn load_bundle<F: BundleFile>(base_file_handle: &F, encoding: &str, target_locale: &Locale) -> Option<I18NBundle> {
        let file_handle = Self::to_file_handle(base_file_handle, target_locale);
        // (checkFileExistence: the file can be opened)
        let bytes = file_handle.read_bytes()?;
        // Instantiate the bundle
        let bundle = Self::blank();
        // Load bundle properties from the stream with the specified encoding
        bundle.load(&decode(&bytes, encoding));
        bundle.set_locale(target_locale.clone());
        Some(bundle)
    }

    /// Converts the given `base_file_handle` and `locale` to the corresponding file handle: the sibling named
    /// `baseFileHandle.name() + "_" + language + "_" + country + "_" + variant + ".properties"`, final empty components being
    /// omitted along with the preceding '_'.
    fn to_file_handle<F: BundleFile>(base_file_handle: &F, locale: &Locale) -> F {
        let mut sb = base_file_handle.name();
        if locale != &Locale::root() {
            let language = locale.get_language().replace("in", "id");
            let country = locale.get_country();
            let variant = locale.get_variant();
            let empty_language = language.is_empty();
            let empty_country = country.is_empty();
            let empty_variant = variant.is_empty();

            if !(empty_language && empty_country && empty_variant) {
                sb.push('_');
                if !empty_variant {
                    sb.push_str(&format!("{language}_{country}_{variant}"));
                } else if !empty_country {
                    sb.push_str(&format!("{language}_{country}"));
                } else {
                    sb.push_str(&language);
                }
            }
        }
        sb.push_str(".properties");
        base_file_handle.sibling(&sb)
    }

    /// Load the properties from the specified reader.
    fn load(&self, reader: &str) {
        let mut properties = ObjectMap::new();
        PropertiesUtils::load(&mut properties, reader);
        self.0.borrow_mut().properties = properties;
    }

    /// Returns the locale of this bundle. This method can be used after a call to `createBundle()` to determine whether
    /// the resource bundle returned really corresponds to the requested locale or is a fallback.
    pub fn get_locale(&self) -> Locale {
        self.0.borrow().locale.clone()
    }

    /// Sets the bundle locale. This method is private because a bundle can't change the locale during its life.
    fn set_locale(&self, locale: Locale) {
        let mut b = self.0.borrow_mut();
        b.formatter = TextFormatter::new(locale.clone(), !Self::get_simple_formatter());
        b.locale = locale;
    }

    /// Gets a string for the given key from this bundle or one of its parents.
    /// Returns the string for the given key or the key surrounded by `???` if it cannot be found.
    pub fn get(&self, key: &str) -> String {
        match self.find(key) {
            Some(r) => r,
            None => format!("???{key}???"),
        }
    }

    fn find(&self, key: &str) -> Option<String> {
        let b = self.0.borrow();
        if let Some(r) = b.properties.get(&key.to_string()) {
            return Some(r.clone());
        }
        b.parent.as_ref().and_then(|p| p.find(key))
    }

    /// `get(String key, String def)`: the string for this given key, or def.
    pub fn get_or(&self, key: &str, def: &str) -> String {
        if self.has(key) { self.get(key) } else { def.to_string() }
    }

    pub fn get_or_null(&self, key: &str) -> Option<String> {
        if self.has(key) { Some(self.get(key)) } else { None }
    }

    pub fn get_not_null(&self, key: &str) -> String {
        match self.get_or_null(key) {
            Some(s) => s,
            None => panic!("MissingResourceException: No key with name \"{key}\" found!"),
        }
    }

    /// Returns all keys in this bundle (in map iteration order). Does not check parent bundles.
    pub fn get_keys(&self) -> Vec<String> {
        self.0.borrow().properties.keys().cloned().collect()
    }

    /// Runs `f` on the internal property map, which can be modified.
    pub fn with_properties<R>(&self, f: impl FnOnce(&mut ObjectMap<String, String>) -> R) -> R {
        f(&mut self.0.borrow_mut().properties)
    }

    /// `getProperties()`: a copy of the internal property map (use `with_properties` to modify it).
    pub fn get_properties(&self) -> ObjectMap<String, String> {
        self.0.borrow().properties.clone()
    }

    pub fn set_properties(&self, properties: ObjectMap<String, String>) {
        self.0.borrow_mut().properties = properties;
    }

    /// Checks whether a specified key is present in this bundle.
    pub fn has(&self, key: &str) -> bool {
        let b = self.0.borrow();
        if b.properties.contains_key(&key.to_string()) {
            return true;
        }

        if let Some(p) = &b.parent {
            return p.has(key);
        }
        false
    }

    /// `format(String key, Object... args)`: gets the string with the specified key from this bundle or one of its parent after
    /// replacing the given arguments if they occur.
    pub fn format(&self, key: &str, args: &[FmtArg]) -> String {
        let pattern = self.get(key);
        self.0.borrow_mut().formatter.format(&pattern, args)
    }

    pub fn format_string(&self, string: &str, args: &[FmtArg]) -> String {
        self.0.borrow_mut().formatter.format(string, args)
    }

    /// Format, but with a number with fixed decimal places.
    pub fn format_float(&self, key: &str, value: f32, places: i32) -> String {
        let pattern = self.get(key);
        self.0.borrow_mut().formatter.format(&pattern, &[FmtArg::Str(Strings::fixed(value, places))])
    }

    /// Sets the value of all localized strings to String placeholder so hardcoded, unlocalized values can be easily spotted.
    /// The I18NBundle won't be able to reset values after calling debug and should only be using during testing.
    pub fn debug(&self, placeholder: &str) {
        let keys = self.get_keys();
        let mut b = self.0.borrow_mut();
        for s in keys {
            b.properties.put(s, placeholder.to_string());
        }
    }

    /// Returns the parent bundle.
    pub fn get_parent(&self) -> Option<I18NBundle> {
        self.0.borrow().parent.clone()
    }
}
