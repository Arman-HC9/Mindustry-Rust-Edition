// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java

// PORT-INCOMPLETE: base classes of base components without a definition (the Rust
// groups hold trait objects), the subclassing of non-final definitions (Building). They come with io/TypeIO and the
// blocks.

//! Generates the entity code from the components (`#[component] struct XComp`).
//!
//! Port design (see PORTING.md): a component's methods are associated functions generic over the entity
//! (`XComp::update(this: &E)`), compiled as written. The generator emits what javac's EntityProcess wrote as merged
//! source:
//! - for each component, the interface trait `Xc` (supertraits = its dependencies, the base components and its other
//!   interfaces; the field accessors `x()`/`set_x()`; its methods, each declared by the first trait that has it);
//! - for each entity definition, a struct with every field (`Cell`/`RefCell`) and the trait impls, whose methods call
//!   the components' functions in the Java order (priority, then component name): the Java concatenation of `void`
//!   bodies in labelled blocks, a `return` of a component ending only its own part;
//! - `Groups` (entity groups), `EntityMapping` (class ids from `annotations/.../classids.properties`).
//!
//! Instanceof on entities: `Entityc` gets `as_xc()`/`rc_xc()` for every interface, overridden by the entities that
//! implement it, and `as_any()` for the concrete type.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Ident, Token};

use crate::annotations::base_processor::{BaseProcessor, ProcessingEnv, SourceUnit};
use crate::annotations::util::selement::snake_name;

/// How an entity field is stored and accessed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldKind {
    /// `Cell<T>`, the getter copies.
    Copy,
    /// `RefCell<T>`, the getter clones (shared handles: `Rc`, strings, `Object`).
    Clone,
    /// `RefCell<T>`, the getter borrows mutably (objects mutated in place: `Vec2`, `Seq`...).
    Ref,
}

#[derive(Clone)]
pub struct FieldDef {
    pub name: Ident,
    /// name of the getter (`#[getter(x)]`, default: the field name)
    pub getter: Ident,
    pub ty: syn::Type,
    pub init: Option<TokenStream>,
    pub transient: bool,
    pub sync_field: Option<bool>,
    pub sync_local: bool,
    pub read_only: bool,
    pub import: bool,
    pub kind: FieldKind,
    pub comp: String,
    /// `@NoSync`
    pub no_sync: bool,
    /// `@NoSerialize`
    pub no_serialize: bool,
    /// `@SyncField(clamped = true)`: `#[sync_clamped]`
    pub sync_clamped: bool,
    /// the Java field name (`#[java_name("controller")]`, default: camelCase of the Rust name without a trailing `_`)
    pub java_name: String,
}

#[derive(Clone)]
pub struct MethodDef {
    pub name: Ident,
    /// parameters after `this`
    pub params: Vec<(Ident, syn::Type)>,
    pub output: syn::ReturnType,
    pub replace: bool,
    pub priority: f32,
    pub internal_impl: bool,
    pub abstract_: bool,
    pub iface: Option<syn::Path>,
    pub empty: bool,
    pub comp: String,
    pub comp_path: String,
    pub docs: Vec<syn::Attribute>,
}

impl MethodDef {
    fn is_void(&self) -> bool {
        matches!(self.output, syn::ReturnType::Default)
    }

    /// `toString()` of the Java method: name and parameter types.
    fn signature(&self) -> String {
        let ps: Vec<String> = self.params.iter().map(|(_, t)| quote!(#t).to_string()).collect();
        format!("{}({})", self.name, ps.join(", "))
    }
}

#[derive(Clone, Default)]
pub struct DefAttr {
    pub interfaces: Vec<String>,
    pub pooled: bool,
    pub serialize: bool,
    pub genio: bool,
    pub is_final: bool,
    pub legacy: bool,
    pub exclude_groups: Vec<String>,
}

pub struct Comp {
    pub name: String,
    pub base: bool,
    pub gen_interface: bool,
    pub base_component: bool,
    pub implements: Vec<syn::Path>,
    pub fields: Vec<FieldDef>,
    pub methods: Vec<MethodDef>,
    pub def: Option<DefAttr>,
    pub uses: Vec<String>,
    /// module path of the component (`crate::entities::comp::health_comp`)
    pub module: String,
}

pub struct GroupDef {
    pub name: String,
    pub types: Vec<String>,
    pub exclude: Vec<String>,
    pub spatial: bool,
    pub mapping: bool,
    pub collide: bool,
    pub update: bool,
}

/// `#[entity_def(A, B; key = value, ...)]` / `#[group_def(...)]`
struct DefArgs {
    types: Vec<Ident>,
    opts: Vec<(Ident, syn::Expr)>,
}

impl Parse for DefArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut types = Vec::new();
        while !input.is_empty() && !input.peek(Token![;]) {
            types.push(input.parse::<Ident>()?);
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }
        let mut opts = Vec::new();
        if input.peek(Token![;]) {
            input.parse::<Token![;]>()?;
            let list = Punctuated::<syn::MetaNameValue, Token![,]>::parse_terminated(input)?;
            for nv in list {
                opts.push((nv.path.get_ident().cloned().ok_or_else(|| input.error("option name"))?, nv.value));
            }
        }
        Ok(DefArgs { types, opts })
    }
}

fn expr_bool(e: &syn::Expr) -> bool {
    matches!(e, syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(b), .. }) if b.value)
}

fn expr_idents(e: &syn::Expr) -> Vec<String> {
    match e {
        syn::Expr::Array(a) => a.elems.iter().flat_map(expr_idents).collect(),
        syn::Expr::Path(p) => vec![p.path.segments.last().unwrap().ident.to_string()],
        syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => vec![s.value()],
        _ => vec![],
    }
}

fn attr_named<'a>(attrs: &'a [syn::Attribute], name: &str) -> Option<&'a syn::Attribute> {
    attrs.iter().find(|a| a.path().segments.last().is_some_and(|s| s.ident == name))
}

fn parse_def(attr: &syn::Attribute) -> Result<DefAttr, String> {
    let args: DefArgs = attr.parse_args().map_err(|e| format!("entity_def: {e}"))?;
    let mut d = DefAttr {
        interfaces: args.types.iter().map(|i| i.to_string()).collect(),
        pooled: false,
        serialize: true,
        genio: true,
        is_final: true,
        legacy: false,
        exclude_groups: vec![],
    };
    for (k, v) in &args.opts {
        match k.to_string().as_str() {
            "pooled" => d.pooled = expr_bool(v),
            "serialize" => d.serialize = expr_bool(v),
            "genio" => d.genio = expr_bool(v),
            "is_final" => d.is_final = expr_bool(v),
            "legacy" => d.legacy = expr_bool(v),
            "exclude_groups" => d.exclude_groups = expr_idents(v),
            o => return Err(format!("entity_def: unknown option {o}")),
        }
    }
    Ok(d)
}

/// Storage of a field type (`#[cell]`/`#[clone_]`/`#[ref_]` override the guess).
pub fn field_kind(ty: &syn::Type, attrs: &[syn::Attribute]) -> FieldKind {
    if attr_named(attrs, "cell").is_some() {
        return FieldKind::Copy;
    }
    if attr_named(attrs, "clone_").is_some() {
        return FieldKind::Clone;
    }
    if attr_named(attrs, "ref_").is_some() {
        return FieldKind::Ref;
    }
    guess_kind(ty)
}

fn guess_kind(ty: &syn::Type) -> FieldKind {
    match ty {
        syn::Type::Reference(_) => FieldKind::Copy,
        syn::Type::Path(p) => {
            let seg = p.path.segments.last().unwrap();
            let name = seg.ident.to_string();
            match name.as_str() {
                "f32" | "f64" | "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "usize" | "bool" => FieldKind::Copy,
                // (the modules of a building are shared handles)
                "Rc" | "Weak" | "String" | "AnyObj" | "ItemModule" | "LiquidModule" | "PowerModule" => FieldKind::Clone,
                "Option" => {
                    if let syn::PathArguments::AngleBracketed(a) = &seg.arguments
                        && let Some(syn::GenericArgument::Type(inner)) = a.args.first()
                    {
                        return match guess_kind(inner) {
                            FieldKind::Ref => FieldKind::Ref,
                            k => k,
                        };
                    }
                    FieldKind::Ref
                }
                _ => FieldKind::Ref,
            }
        }
        _ => FieldKind::Ref,
    }
}

fn is_primitive(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Path(p) if p.path.segments.len() == 1 && matches!(p.path.segments[0].ident.to_string().as_str(),
        "f32" | "f64" | "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "usize" | "bool"))
}

/// The `use` items of a file, flattened to single paths (`a::b::{C, D}` -> `a::b::C`, `a::b::D`).
fn uses_of(unit: &SourceUnit) -> Vec<String> {
    fn flatten(prefix: &str, tree: &syn::UseTree, out: &mut Vec<String>) {
        let join = |s: &str| if prefix.is_empty() { s.to_string() } else { format!("{prefix}::{s}") };
        match tree {
            syn::UseTree::Path(p) => flatten(&join(&p.ident.to_string()), &p.tree, out),
            syn::UseTree::Name(n) => out.push(join(&n.ident.to_string())),
            syn::UseTree::Rename(r) => out.push(format!("{} as {}", join(&r.ident.to_string()), r.rename)),
            syn::UseTree::Glob(_) => out.push(join("*")),
            syn::UseTree::Group(g) => {
                for t in &g.items {
                    flatten(prefix, t, out);
                }
            }
        }
    }
    let mut out = Vec::new();
    for i in &unit.file.items {
        if let syn::Item::Use(u) = i {
            flatten("", &u.tree, &mut out);
        }
    }
    out
}

/// The name a `use` path brings into scope (`a::B` -> `B`, `a::B as C` -> `C`; globs have none).
fn use_leaf(u: &str) -> Option<&str> {
    if u.ends_with('*') {
        return None;
    }
    Some(u.rsplit([' ', ':']).next().unwrap())
}

fn read_comp(item: &syn::ItemStruct, unit: &SourceUnit) -> Result<Comp, String> {
    let name = item.ident.to_string();
    let comp_attr = attr_named(&item.attrs, "component").unwrap();
    let (mut base, mut gen_interface) = (false, true);
    if let syn::Meta::List(_) = &comp_attr.meta {
        let list = comp_attr
            .parse_args_with(Punctuated::<syn::MetaNameValue, Token![,]>::parse_terminated)
            .map_err(|e| format!("{name}: component: {e}"))?;
        for nv in list {
            match nv.path.get_ident().map(|i| i.to_string()).as_deref() {
                Some("base") => base = expr_bool(&nv.value),
                Some("gen_interface") => gen_interface = expr_bool(&nv.value),
                o => return Err(format!("{name}: component: unknown option {o:?}")),
            }
        }
    }
    let implements: Vec<syn::Path> = match attr_named(&item.attrs, "implements") {
        Some(a) => a
            .parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            .map_err(|e| format!("{name}: implements: {e}"))?
            .into_iter()
            .collect(),
        None => vec![],
    };
    let def = match attr_named(&item.attrs, "entity_def") {
        Some(a) => Some(parse_def(a)?),
        None => None,
    };

    let mut fields = Vec::new();
    for f in &item.fields {
        let init = match attr_named(&f.attrs, "init") {
            Some(a) => Some(a.parse_args::<syn::Expr>().map_err(|e| format!("{name}: init: {e}")).map(|e| quote!(#e))?),
            None => None,
        };
        let sync_field = attr_named(&f.attrs, "sync_field").map(|a| a.parse_args::<syn::LitBool>().map(|b| b.value).unwrap_or(true));
        let getter = match attr_named(&f.attrs, "getter") {
            Some(a) => a.parse_args::<Ident>().map_err(|e| format!("{name}: getter: {e}"))?,
            None => f.ident.clone().unwrap(),
        };
        fields.push(FieldDef {
            getter,
            name: f.ident.clone().unwrap(),
            ty: f.ty.clone(),
            init,
            transient: attr_named(&f.attrs, "transient").is_some(),
            sync_field,
            sync_local: attr_named(&f.attrs, "sync_local").is_some(),
            read_only: attr_named(&f.attrs, "read_only").is_some(),
            import: attr_named(&f.attrs, "import").is_some(),
            kind: field_kind(&f.ty, &f.attrs),
            comp: name.clone(),
            no_sync: attr_named(&f.attrs, "no_sync").is_some(),
            no_serialize: attr_named(&f.attrs, "no_serialize").is_some(),
            sync_clamped: attr_named(&f.attrs, "sync_clamped").is_some(),
            java_name: match attr_named(&f.attrs, "java_name") {
                Some(a) => a.parse_args::<syn::LitStr>().map_err(|e| format!("{name}: java_name: {e}"))?.value(),
                None => super::entity_io::java_field_name(&f.ident.as_ref().unwrap().to_string()),
            },
        });
    }

    let mut methods = Vec::new();
    for it in &unit.file.items {
        let syn::Item::Impl(imp) = it else { continue };
        let is_self = matches!(&*imp.self_ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == name));
        if !is_self || imp.trait_.is_some() {
            continue;
        }
        for ii in &imp.items {
            let syn::ImplItem::Fn(f) = ii else { continue };
            if !matches!(f.vis, syn::Visibility::Public(_)) {
                continue;
            }
            let mut inputs = f.sig.inputs.iter();
            // static functions are not entity methods
            match inputs.next() {
                Some(syn::FnArg::Typed(pt)) if matches!(&*pt.pat, syn::Pat::Ident(i) if i.ident == "this" || i.ident == "_this") => {}
                _ => continue,
            }
            let mut params = Vec::new();
            for a in inputs {
                let syn::FnArg::Typed(pt) = a else { continue };
                let pname = match &*pt.pat {
                    syn::Pat::Ident(i) => i.ident.clone(),
                    _ => return Err(format!("{name}::{}: parameter patterns must be identifiers", f.sig.ident)),
                };
                let pname = format_ident!("{}", pname.to_string().trim_start_matches('_'));
                let pname = if pname == "self_" { format_ident!("self_") } else { pname };
                params.push((pname, (*pt.ty).clone()));
            }
            let priority = match attr_named(&f.attrs, "method_priority") {
                Some(a) => {
                    let e: syn::Expr = a.parse_args().map_err(|e| format!("{name}: method_priority: {e}"))?;
                    let s = quote!(#e).to_string().replace(' ', "");
                    s.trim_end_matches('f').parse::<f32>().map_err(|_| format!("{name}: method_priority {s}"))?
                }
                None => 0.0,
            };
            let iface = match attr_named(&f.attrs, "iface") {
                Some(a) => Some(a.parse_args::<syn::Path>().map_err(|e| format!("{name}: iface: {e}"))?),
                None => None,
            };
            methods.push(MethodDef {
                name: f.sig.ident.clone(),
                params,
                output: f.sig.output.clone(),
                replace: attr_named(&f.attrs, "replace").is_some(),
                priority,
                internal_impl: attr_named(&f.attrs, "internal_impl").is_some(),
                abstract_: attr_named(&f.attrs, "abstract_").is_some(),
                iface,
                empty: f.block.stmts.is_empty(),
                comp: name.clone(),
                comp_path: format!("{}::{}", std::iter::once("crate".to_string()).chain(unit.module.iter().cloned()).collect::<Vec<_>>().join("::"), name),
                docs: f.attrs.iter().filter(|a| a.path().is_ident("doc")).cloned().collect(),
            });
        }
    }

    Ok(Comp {
        name,
        base,
        gen_interface,
        base_component: attr_named(&item.attrs, "base_component").is_some(),
        implements,
        fields,
        methods,
        def,
        uses: uses_of(unit),
        module: std::iter::once("crate".to_string()).chain(unit.module.iter().cloned()).collect::<Vec<_>>().join("::"),
    })
}

/// `interfaceName(Stype comp)`: `HealthComp` -> `Healthc`.
pub fn interface_name(comp: &str) -> String {
    format!("{}c", comp.strip_suffix("Comp").unwrap_or(comp))
}

/// `baseName(Stype comp)`: `HealthComp` -> `Health`.
pub fn base_name(comp: &str) -> String {
    comp.strip_suffix("Comp").unwrap_or(comp).to_string()
}

fn path_name(p: &syn::Path) -> String {
    p.segments.last().unwrap().ident.to_string()
}

pub struct Model {
    pub comps: BTreeMap<String, Comp>,
    /// component -> all its dependencies (transitive, with the base components)
    pub deps: HashMap<String, Vec<String>>,
}

impl Model {
    fn interface_to_comp(&self, inter: &str) -> Option<&Comp> {
        let n = inter.strip_suffix('c')?;
        self.comps.get(&format!("{n}Comp"))
    }

    fn direct_deps(&self, comp: &Comp) -> Vec<String> {
        comp.implements.iter().filter_map(|p| self.interface_to_comp(&path_name(p)).map(|c| c.name.clone())).filter(|n| *n != comp.name).collect()
    }

    /// `getDependencies(Stype component)`
    fn compute_deps(&mut self) {
        let names: Vec<String> = self.comps.keys().cloned().collect();
        let base: Vec<String> = self.comps.values().filter(|c| c.base_component).map(|c| c.name.clone()).collect();
        fn walk(m: &Model, c: &str, out: &mut BTreeSet<String>) {
            let comp = &m.comps[c];
            for d in m.direct_deps(comp) {
                if out.insert(d.clone()) {
                    walk(m, &d, out);
                }
            }
        }
        for n in names {
            let mut out = BTreeSet::new();
            walk(self, &n, &mut out);
            if !self.comps[&n].base_component {
                out.extend(base.iter().cloned());
            }
            out.remove(&n);
            self.deps.insert(n, out.into_iter().collect());
        }
    }

    /// The external (non-component) interfaces of a component.
    fn externals(&self, comp: &Comp) -> Vec<syn::Path> {
        comp.implements.iter().filter(|p| self.interface_to_comp(&path_name(p)).is_none()).cloned().collect()
    }
}

/// Everything an entity definition needs.
pub struct EntityDefinition {
    pub name: String,
    /// the names used by the id mapping (`nameMap`)
    pub extra_names: Vec<String>,
    pub naming: String,
    pub comps: Vec<String>,
    pub groups: Vec<usize>,
    pub attr: DefAttr,
    pub class_id: i32,
}

pub struct EntityProcess;

impl BaseProcessor for EntityProcess {
    fn process(&mut self, env: &ProcessingEnv) -> Result<(), String> {
        let mut model = Model { comps: BTreeMap::new(), deps: HashMap::new() };
        for t in env.types("component") {
            match read_comp(t.e, t.unit) {
                Ok(c) => {
                    model.comps.insert(c.name.clone(), c);
                }
                Err(e) => env.err(e),
            }
        }
        if model.comps.is_empty() {
            return Ok(());
        }
        model.compute_deps();

        // imports of the generated modules: those of the components
        let mut uses: BTreeSet<String> = BTreeSet::new();
        let mut leaves: HashMap<String, String> = HashMap::new();
        for c in model.comps.values() {
            for u in &c.uses {
                if u.starts_with("mindustry_attrs") || u.starts_with("crate::gen_") || u.starts_with("self::") || u.starts_with("super::") {
                    continue;
                }
                if let Some(leaf) = use_leaf(u) {
                    match leaves.get(leaf) {
                        Some(prev) if prev != u => {
                            env.err(format!("{}: `use {u}` conflicts with `use {prev}` of another component", c.name));
                            continue;
                        }
                        _ => {
                            leaves.insert(leaf.to_string(), u.clone());
                        }
                    }
                }
                uses.insert(u.clone());
            }
        }
        // public items of the component modules (types used in method signatures)
        for c in model.comps.values() {
            uses.insert(format!("{}::*", c.module));
        }
        let uses_ts: TokenStream = uses.iter().map(|u| format!("#[allow(unused_imports)] use {u};")).collect::<String>().parse().unwrap();

        // the trait (interface) of each component, with the methods it declares itself
        let declared = declared_methods(&model);
        for c in model.comps.values() {
            env.write(&interface_name(&c.name), gen_interface(&model, c, &declared, &uses_ts))?;
        }

        // groups (PORT-INCOMPLETE: those whose component is not ported yet are left out)
        let groups: Vec<GroupDef> = read_groups(env)?
            .into_iter()
            .filter(|g| g.types.iter().all(|t| model.interface_to_comp(t).is_some()))
            .map(|mut g| {
                g.exclude.retain(|t| model.interface_to_comp(t).is_some());
                g
            })
            .collect();

        // definitions
        let mut defs: Vec<EntityDefinition> = Vec::new();
        let mut used: HashMap<String, usize> = HashMap::new();
        let mut def_sources: Vec<(String, DefAttr, bool)> = Vec::new();
        let mut java_names: HashMap<String, String> = HashMap::new();
        for c in model.comps.values() {
            if let Some(d) = &c.def {
                def_sources.push((c.name.clone(), d.clone(), true));
                java_names.insert(c.name.clone(), java_full_name(&c.module, &c.name));
            }
        }
        for f in env.fields("entity_def") {
            match attr_named(&f.e.attrs, "entity_def").map(parse_def) {
                Some(Ok(d)) => def_sources.push((f.e.ident.as_ref().unwrap().to_string(), d, false)),
                Some(Err(e)) => env.err(e),
                None => {}
            }
        }
        for (naming, attr, is_type) in def_sources {
            let mut comps: BTreeSet<String> = BTreeSet::new();
            for i in &attr.interfaces {
                match model.interface_to_comp(i) {
                    Some(c) => {
                        comps.insert(c.name.clone());
                        comps.extend(model.deps[&c.name].iter().cloned());
                    }
                    None => env.err(format!("Type '{i}' is not a component interface!")),
                }
            }
            let comps: Vec<String> = comps.into_iter().collect();
            let bases: Vec<&String> = comps.iter().filter(|c| model.comps[*c].base).collect();
            if bases.len() > 2 {
                env.err(format!("No entity may have more than 2 base classes. Base classes: {bases:?}"));
            }
            let base_class = bases.first().map(|b| base_name(b));
            let type_is_base = is_type && model.comps.get(&naming).is_some_and(|c| c.base);
            let mut name = if is_type {
                naming.replace("Def", "").replace("Comp", "")
            } else {
                let mut cs: Vec<String> = attr.interfaces.iter().filter_map(|i| model.interface_to_comp(i)).map(|c| c.name.clone()).collect();
                cs.sort();
                cs.iter().map(|c| c.replace("Comp", "")).collect::<String>()
            };
            if !type_is_base && base_class.as_deref() == Some(name.as_str()) {
                name += "Entity";
            }
            if attr.legacy {
                // a legacy class (read with the revisions of the old name `naming`, written under the old class id) of the definition
                // `name`: Java subclasses it, here it is a definition of its own with the same components
                let mut cap = naming.chars();
                name += "Legacy";
                if let Some(c) = cap.next() {
                    name.extend(c.to_uppercase());
                    name.push_str(cap.as_str());
                }
            }
            if let Some(&i) = used.get(&name) {
                defs[i].extra_names.push(naming.clone());
                continue;
            }
            let group_ids: Vec<usize> = groups
                .iter()
                .enumerate()
                .filter(|(_, g)| {
                    let gc: Vec<String> = g.types.iter().filter_map(|t| model.interface_to_comp(t)).map(|c| c.name.clone()).collect();
                    let ex: Vec<String> = g.exclude.iter().filter_map(|t| model.interface_to_comp(t)).map(|c| c.name.clone()).collect();
                    !gc.is_empty() && !attr.exclude_groups.contains(&g.name) && gc.iter().all(|c| comps.contains(c)) && !ex.iter().any(|c| comps.contains(c))
                })
                .map(|(i, _)| i)
                .collect();
            used.insert(name.clone(), defs.len());
            let mut extra_names = vec![name.clone()];
            if !is_type {
                extra_names.push(naming.clone());
            }
            defs.push(EntityDefinition { name, extra_names, naming, comps, groups: group_ids, attr, class_id: -1 });
        }

        // ids: classids.properties (read only: it is a resource of the Java sources)
        let ids = read_class_ids(env);
        let mut max_id = ids.values().copied().max().map_or(0, |m| m + 1);
        defs.sort_by(|a, b| a.naming.cmp(&b.naming));
        for d in &mut defs {
            let full = java_names.get(&d.naming).cloned().unwrap_or_else(|| d.naming.clone());
            d.class_id = match ids.get(&full) {
                Some(&i) => i,
                None => {
                    let i = max_id;
                    max_id += 1;
                    i
                }
            };
        }

        for d in &defs {
            if d.attr.is_final {
                env.write(&d.name, gen_entity(&model, d, &groups, &declared, &uses_ts, &env.root_directory)?)?;
            } else {
                env.write(&d.name, gen_entity_open(&model, d, &groups, &declared, &uses_ts)?)?;
            }
        }
        env.write("Groups", gen_groups(&model, &groups, &uses_ts))?;
        env.write("EntityMapping", gen_mapping(&defs, &uses_ts))?;
        Ok(())
    }
}

/// The Java name of a type (`naming.fullName()`) from its Rust module: `crate::entities::comp::decal_comp` +
/// `DecalComp` -> `mindustry.entities.comp.DecalComp`; a type in a file of another name is a nested class
/// (`crate::type_::weather_class` + `WeatherStateComp` -> `mindustry.type.Weather.WeatherStateComp`).
fn java_full_name(module: &str, name: &str) -> String {
    let segs: Vec<&str> = module.split("::").skip(1).collect();
    let (file, pkg) = segs.split_last().unwrap();
    // `graphics_class.rs`: a file named like a package of the same name
    let file = &file.strip_suffix("_class").unwrap_or(file);
    let mut out = String::from("mindustry");
    for p in pkg {
        out.push('.');
        out.push_str(p.strip_suffix('_').unwrap_or(p));
    }
    if *file != snake_name(name) {
        out.push('.');
        out.push_str(&file.split('_').map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
        }).collect::<String>());
    }
    out.push('.');
    out.push_str(name);
    out
}

fn read_class_ids(env: &ProcessingEnv) -> BTreeMap<String, i32> {
    let path = env.root_directory.join("annotations/classids.properties");
    let mut out = BTreeMap::new();
    if let Ok(text) = std::fs::read_to_string(path) {
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some((k, v)) = line.split_once('=')
                && let Ok(v) = v.trim().parse()
            {
                out.insert(k.trim().to_string(), v);
            }
        }
    }
    out
}

fn read_groups(env: &ProcessingEnv) -> Result<Vec<GroupDef>, String> {
    let mut out = Vec::new();
    for f in env.fields("group_def") {
        let attr = attr_named(&f.e.attrs, "group_def").unwrap();
        let args: DefArgs = attr.parse_args().map_err(|e| format!("group_def: {e}"))?;
        let mut g = GroupDef {
            name: f.e.ident.as_ref().unwrap().to_string(),
            types: args.types.iter().map(|i| i.to_string()).collect(),
            exclude: vec![],
            spatial: false,
            mapping: false,
            collide: false,
            update: false,
        };
        for (k, v) in &args.opts {
            match k.to_string().as_str() {
                "exclude" => g.exclude = expr_idents(v),
                "spatial" => g.spatial = expr_bool(v),
                "mapping" => g.mapping = expr_bool(v),
                "collide" => g.collide = expr_bool(v),
                "update" => g.update = expr_bool(v),
                o => return Err(format!("group_def: unknown option {o}")),
            }
        }
        out.push(g);
    }
    Ok(out)
}

/// For each component: the method names its trait declares (not declared by one of its supertraits).
fn declared_methods(model: &Model) -> HashMap<String, BTreeSet<String>> {
    let mut out: HashMap<String, BTreeSet<String>> = HashMap::new();
    // components in dependency order (fewest dependencies first): a supertrait is processed before its subtraits
    let mut order: Vec<&String> = model.comps.keys().collect();
    order.sort_by_key(|c| (model.deps[*c].len(), (*c).clone()));
    for c in order {
        let comp = &model.comps[c];
        let inherited: BTreeSet<String> = model.deps[c].iter().flat_map(|d| out.get(d).cloned().unwrap_or_default()).collect();
        let mut own = BTreeSet::new();
        for f in comp.fields.iter().filter(|f| !f.import) {
            for n in [f.getter.to_string(), format!("set_{}", f.name)] {
                if !inherited.contains(&n) {
                    own.insert(n);
                }
            }
        }
        for m in &comp.methods {
            if m.iface.is_none() && !inherited.contains(&m.name.to_string()) {
                own.insert(m.name.to_string());
            }
        }
        out.insert(c.clone(), own);
    }
    out
}

fn getter_ret(f: &FieldDef) -> TokenStream {
    let ty = &f.ty;
    match f.kind {
        FieldKind::Copy | FieldKind::Clone => quote!(#ty),
        FieldKind::Ref => {
            let guard = ref_guard(ty);
            quote!(arc_core::rt::field_ref::#guard<'_, #ty>)
        }
    }
}

/// The guard of a field changed in place: a copy for the small values, a borrow taken when it is needed for the others (`arc_core::rt::field_ref`).
fn ref_guard(ty: &syn::Type) -> Ident {
    let small = matches!(ty, syn::Type::Path(p) if matches!(p.path.segments.last().unwrap().ident.to_string().as_str(), "Vec2" | "Color" | "ItemStack"));
    if small { format_ident!("CopyRef") } else { format_ident!("FieldRef") }
}

/// The expression that opens the guard of the field `place`.
fn open_guard(ty: &syn::Type, place: TokenStream) -> TokenStream {
    let guard = ref_guard(ty);
    quote!(arc_core::rt::field_ref::#guard::new(&#place))
}

/// The trait of a component: `Xc`.
fn gen_interface(model: &Model, c: &Comp, declared: &HashMap<String, BTreeSet<String>>, uses: &TokenStream) -> TokenStream {
    let name = format_ident!("{}", interface_name(&c.name));
    let mut supers: Vec<TokenStream> = model.deps[&c.name].iter().map(|d| {
        let i = format_ident!("{}", interface_name(d));
        quote!(#i)
    }).collect();
    for e in model.externals(c) {
        supers.push(quote!(#e));
    }
    if supers.is_empty() {
        supers.push(quote!('static));
    }
    let own = &declared[&c.name];
    let mut items = Vec::new();
    // a non-final definition (Building): its trait is the Java class type, with every method
    let open = c.def.as_ref().is_some_and(|d| !d.is_final);
    if open {
        let base = format_ident!("{}", base_name(&c.name));
        items.push(quote!(
            /// The fields of the generated base class (the Java `Building` part of the object).
            fn base_entity(&self) -> &crate::gen_::#base;
            /// The part of the object of the class with this id (for `find_class`).
            fn find_any(&self, id: std::any::TypeId) -> Option<&dyn std::any::Any>;
        ));
    }
    if c.gen_interface || c.base_component || open {
        // accessors
        let method_names: BTreeSet<String> = c.methods.iter().map(|m| m.name.to_string()).collect();
        for f in c.fields.iter().filter(|f| !f.import) {
            let fname = &f.getter;
            let setter = format_ident!("set_{}", f.name);
            let ty = &f.ty;
            if own.contains(&fname.to_string()) && !method_names.contains(&fname.to_string()) {
                let ret = getter_ret(f);
                items.push(quote!(fn #fname(&self) -> #ret;));
            }
            if own.contains(&setter.to_string()) && !method_names.contains(&setter.to_string()) {
                items.push(quote!(fn #setter(&self, value: #ty);));
            }
        }
        let mut seen = BTreeSet::new();
        for m in &c.methods {
            if m.iface.is_some() || !own.contains(&m.name.to_string()) || !seen.insert(m.name.to_string()) {
                continue;
            }
            // declared by the base component (Entityc)
            if m.name == "java_to_string" && !c.base_component {
                continue;
            }
            let mname = &m.name;
            let docs = &m.docs;
            let params = m.params.iter().map(|(n, t)| quote!(#n: #t));
            let out = &m.output;
            items.push(quote!(#(#docs)* fn #mname(&self, #(#params),*) #out;));
        }
    }
    if c.base_component {
        // instanceof, self()
        for other in model.comps.values() {
            let i = format_ident!("{}", interface_name(&other.name));
            let as_ = format_ident!("as_{}", snake_name(&interface_name(&other.name)));
            let rc = format_ident!("rc_{}", snake_name(&interface_name(&other.name)));
            items.push(quote!(
                /// `instanceof`
                fn #as_(&self) -> Option<&dyn #i> { None }
                /// `self()` as this interface
                fn #rc(&self) -> Option<std::rc::Rc<dyn #i>> { None }
            ));
        }
        items.push(quote!(fn as_any(&self) -> &dyn std::any::Any;));
        items.push(quote!(
            /// `toString()`
            fn java_to_string(&self) -> String;
        ));
        // group indices (`IndexableEntity__x`)
        items.push(quote!(
            /// `setIndex__<group>(int index)`
            fn set_group_index(&self, _group: &str, _index: i32) {}
        ));
    }
    let doc = format!("Interface for {{@link {}}}", c.name);
    quote!(
        #uses
        use crate::gen_::*;
        #[doc = #doc]
        pub trait #name: #(#supers)+* {
            #(#items)*
        }
    )
}

fn method_call(m: &MethodDef, this: &TokenStream) -> TokenStream {
    let comp: syn::Path = syn::parse_str(&m.comp_path).unwrap();
    let name = &m.name;
    let args = m.params.iter().map(|(n, _)| quote!(#n));
    quote!(#comp::#name(#this, #(#args),*))
}

fn comp_module(comp: &str) -> Ident {
    format_ident!("{}", snake_name(comp))
}

/// Merges the methods of the components of an entity: for each method, the first definition (signature) and the
/// body calling the components in the Java order. `this` = receiver expression, `base` = the expression reaching the
/// entity's own fields.
fn merge_methods<'a>(
    model: &Model,
    d: &EntityDefinition,
    groups: &[GroupDef],
    methods: &mut BTreeMap<String, Vec<&'a MethodDef>>,
    this: &TokenStream,
    base: &TokenStream,
    io: &dyn Fn(&MethodDef) -> Result<Vec<TokenStream>, String>,
) -> Result<Vec<(&'a MethodDef, Vec<TokenStream>)>, String> {
    let name = format_ident!("{}", d.name);
    let mut out = Vec::new();
    for (mname, list) in methods.iter_mut() {
        // signature check
        let sig = list[0].signature();
        if let Some(m) = list.iter().find(|m| m.signature() != sig) {
            return Err(format!("{}: method {} has different signatures in {} and {}: {} / {}", d.name, mname, list[0].comp, m.comp, sig, m.signature()));
        }
        // there are multiple @Replace implementations, or multiple non-void implementations.
        let non_void_impls = list.iter().filter(|m| !m.abstract_ && !m.is_void()).count();
        if list.len() > 1 && (list.iter().any(|m| m.replace) || non_void_impls > 1) {
            list.retain(|m| !m.abstract_);
            let key = |m: &MethodDef| (m.priority, m.replace, model.deps[&m.comp].len());
            let best = list.iter().copied().max_by(|a, b| key(a).partial_cmp(&key(b)).unwrap()).unwrap();
            if list.iter().any(|m| !std::ptr::eq(*m, best) && key(m) == key(best)) {
                return Err(format!(
                    "Type {} has multiple components implementing method {} in an ambiguous way. Use MethodPriority to designate which one should be used. Implementations: {:?}",
                    d.name,
                    mname,
                    list.iter().map(|m| m.comp.clone()).collect::<Vec<_>>()
                ));
            }
            *list = vec![best];
        }
        list.sort_by(|a, b| a.priority.partial_cmp(&b.priority).unwrap().then_with(|| a.comp.cmp(&b.comp)));
        let first = list[0];
        if first.internal_impl {
            continue;
        }
        if first.abstract_ && list.len() == 1 {
            return Err(format!("{}#{} is an abstract method and must be implemented in some component ({})", first.comp, first.name, d.name));
        }
        let mut body: Vec<TokenStream> = Vec::new();
        // SPECIAL CASE: inject group add/remove code
        if mname == "add" || mname == "remove" {
            let is_add = mname == "add";
            body.push(quote!(if #base.added.get() == #is_add { return; }));
            for &g in &d.groups {
                let gname = format_ident!("{}", groups[g].name);
                let idx = format_ident!("index__{}", groups[g].name);
                let rc = format_ident!("rc_{}", snake_name(&groups[g].types[0]));
                if is_add {
                    body.push(quote!(#base.#idx.set(Groups::#gname().add_index(#this.#rc().unwrap()));));
                } else {
                    body.push(quote!(Groups::#gname().remove_index(&#this.#rc().unwrap(), #base.#idx.get()); #base.#idx.set(-1);));
                }
            }
        }
        // SPECIAL CASE: I/O code (EntityIO)
        body.extend(io(first)?);
        let write_block = first.is_void() && list.len() > 1;
        let callable: Vec<&&MethodDef> = list.iter().filter(|m| !m.abstract_ && !(m.empty && first.is_void())).collect();
        if first.is_void() || write_block {
            for m in &callable {
                let call = method_call(m, this);
                body.push(quote!(#call;));
            }
        } else {
            let m = list.iter().find(|m| !m.abstract_).unwrap();
            let call = method_call(m, this);
            body.push(quote!(#call));
        }
        // add free code to remove methods - always at the end
        if mname == "remove" && d.attr.pooled {
            body.push(quote!({ let this = #base.self_ref.upgrade().unwrap(); Groups::queue_free(Box::new(move || #name::free(this))); }));
        }
        out.push((first, body));
    }
    Ok(out)
}

/// Whether an interface of a component is foreign (defined outside this crate: the orphan rule forbids blanket
/// implementations of it).
fn is_foreign(model: &Model, p: &syn::Path) -> bool {
    let first = p.segments.first().unwrap().ident.to_string();
    if p.segments.len() > 1 {
        return first != "crate";
    }
    // a short name: resolved through the `use` of a component
    let leaf = path_name(p);
    for c in model.comps.values() {
        for u in &c.uses {
            if use_leaf(u) == Some(leaf.as_str()) {
                return !u.starts_with("crate::");
            }
        }
    }
    false
}

/// A non-final entity definition (`isFinal = false`: Building), subclassed by the blocks. Port design: the generated
/// struct `X` is the base part of every object; a subclass embeds its parent's struct. The methods are virtual
/// through a class table `XVt` of `fn(&dyn Xc, ...)`, whose defaults are the merged component bodies (`X::m`, the
/// Java `super.m()`); a subclass writes `const VT: XVt = XVt { m: Self::m, ..Parent::VT }` and `impl_x!(Type,
/// parent_field, Type::VT)`. Every component trait is implemented for all `T: XClass` by forwarding to the table or
/// to the fields; foreign traits (orphan rule) are implemented per class by the `impl_x!` macro.
fn gen_entity_open(model: &Model, d: &EntityDefinition, groups: &[GroupDef], declared: &HashMap<String, BTreeSet<String>>, uses: &TokenStream) -> Result<TokenStream, String> {
    let name = format_ident!("{}", d.name);
    let main = format_ident!("{}", d.attr.interfaces[0]);
    let vt = format_ident!("{}Vt", d.name);
    let class = format_ident!("{}Class", d.name);
    let macro_name = format_ident!("impl_{}", snake_name(&d.name));
    let module_i = format_ident!("{}", snake_name(&d.name));
    let comps: Vec<&Comp> = d.comps.iter().map(|c| &model.comps[c]).collect();

    // fields
    let mut fields: Vec<&FieldDef> = Vec::new();
    let mut used = BTreeSet::new();
    for c in &comps {
        for f in c.fields.iter().filter(|f| !f.import) {
            if !used.insert(f.name.to_string()) {
                return Err(format!("Field '{}' of component '{}' redefines a field in entity '{}'", f.name, c.name, d.name));
            }
            fields.push(f);
        }
    }
    let field_decls = fields.iter().map(|f| {
        let n = &f.name;
        let ty = &f.ty;
        match f.kind {
            FieldKind::Copy => quote!(pub #n: std::cell::Cell<#ty>),
            _ => quote!(pub #n: std::cell::RefCell<#ty>),
        }
    });
    let field_inits = fields.iter().map(|f| {
        let n = &f.name;
        let v = match &f.init {
            Some(e) => quote!(#e),
            None => quote!(Default::default()),
        };
        match f.kind {
            FieldKind::Copy => quote!(#n: std::cell::Cell::new(#v)),
            _ => quote!(#n: std::cell::RefCell::new(#v)),
        }
    });
    let group_fields: Vec<Ident> = d.groups.iter().map(|&g| format_ident!("index__{}", groups[g].name)).collect();

    let mut methods: BTreeMap<String, Vec<&MethodDef>> = BTreeMap::new();
    for c in &comps {
        for m in &c.methods {
            methods.entry(m.name.to_string()).or_default().push(m);
        }
    }
    // a method may be declared by several traits that do not extend each other (`draw` of Drawc and Statusc): it is
    // implemented in each of them with the same merged body
    let mut owner: HashMap<String, Vec<String>> = HashMap::new();
    for c in &comps {
        for n in &declared[&c.name] {
            owner.entry(n.clone()).or_default().push(interface_name(&c.name));
        }
    }
    let has_to_string = methods.contains_key("java_to_string");

    let mut base_fns = Vec::new();
    let mut vt_fields = Vec::new();
    let mut vt_inits = Vec::new();
    // blanket impls of local traits, per-class impls of foreign traits
    let mut impls: BTreeMap<String, Vec<TokenStream>> = BTreeMap::new();
    let mut foreign: BTreeMap<String, (syn::Path, Vec<TokenStream>)> = BTreeMap::new();
    let mut local_ext: BTreeMap<String, (syn::Path, Vec<TokenStream>)> = BTreeMap::new();
    for (first, body) in merge_methods(model, d, groups, &mut methods, &quote!(this), &quote!(this.base_entity()), &|_| Ok(Vec::new()))? {
        let mname = first.name.to_string();
        let fname = &first.name;
        let params: Vec<TokenStream> = first.params.iter().map(|(n, t)| quote!(#n: #t)).collect();
        let tys = first.params.iter().map(|(_, t)| quote!(#t));
        let args: Vec<&Ident> = first.params.iter().map(|(n, _)| n).collect();
        let out = &first.output;
        let docs = &first.docs;
        base_fns.push(quote!(
            #(#docs)*
            #[allow(unused_variables)]
            pub fn #fname(this: &dyn #main, #(#params),*) #out { #(#body)* }
        ));
        vt_fields.push(quote!(pub #fname: fn(&dyn #main, #(#tys),*) #out));
        vt_inits.push(quote!(#fname: #name::#fname));
        let f = quote!(fn #fname(&self, #(#params),*) #out { (T::VT.#fname)(self, #(#args),*) });
        let ff = quote!(fn #fname(&self, #(#params),*) #out { (<$t as $crate::gen_::#module_i::#class>::VT.#fname)(self, #(#args),*) });
        match &first.iface {
            Some(p) if is_foreign(model, p) => foreign.entry(path_name(p)).or_insert_with(|| (p.clone(), Vec::new())).1.push(ff),
            Some(p) => local_ext.entry(path_name(p)).or_insert_with(|| (p.clone(), Vec::new())).1.push(f),
            None => {
                let ts = if mname == "java_to_string" {
                    vec!["Entityc".to_string()]
                } else {
                    owner.get(mname.as_str()).cloned().ok_or_else(|| format!("{}: no interface declares {}", d.name, mname))?
                };
                for t in ts {
                    impls.entry(t).or_default().push(f.clone());
                }
            }
        }
    }

    // accessors
    for c in &comps {
        let t = interface_name(&c.name);
        for f in c.fields.iter().filter(|f| !f.import) {
            let n = &f.name;
            let g = &f.getter;
            let setter = format_ident!("set_{}", f.name);
            let ty = &f.ty;
            if declared[&c.name].contains(&g.to_string()) && !methods.contains_key(&g.to_string()) {
                let ret = getter_ret(f);
                let get = match f.kind {
                    FieldKind::Copy => quote!(self.base_entity().#n.get()),
                    FieldKind::Clone => quote!(self.base_entity().#n.borrow().clone()),
                    FieldKind::Ref => open_guard(ty, quote!(self.base_entity().#n)),
                };
                impls.entry(t.clone()).or_default().push(quote!(fn #g(&self) -> #ret { #get }));
            }
            if declared[&c.name].contains(&setter.to_string()) && !methods.contains_key(&setter.to_string()) {
                let set = match f.kind {
                    FieldKind::Copy => quote!(self.base_entity().#n.set(value)),
                    _ => quote!(*self.base_entity().#n.borrow_mut() = value),
                };
                impls.entry(t.clone()).or_default().push(quote!(fn #setter(&self, value: #ty) { #set; }));
            }
        }
    }

    let main_s = d.attr.interfaces[0].clone();
    impls.entry(main_s).or_default().push(quote!(
        fn base_entity(&self) -> &#name { #class::class_base(self) }
        fn find_any(&self, id: std::any::TypeId) -> Option<&dyn std::any::Any> { #class::class_find(self, id) }
    ));
    let class_id = d.class_id;
    let serialize = d.attr.serialize;
    let entityc = impls.entry("Entityc".to_string()).or_default();
    entityc.push(quote!(fn class_id(&self) -> i32 { #class_id }));
    entityc.push(quote!(fn serialize(&self) -> bool { #serialize }));
    entityc.push(quote!(fn as_any(&self) -> &dyn std::any::Any { self }));
    if !has_to_string {
        let prefix = format!("{}#", d.name);
        entityc.push(quote!(fn java_to_string(&self) -> String { format!("{}{}", #prefix, self.base_entity().id.get()) }));
    }
    for c in &comps {
        let i = format_ident!("{}", interface_name(&c.name));
        let as_ = format_ident!("as_{}", snake_name(&interface_name(&c.name)));
        let rc = format_ident!("rc_{}", snake_name(&interface_name(&c.name)));
        entityc.push(quote!(
            fn #as_(&self) -> Option<&dyn #i> { Some(self) }
            fn #rc(&self) -> Option<std::rc::Rc<dyn #i>> { self.base_entity().self_ref.borrow().upgrade().map(|r| r as std::rc::Rc<dyn #i>) }
        ));
    }
    if !d.groups.is_empty() {
        let arms = d.groups.iter().map(|&g| {
            let gname = &groups[g].name;
            let idx = format_ident!("index__{}", groups[g].name);
            quote!(#gname => self.base_entity().#idx.set(index),)
        });
        entityc.push(quote!(fn set_group_index(&self, group: &str, index: i32) { match group { #(#arms)* _ => {} } }));
    }
    let blanket = impls.iter().map(|(t, fs)| {
        let t = format_ident!("{}", t);
        quote!(#[allow(unused_variables)] impl<T: #class> #t for T { #(#fs)* })
    });
    let empty_impls = comps.iter().filter(|c| !impls.contains_key(&interface_name(&c.name))).map(|c| {
        let t = format_ident!("{}", interface_name(&c.name));
        quote!(impl<T: #class> #t for T {})
    });
    for c in &comps {
        for p in model.externals(c) {
            if !is_foreign(model, &p) && !local_ext.contains_key(&path_name(&p)) {
                local_ext.insert(path_name(&p), (p.clone(), Vec::new()));
            }
        }
    }
    let local_ext = local_ext.values().map(|(p, fs)| quote!(#[allow(unused_variables)] impl<T: #class> #p for T { #(#fs)* }));
    // foreign traits: supertraits of the class trait, implemented by the macro
    let foreign_paths: Vec<&syn::Path> = foreign.values().map(|(p, _)| p).collect();
    let mut foreign_all: Vec<syn::Path> = Vec::new();
    for c in &comps {
        for p in model.externals(c) {
            if is_foreign(model, &p) && !foreign_all.iter().any(|q| path_name(q) == path_name(&p)) {
                foreign_all.push(p);
            }
        }
    }
    let _ = foreign_paths;
    // full paths for the macro (used outside of this module)
    let full = |p: &syn::Path| -> TokenStream {
        if p.segments.len() > 1 {
            return quote!(#p);
        }
        let leaf = path_name(p);
        for c in model.comps.values() {
            for u in &c.uses {
                if use_leaf(u) == Some(leaf.as_str()) {
                    let tp: syn::Path = syn::parse_str(u).unwrap();
                    return quote!(#tp);
                }
            }
        }
        quote!(#p)
    };
    let foreign_supers = foreign_all.iter().map(|p| full(p));
    let foreign_impls = foreign_all.iter().map(|p| {
        let fp = full(p);
        let fs = foreign.get(&path_name(p)).map(|(_, f)| f.clone()).unwrap_or_default();
        quote!(#[allow(unused_variables)] impl #fp for $t { #(#fs)* })
    });
    let class_doc = format!("A Java class of the `{}` hierarchy: the generated part and the class table.", d.name);
    let main_doc = format!("`(T)`: the part of class `T` of this object (Java cast to a subclass of `{}`).", d.name);

    quote!(
        #uses
        use crate::gen_::*;

        pub struct #name {
            pub self_ref: std::cell::RefCell<std::rc::Weak<dyn #main>>,
            #(#field_decls,)*
            #(pub #group_fields: std::cell::Cell<i32>,)*
        }

        /// The class table: the virtual methods.
        #[derive(Clone, Copy)]
        pub struct #vt {
            #(#vt_fields,)*
        }

        #[doc = #class_doc]
        pub trait #class: #(#foreign_supers +)* 'static {
            const VT: &'static #vt;
            fn class_base(&self) -> &#name;
            fn class_find(&self, id: std::any::TypeId) -> Option<&dyn std::any::Any>;
        }

        impl #name {
            pub const VT: #vt = #vt { #(#vt_inits,)* };

            /// The fields, with their initial values (the object's self reference is set by `new_rc`).
            pub fn new_part() -> #name {
                #name {
                    self_ref: std::cell::RefCell::new(std::rc::Weak::<#name>::new()),
                    #(#field_inits,)*
                    #(#group_fields: std::cell::Cell::new(-1),)*
                }
            }

            /// Creates the shared object of a class and stores its self reference.
            pub fn new_rc<T: #class>(part: T) -> std::rc::Rc<T> {
                std::rc::Rc::new_cyclic(|w: &std::rc::Weak<T>| {
                    *part.class_base().self_ref.borrow_mut() = w.clone() as std::rc::Weak<dyn #main>;
                    part
                })
            }

            /// `create()` (the static factory of the generated class; `create` is the component method)
            pub fn create_new() -> std::rc::Rc<#name> {
                Self::new_rc(Self::new_part())
            }

            #(#base_fns)*
        }

        impl dyn #main {
            #[doc = #main_doc]
            pub fn find_class<C: 'static>(&self) -> Option<&C> {
                self.find_any(std::any::TypeId::of::<C>()).and_then(|a| a.downcast_ref::<C>())
            }
        }

        impl #class for #name {
            const VT: &'static #vt = &#name::VT;
            fn class_base(&self) -> &#name {
                self
            }
            fn class_find(&self, id: std::any::TypeId) -> Option<&dyn std::any::Any> {
                if id == std::any::TypeId::of::<#name>() { Some(self) } else { None }
            }
        }
        #macro_name!(#name);

        #(#blanket)*
        #(#empty_impls)*
        #(#local_ext)*
    )
    .to_string()
    .parse::<TokenStream>()
    .map(|ts| {
        // the macro (its `$t` cannot be written with quote!)
        let module = snake_name(&d.name);
        let mac = format!(
            "/// Implements the class trait (`{class}`) of a subclass: `{m}!(Type, parent_field, Type::VT)` (the \
             /// foreign traits alone: `{m}!(Type)`).\nmacro_rules! {m} {{\n\
             ($t:ty, $parent:ident, $vt:expr) => {{\n\
             impl $crate::gen_::{module}::{class} for $t {{\n\
             const VT: &'static $crate::gen_::{module}::{vt} = &$vt;\n\
             fn class_base(&self) -> &$crate::gen_::{module}::{name} {{ $crate::gen_::{module}::{class}::class_base(&self.$parent) }}\n\
             fn class_find(&self, id: std::any::TypeId) -> Option<&dyn std::any::Any> {{\n\
             if id == std::any::TypeId::of::<$t>() {{ Some(self) }} else {{ $crate::gen_::{module}::{class}::class_find(&self.$parent, id) }}\n\
             }}\n}}\n\
             $crate::gen_::{module}::{m}!($t);\n\
             }};\n\
             ($t:ty) => {{\nconst _: () = {{\n#[allow(unused_imports)]\nuse $crate::gen_::{module}::__imports::*;\n{fi}\n}};\n}};\n}}\n#[allow(unused_imports)]\npub(crate) use {m};\n/// The imports of the components, for the macro's foreign impls.\npub mod __imports {{\n{imports}\n}}\n",
            class = class,
            m = macro_name,
            vt = vt,
            name = name,
            module = module,
            fi = foreign_impls.map(|t| t.to_string()).collect::<Vec<_>>().join("\n"),
            imports = uses.to_string().replace("use ", "pub use ") + " pub use crate::gen_::*;",
        );
        let mut out: TokenStream = mac.parse().unwrap();
        out.extend(ts);
        out
    })
    .map_err(|e| e.to_string())
}

/// An entity definition: struct, constructor, trait impls.
fn gen_entity(model: &Model, d: &EntityDefinition, groups: &[GroupDef], declared: &HashMap<String, BTreeSet<String>>, uses: &TokenStream, root: &std::path::Path) -> Result<TokenStream, String> {
    let name = format_ident!("{}", d.name);
    let comps: Vec<&Comp> = d.comps.iter().map(|c| &model.comps[c]).collect();

    // fields
    let mut fields: Vec<&FieldDef> = Vec::new();
    let mut used = BTreeSet::new();
    for c in &comps {
        for f in c.fields.iter().filter(|f| !f.import) {
            if !used.insert(f.name.to_string()) {
                return Err(format!("Field '{}' of component '{}' redefines a field in entity '{}'", f.name, c.name, d.name));
            }
            fields.push(f);
        }
    }
    let field_decls = fields.iter().map(|f| {
        let n = &f.name;
        let ty = &f.ty;
        match f.kind {
            FieldKind::Copy => quote!(pub(crate) #n: std::cell::Cell<#ty>),
            _ => quote!(pub(crate) #n: std::cell::RefCell<#ty>),
        }
    });
    let field_value = |f: &FieldDef| -> TokenStream {
        match &f.init {
            Some(e) => quote!(#e),
            None => quote!(Default::default()),
        }
    };
    // Java evaluates the field initializers in the order of the generated class (sorted by name): initializers with
    // side effects (`Mathf.random`) must keep that order, so they are evaluated first, in that order.
    let field_lets = {
        let mut sorted: Vec<&FieldDef> = fields.to_vec();
        sorted.sort_by_key(|f| f.name.to_string());
        sorted
            .into_iter()
            .map(|f| {
                let n = format_ident!("init_{}", f.name);
                let v = field_value(f);
                match f.kind {
                    FieldKind::Copy => quote!(let #n = std::cell::Cell::new(#v);),
                    _ => quote!(let #n = std::cell::RefCell::new(#v);),
                }
            })
            .collect::<Vec<_>>()
    };
    let field_inits = fields.iter().map(|f| {
        let n = &f.name;
        let v = format_ident!("init_{}", f.name);
        quote!(#n: #v)
    });
    let group_fields: Vec<Ident> = d.groups.iter().map(|&g| format_ident!("index__{}", groups[g].name)).collect();

    // methods of all components by name
    let mut methods: BTreeMap<String, Vec<&MethodDef>> = BTreeMap::new();
    for c in &comps {
        for m in &c.methods {
            methods.entry(m.name.to_string()).or_default().push(m);
        }
    }

    // which trait (or external interface) each method belongs to
    // a method may be declared by several traits that do not extend each other (`draw` of Drawc and Statusc): it is
    // implemented in each of them with the same merged body
    let mut owner: HashMap<String, Vec<String>> = HashMap::new();
    for c in &comps {
        for n in &declared[&c.name] {
            owner.entry(n.clone()).or_default().push(interface_name(&c.name));
        }
    }

    let mut impls: BTreeMap<String, Vec<TokenStream>> = BTreeMap::new();
    let mut ext_impls: BTreeMap<String, (syn::Path, Vec<TokenStream>)> = BTreeMap::new();
    let has_to_string = methods.contains_key("java_to_string");

    // EntityIO: entities with no sync comp and no serialization gen no code
    let is_sync = comps.iter().any(|c| c.name.contains("Sync"));
    let has_io = d.attr.genio && (is_sync || d.attr.serialize);
    let mut synced: Vec<&FieldDef> =
        if is_sync { fields.iter().copied().filter(|f| f.sync_field.is_some()).collect() } else { Vec::new() };
    synced.sort_by(|a, b| a.java_name.cmp(&b.java_name));
    let entity_io = if has_io {
        Some(super::entity_io::EntityIo::new(&d.naming, &root.join("annotations/revisions").join(&d.naming), fields.clone())?)
    } else {
        None
    };
    let io_code = |m: &MethodDef| -> Result<Vec<TokenStream>, String> {
        let Some(io) = &entity_io else { return Ok(Vec::new()) };
        let param = || m.params.first().map(|(n, _)| n.clone()).ok_or_else(|| format!("{}: {} has no parameter", d.name, m.name));
        match m.name.to_string().as_str() {
            // note that serialization is generated even for non-serializing entities for manual usage
            "write" => io.write(&param()?),
            "read" => io.read(&param()?),
            "write_sync" => io.write_sync(&param()?),
            "read_sync" => io.read_sync(&param()?, is_sync),
            "write_sync_manual" => Ok(io.write_sync_manual(&param()?, &synced)),
            "read_sync_manual" => Ok(io.read_sync_manual(&param()?, &synced)),
            "interpolate" => Ok(io.interpolate(&synced)),
            "snap_sync" => Ok(io.snap_sync(&synced)),
            "snap_interpolation" => Ok(io.snap_interpolation(&synced)),
            _ => Ok(Vec::new()),
        }
    };
    let sync_decls: Vec<TokenStream> = synced.iter().flat_map(|f| {
        let t = format_ident!("{}{}", f.name, super::entity_io::TARGET_SUF);
        let l = format_ident!("{}{}", f.name, super::entity_io::LAST_SUF);
        [quote!(#t: std::cell::Cell<f32>), quote!(#l: std::cell::Cell<f32>)]
    }).collect();
    let sync_inits: Vec<TokenStream> = synced.iter().flat_map(|f| {
        let t = format_ident!("{}{}", f.name, super::entity_io::TARGET_SUF);
        let l = format_ident!("{}{}", f.name, super::entity_io::LAST_SUF);
        [quote!(#t: std::cell::Cell::new(0.0)), quote!(#l: std::cell::Cell::new(0.0))]
    }).collect();

    for (first, body) in merge_methods(model, d, groups, &mut methods, &quote!(self), &quote!(self), &io_code)? {
        let mname = first.name.to_string();
        let fname = &first.name;
        let params = first.params.iter().map(|(n, t)| quote!(#n: #t));
        let out = &first.output;
        let f = quote!(fn #fname(&self, #(#params),*) #out { #(#body)* });
        match &first.iface {
            Some(p) => ext_impls.entry(path_name(p)).or_insert_with(|| (p.clone(), Vec::new())).1.push(f),
            None => {
                let ts = if mname == "java_to_string" {
                    vec!["Entityc".to_string()]
                } else {
                    owner.get(mname.as_str()).cloned().ok_or_else(|| format!("{}: no interface declares {}", d.name, mname))?
                };
                for t in ts {
                    impls.entry(t).or_default().push(f.clone());
                }
            }
        }
    }

    // accessors
    for c in &comps {
        let t = interface_name(&c.name);
        for f in c.fields.iter().filter(|f| !f.import) {
            let n = &f.name;
            let g = &f.getter;
            let setter = format_ident!("set_{}", f.name);
            let ty = &f.ty;
            if declared[&c.name].contains(&g.to_string()) && !methods.contains_key(&g.to_string()) {
                let ret = getter_ret(f);
                let get = match f.kind {
                    FieldKind::Copy => quote!(self.#n.get()),
                    FieldKind::Clone => quote!(self.#n.borrow().clone()),
                    FieldKind::Ref => open_guard(ty, quote!(self.#n)),
                };
                impls.entry(t.clone()).or_default().push(quote!(fn #g(&self) -> #ret { #get }));
            }
            if declared[&c.name].contains(&setter.to_string()) && !methods.contains_key(&setter.to_string()) {
                let set = match f.kind {
                    FieldKind::Copy => quote!(self.#n.set(value)),
                    _ => quote!(*self.#n.borrow_mut() = value),
                };
                impls.entry(t.clone()).or_default().push(quote!(fn #setter(&self, value: #ty) { #set; }));
            }
        }
    }

    // Entityc: internal implementations, instanceof, groups
    let class_id = d.class_id;
    let serialize = d.attr.serialize;
    let entityc = impls.entry("Entityc".to_string()).or_default();
    entityc.push(quote!(fn class_id(&self) -> i32 { #class_id }));
    entityc.push(quote!(fn serialize(&self) -> bool { #serialize }));
    entityc.push(quote!(fn as_any(&self) -> &dyn std::any::Any { self }));
    if !has_to_string {
        let prefix = format!("{}#", d.name);
        entityc.push(quote!(fn java_to_string(&self) -> String { format!("{}{}", #prefix, self.id.get()) }));
    }
    for c in &comps {
        let i = format_ident!("{}", interface_name(&c.name));
        let as_ = format_ident!("as_{}", snake_name(&interface_name(&c.name)));
        let rc = format_ident!("rc_{}", snake_name(&interface_name(&c.name)));
        entityc.push(quote!(
            fn #as_(&self) -> Option<&dyn #i> { Some(self) }
            fn #rc(&self) -> Option<std::rc::Rc<dyn #i>> { self.self_ref.upgrade().map(|r| r as std::rc::Rc<dyn #i>) }
        ));
    }
    if !d.groups.is_empty() {
        let arms = d.groups.iter().map(|&g| {
            let gname = &groups[g].name;
            let idx = format_ident!("index__{}", groups[g].name);
            quote!(#gname => self.#idx.set(index),)
        });
        entityc.push(quote!(fn set_group_index(&self, group: &str, index: i32) { match group { #(#arms)* _ => {} } }));
    }

    let trait_impls = impls.iter().map(|(t, fs)| {
        let t = format_ident!("{}", t);
        quote!(#[allow(unused_variables)] impl #t for #name { #(#fs)* })
    });
    let ext = ext_impls.values().map(|(p, fs)| quote!(#[allow(unused_variables)] impl #p for #name { #(#fs)* }));
    // every component trait, even those without own items
    let empty_impls = comps.iter().filter(|c| !impls.contains_key(&interface_name(&c.name))).map(|c| {
        let t = format_ident!("{}", interface_name(&c.name));
        quote!(impl #t for #name {})
    });

    // pooling
    let (create, reset) = if d.attr.pooled {
        let mut sorted: Vec<&&FieldDef> = fields.iter().collect();
        sorted.sort_by_key(|f| f.name.to_string());
        let resets = sorted.iter().filter_map(|f| {
            let n = &f.name;
            if is_primitive(&f.ty) {
                let v = field_value(f);
                Some(quote!(self.#n.set(#v);))
            } else if f.init.is_none() {
                Some(match f.kind {
                    FieldKind::Copy => quote!(self.#n.set(Default::default());),
                    _ => quote!(*self.#n.borrow_mut() = Default::default();),
                })
            } else {
                None
            }
        });
        (
            quote!(
                /// `create()`: `Pools.obtain(Class, Prov)`, from the pool of this type.
                pub fn create() -> std::rc::Rc<#name> {
                    POOL.get().get_or_insert_with(Vec::new).pop().unwrap_or_else(Self::new_rc)
                }

                /// `Pools.free(obj)`: pooled (at most 5000 free objects) and reset, unless no object of this type was ever obtained from the pool
                /// (an entity of a save does not come from it).
                pub fn free(this: std::rc::Rc<#name>) {
                    let Some(pool) = POOL.get().as_mut() else { return };
                    if pool.len() < 5000 {
                        pool.push(this.clone());
                    }
                    this.reset();
                }
            ),
            quote!(
                static POOL: arc_core::rt::global::Global<Option<Vec<std::rc::Rc<#name>>>> = arc_core::rt::global::Global::lazy(|| None);

                impl #name {
                    /// `reset()`
                    pub fn reset(&self) {
                        #(#resets)*
                    }
                }
            ),
        )
    } else {
        (
            quote!(
                /// `create()`
                pub fn create() -> std::rc::Rc<#name> {
                    Self::new_rc()
                }
            ),
            quote!(),
        )
    };

    let _ = comp_module;
    Ok(quote!(
        #uses
        use crate::gen_::*;

        pub struct #name {
            self_ref: std::rc::Weak<#name>,
            #(#field_decls,)*
            #(#sync_decls,)*
            #(#group_fields: std::cell::Cell<i32>,)*
        }

        impl #name {
            /// `new X()`
            pub fn new_rc() -> std::rc::Rc<#name> {
                #(#field_lets)*
                std::rc::Rc::new_cyclic(|w| #name {
                    self_ref: w.clone(),
                    #(#field_inits,)*
                    #(#sync_inits,)*
                    #(#group_fields: std::cell::Cell::new(-1),)*
                })
            }

            #create
        }

        #reset
        #(#trait_impls)*
        #(#empty_impls)*
        #(#ext)*
    ))
}

fn gen_groups(model: &Model, groups: &[GroupDef], uses: &TokenStream) -> TokenStream {
    let _ = model;
    let mut fields = Vec::new();
    let mut inits = Vec::new();
    let mut getters = Vec::new();
    let mut clears = Vec::new();
    let mut resizes = Vec::new();
    let mut updates = Vec::new();
    for g in groups {
        let n = format_ident!("{}", g.name);
        let t = format_ident!("{}", g.types[0]);
        fields.push(quote!(#n: std::rc::Rc<crate::entities::entity_group::EntityGroup<dyn #t>>));
        let hitbox = if g.spatial {
            quote!(Some(std::rc::Rc::new(|e: &std::rc::Rc<dyn #t>, r: &mut arc_core::math::geom::rect::Rect| {
                arc_core::math::geom::quad_tree::QuadTreeObject::hitbox(&**e, r)
            })))
        } else {
            quote!(None)
        };
        let mapping = g.mapping;
        let gname = &g.name;
        inits.push(quote!(#n: std::rc::Rc::new(crate::entities::entity_group::EntityGroup::new(#hitbox, #mapping,
            Some(std::rc::Rc::new(|e: &std::rc::Rc<dyn #t>, pos: i32| e.set_group_index(#gname, pos)))))));
        getters.push(quote!(pub fn #n() -> std::rc::Rc<crate::entities::entity_group::EntityGroup<dyn #t>> { GROUPS.get().#n.clone() }));
        clears.push(quote!(Self::#n().clear();));
        if g.spatial {
            resizes.push(quote!(Self::#n().resize(x, y, w, h);));
            updates.push(quote!(crate::vars::Vars::collisions().update_physics(&*Self::#n());));
        }
    }
    for g in groups.iter().filter(|g| g.update) {
        let n = format_ident!("{}", g.name);
        updates.push(quote!(Self::#n().update();));
    }
    for g in groups.iter().filter(|g| g.collide) {
        let n = format_ident!("{}", g.name);
        updates.push(quote!(crate::vars::Vars::collisions().collide_group(&*Self::#n());));
    }
    quote!(
        #uses
        use crate::gen_::*;

        struct GroupsData {
            #(#fields,)*
            is_clearing: bool,
            free_queue: Vec<Box<dyn FnOnce()>>,
        }

        static GROUPS: arc_core::rt::global::Global<GroupsData> = arc_core::rt::global::Global::lazy(|| GroupsData {
            #(#inits,)*
            is_clearing: false,
            free_queue: Vec::new(),
        });

        /// `Groups`
        pub struct Groups;

        impl Groups {
            #(#getters)*

            /// `init()`: the groups are created at first access.
            pub fn init() {
                let _ = GROUPS.get();
            }

            /// `isClearing`
            pub fn is_clearing() -> bool {
                GROUPS.get().is_clearing
            }

            /// `clear()`
            pub fn clear() {
                GROUPS.get().is_clearing = true;
                #(#clears)*
                GROUPS.get().is_clearing = false;
            }

            /// `queueFree(Poolable obj)`: the freeing of a pooled entity, done at the next `updatePooling()`.
            pub fn queue_free(free: Box<dyn FnOnce()>) {
                GROUPS.get().free_queue.push(free);
            }

            /// `resize(float x, float y, float w, float h)`
            pub fn resize(x: f32, y: f32, w: f32, h: f32) {
                let _ = (x, y, w, h);
                #(#resizes)*
            }

            /// `updatePooling()`
            pub fn update_pooling() {
                let queue = std::mem::take(&mut GROUPS.get().free_queue);
                for f in queue {
                    f();
                }
            }

            /// `update()`
            pub fn update() {
                Self::update_pooling();
                #(#updates)*
            }
        }
    )
}

fn gen_mapping(defs: &[EntityDefinition], uses: &TokenStream) -> TokenStream {
    let mut stores = Vec::new();
    for d in defs {
        // (`X::new` in Java: these objects do not come from a pool)
        let create = if d.attr.is_final { format_ident!("new_rc") } else { format_ident!("create_new") };
        let name = format_ident!("{}", d.name);
        let id = d.class_id as usize;
        stores.push(quote!(m.id_map[#id] = Some(|| #name::#create() as std::rc::Rc<dyn Entityc>);));
        for extra in &d.extra_names {
            stores.push(quote!(m.name_map.put(#extra.to_string(), || #name::#create() as std::rc::Rc<dyn Entityc>);));
            let kebab = arc_core::util::strings::Strings::camel_to_kebab(extra);
            if kebab != *extra {
                stores.push(quote!(m.name_map.put(#kebab.to_string(), || #name::#create() as std::rc::Rc<dyn Entityc>);));
            }
        }
    }
    quote!(
        #uses
        use crate::gen_::*;

        /// An entity constructor (`Prov`).
        pub type EntityProv = fn() -> std::rc::Rc<dyn Entityc>;

        pub struct EntityMappingData {
            pub id_map: Vec<Option<EntityProv>>,
            pub name_map: arc_core::struct_::object_map::ObjectMap<String, EntityProv>,
            pub custom_id_map: arc_core::struct_::int_map::IntMap<String>,
        }

        static MAPPING: arc_core::rt::global::Global<EntityMappingData> = arc_core::rt::global::Global::lazy(|| {
            let mut m = EntityMappingData {
                id_map: vec![None; 256],
                name_map: arc_core::struct_::object_map::ObjectMap::new(),
                custom_id_map: arc_core::struct_::int_map::IntMap::new(),
            };
            #(#stores)*
            m
        });

        /// `EntityMapping`
        pub struct EntityMapping;

        impl EntityMapping {
            /// Use this method for obtaining a classId for custom modded unit types. Only call this once for each type.
            /// Modded types should return this id in their overridden classId method.
            /// `register(String name, Prov constructor)`
            pub fn register(name: &str, constructor: EntityProv) -> i32 {
                let m = MAPPING.get();
                let next = m.id_map.iter().position(|v| v.is_none()).map_or(-1, |i| i as i32);
                m.id_map[next as usize] = Some(constructor);
                m.name_map.put(name.to_string(), constructor);
                m.custom_id_map.put(next, name.to_string());
                next
            }

            /// `map(int id)`
            pub fn map(id: i32) -> Option<EntityProv> {
                MAPPING.get().id_map[id as usize]
            }

            /// `map(String name)`
            pub fn map_name(name: &str) -> Option<EntityProv> {
                MAPPING.get().name_map.get(&name.to_string()).copied()
            }

            /// `idMap` (a copy: `Arrays.copyOf(EntityMapping.idMap, ...)`)
            pub fn id_map_copy() -> Vec<Option<EntityProv>> {
                MAPPING.get().id_map.clone()
            }
            /// `customIdMap`
            /// `nameMap.put(name, constructor)`
            pub fn name_map_put(name: &str, constructor: EntityProv) {
                MAPPING.get().name_map.put(name.to_string(), constructor);
            }
            pub fn custom_id_map() -> &'static mut arc_core::struct_::int_map::IntMap<String> {
                &mut MAPPING.get().custom_id_map
            }
        }
    )
}
