// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/util/Stype.java

//! A type element: a struct of a source file, with the methods of its `impl` blocks.
//!
//! Port notes: Java class hierarchy queries (`interfaces()`, `superclasses()`) are read by the processors that need
//! them from their own attributes, when those processors are ported (phase 6).

use std::fmt;

use crate::annotations::base_processor::SourceUnit;
use crate::annotations::util::selement::{Selement, Smethod, Svar};

#[derive(Clone, Copy)]
pub struct Stype<'a> {
    pub e: &'a syn::ItemStruct,
    pub unit: &'a SourceUnit,
}

impl<'a> Stype<'a> {
    pub fn new(e: &'a syn::ItemStruct, unit: &'a SourceUnit) -> Self {
        Stype { e, unit }
    }

    /// `fields()`: in declaration order.
    pub fn fields(&self) -> Vec<Svar<'a>> {
        let owner = self.e.ident.to_string();
        self.e.fields.iter().map(|f| Svar::new(f, owner.clone(), self.unit)).collect()
    }

    /// `methods()`: the functions of every `impl` block of this type in its source file, in declaration order.
    pub fn methods(&self) -> Vec<Smethod<'a>> {
        let name = self.e.ident.to_string();
        let mut out = Vec::new();
        for item in self.unit.all_items() {
            if let syn::Item::Impl(imp) = item {
                let is_self = matches!(&*imp.self_ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == name));
                if !is_self {
                    continue;
                }
                for it in &imp.items {
                    if let syn::ImplItem::Fn(f) = it {
                        out.push(Smethod::new(f, name.clone(), self.unit));
                    }
                }
            }
        }
        out
    }
}

impl Selement for Stype<'_> {
    fn attrs(&self) -> &[syn::Attribute] {
        &self.e.attrs
    }

    fn name(&self) -> String {
        self.e.ident.to_string()
    }

    fn unit(&self) -> &SourceUnit {
        self.unit
    }

    fn full_name(&self) -> String {
        let mut path = vec!["crate".to_string()];
        path.extend(self.unit.module.iter().cloned());
        path.push(self.name());
        path.join("::")
    }
}

impl fmt::Display for Stype<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.full_name())
    }
}
