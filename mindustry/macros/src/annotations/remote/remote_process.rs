// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/remote/RemoteProcess.java

//! The annotation processor for generating remote method call code.

use proc_macro2::TokenStream;

use crate::annotations::annotations::{Loc, PacketPriority, Variant, REMOTE};
use crate::annotations::base_processor::{BaseProcessor, ProcessingEnv};
use crate::annotations::remote::call_generator;
use crate::annotations::remote::method_entry::MethodEntry;
use crate::annotations::util::selement::Selement;

/// Simple class name of generated class name.
pub const CALL_LOCATION: &str = "Call";

/// The packet classes of the Java game in registration order (their IDs): `Call.registerPackets()`.
const PACKET_ORDER: &str = include_str!("packet_order.txt");

pub struct RemoteProcess;

fn parse_loc(s: &str) -> Loc {
    match s {
        "server" => Loc::server,
        "client" => Loc::client,
        "both" => Loc::both,
        "none" => Loc::none,
        other => panic!("bad Loc `{other}`"),
    }
}

impl BaseProcessor for RemoteProcess {
    fn process(&mut self, env: &ProcessingEnv) -> Result<(), String> {
        let order: Vec<&str> = PACKET_ORDER.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let mut methods: Vec<MethodEntry> = Vec::new();

        for element in env.methods(REMOTE) {
            let annotation = element.annotation(REMOTE).unwrap();
            // check for static
            if !element.is_static() || !element.is_public() {
                env.err_at("All @Remote methods must be public and static", &element);
                continue;
            }
            let targets = parse_loc(&annotation.enum_("targets", "server"));
            // can't generate none methods
            if targets == Loc::none {
                env.err_at("A @Remote method's targets() cannot be equal to 'none'", &element);
                continue;
            }
            let variants = match annotation.enum_("variants", "all").as_str() {
                "one" => Variant::one,
                "both" => Variant::both,
                _ => Variant::all,
            };
            let priority = match annotation.enum_("priority", "normal").as_str() {
                "low" => PacketPriority::low,
                "high" => PacketPriority::high,
                _ => PacketPriority::normal,
            };
            let packet = annotation.string("packet", "");
            if !order.contains(&packet.as_str()) {
                env.err_at(format!("@Remote packet `{packet}` is not a packet of the Java game (packet_order.txt)"), &element);
                continue;
            }
            let mut target_method: Vec<String> = element.unit.module.clone();
            target_method.push(element.owner.clone());
            target_method.push(element.name());
            let params = element
                .e
                .sig
                .inputs
                .iter()
                .filter_map(|a| match a {
                    syn::FnArg::Typed(t) => {
                        let name = match &*t.pat {
                            syn::Pat::Ident(i) => i.ident.to_string(),
                            other => format!("{}", quote::ToTokens::to_token_stream(other)),
                        };
                        Some((name, (*t.ty).clone()))
                    }
                    syn::FnArg::Receiver(_) => None,
                })
                .collect();
            let id = methods.len() as i32;
            // `#[remote] fn` in a module: the target path is the module path of the file, the owner type and the function
            methods.push(MethodEntry {
                class_name: CALL_LOCATION.to_string(),
                target_method,
                packet_class_name: packet,
                where_: targets,
                target: variants,
                local: parse_loc(&annotation.enum_("called", "none")),
                unreliable: annotation.bool("unreliable", false),
                forward: annotation.bool("forward", false),
                id,
                name: element.name(),
                params,
                priority,
                unit: element.unit,
            });
        }

        // generate the methods to invoke, as well as the packet classes
        let mut errors = Vec::new();
        // the `use` items of the files that declare remote methods (the parameter types are written as in those files),
        // flattened to one item per imported name; the first import of a name wins
        let mut imports: Vec<syn::ItemUse> = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for m in &methods {
            // the public types the declaring file itself defines (`BulletTypeT` of bullet_type.rs)
            for item in &m.unit.file.items {
                let name = match item {
                    syn::Item::Struct(i) if matches!(i.vis, syn::Visibility::Public(_)) => Some(i.ident.to_string()),
                    syn::Item::Enum(i) if matches!(i.vis, syn::Visibility::Public(_)) => Some(i.ident.to_string()),
                    syn::Item::Trait(i) if matches!(i.vis, syn::Visibility::Public(_)) => Some(i.ident.to_string()),
                    syn::Item::Type(i) if matches!(i.vis, syn::Visibility::Public(_)) => Some(i.ident.to_string()),
                    _ => None,
                };
                if let Some(name) = name {
                    if name != "Call" && seen.insert(name.clone()) {
                        if let Ok(it) = syn::parse_str::<syn::ItemUse>(&format!("use crate::{}::{name};", m.unit.module.join("::"))) {
                            imports.push(it);
                        }
                    }
                }
            }
            for item in &m.unit.file.items {
                if let syn::Item::Use(u) = item {
                    let mut leaves = Vec::new();
                    flatten_use(&u.tree, String::new(), &mut leaves);
                    for (path, name) in leaves {
                        if name == "Call" || !seen.insert(name.clone()) {
                            continue;
                        }
                        let text = if name == "*" || path.ends_with(&format!("::{name}")) || path == name { format!("use {path};") } else { format!("use {path} as {name};") };
                        if let Ok(it) = syn::parse_str::<syn::ItemUse>(&text) {
                            imports.push(it);
                        }
                    }
                }
            }
        }
        let code: TokenStream = call_generator::generate(&methods, &order, &imports, &mut errors);
        for e in errors {
            env.err(e);
        }
        env.write(CALL_LOCATION, code)
    }
}

/// The leaves of a use tree: the full path and the name it introduces (`*` for a glob, `_` imports are skipped).
fn flatten_use(tree: &syn::UseTree, prefix: String, out: &mut Vec<(String, String)>) {
    let join = |a: &str, b: &str| if a.is_empty() { b.to_string() } else { format!("{a}::{b}") };
    match tree {
        syn::UseTree::Path(p) => flatten_use(&p.tree, join(&prefix, &p.ident.to_string()), out),
        syn::UseTree::Name(n) => {
            let name = n.ident.to_string();
            if name == "self" {
                let leaf = prefix.rsplit("::").next().unwrap_or("").to_string();
                out.push((prefix, leaf));
            } else {
                out.push((join(&prefix, &name), name));
            }
        }
        syn::UseTree::Rename(r) => {
            let alias = r.rename.to_string();
            if alias != "_" {
                out.push((join(&prefix, &r.ident.to_string()), alias));
            }
        }
        syn::UseTree::Glob(_) => out.push((format!("{prefix}::*"), format!("*{prefix}"))),
        syn::UseTree::Group(g) => {
            for t in &g.items {
                flatten_use(t, prefix.clone(), out);
            }
        }
    }
}
