// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/util/Svar.java

//! A variable element: a struct field (or a function parameter).

use quote::ToTokens;

use crate::annotations::base_processor::SourceUnit;
use crate::annotations::util::selement::Selement;

#[derive(Clone)]
pub struct Svar<'a> {
    pub e: &'a syn::Field,
    /// `up()`: the enclosing type's name.
    pub owner: String,
    pub unit: &'a SourceUnit,
}

impl<'a> Svar<'a> {
    pub fn new(e: &'a syn::Field, owner: String, unit: &'a SourceUnit) -> Self {
        Svar { e, owner, unit }
    }

    /// `descString()`: `Owner#name`.
    pub fn desc_string(&self) -> String {
        format!("{}#{}", self.owner, self.name())
    }

    /// `mirror().toString()`: the field type, as written (`i32`, `Vec<Unit>`).
    pub fn type_string(&self) -> String {
        type_string(&self.e.ty)
    }

    /// `is(Modifier.PUBLIC)`
    pub fn is_public(&self) -> bool {
        matches!(self.e.vis, syn::Visibility::Public(_))
    }
}

impl Selement for Svar<'_> {
    fn attrs(&self) -> &[syn::Attribute] {
        &self.e.attrs
    }

    fn name(&self) -> String {
        self.e.ident.as_ref().map(|i| i.to_string()).unwrap_or_default()
    }

    fn unit(&self) -> &SourceUnit {
        self.unit
    }

    fn full_name(&self) -> String {
        self.name()
    }
}

/// A type as written, without the spaces `quote` puts between tokens (`Vec < i32 >` -> `Vec<i32>`).
pub fn type_string(ty: &syn::Type) -> String {
    let s = ty.to_token_stream().to_string();
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c == ' ' {
            let prev = if i > 0 { chars[i - 1] } else { ' ' };
            let next = chars.get(i + 1).copied().unwrap_or(' ');
            let keep = (prev.is_alphanumeric() || prev == '_') && (next.is_alphanumeric() || next == '_') || prev == ',';
            if keep {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
    }
    out
}
