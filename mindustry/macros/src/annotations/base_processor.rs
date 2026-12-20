// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/BaseProcessor.java

//! The base of every processor: access to the annotated elements of the sources, type helpers and the writer of
//! generated code.
//!
//! Port notes: javac's processing environment (`RoundEnvironment`, `Filer`, `Messager`) is [`ProcessingEnv`]: the
//! parsed Rust sources of core ([`SourceUnit`], sorted by path; items in declaration order), the output directory and
//! the collected errors. `write` formats a generated module with `prettyplease` and writes `<snake_name>.rs`;
//! [`run`] writes `mod.rs` (one `pub mod` + `pub use` per generated type) once every processor has run. Java sorts the
//! members of written classes, which only changes the layout of a Java file: Rust modules keep generation order.
//! A processor runs once (`rounds`: Java's multi-round processors do their rounds in one call).

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::TokenStream;

use crate::annotations::util::selement::{snake_name, Selement, Smethod, Stype, Svar};

/// Name of the base package to put all the generated classes.
pub const PACKAGE_NAME: &str = "mindustry.gen";

/// A parsed source file.
pub struct SourceUnit {
    pub path: PathBuf,
    /// Module path inside the crate (`["world", "tile"]` for `src/world/tile.rs`).
    pub module: Vec<String>,
    pub file: syn::File,
}

impl SourceUnit {
    pub fn parse(path: PathBuf, module: Vec<String>, text: &str) -> Result<SourceUnit, String> {
        let file = syn::parse_file(text).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(SourceUnit { path, module, file })
    }

    /// Every item of the file, including the items of inline modules, in declaration order.
    pub fn all_items(&self) -> Vec<&syn::Item> {
        fn walk<'a>(items: &'a [syn::Item], out: &mut Vec<&'a syn::Item>) {
            for item in items {
                out.push(item);
                if let syn::Item::Mod(m) = item {
                    if let Some((_, inner)) = &m.content {
                        walk(inner, out);
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.file.items, &mut out);
        out
    }
}

/// The processing environment shared by the processors.
pub struct ProcessingEnv {
    /// `rootDirectory`: the root of this repository, whose `assets`, `assets-raw` and `annotations` folders (copies of the game's) are
    /// read in place.
    pub root_directory: PathBuf,
    /// Where generated modules are written.
    pub out_dir: PathBuf,
    pub units: Vec<SourceUnit>,
    written: RefCell<Vec<(String, String)>>,
    errors: RefCell<Vec<String>>,
}

impl ProcessingEnv {
    pub fn new(root_directory: PathBuf, out_dir: PathBuf, mut units: Vec<SourceUnit>) -> ProcessingEnv {
        units.sort_by(|a, b| a.path.cmp(&b.path));
        ProcessingEnv { root_directory, out_dir, units, written: RefCell::new(Vec::new()), errors: RefCell::new(Vec::new()) }
    }

    /// Parses every `.rs` file under `src_dir`.
    pub fn load(root_directory: PathBuf, src_dir: &Path, out_dir: PathBuf) -> Result<ProcessingEnv, String> {
        fn walk(dir: &Path, base: &Path, out: &mut Vec<SourceUnit>) -> Result<(), String> {
            let mut entries: Vec<PathBuf> =
                fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.filter_map(|e| e.ok().map(|e| e.path())).collect();
            entries.sort();
            for p in entries {
                if p.is_dir() {
                    walk(&p, base, out)?;
                } else if p.extension().is_some_and(|e| e == "rs") {
                    let rel = p.strip_prefix(base).unwrap().with_extension("");
                    let mut module: Vec<String> = rel.iter().map(|s| s.to_string_lossy().to_string()).collect();
                    if module.last().is_some_and(|m| m == "mod" || m == "lib") {
                        module.pop();
                    }
                    let text = fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                    out.push(SourceUnit::parse(p, module, &text)?);
                }
            }
            Ok(())
        }
        let mut units = Vec::new();
        walk(src_dir, src_dir, &mut units)?;
        Ok(ProcessingEnv::new(root_directory, out_dir, units))
    }

    /// `types(Class)`: the structs annotated with `annotation`.
    pub fn types(&self, annotation: &str) -> Vec<Stype<'_>> {
        let mut out = Vec::new();
        for unit in &self.units {
            for item in unit.all_items() {
                if let syn::Item::Struct(s) = item {
                    let t = Stype::new(s, unit);
                    if t.has(annotation) {
                        out.push(t);
                    }
                }
            }
        }
        out
    }

    /// `fields(Class)`: the struct fields annotated with `annotation`.
    pub fn fields(&self, annotation: &str) -> Vec<Svar<'_>> {
        let mut out = Vec::new();
        for unit in &self.units {
            for item in unit.all_items() {
                if let syn::Item::Struct(s) = item {
                    out.extend(Stype::new(s, unit).fields().into_iter().filter(|f| f.has(annotation)));
                }
            }
        }
        out
    }

    /// `methods(Class)`: the `impl` functions annotated with `annotation`.
    pub fn methods(&self, annotation: &str) -> Vec<Smethod<'_>> {
        let mut out = Vec::new();
        for unit in &self.units {
            for item in unit.all_items() {
                if let syn::Item::Impl(imp) = item {
                    let owner = match &*imp.self_ty {
                        syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default(),
                        _ => String::new(),
                    };
                    for it in &imp.items {
                        if let syn::ImplItem::Fn(f) = it {
                            let m = Smethod::new(f, owner.clone(), unit);
                            if m.has(annotation) {
                                out.push(m);
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// `err(String message)`
    pub fn err(&self, message: impl Into<String>) {
        let message = message.into();
        eprintln!("[CODEGEN ERROR] {message}");
        self.errors.borrow_mut().push(message);
    }

    /// `err(String message, Element elem)`
    pub fn err_at(&self, message: impl Into<String>, elem: &dyn Selement) {
        self.err(format!("{}: {} ({})", message.into(), elem.full_name(), elem.unit().path.display()));
    }

    pub fn errors(&self) -> Vec<String> {
        self.errors.borrow().clone()
    }

    /// `write(TypeSpec.Builder)`: writes the generated type `type_name` (re-exported by `mod.rs`), whose module
    /// contains `code`.
    pub fn write(&self, type_name: &str, code: TokenStream) -> Result<(), String> {
        let module = snake_name(type_name);
        let file: syn::File = syn::parse2(code).map_err(|e| format!("generated {type_name} does not parse: {e}"))?;
        let text = format!("// Generated by mindustry-macros: do not edit.\n\n{}", prettyplease::unparse(&file));
        fs::create_dir_all(&self.out_dir).map_err(|e| e.to_string())?;
        write_if_changed(&self.out_dir.join(format!("{module}.rs")), &text)?;
        self.written.borrow_mut().push((module, type_name.to_string()));
        Ok(())
    }

    /// Writes `mod.rs`, which declares and re-exports every written type. It is meant to be `include!`d from
    /// `OUT_DIR` (`mod x;` would resolve against the including file), so each module includes its file.
    pub fn write_mod(&self) -> Result<(), String> {
        let mut written = self.written.borrow().clone();
        written.sort();
        let mut text = String::from("// Generated by mindustry-macros: do not edit.\n\n");
        for (module, ty) in &written {
            text.push_str(&format!(
                "pub mod {module} {{\n    include!(concat!(env!(\"OUT_DIR\"), \"/gen/{module}.rs\"));\n}}\npub use {module}::{ty};\n"
            ));
        }
        fs::create_dir_all(&self.out_dir).map_err(|e| e.to_string())?;
        write_if_changed(&self.out_dir.join("mod.rs"), &text)
    }
}

/// Avoids touching unchanged files (rebuilds and IDE reloads).
fn write_if_changed(path: &Path, text: &str) -> Result<(), String> {
    if fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// A code generator.
pub trait BaseProcessor {
    /// `process(RoundEnvironment env)`
    fn process(&mut self, env: &ProcessingEnv) -> Result<(), String>;
}

/// `isPrimitive(String type)`, for Java type names.
pub fn is_primitive(type_: &str) -> bool {
    matches!(type_, "boolean" | "byte" | "short" | "int" | "long" | "float" | "double" | "char")
}

/// `getDefault(String value)`
pub fn get_default(value: &str) -> &'static str {
    match value {
        "float" | "double" | "int" | "long" | "short" | "char" | "byte" => "0",
        "boolean" => "false",
        _ => "null",
    }
}

/// `typeSize(String kind)`: in bytes.
pub fn type_size(kind: &str) -> i32 {
    match kind {
        "boolean" | "byte" => 1,
        "short" => 2,
        "float" | "char" | "int" => 4,
        "long" => 8,
        _ => panic!("IllegalArgumentException: Invalid primitive type: {kind}"),
    }
}

/// `simpleName(String str)`
pub fn simple_name(str_: &str) -> &str {
    match str_.rfind('.') {
        Some(i) => &str_[i + 1..],
        None => str_,
    }
}

/// Runs every ported processor over the Rust sources under `src_dir` and writes the generated modules to `out_dir`.
/// Returns the processor errors.
pub fn run(root_directory: &Path, src_dir: &Path, out_dir: &Path) -> Result<(), String> {
    let env = ProcessingEnv::load(root_directory.to_path_buf(), src_dir, out_dir.to_path_buf())?;
    let mut processors: Vec<Box<dyn BaseProcessor>> = vec![
        Box::new(crate::annotations::impl_::struct_process::StructProcess),
        Box::new(crate::annotations::impl_::assets_process::AssetsProcess),
        Box::new(crate::annotations::impl_::load_region_process::LoadRegionProcess),
        Box::new(crate::annotations::entity::entity_process::EntityProcess),
        Box::new(crate::annotations::remote::remote_process::RemoteProcess),
    ];
    for p in &mut processors {
        p.process(&env)?;
    }
    env.write_mod()?;
    let errors = env.errors();
    if errors.is_empty() { Ok(()) } else { Err(errors.join("\n")) }
}
