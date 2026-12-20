//! Oracle for arc.assets.AssetManager (golden: oracle/golden/AssetsOracle.txt): task stack order, dependencies,
//! reference counts, suffix loaders, errors, loadRun, unload/clear disposal.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use arc_core::assets::asset_descriptor::{Asset, AssetDescriptor, AssetDescriptorRef, AssetRef, AssetType};
use arc_core::assets::asset_loader_parameters::{AssetLoaderParameters, ParamsRef};
use arc_core::assets::asset_manager::AssetManager;
use arc_core::assets::loaders::asset_loader::AssetLoader;
use arc_core::assets::loaders::asynchronous_asset_loader::AsynchronousAssetLoader;
use arc_core::assets::loaders::file_handle_resolver::FileHandleResolver;
use arc_core::assets::loaders::synchronous_asset_loader::SynchronousAssetLoader;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::mock::mock_files::MockFiles;
use arc_core::rt::java::float_to_string;
use arc_core::rt::throwable::Throwable;
use arc_core::struct_::seq::Seq;
use arc_core::util::log::{Log, LogLevel};

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(s: impl Into<String>) {
    OUT.with(|o| o.borrow_mut().push(s.into()));
}

struct TA {
    name: String,
}
impl Asset for TA {
    const NAME: &'static str = "AssetsOracle$TA";
    const SIMPLE_NAME: &'static str = "TA";
    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| log(format!("dispose {}", a.downcast_ref::<TA>().unwrap().name)))
    }
}
struct TB;
impl Asset for TB {
    const NAME: &'static str = "AssetsOracle$TB";
    const SIMPLE_NAME: &'static str = "TB";
}
struct TC;
impl Asset for TC {
    const NAME: &'static str = "AssetsOracle$TC";
    const SIMPLE_NAME: &'static str = "TC";
}
struct TD;
impl Asset for TD {
    const NAME: &'static str = "AssetsOracle$TD";
    const SIMPLE_NAME: &'static str = "TD";
}

fn resolver() -> FileHandleResolver {
    Rc::new(|name: &str| Fi::new(&format!("res/{name}")))
}

fn deps(args: &[(&str, AssetType)]) -> Seq<AssetDescriptorRef> {
    args.iter().map(|(n, t)| AssetDescriptor::new(n, *t).into_ref()).collect()
}

struct LoaderA(FileHandleResolver);
impl AssetLoader for LoaderA {
    fn resolver(&self) -> &FileHandleResolver {
        &self.0
    }
    fn get_dependencies(&mut self, file_name: &str, _file: &Fi, _p: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        log(format!("A.deps {file_name}"));
        match file_name {
            "a1" => Some(deps(&[("b1", AssetType::of::<TB>()), ("c1", AssetType::of::<TC>()), ("b1", AssetType::of::<TB>())])),
            "a2" => Some(deps(&[("c1", AssetType::of::<TC>())])),
            _ => None,
        }
    }
    fn as_sync(&mut self) -> Option<&mut dyn SynchronousAssetLoader> {
        Some(self)
    }
}
impl SynchronousAssetLoader for LoaderA {
    fn load(&mut self, am: &mut AssetManager, file_name: &str, file: &Fi, _p: Option<&ParamsRef>) -> AssetRef {
        log(format!("A.load {file_name} {} {} {}", file.path(), am.is_loaded(Some("b1")), am.is_loaded(Some("c1"))));
        if file_name == "bad" {
            panic!("RuntimeException: boom");
        }
        Rc::new(TA { name: file_name.into() })
    }
}

struct AsyncLoader {
    resolver: FileHandleResolver,
    tag: &'static str,
    make: fn() -> AssetRef,
}
impl AssetLoader for AsyncLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }
    fn get_dependencies(&mut self, file_name: &str, _file: &Fi, _p: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        if self.tag == "B" {
            log(format!("B.deps {file_name}"));
            if file_name == "b1" {
                return Some(deps(&[("c2", AssetType::of::<TC>())]));
            }
        }
        None
    }
    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}
impl AsynchronousAssetLoader for AsyncLoader {
    fn load_async(&mut self, _am: &mut AssetManager, file_name: &str, _file: &Fi, _p: Option<&ParamsRef>) {
        log(format!("{}.async {file_name}", self.tag));
        if file_name == "badb" {
            panic!("RuntimeException: async boom");
        }
    }
    fn load_sync(&mut self, _am: &mut AssetManager, file_name: &str, _file: &Fi, _p: Option<&ParamsRef>) -> AssetRef {
        log(format!("{}.sync {file_name}", self.tag));
        (self.make)()
    }
}

#[test]
fn assets_match_java() {
    Log::set_logger(|_level: LogLevel, _text: &str| {});
    std::panic::set_hook(Box::new(|_| {}));
    Core::set_files(Arc::new(MockFiles::new()));
    let ta = AssetType::of::<TA>();
    let tb = AssetType::of::<TB>();
    let tc = AssetType::of::<TC>();
    let td = AssetType::of::<TD>();

    let mut m = AssetManager::with_resolver_loaders(resolver(), false);
    m.set_loader(ta, Rc::new(RefCell::new(LoaderA(resolver()))));
    m.set_loader(tb, Rc::new(RefCell::new(AsyncLoader { resolver: resolver(), tag: "B", make: || Rc::new(TB) })));
    m.set_loader(tc, Rc::new(RefCell::new(AsyncLoader { resolver: resolver(), tag: "C", make: || Rc::new(TC) })));
    m.set_loader_suffix(tc, Some(".special"), Rc::new(RefCell::new(AsyncLoader { resolver: resolver(), tag: "special", make: || Rc::new(TC) })));

    m.load("a1", ta).borrow_mut().loaded = Rc::new(|_| log("loaded a1"));
    m.load("b2", tb);
    let params: ParamsRef = Rc::new(AssetLoaderParameters::with_callback(Rc::new(|_am, name: &str, type_: AssetType| {
        log(format!("callback {name} {}", type_.simple_name))
    })));
    m.load_params("c1", tc, Some(params));
    m.load("x.special", tc);
    m.load("a2", ta);
    log(format!(
        "progress {} queued {} contains {} {}",
        float_to_string(m.get_progress()),
        m.get_queued_assets(),
        m.contains("b2"),
        m.contains("zz")
    ));
    while !m.update() {}
    log(format!("progress {} loaded {} finished {}", float_to_string(m.get_progress()), m.get_loaded_assets(), m.is_finished()));
    for l in m.get_diagnostics().lines() {
        log(l);
    }
    log(format!(
        "names {} deps {} type {}",
        m.get_asset_names(),
        m.get_dependencies("a1").unwrap(),
        m.get_asset_type("c2").unwrap().simple_name
    ));
    log(format!("refs {} {} {}", m.get_reference_count("c1"), m.get_reference_count("b1"), m.get_reference_count("c2")));
    log(format!(
        "get {} {} {} {}",
        m.get_typed::<TA>("a1").name,
        m.get_or_null("a1", tb).is_none(),
        m.is_loaded_type("a1", ta),
        m.is_loaded_type("a1", tb)
    ));
    let ex = |f: &mut dyn FnMut()| match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(()) => "no exception".to_string(),
        Err(p) => format!("ex {}", Throwable::from_panic(p.as_ref()).get_message().unwrap_or("null")),
    };
    log(ex(&mut || {
        m.load("a1", tb);
    }));
    log(ex(&mut || {
        m.get("nope");
    }));

    m.unload("a1");
    for l in m.get_diagnostics().lines() {
        log(l);
    }
    log("--");

    m.set_error_listener(Some(Rc::new(|desc: &AssetDescriptorRef, t: &Throwable| {
        log(format!("listener {} {}", desc.borrow().file_name, t.get_message().unwrap_or("null")))
    })));
    let errored: Rc<dyn Fn(&Throwable)> = Rc::new(|t: &Throwable| log(format!("errored {} {}", t.simple_name(), t.get_message().unwrap_or("null"))));
    m.load("bad", ta).borrow_mut().errored = Some(errored.clone());
    m.finish_loading();
    m.load("badb", tb).borrow_mut().errored = Some(errored);
    m.finish_loading();
    m.load_run_sync("run", td, || log("run async"), || log("run sync"));
    m.finish_loading();
    log(format!("run loaded {}", m.is_loaded(Some("run"))));
    log(ex(&mut || {
        m.load_run("run2", td, || {});
    }));
    for l in m.get_diagnostics().lines() {
        log(l);
    }
    m.clear();
    log(format!("cleared {}", m.get_loaded_assets()));
    let _ = std::panic::take_hook();

    let out = OUT.with(|o| o.borrow().clone());
    let expected: Vec<&str> = include_str!("../../../oracle/golden/AssetsOracle.txt").lines().collect();
    assert_eq!(out.len(), expected.len(), "{out:#?}");
    for (i, (a, b)) in out.iter().zip(expected.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
}
