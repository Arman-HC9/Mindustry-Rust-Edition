//! Stand-in for `java.util.Locale` (language/country/variant, `toString`, default locale) and the
//! number symbols of `DecimalFormatSymbols` used by `NumberFormat.getInstance(locale)`.
//!
//! The symbol table was captured from the JDK's CLDR data (oracle/golden/LocaleOracle.txt) for the
//! Mindustry bundle languages and a few others. Languages not in the table use the root symbols.

use std::fmt;
use std::sync::RwLock;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Locale {
    language: String,
    country: String,
    variant: String,
}

static DEFAULT: RwLock<Option<Locale>> = RwLock::new(None);

/// Java converts the obsolete ISO 639 codes to the current ones (JDK 17+).
fn convert_old_iso_codes(language: &str) -> String {
    let l = language.to_ascii_lowercase();
    match l.as_str() {
        "iw" => "he".into(),
        "ji" => "yi".into(),
        "in" => "id".into(),
        _ => l,
    }
}

impl Locale {
    /// `Locale.ROOT`
    pub fn root() -> Locale {
        Locale::default()
    }

    /// `new Locale(language)`
    pub fn new(language: &str) -> Locale {
        Self::with_variant(language, "", "")
    }

    /// `new Locale(language, country)`
    pub fn with_country(language: &str, country: &str) -> Locale {
        Self::with_variant(language, country, "")
    }

    /// `new Locale(language, country, variant)`
    pub fn with_variant(language: &str, country: &str, variant: &str) -> Locale {
        Locale { language: convert_old_iso_codes(language), country: country.to_ascii_uppercase(), variant: variant.into() }
    }

    pub fn get_language(&self) -> &str {
        &self.language
    }

    pub fn get_country(&self) -> &str {
        &self.country
    }

    pub fn get_variant(&self) -> &str {
        &self.variant
    }

    /// `Locale.getDefault()`: set by `set_default`, else from the environment like the JVM on Unix
    /// (`LC_ALL`, then `LC_MESSAGES`, then `LANG`; "C"/"POSIX" mean English), or the
    /// `user.language`/`user.country` system properties when set.
    pub fn get_default() -> Locale {
        if let Some(l) = DEFAULT.read().unwrap().as_ref() {
            return l.clone();
        }
        let l = Self::from_environment();
        *DEFAULT.write().unwrap() = Some(l.clone());
        l
    }

    /// `Locale.setDefault(Locale)`
    pub fn set_default(locale: Locale) {
        *DEFAULT.write().unwrap() = Some(locale);
    }

    fn from_environment() -> Locale {
        if let Some(lang) = crate::rt::system::get_property("user.language") {
            let country = crate::rt::system::get_property("user.country").unwrap_or_default();
            return Locale::with_country(&lang, &country);
        }
        let raw = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|k| crate::rt::system::getenv(k))
            .find(|v| !v.is_empty())
            .unwrap_or_else(|| "C".into());
        let base = raw.split(['.', '@']).next().unwrap_or("");
        if base == "C" || base == "POSIX" || base.is_empty() {
            return Locale::with_country("en", "");
        }
        match base.split_once('_') {
            Some((l, c)) => Locale::with_country(l, c),
            None => Locale::new(base),
        }
    }

    /// `Locale.getDisplayName(Locale inLocale)` for the languages of the game (the names of the JDK, written by `oracle/java/LocaleNames.java`); another language
    /// uses the names in English, like the root locale.
    pub fn get_display_name(&self, in_locale: &Locale) -> String {
        const NAMES: &str = include_str!("locale_names.txt");
        let (this, in_locale) = (self.to_string(), in_locale.to_string());
        let mut lines = NAMES.lines();
        let column = lines.next().and_then(|l| l.split('\t').position(|c| c == this));
        let line = |l: &str| NAMES.lines().skip(1).find(|n| n.split('\t').next() == Some(l));
        match (column, line(&in_locale).or_else(|| line("en"))) {
            (Some(c), Some(names)) => names.split('\t').nth(c).unwrap_or(&this).to_string(),
            _ => this,
        }
    }

    /// `DecimalFormatSymbols.getInstance(this)` (the subset used by number formatting).
    pub fn number_symbols(&self) -> NumberSymbols {
        number_symbols(&self.language, &self.country)
    }
}

impl fmt::Display for Locale {
    /// `Locale.toString()`: `language_COUNTRY_variant`, omitting empty trailing parts.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let l = !self.language.is_empty();
        let r = !self.country.is_empty();
        let v = !self.variant.is_empty();
        f.write_str(&self.language)?;
        if r || (l && v) {
            write!(f, "_{}", self.country)?;
        }
        if v && (l || r) {
            write!(f, "_{}", self.variant)?;
        }
        Ok(())
    }
}

/// Number symbols of a locale (`DecimalFormatSymbols`) plus the negative prefix of its default
/// number pattern (which includes a left-to-right mark in some locales).
#[derive(Clone, Debug, PartialEq)]
pub struct NumberSymbols {
    pub decimal_separator: char,
    pub grouping_separator: char,
    pub zero_digit: char,
    pub negative_prefix: &'static str,
    pub infinity: &'static str,
    pub nan: &'static str,
}

const NBSP: char = '\u{A0}';

fn number_symbols(language: &str, country: &str) -> NumberSymbols {
    let sym = |d: char, g: char, neg: &'static str, nan: &'static str| NumberSymbols {
        decimal_separator: d,
        grouping_separator: g,
        zero_digit: '0',
        negative_prefix: neg,
        infinity: "∞",
        nan,
    };
    match (language, country) {
        ("de", "CH") => sym('.', '\'', "-", "NaN"),
        ("pt", "PT") => sym(',', NBSP, "-", "NaN"),
        ("zh", "TW") => sym('.', ',', "-", "非數值"),
        ("be" | "bg" | "cs" | "hu" | "pl" | "uk" | "sk", _) => sym(',', NBSP, "-", "NaN"),
        ("ru", _) => sym(',', NBSP, "-", "не\u{A0}число"),
        ("tk", _) => sym(',', NBSP, "-", "san\u{A0}däl"),
        ("et" | "lt" | "sv" | "nb", _) => sym(',', NBSP, "\u{2212}", "NaN"),
        ("fi", _) => sym(',', NBSP, "\u{2212}", "epäluku"),
        ("eu" | "hr", _) => sym(',', '.', "\u{2212}", "NaN"),
        ("fr", "CA") => sym(',', NBSP, "-", "NaN"),
        ("fr", _) => sym(',', '\u{202F}', "-", "NaN"),
        ("ca" | "da" | "de" | "es" | "id" | "it" | "nl" | "pt" | "ro" | "sr" | "tr" | "vi" | "el", _) => sym(',', '.', "-", "NaN"),
        ("ar", _) => sym('.', ',', "\u{200E}-", "ليس\u{A0}رقمًا"),
        ("he", _) => sym('.', ',', "\u{200E}-", "NaN"),
        ("fa", _) => NumberSymbols {
            decimal_separator: '\u{066B}',
            grouping_separator: '\u{066C}',
            zero_digit: '\u{06F0}',
            negative_prefix: "\u{200E}\u{2212}",
            infinity: "∞",
            nan: "ناعدد",
        },
        _ => sym('.', ',', "-", "NaN"),
    }
}
