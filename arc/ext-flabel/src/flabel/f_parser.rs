// port of: Arc-160.8/extensions/flabel/src/arc/flabel/FParser.java

//! Utility class to parse tokens from a `FLabel`.
//!
//! Port notes: the label text is UTF-16 (indices are Java `char` indices). The parameter pattern
//! `(\w+)(?:=([;:?=^_ #-'*-..\w]+))?` is matched by hand ([`find_params`]); the reset replacement is per-thread state like
//! `FConfig`.

use std::cell::RefCell;

use arc_core::rt::java::{from_utf16, utf16};
use arc_core::util::strings::Strings;

use super::f_config::FConfig;
use super::f_effect::FEffectRef;
use super::f_label::FLabel;

thread_local! {
    static RESET_REPLACEMENT: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Java's `\w` (ASCII).
fn is_word(c: u16) -> bool {
    c < 128 && ((c as u8).is_ascii_alphanumeric() || c == b'_' as u16)
}

/// The character class `[;:?=^_ #-'*-..\w]`.
fn in_param_class(c: u16) -> bool {
    if is_word(c) {
        return true;
    }
    if c >= 128 {
        return false;
    }
    let c = c as u8;
    matches!(c, b';' | b':' | b'?' | b'=' | b'^' | b'_' | b' ' | b'.') || (b'#'..=b'\'').contains(&c) || (b'*'..=b'.').contains(&c)
}

/// `parameterParser.matcher(text)`, `find() ? group(2) : null`.
fn find_params(text: &[u16]) -> Option<String> {
    let start = text.iter().position(|&c| is_word(c))?;
    let mut end = start;
    while end < text.len() && is_word(text[end]) {
        end += 1;
    }
    if end < text.len() && text[end] == b'=' as u16 {
        let mut k = end + 1;
        while k < text.len() && in_param_class(text[k]) {
            k += 1;
        }
        if k > end + 1 {
            return Some(from_utf16(&text[end + 1..k]));
        }
    }
    None
}

/// `String.split(";")` (trailing empty strings removed).
fn split_semicolons(s: &str) -> Vec<String> {
    let mut parts: Vec<String> = s.split(';').map(str::to_string).collect();
    while parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    parts
}

/// Parses all tokens from the given `FLabel`.
pub(crate) fn parse_tokens(label: &FLabel) {
    // Compile patterns if necessary
    let dirty = FConfig::with(|c| c.dirty_effect_maps);
    if RESET_REPLACEMENT.with(|r| r.borrow().is_none()) || dirty {
        let replacement = get_reset_replacement();
        RESET_REPLACEMENT.with(|r| *r.borrow_mut() = Some(replacement));
        FConfig::with(|c| c.dirty_effect_maps = false);
    }

    // Adjust and check markup color
    if label.force_markup_color.get() {
        let font = label.label.cache.borrow().as_ref().unwrap().get_font();
        font.get_data().markup_enabled = true;
    }

    // Remove any previous entries
    label.token_entries.borrow_mut().clear();

    // Parse all tokens with text replacements, namely color and var.
    parse_replacements(label);

    //wait / event / speed / effect start / effect end

    // Parse all regular tokens and properly register them
    parse_regular_tokens(label);

    //remove everything

    // Parse color markups and register SKIP tokens
    strip_tokens(label);

    // Sort token entries
    let mut entries = label.token_entries.borrow_mut();
    entries.sort_by_key(|e| e.index); // stable, like Seq.sort
    entries.reverse();
}

fn base_parse(label: &FLabel, replacer: &mut dyn FnMut(String, i32) -> Option<String>) {
    let text = label.label.get_text_units();
    let mut result: Vec<u16> = Vec::with_capacity(text.len());

    let mut last_index = 0usize;
    let mut after_index = 0i32;

    //TODO this is broken with nested tokens, e.g. {[red]death}
    parse_all_tokens(&text, &mut |from, to| {
        let sub = from_utf16(&text[from..to]);
        let replacement = if text[from - 1] == b'{' as u16 { replacer(sub.clone(), from as i32 + after_index) } else { Some(format!("[{sub}]")) };
        after_index -= (to - from + 2) as i32;

        //append prev text
        result.extend_from_slice(&text[last_index..from - 1]);

        match replacement {
            //no variable or text with this name, just append everything
            None => {
                result.push(b'{' as u16);
                result.extend_from_slice(&text[from..to]);
                result.push(b'}' as u16);
            }
            //otherwise append the replaced text
            Some(r) => result.extend(utf16(&r)),
        }

        last_index = to + 1;
    });

    //append remaining text
    result.extend_from_slice(&text[last_index.min(text.len())..]);

    //update label text
    label.label.set_text(&from_utf16(&result));
}

fn parse_replacements(label: &FLabel) {
    let reset = RESET_REPLACEMENT.with(|r| r.borrow().clone().unwrap_or_default());
    base_parse(label, &mut |text, _index| {
        let units = utf16(&text);
        let mut replacement: Option<String> = None;

        if units.len() > 1 && units[1] == b'$' as u16 {
            //variable
            let varname = from_utf16(&units[1..]);
            if let Some(listener) = label.get_typing_listener() {
                replacement = listener.replace_variable(&varname);
            }

            // If replacement is null, get value from maps.
            if replacement.is_none() {
                replacement = label.variables.borrow().get(&varname).cloned();
            }

            // If replacement is still null, get value from global scope
            if replacement.is_none() {
                replacement = FConfig::with(|c| c.global_vars.get(&varname).cloned());
            }
        } else if text == "/color" {
            //end color
            replacement = Some(format!("[#{}]", label.get_clear_color()));
        } else if text == "reset" {
            //reset
            replacement = Some(format!("{reset}{}", label.get_default_token()));
        }

        replacement
    });
}

fn parse_regular_tokens(label: &FLabel) {
    base_parse(label, &mut |text, index| {
        let mut float_value = 0.0f32;
        let mut string_value: Option<String> = None;
        let mut effect: Option<FEffectRef> = None;
        let mut index_offset = 0;

        let units = utf16(&text);
        let params_string = find_params(&units);
        let has_params = params_string.is_some();
        let text_no_params = if has_params {
            let eq = units.iter().position(|&c| c == b'=' as u16).unwrap();
            from_utf16(&units[..eq])
        } else {
            text.clone()
        };

        let mut token_category = TokenCategory::event;
        match InternalToken::from_name(&text_no_params) {
            None => {
                let (start, end) = FConfig::with(|c| {
                    let start = c.effects.contains_key(&text_no_params);
                    let no_params = utf16(&text_no_params);
                    let end = !no_params.is_empty() && c.effects.contains_key(&from_utf16(&no_params[1..]));
                    (start, end)
                });
                if start {
                    token_category = TokenCategory::effectStart;
                } else if end {
                    token_category = TokenCategory::effectEnd;
                }
            }
            Some(tmp_token) => token_category = tmp_token.category(),
        }

        let default_wait = FConfig::with(|c| c.default_wait_value);
        let speed = FConfig::with(|c| c.default_speed_per_char);
        match token_category {
            TokenCategory::wait => {
                float_value = match &params_string {
                    Some(p) => Strings::parse_float_or(&split_semicolons(p)[0], default_wait),
                    None => default_wait,
                };
            }
            TokenCategory::event => {
                //use the entire parameter list as a string
                //if there isn't any params, use the raw token text (usually {event})
                string_value = Some(params_string.clone().unwrap_or_else(|| text.clone()));
                index_offset = -1;
            }
            TokenCategory::speed => match text_no_params.as_str() {
                "speed" => {
                    float_value = speed
                        / match &params_string {
                            Some(p) => Strings::parse_float_or(&split_semicolons(p)[0], 1.0),
                            None => 1.0,
                        };
                }
                "slower" => float_value = speed / 0.500,
                "slow" => float_value = speed / 0.667,
                "normal" => float_value = speed,
                "fast" => float_value = speed / 2.000,
                "faster" => float_value = speed / 4.000,
                _ => {}
            },
            TokenCategory::effectStart => {
                let prov = FConfig::with(|c| c.effects.get(&text_no_params).cloned()).unwrap();
                let e = prov();
                // (parsing a parameter cannot fail here: the parsers return defaults)
                if let Some(p) = &params_string {
                    e.borrow_mut().apply_params(&split_semicolons(p));
                }
                e.borrow_mut().base_mut().end_token = Some(format!("/{text_no_params}"));
                effect = Some(e);
            }
            _ => {}
        }

        let mut entry = TokenEntry::new(text_no_params, token_category, index + index_offset - 1, float_value, string_value);
        entry.effect = effect;
        label.token_entries.borrow_mut().push(entry);

        Some(format!("{{{text}}}"))
    });
}

fn parse_all_tokens(text: &[u16], handler: &mut dyn FnMut(usize, usize)) {
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        if c == b'\\' as u16 {
            //escaped token, skip and continue
            i += 2;
            continue;
        }

        let end = if c == b'[' as u16 {
            b']' as u16
        } else if c == b'{' as u16 {
            b'}' as u16
        } else {
            b'_' as u16
        };
        if end != b'_' as u16 {
            let mut j = i + 1;
            while j < text.len() {
                //nested tokens, do not parse
                if text[j] == c {
                    break;
                } else if text[j] == end {
                    //found token end!
                    handler(i + 1, j);
                    i = j;
                    break;
                }
                j += 1;
            }
        }
        i += 1;
    }
}

fn strip_tokens(label: &FLabel) {
    base_parse(label, &mut |_text, _index| Some(String::new()));

    //must be a square token
    let text = label.label.get_text_units();
    parse_all_tokens(&text, &mut |_from, _to| {});
}

/// Returns the replacement string intended to be used on {RESET} tokens.
fn get_reset_replacement() -> String {
    let mut tokens: Vec<String> = FConfig::with(|c| c.effects.keys().cloned().collect());
    for m in tokens.iter_mut() {
        *m = format!("/{m}");
    }
    tokens.push("clear".into());
    tokens.push("normal".into());

    let mut sb = String::new();
    for token in &tokens {
        sb.push('{');
        sb.push_str(token);
        sb.push('}');
    }
    sb
}

arc_core::java_enum! {
    pub enum InternalToken {
        wait,
        speed,
        slower,
        slow,
        normal,
        fast,
        faster,
        color,
        clearcolor,
        endcolor,
        var,
        event,
        reset,
        skip,
    }
}

impl InternalToken {
    pub fn category(self) -> TokenCategory {
        match self {
            InternalToken::wait => TokenCategory::wait,
            InternalToken::speed | InternalToken::slower | InternalToken::slow | InternalToken::normal | InternalToken::fast | InternalToken::faster => {
                TokenCategory::speed
            }
            InternalToken::color | InternalToken::clearcolor | InternalToken::endcolor => TokenCategory::color,
            InternalToken::var => TokenCategory::variable,
            InternalToken::event => TokenCategory::event,
            InternalToken::reset => TokenCategory::reset,
            InternalToken::skip => TokenCategory::skip,
        }
    }

    /// `fromName(String name)`: case-insensitive.
    pub fn from_name(name: &str) -> Option<InternalToken> {
        InternalToken::values().iter().copied().find(|token| arc_core::rt::java::equals_ignore_case(name, token.name()))
    }
}

arc_core::java_enum! {
    pub enum TokenCategory {
        wait,
        speed,
        color,
        variable,
        event,
        reset,
        skip,
        effectStart,
        effectEnd,
    }
}

/// Container representing a token, parsed parameters and its position in text.
pub struct TokenEntry {
    pub token: String,
    pub category: TokenCategory,
    pub index: i32,
    pub float_value: f32,
    pub string_value: Option<String>,
    pub effect: Option<FEffectRef>,
}

impl TokenEntry {
    pub fn new(token: String, category: TokenCategory, index: i32, float_value: f32, string_value: Option<String>) -> Self {
        TokenEntry { token, category, index, float_value, string_value, effect: None }
    }
}
