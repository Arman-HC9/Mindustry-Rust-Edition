// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/util/Selement.java

//! Wrapper over Element with added utility functions.
//! I would have preferred to use extension methods for this, but Java doesn't have any.
//!
//! Port notes: an element is a `syn` item of a parsed source file ([`SourceUnit`]); `Selement` is the trait of the
//! three element wrappers ([`Stype`], [`Svar`], [`Smethod`]). `up()` (the enclosing element) is the enclosing type's
//! name. Annotations are the item's attributes, matched by their last path segment.

use crate::annotations::base_processor::SourceUnit;
use crate::annotations::util::annotation_proxy_maker::Annotation;

pub use crate::annotations::util::smethod::Smethod;
pub use crate::annotations::util::stype::Stype;
pub use crate::annotations::util::svar::Svar;

pub trait Selement {
    /// The attributes of the element.
    fn attrs(&self) -> &[syn::Attribute];

    /// `getSimpleName()`
    fn name(&self) -> String;

    /// The source file of the element.
    fn unit(&self) -> &SourceUnit;

    /// `toString()`: the qualified name (`crate::world::tile::Tile`) for types, the name for members.
    fn full_name(&self) -> String;

    /// The doc comment, `null` if there is none.
    fn doc(&self) -> Option<String> {
        let lines: Vec<String> = self
            .attrs()
            .iter()
            .filter(|a| a.path().is_ident("doc"))
            .filter_map(|a| match &a.meta {
                syn::Meta::NameValue(nv) => match &nv.value {
                    syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        if lines.is_empty() { None } else { Some(lines.join("\n")) }
    }

    /// `annotations()`: every attribute that is not a doc comment.
    fn annotations(&self) -> Vec<&syn::Attribute> {
        self.attrs().iter().filter(|a| !a.path().is_ident("doc")).collect()
    }

    /// `annotation(Class)`: the annotation named `name` (`#[name ...]`), `null` if absent. Malformed arguments panic
    /// (a processor error in Java).
    fn annotation(&self, name: &str) -> Option<Annotation> {
        self.attrs()
            .iter()
            .find(|a| a.path().segments.last().is_some_and(|s| s.ident == name))
            .map(|a| Annotation::from_attr(a).unwrap_or_else(|e| panic!("{}: {e}", self.full_name())))
    }

    /// `has(Class)`
    fn has(&self, name: &str) -> bool {
        self.attrs().iter().any(|a| a.path().segments.last().is_some_and(|s| s.ident == name))
    }
}

/// Converts a Rust snake_case member name to the Java camelCase name it ports (`cost_id` -> `costId`).
pub fn java_name(rust: &str) -> String {
    let rust = rust.trim_start_matches("r#");
    let mut out = String::with_capacity(rust.len());
    let mut upper = false;
    for (i, c) in rust.chars().enumerate() {
        if c == '_' && i > 0 {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// Converts a Java camelCase/PascalCase name to snake_case (`TileOpData` -> `tile_op_data`, `costId` -> `cost_id`).
pub fn snake_name(java: &str) -> String {
    let mut out = String::with_capacity(java.len() + 4);
    let chars: Vec<char> = java.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let prev_lower = i > 0 && (chars[i - 1].is_ascii_lowercase() || chars[i - 1].is_ascii_digit());
            let next_lower = i + 1 < chars.len() && chars[i + 1].is_ascii_lowercase();
            let prev_upper = i > 0 && chars[i - 1].is_ascii_uppercase();
            if i > 0 && (prev_lower || (prev_upper && next_lower)) && !out.ends_with('_') {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(java_name("cost_id"), "costId");
        assert_eq!(java_name("x"), "x");
        assert_eq!(java_name("r#type"), "type");
        assert_eq!(snake_name("TileOpData"), "tile_op_data");
        assert_eq!(snake_name("costId"), "cost_id");
        assert_eq!(snake_name("GLProfiler"), "gl_profiler");
        assert_eq!(snake_name("BufferItemLegacy"), "buffer_item_legacy");
    }
}
