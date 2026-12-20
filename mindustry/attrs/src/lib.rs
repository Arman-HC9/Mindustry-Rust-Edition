//! Inert attributes for the annotations of `mindustry.annotations.Annotations` placed on items that are compiled
//! (component methods, remote methods...). They change nothing: the generators of `mindustry-macros` read them from
//! the sources with `syn`. (No Java equivalent: Java annotations need no definition at the use site.)
//!
//! `#[component]` is the exception that rewrites its item: a component's field list (`struct XComp { fields }`) only
//! describes the fields that the generator puts in each entity (with `#[init(expr)]` initializers and field
//! annotations); it compiles to a unit struct `XComp` that carries the component's associated functions.
use proc_macro::TokenStream;
use quote::quote;

macro_rules! inert {
    ($($name:ident),* $(,)?) => {$(
        #[proc_macro_attribute]
        pub fn $name(_attr: TokenStream, item: TokenStream) -> TokenStream {
            item
        }
    )*};
}

// Annotations on methods and types that leave the item as it is.
inert!(
    replace, method_priority, call_super, internal_impl, final_, abstract_, base_component, entity_def, entity_interface, group_def, remote,
    type_io_handler, nullable, read_only, implements, iface
);

/// `@Load` fields: `#[mindustry_attrs::loads]` on a struct removes the `#[load(..)]` attributes of its fields (the generator
/// `ContentRegions` reads them from the sources).
#[proc_macro_attribute]
pub fn loads(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut s = syn::parse_macro_input!(item as syn::ItemStruct);
    for f in s.fields.iter_mut() {
        f.attrs.retain(|a| !a.path().is_ident("load"));
    }
    quote!(#s).into()
}

/// `@Component`: the struct becomes a unit marker; its fields are read by the entity generator. So that the field
/// types and `#[init(expr)]` initializers are checked where they are written (and their imports used), they are also
/// emitted as a struct `XCompFields` and functions `__init_<field>()`, never used.
#[proc_macro_attribute]
pub fn component(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let s = syn::parse_macro_input!(item as syn::ItemStruct);
    let (vis, name, attrs) = (&s.vis, &s.ident, s.attrs.iter().filter(|a| a.path().is_ident("doc")));
    let fields_name = quote::format_ident!("{}Fields", name);
    let fields = s.fields.iter().map(|f| {
        let (n, t) = (&f.ident, &f.ty);
        quote!(#n: #t)
    });
    let inits = s.fields.iter().filter_map(|f| {
        let a = f.attrs.iter().find(|a| a.path().is_ident("init"))?;
        let e: syn::Expr = a.parse_args().ok()?;
        let (t, fname) = (&f.ty, quote::format_ident!("__init_{}_{}", name, f.ident.as_ref().unwrap()));
        Some(quote!(#[allow(dead_code, non_snake_case)] fn #fname() -> #t { #e }))
    });
    quote!(
        #(#attrs)* #[allow(dead_code)] #vis struct #name;
        #[allow(dead_code)] struct #fields_name { #(#fields,)* }
        #(#inits)*
    )
    .into()
}

/// `#[derive(Reflect)]`: the `java.lang.reflect` view of a Java class ported as a Rust struct (`arc_core::rt::reflect`),
/// used by `Json` (rules, mod content...). Struct attribute `#[java(class = "mindustry.game.Rules")]` (binary name);
/// field attributes `#[java(name = "x")]` (default: camelCase of the Rust name without a trailing `_`),
/// `#[java(transient)]`, `#[java(final_)]`, `#[java(skip)]` (not a Java field). Fields are declared in Java order. The
/// `#[java(equals = "path::to::fn")]` gives `equals(Object)` (`fn(&Self, &Self) -> bool`). The
/// struct must be `Clone + Default` (`newInstance()`) and its field types `ClassOf + ToValue + FromValue`.
#[proc_macro_derive(Reflect, attributes(java))]
pub fn derive_reflect(item: TokenStream) -> TokenStream {
    let s = syn::parse_macro_input!(item as syn::ItemStruct);
    match reflect_impl(&s) {
        Ok(t) => t.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

#[derive(Default)]
struct JavaOpts {
    class: Option<String>,
    equals: Option<String>,
    serializable: bool,
    name: Option<String>,
    transient: bool,
    final_: bool,
    skip: bool,
}

fn java_opts(attrs: &[syn::Attribute]) -> syn::Result<JavaOpts> {
    let mut o = JavaOpts::default();
    for a in attrs.iter().filter(|a| a.path().is_ident("java")) {
        a.parse_nested_meta(|m| {
            if m.path.is_ident("class") {
                o.class = Some(m.value()?.parse::<syn::LitStr>()?.value());
            } else if m.path.is_ident("equals") {
                o.equals = Some(m.value()?.parse::<syn::LitStr>()?.value());
            } else if m.path.is_ident("serializable") {
                o.serializable = true;
            } else if m.path.is_ident("name") {
                o.name = Some(m.value()?.parse::<syn::LitStr>()?.value());
            } else if m.path.is_ident("transient") {
                o.transient = true;
            } else if m.path.is_ident("final_") {
                o.final_ = true;
            } else if m.path.is_ident("skip") {
                o.skip = true;
            } else {
                return Err(m.error("unknown java option"));
            }
            Ok(())
        })?;
    }
    Ok(o)
}

fn camel(rust: &str) -> String {
    let rust = rust.trim_start_matches("r#").trim_end_matches('_');
    let mut out = String::new();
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

fn reflect_impl(s: &syn::ItemStruct) -> syn::Result<proc_macro2::TokenStream> {
    let name = &s.ident;
    let opts = java_opts(&s.attrs)?;
    let r = quote!(arc_core::rt::reflect);
    let equals = match &opts.equals {
        Some(p) => {
            let p: syn::Path = syn::parse_str(p)?;
            quote!(
                fn java_equals(&self, other: &dyn #r::Reflect) -> bool {
                    other.downcast_ref::<#name>().is_some_and(|o| #p(self, o))
                }
            )
        }
        None => quote!(),
    };
    let serializable = if opts.serializable {
        quote!(
            fn as_json_serializable(&mut self) -> Option<&mut dyn arc_core::util::serialization::json::JsonSerializable> {
                Some(self)
            }
        )
    } else {
        quote!()
    };
    let class_name = opts.class.ok_or_else(|| syn::Error::new_spanned(name, "missing #[java(class = \"...\")]"))?;
    let class = quote::format_ident!("__CLASS_{}", name);
    let fields_static = quote::format_ident!("__FIELDS_{}", name);
    let mut descs = Vec::new();
    let mut gets = Vec::new();
    let mut sets = Vec::new();
    for f in &s.fields {
        let fo = java_opts(&f.attrs)?;
        if fo.skip {
            continue;
        }
        let ident = f.ident.as_ref().unwrap();
        let jname = fo.name.unwrap_or_else(|| camel(&ident.to_string()));
        let ty = &f.ty;
        let mut mods = quote!(#r::modifier::PUBLIC);
        if fo.transient {
            mods = quote!(#mods | #r::modifier::TRANSIENT);
        }
        if fo.final_ {
            mods = quote!(#mods | #r::modifier::FINAL);
        }
        descs.push(quote!(#r::Field {
            name: #jname,
            type_: <#ty as #r::ClassOf>::CLASS,
            generic_args: <#ty as #r::ClassOf>::ARGS,
            modifiers: #mods,
            deprecated: false,
            declaring_class: &#class,
            static_access: None,
        }));
        gets.push(quote!(#jname => #r::ToValue::to_value(&self.#ident),));
        sets.push(quote!(#jname => self.#ident = <#ty as #r::FromValue>::from_value(&value),));
    }
    let n = descs.len();
    Ok(quote!(
        #[allow(non_upper_case_globals)]
        pub static #class: #r::Class = #r::Class {
            fields: &#fields_static,
            new_instance: Some(|| #r::Value::obj(<#name as Default>::default())),
            ..#r::Class::plain(#class_name, Some(&#r::OBJECT))
        };
        #[allow(non_upper_case_globals)]
        static #fields_static: [#r::Field; #n] = [#(#descs),*];

        impl #r::ClassOf for #name {
            const CLASS: &'static #r::Class = &#class;
        }
        impl #r::HasClass for #name {
            fn class() -> &'static #r::Class {
                &#class
            }
        }
        impl #r::Reflect for #name {
            fn get_class(&self) -> &'static #r::Class {
                &#class
            }
            fn get_field(&self, name: &str) -> #r::Value {
                match name {
                    #(#gets)*
                    _ => panic!("IllegalArgumentException: no field {name} in {}", #class_name),
                }
            }
            fn set_field(&mut self, name: &str, value: #r::Value) {
                match name {
                    #(#sets)*
                    _ => panic!("IllegalArgumentException: no field {name} in {}", #class_name),
                }
            }
            #equals
            #serializable
        }
        impl #r::ToValue for #name {
            fn to_value(&self) -> #r::Value {
                #r::Value::obj(Clone::clone(self))
            }
        }
        impl #r::FromValue for #name {
            fn from_value(v: &#r::Value) -> Self {
                match v {
                    #r::Value::Obj(o) => o.borrow().downcast_ref::<#name>().expect("ClassCastException").clone(),
                    _ => panic!("IllegalArgumentException: expected {}", #class_name),
                }
            }
        }
    ))
}
