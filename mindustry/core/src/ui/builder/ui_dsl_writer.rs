// port of: Mindustry-160.8/core/src/mindustry/ui/builder/UiDslWriter.java

use arc_core::rt::java::{char_is_whitespace, float_to_string};
use arc_core::util::strings::Strings;

use crate::ui::builder::ui_builder::{Entry, EntryValue, NodeBuilder};
use crate::ui::builder::ui_key::UiKey;

/// Converts a parsed NodeBuilder tree back into UI DSL source text.
pub struct UiDslWriter;

impl UiDslWriter {
    /// Writes the root node's entries (no wrapping block, since root is an implicit table body).
    /// `write(NodeBuilder<?> root)`
    pub fn write(root: &NodeBuilder) -> String {
        let mut sb = String::new();
        Self::write_entries(&mut sb, &root.entries, 0);
        sb
    }

    /// `writeEntries(StringBuilder sb, Seq<Entry> entries, int depth)`
    fn write_entries(sb: &mut String, entries: &[Entry], depth: usize) {
        for e in entries {
            // "row" marker
            if e.key == UiKey::row && matches!(e.value, EntryValue::Bool(_)) {
                Self::indent(sb, depth);
                sb.push_str("row\n");
                continue;
            }

            // nested node (child added via block, shorthand, or bare)
            if let EntryValue::Node(child) = &e.value {
                Self::write_child_node(sb, child, depth);
                continue;
            }

            // plain property: key: value
            Self::indent(sb, depth);
            sb.push_str(e.key.name());
            sb.push_str(": ");
            sb.push_str(&Self::format_value(&e.value));
            sb.push('\n');
        }
    }

    /// `writeChildNode(StringBuilder sb, NodeBuilder<?> child, int depth)`
    fn write_child_node(sb: &mut String, child: &NodeBuilder, depth: usize) {
        Self::indent(sb, depth);
        sb.push_str(child.type_.name());

        let shorthand_key = Self::shorthand_type(child.type_);
        let shorthand = child.entries.iter().position(|e| e.key == shorthand_key && matches!(e.value, EntryValue::Str(_)));

        let rest: Vec<Entry> = child.entries.iter().enumerate().filter(|(i, _)| Some(*i) != shorthand).map(|(_, e)| e.clone()).collect();

        if let Some(i) = shorthand {
            sb.push_str(": ");
            sb.push_str(&Self::format_value(&child.entries[i].value));
        }

        if rest.is_empty() {
            sb.push('\n');
        } else {
            if shorthand.is_some() {
                sb.push(' ');
            }
            sb.push_str("{\n");
            Self::write_entries(sb, &rest, depth + 1);
            Self::indent(sb, depth);
            sb.push_str("}\n");
        }
    }

    /// Mirrors UiDslParser's getShorthandType: image uses region, everything else uses text.
    /// `shorthandType(UiKey key)`
    fn shorthand_type(key: UiKey) -> UiKey {
        match key {
            UiKey::image => UiKey::region,
            _ => UiKey::text,
        }
    }

    /// `formatValue(Object value)`
    fn format_value(value: &EntryValue) -> String {
        match value {
            EntryValue::Bool(b) => if *b { "true" } else { "false" }.to_string(),
            EntryValue::Float(f) => Self::format_float(*f),
            EntryValue::Str(s) => {
                if Self::needs_quotes(s) {
                    Self::quote(s)
                } else {
                    s.clone()
                }
            }
            EntryValue::Node(_) => panic!("IllegalArgumentException: Unsupported value type"),
        }
    }

    /// `formatFloat(float f)`
    fn format_float(f: f32) -> String {
        // (`f == (long)f`: the cast saturates and maps NaN to 0, like Java)
        if f == (f as i64) as f32 {
            return (f as i64).to_string();
        }
        float_to_string(f)
    }

    /// A bare token round-trips correctly only if the parser wouldn't reinterpret it as a bool/number/keyword.
    /// `needsQuotes(String s)`
    fn needs_quotes(s: &str) -> bool {
        if s.is_empty() {
            return true;
        }
        if s == "true" || s == "false" {
            return true;
        }
        if !Strings::parse_float_or(s, f32::NAN).is_nan() {
            return true;
        }

        for c in s.encode_utf16() {
            if char_is_whitespace(c) || c == '{' as u16 || c == '}' as u16 || c == ':' as u16 || c == '"' as u16 || c == '\\' as u16 {
                return true;
            }
        }
        // avoid accidentally starting a line comment
        s.starts_with("//")
    }

    /// `quote(String s)`
    fn quote(s: &str) -> String {
        let mut sb = String::new();
        sb.push('"');
        for c in s.chars() {
            if c == '"' || c == '\\' {
                sb.push('\\');
                sb.push(c);
            } else if c == '\n' {
                sb.push_str("\\n");
            } else {
                sb.push(c);
            }
        }
        sb.push('"');
        sb
    }

    /// `indent(StringBuilder sb, int depth)`
    fn indent(sb: &mut String, depth: usize) {
        for _ in 0..depth {
            sb.push_str("  ");
        }
    }
}
