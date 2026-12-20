// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/misc/LoadRegionProcessor.java

//! Generates `ContentRegions.loadRegions(content)`: for every struct with `#[load(..)]` fields (`@Load`), the atlas lookup
//! of each field, run when `content` is (or embeds) that struct.
//!
//! Port notes: the field is a `RefCell<TextureRegion>`, `RefCell<Vec<TextureRegion>>` or `RefCell<Vec<Vec<TextureRegion>>>`
//! (one `Vec` per array dimension). The annotation is `#[load("@-top")]`, `#[load("@-base", fallback = "block-@size")]`,
//! `#[load("@-#1-#2", lengths = [7, 4])]` or `length = n`; in a pattern `@size` is the block size, `@` the content name,
//! `#1`/`#`/`#2` the loop indices. The structs carry `#[mindustry_attrs::loads]` (it removes `#[load]` from the fields).
//! Java sorts the types and fields by name; so does this.

use proc_macro2::TokenStream;
use quote::quote;

use crate::annotations::base_processor::{BaseProcessor, ProcessingEnv};
use crate::annotations::util::selement::Selement;

pub struct LoadRegionProcess;

/// `parse(String value)`: the pattern as a `format!` string and its arguments.
fn parse(value: &str) -> (String, Vec<TokenStream>) {
    let mut fmt = String::new();
    let mut args: Vec<TokenStream> = Vec::new();
    let b: Vec<char> = value.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let rest: String = b[i..].iter().collect();
        if rest.starts_with("@size") {
            fmt.push_str("{}");
            args.push(quote!(size));
            i += 5;
        } else if b[i] == '@' {
            fmt.push_str("{}");
            args.push(quote!(name));
            i += 1;
        } else if rest.starts_with("#1") {
            fmt.push_str("{}");
            args.push(quote!(index0));
            i += 2;
        } else if rest.starts_with("#2") {
            fmt.push_str("{}");
            args.push(quote!(index1));
            i += 2;
        } else if b[i] == '#' {
            fmt.push_str("{}");
            args.push(quote!(index0));
            i += 1;
        } else {
            if b[i] == '{' || b[i] == '}' {
                fmt.push(b[i]);
            }
            fmt.push(b[i]);
            i += 1;
        }
    }
    (fmt, args)
}

fn find_expr(value: &str, fallback: Option<&str>) -> TokenStream {
    let (fmt, args) = parse(value);
    match fallback {
        None => quote!(arc_core::core::Core::atlas().find(&format!(#fmt, #(#args),*))),
        Some(fb) => {
            let (ffmt, fargs) = parse(fb);
            quote!(arc_core::core::Core::atlas().find_def(&format!(#fmt, #(#args),*), &format!(#ffmt, #(#fargs),*)))
        }
    }
}

impl BaseProcessor for LoadRegionProcess {
    fn process(&mut self, env: &ProcessingEnv) -> Result<(), String> {
        // type path -> fields
        let mut map: Vec<(String, Vec<crate::annotations::util::selement::Svar<'_>>)> = Vec::new();
        for field in env.fields("load") {
            if !field.is_public() {
                env.err(format!("@LoadRegion field must be public: {}", field.desc_string()));
            }
            let path = if field.unit.module.is_empty() { format!("crate::{}", field.owner) } else { format!("crate::{}::{}", field.unit.module.join("::"), field.owner) };
            match map.iter_mut().find(|(p, _)| *p == path) {
                Some((_, v)) => v.push(field),
                None => map.push((path, vec![field])),
            }
        }
        map.sort_by(|a, b| a.1[0].owner.cmp(&b.1[0].owner));

        let mut blocks = Vec::new();
        for (path, mut fields) in map {
            fields.sort_by_key(|a| a.name());
            let ty: syn::Path = syn::parse_str(&path).map_err(|e| e.to_string())?;
            let mut stmts = Vec::new();
            for field in fields {
                let an = field.annotation("load").ok_or("missing @Load")?;
                let value = an.string("value", "");
                let fallback = if an.has_value("fallback") { Some(an.string("fallback", "error")) } else { None };
                let fallback = fallback.filter(|f| f != "error");
                let dims = field.type_string().matches("Vec<").count();
                let fname = syn::Ident::new(&field.name(), proc_macro2::Span::call_site());
                if dims == 0 {
                    let find = find_expr(&value, fallback.as_deref());
                    stmts.push(quote!(*c.#fname.borrow_mut() = #find;));
                } else {
                    let mut lengths: Vec<i64> = an.ints("lengths");
                    if lengths.is_empty() {
                        lengths = vec![an.int("length", 0)];
                    }
                    if dims != lengths.len() {
                        env.err(format!("Length dimensions must match array dimensions: {dims} != {}", lengths.len()));
                        continue;
                    }
                    let find = find_expr(&value, fallback.as_deref());
                    let (l0, l1) = (lengths[0] as usize, lengths.get(1).map(|l| *l as usize).unwrap_or(0));
                    if dims == 1 {
                        stmts.push(quote!({
                            let mut v = Vec::with_capacity(#l0);
                            for index0 in 0..#l0 {
                                let index1 = 0usize;
                                let _ = index1;
                                v.push(#find);
                            }
                            *c.#fname.borrow_mut() = v;
                        }));
                    } else {
                        stmts.push(quote!({
                            let mut v = Vec::with_capacity(#l0);
                            for index0 in 0..#l0 {
                                let mut row = Vec::with_capacity(#l1);
                                for index1 in 0..#l1 {
                                    row.push(#find);
                                }
                                v.push(row);
                            }
                            *c.#fname.borrow_mut() = v;
                        }));
                    }
                }
            }
            blocks.push(quote!(
                if let Some(c) = content.find_class::<#ty>() {
                    #(#stmts)*
                }
            ));
        }

        env.write(
            "ContentRegions",
            quote! {
                /// `ContentRegions`
                pub struct ContentRegions;

                impl ContentRegions {
                    /// `loadRegions(MappableContent content)`
                    #[allow(unused_variables)]
                    pub fn load_regions(content: &dyn crate::ctype::content::ContentT) {
                        let name = content.find_class::<crate::ctype::mappable_content::MappableContent>().map(|m| m.name.clone()).unwrap_or_default();
                        let size = content.find_class::<crate::world::block::Block>().map(|b| b.size.get()).unwrap_or(0);
                        #(#blocks)*
                    }
                }
            },
        )
    }
}
