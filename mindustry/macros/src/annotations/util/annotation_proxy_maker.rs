// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/util/AnnotationProxyMaker.java

//! Builds annotation values from what the compiler parsed.
//!
//! Port notes: the Java class builds a `java.lang.annotation.Annotation` proxy from javac's `Attribute.Compound`, so the
//! processors can call `annotation.value()`. Here an [`Annotation`] is read from a `syn::Attribute`; the processors call
//! typed getters with the Java default (`ann.bool("pooled", false)`). Forms (see `annotations.rs`): `#[name]`,
//! `#[name(value)]`, `#[name(key = value, flag, ...)]`; values are literals (with an optional `-`), paths (enum
//! constants, classes) and arrays `[a, b]`.

use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::{Expr, Lit, Token};

/// A value of an annotation member.
#[derive(Clone, Debug, PartialEq)]
pub enum AnnotationValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    /// An enum constant or a class: the path as written (`Loc::both`, `Unitc`).
    Path(String),
    Array(Vec<AnnotationValue>),
}

impl AnnotationValue {
    /// The last segment of a path value (`Loc::both` -> `both`).
    pub fn path_last(&self) -> Option<&str> {
        match self {
            AnnotationValue::Path(p) => Some(p.rsplit("::").next().unwrap_or(p)),
            _ => None,
        }
    }

    fn parse(expr: &Expr) -> Result<AnnotationValue, String> {
        Ok(match expr {
            Expr::Lit(l) => match &l.lit {
                Lit::Bool(b) => AnnotationValue::Bool(b.value),
                Lit::Int(i) => AnnotationValue::Int(i.base10_parse::<i64>().map_err(|e| e.to_string())?),
                Lit::Float(f) => AnnotationValue::Float(f.base10_parse::<f64>().map_err(|e| e.to_string())?),
                Lit::Str(s) => AnnotationValue::Str(s.value()),
                other => return Err(format!("unsupported annotation literal `{}`", other.to_token_stream())),
            },
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => match AnnotationValue::parse(&u.expr)? {
                AnnotationValue::Int(i) => AnnotationValue::Int(-i),
                AnnotationValue::Float(f) => AnnotationValue::Float(-f),
                other => return Err(format!("cannot negate {other:?}")),
            },
            Expr::Path(p) => AnnotationValue::Path(path_string(&p.path)),
            Expr::Array(a) => AnnotationValue::Array(a.elems.iter().map(AnnotationValue::parse).collect::<Result<_, _>>()?),
            Expr::Group(g) => AnnotationValue::parse(&g.expr)?,
            Expr::Paren(p) => AnnotationValue::parse(&p.expr)?,
            other => return Err(format!("unsupported annotation value `{}`", other.to_token_stream())),
        })
    }
}

/// `a::b::C` without spaces.
pub fn path_string(path: &syn::Path) -> String {
    path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::")
}

/// An annotation read from an attribute: its name (last path segment) and its members in source order.
#[derive(Clone, Debug, PartialEq)]
pub struct Annotation {
    pub name: String,
    pub values: Vec<(String, AnnotationValue)>,
}

impl Annotation {
    /// `generateAnnotation(Compound, Class)`
    pub fn from_attr(attr: &syn::Attribute) -> Result<Annotation, String> {
        let name = attr.path().segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        let mut values = Vec::new();
        match &attr.meta {
            syn::Meta::Path(_) => {}
            syn::Meta::NameValue(nv) => values.push(("value".to_string(), AnnotationValue::parse(&nv.value)?)),
            syn::Meta::List(list) => {
                let args = list
                    .parse_args_with(Punctuated::<Expr, Token![,]>::parse_terminated)
                    .map_err(|e| format!("#[{name}]: {e}"))?;
                let single = args.len() == 1;
                for arg in args {
                    match &arg {
                        Expr::Assign(a) => {
                            let key = match &*a.left {
                                Expr::Path(p) if p.path.get_ident().is_some() => p.path.get_ident().unwrap().to_string(),
                                other => return Err(format!("#[{name}]: bad member name `{}`", other.to_token_stream())),
                            };
                            values.push((key, AnnotationValue::parse(&a.right)?));
                        }
                        // a bare lower-case identifier among other members is a boolean flag (`unreliable`)
                        Expr::Path(p) if !single && is_flag(&p.path) => {
                            values.push((p.path.get_ident().unwrap().to_string(), AnnotationValue::Bool(true)));
                        }
                        other => values.push(("value".to_string(), AnnotationValue::parse(other)?)),
                    }
                }
            }
        }
        Ok(Annotation { name, values })
    }

    pub fn get(&self, key: &str) -> Option<&AnnotationValue> {
        self.values.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn has_value(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn bool(&self, key: &str, default: bool) -> bool {
        match self.get(key) {
            Some(AnnotationValue::Bool(b)) => *b,
            Some(other) => panic!("@{}.{key}: expected a boolean, got {other:?}", self.name),
            None => default,
        }
    }

    pub fn int(&self, key: &str, default: i64) -> i64 {
        match self.get(key) {
            Some(AnnotationValue::Int(i)) => *i,
            Some(other) => panic!("@{}.{key}: expected an int, got {other:?}", self.name),
            None => default,
        }
    }

    pub fn float(&self, key: &str, default: f64) -> f64 {
        match self.get(key) {
            Some(AnnotationValue::Float(f)) => *f,
            Some(AnnotationValue::Int(i)) => *i as f64,
            Some(other) => panic!("@{}.{key}: expected a float, got {other:?}", self.name),
            None => default,
        }
    }

    pub fn string(&self, key: &str, default: &str) -> String {
        match self.get(key) {
            Some(AnnotationValue::Str(s)) => s.clone(),
            Some(other) => panic!("@{}.{key}: expected a string, got {other:?}", self.name),
            None => default.to_string(),
        }
    }

    /// An enum constant member: its constant name.
    pub fn enum_(&self, key: &str, default: &str) -> String {
        match self.get(key) {
            Some(v @ AnnotationValue::Path(_)) => v.path_last().unwrap().to_string(),
            Some(AnnotationValue::Str(s)) => s.clone(),
            Some(other) => panic!("@{}.{key}: expected an enum constant, got {other:?}", self.name),
            None => default.to_string(),
        }
    }

    fn array(&self, key: &str) -> Vec<AnnotationValue> {
        match self.get(key) {
            Some(AnnotationValue::Array(a)) => a.clone(),
            // Java: a single element may be written without braces
            Some(v) => vec![v.clone()],
            None => Vec::new(),
        }
    }

    /// A `Class[]` member: the class paths as written.
    pub fn classes(&self, key: &str) -> Vec<String> {
        self.array(key)
            .into_iter()
            .map(|v| match v {
                AnnotationValue::Path(p) => p,
                other => panic!("@{}.{key}: expected classes, got {other:?}", self.name),
            })
            .collect()
    }

    pub fn ints(&self, key: &str) -> Vec<i64> {
        self.array(key)
            .into_iter()
            .map(|v| match v {
                AnnotationValue::Int(i) => i,
                other => panic!("@{}.{key}: expected ints, got {other:?}", self.name),
            })
            .collect()
    }

    pub fn strings(&self, key: &str) -> Vec<String> {
        self.array(key)
            .into_iter()
            .map(|v| match v {
                AnnotationValue::Str(s) => s,
                other => panic!("@{}.{key}: expected strings, got {other:?}", self.name),
            })
            .collect()
    }
}

fn is_flag(path: &syn::Path) -> bool {
    path.get_ident().is_some_and(|i| i.to_string().chars().next().is_some_and(|c| c.is_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ann(src: &str) -> Annotation {
        let item: syn::ItemStruct = syn::parse_str(&format!("{src} struct A;")).unwrap();
        Annotation::from_attr(&item.attrs[0]).unwrap()
    }

    #[test]
    fn forms() {
        let a = ann("#[remote(targets = Loc::both, called = server, unreliable, priority = PacketPriority::high)]");
        assert_eq!(a.enum_("targets", "server"), "both");
        assert_eq!(a.enum_("called", "none"), "server");
        assert!(a.bool("unreliable", false));
        assert!(!a.bool("forward", false));
        assert_eq!(a.enum_("variants", "all"), "all");
        assert_eq!(a.enum_("priority", "normal"), "high");

        let a = ann("#[method_priority(-1.5)]");
        assert_eq!(a.float("value", 0.0), -1.5);
        let a = ann("#[struct_field(8)]");
        assert_eq!(a.int("value", 0), 8);
        let a = ann("#[entity_def(value = [Unitc, Mechc], legacy = true)]");
        assert_eq!(a.classes("value"), vec!["Unitc", "Mechc"]);
        assert!(a.bool("legacy", false));
        let a = ann("#[entity_def(LaunchPayloadc)]");
        assert_eq!(a.classes("value"), vec!["LaunchPayloadc"]);
        let a = ann("#[load(\"@-top\", lengths = [2, 3])]");
        assert_eq!(a.string("value", ""), "@-top");
        assert_eq!(a.ints("lengths"), vec![2, 3]);
        let a = ann("#[struct_]");
        assert!(a.values.is_empty());
    }
}
