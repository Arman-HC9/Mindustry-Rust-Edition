// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/impl/AssetsProcess.java

//! Generates `Sounds`, `Musics` (audio files of `core/assets`), `Tex` (UI sprites of `core/assets-raw/sprites/ui`),
//! `Icon` and `Iconc` (icon font glyphs of `core/assets-raw/fontgen/config.json` and `core/assets/icons/icons.properties`).
//!
//! Port notes: the inputs are read with [`AssetsProcess::model`], then turned into Rust:
//! - `Sounds`/`Musics`: the Java static fields are slots of a `Global` table, read by `Sounds::name()` and replaced by
//!   `Sounds::set_name(..)`; `Sounds::NAMES` lists the field names (reflection on the class, used by content parsing).
//!   Sounds are `Arc<Sound>` and compared by identity like Java's `ObjectIntMap` keys.
//! - `Tex`: `Tex::name()` returns the drawable loaded by `Tex::load()`. Java fields follow `Fi.walk` order (readdir);
//!   they are sorted by name here, which changes nothing but the layout.
//! - `Iconc`: `u16` constants (Java `char`), `Iconc::all` (UTF-16) and the `codes`/`codeToName` maps.
//! - `Icon`: glyph drawables loaded by `Icon::load()` from `Fonts`; `Tex::load_styles()` registers the `default*`
//!   fields of the `#[style_defaults]` type.
//!
//! A field name that is a Rust keyword is written as a raw identifier (`r#loop`).

use std::fs;
use std::path::{Path, PathBuf};

use arc_core::rt::java::string_compare_to;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::io::properties_utils::PropertiesUtils;
use arc_core::util::serialization::jval::Jval;
use arc_core::util::strings::Strings;
use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

use crate::annotations::base_processor::{BaseProcessor, ProcessingEnv};
use crate::annotations::util::selement::Selement;

pub struct AssetsProcess;

/// A sound or music file: field name, asset path, id (sounds only).
#[derive(Clone, Debug, PartialEq)]
pub struct AudioEntry {
    pub name: String,
    pub path: String,
    pub id: i32,
}

/// Everything the processor reads from the assets, in generation order.
#[derive(Clone, Debug, Default)]
pub struct AssetModel {
    pub sounds: Vec<AudioEntry>,
    pub musics: Vec<AudioEntry>,
    /// `(field name, region name)`
    pub tex: Vec<(String, String)>,
    /// `Iconc` constants in Java field order: `(field name, char code)`.
    pub iconc: Vec<(String, i32)>,
    /// Font glyphs (also `Icon` drawables and `Iconc.codes`): `(name, code)`.
    pub glyphs: Vec<(String, i32)>,
    /// `Iconc.all`
    pub all: Vec<u16>,
}

impl BaseProcessor for AssetsProcess {
    fn process(&mut self, env: &ProcessingEnv) -> Result<(), String> {
        let model = Self::model(&env.root_directory, |m| env.err(m))?;
        env.write("Sounds", gen_sounds("Sounds", &model.sounds, true))?;
        env.write("Musics", gen_sounds("Musics", &model.musics, false))?;

        //styles: `default*` fields of the @StyleDefaults types
        let mut styles = Vec::new();
        for elem in env.types(crate::annotations::annotations::STYLE_DEFAULTS) {
            for field in elem.fields() {
                let fname = field.name();
                if fname.starts_with("default") {
                    styles.push((field.type_string(), elem.full_name(), fname));
                }
            }
        }
        let (iconc, icon) = gen_icons(&model);
        env.write("Iconc", iconc)?;
        //port scaffolding: Icon loads glyphs from mindustry.ui.Fonts, generated once Fonts is ported
        // (Fonts must define `get_glyph`: a partial Fonts, e.g. the headless icon tables, is not enough)
        if env.units.iter().any(|u| u.module == ["ui", "fonts"] && u.file.items.iter().any(|i| matches!(i, syn::Item::Impl(im) if im.items.iter().any(|m| matches!(m, syn::ImplItem::Fn(f) if f.sig.ident == "get_glyph"))))) {
            env.write("Icon", icon)?;
        }
        env.write("Tex", gen_tex(&model.tex, &styles))?;
        Ok(())
    }
}

impl AssetsProcess {
    /// Reads the assets under `root_directory` (`process` + `processUI` + `processSounds` without the code generation).
    pub fn model(root_directory: &Path, err: impl Fn(String)) -> Result<AssetModel, String> {
        let mut model = AssetModel {
            sounds: process_sounds(&root_directory.join("core/assets/sounds"), &err)?,
            musics: process_sounds(&root_directory.join("core/assets/music"), &err)?,
            ..Default::default()
        };

        //UI
        let resources = root_directory.join("core/assets-raw/sprites/ui");
        let config = read(&root_directory.join("core/assets-raw/fontgen/config.json"))?;
        let icons = Jval::read(&config);
        let props_text = read(&root_directory.join("core/assets/icons/icons.properties"))?;
        let mut tex_icons: ObjectMap<String, String> = ObjectMap::new();
        PropertiesUtils::load(&mut tex_icons, &props_text);

        //OrderedMap: keys in file order
        for key in properties_key_order(&props_text) {
            let Some(val) = tex_icons.get(&key) else { continue };
            let split: Vec<&str> = val.split('|').collect();
            let mut name = Strings::kebab_to_camel(split[1]).replace("Medium", "").replace("Icon", "").replace("Ui", "");
            if is_java_keyword(&name) || name == "char" {
                name.push('i');
            }
            let code: i32 = key.parse().map_err(|_| format!("NumberFormatException: For input string: \"{key}\""))?;
            model.iconc.push((name, code));
        }

        let mut used = std::collections::HashSet::new();
        let glyphs = icons.get("glyphs").ok_or("config.json: no glyphs")?;
        for val in glyphs.as_array().0.iter() {
            let name = capitalize(&val.get_string_or("css", "").unwrap_or_default());
            if !val.get_bool("selected", true) || !used.insert(name.clone()) {
                continue;
            }
            let code = val.get_int("code", 0);
            model.all.push(code as u16);
            model.iconc.push((name.clone(), code));
            model.glyphs.push((name, code));
        }

        let mut tex = Vec::new();
        walk(&resources, &mut |p: &Path| {
            if p.extension().is_none_or(|e| !e.eq_ignore_ascii_case("png")) {
                return;
            }
            let filename = p.file_name().unwrap().to_string_lossy().to_string();
            let sfilen = filename[..filename.find('.').unwrap()].to_string();
            let mut varname = capitalize(&sfilen);
            if is_java_keyword(&varname) {
                varname.push('s');
            }
            tex.push((varname, sfilen));
        })?;
        tex.sort();
        model.tex = tex;
        Ok(model)
    }
}

fn read(p: &Path) -> Result<String, String> {
    fs::read_to_string(p).map_err(|e| format!("ArcRuntimeException: Error reading file: {} ({e})", p.display()))
}

/// The keys of a properties file in order of first appearance.
fn properties_key_order(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim_start();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        let end = line.find(['=', ':']).unwrap_or(line.len());
        let key = line[..end].trim_end().to_string();
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out
}

/// `Fi.walk`: every file under `dir`, recursively.
fn walk(dir: &Path, f: &mut dyn FnMut(&Path)) -> Result<(), String> {
    let mut entries: Vec<PathBuf> =
        fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(&p, f)?;
        } else {
            f(&p);
        }
    }
    Ok(())
}

/// `processSounds(String classname, String path, String rtype, boolean genid)` (the model part)
fn process_sounds(path: &Path, err: &dyn Fn(String)) -> Result<Vec<AudioEntry>, String> {
    let mut names = std::collections::HashSet::new();
    let mut files = Vec::new();
    walk(path, &mut |p: &Path| files.push(p.to_path_buf()))?;
    //files.sortComparing(Fi::name) (stable)
    files.sort_by(|a, b| string_compare_to(&a.file_name().unwrap().to_string_lossy(), &b.file_name().unwrap().to_string_lossy()).cmp(&0));

    let dir_name = path.file_name().unwrap().to_string_lossy().to_string();
    let mut out = Vec::new();
    for (id, p) in files.iter().enumerate() {
        let file_name = p.file_name().unwrap().to_string_lossy().to_string();
        let mut name = match file_name.rfind('.') {
            Some(i) => file_name[..i].to_string(),
            None => file_name.clone(),
        };
        if !names.insert(name.clone()) {
            err(format!("Duplicate file name: {}!", p.display()));
        }
        if is_java_keyword(&name) {
            name.push('s');
        }
        let rel = p.strip_prefix(path).unwrap().to_string_lossy().replace('\\', "/");
        out.push(AudioEntry { name, path: format!("{dir_name}/{rel}"), id: id as i32 });
    }
    Ok(out)
}

/// `capitalize(String s)`: removes `_`/`-` and upper-cases the letter after them.
pub fn capitalize(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut result = String::with_capacity(s.len());
    for (i, &c) in chars.iter().enumerate() {
        if c != '_' && c != '-' {
            if i > 0 && (chars[i - 1] == '_' || chars[i - 1] == '-') {
                result.extend(c.to_uppercase());
            } else {
                result.push(c);
            }
        }
    }
    result
}

/// `SourceVersion.isKeyword(name)`
fn is_java_keyword(s: &str) -> bool {
    matches!(
        s,
        "abstract" | "assert" | "boolean" | "break" | "byte" | "case" | "catch" | "char" | "class" | "const" | "continue"
            | "default" | "do" | "double" | "else" | "enum" | "extends" | "final" | "finally" | "float" | "for" | "goto"
            | "if" | "implements" | "import" | "instanceof" | "int" | "interface" | "long" | "native" | "new" | "package"
            | "private" | "protected" | "public" | "return" | "short" | "static" | "strictfp" | "super" | "switch"
            | "synchronized" | "this" | "throw" | "throws" | "transient" | "try" | "void" | "volatile" | "while" | "true"
            | "false" | "null" | "_" | "var" | "yield" | "record" | "sealed" | "permits" | "non-sealed"
    )
}

/// A Rust identifier for a Java field name (raw identifier for Rust keywords).
pub fn rust_ident(name: &str) -> proc_macro2::Ident {
    match syn::parse_str::<syn::Ident>(name) {
        Ok(i) => i,
        Err(_) => proc_macro2::Ident::new_raw(name, proc_macro2::Span::call_site()),
    }
}

fn gen_sounds(classname: &str, entries: &[AudioEntry], genid: bool) -> TokenStream {
    let class = format_ident!("{}", classname);
    let (rtype, asset) = if genid {
        (quote!(std::sync::Arc<arc_core::audio::sound::Sound>), quote!(std::sync::Arc::new(arc_core::audio::sound::Sound::new())))
    } else {
        (quote!(std::sync::Arc<arc_core::audio::music::Music>), quote!(std::sync::Arc::new(arc_core::audio::music::Music::new())))
    };
    let count = entries.len();
    let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();

    let mut accessors = Vec::new();
    let mut loads = Vec::new();
    for (index, e) in entries.iter().enumerate() {
        let getter = rust_ident(&e.name);
        let setter = format_ident!("set_{}", e.name);
        let path = &e.path;
        let id = Literal::i32_unsuffixed(e.id);
        accessors.push(quote! {
            pub fn #getter() -> #rtype {
                DATA.get().values[#index].clone()
            }

            pub fn #setter(value: #rtype) {
                DATA.get().values[#index] = value;
            }
        });
        let on_load = if genid {
            quote! {
                let data = DATA.get();
                data.values[#index] = a.clone();
                data.sound_to_id.insert(std::sync::Arc::as_ptr(&a) as usize, (a.clone(), #id));
                data.id_to_sound.put(#id, a);
            }
        } else {
            quote!(DATA.get().values[#index] = a;)
        };
        loads.push(quote! {
            arc_core::core::Core::assets().load(#path, arc_core::assets::asset_descriptor::AssetType::of::<#rtype>()).borrow_mut().loaded =
                std::rc::Rc::new(|a: &arc_core::assets::asset_descriptor::AssetRef| {
                    let a: #rtype = a.downcast_ref::<#rtype>().expect("asset type").clone();
                    #on_load
                });
        });
    }

    let id_part = if genid {
        let ids: Vec<i32> = entries.iter().map(|e| e.id).collect();
        quote! {
            /// Does not play anything.
            pub fn none() -> #rtype {
                DATA.get().none.clone()
            }

            /// Used a placeholder value for unset default values. This is usually reassigned in init() of the relevant
            /// block or unit. Does not play anything.
            pub fn unset() -> #rtype {
                DATA.get().unset.clone()
            }

            /// `getSoundId(Sound sound)`
            pub fn get_sound_id(sound: &#rtype) -> i32 {
                DATA.get().sound_to_id.get(&(std::sync::Arc::as_ptr(sound) as usize)).map_or(-1, |e| e.1)
            }

            /// `getSound(int id)`
            pub fn get_sound(id: i32) -> #rtype {
                let data = DATA.get();
                data.id_to_sound.get(id).cloned().unwrap_or_else(|| data.none.clone())
            }

            /// `registerSound(Sound sound, int id)`
            pub fn register_sound(sound: #rtype, id: i32) {
                let data = DATA.get();
                data.id_to_sound.put(id, sound.clone());
                data.sound_to_id.insert(std::sync::Arc::as_ptr(&sound) as usize, (sound, id));
            }

            /// `unregisterSound(Sound sound)`
            pub fn unregister_sound(sound: &#rtype) {
                let data = DATA.get();
                //ObjectIntMap.get(key): 0 when absent
                let id = data.sound_to_id.get(&(std::sync::Arc::as_ptr(sound) as usize)).map_or(0, |e| e.1);
                if id != 0 {
                    data.sound_to_id.remove(&(std::sync::Arc::as_ptr(sound) as usize));
                    data.id_to_sound.remove(id);
                }
            }
        }
        .into_iter()
        .chain(quote! {
            const IDS: [i32; #count] = [#(#ids),*];
        })
        .collect::<TokenStream>()
    } else {
        quote!()
    };

    let data_fields = if genid {
        quote! {
            none: #rtype,
            unset: #rtype,
            id_to_sound: arc_core::struct_::int_map::IntMap<#rtype>,
            /// `soundToId`: identity map (key = `Arc` pointer).
            sound_to_id: std::collections::HashMap<usize, (#rtype, i32)>,
        }
    } else {
        quote!()
    };
    let data_init = if genid {
        quote! {
            let values: Vec<#rtype> = (0..#count).map(|_| #asset).collect();
            //static block: soundToId.put(field, id)
            let mut sound_to_id = std::collections::HashMap::new();
            for (i, v) in values.iter().enumerate() {
                sound_to_id.insert(std::sync::Arc::as_ptr(v) as usize, (v.clone(), #class::IDS[i]));
            }
            Data { values, none: #asset, unset: #asset, id_to_sound: arc_core::struct_::int_map::IntMap::new(), sound_to_id }
        }
    } else {
        quote!(Data { values: (0..#count).map(|_| #asset).collect() })
    };

    quote! {
        pub struct #class;

        struct Data {
            values: Vec<#rtype>,
            #data_fields
        }

        static DATA: arc_core::rt::global::Global<Data> = arc_core::rt::global::Global::lazy(|| { #data_init });

        #[allow(clippy::all)]
        impl #class {
            /// The field names (reflection on the Java class), in slot order.
            pub const NAMES: &'static [&'static str] = &[#(#names),*];

            /// The value of the field `name`.
            pub fn by_name(name: &str) -> Option<#rtype> {
                Self::NAMES.iter().position(|n| *n == name).map(|i| DATA.get().values[i].clone())
            }

            #(#accessors)*

            #id_part

            pub fn load() {
                #(#loads)*
            }
        }
    }
}

fn gen_icons(model: &AssetModel) -> (TokenStream, TokenStream) {
    let consts: Vec<TokenStream> = model
        .iconc
        .iter()
        .map(|(name, code)| {
            let ident = rust_ident(name);
            let doc = format!("\\u{:04x}", code);
            let code = Literal::u16_unsuffixed(*code as u16);
            quote! {
                #[doc = #doc]
                pub const #ident: u16 = #code;
            }
        })
        .collect();
    let all = &model.all;
    let names: Vec<&str> = model.glyphs.iter().map(|(n, _)| n.as_str()).collect();
    let codes: Vec<i32> = model.glyphs.iter().map(|(_, c)| *c).collect();
    let count = model.glyphs.len();
    let iconc = quote! {
        pub struct Iconc;

        struct Maps {
            codes: arc_core::struct_::object_int_map::ObjectIntMap<String>,
            code_to_name: arc_core::struct_::int_map::IntMap<String>,
        }

        static MAPS: arc_core::rt::global::Global<Maps> = arc_core::rt::global::Global::lazy(|| {
            let mut codes = arc_core::struct_::object_int_map::ObjectIntMap::new();
            let mut code_to_name = arc_core::struct_::int_map::IntMap::new();
            for (name, code) in Iconc::GLYPHS.iter() {
                codes.put(name.to_string(), *code);
                code_to_name.put(*code, name.to_string());
            }
            Maps { codes, code_to_name }
        });

        #[allow(clippy::all, non_upper_case_globals)]
        impl Iconc {
            #(#consts)*

            /// The glyph characters, in order (UTF-16).
            pub const all: &'static [u16] = &[#(#all),*];

            const GLYPHS: [(&'static str, i32); #count] = [#((#names, #codes)),*];

            /// `codes`: glyph name -> code.
            pub fn codes() -> &'static mut arc_core::struct_::object_int_map::ObjectIntMap<String> {
                &mut MAPS.get().codes
            }

            /// `codeToName`: code -> glyph name.
            pub fn code_to_name() -> &'static mut arc_core::struct_::int_map::IntMap<String> {
                &mut MAPS.get().code_to_name
            }
        }
    };

    let mut accessors = Vec::new();
    let mut loads = Vec::new();
    for (index, (name, code)) in model.glyphs.iter().enumerate() {
        let small_index = count + index;
        let getter = rust_ident(name);
        let small = format_ident!("{}Small", name);
        let small_name = format!("{name}Small");
        let code = Literal::u16_unsuffixed(*code as u16);
        accessors.push(quote! {
            pub fn #small() -> arc_core::scene::style::drawable::DrawableRef {
                DATA.get().values[#small_index].clone().expect("NullPointerException: Icon not loaded")
            }

            pub fn #getter() -> arc_core::scene::style::drawable::DrawableRef {
                DATA.get().values[#index].clone().expect("NullPointerException: Icon not loaded")
            }
        });
        loads.push(quote! {
            let small = crate::ui::fonts::Fonts::get_glyph(&crate::ui::fonts::Fonts::def(), #code);
            let big = crate::ui::fonts::Fonts::get_glyph(&crate::ui::fonts::Fonts::icon(), #code);
            let data = DATA.get();
            data.values[#small_index] = Some(small.clone());
            data.values[#index] = Some(big.clone());
            data.icons.put(#name.to_string(), big);
            data.icons.put(#small_name.to_string(), small);
        });
    }
    let slots = count * 2;
    let icon = quote! {
        pub struct Icon;

        struct Data {
            /// glyph drawables (`name`), then small ones (`nameSmall`)
            values: Vec<Option<arc_core::scene::style::drawable::DrawableRef>>,
            icons: arc_core::struct_::object_map::ObjectMap<String, arc_core::scene::style::drawable::DrawableRef>,
        }

        static DATA: arc_core::rt::global::Global<Data> =
            arc_core::rt::global::Global::lazy(|| Data { values: vec![None; #slots], icons: arc_core::struct_::object_map::ObjectMap::new() });

        #[allow(clippy::all, non_snake_case)]
        impl Icon {
            /// `icons`: drawables by name (`name` and `nameSmall`).
            pub fn icons() -> &'static mut arc_core::struct_::object_map::ObjectMap<String, arc_core::scene::style::drawable::DrawableRef> {
                &mut DATA.get().icons
            }

            #(#accessors)*

            pub fn load() {
                #(#loads)*
            }
        }
    };
    (iconc, icon)
}

fn gen_tex(tex: &[(String, String)], styles: &[(String, String, String)]) -> TokenStream {
    let count = tex.len();
    let mut accessors = Vec::new();
    let mut loads = Vec::new();
    for (index, (varname, sfilen)) in tex.iter().enumerate() {
        let getter = rust_ident(varname);
        accessors.push(quote! {
            pub fn #getter() -> arc_core::scene::style::drawable::DrawableRef {
                DATA.get()[#index].clone().expect("NullPointerException: Tex not loaded")
            }
        });
        loads.push(quote!(DATA.get()[#index] = Some(arc_core::core::Core::atlas().drawable(#sfilen));));
    }
    let style_loads: Vec<TokenStream> = styles
        .iter()
        .map(|(ty, holder, field)| {
            let ty: syn::Type = syn::parse_str(ty).expect("style type");
            let holder: syn::Path = syn::parse_str(holder).expect("style holder");
            let field = rust_ident(field);
            quote!(arc_core::core::Core::scene().add_style::<#ty>(#holder::#field());)
        })
        .collect();
    quote! {
        pub struct Tex;

        static DATA: arc_core::rt::global::Global<Vec<Option<arc_core::scene::style::drawable::DrawableRef>>> =
            arc_core::rt::global::Global::lazy(|| vec![None; #count]);

        #[allow(clippy::all, non_snake_case)]
        impl Tex {
            #(#accessors)*

            pub fn load() {
                #(#loads)*
            }

            /// `loadStyles()`
            pub fn load_styles() {
                #(#style_loads)*
            }
        }
    }
}
