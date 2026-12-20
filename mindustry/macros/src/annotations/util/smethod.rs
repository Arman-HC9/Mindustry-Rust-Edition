// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/util/Smethod.java

//! An executable element: a function of an `impl` block.

use quote::ToTokens;

use crate::annotations::base_processor::SourceUnit;
use crate::annotations::util::selement::Selement;
use crate::annotations::util::svar::type_string;

#[derive(Clone)]
pub struct Smethod<'a> {
    pub e: &'a syn::ImplItemFn,
    /// `up()`: the enclosing type's name.
    pub owner: String,
    pub unit: &'a SourceUnit,
}

impl<'a> Smethod<'a> {
    pub fn new(e: &'a syn::ImplItemFn, owner: String, unit: &'a SourceUnit) -> Self {
        Smethod { e, owner, unit }
    }

    /// `is(Modifier.STATIC)`: no `self` receiver.
    pub fn is_static(&self) -> bool {
        self.e.sig.receiver().is_none()
    }

    /// `is(Modifier.PUBLIC)`
    pub fn is_public(&self) -> bool {
        matches!(self.e.vis, syn::Visibility::Public(_))
    }

    /// `params()`: name and type of each parameter after the receiver.
    pub fn params(&self) -> Vec<(String, String)> {
        self.e
            .sig
            .inputs
            .iter()
            .filter_map(|a| match a {
                syn::FnArg::Typed(t) => Some((t.pat.to_token_stream().to_string(), type_string(&t.ty))),
                syn::FnArg::Receiver(_) => None,
            })
            .collect()
    }

    /// `isVoid()`
    pub fn is_void(&self) -> bool {
        matches!(self.e.sig.output, syn::ReturnType::Default)
    }

    /// `ret()`: the return type as written, `void` for none.
    pub fn ret(&self) -> String {
        match &self.e.sig.output {
            syn::ReturnType::Default => "void".to_string(),
            syn::ReturnType::Type(_, t) => type_string(t),
        }
    }

    /// `descString()`: `Owner#name(types)`.
    pub fn desc_string(&self) -> String {
        format!("{}#{}", self.owner, self.simple_string())
    }

    /// `simpleString()`: `name(types)`.
    pub fn simple_string(&self) -> String {
        format!("{}({})", self.name(), self.params().iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(", "))
    }
}

impl Selement for Smethod<'_> {
    fn attrs(&self) -> &[syn::Attribute] {
        &self.e.attrs
    }

    fn name(&self) -> String {
        self.e.sig.ident.to_string()
    }

    fn unit(&self) -> &SourceUnit {
        self.unit
    }

    fn full_name(&self) -> String {
        self.simple_string()
    }
}
